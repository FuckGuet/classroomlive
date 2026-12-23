//! 全局静态配置：平台地址、目录、超时。
//! 所有地址均来自 https://classroom.guet.edu.cn/static/config.js 的公开配置项，
//! 并可用环境变量覆盖（便于换租户/换部署）。

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    /// 站点根，例如 https://classroom.guet.edu.cn
    pub origin: String,
    /// CAS 服务根，例如 https://cas.guet.edu.cn/authserver
    pub cas_base: String,
    /// casapi 根（本项目 CAS 回调入口）
    pub casapi_base: String,
    /// 租户 ID（config.js TENANT_ID = 21）
    pub tenant_code: String,
    /// 登录成功后回跳地址
    pub forward: String,
    /// 数据目录（data/）
    pub data_dir: PathBuf,
    /// 监听端口
    pub port: u16,
    /// HTTP 超时秒
    pub http_timeout_sec: u64,
    /// 并发分片下载数
    pub segment_concurrency: usize,
}

impl Config {
    pub fn from_env() -> Self {
        let origin = env_or("GUET_ORIGIN", "https://classroom.guet.edu.cn");
        let cas_base = env_or("GUET_CAS_BASE", "https://cas.guet.edu.cn/authserver");
        let casapi_base = env_or("GUET_CASAPI_BASE", "https://classroom.guet.edu.cn/casapi");
        let tenant_code = env_or("GUET_TENANT_CODE", "21");
        let forward = env_or("GUET_FORWARD", "https://classroom.guet.edu.cn/");
        let data_dir = std::env::var("GUET_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data"));
        let port = std::env::var("PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8321u16);
        let http_timeout_sec = std::env::var("GUET_HTTP_TIMEOUT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(30u64);
        let segment_concurrency = std::env::var("GUET_SEG_CONCURRENCY")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(6usize);
        Self {
            origin,
            cas_base,
            casapi_base,
            tenant_code,
            forward,
            data_dir,
            port,
            http_timeout_sec,
            segment_concurrency,
        }
    }

    pub fn recordings_dir(&self) -> PathBuf {
        self.data_dir.join("recordings")
    }
    pub fn replays_dir(&self) -> PathBuf {
        self.data_dir.join("replays")
    }
    pub fn transcripts_dir(&self) -> PathBuf {
        self.data_dir.join("transcripts")
    }
    pub fn state_file(&self) -> PathBuf {
        self.data_dir.join("state.json")
    }
    pub fn session_file(&self) -> PathBuf {
        self.data_dir.join("session.json")
    }

    /// courseapi 根
    pub fn courseapi(&self) -> String {
        format!("{}/courseapi", self.origin)
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}
