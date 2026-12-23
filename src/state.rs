//! 应用全局共享状态：配置、平台客户端、本地存储、任务调度与会话持久化。

use crate::client::api::ApiClient;
use crate::client::cas::CasClient;
use crate::config::Config;
use crate::core::store::Store;
use crate::core::tasks::TaskManager;
use crate::models::Session;
use serde_json::Value;
use std::sync::{Arc, RwLock};
use std::time::Instant;

pub struct AppState {
    pub cfg: Config,
    pub api: ApiClient,
    pub store: RwLock<Store>,
    pub tasks: TaskManager,
    pub cas_http: reqwest::Client,
    pub media_http: reqwest::Client,
    pub session: RwLock<Option<Session>>,
    /// 教室点播全量缓存：(抓取时间, 去重后的房间列表)
    pub rooms_cache: tokio::sync::Mutex<Option<(Instant, Vec<Value>)>>,
}

impl AppState {
    /// 初始化运行时目录、恢复本地会话与历史任务、构建 HTTP 客户端。
    pub fn init(cfg: Config) -> anyhow::Result<Arc<Self>> {
        for d in [
            cfg.data_dir.clone(),
            cfg.recordings_dir(),
            cfg.replays_dir(),
            cfg.transcripts_dir(),
        ] {
            std::fs::create_dir_all(&d)?;
        }

        let mut store = Store::load(cfg.state_file());
        store.db.settings.tenant_code = cfg.tenant_code.clone();
        store.db.settings.forward = cfg.forward.clone();
        if std::env::var("GUET_SEG_CONCURRENCY").is_ok() {
            store.db.settings.concurrency = cfg.segment_concurrency.clamp(1, 16);
        }

        let api = ApiClient::new(cfg.clone());

        // 恢复上次会话
        let mut session: Option<Session> = None;
        if let Ok(text) = std::fs::read_to_string(cfg.session_file()) {
            if let Ok(sess) = serde_json::from_str::<Session>(&text) {
                if !sess.jwt.is_empty() {
                    api.set_token(&sess.jwt);
                    session = Some(sess);
                }
            }
        }

        // 恢复已持久化的历史任务（将重启前未结束任务归一化为已取消）
        let tasks = TaskManager::new();
        if !store.db.tasks.is_empty() {
            tasks.restore(store.db.tasks.clone());
        }

        let cas_http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(cfg.http_timeout_sec))
            .build()?;
        let media_http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0 Safari/537.36")
            .build()?;

        Ok(Arc::new(Self {
            cfg,
            api,
            store: RwLock::new(store),
            tasks,
            cas_http,
            media_http,
            session: RwLock::new(session),
            rooms_cache: tokio::sync::Mutex::new(None),
        }))
    }

    /// 统一保存会话到内存、ApiClient 与 data/session.json。
    pub fn save_session(&self, jwt: String, username: String) -> Session {
        self.api.set_token(&jwt);
        let sess = Session {
            jwt,
            username,
            saved_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };
        let _ = std::fs::create_dir_all(&self.cfg.data_dir);
        let _ = std::fs::write(
            self.cfg.session_file(),
            serde_json::to_string_pretty(&sess).unwrap_or_default(),
        );
        *self.session.write().unwrap() = Some(sess.clone());
        sess
    }

    /// 统一清除会话（内存 + ApiClient + data/session.json）。
    pub fn clear_session(&self) {
        self.api.set_token("");
        *self.session.write().unwrap() = None;
        let _ = std::fs::remove_file(self.cfg.session_file());
    }

    /// 后台自动续期：有已保存账密且当前无 token 时尝试重新登录。
    pub fn spawn_auto_relogin(self: &Arc<Self>) {
        let state = Arc::clone(self);
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            loop {
                let creds = {
                    let st = state.store.read().unwrap();
                    if !state.api.has_token() {
                        st.db.credentials.clone()
                    } else {
                        None
                    }
                };
                if let Some(creds) = creds {
                    let cas = CasClient {
                        http: &state.cas_http,
                        cfg: &state.cfg,
                    };
                    match cas.login(&creds.username, &creds.password).await {
                        Ok(jwt) => {
                            state.save_session(jwt, creds.username);
                            tracing::info!("自动登录成功，JWT 已更新");
                        }
                        Err(e) => tracing::warn!("自动登录失败: {}", e),
                    }
                }
                tokio::time::sleep(std::time::Duration::from_secs(600)).await;
            }
        });
    }
}
