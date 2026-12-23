//! 系统设置、环境诊断、调试代理与 HLS CORS 反代（含 m3u8 地址重写）。

use super::{ApiResult, AppError};
use crate::core::media;
use crate::models::Settings;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

pub async fn get_settings(State(s): State<Arc<AppState>>) -> Json<Value> {
    let (settings, has_credentials) = {
        let st = s.store.read().unwrap();
        (st.db.settings.clone(), st.db.credentials.is_some())
    };
    let ff = media::find_ffmpeg(&settings.ffmpeg_path).await;
    Json(json!({
        "settings": settings,
        "ffmpeg_found": ff.is_some(),
        "ffmpeg_path": ff,
        "has_credentials": has_credentials,
    }))
}

pub async fn set_settings(State(s): State<Arc<AppState>>, Json(v): Json<Value>) -> Json<Value> {
    let mut st = s.store.write().unwrap();
    if let Ok(mut new) = serde_json::from_value::<Settings>(v.clone()) {
        new.concurrency = new.concurrency.clamp(1, 16);
        st.db.settings = new;
    } else {
        // 部分更新
        if let Some(x) = v.get("ffmpeg_path").and_then(|x| x.as_str()) {
            st.db.settings.ffmpeg_path = x.to_string();
        }
        if let Some(x) = v.get("asr_command").and_then(|x| x.as_str()) {
            st.db.settings.asr_command = x.to_string();
        }
        if let Some(x) = v.get("asr_model").and_then(|x| x.as_str()) {
            st.db.settings.asr_model = x.to_string();
        }
        if let Some(x) = v.get("quality").and_then(|x| x.as_str()) {
            st.db.settings.quality = x.to_string();
        }
        if let Some(x) = v.get("concurrency").and_then(|x| x.as_u64()) {
            st.db.settings.concurrency = (x as usize).clamp(1, 16);
        }
    }
    st.save();
    Json(json!({"ok": true, "settings": st.db.settings}))
}

pub async fn raw_proxy(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let path = q.get("path").cloned().unwrap_or_default();
    if path.is_empty() {
        return Err(AppError(anyhow::anyhow!("缺少 path")));
    }
    let extra: Vec<(String, String)> = q
        .iter()
        .filter(|(k, _)| k.as_str() != "path")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let text = s.api.get_raw_text(&path, &extra).await?;
    let v: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({"raw": text}));
    Ok(Json(v))
}

pub async fn hls_proxy(
    State(s): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Response, AppError> {
    let u = q.get("u").cloned().unwrap_or_default();
    if u.is_empty() {
        return Err(AppError(anyhow::anyhow!("缺少 u 参数")));
    }
    let parsed = url::Url::parse(&u).map_err(|e| AppError(e.into()))?;
    let host = parsed.host_str().unwrap_or("").to_string();
    if !(host.ends_with("guet.edu.cn") || host.contains("guet")) {
        return Err(AppError(anyhow::anyhow!("仅代理校园域名，拒绝：{}", host)));
    }
    let resp = s
        .media_http
        .get(&u)
        .header("referer", "https://classroom.guet.edu.cn/")
        .header("origin", "https://classroom.guet.edu.cn")
        .send()
        .await?;
    let status = resp.status();
    let ct = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let is_m3u8 = ct.contains("mpegurl") || parsed.path().ends_with(".m3u8");

    if is_m3u8 {
        let text = resp.text().await?;
        let rewritten = rewrite_m3u8(&text, &u);
        Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, "application/vnd.apple.mpegurl")
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(axum::body::Body::from(rewritten))
            .map_err(|e| AppError(e.into()))
    } else {
        let bytes = resp.bytes().await?;
        let mime = if ct.is_empty() {
            "application/octet-stream".to_string()
        } else {
            ct
        };
        Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, mime)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(axum::body::Body::from(bytes))
            .map_err(|e| AppError(e.into()))
    }
}

fn rewrite_m3u8(text: &str, base: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            out.push('\n');
            continue;
        }
        if t.starts_with('#') {
            let mut nl = t.to_string();
            if let Some(pos) = t.find("URI=\"") {
                let after = &t[pos + 5..];
                if let Some(end) = after.find('"') {
                    let uri = &after[..end];
                    let abs = absolute_url(base, uri);
                    let wrapped = format!("/api/hls?u={}", urlencoding::encode(&abs));
                    nl = format!("{}URI=\"{}\"{}", &t[..pos], wrapped, &after[end + 1..]);
                }
            }
            out.push_str(&nl);
            out.push('\n');
        } else {
            let abs = absolute_url(base, t);
            out.push_str(&format!("/api/hls?u={}\n", urlencoding::encode(&abs)));
        }
    }
    out
}

fn absolute_url(base: &str, rel: &str) -> String {
    url::Url::parse(base)
        .ok()
        .and_then(|b| b.join(rel).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| rel.to_string())
}

pub async fn diag(State(s): State<Arc<AppState>>) -> Json<Value> {
    let settings = s.store.read().unwrap().db.settings.clone();
    let ff = media::find_ffmpeg(&settings.ffmpeg_path).await;
    Json(json!({
        "origin": s.cfg.origin,
        "cas_base": s.cfg.cas_base,
        "casapi": s.cfg.casapi_base,
        "tenant": s.cfg.tenant_code,
        "logged_in": s.api.has_token(),
        "ffmpeg": ff,
        "data_dir": s.cfg.data_dir.display().to_string(),
        "recordings": s.cfg.recordings_dir().display().to_string(),
        "replays": s.cfg.replays_dir().display().to_string(),
        "transcripts": s.cfg.transcripts_dir().display().to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_m3u8_rewrites_segments_and_key_uri() {
        let input = "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\"\nseg0.ts\n";
        let out = rewrite_m3u8(input, "https://livepgc.guet.edu.cn/pgc/list.m3u8");
        assert!(out.contains("URI=\"/api/hls?u=https%3A%2F%2Flivepgc.guet.edu.cn%2Fpgc%2Fkey.bin\""));
        assert!(out.contains("/api/hls?u=https%3A%2F%2Flivepgc.guet.edu.cn%2Fpgc%2Fseg0.ts"));
    }
}
