//! 课程与课表路由：今日课程、我的课程（日/月）、课程字段归一化与映射。

use super::util::{data_node, epoch_date, get_arr, hm, json_to_str, trim_hm};
use super::ApiResult;
use crate::models::Course;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

pub async fn courses(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let date = q
        .get("date")
        .cloned()
        .unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
    let search_time = date.clone();
    // 探路：quantum 0
    let boot = s.api.search_live(&search_time, "0").await?;
    let quantums = extract_quantums(&boot);
    let mut all: Vec<Course> = Vec::new();
    let qmeta: Vec<(String, String, String)> = quantums
        .iter()
        .map(|q| {
            (
                q.id.clone(),
                q.name.clone(),
                format!("{}-{}", q.begin, q.end),
            )
        })
        .collect();

    // 并发取各时段
    let mut handles = Vec::new();
    for (qid, _qn, _qt) in qmeta.clone() {
        let api_ref = &s.api;
        let st = search_time.clone();
        handles.push(async move { (qid.clone(), api_ref.search_live(&st, &qid).await) });
    }
    let results = futures_util::future::join_all(handles).await;
    for (qid, res) in results {
        if let Ok(v) = res {
            for mut c in map_courses(&v, &date, &qmeta, &qid) {
                c.quantum = qmeta
                    .iter()
                    .find(|(id, _, _)| id == &qid)
                    .map(|(_, n, _)| n.clone())
                    .unwrap_or_default();
                c.quantum_time = qmeta
                    .iter()
                    .find(|(id, _, _)| id == &qid)
                    .map(|(_, _, t)| t.clone())
                    .unwrap_or_default();
                all.push(c);
            }
        }
    }
    // 去重
    let mut seen = HashSet::new();
    all.retain(|c| seen.insert(format!("{}-{}", c.course_id, c.sub_id)));

    // 缓存
    {
        let mut st = s.store.write().unwrap();
        st.db.course_cache = all.clone();
        st.save();
    }
    Ok(Json(json!({
        "date": date,
        "quantums": qmeta.iter().map(|(id,n,t)| json!({"id":id,"name":n,"time":t})).collect::<Vec<_>>(),
        "courses": all,
        "count": all.len(),
    })))
}

pub async fn courses_month(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let month = q
        .get("month")
        .cloned()
        .unwrap_or_else(|| chrono::Local::now().format("%Y-%m").to_string());
    let v = s.api.my_month(&month).await?;
    Ok(Json(json!({"month": month, "raw": v})))
}

/// 我的课程（对应 web 端 get-my-course-day：返回按日期分组的 {course:[...]}）
pub async fn my_courses(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let date = q
        .get("date")
        .cloned()
        .unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
    let v = s.api.my_day(&date).await?;
    let mut out: Vec<Course> = Vec::new();
    let node = v.get("list").unwrap_or(&Value::Null);
    let mut push_courses = |arr: &Vec<Value>| {
        for c in arr {
            out.push(map_one(c, &date));
        }
    };
    match node {
        Value::Object(map) => {
            for (_k, val) in map {
                if let Some(arr) = val.get("course").and_then(|x| x.as_array()) {
                    push_courses(arr);
                }
            }
        }
        Value::Array(list) => {
            for item in list {
                if let Some(arr) = item.get("course").and_then(|x| x.as_array()) {
                    push_courses(arr);
                }
            }
        }
        _ => {}
    }
    let mut seen = HashSet::new();
    out.retain(|c| seen.insert(format!("{}-{}", c.course_id, c.sub_id)));
    Ok(Json(json!({"date": date, "count": out.len(), "courses": out})))
}

/// 我的课程（按月，用于周课表渲染）：返回 { month, days:[{date, courses:[...]}] }
pub async fn my_month(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let month = q
        .get("month")
        .cloned()
        .unwrap_or_else(|| chrono::Local::now().format("%Y-%m").to_string());
    let v = s.api.my_month(&month).await?;
    let mut days: BTreeMap<String, Vec<Course>> = BTreeMap::new();

    let handle_arr = |arr: &Vec<Value>, days: &mut BTreeMap<String, Vec<Course>>| {
        for c in arr {
            let ts = c
                .get("course_begin")
                .map(json_to_str)
                .and_then(|t| t.parse::<i64>().ok())
                .unwrap_or(0);
            let d = epoch_date(ts);
            let mut co = map_one(c, &d);
            co.date = d.clone();
            days.entry(d).or_default().push(co);
        }
    };

    let node = v.get("list").unwrap_or(&Value::Null);
    match node {
        Value::Array(list) => {
            for item in list {
                if let Some(arr) = item.get("course").and_then(|x| x.as_array()) {
                    handle_arr(arr, &mut days);
                }
            }
        }
        Value::Object(map) => {
            for (_k, item) in map {
                if let Some(arr) = item.get("course").and_then(|x| x.as_array()) {
                    handle_arr(arr, &mut days);
                }
            }
        }
        _ => {}
    }

    let days_json: Vec<Value> = days
        .iter()
        .map(|(d, cs)| json!({"date": d, "courses": cs}))
        .collect();
    let total: usize = days.values().map(|v| v.len()).sum();
    Ok(Json(json!({"month": month, "total": total, "days": days_json})))
}

struct QMeta {
    id: String,
    name: String,
    begin: String,
    end: String,
}

fn extract_quantums(v: &Value) -> Vec<QMeta> {
    let node = data_node(v);
    let arr = get_arr(node, "list").or_else(|| get_arr(v, "list"));
    let mut out = Vec::new();
    if let Some(arr) = arr {
        for item in arr {
            let id = item.get("id").map(json_to_str).unwrap_or_default();
            if id.is_empty() {
                continue;
            }
            out.push(QMeta {
                id,
                name: item.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                begin: trim_hm(item.get("class_begin_time")),
                end: trim_hm(item.get("class_end_time")),
            });
        }
    }
    out
}

fn map_courses(
    v: &Value,
    date: &str,
    qmeta: &[(String, String, String)],
    qid: &str,
) -> Vec<Course> {
    let node = data_node(v);
    let mut out = Vec::new();
    let arr = get_arr(node, "list").or_else(|| get_arr(v, "list"));
    if let Some(arr) = arr {
        for item in arr {
            let item_id = item.get("id").map(json_to_str).unwrap_or_default();
            let inner = item.get("list").and_then(|x| x.as_array());
            if let Some(inner) = inner {
                if !item_id.is_empty() && item_id == qid
                    || inner.iter().any(|c| c.get("course_id").is_some())
                {
                    for c in inner {
                        out.push(map_one(c, date));
                    }
                    continue;
                }
            }
            if item.get("course_id").is_some() {
                out.push(map_one(item, date));
            }
        }
    }
    let _ = qmeta;
    out
}

/// 供离线自测复用的课程映射入口
pub fn selftest_map(v: &Value, date: &str, qid: &str) -> Vec<Course> {
    let qmeta = vec![(
        qid.to_string(),
        "第1时段".to_string(),
        "08:00-09:40".to_string(),
    )];
    map_courses(v, date, &qmeta, qid)
}

fn map_one(c: &Value, date: &str) -> Course {
    let label = c
        .get("status_label")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let sub_status = c.get("sub_status").map(json_to_str).unwrap_or_default();
    let replay_ready = c
        .get("video_list")
        .map(|vl| {
            let items: Vec<&Value> = match vl {
                Value::Array(a) => a.iter().collect(),
                Value::Object(m) => m.values().collect(),
                _ => vec![],
            };
            items.iter().any(|it| {
                it.get("preview_url")
                    .and_then(|x| x.as_str())
                    .map(|s| s.starts_with("http"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);
    let state = match sub_status.as_str() {
        "1" => "live",
        "2" => "upcoming",
        "3" if replay_ready => "ready",
        "3" => "generating",
        "4" | "6" => "ready",
        _ => {
            if label.contains("直播") {
                "live"
            } else if label.contains("回放") {
                "ready"
            } else {
                "ended"
            }
        }
    };
    let display_label = match state {
        "live" => "直播中".to_string(),
        "upcoming" => "未开始".to_string(),
        "generating" => "回放生成中".to_string(),
        "ready" => "可回放".to_string(),
        _ => {
            if label.is_empty() {
                "已结束".to_string()
            } else {
                label.clone()
            }
        }
    };
    Course {
        course_id: {
            let cid = c.get("course_id").map(json_to_str).unwrap_or_default();
            if !cid.is_empty() {
                cid
            } else {
                c.get("id").map(json_to_str).unwrap_or_default()
            }
        },
        sub_id: c.get("sub_id").map(json_to_str).unwrap_or_default(),
        title: c
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        teacher: c
            .get("lecturer_name")
            .or_else(|| c.get("realname"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        college: c.get("kkxy_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        room: c.get("room_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        date: date.to_string(),
        quantum: String::new(),
        quantum_time: {
            let b = c.get("course_begin").map(json_to_str).and_then(|s| s.parse::<i64>().ok());
            let e = c.get("course_over").map(json_to_str).and_then(|s| s.parse::<i64>().ok());
            match (b, e) {
                (Some(b), Some(e)) => format!("{}-{}", hm(b), hm(e)),
                _ => String::new(),
            }
        },
        status_label: display_label,
        live: state == "live",
        sub_title: c.get("sub_title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        sub_status,
        state: state.to_string(),
        replay_ready,
        raw: c.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_one_handles_generating_and_ready_states() {
        let gen = json!({
            "course_id": 1, "sub_id": 10, "title": "高数", "sub_status": 3
        });
        let c1 = map_one(&gen, "2026-12-23");
        assert_eq!(c1.state, "generating");
        assert!(!c1.replay_ready);
        assert_eq!(c1.status_label, "回放生成中");

        let ready = json!({
            "course_id": 1, "sub_id": 11, "title": "高数", "sub_status": 3,
            "video_list": [{ "preview_url": "https://example.com/a.mp4" }]
        });
        let c2 = map_one(&ready, "2026-12-23");
        assert_eq!(c2.state, "ready");
        assert!(c2.replay_ready);
        assert_eq!(c2.status_label, "可回放");
    }
}
