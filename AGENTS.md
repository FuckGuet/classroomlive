# AGENTS.md — 交接说明（任何 agent 拿到本文件夹先读这个）

## 这是什么
桂林电子科技大学「桂电智慧课堂」（`classroom.guet.edu.cn`，租户 21）的**本地客户端**：
Rust（axum + tokio）单可执行，后端托管静态前端；只监听 `127.0.0.1`。

## 30 秒跑起来
```bash
cargo build                 # 产物 target/debug/classroomlive.exe
./target/debug/classroomlive.exe          # 打开 http://127.0.0.1:8321
./target/debug/classroomlive.exe --selftest   # 离线端到端自检
```
环境变量：`PORT`、`GUET_DATA_DIR`、`GUET_ORIGIN`、`GUET_CAS_BASE`、`CHROME_PATH`。

## 目录
```
src/
  main.rs        精简入口（CLI/--selftest/启动预热/路由挂载）
  state.rs       AppState 全局状态（会话持久化/任务恢复/自动续期）
  config.rs      环境配置
  models.rs      数据模型
  selftest.rs    离线端到端自检
  client/        外部平台适配：api.rs(课堂接口) cas.rs(CAS登录) browser_login.rs(CDP取票)
  core/          本地引擎层：store.rs(JSON持久化) tasks.rs(任务表) media.rs(HLS) asr.rs(转写)
  routes/        HTTP 路由层：mod.rs util.rs auth.rs courses.rs media_api.rs rooms.rs tasks.rs system.rs
web/
  index.html style.css app.js hls.min.js   # 暗/浅双主题中文 UI（ES Modules，无构建依赖）
  js/            icons.js api.js state.js ui.js player.js views/{login,courses,mycourses,rooms,tasks,settings}.js
docs/ api-notes.md(接口详解) endpoints.md(644条全量清单) architecture.md
      PROJECT-STATUS.md(当前进度/缺口/下一步) evidence-live.txt(实测记录) mfa-ticket-flow.md
      示例-语音识别-*.txt
tools/ gen_endpoints.py(重生成接口清单) cdp-cookie.mjs cdp-cookies.mjs probe_cas_mfa.ps1
data/ 运行时(gitignore)：state.json session.json recordings/ replays/ transcripts/ chrome-cas/
```

## 三条重要坑（务必先看）
1. **路径前缀**：`/v2 /v3 /index.php /userapi /coursesourceapi` 属 `{origin}/courseapi`；
   `spidermaterial / pptnote / messageapi / cmsapi` 在**站点根** `{origin}`。见 `client/api.rs::url`。
2. **我的课程参数是 `day`**，不是 `search_time`（传错会永远返回同一天）。
3. **登录**：学校 CAS 对该账号强制"非可信浏览器多因子"，密码直登常被拦；
   改用 `POST /api/login/browser`（起 Chrome+CDP 9333，用户在窗口完成验证，后端读 `_token` 自动登录）。
   文档 `docs/mfa-ticket-flow.md` 有完整直签 ticket 流程。

## 硬性工作约定（用户要求）
- 不反问、不征求确认，按最完整方案直接做；每轮必须有实际产物。
- **每轮结束必须更新 `docs/PROJECT-STATUS.md`（变更记录+进度+缺口）与 `docs/api-notes.md`（若接口有变）。**
- 不要提交 git（除非用户明确要求）。中文界面/中文文档。

## 当前进度与缺口
见 **`docs/PROJECT-STATUS.md`**（每轮更新，含未获取接口清单与变更记录）。
