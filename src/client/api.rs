//! 桂电智慧课堂 API 客户端。
//! 所有路径来自 https://classroom.guet.edu.cn static/js/app.*.js 的 api 定义（见 docs/api-notes.md）。
//! 鉴权：Authorization: Bearer <JWT>，JWT 来自 CAS 登录后的 _token cookie。

use crate::config::Config;
use crate::models::Camera;
use anyhow::{anyhow, Result};
use serde_json::Value;
use std::sync::RwLock;

pub struct ApiClient {
    pub http: reqwest::Client,
    pub cfg: Config,
    pub token: RwLock<String>,
}

impl ApiClient {
    pub fn new(cfg: Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(cfg.http_timeout_sec))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0 Safari/537.36")
            .build()
            .expect("build http client");
        Self {
            http,
            cfg,
            token: RwLock::new(String::new()),
        }
    }

    pub fn set_token(&self, t: &str) {
        *self.token.write().unwrap() = t.to_string();
    }
    pub fn token(&self) -> String {
        self.token.read().unwrap().clone()
    }
    pub fn has_token(&self) -> bool {
        !self.token().is_empty()
    }

    fn url(&self, path: &str) -> String {
        if path.starts_with("http") {
            return path.to_string();
        }
        // /v2 /v3 /index.php 属于 courseapi 服务；其余独立服务（spidermaterial/pptnote/...）在站点根
        if path.starts_with("/v")
            || path.starts_with("/index.php")
            || path.starts_with("/userapi")
            || path.starts_with("/coursesourceapi")
        {
            format!("{}{}", self.cfg.courseapi(), path)
        } else {
            format!("{}{}", self.cfg.origin, path)
        }
    }

    pub async fn get(&self, path: &str, query: &[(String, String)]) -> Result<Value> {
        let url = self.url(path);
        let resp = self
            .http
            .get(&url)
            .header("authorization", format!("Bearer {}", self.token()))
            .header("accept", "application/json")
            .header("origin", &self.cfg.origin)
            .header("referer", format!("{}/", self.cfg.origin))
            .query(query)
            .send()
            .await
            .map_err(|e| anyhow!("请求 {} 失败: {}", url, e))?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(anyhow!("{} 返回 HTTP {}：{}", url, status, truncate(&text, 300)));
        }
        serde_json::from_str::<Value>(&text)
            .map_err(|e| anyhow!("解析 JSON 失败 {}: {} 原文:{}", url, e, truncate(&text, 300)))
    }

    pub async fn get_raw_text(&self, path: &str, query: &[(String, String)]) -> Result<String> {        let url = self.url(path);
        let resp = self
            .http
            .get(&url)
            .header("authorization", format!("Bearer {}", self.token()))
            .query(query)
            .send()
            .await?;
        Ok(resp.text().await.unwrap_or_default())
    }

    // ---- 业务方法 ----
    pub async fn search_live(&self, search_time: &str, quantum_id: &str) -> Result<Value> {
        let q = vec![
            ("need_time_quantum".into(), "1".into()),
            ("unique_course".into(), "1".into()),
            ("with_sub_duration".into(), "1".into()),
            ("with_sub_data".into(), "1".into()),
            ("search_time".into(), search_time.to_string()),
            ("quantum_id".into(), quantum_id.to_string()),
            ("tenant".into(), self.cfg.tenant_code.clone()),
        ];
        self.get("/v2/course-live/search-live-course-list", &q).await
    }

    pub async fn my_day(&self, date: &str) -> Result<Value> {
        // 注意：平台真实参数是 `day`（不是 search_time）；同时带上 search_time 兜底
        let q = vec![
            ("day".into(), date.to_string()),
            ("search_time".into(), date.to_string()),
            ("tenant".into(), self.cfg.tenant_code.clone()),
        ];
        self.get("/v2/course-live/get-my-course-day", &q).await
    }

    pub async fn my_month(&self, month: &str) -> Result<Value> {
        let q = vec![
            ("month".into(), month.to_string()),
            ("search_time".into(), month.to_string()),
            ("tenant".into(), self.cfg.tenant_code.clone()),
        ];
        self.get("/v2/course-live/get-my-course-month", &q)
            .await
    }

    pub async fn course_detail(&self, course_id: &str) -> Result<Value> {
        let q = vec![("course_id".into(), course_id.to_string())];
        self.get("/v3/multi-search/get-course-detail", &q).await
    }

    pub async fn play_data(&self, course_id: &str, sub_id: &str) -> Result<Value> {
        let q = vec![
            ("course_id".into(), course_id.to_string()),
            ("sub_id".into(), sub_id.to_string()),
            ("tenant".into(), self.cfg.tenant_code.clone()),
        ];
        self.get("/v3/graduate/get-play-data", &q).await
    }

    pub async fn screen_stream(
        &self,
        course_id: &str,
        sub_id: &str,
        stream_id: &str,
    ) -> Result<Value> {
        let q = vec![
            ("course_id".into(), course_id.to_string()),
            ("sub_id".into(), sub_id.to_string()),
            ("stream_id".into(), stream_id.to_string()),
        ];
        self.get("/index.php/v2/meta/getscreenstream", &q).await
    }

    /// 课程场次详情（含真实可播放 m3u8：data.live_url.output / output_student / output_tts）
    pub async fn sub_info(&self, course_id: &str, sub_id: &str) -> Result<Value> {
        let q = vec![
            ("course_id".into(), course_id.to_string()),
            ("sub_id".into(), sub_id.to_string()),
        ];
        self.get("/v3/portal-home-setting/get-sub-info", &q).await
    }

    /// 语音识别全文（平台 AI 转写结果）
    pub async fn trans_result(&self, sub_id: &str) -> Result<Value> {
        let q = vec![
            ("sub_id".into(), sub_id.to_string()),
            ("format".into(), "json".into()),
        ];
        self.get("/v3/web-socket/search-trans-result", &q).await
    }

    /// 课件 PPT 列表（回放/直播通用，pptnote 服务）
    pub async fn ppt_list(&self, course_id: &str, sub_id: &str) -> Result<Value> {
        let q = vec![
            ("course_id".into(), course_id.to_string()),
            ("sub_id".into(), sub_id.to_string()),
            ("page".into(), "1".into()),
            ("per_page".into(), "500".into()),
        ];
        self.get("/pptnote/v1/schedule/search-ppt", &q).await
    }

    /// 电视墙：随机/全部教室流列表（每个房间带 stream_url m3u8）
    pub async fn rand_rooms(&self, page: u32, page_size: u32) -> Result<Value> {
        let url = format!(
            "{}?page={}&pageSize={}",
            self.url("/v2/course-query/get-rand-room-stream"),
            page,
            page_size
        );
        let resp = self
            .http
            .post(&url)
            .header("authorization", format!("Bearer {}", self.token()))
            .header("accept", "application/json")
            .json(&serde_json::json!({"rand_addr": "1"}))
            .send()
            .await?;
        let text = resp.text().await.unwrap_or_default();
        serde_json::from_str::<Value>(&text)
            .map_err(|e| anyhow!("解析房间列表失败: {} 原文:{}", e, truncate(&text, 200)))
    }

    /// 固定选中的教室流（预留能力，供后续置顶教室功能复用）
    #[allow(dead_code)]
    pub async fn diy_rooms(&self, ids: &[String]) -> Result<Value> {
        let url = format!(
            "{}?page=1&pageSize={}",
            self.url("/v2/course-query/get-diy-room-stream"),
            ids.len().max(1)
        );
        let resp = self
            .http
            .post(&url)
            .header("authorization", format!("Bearer {}", self.token()))
            .json(&serde_json::json!({"diy_addr": ids}))
            .send()
            .await?;
        let text = resp.text().await.unwrap_or_default();
        serde_json::from_str::<Value>(&text).map_err(|e| anyhow!("解析失败: {}", e))
    }

    pub async fn user_simple(&self) -> Result<Value> {
        self.get("/userapi/v1/infosimple", &[]).await
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "…"
    }
}

// ---------------- 流地址容错解析 ----------------

fn is_media(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.starts_with("http") && (l.contains(".m3u8") || l.contains(".flv") || l.contains(".mp4") || l.contains("m3u8"))
}

/// 从 get-sub-info 响应中提取机位（真实结构：data.live_url.output / output_student / output_tts；
/// 回放：data.video_list[*].preview_url）
pub fn cameras_from_sub_info(v: &Value, quality: &str) -> Vec<Camera> {
    let mut out = Vec::new();
    let data = v.get("data").unwrap_or(v);
    if let Some(live) = data.get("live_url").filter(|x| !x.is_null()) {
        if let Some(u) = pick_stream(live.get("output"), quality) {
            out.push(Camera {
                key: "teacher".into(),
                label: "主画面(教师)".into(),
                url: u,
                source: "sub_info.live_url.output".into(),
            });
        }
        if let Some(u) = pick_stream(live.get("output_student"), quality) {
            out.push(Camera {
                key: "student".into(),
                label: "学生机位".into(),
                url: u,
                source: "sub_info.live_url.output_student".into(),
            });
        }
        if let Some(u) = pick_stream(live.get("output_tts"), quality) {
            out.push(Camera {
                key: "screen".into(),
                label: "屏幕/同屏".into(),
                url: u,
                source: "sub_info.live_url.output_tts".into(),
            });
        }
    }
    // 回放：video_list（对象或数组）
    if let Some(vl) = data.get("video_list") {
        let items: Vec<&Value> = match vl {
            Value::Array(a) => a.iter().collect(),
            Value::Object(m) => m.values().collect(),
            _ => vec![],
        };
        for it in items {
            let url = it
                .get("preview_url")
                .and_then(|x| x.as_str())
                .filter(|s| s.starts_with("http"));
            if let Some(u) = url {
                let ty = it.get("type").map(|x| x.to_string()).unwrap_or_default();
                let (key, label) = match ty.as_str() {
                    "3" => ("teacher", "主画面(教师)"),
                    "4" => ("student", "学生机位"),
                    _ => ("screen", "屏幕/板书"),
                };
                out.push(Camera {
                    key: key.into(),
                    label: label.into(),
                    url: u.to_string(),
                    source: "sub_info.video_list".into(),
                });
            }
        }
    }
    // 若既无 live_url 也无 video_list，退回通用扫描
    if out.is_empty() {
        out = extract_from_sub_content(v);
    }
    dedup(out)
}

fn pick_stream(obj: Option<&Value>, quality: &str) -> Option<String> {
    let o = obj?;
    let order: [&str; 4] = match quality {
        "720" => ["m3u8_lhd", "m3u8", "m3u8_lsd", "flv_lhd"],
        "worst" => ["m3u8_lsd", "m3u8", "m3u8_lhd", "flv_lsd"],
        "1080" => ["m3u8", "m3u8_lhd", "m3u8_lsd", "flv"],
        _ => ["m3u8", "m3u8_lhd", "m3u8_lsd", "flv"],
    };
    for k in order {
        if let Some(s) = o.get(k).and_then(|x| x.as_str()) {
            if s.starts_with("http") {
                return Some(s.to_string());
            }
        }
    }
    // 任意 m3u8*
    if let Value::Object(m) = o {
        for (k, val) in m {
            if k.contains("m3u8") {
                if let Some(s) = val.as_str() {
                    if s.starts_with("http") {
                        return Some(s.to_string());
                    }
                }
            }
        }
    }
    None
}

/// 从 sub_content（JSON 字符串或对象）抽取机位。
pub fn extract_from_sub_content(sub: &Value) -> Vec<Camera> {
    let mut out = Vec::new();
    walk_media(sub, "$", &mut out);
    dedup(out)
}

fn walk_media(v: &Value, path: &str, out: &mut Vec<Camera>) {
    match v {
        Value::Object(map) => {
            // 优先识别 stream_m3u8 / stream_play
            let stream_name = map
                .get("stream_name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let stream_type = map
                .get("type")
                .or_else(|| map.get("stream_type"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            for k in ["stream_m3u8", "stream_play"] {
                if let Some(u) = map.get(k).and_then(|x| x.as_str()) {
                    if is_media(u) {
                        let key = classify(&stream_name, &stream_type, path);
                        out.push(Camera {
                            label: label_for(&key),
                            key,
                            url: u.to_string(),
                            source: "sub_content".into(),
                        });
                    }
                }
            }
            for (k, child) in map {
                let np = format!("{}.{}", path, k);
                if let Some(s) = child.as_str() {
                    if is_media(s) {
                        let key = classify(k, "", &np);
                        out.push(Camera {
                            label: label_for(&key),
                            key,
                            url: s.to_string(),
                            source: "sub_content".into(),
                        });
                    } else if s.trim_start().starts_with('{') || s.trim_start().starts_with('[') {
                        // sub_content 常以 JSON 字符串内嵌，递归展开
                        if let Ok(parsed) = serde_json::from_str::<Value>(s) {
                            walk_media(&parsed, &np, out);
                        }
                    }
                } else {
                    walk_media(child, &np, out);
                }
            }
        }
        Value::Array(arr) => {
            for (i, c) in arr.iter().enumerate() {
                walk_media(c, &format!("{}[{}]", path, i), out);
            }
        }
        _ => {}
    }
}

fn classify(name: &str, ty: &str, path: &str) -> String {
    let s = format!("{} {} {}", name, ty, path).to_ascii_lowercase();
    if s.contains("teacher") || s.contains("main") || s.contains("lecturer") || s.contains("主讲") {
        "teacher".into()
    } else if s.contains("student") || s.contains("audience") || s.contains("学生") {
        "student".into()
    } else if s.contains("screen")
        || s.contains("board")
        || s.contains("ppt")
        || s.contains("slide")
        || s.contains("tts")
        || s.contains("板书")
        || s.contains("屏幕")
    {
        "screen".into()
    } else {
        "extra".into()
    }
}

fn label_for(key: &str) -> String {
    match key {
        "teacher" => "主画面(教师)".into(),
        "screen" => "屏幕/板书".into(),
        "student" => "学生机位".into(),
        _ => "其他流".into(),
    }
}

fn dedup(mut v: Vec<Camera>) -> Vec<Camera> {
    let mut seen = std::collections::HashSet::new();
    v.retain(|c| seen.insert(c.url.clone()));
    // 给重复 key 追加序号
    let mut counts = std::collections::HashMap::new();
    for c in v.iter_mut() {
        let n = counts.entry(c.key.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            c.key = format!("{}_{}", c.key, n);
            c.label = format!("{} #{}", c.label, n);
        }
    }
    v
}

/// 提取 meta 引用（stream_id）
pub fn extract_stream_refs(sub: &Value) -> Vec<(String, String)> {
    let mut refs = Vec::new();
    walk_refs(sub, &mut refs);
    refs
}

fn walk_refs(v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(map) => {
            if let Some(id) = map.get("stream_id") {
                let sid = match id {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                };
                if !sid.is_empty() {
                    out.push((sid, classify(
                        map.get("stream_name").and_then(|x| x.as_str()).unwrap_or(""),
                        map.get("stream_type").and_then(|x| x.as_str()).unwrap_or(""),
                        "",
                    )));
                }
            }
            for (_, c) in map {
                walk_refs(c, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|c| walk_refs(c, out)),
        _ => {}
    }
}
