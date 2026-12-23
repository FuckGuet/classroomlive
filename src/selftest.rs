//! 离线端到端自测：不依赖真实登录态，验证「列表映射 → 机位解析 → HLS 下载 → 字幕解析」全链路。
//! 用法：classroomlive.exe --selftest

use crate::client::api;
use crate::core::{asr, media};
use axum::Router;
use serde_json::json;
use std::path::PathBuf;
use tower_http::services::ServeDir;

pub async fn run() -> anyhow::Result<()> {
    println!("\n=== classroomlive 离线自测 ===\n");
    let mut pass = 0;
    let mut fail = 0;
    macro_rules! check {
        ($name:expr, $cond:expr, $detail:expr) => {{
            if $cond {
                pass += 1;
                println!("  [PASS] {}  {}", $name, $detail);
            } else {
                fail += 1;
                println!("  [FAIL] {}  {}", $name, $detail);
            }
        }};
    }

    // ---- 1. 列表映射（用真实产品结构的样本） ----
    let list_json = json!({
        "code": 0,
        "list": [{
            "id": 101, "name": "第1时段", "class_begin_time": "08:00:00", "class_end_time": "09:40:00",
            "list": [{
                "course_id": 8888, "sub_id": 6666, "title": "高等数学", "lecturer_name": "张老师",
                "kkxy_name": "数学学院", "room_name": "教1-101", "status_label": "正在直播",
                "sub_title": "第3讲"
            }]
        }]
    });
    let courses = crate::routes::selftest_map(&list_json, "2026-12-23", "101");
    check!(
        "列表映射",
        courses.len() == 1 && courses[0].title == "高等数学" && courses[0].live,
        format!("-> {} 门 / {} / live={}", courses.len(), courses[0].title, courses[0].live)
    );

    // ---- 2. 机位解析（sub_content 内嵌 JSON 字符串） ----
    let sub_content = json!({
        "teacher": { "stream_m3u8": "https://example/x/teacher.m3u8", "stream_name": "teacher" },
        "screen":  { "stream_m3u8": "https://example/x/screen.m3u8", "stream_name": "screen" },
        "student": { "stream_play": "https://example/x/student.m3u8", "stream_name": "student" }
    })
    .to_string();
    let detail = json!({ "code": 0, "data": { "sub_content": sub_content } });
    let cams = api::extract_from_sub_content(&detail);
    let keys: Vec<String> = cams.iter().map(|c| c.key.clone()).collect();
    check!(
        "机位解析",
        cams.len() == 3 && keys.contains(&"teacher".to_string()) && keys.contains(&"screen".to_string()),
        format!("-> {:?}", keys)
    );

    // ---- 3. HLS 下载（本地 HTTP 服务 + 真实分片） ----
    let fx = PathBuf::from("data/selftest/fixtures");
    std::fs::create_dir_all(&fx)?;
    // 造 2 个最小 TS 分片（0x47 同步字节，内容任意）
    let mut seg0 = vec![0x47u8; 188 * 4];
    seg0[4] = b'A';
    let mut seg1 = vec![0x47u8; 188 * 4];
    seg1[4] = b'B';
    std::fs::write(fx.join("seg0.ts"), &seg0)?;
    std::fs::write(fx.join("seg1.ts"), &seg1)?;
    std::fs::write(
        fx.join("media.m3u8"),
        "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:2\n#EXT-X-MEDIA-SEQUENCE:0\n#EXTINF:2.0,\nseg0.ts\n#EXTINF:2.0,\nseg1.ts\n#EXT-X-ENDLIST\n",
    )?;
    std::fs::write(
        fx.join("master.m3u8"),
        "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=2000000\nmedia.m3u8\n",
    )?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let dir = fx.clone();
    let server = tokio::spawn(async move {
        let app = Router::new().fallback_service(ServeDir::new(dir));
        let _ = axum::serve(listener, app).await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let http = reqwest::Client::new();
    let master = format!("http://{}/master.m3u8", addr);
    let media_url = media::resolve_variant(&http, &master, "best").await?;
    check!("主列表解 variant", media_url.ends_with("media.m3u8"), format!("-> {}", media_url));

    let out_ts = PathBuf::from("data/selftest/out.ts");
    let mut progress_calls = 0usize;
    let res = media::download_vod(&http, &media_url, &out_ts, 2, |done, total, bytes| {
        progress_calls += 1;
        let _ = (done, total, bytes);
    })
    .await;
    match res {
        Ok((bytes, segs)) => {
            let exists = out_ts.exists();
            let size = std::fs::metadata(&out_ts).map(|m| m.len()).unwrap_or(0);
            check!(
                "HLS 下载合并",
                segs == 2 && exists && size as u64 == bytes && bytes > 0,
                format!("-> {} 分片 / {} 字节 / 进度回调 {} 次", segs, bytes, progress_calls)
            );
        }
        Err(e) => check!("HLS 下载合并", false, format!("-> 错误 {}", e)),
    }

    // ---- 4. 字幕解析（srt → srt/md/vtt） ----
    let srt = "1\n00:00:01,000 --> 00:00:03,000\n同学们好\n\n2\n00:01:05,500 --> 00:01:08,000\n这节课讲极限\n\n";
    let segs = asr::parse_srt(srt);
    let roundtrip = asr::to_srt(&segs);
    let vtt = asr::to_vtt(&segs);
    let md = asr::to_markdown("高数", &segs);
    check!(
        "字幕解析",
        segs.len() == 2 && roundtrip.contains("-->") && vtt.starts_with("WEBVTT") && md.contains("01:05"),
        format!("-> {} 段 / srt {}B / vtt {}B / md {}B", segs.len(), roundtrip.len(), vtt.len(), md.len())
    );

    server.abort();
    println!("\n=== 结果：{} 通过 / {} 失败 ===\n", pass, fail);
    if fail > 0 {
        anyhow::bail!("自测存在失败项");
    }
    Ok(())
}
