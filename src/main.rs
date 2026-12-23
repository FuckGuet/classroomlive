//! 桂电智慧课堂本地客户端
//! axum + tokio 单文件可执行，静态前端由后端托管。

mod client;
mod config;
mod core;
mod models;
mod routes;
mod selftest;
mod state;

use crate::config::Config;
use crate::state::AppState;
use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "classroomlive=info,tower_http=warn".into()),
        )
        .init();

    let cfg = Config::from_env();

    // 离线端到端自测模式
    if std::env::args().any(|a| a == "--selftest") {
        selftest::run().await?;
        return Ok(());
    }

    let state = AppState::init(cfg.clone())?;
    state.spawn_auto_relogin();

    // 启动后预热教室点播缓存（首次请求不再等十几秒）
    {
        let st = state.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            routes::warm_rooms(&st).await;
            tracing::info!("教室点播缓存预热完成");
        });
    }

    let web_dir = std::env::var("GUET_WEB_DIR").unwrap_or_else(|_| "web".to_string());
    let files_dir = cfg.data_dir.clone();

    let app = Router::new()
        .merge(routes::router(state.clone()))
        .nest_service("/files", ServeDir::new(files_dir))
        .fallback_service(
            ServeDir::new(&web_dir).fallback(ServeFile::new(format!("{}/index.html", web_dir))),
        );

    let addr = format!("127.0.0.1:{}", cfg.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!();
    println!("  桂电智慧课堂 · 本地客户端");
    println!("  ─────────────────────────────────────────");
    println!("  已启动:   http://{}", addr);
    println!("  站点:     {}", cfg.origin);
    println!("  租户:     {}", cfg.tenant_code);
    println!("  数据目录: {}", cfg.data_dir.display());
    println!("  登录状态: {}", if state.api.has_token() { "已登录(会话已恢复)" } else { "未登录" });
    println!("  按 Ctrl+C 退出");
    println!();

    axum::serve(listener, app).await?;
    Ok(())
}
