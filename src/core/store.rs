//! 本地持久化：data/state.json（课程缓存、任务历史、设置、凭据、转写索引）。
//! 采用 JSON 而非 SQLite，避免引入需要 C 编译器的依赖，单文件可迁移。

use crate::models::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Db {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub credentials: Option<Credentials>,
    #[serde(default)]
    pub course_cache: Vec<Course>,
    #[serde(default)]
    pub transcripts: Vec<TranscriptIndex>,
    #[serde(default)]
    pub tasks: Vec<TaskState>,
}

impl Default for Db {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            credentials: None,
            course_cache: Vec::new(),
            transcripts: Vec::new(),
            tasks: Vec::new(),
        }
    }
}

pub struct Store {
    pub path: PathBuf,
    pub db: Db,
}

impl Store {
    pub fn load(path: PathBuf) -> Self {
        let db = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Db>(&s).ok())
            .unwrap_or_default();
        Self { path, db }
    }

    /// 原子写：先写 .tmp 再 rename，避免半截文件。
    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(&self.db) {
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }
}
