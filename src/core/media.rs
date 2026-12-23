//! HLS 拉流：主/媒体播放列表解析、分片下载、AES-128 解密、直播录制、ffmpeg 合流。

use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub struct MediaPlaylist {
    pub segments: Vec<String>,
    pub key_uri: Option<String>,
    pub key_iv: Option<Vec<u8>>,
    pub init: Option<String>,
    pub target_duration: f64,
    pub media_sequence: u64,
    pub is_master: bool,
    pub variants: Vec<(u64, String)>,
}

fn absolute(base: &str, rel: &str) -> String {
    url::Url::parse(base)
        .ok()
        .and_then(|b| b.join(rel).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| rel.to_string())
}

fn parse_attrs(line: &str) -> std::collections::HashMap<String, String> {
    let mut m = std::collections::HashMap::new();
    let body = line
        .splitn(2, ':')
        .nth(1)
        .unwrap_or("")
        .to_string();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut parts = Vec::new();
    for ch in body.chars() {
        match ch {
            '"' => {
                depth ^= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    parts.push(cur);
    for p in parts {
        if let Some(i) = p.find('=') {
            m.insert(p[..i].trim().to_uppercase(), p[i + 1..].trim().trim_matches('"').to_string());
        }
    }
    m
}

pub fn parse_playlist(text: &str, base: &str) -> MediaPlaylist {
    let mut pl = MediaPlaylist::default();
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.starts_with("#EXT-X-STREAM-INF") {
            pl.is_master = true;
            let attrs = parse_attrs(line);
            let bw = attrs
                .get("BANDWIDTH")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            // 下一非注释行为 variant url
            let mut j = i + 1;
            while j < lines.len() && (lines[j].is_empty() || lines[j].starts_with('#')) {
                j += 1;
            }
            if j < lines.len() {
                pl.variants.push((bw, absolute(base, lines[j])));
            }
            i = j + 1;
            continue;
        }
        if line.starts_with("#EXT-X-KEY") {
            let attrs = parse_attrs(line);
            if attrs.get("METHOD").map(|m| m != "NONE").unwrap_or(false) {
                pl.key_uri = attrs.get("URI").map(|u| absolute(base, u));
                if let Some(iv) = attrs.get("IV") {
                    pl.key_iv = parse_iv(iv);
                }
            }
            i += 1;
            continue;
        }
        if line.starts_with("#EXT-X-MAP") {
            let attrs = parse_attrs(line);
            if let Some(u) = attrs.get("URI") {
                pl.init = Some(absolute(base, u));
            }
            i += 1;
            continue;
        }
        if let Some(v) = line.strip_prefix("#EXT-X-TARGETDURATION:") {
            pl.target_duration = v.trim().parse().unwrap_or(2.0);
            i += 1;
            continue;
        }
        if let Some(v) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            pl.media_sequence = v.trim().parse().unwrap_or(0);
            i += 1;
            continue;
        }
        if !line.is_empty() && !line.starts_with('#') {
            pl.segments.push(absolute(base, line));
        }
        i += 1;
    }
    pl
}

fn parse_iv(s: &str) -> Option<Vec<u8>> {
    let h = s.trim().trim_start_matches("0x").trim_start_matches("0X");
    if h.len() != 32 {
        return None;
    }
    let mut v = Vec::with_capacity(16);
    let mut i = 0;
    while i < 32 {
        let byte = u8::from_str_radix(&h[i..i + 2], 16).ok()?;
        v.push(byte);
        i += 2;
    }
    Some(v)
}

pub async fn fetch_text(http: &reqwest::Client, url: &str) -> Result<String> {
    let resp = http.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("HTTP {} @ {}", resp.status(), url));
    }
    Ok(resp.text().await?)
}

/// 若是主列表，按清晰度偏好挑选 variant；返回媒体列表地址
pub async fn resolve_variant(
    http: &reqwest::Client,
    url: &str,
    quality: &str,
) -> Result<String> {
    let text = fetch_text(http, url).await?;
    let pl = parse_playlist(&text, url);
    if !pl.is_master {
        return Ok(url.to_string());
    }
    if pl.variants.is_empty() {
        return Err(anyhow!("主播放列表无 variant"));
    }
    let mut sorted = pl.variants.clone();
    sorted.sort_by_key(|(bw, _)| *bw);
    let chosen: Option<(u64, String)> = match quality {
        "worst" => sorted.first().cloned(),
        "1080" => pick_near(&sorted, 5_000_000).or_else(|| sorted.last().cloned()),
        "720" => pick_near(&sorted, 2_500_000).or_else(|| sorted.last().cloned()),
        _ => sorted.last().cloned(),
    };
    let chosen = chosen.map(|(_, u)| u).unwrap();
    // variant 可能还是主列表（少见），再解一层
    let t2 = fetch_text(http, &chosen).await.unwrap_or_default();
    let p2 = parse_playlist(&t2, &chosen);
    if p2.is_master && !p2.variants.is_empty() {
        let mut s2 = p2.variants.clone();
        s2.sort_by_key(|(bw, _)| *bw);
        return Ok(s2.last().map(|(_, u)| u.clone()).unwrap());
    }
    Ok(chosen)
}

fn pick_near(sorted: &[(u64, String)], target: u64) -> Option<(u64, String)> {
    sorted
        .iter()
        .min_by_key(|(bw, _)| (*bw as i64 - target as i64).abs())
        .cloned()
}

async fn fetch_key(http: &reqwest::Client, uri: &str) -> Result<[u8; 16]> {
    let bytes = http.get(uri).send().await?.bytes().await?;
    if bytes.len() < 16 {
        return Err(anyhow!("AES key 长度不足"));
    }
    let mut k = [0u8; 16];
    k.copy_from_slice(&bytes[..16]);
    Ok(k)
}

fn decrypt_segment(data: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Result<Vec<u8>> {
    use aes::Aes128;
    use cbc::Decryptor;
    use cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
    type Dec = Decryptor<Aes128>;
    let pt = Dec::new(key.into(), iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(data)
        .map_err(|e| anyhow!("AES 解密失败: {:?}", e))?;
    Ok(pt)
}

fn iv_for(seq_index: u64, base_seq: u64, explicit: &Option<Vec<u8>>) -> [u8; 16] {
    if let Some(iv) = explicit {
        if iv.len() == 16 {
            let mut a = [0u8; 16];
            a.copy_from_slice(iv);
            return a;
        }
    }
    let n = base_seq + seq_index;
    let mut a = [0u8; 16];
    a[8..16].copy_from_slice(&n.to_be_bytes());
    a
}

async fn download_one(http: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let resp = http.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("分片 HTTP {} @ {}", resp.status(), url));
    }
    Ok(resp.bytes().await?.to_vec())
}

/// 下载一个 VOD 媒体列表为单一 .ts（并发分片，按序拼接，AES-128 解密）
pub async fn download_vod<F>(
    http: &reqwest::Client,
    media_url: &str,
    out_ts: &Path,
    concurrency: usize,
    mut on_progress: F,
) -> Result<(u64, u64)>
where
    F: FnMut(u64, u64, u64),
{
    let text = fetch_text(http, media_url).await?;
    let pl = parse_playlist(&text, media_url);
    if pl.segments.is_empty() {
        return Err(anyhow!("媒体列表无分片"));
    }
    let total = pl.segments.len() as u64;
    let key = match &pl.key_uri {
        Some(u) => Some(fetch_key(http, u).await?),
        None => None,
    };

    let mut ordered: Vec<Option<Vec<u8>>> = vec![None; pl.segments.len()];
    let sem = Arc::new(tokio::sync::Semaphore::new(concurrency.max(1)));
    let mut tasks = Vec::new();
    for (idx, seg) in pl.segments.iter().cloned().enumerate() {
        let sem = sem.clone();
        let http = http.clone();
        let base_seq = pl.media_sequence;
        let iv = pl.key_iv.clone();
        let key = key;
        tasks.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let raw = download_one(&http, &seg).await?;
            let data = if let Some(k) = key {
                let ivb = iv_for(idx as u64, base_seq, &iv);
                decrypt_segment(&raw, &k, &ivb)?
            } else {
                raw
            };
            Ok::<_, anyhow::Error>((idx, data))
        }));
    }

    let mut bytes_total = 0u64;
    let mut done = 0u64;
    // 用 buffer_unordered 边完成边写不行（需按序），这里 join 后按序写
    for t in tasks {
        let (idx, data) = t.await??;
        bytes_total += data.len() as u64;
        ordered[idx] = Some(data);
        done += 1;
        on_progress(done, total, bytes_total);
    }

    if let Some(parent) = out_ts.parent() {
        std::fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut f = std::fs::File::create(out_ts)?;
    if let Some(init) = &pl.init {
        if let Ok(b) = download_one(http, init).await {
            f.write_all(&b)?;
        }
    }
    for (idx, chunk) in ordered.into_iter().enumerate() {
        let data = chunk.ok_or_else(|| anyhow!("分片 {} 缺失", idx))?;
        f.write_all(&data)?;
    }
    f.flush()?;
    Ok((bytes_total, total))
}

/// 直播录制：轮询媒体列表，持续追新分片写入 .ts，直到 stop 置位。
pub async fn record_live<F>(
    http: &reqwest::Client,
    media_url: &str,
    out_ts: &Path,
    stop: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<(u64, u64)>
where
    F: FnMut(u64, u64, u64),
{
    if let Some(parent) = out_ts.parent() {
        std::fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut f = std::fs::File::create(out_ts)?;
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut bytes_total = 0u64;
    let mut seg_count = 0u64;
    let mut key_cache: Option<([u8; 16], String)> = None;
    let mut idle = 0;

    while !stop.load(Ordering::Relaxed) {
        let text = match fetch_text(http, media_url).await {
            Ok(t) => t,
            Err(e) => {
                on_progress(seg_count, 0, bytes_total);
                tracing::warn!("拉取直播列表失败: {}", e);
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                idle += 1;
                if idle > 40 {
                    return Err(anyhow!("直播列表连续失败，已停止"));
                }
                continue;
            }
        };
        let pl = parse_playlist(&text, media_url);
        let mut wrote = false;
        for (idx, seg) in pl.segments.iter().enumerate() {
            if seen.contains(seg) {
                continue;
            }
            let raw = match download_one(http, seg).await {
                Ok(b) => b,
                Err(_) => break,
            };
            let data = if let Some(uri) = &pl.key_uri {
                let key = match &key_cache {
                    Some((k, u)) if u == uri => *k,
                    _ => {
                        let k = fetch_key(http, uri).await?;
                        key_cache = Some((k, uri.clone()));
                        k
                    }
                };
                let ivb = iv_for(idx as u64, pl.media_sequence, &pl.key_iv);
                decrypt_segment(&raw, &key, &ivb).unwrap_or(raw)
            } else {
                raw
            };
            bytes_total += data.len() as u64;
            seg_count += 1;
            f.write_all(&data)?;
            f.flush()?;
            seen.insert(seg.clone());
            wrote = true;
            on_progress(seg_count, 0, bytes_total);
        }
        if wrote {
            idle = 0;
        } else {
            idle += 1;
        }
        let wait = if pl.target_duration > 0.0 {
            (pl.target_duration * 0.9).clamp(2.0, 6.0)
        } else {
            3.0
        };
        tokio::time::sleep(std::time::Duration::from_secs_f64(wait)).await;
        if stop.load(Ordering::Relaxed) {
            break;
        }
    }
    f.flush()?;
    Ok((bytes_total, seg_count))
}

/// 用 ffmpeg 把 .ts 合流为 mp4；无 ffmpeg 则保留 .ts
pub async fn remux_to_mp4(ffmpeg: &str, ts: &Path) -> Result<PathBuf> {
    let mp4 = ts.with_extension("mp4");
    let status = tokio::process::Command::new(ffmpeg)
        .arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(ts)
        .arg("-c")
        .arg("copy")
        .arg("-movflags")
        .arg("+faststart")
        .arg(&mp4)
        .status()
        .await
        .map_err(|e| anyhow!("启动 ffmpeg 失败: {}", e))?;
    if !status.success() {
        return Err(anyhow!("ffmpeg 合流失败（退出码 {:?}）", status.code()));
    }
    Ok(mp4)
}

pub async fn find_ffmpeg(configured: &str) -> Option<String> {
    if !configured.is_empty() {
        return Some(configured.to_string());
    }
    let out = tokio::process::Command::new("ffmpeg")
        .arg("-version")
        .output()
        .await
        .ok()?;
    if out.status.success() {
        Some("ffmpeg".to_string())
    } else {
        None
    }
}

