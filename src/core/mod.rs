//! 本地核心引擎层（无 HTTP 耦合）：持久化、任务调度、HLS 拉流、本地转写。

pub mod asr;
pub mod media;
pub mod store;
pub mod tasks;
