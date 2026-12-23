# 架构说明（docs/architecture.md）

## 总览

单一 Rust 可执行文件（`axum` + `tokio`），启动后同时提供 REST API 与静态前端；数据落本地
`data/`。无数据库依赖（JSON 持久化，避免 SQLite 的 C 编译依赖），无 Node 运行时依赖。

```
浏览器  ──HTTP──▶  axum Router (127.0.0.1)
                     ├── /api/*           业务路由层（src/routes/）
                     ├── /files/*         本地录制/回放/字幕静态下载（tower-http ServeDir）
                     └── /  /app.js ...    前端静态资源（web/ 目录，ES Modules）
                              │
                              ├── state.rs         AppState（会话/历史任务恢复/自动续期）
                              ├── client/          外部平台适配层
                              │   ├── cas.rs       CAS 登录（Apereo，AES 密码、OAuth2、MFA）
                              │   ├── api.rs       课程平台 courseapi 客户端 + 流字段容错解析
                              │   └── browser_login.rs  Chrome+CDP 自动取票
                              ├── core/            本地引擎层（无 HTTP 耦合）
                              │   ├── media.rs     HLS：主/媒体列表、AES-128 解密、并发分片、合流
                              │   ├── tasks.rs     任务表（状态/进度/取消信号/重启恢复）
                              │   ├── asr.rs       字幕：srt/md/vtt 互转与外部转写命令调用
                              │   └── store.rs     data/state.json 原子持久化
                              └── selftest.rs      离线端到端自检（--selftest）
```

## 关键数据流

### 登录
1. `GET {casapi}/index.php?r=auth/login` → 跟跳到 `cas.guet.edu.cn/authserver/login`。
2. 解析登录页 `execution` / `pwdEncryptSalt`，`checkNeedCaptcha.htl` 判断验证码。
3. `AES-128-CBC( random64+password, salt, randomIV ) → Base64` 作为 `password` 提交。
4. 若进 MFA：先试 `login?service=…&skipTmpReAuth=true` 直接取票；否则尝试「认证密码」因子。
5. 回调链在 `classroom.guet.edu.cn` 种下 `_token`，正则捞出 JWT，缓存到内存 + `data/session.json`。

### 列表
- `quantum_id=0` 探路取 5 个时段，再并发按各时段 `id` 取课程，映射为 `Course`，写入 `state.json` 缓存。

### 播放地址
- 主入口 `get-sub-info` → `data.live_url.{output,output_student,output_tts}.{m3u8,m3u8_lhd,m3u8_lsd}`。
- 回放取 `video_list[*].preview_url`；兜底 `getscreenstream`（RTC，`/live/<sid>.m3u8`）、
  `multi-search/get-course-detail`、研究生 `get-play-data`。

### 录制 / 下载
- 下载（VOD）：解析媒体列表 → 并发下载分片（`Semaphore`）→ 按序拼接写 `.ts`；有 AES-128 时逐片解密。
- 录制（Live）：循环轮询媒体列表，用 URL 集合去重追新分片，边下边写；`AtomicBool` 停止信号。
- 结束后若有 `ffmpeg`：`ffmpeg -c copy` 合流为 `.mp4`（`+faststart`）；否则保留 `.ts`（仍可用播放器播）。

### 转写
- `ffmpeg` 抽 16k 单声道 wav → 执行设置里的 `asr_command`（占位符 `{input}{outdir}{model}{lang}`）
  → 读取产出的 `.srt` → 生成 `transcript.md` / `.srt` / `.vtt`，前端按时间戳点击跳转。

## 目录

```
classroomlive/
├── src/                 后端
│   ├── main.rs          启动入口
│   ├── state.rs         全局状态与会话/任务恢复
│   ├── config.rs        配置
│   ├── models.rs        数据模型
│   ├── selftest.rs      离线自检
│   ├── client/          api.rs / cas.rs / browser_login.rs
│   ├── core/            store.rs / tasks.rs / media.rs / asr.rs
│   └── routes/          mod.rs / util.rs / auth.rs / courses.rs / media_api.rs / rooms.rs / tasks.rs / system.rs
├── web/                 前端（index.html / style.css / app.js / hls.min.js / js/*.js / js/views/*.js）
├── docs/                api-notes.md / architecture.md / evidence-live.txt
├── tools/gen_authorization.py
├── data/                运行时（gitignore）
│   ├── state.json       设置/凭据/课程缓存/任务/字幕索引
│   ├── session.json     JWT（仅本机）
│   ├── recordings/      直播录制
│   ├── replays/         回放下载
│   └── transcripts/<task_id>/  audio.wav / out.srt / transcript.md / .vtt
└── Cargo.toml
```

## 并发与稳健性

- 分片下载用 `tokio::sync::Semaphore` 控并发（默认 6，可在设置调整）。
- 任务状态用 `RwLock<HashMap>`，进度回调直接写；停止用 `Arc<AtomicBool>`。
- 所有 JSON 持久化采用「写 .tmp 再 rename」原子替换。
- 解析流地址为容错扫描：任意层级的 `stream_m3u8`/`stream_play`/内嵌 JSON 字符串都能命中。

## 依赖

`axum 0.7` / `tokio` / `reqwest(schannel)` / `serde_json` / `aes+cbc` / `tower-http`。
`ffmpeg` 仅用于「TS→MP4 合流」与「抽音轨」，缺失时降级为保留 `.ts` 并提示。
