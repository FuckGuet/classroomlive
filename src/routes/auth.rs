//! 认证与会话路由：健康检查、CAS 密码登录、浏览器 CDP 取票、JWT 导入与退出。

use super::util::{jwt_preview, now_str};
use super::{ApiResult, AppError};
use crate::client::browser_login;
use crate::client::cas::CasClient;
use crate::models::Credentials;
use crate::state::AppState;
use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

pub async fn health(State(s): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "origin": s.cfg.origin,
        "tenant": s.cfg.tenant_code,
        "logged_in": s.api.has_token(),
    }))
}

#[derive(Deserialize)]
pub struct LoginReq {
    username: String,
    password: String,
    #[serde(default)]
    save: bool,
}

pub async fn login(State(s): State<Arc<AppState>>, Json(req): Json<LoginReq>) -> ApiResult {
    let cas = CasClient {
        http: &s.cas_http,
        cfg: &s.cfg,
    };
    let jwt = cas
        .login(&req.username, &req.password)
        .await
        .map_err(|e| AppError(anyhow::anyhow!(e.to_string())))?;
    s.save_session(jwt.clone(), req.username.clone());
    if req.save {
        let mut st = s.store.write().unwrap();
        st.db.credentials = Some(Credentials {
            username: req.username.clone(),
            password: req.password.clone(),
            saved_at: now_str(),
        });
        st.save();
    }
    Ok(Json(json!({
        "ok": true,
        "username": req.username,
        "jwt": jwt_preview(&jwt),
    })))
}

#[derive(Deserialize)]
pub struct TokenReq {
    jwt: String,
    #[serde(default)]
    username: String,
}

pub async fn login_token(State(s): State<Arc<AppState>>, Json(req): Json<TokenReq>) -> ApiResult {
    let jwt = req.jwt.trim().to_string();
    if jwt.is_empty() {
        return Err(AppError(anyhow::anyhow!("jwt 为空")));
    }
    s.save_session(jwt.clone(), req.username);
    Ok(Json(json!({"ok": true, "jwt": jwt_preview(&jwt)})))
}

pub async fn login_browser(State(s): State<Arc<AppState>>) -> ApiResult {
    let port = browser_login::launch(&s.cfg).await?;
    Ok(Json(json!({
        "ok": true,
        "port": port,
        "tip": "已打开浏览器，请在窗口内完成登录/多因子验证，成功后会自动登录"
    })))
}

pub async fn login_browser_status(State(s): State<Arc<AppState>>) -> ApiResult {
    match browser_login::capture_jwt(browser_login::CDP_PORT).await {
        Ok(Some(jwt)) => {
            s.save_session(jwt.clone(), String::new());
            Ok(Json(json!({"ok": true, "logged_in": true, "jwt": jwt_preview(&jwt)})))
        }
        Ok(None) => Ok(Json(json!({"ok": true, "logged_in": false, "note": "等待浏览器完成登录"}))),
        Err(e) => Ok(Json(json!({"ok": false, "logged_in": false, "note": e.to_string()}))),
    }
}

pub async fn logout(State(s): State<Arc<AppState>>) -> Json<Value> {
    s.clear_session();
    Json(json!({"ok": true}))
}

pub async fn session_info(State(s): State<Arc<AppState>>) -> Json<Value> {
    let sess = s.session.read().unwrap().clone();
    Json(json!({
        "logged_in": s.api.has_token(),
        "username": sess.as_ref().map(|x| x.username.clone()).unwrap_or_default(),
        "jwt": sess.as_ref().map(|x| jwt_preview(&x.jwt)).unwrap_or_default(),
        "saved_at": sess.as_ref().map(|x| x.saved_at.clone()).unwrap_or_default(),
    }))
}

pub async fn me(State(s): State<Arc<AppState>>) -> ApiResult {
    let v = s.api.user_simple().await?;
    Ok(Json(v))
}
