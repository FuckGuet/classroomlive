//! 浏览器辅助登录：启动一个带远程调试端口的 Chrome/Edge 打开 CAS 登录页，
//! 用户在浏览器里完成登录（含 MFA），后端通过 CDP `Storage.getCookies`
//! 自动读取 classroom 域下的 `_token`，提取 JWT —— 用户无需手动复制。

use crate::config::Config;
use anyhow::{anyhow, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;

pub const CDP_PORT: u16 = 9333;

pub fn find_browser() -> Option<String> {
    if let Ok(p) = std::env::var("CHROME_PATH") {
        if std::path::Path::new(&p).exists() {
            return Some(p);
        }
    }
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ];
    for c in candidates {
        if std::path::Path::new(c).exists() {
            return Some(c.to_string());
        }
    }
    None
}

async fn cdp_alive(port: u16) -> bool {
    reqwest::get(format!("http://127.0.0.1:{}/json/version", port))
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

/// 启动浏览器（若已有调试实例则复用），返回端口
pub async fn launch(cfg: &Config) -> Result<u16> {
    if cdp_alive(CDP_PORT).await {
        return Ok(CDP_PORT);
    }
    let exe = find_browser().ok_or_else(|| {
        anyhow!("未找到 Chrome/Edge，可设置环境变量 CHROME_PATH 指向浏览器 exe")
    })?;
    // Chrome 要求 --user-data-dir 为非默认目录，且相对路径会被忽略 → 用绝对路径
    let base = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(&cfg.data_dir);
    let profile = base.join("chrome-cas");
    std::fs::create_dir_all(&profile)?;
    let profile_abs = std::fs::canonicalize(&profile).unwrap_or(profile.clone());
    let url = format!(
        "{}/index.php?r=auth/login&forward={}&tenant_code={}",
        cfg.casapi_base,
        urlencoding::encode(&cfg.forward),
        urlencoding::encode(&cfg.tenant_code)
    );
    tokio::process::Command::new(exe)
        .arg(format!("--remote-debugging-port={}", CDP_PORT))
        .arg(format!("--user-data-dir={}", profile_abs.display()))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-gpu",
            "--new-window",
        ])
        .arg(url)
        .spawn()
        .map_err(|e| anyhow!("启动浏览器失败: {}", e))?;

    for _ in 0..40 {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        if cdp_alive(CDP_PORT).await {
            return Ok(CDP_PORT);
        }
    }
    Err(anyhow!("浏览器调试端口未就绪"))
}

/// 尝试从浏览器 cookie 中抓取 JWT；未登录返回 Ok(None)
pub async fn capture_jwt(port: u16) -> Result<Option<String>> {
    let version: Value = reqwest::get(format!("http://127.0.0.1:{}/json/version", port))
        .await?
        .json()
        .await?;
    let ws_url = version
        .get("webSocketDebuggerUrl")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("未取得 webSocketDebuggerUrl"))?
        .to_string();

    let (mut ws, _) = tokio_tungstenite::connect_async(&ws_url)
        .await
        .map_err(|e| anyhow!("连接 CDP 失败: {}", e))?;
    ws.send(Message::Text(
        r#"{"id":1,"method":"Storage.getCookies","params":{}}"#.into(),
    ))
    .await?;

    let mut jwt: Option<String> = None;
    for _ in 0..20 {
        let msg = match tokio::time::timeout(std::time::Duration::from_secs(2), ws.next()).await {
            Ok(Some(Ok(m))) => m,
            _ => continue,
        };
        if let Message::Text(t) = msg {
            let j: Value = match serde_json::from_str(&t) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if j.get("id").and_then(|v| v.as_i64()) == Some(1) {
                if let Some(cookies) = j
                    .get("result")
                    .and_then(|r| r.get("cookies"))
                    .and_then(|c| c.as_array())
                {
                    for c in cookies {
                        let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let domain = c.get("domain").and_then(|v| v.as_str()).unwrap_or("");
                        if name == "_token" && domain.contains("guet.edu.cn") {
                            let val = c.get("value").and_then(|v| v.as_str()).unwrap_or("");
                            let decoded = urlencoding::decode(val)
                                .map(|s| s.to_string())
                                .unwrap_or_else(|_| val.to_string());
                            if let Some(found) = crate::client::cas::extract_jwt(&decoded) {
                                jwt = Some(found);
                            }
                        }
                    }
                }
                break;
            }
        }
    }
    let _ = ws.close(None).await;
    Ok(jwt)
}
