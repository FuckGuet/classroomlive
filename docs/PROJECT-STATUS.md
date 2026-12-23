# 项目状态 / 缺口 / 参考度（docs/PROJECT-STATUS.md）

> 每轮更新。最近：2026-12-23 第 15 轮（账户信息全面脱敏 + 创建并推送至 GitHub 仓库）。

## 一、已完成功能
- 登录：账号密码（可被 MFA 拦）、**浏览器自动取票**（Chrome+CDP 读 `_token`）、手动 JWT 导入、退出/切换账号（顶栏常驻）。
- 列表：今日课程（全租户当日 ~322 门）、**我的课程（课表/列表双视图）**、历史回放；三页模糊搜索（课程/老师/教室/学院/时段，空格多词 AND）。
- 状态：`live/upcoming/generating/ready/ended`，含**回放生成中**（sub_status=3）徽标与按钮禁用。
- 播放：多机位 HLS（教师/学生/屏幕），**机位可用性探测**（404 标无信号），本地 `/api/hls` 反代绕 CORS。
- **教室点播（电视墙）**：`/api/rooms`，全量 377 间教室（上游 754 条流按房间聚合），**每间显示全部机位**（教师/学生…），
  可用机位可播/可录，未推流机位标「未推流」且不可点；服务端搜索+稳定分页。
- 录制/下载：HLS 分片并发、AES-128、断点拼合、任务面板日志/停止；ffmpeg 存在则合流 mp4。
- **语音识别全文**：`/api/asr`、`/api/asr/txt?timestamps=1|0`（平台 AI 转写，实测 904 段/21838 字）。
- **课件 PPT**：`/api/ppt`（pptnote，实测 30 页，缩略图+时间，点击看原图）。
- 本地转写（Whisper）作为补充；SQLite 级 JSON 持久化；离线 `--selftest` 5/5。

## 二、页面/接口速查
| 页面 | 本地接口 | 上游 |
|---|---|---|
| 今日课程 | `/api/courses?date=` `/api/today` | `courseapi/v2/course-live/search-live-course-list` |
| 我的课程(列表) | `/api/my-courses?date=` | `.../get-my-course-day?day=` |
| 我的课程(课表) | `/api/my-courses?date=`×7（JS 汇总成周） | 同上 |
| 我的课程(月) | `/api/my-courses/month?month=` | `.../get-my-course-month` |
| 播放/机位 | `/api/play/:cid/:sid` | `courseapi/v3/portal-home-setting/get-sub-info` |
| HLS 代理 | `/api/hls?u=` | `pgc/*.m3u8` |
| 语音识别 | `/api/asr`、`/api/asr/txt` | `courseapi/v3/web-socket/search-trans-result` |
| 课件 PPT | `/api/ppt` | `pptnote/v1/schedule/search-ppt` |
| 教室点播 | `/api/rooms?page=` | `courseapi/v2/course-query/get-rand-room-stream` |
| 录制/下载/任务 | `/api/record` `/api/download` `/api/tasks*` | 平台 m3u8 |
| 浏览器登录 | `/api/login/browser` `/status` | Chrome CDP 9333 |

## 三、尚未拿到的接口 / 能力（截至本轮）
### A. 已记录但未接入（`docs/endpoints.md` 共 644 条中的其余）
- 弹幕 `courseapi/v2/danmu/*`（列表/发送/点赞/统计/导出）
- 签到 `sign-course-subject/*`（创建/结束/二维码/状态/名单）
- 讨论 `course-subject-discussion/*`、问答 `q-a/*`
- 作业/任务 `task-info/*`（任务列表/开始/停止/配置/事件）
- 巡课 `inspection-data/*`、`course-sub-inspection/*`；矩阵分发 `matrix/*`、`course-share-*`
- 课程收藏 `course-collect/lists`、推荐 `recommend/*`、评分 `course-tag/*`
- 排课 `schedule/*`（学期/教学楼/教室/教师/课表）、`schedule-update/*`
- 公告 `cmsapi/v1/web-notice/*`、菜单 `cmsapi/v1/menus/*`、播放模板 `play-template/*`
- 消息 `messageapi/api/msg/*`；待办 `coursesourceapi/course/todo*`
- 个人中心 `passportapi/v1/account-profile/*`（学习/成绩/收藏/笔记/导出）
- 官方导出 `.../export/download-sub-ppt|trans|file`（本项目自造 TXT，未用官方导出）
- 知识图谱 `spidermaterial/.../knowledgeGraph/*`、`v3/knowledge/points`
- AI 匹配 `aiMatchingTaskList/*`、资源检索 `productMainResource/*`
- 腾讯会议 `tencent/tencent-task/*`；研究生回放 `v3/graduate/auth|download-play-data`
- 课程资源 `v3/sub-resource/*`、学习统计 `countSign/countSubClick/countWatch`(xapi)

### B. 实时/WebSocket（bundle 只给地址，未实现）
- 直播弹幕/互动：`wss://classroom.guet.edu.cn/ws`、socket.io(`SOCKET_IO`)
- PPT 实时推送 `pptSocket`（`INTERACTIVEMETA_DOMAIN`/`SCREEN_DOMAIN`）
- 语音识别实时流 `content.trans_socket_url`（`get-sub-info` 返回）
- RTC/WebRTC：`webrtc://livepgc.guet.edu.cn/pgc/`、SRS 网关 `/gortc`、`BROAD_LIVE_SERVICE=/live/<sid>.m3u8`
- 低延迟 FLV/WebRTC 拉流（当前用 HLS）

### C. 因权限头缺失未接
- `login-chinamcloud-id` / `login-chinamcloud-tid`：`spidermaterial .../aitask/async/getPPTData` 等要求（实测 700002）；来源未确认（可能在登录响应/额外 cookie），故**直播 AI 实时 PPT** 暂用 pptnote 的 `search-ppt` 代替。

### D. 平台未发现/未提供
- 跨天「全部历史回放」列表（只能按天 `search-live-course-list` 或 `get-my-course-month`）
- 课表网格接口（前端按 `course_begin/course_over` 自绘）
- 公开的成员/选课名单（`userapi/v1/member` 实测 404）

> 统计：已接 11 个核心上游接口（含电视墙 `get-rand-room-stream`）；644 条清单其余为已记录未接。详见 `docs/endpoints.md`（★=已用）。
> 说明：`get-room-stream`(GET) 实测 404；可用的是 `get-rand-room-stream` / `get-diy-room-stream`（POST，已接）。
> m3u8 `auth_key` 实测有效期≈308 天（到 2027-10-27），同场次 URL 稳定、免 token；回放为 `.mp4`。

## 四、实现说明
- 后端采用 Rust（axum + tokio）单可执行实现，前端采用原生 HTML/CSS/ES Modules，无构建工具与外部依赖。
- 平台适配层、CAS 多因子流程、机位可用性探测、周课表、演播室播放器与语音识别/PPT 集成均为独立实现。
- 部分产品交互与多机位录制思路参考了社区开源课堂录播工具（如 `zju-recorder`），无代码拷贝。

## 五、下一步建议
1. 实时层：接入弹幕/PPT/语音识别 WebSocket（需 `wss /ws` 与 `trans_socket_url`）。
2. 补齐签到/讨论/作业/公告/待办等教学互动。
3. `login-chinamcloud` 头来源定位后接入直播 AI 实时 PPT。
4. 历史回放跨天聚合视图（按月 my-course-month + 按天 search 合并）。
5. 打包 release、图标、托盘常驻。

## 六、变更记录
### 2026-12-23 第 15 轮
- **账户与本机信息脱敏**：
  - 移除包含个人学号/哈希/本机路径的临时与取证脚本（`_run.ps1`、`*.log`、`*.err`、`tools/_scanbin.py`、`_forge.py`、`_hist.py`、`_hist2.py`、`_edgeck.py`、`_classroom_retry.ps1`、`_aesenc.py`）及含旧账号登录态的 `docs/img/` 截图。
  - 脱敏 `web/index.html`、`docs/evidence-live.txt`、`docs/mfa-ticket-flow.md`、`docs/pcportal-mfa-test.md`、`docs/示例-语音识别-*.txt`、`tools/probe_cas_mfa.ps1`、`tools/gen_endpoints.py` 中的学号、姓名、JWT 前缀及本机绝对路径，并加固 `.gitignore`。
  - 同步更新 `AGENTS.md` 目录说明与 `docs/pcportal-mfa-test.md` 中的 `src/client/cas.rs` 路径引用。
- 初始化本地 git 仓库，创建并推送至 `https://github.com/FuckGuet/classroomlive`。

### 2026-12-23 第 14 轮
- **后端分层重构（消除 1675 行 `routes.rs` 单文件巨石）**：
  - 拆分 `src/` 为 `client/`（`api.rs`、`cas.rs`、`browser_login.rs`）、`core/`（`store.rs`、`tasks.rs`、`media.rs`、`asr.rs`）、`routes/`（`mod.rs`、`util.rs`、`auth.rs`、`courses.rs`、`media_api.rs`、`rooms.rs`、`tasks.rs`、`system.rs`）及独立 `src/state.rs`。
  - 精简 `main.rs` 仅负责启动装配、路由挂载与后台预热；抽取 `AppState::save_session` / `clear_session` / `spawn_auto_relogin` 消除重复会话落盘代码。
- **前端视图进一步模块化**：将 640 行 `web/js/views.js` 拆分为 `web/js/views/{login,courses,mycourses,rooms,tasks,settings}.js` 六个独立业务模块，并更新 `web/app.js` 引用。
- **顺手修复与质量提升**：
  - **零编译警告**：删除废弃的旧 `rooms()` 函数、移除 `handle_arr` 多余 `mut`，并在 `--selftest` 中实测 `asr::to_srt` 往返转换。
  - **任务重启恢复**：新增 `TaskManager::restore()`，启动时恢复 `state.json` 历史任务，将中断任务归一化为 `cancelled`（提示「服务重启已中断」）。
  - **分片并发设置生效**：`download` 改为读取 `settings.concurrency`（限幅 1–16）；`POST /api/settings` 部分更新分支补齐 `concurrency` 字段。
  - **新增单元测试**：在 `core/asr.rs`、`core/tasks.rs`、`client/cas.rs`、`routes/courses.rs`、`routes/system.rs` 中补充单元测试（`cargo test`）。
- 文档同步：`README.md`、`AGENTS.md`、`docs/architecture.md`、`docs/api-notes.md`（§11）、`docs/mfa-ticket-flow.md`、本文件。

### 2026-12-23 第 13 轮
- **前端 UI 全面重构（零构建工具、零后端接口破坏、全中文界面）**：
  - **模块化拆分**：将原单文件 `web/app.js` 拆分为 ES Modules（`web/js/icons.js` 离线 SVG 图标、`api.js`、`state.js`、`ui.js`、`player.js`、`views.js`）+ 入口 `web/app.js`。
  - **App Shell 与双主题**：左侧可折叠导航栏 + 移动端抽屉顶栏 + 暗色默认/浅色主题切换（`localStorage` 持久化）+ 骨架屏 + 统一空状态 + Toast 通知栈 + 全局快捷键（`/` 聚焦搜索、`Esc` 逐层关闭）。
  - **登录页重做**：突出「浏览器自动取票（推荐 · 支持多因子）」主卡片（含停止检测按钮），次级 Tab 切换 CAS 账号密码 / 手动导入 JWT，支持已登录用户「返回工作台」。
  - **今日课程 & 历史回放**：顶部状态统计过滤胶囊（全部/直播中/可回放/生成中/未开始）、日期步进器（前一天/今天/后一天）、时段动态筛选胶囊、带清空按钮的模糊搜索、全新课程卡片。
  - **我的课程周课表升级**：修正 08:00–22:00 网格高度避免底部裁切，新增**重叠课程自动分栏布局**（lane/laneCount）、**当前时间红色指示线**、吸顶表头与周期步进。
  - **教室点播升级**：卡片内嵌全机位状态小胶囊、新增「仅看有信号」筛选、完整分页条（上一页/页码/下一页 + 加载更多追加）与主推机位直传录制参数。
  - **演播室播放器 & PPT 灯箱**：重构为视频主舞台 + 底部机位胶囊栏（含倍速与画中画）+ 右侧三栏 Tab（语音识别全文检索/导出 + 课件 PPT 缩略图与**站内大图灯箱左右翻页** + 本地字幕），并支持播放进度自动高亮对应字幕段。
  - **任务中心**：中文化任务状态徽标（排队中/进行中/停止中/已完成/失败/已取消）、状态筛选、可折叠日志、路径一键复制；优化轮询生命周期（仅在任务页 2s 轮询，全局 8s 轻量更新侧栏进行中角标）。
  - **设置与诊断**：双栏布局（设置表单 + 环境诊断状态行一键复制）；修复保存设置时合并完整 `Settings` 对象以可靠持久化 `concurrency` 等字段。
  - 保留全部既有 URL 深链参数（`?view=`, `date`, `q`, `mymode`, `cid`, `sid`, `title`, `asr`, `ppt`, `roomplay`）。

### 2026-12-23 第 12 轮
- 修「教室点播一直加载中」：改为全量抓取后是**串行拉 32 页**（754 行/24），首屏要几十秒 →
  改成 **pageSize=200 并发拉 4 页** + **启动后台预热缓存**（TTL 5 分钟）+ 前端 30s 超时与重试提示。
- 实测：冷加载 12.5s → 预热后 **0.23s**（`/api/rooms` 命中缓存）。total=377 / 16 页 / 本页有流 22。

### 2026-12-23 第 11 轮
- 修「教室点播没有其它机位」：原来按房间去重时只保留 `stream_type=3`，丢掉了 `4`（学生机位）。
  改为**每房间聚合所有机位**（3 教师 / 4 学生 / 5 屏幕…），全部列出；
  可用机位可切换，未推流机位显示「· 未推流」并 `disabled`（从源头禁止切 404）。
- 课程/直播/回放播放同样返回**全部机位**（含 available/status），前端全部列出、坏的不可点。
- 实测：每间教室上游都是 2 条流（type3 教师 / type4 学生），当前 type4 全部 404（未推流）
  → 显示「可用 1/2」；扫描 6 页 159 间，0 间有 >1 路可用。推流恢复后会自动多出机位。

### 2026-12-23 第 10 轮
- 修「教室点播」的翻页与搜索：根因是上游 `totalNum=754` 为**流条数**（每房间 type3+type4 两条），真实房间 377；
  前端原来只在已加载页内搜索、翻页把同房间拆两条。改为后端**全量拉取→按房间 id 去重（优先 type3）→服务端搜索→稳定分页**（24/页，共 16 页），只探测当前页。
- 实测：`total=377`，`page1` 首 41教1区411212 / `page2` 首 41教2区412301（不重叠），`q=二教` → 35 间。
- 文档：api-notes §12、evidence §17。

### 2026-12-23 第 9 轮
- 新增**教室点播（电视墙）**：`/api/rooms` 分页 754 间、逐间探测活流、播放/录制；修 `get-room-stream` 走 `rand-room-stream`。
- 实测并记录：m3u8 `auth_key` 有效期≈308 天（到 2027-10-27），同场次 URL 稳定、免 token；回放是 `.mp4`。
- 直播 PPT：`search-ppt` 可轮询已生成页；实时 `pptSocket/getPPTData` 需 `login-chinamcloud-id/tid`（当前会话无）→ 未接。
- 文档同步：api-notes §12、本文件、evidence §16。

### 2026-12-23 第 8 轮
- 我的课程：新增**周课表视图**（Mon–Sun 时间轴，块点击直入播放）+ 列表切换；修 `get-my-course-day` 参数为 `day`。
- 新增**语音识别全文**（`/api/asr`、`/api/asr/txt` 带/不带时间戳）与**课件 PPT**（`/api/ppt`）。
- 修正 `spidermaterial/pptnote` 根路径（此前误拼 `/courseapi` 导致 404）。
- 登录/退出顶栏常驻 + 浏览器自动取票（CDP）。
- 新增 `AGENTS.md`、本文件、`docs/endpoints.md` 全量清单；api-notes 增 ASR/PPT/本机接口。

### 2026-12-23 第 7 轮
- 回放生成中状态（sub_status=3）显示与禁用。
- 我的课程日期参数修复；历史回放按日统计与自动刷新；模糊搜索。

### 2026-12-23 第 1–6 轮
- 从 0 搭 Rust 项目：CAS 登录、列表/播放/录制/下载/转写、H5 UI、HLS 反代、机位探测、真实联调证据。
