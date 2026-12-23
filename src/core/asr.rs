//! 语音转写：把 srt 转成 md / vtt，并可调用外部命令（faster-whisper / whisper.cpp）。
//!
//! 设计：
//! - 若设置了 asr_command（含占位符 {input} / {outdir} / {model} / {lang}），
//!   先 ffmpeg 抽音轨为 wav，再执行命令，期望 {outdir} 下产出 .srt；
//! - 若未配置命令，返回明确状态（status=disabled），不影响其它功能；
//! - 解析 .srt 为 [{start,end,text}]，同时输出 markdown（带时间戳）与 vtt。

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

fn parse_time(s: &str) -> f64 {
    // 00:00:01,200
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return 0.0;
    }
    let h: f64 = parts[0].parse().unwrap_or(0.0);
    let m: f64 = parts[1].parse().unwrap_or(0.0);
    let sec: f64 = parts[2].parse().unwrap_or(0.0);
    h * 3600.0 + m * 60.0 + sec
}

pub fn parse_srt(text: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    let blocks: Vec<&str> = text.split("\n\n").collect();
    for b in blocks {
        let lines: Vec<&str> = b.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.len() < 2 {
            continue;
        }
        let tline = lines.iter().find(|l| l.contains("-->"));
        let tline = match tline {
            Some(t) => *t,
            None => continue,
        };
        let mut it = tline.split("-->");
        let a = it.next().unwrap_or("").trim();
        let b2 = it.next().unwrap_or("").trim().split(' ').next().unwrap_or("");
        let (start, end) = (parse_time(a), parse_time(b2));
        let text_idx = lines.iter().position(|l| l.contains("-->")).unwrap() + 1;
        let body = lines[text_idx..].join(" ").trim().to_string();
        if !body.is_empty() {
            out.push(Segment { start, end, text: body });
        }
    }
    out
}

fn fmt_srt(t: f64) -> String {
    let ms = (t * 1000.0).round() as u64;
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let frac = ms % 1000;
    format!("{:02}:{:02}:{:02},{:03}", h, m, s, frac)
}

fn fmt_vtt(t: f64) -> String {
    fmt_srt(t).replace(',', ".")
}

pub fn to_srt(segs: &[Segment]) -> String {
    let mut s = String::new();
    for (i, seg) in segs.iter().enumerate() {
        s.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            fmt_srt(seg.start),
            fmt_srt(seg.end),
            seg.text
        ));
    }
    s
}

pub fn to_vtt(segs: &[Segment]) -> String {
    let mut s = String::from("WEBVTT\n\n");
    for seg in segs {
        s.push_str(&format!(
            "{} --> {}\n{}\n\n",
            fmt_vtt(seg.start),
            fmt_vtt(seg.end),
            seg.text
        ));
    }
    s
}

pub fn to_markdown(title: &str, segs: &[Segment]) -> String {
    let mut s = format!("# {} 转写全文\n\n", title);
    for seg in segs {
        let mm = (seg.start as u64) / 60;
        let ss = (seg.start as u64) % 60;
        s.push_str(&format!("- `{:02}:{:02}` {}\n", mm, ss, seg.text));
    }
    s
}

/// 抽音轨（需要 ffmpeg）
pub async fn extract_audio(ffmpeg: &str, input: &Path, wav: &Path) -> Result<()> {
    let status = tokio::process::Command::new(ffmpeg)
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(input)
        .args(["-ar", "16000", "-ac", "1", "-f", "wav"])
        .arg(wav)
        .status()
        .await
        .map_err(|e| anyhow!("启动 ffmpeg 失败: {}", e))?;
    if !status.success() {
        return Err(anyhow!("抽音轨失败（退出码 {:?}）", status.code()));
    }
    Ok(())
}

/// 执行用户配置的转写命令模板
pub async fn run_command(
    template: &str,
    input: &Path,
    outdir: &Path,
    model: &str,
) -> Result<()> {
    std::fs::create_dir_all(outdir)?;
    let cmdline = template
        .replace("{input}", &input.display().to_string())
        .replace("{outdir}", &outdir.display().to_string())
        .replace("{model}", model)
        .replace("{lang}", "zh");
    // Windows 下用 cmd /C 执行整串
    #[cfg(windows)]
    let status = tokio::process::Command::new("cmd")
        .arg("/C")
        .arg(&cmdline)
        .status()
        .await?;
    #[cfg(not(windows))]
    let status = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(&cmdline)
        .status()
        .await?;
    if !status.success() {
        return Err(anyhow!("转写命令失败（退出码 {:?}）", status.code()));
    }
    Ok(())
}

pub fn find_srt(dir: &Path) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().map(|x| x.eq_ignore_ascii_case("srt")).unwrap_or(false) {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_roundtrip_and_exports() {
        let sample = "1\n00:00:01,250 --> 00:00:03,500\n你好同学\n\n2\n00:01:05,000 --> 00:01:08,000\n极限定义\n\n";
        let segs = parse_srt(sample);
        assert_eq!(segs.len(), 2);
        let srt = to_srt(&segs);
        assert!(srt.contains("00:00:01,250 --> 00:00:03,500"));
        assert!(srt.contains("00:01:05,000 --> 00:01:08,000"));
        let reparsed = parse_srt(&srt);
        assert_eq!(reparsed.len(), 2);
        assert_eq!(reparsed[1].text, "极限定义");
        let vtt = to_vtt(&segs);
        assert!(vtt.starts_with("WEBVTT"));
        let md = to_markdown("高数", &segs);
        assert!(md.contains("`01:05` 极限定义"));
    }
}
