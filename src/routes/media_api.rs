//! 播放地址解析、流可用性探测、平台 AI 语音识别全文与课件 PPT 路由。

use super::util::{json_to_str, sanitize};
use super::{ApiResult, AppError};
use crate::client::api;
use crate::models::Camera;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::Response;
use axum::Json;
use chrono::TimeZone;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub async fn play(
    State(s): State<Arc<AppState>>,
    Path((course_id, sub_id)): Path<(String, String)>,
) -> ApiResult {
    let mut debug = Vec::new();
    let mut cameras: Vec<Camera> = Vec::new();
    let mut sub_status = String::new();
    let quality = s.store.read().unwrap().db.settings.quality.clone();

    // 0) 场次详情（真实取流入口：data.live_url.*）
    if let Ok(info) = s.api.sub_info(&course_id, &sub_id).await {
        sub_status = info
            .get("data")
            .and_then(|d| d.get("sub_status"))
            .map(json_to_str)
            .unwrap_or_default();
        cameras = api::cameras_from_sub_info(&info, &quality);
        debug.push(json!({"step":"sub_info","ok":true,"count":cameras.len(),"sub_status":sub_status}));
    } else {
        debug.push(json!({"step":"sub_info","ok":false}));
    }

    // 1) 课程详情（兜底）
    if cameras.is_empty() {
        if let Ok(detail) = s.api.course_detail(&course_id).await {
            debug.push(json!({"step":"course_detail","ok":true}));
            cameras = api::extract_from_sub_content(&detail);
            if cameras.is_empty() {
                let refs = api::extract_stream_refs(&detail);
                for (sid, _key) in refs {
                    if let Ok(resp) = s.api.screen_stream(&course_id, &sub_id, &sid).await {
                        let mut more = api::extract_from_sub_content(&resp);
                        for m in more.iter_mut() {
                            m.source = "getscreenstream".into();
                        }
                        cameras.extend(more);
                    }
                }
            }
        } else {
            debug.push(json!({"step":"course_detail","ok":false}));
        }
    }

    // 2) 播放数据（回放/直链，研究生接口兜底）
    if cameras.is_empty() {
        if let Ok(pd) = s.api.play_data(&course_id, &sub_id).await {
            debug.push(json!({"step":"play_data","ok":true}));
            let mut more = api::extract_from_sub_content(&pd);
            for m in more.iter_mut() {
                m.source = "play-data".into();
            }
            cameras.extend(more);
        } else {
            debug.push(json!({"step":"play_data","ok":false}));
        }
    }

    // 去重
    let mut seen = HashSet::new();
    cameras.retain(|c| seen.insert(c.url.clone()));

    // 并发探测每个机位是否真的有信号
    let http = s.media_http.clone();
    let probes = cameras.iter().map(|c| {
        let http = http.clone();
        let url = c.url.clone();
        async move { probe_stream(&http, &url).await }
    });
    let results = futures_util::future::join_all(probes).await;
    let mut cams_json = Vec::new();
    for (cam, (ok, status)) in cameras.iter().zip(results.into_iter()) {
        cams_json.push(json!({
            "key": cam.key,
            "label": cam.label,
            "url": cam.url,
            "source": cam.source,
            "available": ok,
            "status": status,
        }));
    }
    let found = cameras.len();
    let available = cams_json
        .iter()
        .filter(|c| c.get("available").and_then(|x| x.as_bool()).unwrap_or(false))
        .count();
    let state = match sub_status.as_str() {
        "1" => "live",
        "2" => "upcoming",
        "3" => "generating",
        "4" | "6" => "ready",
        _ => "unknown",
    };
    let message = if available == 0 {
        match sub_status.as_str() {
            "3" => "该场次回放生成中，请稍后再试（平台录像转码未完成）",
            "2" => "课程尚未开始，暂无直播信号",
            _ => "未解析到可用机位（可能未开播 / 无信号 / 无权限）",
        }
    } else {
        ""
    };

    Ok(Json(json!({
        "course_id": course_id,
        "sub_id": sub_id,
        "cameras": cams_json,
        "count": cams_json.len(),
        "found": found,
        "available": available,
        "sub_status": sub_status,
        "state": state,
        "message": message,
        "debug": debug,
    })))
}

/// 探测 m3u8/媒体地址是否可用（200 且内容以 #EXTM3U 开头，或非 m3u8 的 200）
pub async fn probe_stream(http: &reqwest::Client, url: &str) -> (bool, u16) {
    let req = http
        .get(url)
        .header("referer", "https://classroom.guet.edu.cn/")
        .header("origin", "https://classroom.guet.edu.cn")
        .timeout(std::time::Duration::from_secs(8));
    match req.send().await {
        Ok(r) => {
            let status = r.status().as_u16();
            if status != 200 {
                return (false, status);
            }
            if url.contains(".m3u8") {
                let t = r.text().await.unwrap_or_default();
                (t.trim_start().starts_with("#EXTM3U"), status)
            } else {
                (true, status)
            }
        }
        Err(_) => (false, 0),
    }
}

fn parse_trans(v: &Value) -> Vec<(f64, f64, String)> {
    let mut out = Vec::new();
    let list = match v.get("list").and_then(|x| x.as_array()) {
        Some(l) => l,
        None => return out,
    };
    for item in list {
        if let Some(arr) = item.get("all_content").and_then(|x| x.as_array()) {
            for s in arr {
                let text = s
                    .get("Text")
                    .or_else(|| s.get("text"))
                    .or_else(|| s.get("content"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if text.is_empty() {
                    continue;
                }
                let begin = s
                    .get("BeginSec")
                    .or_else(|| s.get("begin_sec"))
                    .and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|t| t.parse().ok())))
                    .unwrap_or(0.0);
                let end = s
                    .get("EndSec")
                    .or_else(|| s.get("end_sec"))
                    .and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|t| t.parse().ok())))
                    .unwrap_or(begin);
                out.push((begin, end, text));
            }
        }
    }
    out
}

pub async fn asr_json(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let sub_id = q.get("sub_id").cloned().unwrap_or_default();
    if sub_id.is_empty() {
        return Err(AppError(anyhow::anyhow!("缺少 sub_id")));
    }
    let v = s.api.trans_result(&sub_id).await?;
    let segs = parse_trans(&v);
    let full = segs
        .iter()
        .map(|(_, _, t)| t.clone())
        .collect::<Vec<_>>()
        .join("");
    let segments: Vec<Value> = segs
        .iter()
        .map(|(b, e, t)| json!({"start": b, "end": e, "text": t}))
        .collect();
    Ok(Json(json!({
        "sub_id": sub_id,
        "count": segs.len(),
        "chars": full.chars().count(),
        "segments": segments,
        "text": full,
    })))
}

pub async fn asr_txt(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Response, AppError> {
    let sub_id = q.get("sub_id").cloned().unwrap_or_default();
    let with_ts = q.get("timestamps").map(|v| v == "1" || v == "true").unwrap_or(true);
    let title = q.get("title").cloned().unwrap_or_else(|| "语音识别".into());
    if sub_id.is_empty() {
        return Err(AppError(anyhow::anyhow!("缺少 sub_id")));
    }
    let v = s.api.trans_result(&sub_id).await?;
    let segs = parse_trans(&v);
    let mut body = String::new();
    if with_ts {
        for (b, _, t) in &segs {
            let sec = *b as u64;
            body.push_str(&format!(
                "[{:02}:{:02}:{:02}] {}\n",
                sec / 3600,
                (sec % 3600) / 60,
                sec % 60,
                t
            ));
        }
    } else {
        for (_, _, t) in &segs {
            body.push_str(t);
            body.push('\n');
        }
    }
    let fname = format!("{}_{}.txt", sanitize(&title), if with_ts { "带时间戳" } else { "全文" });
    let disp = format!(
        "attachment; filename=\"asr.txt\"; filename*=UTF-8''{}",
        urlencoding::encode(&fname)
    );
    Response::builder()
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::CONTENT_DISPOSITION, disp)
        .body(axum::body::Body::from(body))
        .map_err(|e| AppError(e.into()))
}

pub async fn ppt(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let course_id = q.get("course_id").cloned().unwrap_or_default();
    let sub_id = q.get("sub_id").cloned().unwrap_or_default();
    if sub_id.is_empty() {
        return Err(AppError(anyhow::anyhow!("缺少 sub_id")));
    }
    let v = s.api.ppt_list(&course_id, &sub_id).await?;
    let mut items: Vec<Value> = Vec::new();
    if let Some(list) = v.get("list").and_then(|x| x.as_array()) {
        for it in list {
            let content_str = it.get("content").and_then(|x| x.as_str()).unwrap_or("{}");
            let c: Value = serde_json::from_str(content_str).unwrap_or(Value::Null);
            let img = c.get("pptimgurl").and_then(|x| x.as_str()).unwrap_or("");
            let thumb = c.get("pptthumb").and_then(|x| x.as_str()).unwrap_or(img);
            let created: i64 = c
                .get("created")
                .and_then(|x| x.as_str())
                .and_then(|t| t.parse().ok())
                .or_else(|| c.get("created").and_then(|x| x.as_i64()))
                .unwrap_or(0);
            if img.is_empty() {
                continue;
            }
            let secs = created / 1000;
            let hhmmss = chrono::Local
                .timestamp_opt(secs, 0)
                .single()
                .map(|d| d.format("%H:%M:%S").to_string())
                .unwrap_or_default();
            items.push(json!({
                "time": hhmmss,
                "created": created,
                "img": img,
                "thumb": thumb,
                "note": c.get("content").and_then(|x| x.as_str()).unwrap_or("")
            }));
        }
    }
    items.sort_by_key(|x| x.get("created").and_then(|v| v.as_i64()).unwrap_or(0));
    let count = items.len();
    Ok(Json(json!({
        "course_id": course_id,
        "sub_id": sub_id,
        "count": count,
        "items": items
    })))
}
