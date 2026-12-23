//! 路由共享小工具：JSON 转换、时间格式化、文件名清理与字节数格式化。

use chrono::TimeZone;
use serde_json::Value;

pub fn get_arr<'a>(v: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    v.get(key).and_then(|x| x.as_array())
}

pub fn data_node(v: &Value) -> &Value {
    v.get("data").unwrap_or(v)
}

pub fn json_to_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

pub fn trim_hm(v: Option<&Value>) -> String {
    let s = v.map(json_to_str).unwrap_or_default();
    if s.len() >= 5 {
        s[..5].to_string()
    } else {
        s
    }
}

pub fn epoch_date(ts: i64) -> String {
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn hm(ts: i64) -> String {
    chrono::Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|d| d.format("%H:%M").to_string())
        .unwrap_or_default()
}

pub fn sanitize(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    if s.trim().is_empty() {
        s = "untitled".into();
    }
    s.chars().take(60).collect()
}

pub fn jwt_preview(jwt: &str) -> String {
    if jwt.len() <= 24 {
        jwt.to_string()
    } else {
        format!("{}…({} chars)", &jwt[..24], jwt.len())
    }
}

pub fn now_str() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn fmt_bytes(b: u64) -> String {
    let b = b as f64;
    if b > 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} GB", b / 1024.0 / 1024.0 / 1024.0)
    } else if b > 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0)
    } else if b > 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{:.0} B", b)
    }
}
