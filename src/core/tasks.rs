//! 任务表：录制/下载任务状态与取消信号。

use crate::models::{TaskState, TaskStatus};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

#[derive(Clone, Default)]
pub struct TaskManager {
    pub tasks: Arc<RwLock<HashMap<String, TaskState>>>,
    pub stops: Arc<RwLock<HashMap<String, Arc<AtomicBool>>>>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, t: TaskState) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        self.stops.write().unwrap().insert(t.id.clone(), stop.clone());
        self.tasks.write().unwrap().insert(t.id.clone(), t);
        stop
    }

    pub fn restore(&self, saved: Vec<TaskState>) {
        let mut tasks = self.tasks.write().unwrap();
        for mut t in saved {
            if matches!(
                t.status,
                TaskStatus::Running | TaskStatus::Queued | TaskStatus::Stopping
            ) {
                t.status = TaskStatus::Cancelled;
                if t.message.is_empty() || t.message == "运行中" {
                    t.message = "服务重启已中断".into();
                }
            }
            tasks.insert(t.id.clone(), t);
        }
    }

    pub fn get(&self, id: &str) -> Option<TaskState> {
        self.tasks.read().unwrap().get(id).cloned()
    }

    pub fn list(&self) -> Vec<TaskState> {
        let mut v: Vec<TaskState> = self.tasks.read().unwrap().values().cloned().collect();
        v.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        v
    }

    pub fn update<F: FnOnce(&mut TaskState)>(&self, id: &str, f: F) {
        if let Some(t) = self.tasks.write().unwrap().get_mut(id) {
            f(t);
        }
    }

    pub fn log(&self, id: &str, msg: &str) {
        let ts = chrono::Local::now().format("%H:%M:%S").to_string();
        self.update(id, |t| {
            t.log.push(format!("[{}] {}", ts, msg));
            if t.log.len() > 300 {
                let drain = t.log.len() - 300;
                t.log.drain(0..drain);
            }
        });
    }

    pub fn cancel(&self, id: &str) -> bool {
        let stops = self.stops.read().unwrap();
        if let Some(flag) = stops.get(id) {
            flag.store(true, Ordering::Relaxed);
            drop(stops);
            self.update(id, |t| {
                if t.status == TaskStatus::Running || t.status == TaskStatus::Queued {
                    t.status = TaskStatus::Stopping;
                }
            });
            true
        } else {
            false
        }
    }

    #[allow(dead_code)]
    pub fn is_stopped(&self, id: &str) -> bool {
        self.stops
            .read()
            .unwrap()
            .get(id)
            .map(|f| f.load(Ordering::Relaxed))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_normalizes_unfinished_tasks() {
        let mgr = TaskManager::new();
        let saved = vec![
            TaskState {
                id: "t-run".into(),
                status: TaskStatus::Running,
                started_at: "2026-12-23 10:00:00".into(),
                ..Default::default()
            },
            TaskState {
                id: "t-done".into(),
                status: TaskStatus::Done,
                started_at: "2026-12-23 09:00:00".into(),
                ..Default::default()
            },
        ];
        mgr.restore(saved);
        assert_eq!(mgr.get("t-run").unwrap().status, TaskStatus::Cancelled);
        assert_eq!(mgr.get("t-run").unwrap().message, "服务重启已中断");
        assert_eq!(mgr.get("t-done").unwrap().status, TaskStatus::Done);
    }

    #[test]
    fn cancel_marks_running_task_stopping() {
        let mgr = TaskManager::new();
        let stop = mgr.insert(TaskState {
            id: "t1".into(),
            status: TaskStatus::Running,
            ..Default::default()
        });
        assert!(mgr.cancel("t1"));
        assert!(stop.load(Ordering::Relaxed));
        assert!(mgr.is_stopped("t1"));
        assert_eq!(mgr.get("t1").unwrap().status, TaskStatus::Stopping);
    }
}
