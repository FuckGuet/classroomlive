# 接口记录（docs/api-notes.md）

> 目标：`https://classroom.guet.edu.cn`（桂电智慧课堂，租户 `TENANT_ID=21`）。
> 全部 token / auth_key 已脱敏。字段与路径经真实登录与真实接口调用核对（见 `docs/evidence-live.txt`）。

## 0. 站点公开配置（无需登录）

`GET /static/config.js` 关键项：

| 项 | 值 |
|---|---|
| TENANT_ID | 21 |
| LOGIN_URL | https://classroom.guet.edu.cn/yjlogin |
| CASAPI | https://classroom.guet.edu.cn/casapi |
| YJAPI | https://classroom.guet.edu.cn |
| SRS_SERVICE | webrtc://livepgc.guet.edu.cn/pgc/ |
| BROAD_LIVE_SERVICE | https://classroom.guet.edu.cn/live/ |

## 1. 统一身份认证（Apereo CAS）

```
GET  {casapi}/index.php?r=auth/login&forward=<URL编码的回跳>&tenant_code=21
  302 -> https://cas.guet.edu.cn/authserver/oauth2.0/authorize
         ?redirect_uri=...&response_type=code&client_id=1222565521865736192&scope=
  302 -> https://cas.guet.edu.cn/authserver/login?service=<callbackAuthorize...>
  200  登录页（含 execution、pwdEncryptSalt、多个登录表单）
```

登录提交（`POST /authserver/login?service=...`，`application/x-www-form-urlencoded`）：

| 字段 | 说明 |
|---|---|
| username | 学号/工号 |
| password | `encryptAES(password, pwdEncryptSalt)`，见下 |
| captcha | 图形验证码（needCaptcha 时才要） |
| _eventId | `submit` |
| cllt | `userNameLogin` |
| dllt | `generalLogin` |
| lt | 登录页隐藏值（可空） |
| execution | 登录页隐藏值 |
| rememberMe | `true` |

**密码加密**（`/authserver/selfcust1/static/common/encrypt.js` 的 `encryptAES`）：
```
plain = randomString(64) + password          // 字母表: ABCDEFGHJKMNPQRSTWXYZabcdefhijkmnprstwxyz2345678
key   = pwdEncryptSalt                        // UTF-8，16 字符
iv    = randomString(16)                      // 同一字母表
cipher = AES-128-CBC / PKCS7 -> Base64
```

**验证码**：`GET /authserver/checkNeedCaptcha.htl?username=<学号>&_=<ts>` → `{"needCaptcha":false}`

**多因子**：登录成功后若跳到
`/authserver/reAuthCheck/reAuthLoginView.do?isMultifactor=true&service=...`
即为该账号要求二次认证。经验证，多数部署可改用：
```
GET /authserver/login?service=<同一service>&skipTmpReAuth=true   -> 直接签发 ticket
```
否则需「认证密码」因子：`POST /authserver/reAuthCheck/reAuthSubmit.do`
（service, reAuthType=2/7/""、password=encryptAES(...)、isMultifactor、skipTmpReAuth=true），
或人工在浏览器完成 MFA 后取 `_token`。

**拿 JWT**：回调链最终在 `classroom.guet.edu.cn` 种下 `Set-Cookie: _token=<Yii 序列化>`，
其中含 `eyJ...` 的 JWT；也可从 `_token` 用正则 `{i:\d+;s:\d+:"_token";i:\d+;s:\d+:"(.+?)";}` 提取。

**调用鉴权**：所有业务接口带 `Authorization: Bearer <JWT>`。

## 2. 课程 / 直播列表

```
GET /courseapi/v2/course-live/search-live-course-list
    ?need_time_quantum=1&unique_course=1&with_sub_duration=1&with_sub_data=1
    &search_time=2026-12-23&quantum_id=<id>&tenant=21
```
- `quantum_id=0` 先取当日时段骨架（`data.list` 为 5 个时段，`list` 为空）。
- 再按每个时段 `id` 取课程：`data.list[i].list[]` 为课程数组。
- 课程字段：`id`(课程ID) / `sub_id`(场次) / `title` / `lecturer_name` / `room_name` /
  `kkxy_name` / `status_label` / `is_live` / `live_status` / `sub_title` / `course_type`。

其它：
```
GET /courseapi/v2/course-live/get-my-course-day?search_time=YYYY-MM-DD&tenant=21
GET /courseapi/v2/course-live/get-my-course-month?search_time=YYYY-MM&tenant=21
```

## 3. 播放地址（核心）

```
GET /courseapi/v3/portal-home-setting/get-sub-info?course_id=<id>&sub_id=<sub_id>
```
返回 `data.live_url`：

```jsonc
{
  "output":         { "m3u8": "...", "m3u8_lhd": "...", "m3u8_lsd": "...", "flv": "...", "rtmp": "..." }, // 教师主画面
  "output_student": { "m3u8": "...", ... },   // 学生机位
  "output_tts":     { "m3u8": "...", ... }    // 屏幕/同屏(板书)
}
```
- 直播可直接用 `m3u8`（含 `auth_key` 与 `vhost=video`，约数小时有效）。
- 回放：`data.video_list[*].preview_url`（type 3=教师 / 4=学生），或 `data.save_playback`.
  `{is_m3u8, contents|mpc|pgc, play_addres_arr}`（录制转码完成后才有）。

辅助接口：
```
GET /courseapi/index.php/v2/meta/getscreenstream?sub_id=<sub_id>
  -> result.data[]: {type(3教师/4学生), stream_id, is_gortc, stream_m3u8}
     非 gortc 时: {BROAD_LIVE_SERVICE}{stream_id}.m3u8 = https://classroom.guet.edu.cn/live/<sid>.m3u8
GET /courseapi/v3/multi-search/get-course-detail?course_id=<id>      // 课程元信息(无流)
GET /courseapi/v3/graduate/get-play-data?course_id=&sub_id=&tenant=  // 研究生口，本科返回 code=2003
GET /courseapi/v2/resource/get-sign-info?tenant_id=&username=&resource_id=  // 资源预览签名
```

## 4. 返回码

| code | 含义 |
|---|---|
| 0 | 成功 |
| 2003 | 该接口不适用（如本科调用研究生口） |
| 5002 | 未传入 token |
| 5006 | token 解码失败（无效/过期） |

## 6. 我的课程 / 成员限制 / 机位可用性（2026-12-23 补充）

**我的课程** `GET /courseapi/v2/course-live/get-my-course-day?day=2026-12-23&tenant=21`
> ⚠️ 真实参数是 **`day`**，不是 `search_time`（传 search_time 会被忽略，永远返回同一天）。
```jsonc
{ "code":0, "list": { "1797955200": { "course": [ {课程对象...} ], "section": ... } } }
```
- `list` 是按"日期零点时间戳"分组的对象（不是数组）；每个键下有 `course[]`。
- 本账号当日仅 1 门（大学英语1 / 张燕），故"我的课程"看着很少。
**今日课程** `search-live-course-list` 返回本租户当日**全部** 322 门（`total:322`），与个人选课无关。

**月度** `get-my-course-month?search_time=2026-12` → `list` 为数组，每项含 `course[]`。

**成员限制**：`get-sub-info` 对非本人选课同样返回 `live_url`（实测 166071 非本人选课仍可解析），
说明只读观看未在接口层做成员校验；"仅限成员"通常约束签到/讨论/互动。`precondition_time`、
`question_auth`、`sub_public` 等字段可能代表先修/答题/公开范围，以实际返回为准。

**机位可用性（切台 404）**：同一场次的 `output`(教师)/`output_student`(学生)/`output_tts`(屏幕)
即使都返回了 m3u8 地址，**未推流的机位**上游会 404。实测：
```
teacher 200      student 404      screen 404
```
浏览器 hls.js 切到 404 机位即报 `networkError / manifestLoadError`。
解决：`/api/play` 返回前并发探测每个机位（GET 且校验 `#EXTM3U`），带 `available/status` 字段；
前端把无信号机位标灰禁用并提示，不再直接切换。

**浏览器播放跨域**：平台 m3u8 与分片在 `classroom.guet.edu.cn/pgc/...`，直连受 CORS 限制；
本地 `/api/hls?u=<url>` 服务端代拉并重写播放列表内的分片/密钥地址，浏览器同源可播。


## 7. 前端关键字段来源（static/js/app.*.js）

- token：cookie `_token` → 正则提取 JWT
- 列表：`getCourse` -> `courseapi/v2/course-live/search-live-course-list`
- 播放：`getTeacherStream` -> `courseapi/index.php/v2/meta/getscreenstream`
- 场次：`courseapi/v3/portal-home-setting/get-sub-info`、`courseapi/v3/multi-search/get-sub-detail`
- 回放：`video_list[].preview_url` / `save_playback.contents|mpc|pgc`

## 8. 场次状态 sub_status 与「回放生成中」

`search-live-course-list` / `get-my-course-day` / `get-sub-info` 里的 `sub_status`：

| sub_status | 含义 | 前端应显示 |
|---|---|---|
| 1 | 直播中 | 直播中 |
| 2 | 未开始/预告（`live_url` 可能已存在但未推流） | 未开始 |
| 3 | 已结束但**回放转码未完成** | **回放生成中** |
| 4 / 6 | 回放已生成 | 可回放 |

注意：`status_label` 对 sub_status=3 仍显示"已结束"，容易把"回放生成中"藏掉；本项目用 `state`
归一化（live/upcoming/generating/ready/ended），并把 sub_status=3 显示为「回放生成中」，下载按钮置灰。
是否真正可播/可下，以 `get-sub-info` 的 `data.video_list[*].preview_url` 是否非空为准。

前端判定（bundle 实测）：点开回放时若 `3 != sub_status` 会弹「回放生成中，请稍后再试！」——
即"回放就绪"的运行时判定并非只看 sub_status=3，还要看预览地址；本项目两者都检查。

## 9. 全量接口清单

见 [`docs/endpoints.md`](endpoints.md)：从 `app.*.js` 与 68 个 chunk 自动提取，共 **644** 个
(方法,路径) 条目，按 courseapi / passportapi / coursesourceapi / cmsapi / spidermaterial 等服务分类，
并标注本项目已使用项（★）。

## 10. 语音识别（ASR）与课件 PPT（真实接口，直播/回放通用）

### 语音识别全文
```
GET /courseapi/v3/web-socket/search-trans-result?sub_id=<sub_id>&format=json
Headers: Authorization: Bearer <JWT>
→ {"code":0,"list":[{"trans_type":"ai","all_content":[
     {"BeginSec":244,"EndSec":249,"Text":"…","TransText":""}, … ]}]}
```
- `BeginSec/EndSec` 为相对开课时间的秒数；`Text` 即识别文本（一段一句）。
- 可选 `resource_id=<tts资源id>`（多语种 tts 时用）。

相关：
```
GET /courseapi/v2/web-socket/search-keywords?sub_id=<sub_id>   // 热词/词云
GET /spidermaterial/spider-material/web/resourceRelationMap/getSlaveResourcesByMasterId?id=<resource_id>
   // 取 tts/语音资源列表（aiType 含 tts），用于多语种选择
```

### 课件 PPT（回放/直播）
```
GET /pptnote/v1/schedule/search-ppt?course_id=<cid>&sub_id=<sid>&page=1&per_page=500
→ {"code":0,"list":[{"id":..,"content":"{\"pptimgurl\":\"https://…jpg\",\"pptthumb\":\"https://…s_….jpg\",\"created\":\"1797647044000\",\"detecttype\":\"ppt\"}"}]}
```
- `content` 是 JSON 字符串；`pptimgurl` 原图、`pptthumb` 缩略图、`created` 毫秒时间戳（可换算为第几页/时刻）。

直播 AI 实时 PPT（需要 `login_chinamcloud-id/tid` 头，普通会话常 700002）：
```
GET /spidermaterial/spider-material/web/aitask/async/getPPTData?id=<resource_id>
```

### 官方导出（返回文件流）
```
GET /courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-ppt?sub_id=<sid>
GET /courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-trans?sub_id=<sid>
GET /courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-file?sub_id=<sid>
```

## 11. 本机（客户端自身）接口（见 `src/routes/`）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/health` | 服务健康检查与版本/登录态 |
| POST | `/api/login` | 学号密码直登（可能被 MFA 拦） |
| POST | `/api/login/browser` | 启动 Chrome（CDP 9333）打开 CAS，用户完成登录 |
| GET | `/api/login/browser/status` | 通过 CDP `Storage.getCookies` 抓 `_token`→JWT，成功即登录 |
| POST | `/api/login/token` | 手动导入 `_token`/JWT（兜底） |
| POST | `/api/logout` | 退出，清空内存 token 与 `data/session.json` |
| GET | `/api/session` | 当前登录态 |
| GET | `/api/me` | 当前账号简要信息（上游 `userapi/v1/infosimple`） |
| GET | `/api/courses?date=` | 今日/某日全部课程（别名 `/api/today`） |
| GET | `/api/my-courses?date=` | 我的课程（上游 `get-my-course-day?day=`） |
| GET | `/api/my-courses/month?month=` | 我的课程按月汇总（别名 `/api/courses/month`） |
| GET | `/api/play/:cid/:sid` | 机位解析（含 available/status 可用性探测、state/message） |
| GET | `/api/rooms?page=&page_size=&q=` | 教室点播电视墙（全量缓存、多机位聚合、搜索与分页） |
| POST | `/api/record` `/api/download` | 创建录制/下载任务（回放生成中会明确拒绝；并发读取设置） |
| GET | `/api/tasks` `/api/tasks/:id` | 任务列表/详情（启动时自动从 `state.json` 恢复） |
| POST | `/api/tasks/:id/stop` | 停止任务 |
| POST | `/api/transcribe` | 本地转文字（需配置 `ffmpeg` 与 `asr_command`） |
| GET | `/api/transcripts` `/api/transcript/:id` | 本地转写索引与字幕分段 |
| GET / POST | `/api/settings` | 读取 / 保存设置（含 `ffmpeg_path`、`quality`、`concurrency`、`asr_*`） |
| GET | `/api/diag` | 运行环境与目录诊断信息 |
| GET | `/api/hls?u=` | HLS 代理（重写分片地址与 `EXT-X-KEY` URI，绕 CORS） |
| GET | `/api/asr?sub_id=` | 语音识别全文（分段 JSON） |
| GET | `/api/asr/txt?sub_id=&timestamps=1\|0` | 生成全文 TXT（可选带时间戳，附件下载） |
| GET | `/api/ppt?course_id=&sub_id=` | 课件 PPT 列表（图片+时间） |
| GET | `/api/raw?path=` | 调试代理（带 JWT 直连上游，用于抓字段） |

## 12. 流地址有效期 / 教室点播 / 直播 PPT（实测补充）

**m3u8 存活时长**：`auth_key` 第一段是过期时间戳（epoch 秒）。
实测课堂直播流 `auth_key=1824629340-0-0-…` → 过期 **2027-10-27 17:29（约 308 天）**；
同一场次多次 `get-sub-info` 返回**完全相同**的 m3u8（不是每请求重签），且该 m3u8 不带 token 直接 `200`。
注意：URL 长期有效 ≠ 流一直有；未推流的机位/房间会 404（见机位可用性）。

**任意教室点播（电视墙）**：
> 电视墙（Video Wall）原是安防/监控领域"多画面拼接墙"的叫法；在本平台里对应**巡课/督导/教室监控**功能：
> 把多个教室的实时画面拼成一屏（九宫格/多画面）供管理员、督导、教务巡检使用，也可单独看某一间教室。
> 它走的是"按房间"的原始流（`room_id → stream_url`），**与排课/课程无关**，因此能做到"随时点播任意教室"。
> 不带课程信息、回放、ASR、PPT；只有当前正在推流的教室可用；学生机位多数未推流。
```
POST /courseapi/v2/course-query/get-rand-room-stream?page=1&pageSize=24
Body: {"rand_addr":"1"}
→ data.totalNum=754, data.list[] = { id,building_name,room_name,SKJSM,stream_type,stream_url(m3u8) }
POST /courseapi/v2/course-query/get-diy-room-stream?page=1&pageSize=N  Body: {"diy_addr":[room ids]}
```
- `stream_type`：3=教师主画面（有流），4=学生机位（实测多 404，未推流时不可用）；可能还有 5=屏幕/板书。
- 每个房间应**聚合所有 stream_type 为多机位**，别只留 type3；本项目已按房间返回 `cameras[]`（含 available），
  未推流的机位仅展示为「未推流」且不可切换，避免切到 404。
- 每个房间带 `stream_url`，但未开播的房间多为过期/占位地址 → 需逐个探测 200+#EXTM3U。
- ⚠️ `data.totalNum=754` 是**流条数**（同一房间 `stream_type=3` 教师 + `4` 学生两条），去重后真实房间约 **377 间**。
  分页 `pageSize=24` 稳定且页间不重叠；**`pageSize=200` 也可用**（754 行约 4 页），适合一次性全量拉取后缓存。
  但**不要在前端"已加载页"上做搜索/翻页**，应全量拉取按房间 id 去重后再服务端搜索+分页。
- 本项目已做「教室点播」页：全量 377 间、服务端搜索、稳定分页（16 页×24）、直播中可直接播放/录制。

**回放地址**：`get-sub-info` 的 `video_list[].preview_url` 是 **.mp4 静态文件**（不是 m3u8）。

**直播 PPT 推送**：
- `pptnote/v1/schedule/search-ppt` 对直播/回放都返回**已生成**的页面（可轮询，近似实时）；
- 真正的实时推送是页面内 `pptSocket`（socket.io）+ `spidermaterial/.../aitask/async/getPPTData?id=<resource_id>`，
  后者需请求头 `login-chinamcloud-id` / `login-chinamcloud-tid`（来自 `login_cmc_id`/`login_cmc_tid` cookie），
  当前学生 CAS 会话未下发这两个 cookie（实测 700002），故**实时推送暂未接**，用轮询替代。



