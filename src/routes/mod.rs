//! HTTP 路由层入口：统一错误类型、路由表装配与对外重导出。

mod auth;
mod courses;
mod media_api;
mod rooms;
mod system;
mod tasks;
mod util;

use crate::state::AppState;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;

pub use courses::selftest_map;
pub use rooms::warm_rooms;

pub struct AppError(pub anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": self.0.to_string()})),
        )
            .into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(e: E) -> Self {
        AppError(e.into())
    }
}

pub type ApiResult = Result<Json<Value>, AppError>;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        // 认证与会话
        .route("/api/health", get(auth::health))
        .route("/api/login", post(auth::login))
        .route("/api/login/browser", post(auth::login_browser))
        .route("/api/login/browser/status", get(auth::login_browser_status))
        .route("/api/login/token", post(auth::login_token))
        .route("/api/logout", post(auth::logout))
        .route("/api/session", get(auth::session_info))
        .route("/api/me", get(auth::me))
        // 课程与课表
        .route("/api/courses", get(courses::courses))
        .route("/api/today", get(courses::courses))
        .route("/api/my-courses", get(courses::my_courses))
        .route("/api/my-courses/month", get(courses::my_month))
        .route("/api/courses/month", get(courses::courses_month))
        // 播放、语音识别与课件 PPT
        .route("/api/play/:course_id/:sub_id", get(media_api::play))
        .route("/api/asr", get(media_api::asr_json))
        .route("/api/asr/txt", get(media_api::asr_txt))
        .route("/api/ppt", get(media_api::ppt))
        // 教室点播（电视墙）
        .route("/api/rooms", get(rooms::list_rooms))
        // 录制 / 下载 / 本地转写任务
        .route("/api/record", post(tasks::record))
        .route("/api/download", post(tasks::download))
        .route("/api/tasks", get(tasks::list_tasks))
        .route("/api/tasks/:id", get(tasks::get_task))
        .route("/api/tasks/:id/stop", post(tasks::stop_task))
        .route("/api/transcribe", post(tasks::transcribe))
        .route("/api/transcripts", get(tasks::list_transcripts))
        .route("/api/transcript/:id", get(tasks::get_transcript))
        // 系统设置、诊断与反代
        .route("/api/settings", get(system::get_settings).post(system::set_settings))
        .route("/api/raw", get(system::raw_proxy))
        .route("/api/hls", get(system::hls_proxy))
        .route("/api/diag", get(system::diag))
        .with_state(state)
}
