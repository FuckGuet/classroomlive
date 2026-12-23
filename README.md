# 桂电智慧课堂 · 本地客户端

桂林电子科技大学「智慧课堂」本地客户端：浏览今日课程 / 我的课程 / 历史回放，多机位 HLS 播放，直播录制与回放下载，回放转文字。**Rust 单可执行 + 内嵌 Web UI**，只监听 `127.0.0.1`，文件全部落本机。

## 功能

- **CAS 登录**：学号/密码走学校统一认证（Apereo CAS，AES 密码加密 + OAuth2 回调），自动保存 JWT，失效可自动重登；支持浏览器自动取票与手动导入 JWT。
- **列表与搜索**：今日课程（全校当日课程）、我的课程（仅本人所选课程）、历史回放；三个页面均支持**模糊搜索**（课程名 / 老师 / 教室 / 学院 / 时段，空格分词多关键词 AND）。
- **暗/浅双主题与现代 App Shell**：左侧可折叠导航栏 + 移动端抽屉顶栏，默认深色（可一键切换浅色并记忆），骨架屏、Toast 通知栈、全局快捷键（`/` 聚焦搜索、`Esc` 逐层关闭）。
- **我的课程（周课表 / 日列表）**：支持 Mon–Sun `08:00–22:00` 周课表网格（**重叠课程自动分栏**、**当前时间红线**、吸顶表头），与日列表一键切换。
- **教室点播（电视墙）**：可浏览全校教室，**每间列出全部机位**（教师/学生…）可用性胶囊，支持「仅看有信号」筛选与完整分页（上一页 / 页码 / 下一页 / 加载更多追加）；有流可直接播放/录制，未推流机位标「未推流」且不可点。
- **演播室播放器**：教师 / 学生 / 屏幕（同屏）底部机位胶囊切换，支持倍速与画中画；切换前自动探测各机位信号；右侧三栏 Tab（语音识别全文检索与 TXT 导出 / 课件 PPT 缩略图与**站内大图灯箱左右翻页** / 本地字幕），播放进度自动高亮对应字幕段。
- **直播录制与回放下载**：选定机位后台并发录制/下载（并发数可在设置中调整 1–16），支持重启后自动恢复历史任务（中断任务归一化为「已取消」），任务中心状态中文化、可折叠日志、输出路径一键复制。
- **语音识别全文（平台自带 ASR）**：播放页「语音识别」Tab 可直接拉平台 AI 转写，支持关键词检索、点击跳转播放、**导出 TXT**（可选带时间戳 `[HH:MM:SS]` 或纯全文）。
- **课件 PPT**：播放页「课件 PPT」Tab 加载该场次全部 PPT 缩略图（直播/回放通用），点击打开站内大图灯箱，支持左右翻页与新窗口打开原图。
- **转文字（本地 ASR）**：对下载文件做本地语音识别（faster-whisper / whisper.cpp），输出带时间戳的 markdown + srt + vtt，网页点击字幕跳转播放进度。
- **本地数据**：`data/state.json`（设置/凭据/缓存/任务/字幕索引），文件落盘 `data/recordings`、`data/replays`、`data/transcripts`。
- **测试与自检**：`cargo test` 单元测 + `classroomlive.exe --selftest` 离线跑通「列表映射 → 机位解析 → HLS 下载 → 字幕解析」。

## 构建

```bash
# 需要 Rust 1.75+（本机验证 rustc 1.100）
cargo build            # 调试版（0 编译警告）
cargo build --release  # 发布版
cargo test             # 单元测试
.\target\debug\classroomlive.exe --selftest  # 离线端到端自检
```

产物：`target/debug/classroomlive.exe`（或 `target/release/classroomlive.exe`）。

## 启动

```bash
./target/debug/classroomlive.exe        # 默认 http://127.0.0.1:8321
# 或指定端口 / 目录
PORT=9000 GUET_DATA_DIR=./data ./classroomlive
```

启动后终端打印：

```
  桂电智慧课堂 · 本地客户端
  ─────────────────────────────────────────
  已启动:   http://127.0.0.1:8321
  站点:     https://classroom.guet.edu.cn
  租户:     21
  数据目录: data
  登录状态: 未登录
  按 Ctrl+C 退出
```

浏览器打开该地址即可。

## 使用流程

1. **登录**：
   - 推荐点主卡片 **「启动浏览器登录」**：程序会打开一个 Chrome 窗口到学校 CAS，你在窗口里完成登录（含多因子验证）后，程序通过 CDP 自动读取 `_token` 交换 JWT 并登录，**无需手动复制**；等待时可点「停止检测」。
   - 次级 Tab 提供 **「CAS 账号密码」**（若账号被强制多因子，会提示改用浏览器登录）与 **「手动导入 JWT」**。
   - 左侧导航栏底部常驻 **主题切换**、**「切换」**（支持「← 返回工作台」）与 **「退出」**。
2. **浏览**：侧栏切到「今日课程」或「历史回放」，使用状态统计胶囊（全部 / 直播中 / 可回放 / 生成中 / 未开始）、日期步进器（前一天 / 今天 / 后一天）、时段筛选胶囊与模糊搜索框筛选课程；「我的课程」支持周课表 / 日列表切换。
3. **教室点播**：侧栏切到「教室点播」，可按教学楼/教室号检索、勾选「仅看有信号」、翻页或加载更多追加。
4. **演播室播放**：点卡片「播放 / 机位」打开演播室弹窗 → 底部机位胶囊切换（教师 / 学生 / 屏幕），右上角可调倍速或画中画；右侧三栏 Tab 使用「语音识别」「课件 PPT（点击看灯箱大图）」「本地字幕」。
5. **录制 / 下载**：在课程/教室卡片或播放弹窗点击「录制」/「下载」；在「任务中心」筛选状态、展开日志、复制输出路径或停止任务（侧栏会实时显示进行中任务角标）。
6. **转文字**：任务完成后点「本地转文字」（需先在设置配好 `asr_command` 与 `ffmpeg`），完成后可在播放弹窗「本地字幕」Tab 点击跳转。
7. **设置与诊断**：双栏布局，左侧配置 `ffmpeg` 路径、默认清晰度、分片并发（1–16，即时生效）、转写命令与模型；右侧查看运行环境状态与数据目录（支持一键复制）。

## ffmpeg（可选但推荐）

录制/下载先得到 `.ts`；检测到 `ffmpeg` 时自动合流为 `.mp4`。
- 未安装：功能照常，产物为 `.ts`（可用 VLC / PotPlayer 播放，或后续手动 `ffmpeg -i in.ts -c copy out.mp4`）。
- 安装后：在「设置 → ffmpeg 路径」填入，或放入 PATH。

## 转写配置示例

设置 → 转写命令模板（占位符 `{input} {outdir} {model} {lang}`）：

```text
# whisper.cpp
whisper-cli -m {model} -f {input} -osrt -of {outdir}/out

# faster-whisper（python 环境）
python -m faster_whisper {input} --model {model} --output_dir {outdir} --output_format srt
```

## 说明

- **今日课程 / 我的课程差异**：「今日课程」展示全校当日课程，与个人选课无关；「我的课程」仅返回当前账号本人选课/加入的场次。个别课程若设置先修或非公开限制，以平台实际返回为准。
- **状态徽标（含「回放生成中」）**：场次统一归一化为 `直播中 / 未开始 / 回放生成中 / 可回放 / 已结束`。当录像转码尚未完成时显示 **「回放生成中」**，下载按钮置灰；播放会给出相应提示。

## 文档

- [`AGENTS.md`](AGENTS.md) — 交接说明
- [`docs/PROJECT-STATUS.md`](docs/PROJECT-STATUS.md) — 当前进度、缺口与变更记录
- [`docs/architecture.md`](docs/architecture.md) — 架构说明
- [`docs/api-notes.md`](docs/api-notes.md) — 技术接口说明
- [`docs/endpoints.md`](docs/endpoints.md) — 接口索引
- [`docs/evidence-live.txt`](docs/evidence-live.txt) — 联调记录
- [`docs/mfa-ticket-flow.md`](docs/mfa-ticket-flow.md) — CAS 多因子流程记录

## 安全与隐私

- 所有业务请求带 `Authorization: Bearer <JWT>`；JWT 仅存本机 `data/session.json`。
- 凭据（勾选「记住」时）仅存本机 `data/state.json`，不外传、不采集他人凭证。
- 服务只监听 `127.0.0.1`，不对外暴露。

## 目录结构

```
src/
  main.rs          启动入口（CLI/--selftest/预热/路由挂载）
  state.rs         AppState（全局状态/会话持久化/历史任务恢复/自动续期）
  config.rs        环境配置
  models.rs        数据模型
  selftest.rs      离线端到端自检
  client/          外部平台适配：api.rs / cas.rs / browser_login.rs
  core/            本地引擎：store.rs / tasks.rs / media.rs / asr.rs
  routes/          HTTP 路由：mod.rs / util.rs / auth.rs / courses.rs / media_api.rs / rooms.rs / tasks.rs / system.rs
web/
  index.html style.css app.js hls.min.js   # 暗/浅双主题中文 UI（ES Modules，无构建依赖）
  js/              icons.js / api.js / state.js / ui.js / player.js
  js/views/        login.js / courses.js / mycourses.js / rooms.js / tasks.js / settings.js
docs/              架构 / 接口说明 / 联调记录
tools/             辅助脚本
data/              运行时数据（gitignore）
```

## 已知限制

- 回放是否可下载取决于平台是否已为该场次生成录像。
- 直播为 HLS；如平台走纯 WebRTC 且无 m3u8 回源，录制可能拿不到分片。
- 开启强制多因子验证的账号建议使用「启动浏览器登录」自动取票。

## 致谢

部分功能思路参考了社区开源课堂录播工具（如 [zju-recorder](https://github.com/p16e0nd/zju-recorder)），代码与平台适配层均为独立实现。
