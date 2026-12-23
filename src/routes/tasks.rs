//! 录制、下载、任务管理与本地 Whisper 转写路由。

use super::util::{fmt_bytes, json_to_str, now_str, sanitize};
use super::{ApiResult, AppError};
use crate::client::api;
use crate::core::{asr, media};
use crate::models::{TaskKind, TaskState, TaskStatus, TranscriptIndex};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Deserialize)]
pub struct TaskReq {
    course_id: String,
    sub_id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    camera_key: String,
    #[serde(default)]
    camera_label: String,
    /// 可显式传 url（前端已解析），否则后端重新解析
    #[serde(default)]
    url: String,
}

async fn resolve_url(
    state: &Arc<AppState>,
    req: &TaskReq,
) -> anyhow::Result<(String, String, String)> {
    if !req.url.is_empty() {
        return Ok((
            req.url.clone(),
            req.camera_key.clone(),
            req.camera_label.clone(),
        ));
    }
    let quality = state.store.read().unwrap().db.settings.quality.clone();
    let mut sub_status = String::new();
    let mut cams = match state.api.sub_info(&req.course_id, &req.sub_id).await {
        Ok(info) => {
            sub_status = info
                .get("data")
                .and_then(|d| d.get("sub_status"))
                .map(json_to_str)
                .unwrap_or_default();
            api::cameras_from_sub_info(&info, &quality)
        }
        Err(_) => Vec::new(),
    };
    if cams.is_empty() {
        let detail = state.api.course_detail(&req.course_id).await?;
        cams = api::extract_from_sub_content(&detail);
        if cams.is_empty() {
            let refs = api::extract_stream_refs(&detail);
            for (sid, _k) in refs {
                if let Ok(resp) = state.api.screen_stream(&req.course_id, &req.sub_id, &sid).await {
                    cams.extend(api::extract_from_sub_content(&resp));
                }
            }
        }
    }
    if cams.is_empty() {
        if let Ok(pd) = state.api.play_data(&req.course_id, &req.sub_id).await {
            cams.extend(api::extract_from_sub_content(&pd));
        }
    }
    let cam = if req.camera_key.is_empty() {
        cams.first().cloned()
    } else {
        cams.iter()
            .find(|c| c.key == req.camera_key || c.key.starts_with(&req.camera_key))
            .cloned()
            .or_else(|| cams.first().cloned())
    };
    match cam {
        Some(c) => Ok((c.url, c.key, c.label)),
        None => {
            if sub_status == "3" {
                Err(anyhow::anyhow!("该场次回放生成中，暂不可下载，请稍后再试"))
            } else if sub_status == "2" {
                Err(anyhow::anyhow!("课程尚未开始，暂无可用直播信号"))
            } else {
                Err(anyhow::anyhow!("未解析到任何机位地址"))
            }
        }
    }
}

pub async fn record(State(s): State<Arc<AppState>>, Json(req): Json<TaskReq>) -> ApiResult {
    let (url, ckey, clabel) = resolve_url(&s, &req).await?;
    let id = uuid::Uuid::new_v4().to_string();
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let title = if req.title.is_empty() { "未命名".to_string() } else { req.title.clone() };
    let out = s
        .cfg
        .recordings_dir()
        .join(format!("{}_{}_{}.ts", sanitize(&title), ckey, stamp));
    let task = TaskState {
        id: id.clone(),
        kind: TaskKind::Record,
        status: TaskStatus::Running,
        course_id: req.course_id.clone(),
        sub_id: req.sub_id.clone(),
        title,
        camera_key: ckey,
        camera_label: clabel,
        url: url.clone(),
        output_path: out.display().to_string(),
        progress: -1.0,
        started_at: now_str(),
        ..Default::default()
    };
    let stop = s.tasks.insert(task);
    persist_tasks(&s);
    let st = s.clone();
    let tid = id.clone();
    let out2 = out.clone();
    tokio::spawn(async move {
        st.tasks.log(&tid, "开始拉取直播流…");
        let res = media::record_live(&st.media_http, &url, &out2, stop.clone(), |segs, _t, bytes| {
            st.tasks.update(&tid, |t| {
                t.segments = segs;
                t.bytes = bytes;
                t.message = format!("已录 {} 片 / {}", segs, fmt_bytes(bytes));
            });
        })
        .await;
        finish_task(&st, &tid, &out2, res, "录制").await;
    });
    Ok(Json(json!({"ok": true, "task_id": id, "output": out.display().to_string()})))
}

pub async fn download(State(s): State<Arc<AppState>>, Json(req): Json<TaskReq>) -> ApiResult {
    let (url, ckey, clabel) = resolve_url(&s, &req).await?;
    let id = uuid::Uuid::new_v4().to_string();
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let title = if req.title.is_empty() { "未命名".to_string() } else { req.title.clone() };
    let out = s
        .cfg
        .replays_dir()
        .join(format!("{}_{}_{}.ts", sanitize(&title), ckey, stamp));
    let task = TaskState {
        id: id.clone(),
        kind: TaskKind::Download,
        status: TaskStatus::Running,
        course_id: req.course_id.clone(),
        sub_id: req.sub_id.clone(),
        title,
        camera_key: ckey,
        camera_label: clabel,
        url: url.clone(),
        output_path: out.display().to_string(),
        progress: 0.0,
        started_at: now_str(),
        ..Default::default()
    };
    let stop = s.tasks.insert(task);
    persist_tasks(&s);
    // 优先使用设置中保存的分片并发数
    let conc = s
        .store
        .read()
        .unwrap()
        .db
        .settings
        .concurrency
        .clamp(1, 16);
    let st = s.clone();
    let tid = id.clone();
    let out2 = out.clone();
    tokio::spawn(async move {
        st.tasks.log(&tid, &format!("解析回放分片（并发 {}）…", conc));
        let _ = stop;
        let res = media::download_vod(&st.media_http, &url, &out2, conc, |done, total, bytes| {
            st.tasks.update(&tid, |t| {
                t.segments = done;
                t.total_segments = total;
                t.bytes = bytes;
                t.progress = if total > 0 {
                    done as f64 / total as f64 * 100.0
                } else {
                    0.0
                };
                t.message = format!("{}/{} 分片 · {}", done, total, fmt_bytes(bytes));
            });
        })
        .await;
        finish_task(&st, &tid, &out2, res, "下载").await;
    });
    Ok(Json(json!({"ok": true, "task_id": id, "output": out.display().to_string()})))
}

async fn finish_task(
    st: &Arc<AppState>,
    tid: &str,
    out_ts: &std::path::Path,
    res: anyhow::Result<(u64, u64)>,
    what: &str,
) {
    match res {
        Ok((bytes, segs)) => {
            st.tasks.log(tid, &format!("{}完成：{} 分片 / {}", what, segs, fmt_bytes(bytes)));
            let ffmpeg_cfg = {
                let g = st.store.read().unwrap();
                g.db.settings.ffmpeg_path.clone()
            };
            let ff = media::find_ffmpeg(&ffmpeg_cfg).await;
            let mut final_path = out_ts.display().to_string();
            if let Some(ff) = ff {
                st.tasks.log(tid, "ffmpeg 合流为 mp4…");
                match media::remux_to_mp4(&ff, out_ts).await {
                    Ok(mp4) => {
                        st.tasks.log(tid, &format!("已生成 {}", mp4.display()));
                        final_path = mp4.display().to_string();
                        let _ = std::fs::remove_file(out_ts);
                    }
                    Err(e) => st.tasks.log(tid, &format!("合流失败，保留 ts：{}", e)),
                }
            } else {
                st.tasks.log(tid, "未找到 ffmpeg，保留 .ts（可后续用 ffmpeg 转 mp4）");
            }
            st.tasks.update(tid, |t| {
                t.status = TaskStatus::Done;
                t.progress = 100.0;
                t.bytes = bytes;
                t.segments = segs;
                t.output_path = final_path.clone();
                t.finished_at = now_str();
                t.message = "完成".into();
            });
        }
        Err(e) => {
            st.tasks.log(tid, &format!("失败：{}", e));
            st.tasks.update(tid, |t| {
                t.status = TaskStatus::Failed;
                t.error = e.to_string();
                t.finished_at = now_str();
            });
        }
    }
    persist_tasks(st);
}

fn persist_tasks(st: &Arc<AppState>) {
    let snapshot = st.tasks.list();
    let mut s = st.store.write().unwrap();
    s.db.tasks = snapshot.into_iter().take(200).collect();
    s.save();
}

pub async fn list_tasks(State(s): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({"tasks": s.tasks.list()}))
}

pub async fn get_task(State(s): State<Arc<AppState>>, Path(id): Path<String>) -> Json<Value> {
    match s.tasks.get(&id) {
        Some(t) => Json(json!(t)),
        None => Json(json!({"error": "not found"})),
    }
}

pub async fn stop_task(State(s): State<Arc<AppState>>, Path(id): Path<String>) -> Json<Value> {
    let ok = s.tasks.cancel(&id);
    if ok {
        s.tasks.log(&id, "收到停止请求…");
    }
    Json(json!({"ok": ok}))
}

#[derive(Deserialize)]
pub struct TranscribeReq {
    task_id: String,
}

pub async fn transcribe(State(s): State<Arc<AppState>>, Json(req): Json<TranscribeReq>) -> ApiResult {
    let task = s
        .tasks
        .get(&req.task_id)
        .ok_or_else(|| AppError(anyhow::anyhow!("任务不存在")))?;
    let settings = s.store.read().unwrap().db.settings.clone();
    let input = std::path::PathBuf::from(&task.output_path);
    if !input.exists() {
        return Err(AppError(anyhow::anyhow!("输出文件不存在：{}", task.output_path)));
    }
    let outdir = s.cfg.transcripts_dir().join(&task.id);
    std::fs::create_dir_all(&outdir)?;

    let ff = media::find_ffmpeg(&settings.ffmpeg_path)
        .await
        .ok_or_else(|| AppError(anyhow::anyhow!("未找到 ffmpeg，无法抽取音轨")))?;
    let wav = outdir.join("audio.wav");
    asr::extract_audio(&ff, &input, &wav).await?;

    if settings.asr_command.is_empty() {
        return Ok(Json(json!({
            "ok": false,
            "status": "disabled",
            "message": "未配置转写命令。请在设置中填写 asr_command，例如 whisper.cpp：whisper-cli -m {model} -f {input} -osrt -of {outdir}/out",
            "audio": wav.display().to_string(),
        })));
    }
    asr::run_command(&settings.asr_command, &wav, &outdir, &settings.asr_model).await?;
    let srt = asr::find_srt(&outdir)
        .ok_or_else(|| AppError(anyhow::anyhow!("转写命令未产出 .srt")))?;
    let text = std::fs::read_to_string(&srt)?;
    let segs = asr::parse_srt(&text);

    let md = asr::to_markdown(&task.title, &segs);
    let vtt = asr::to_vtt(&segs);
    let md_path = outdir.join("transcript.md");
    let vtt_path = outdir.join("transcript.vtt");
    std::fs::write(&md_path, md)?;
    std::fs::write(&vtt_path, vtt)?;

    let idx = TranscriptIndex {
        id: task.id.clone(),
        task_id: task.id.clone(),
        title: task.title.clone(),
        srt_path: srt.display().to_string(),
        md_path: md_path.display().to_string(),
        vtt_path: vtt_path.display().to_string(),
        created_at: now_str(),
        segments: segs.len(),
    };
    {
        let mut st = s.store.write().unwrap();
        st.db.transcripts.retain(|t| t.id != idx.id);
        st.db.transcripts.push(idx.clone());
        st.save();
    }
    Ok(Json(json!({"ok": true, "segments": segs.len(), "transcript": idx})))
}

pub async fn list_transcripts(State(s): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({"transcripts": s.store.read().unwrap().db.transcripts}))
}

pub async fn get_transcript(State(s): State<Arc<AppState>>, Path(id): Path<String>) -> Json<Value> {
    let t = s
        .store
        .read()
        .unwrap()
        .db
        .transcripts
        .iter()
        .find(|x| x.id == id)
        .cloned();
    match t {
        Some(t) => {
            let srt = std::fs::read_to_string(&t.srt_path).unwrap_or_default();
            let segs = asr::parse_srt(&srt);
            Json(json!({"transcript": t, "segments": segs}))
        }
        None => Json(json!({"error": "not found"})),
    }
}
