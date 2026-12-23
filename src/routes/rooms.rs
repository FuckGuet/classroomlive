//! 教室点播（电视墙）路由：全量并发缓存、按房间聚合多机位、搜索分页与当前页实时探测。

use super::media_api::probe_stream;
use super::util::json_to_str;
use super::ApiResult;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

fn camera_label(t: &str) -> &'static str {
    match t {
        "3" => "教师画面",
        "4" => "学生机位",
        "5" => "屏幕/板书",
        _ => "其他机位",
    }
}

fn empty_room(it: &Value) -> Value {
    json!({
        "id": it.get("id").map(json_to_str).unwrap_or_default(),
        "campus": it.get("campus_name").and_then(|x| x.as_str()).unwrap_or(""),
        "building": it.get("building_name").and_then(|x| x.as_str()).unwrap_or(""),
        "room": it.get("room_name").and_then(|x| x.as_str()).unwrap_or(""),
        "skjsm": it.get("SKJSM").and_then(|x| x.as_str()).unwrap_or(""),
        "cameras": [],
    })
}

/// 并发拉取全量教室（pageSize=200），按房间聚合所有机位，TTL 5 分钟。
async fn all_rooms(s: &Arc<AppState>) -> anyhow::Result<Vec<Value>> {
    {
        let g = s.rooms_cache.lock().await;
        if let Some((t, list)) = g.as_ref() {
            if t.elapsed() < std::time::Duration::from_secs(300) {
                return Ok(list.clone());
            }
        }
    }
    let first = s.api.rand_rooms(1, 200).await?;
    let total = first
        .pointer("/data/totalNum")
        .and_then(|x| x.as_i64())
        .unwrap_or(0)
        .max(0);
    let pages = (((total + 199) / 200).clamp(1, 60)) as u32;
    let mut rows: Vec<Value> = first
        .pointer("/data/list")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    if pages > 1 {
        let futs = (2..=pages).map(|p| s.api.rand_rooms(p, 200));
        let results = futures_util::future::join_all(futs).await;
        for r in results {
            if let Ok(v) = r {
                if let Some(a) = v.pointer("/data/list").and_then(|x| x.as_array()) {
                    rows.extend(a.iter().cloned());
                }
            }
        }
    }

    let mut rooms: HashMap<String, Value> = HashMap::new();
    for it in &rows {
        let id = it.get("id").map(json_to_str).unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        let url = it.get("stream_url").and_then(|x| x.as_str()).unwrap_or("");
        let st = it.get("stream_type").map(json_to_str).unwrap_or_default();
        let e = rooms.entry(id).or_insert_with(|| empty_room(it));
        if !url.is_empty() {
            let cams = e.get_mut("cameras").and_then(|x| x.as_array_mut()).unwrap();
            if !cams
                .iter()
                .any(|c| c.get("stream_type").and_then(|x| x.as_str()) == Some(st.as_str()))
            {
                cams.push(json!({
                    "stream_type": st,
                    "label": camera_label(&st),
                    "url": url,
                    "available": false,
                    "status": 0,
                }));
            }
        }
    }
    for r in rooms.values_mut() {
        if let Some(a) = r.get_mut("cameras").and_then(|x| x.as_array_mut()) {
            a.sort_by_key(|c| {
                c.get("stream_type")
                    .and_then(|x| x.as_str())
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(99)
            });
        }
    }
    let mut list: Vec<Value> = rooms.into_values().collect();
    list.sort_by(|a, b| {
        let ka = format!(
            "{}|{}",
            a.get("building").and_then(|x| x.as_str()).unwrap_or(""),
            a.get("room").and_then(|x| x.as_str()).unwrap_or("")
        );
        let kb = format!(
            "{}|{}",
            b.get("building").and_then(|x| x.as_str()).unwrap_or(""),
            b.get("room").and_then(|x| x.as_str()).unwrap_or("")
        );
        ka.cmp(&kb)
    });
    *s.rooms_cache.lock().await = Some((std::time::Instant::now(), list.clone()));
    Ok(list)
}

/// 供启动时后台预热教室缓存
pub async fn warm_rooms(state: &Arc<AppState>) {
    let _ = all_rooms(state).await;
}

pub async fn list_rooms(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let page: usize = q.get("page").and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
    let size: usize = q
        .get("page_size")
        .and_then(|v| v.parse().ok())
        .unwrap_or(24)
        .clamp(1, 48);
    let kw = q.get("q").cloned().unwrap_or_default().to_lowercase();
    let all = all_rooms(&s).await?;
    let filtered: Vec<Value> = all
        .into_iter()
        .filter(|it| {
            if kw.is_empty() {
                return true;
            }
            let hay = format!(
                "{} {} {} {}",
                it.get("building").and_then(|x| x.as_str()).unwrap_or(""),
                it.get("room").and_then(|x| x.as_str()).unwrap_or(""),
                it.get("skjsm").and_then(|x| x.as_str()).unwrap_or(""),
                it.get("campus").and_then(|x| x.as_str()).unwrap_or("")
            );
            hay.to_lowercase().contains(&kw)
        })
        .collect();
    let total = filtered.len();
    let start = (page - 1) * size;
    let mut items: Vec<Value> = filtered.into_iter().skip(start).take(size).collect();

    // 探测当前页所有房间的全部机位
    let mut probes: Vec<(usize, usize, String)> = Vec::new();
    for (ri, room) in items.iter().enumerate() {
        if let Some(cams) = room.get("cameras").and_then(|x| x.as_array()) {
            for (ci, c) in cams.iter().enumerate() {
                let u = c.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
                probes.push((ri, ci, u));
            }
        }
    }
    let http = s.media_http.clone();
    let futs = probes.iter().map(|(_, _, u)| {
        let http = http.clone();
        let u = u.clone();
        async move {
            if u.is_empty() {
                (false, 0)
            } else {
                probe_stream(&http, &u).await
            }
        }
    });
    let results = futures_util::future::join_all(futs).await;
    for ((ri, ci, _), (ok, st)) in probes.iter().zip(results.into_iter()) {
        items[*ri]["cameras"][*ci]["available"] = json!(ok);
        items[*ri]["cameras"][*ci]["status"] = json!(st);
    }

    for room in items.iter_mut() {
        let cams = room
            .get("cameras")
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default();
        let found_cams = cams.len();
        let cnt = cams
            .iter()
            .filter(|c| c.get("available").and_then(|x| x.as_bool()).unwrap_or(false))
            .count();
        room["found_camera_count"] = json!(found_cams);
        room["camera_count"] = json!(cnt);
        room["available"] = json!(cnt > 0);
        let primary = cams
            .iter()
            .find(|c| c.get("available").and_then(|x| x.as_bool()).unwrap_or(false))
            .or_else(|| cams.first());
        if let Some(p) = primary {
            room["stream_url"] = p.get("url").cloned().unwrap_or(json!(""));
            room["stream_type"] = p.get("stream_type").cloned().unwrap_or(json!(""));
            room["camera_label"] = p.get("label").cloned().unwrap_or(json!(""));
        }
        room["cameras"] = json!(cams);
    }
    // 有可用机位的排前面
    items.sort_by_key(|r| {
        if r.get("available").and_then(|x| x.as_bool()).unwrap_or(false) {
            0
        } else {
            1
        }
    });
    let live = items
        .iter()
        .filter(|x| x.get("available").and_then(|v| v.as_bool()).unwrap_or(false))
        .count();
    Ok(Json(json!({
        "page": page,
        "page_size": size,
        "total": total,
        "pages": if size == 0 { 0 } else { (total + size - 1) / size },
        "live": live,
        "count": items.len(),
        "items": items,
        "q": kw,
    })))
}
