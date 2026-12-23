//! 数据模型：课程、机位、任务、设置、会话、转写索引。

use serde::{Deserialize, Serialize};

/// 课程 / 直播 / 回放 通用条目
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Course {
    #[serde(default)]
    pub course_id: String,
    #[serde(default)]
    pub sub_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub teacher: String,
    #[serde(default)]
    pub college: String,
    #[serde(default)]
    pub room: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub quantum: String,
    #[serde(default)]
    pub quantum_time: String,
    #[serde(default)]
    pub status_label: String,
    #[serde(default)]
    pub live: bool,
    #[serde(default)]
    pub sub_title: String,
    /// 场次状态码（平台 sub_status）：1=直播中 2=未开始 3=已结束(回放生成中) 4/6=可回放
    #[serde(default)]
    pub sub_status: String,
    /// 归一化状态：live / upcoming / generating / ready / ended
    #[serde(default)]
    pub state: String,
    /// 回放是否已生成（video_list[].preview_url 非空）
    #[serde(default)]
    pub replay_ready: bool,
    /// 原始 JSON，便于接口记录/调试
    #[serde(default)]
    pub raw: serde_json::Value,
}

/// 一个机位（一路流）
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Camera {
    pub key: String,   // teacher / screen / student / extra
    pub label: String, // 主画面 / 屏幕板书 / 学生机位
    pub url: String,   // m3u8 或 flv
    pub source: String, // sub_content / getscreenstream / play-data
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TaskKind {
    #[default]
    Record,
    Download,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Queued,
    Running,
    Stopping,
    Done,
    Failed,
    Cancelled,
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Queued
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct TaskState {
    pub id: String,
    pub kind: TaskKind,
    pub status: TaskStatus,
    pub course_id: String,
    pub sub_id: String,
    pub title: String,
    pub camera_key: String,
    pub camera_label: String,
    pub url: String,
    pub output_path: String,
    pub bytes: u64,
    pub segments: u64,
    pub total_segments: u64,
    pub progress: f64, // 0..100，直播时为 -1（不定长）
    pub message: String,
    pub error: String,
    pub started_at: String,
    pub finished_at: String,
    #[serde(default)]
    pub log: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub tenant_code: String,
    pub forward: String,
    /// ffmpeg 可执行文件路径；空则自动探测 PATH
    pub ffmpeg_path: String,
    /// 录制分段（秒），0 表示不分段
    pub segment_seconds: u64,
    /// 并发分片数
    pub concurrency: usize,
    /// 默认清晰度偏好：best / 1080 / 720 / worst
    pub quality: String,
    /// 转写命令模板，占位符 {input} {outdir} {model}；空表示未配置
    pub asr_command: String,
    /// 转写模型名（传给命令模板）
    pub asr_model: String,
    /// 是否优先在线识别（未实现时忽略）
    pub asr_online: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tenant_code: "21".into(),
            forward: "https://classroom.guet.edu.cn/".into(),
            ffmpeg_path: String::new(),
            segment_seconds: 0,
            concurrency: 6,
            quality: "best".into(),
            asr_command: String::new(),
            asr_model: "base".into(),
            asr_online: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Credentials {
    pub username: String,
    pub password: String,
    pub saved_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct TranscriptIndex {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub srt_path: String,
    pub md_path: String,
    pub vtt_path: String,
    pub created_at: String,
    pub segments: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Session {
    pub jwt: String,
    pub username: String,
    pub saved_at: String,
}
