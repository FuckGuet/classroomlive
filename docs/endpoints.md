# 全部接口清单（docs/endpoints.md）

> 来源：`https://classroom.guet.edu.cn/static/js/app.*.js` 及其 68 个懒加载 chunk（真实抓取）。
> 生成时间：2026-12-23。★ = 本项目直接使用；— 表示只在前端字符串里出现方法未定（多为 GET）。
> 全部请求需 `Authorization: Bearer <JWT>`（除 CAS 登录相关）；域名根 `https://classroom.guet.edu.cn`。

## 0. 认证 / CAS（手工补录，含真实链路）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/casapi/index.php?r=auth/login&forward=…&tenant_code=21` | 登录入口，302 到 CAS authorize |
| GET | `/casapi/index.php?r=auth/cmc-loginout&tenant_code=21` | 退出登录 |
| GET | `/authserver/oauth2.0/authorize?redirect_uri=…&response_type=code&client_id=…` | OAuth2 授权，302 到 login |
| GET | `/authserver/login?service=…callbackAuthorize…` | 登录页（execution / pwdEncryptSalt） |
| GET | `/authserver/checkNeedCaptcha.htl?username=…` | 是否需要图形验证码 |
| GET | `/authserver/getCaptcha.htl` | 取图形验证码 |
| POST | `/authserver/login` | 提交账密（AES 加密）+ execution |
| GET | `/authserver/oauth2.0/callbackAuthorize?…&code=ST-…` | ticket 回调 |
| GET | `/authserver/reAuthCheck/reAuthLoginView.do?isMultifactor=true&service=…` | 多因子二次认证页 |
| POST | `/authserver/reAuthCheck/reAuthSubmit.do` | 二次认证提交（reAuthType=2/7/'' 认证密码） |
| GET | `/authserver/reAuthCheck/getRandomQuestion.do` | 取安全问题 |
| GET | `/authserver/login?service=…&skipTmpReAuth=true` | ★ 直签 ticket（跳过临时二次认证） |

## 1. 本项目已使用的上游接口

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `courseapi/index.php/v2/meta/getscreenstream` | RTC 机位：sub_id → result.data[{type,stream_id,is_gortc,stream_m3u8}]；非 gortc 用 /live/<stream_id>.m3u8 |
| GET | `courseapi/v2/course-live/get-my-course-day` | 我的课程（当日，按日期时间戳分组的 {course:[],section:}） |
| GET | `courseapi/v2/course-live/get-my-course-month` | 我的课程（按月，list[] 每项含 course[]） |
| GET | `courseapi/v2/course-live/search-live-course-list?need_time_quantum=1&unique_course=1&with_sub_duration=1&with_sub_data=1` | 今日/全部课程列表（本项目主用）：need_time_quantum,unique_course,with_sub_duration,with_sub_data,search_time,quantum_id,tenant |
| GET | `courseapi/v2/resource/get-sign-info` | 资源预览签名（tenant_id,username,resource_id → to_hash-hashed） |
| GET | `courseapi/v3/graduate/get-play-data` | 研究生回放口（本科返回 code=2003） |
| — | `courseapi/userapi/v1/infosimple` | 当前登录用户简要信息 |
| — | `courseapi/v3/multi-search/get-course-detail?course_id=` | 课程元信息（multi-search，无流） |
| — | `courseapi/v3/portal-home-setting/get-sub-info` | 场次详情＝真实取流入口：data.live_url.{output,output_student,output_tts}.m3u8；回放 data.video_list[].preview_url |

## 2. courseapi（课程/直播/回放主服务）（324 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| DELETE | `courseapi/v2/danmu` |  |
| GET | `courseapi/index.php/v2/meta/getscreenstream` ★ | RTC 机位：sub_id → result.data[{type,stream_id,is_gortc,stream_m3u8}]；非 gortc 用 /live/<stream_id>.m3u8 |
| GET | `courseapi/index.php/v2/schedule/search-colleges?tenant=` |  |
| GET | `courseapi/index.php/v2/schedule/search-xy-list` |  |
| GET | `courseapi/v2/classroom-analyze/attention` |  |
| GET | `courseapi/v2/classroom-analyze/behavior-type` |  |
| GET | `courseapi/v2/classroom-analyze/situation` |  |
| GET | `courseapi/v2/course` |  |
| GET | `courseapi/v2/course-live/get-my-course-day` ★ | 我的课程（当日，按日期时间戳分组的 {course:[],section:}） |
| GET | `courseapi/v2/course-live/get-my-course-month` ★ | 我的课程（按月，list[] 每项含 course[]） |
| GET | `courseapi/v2/course-live/search-live-course-list?need_time_quantum=1&unique_course=1&with_sub_duration=1&with_sub_data=1` ★ | 今日/全部课程列表（本项目主用）：need_time_quantum,unique_course,with_sub_duration,with_sub_data,search_time,quantum_id,tenant |
| GET | `courseapi/v2/course-subject-discussion/export` |  |
| GET | `courseapi/v2/course-subject-discussion/task-detail` |  |
| GET | `courseapi/v2/course-subject-discussion/task-list` |  |
| GET | `courseapi/v2/course-tag/get-course-rate-list` |  |
| GET | `courseapi/v2/course-tag/get-course-sub-rate` |  |
| GET | `courseapi/v2/course/alert` |  |
| GET | `courseapi/v2/course/coursecategory` |  |
| GET | `courseapi/v2/course/hot?tenant_id=` |  |
| GET | `courseapi/v2/course/stu-participation` |  |
| GET | `courseapi/v2/course/teacher-abnormal` |  |
| GET | `courseapi/v2/course/top?tenant_id=` |  |
| GET | `courseapi/v2/danmu` |  |
| GET | `courseapi/v2/danmu/check-danmu-set` |  |
| GET | `courseapi/v2/danmu/danmu-rank-today` |  |
| GET | `courseapi/v2/danmu/export` |  |
| GET | `courseapi/v2/danmu/hotwords` |  |
| GET | `courseapi/v2/danmu/search` |  |
| GET | `courseapi/v2/danmu/statis` |  |
| GET | `courseapi/v2/danmu/statis-by-minute` |  |
| GET | `courseapi/v2/danmu/summary` |  |
| GET | `courseapi/v2/intelligent-summary/chapters` |  |
| GET | `courseapi/v2/intelligent-summary/detail` |  |
| GET | `courseapi/v2/jump/reason-lists` |  |
| GET | `courseapi/v2/q-a/get-answer-current-data` |  |
| GET | `courseapi/v2/q-a/get-course-question-answer-data` |  |
| GET | `courseapi/v2/resource/get-sign-info` ★ | 资源预览签名（tenant_id,username,resource_id → to_hash-hashed） |
| GET | `courseapi/v2/schedule/get-experience-schedules` |  |
| GET | `courseapi/v2/sign-course-subject/get-all-status` |  |
| GET | `courseapi/v2/sign-course-subject/get-sub-max-sign-identify` |  |
| GET | `courseapi/v2/sign-course-subject/sign-detail` |  |
| GET | `courseapi/v2/sign-course-subject/sign-list` |  |
| GET | `courseapi/v3/course-ai/get-rt-ch-data` |  |
| GET | `courseapi/v3/course-ai/get-teacher-behavior-stat` |  |
| GET | `courseapi/v3/course-ai/get-teacher-position-stat` |  |
| GET | `courseapi/v3/course-ai/status` |  |
| GET | `courseapi/v3/course-apply/teacher-applied-num` |  |
| GET | `courseapi/v3/course-collect/lists` |  |
| GET | `courseapi/v3/course-collect/ranking` |  |
| GET | `courseapi/v3/course-hard/get-hard-list` |  |
| GET | `courseapi/v3/course-inspection/begin-task` |  |
| GET | `courseapi/v3/course-inspection/get-ai-tags` |  |
| GET | `courseapi/v3/course-quality/get-quality` |  |
| GET | `courseapi/v3/course-stat/admin-platform-stat` |  |
| GET | `courseapi/v3/course-stat/platform-stat` |  |
| GET | `courseapi/v3/course-stat/student-learn-stat` |  |
| GET | `courseapi/v3/course-stat/teacher-course-stat` |  |
| GET | `courseapi/v3/course-stumbleupon/ranking` |  |
| GET | `courseapi/v3/course-task-inspection/get-template-types` |  |
| GET | `courseapi/v3/course-task-inspection/template-detail` |  |
| GET | `courseapi/v3/course-task-inspection/template-list` |  |
| GET | `courseapi/v3/forum-post/get-course-all-user` |  |
| GET | `courseapi/v3/forum-post/get-post-record` |  |
| GET | `courseapi/v3/forum-post/get-post-reply` |  |
| GET | `courseapi/v3/forum-post/get-sub-post` |  |
| GET | `courseapi/v3/graduate/download-play-data` | 研究生回放下载口 |
| GET | `courseapi/v3/graduate/get-play-data` ★ | 研究生回放口（本科返回 code=2003） |
| GET | `courseapi/v3/inspection-recommend/class-situation` |  |
| GET | `courseapi/v3/inspection-recommend/class-type` |  |
| GET | `courseapi/v3/inspection-recommend/focus` |  |
| GET | `courseapi/v3/inspection-recommend/interaction` |  |
| GET | `courseapi/v3/inspection-recommend/participation` |  |
| GET | `courseapi/v3/inspection-recommend/segments` |  |
| GET | `courseapi/v3/inspection-recommend/teach-analysis` |  |
| GET | `courseapi/v3/inspection-recommend/teach-question-analysis` |  |
| GET | `courseapi/v3/knowledge/points` |  |
| GET | `courseapi/v3/o-course/college-recommend` |  |
| GET | `courseapi/v3/o-course/recent-learning` |  |
| GET | `courseapi/v3/sub-resource/get-course-resource` |  |
| GET | `courseapi/vlabpassportapi/v1/course/source/study/record` |  |
| POST | `courseapi/v2/danmu/praise` |  |
| POST | `courseapi/v2/danmu/report` |  |
| POST | `courseapi/v2/danmu/send` |  |
| POST | `courseapi/v2/jump/reason-add` |  |
| POST | `courseapi/v2/jump/reason-del` |  |
| POST | `courseapi/v2/jump/reason-status` |  |
| POST | `courseapi/v2/schedule/search-building?tenant=` |  |
| POST | `courseapi/v2/sign-course-subject/sign-detail-status` |  |
| POST | `courseapi/v3/course-ai/trigger?sub_id=` |  |
| POST | `courseapi/v3/course-apply/member-apply` |  |
| POST | `courseapi/v3/course-learn-stumbleupon/ranking` |  |
| POST | `courseapi/v3/forum-post/add-post-reply` |  |
| POST | `courseapi/v3/forum-post/close-post` |  |
| POST | `courseapi/v3/forum-post/close-reply` |  |
| POST | `courseapi/v3/forum-post/create-sub-post` |  |
| POST | `courseapi/v3/forum-post/del-post` |  |
| POST | `courseapi/v3/forum-post/del-reply` |  |
| POST | `courseapi/v3/forum-post/downvote-reply` |  |
| POST | `courseapi/v3/forum-post/praise-reply` |  |
| POST | `courseapi/v3/forum-post/report-reply` |  |
| POST | `courseapi/v3/forum-post/top-reply` |  |
| POST | `courseapi/v3/graduate/auth-play-data` | 研究生回放鉴权口 |
| POST | `courseapi/v3/inspection-plan/create-plan` |  |
| — | `courseapi/index.php/v2/course/get-late-courses?tenant=` |  |
| — | `courseapi/index.php/v2/course/get-term-years?tenant=` |  |
| — | `courseapi/index.php/v2/meta/check-join-room-auth` |  |
| — | `courseapi/index.php/v2/schedule-update/update-course-from-schedule` |  |
| — | `courseapi/index.php/v2/schedule/get-shedule-list` |  |
| — | `courseapi/index.php/v2/schedule/search-term` |  |
| — | `courseapi/index.php/v2/sign-tool/get-sign-category` |  |
| — | `courseapi/userapi/v1/course-module` |  |
| — | `courseapi/userapi/v1/infosimple` ★ | 当前登录用户简要信息 |
| — | `courseapi/userapi/v1/member` |  |
| — | `courseapi/userapi/v1/member/changepwd` |  |
| — | `courseapi/userapi/v1/rolecodemembers` |  |
| — | `courseapi/userapi/v1/structuretree` |  |
| — | `courseapi/v2/ai-task/ai-tag-status` |  |
| — | `courseapi/v2/classroom-analyze/emotion` |  |
| — | `courseapi/v2/cmc/get-billing` |  |
| — | `courseapi/v2/collect/collect` |  |
| — | `courseapi/v2/collect/lists` |  |
| — | `courseapi/v2/collect/sub-click` |  |
| — | `courseapi/v2/comment/create` |  |
| — | `courseapi/v2/comment/get-status` |  |
| — | `courseapi/v2/comment/update` |  |
| — | `courseapi/v2/course-query/add-template` |  |
| — | `courseapi/v2/course-query/get-diy-room-stream?page=1&pageSize=` |  |
| — | `courseapi/v2/course-query/get-rand-room-stream?page=` |  |
| — | `courseapi/v2/course-query/get-recommend-course-list` |  |
| — | `courseapi/v2/course-query/get-room-stream` |  |
| — | `courseapi/v2/course-query/list-template` |  |
| — | `courseapi/v2/course-subject-discussion/add` |  |
| — | `courseapi/v2/course-subject-discussion/check-permission` |  |
| — | `courseapi/v2/course-subject-discussion/create` |  |
| — | `courseapi/v2/course-subject-discussion/end` |  |
| — | `courseapi/v2/course-subject-discussion/get-all-status` |  |
| — | `courseapi/v2/course-subject-discussion/get-course-data-overview` |  |
| — | `courseapi/v2/course-subject-discussion/qrcode?&&` |  |
| — | `courseapi/v2/course-tag/create-course-sub-rate` |  |
| — | `courseapi/v2/course-tag/get-tenant-evaluate-config` |  |
| — | `courseapi/v2/course/catalogue?course_id=` |  |
| — | `courseapi/v2/course/category` |  |
| — | `courseapi/v2/course/click` |  |
| — | `courseapi/v2/course/get-course-note-list` |  |
| — | `courseapi/v2/course/get-course-record` |  |
| — | `courseapi/v2/course/get-excellent-list` |  |
| — | `courseapi/v2/course/record-create` |  |
| — | `courseapi/v2/course/update-duration` |  |
| — | `courseapi/v2/export/download-courseware-async` |  |
| — | `courseapi/v2/export/export-async` |  |
| — | `courseapi/v2/export/get-courseware-status` |  |
| — | `courseapi/v2/jump/log-add` |  |
| — | `courseapi/v2/jump/log-del` |  |
| — | `courseapi/v2/jump/log-del-all` |  |
| — | `courseapi/v2/jump/log-edit` |  |
| — | `courseapi/v2/jump/log-lists` |  |
| — | `courseapi/v2/knowledge-points/search-list?sub_id=` |  |
| — | `courseapi/v2/learn-record/learn-record` |  |
| — | `courseapi/v2/play-template/get-config` |  |
| — | `courseapi/v2/q-a/check-question-can-answer` |  |
| — | `courseapi/v2/q-a/check-user-can-answer-question` |  |
| — | `courseapi/v2/q-a/commit-answer` |  |
| — | `courseapi/v2/q-a/create-question` |  |
| — | `courseapi/v2/q-a/get-qr-code` |  |
| — | `courseapi/v2/q-a/get-question` |  |
| — | `courseapi/v2/q-a/publish-question-answer` |  |
| — | `courseapi/v2/q-a/stop-question-answer` |  |
| — | `courseapi/v2/recommend/is-recommender?course_id=` |  |
| — | `courseapi/v2/recommend/recommend-play-lists` |  |
| — | `courseapi/v2/recommend/recommend-sub` |  |
| — | `courseapi/v2/recommend/recommend-sub-del` |  |
| — | `courseapi/v2/recommend/recommend-sub-edit` |  |
| — | `courseapi/v2/recommend/recommend-sub-info` |  |
| — | `courseapi/v2/recommend/recommend-sub-lists` |  |
| — | `courseapi/v2/recommend/recommenders-add` |  |
| — | `courseapi/v2/recommend/recommenders-del` |  |
| — | `courseapi/v2/record-auth/auth` |  |
| — | `courseapi/v2/record-auth/check-face` |  |
| — | `courseapi/v2/schedule-update/create-course-live-by-hand` |  |
| — | `courseapi/v2/schedule-update/quick-create-course-live` |  |
| — | `courseapi/v2/schedule/get-format-room-list?tenant_code=` |  |
| — | `courseapi/v2/schedule/get-format-term-list?tenant=` |  |
| — | `courseapi/v2/schedule/get-time-quantum` |  |
| — | `courseapi/v2/schedule/get-week-schedules` |  |
| — | `courseapi/v2/schedule/search-campus?tenant_code=` |  |
| — | `courseapi/v2/schedule/search-class-room` |  |
| — | `courseapi/v2/schedule/search-list-group-unique-code` |  |
| — | `courseapi/v2/schedule/search-live-course-list` | 今日/全部课程列表（本项目主用）：need_time_quantum,unique_course,with_sub_duration,with_sub_data,search_time,quantum_id,tenant |
| — | `courseapi/v2/schedule/search-room-without-camera?tenant_code=` |  |
| — | `courseapi/v2/schedule/search-room?tenant_code=` |  |
| — | `courseapi/v2/schedule/update-teacher?tenant=` |  |
| — | `courseapi/v2/sign-course-subject/add` |  |
| — | `courseapi/v2/sign-course-subject/create` |  |
| — | `courseapi/v2/sign-course-subject/end` |  |
| — | `courseapi/v2/sign-course-subject/get-status` |  |
| — | `courseapi/v2/sign-course-subject/get-sub-sign-identify-list` |  |
| — | `courseapi/v2/sign-course-subject/list-task-update?username=` |  |
| — | `courseapi/v2/sign-course-subject/qrcode` |  |
| — | `courseapi/v2/sign-course-subject/set-status` |  |
| — | `courseapi/v2/sign/sign` |  |
| — | `courseapi/v2/task-info/get-sub-config` |  |
| — | `courseapi/v2/task-info/get-subject-event-data` |  |
| — | `courseapi/v2/task-info/get-subject-event-list` |  |
| — | `courseapi/v2/task-info/get-task-list` |  |
| — | `courseapi/v2/task-info/start-task?` |  |
| — | `courseapi/v2/task-info/stop-task?` |  |
| — | `courseapi/v2/term/search-date-daily` |  |
| — | `courseapi/v2/web-socket/get-keywords` |  |
| — | `courseapi/v2/web-socket/search-keywords` |  |
| — | `courseapi/v3/classroom-analyze/rate` |  |
| — | `courseapi/v3/course-collect/down` |  |
| — | `courseapi/v3/course-inspection/get-course-info-list` |  |
| — | `courseapi/v3/course-inspection/get-et-question-datas` |  |
| — | `courseapi/v3/course-inspection/get-et-results` |  |
| — | `courseapi/v3/course-inspection/get-et-task-status` |  |
| — | `courseapi/v3/course-inspection/get-question-datas` |  |
| — | `courseapi/v3/course-inspection/get-results` |  |
| — | `courseapi/v3/course-inspection/get-task-status` |  |
| — | `courseapi/v3/course-inspection/publish-data` |  |
| — | `courseapi/v3/course-inspection/publish-et-data` |  |
| — | `courseapi/v3/course-inspection/save-et-results` |  |
| — | `courseapi/v3/course-inspection/save-results` |  |
| — | `courseapi/v3/course-learn-log/delete` |  |
| — | `courseapi/v3/course-learn-log/is-public` |  |
| — | `courseapi/v3/course-learn-log/log` |  |
| — | `courseapi/v3/course-learn-log/my-course?course_id=` |  |
| — | `courseapi/v3/course-learn-note/is-public` |  |
| — | `courseapi/v3/course-learn-stumbleupon/down` |  |
| — | `courseapi/v3/course-learn-stumbleupon/experience` |  |
| — | `courseapi/v3/course-patrol/finish-patrol` |  |
| — | `courseapi/v3/course-share-resource/get-course-resource-share` |  |
| — | `courseapi/v3/course-share-resource/publish-resource` |  |
| — | `courseapi/v3/course-share-resource/qrcode` |  |
| — | `courseapi/v3/course-share-resource/share-resource-to-sub` |  |
| — | `courseapi/v3/course-stat/get-sub-interact?sub_id=` |  |
| — | `courseapi/v3/course-student-group/get-course-student-by-group` |  |
| — | `courseapi/v3/course-student-group/my-group-id` |  |
| — | `courseapi/v3/course-stumbleupon/down` |  |
| — | `courseapi/v3/course-stumbleupon/lists` |  |
| — | `courseapi/v3/course/share-sub` |  |
| — | `courseapi/v3/course2/click` |  |
| — | `courseapi/v3/finish-sub/del-discuss` |  |
| — | `courseapi/v3/finish-sub/essentialized-discuss` |  |
| — | `courseapi/v3/finish-sub/finish-sub` |  |
| — | `courseapi/v3/finish-sub/get-sub-top-discuss` |  |
| — | `courseapi/v3/finish-sub/my-sub-status` |  |
| — | `courseapi/v3/finish-sub/praise-discuss` |  |
| — | `courseapi/v3/finish-sub/top-discuss` |  |
| — | `courseapi/v3/inspection-data/add-feedback` |  |
| — | `courseapi/v3/inspection-data/del-feedback` |  |
| — | `courseapi/v3/inspection-data/list-feedback` |  |
| — | `courseapi/v3/inspection-data/sub-inspection-data?sub_id=` |  |
| — | `courseapi/v3/inspection-data/sub-inspection-history` |  |
| — | `courseapi/v3/inspection-plan/cancel-share` |  |
| — | `courseapi/v3/inspection-plan/change-inspection-status` |  |
| — | `courseapi/v3/inspection-plan/create-share-detail` |  |
| — | `courseapi/v3/inspection-plan/get-share-info` |  |
| — | `courseapi/v3/inspection-plan/share-log` |  |
| — | `courseapi/v3/inspection-plan/share-plan-list` |  |
| — | `courseapi/v3/knowledge-base/list-qa` |  |
| — | `courseapi/v3/knowledge/courses?page=` |  |
| — | `courseapi/v3/knowledge/subjects` |  |
| — | `courseapi/v3/matrix/begin-sub-distribute` |  |
| — | `courseapi/v3/multi-search/get-course-detail?course_id=` ★ | 课程元信息（multi-search，无流） |
| — | `courseapi/v3/multi-search/get-course-list` |  |
| — | `courseapi/v3/multi-search/get-course-teacher-others` |  |
| — | `courseapi/v3/multi-search/get-lecturer-course-list` |  |
| — | `courseapi/v3/multi-search/get-sub-detail` | 场次基础信息（无流） |
| — | `courseapi/v3/multi-search/get-sub-precondition` |  |
| — | `courseapi/v3/multi-search/get-tenant-sub-type` |  |
| — | `courseapi/v3/portal-home-setting/get-all-list` |  |
| — | `courseapi/v3/portal-home-setting/get-course-info` |  |
| — | `courseapi/v3/portal-home-setting/get-course-other-recommend` |  |
| — | `courseapi/v3/portal-home-setting/get-my-course-group-work` |  |
| — | `courseapi/v3/portal-home-setting/get-sub-grade-list?sub_id=` |  |
| — | `courseapi/v3/portal-home-setting/get-sub-info` ★ | 场次详情＝真实取流入口：data.live_url.{output,output_student,output_tts}.m3u8；回放 data.video_list[].preview_url |
| — | `courseapi/v3/portal-home-setting/get-sub-isolation-url?sub_id=` |  |
| — | `courseapi/v3/portal-record/add-comment` |  |
| — | `courseapi/v3/portal-record/del-comment` |  |
| — | `courseapi/v3/portal-record/get-course-comment` |  |
| — | `courseapi/v3/portal-record/get-sub-praise` |  |
| — | `courseapi/v3/portal-record/praise-comment` |  |
| — | `courseapi/v3/portal-record/sub-praise` |  |
| — | `courseapi/v3/portal-record/top-comment` |  |
| — | `courseapi/v3/sub-resource/cancel-resource` |  |
| — | `courseapi/v3/sub-resource/check-resource-download?sub_id=` |  |
| — | `courseapi/v3/sub-resource/check-resource-view?sub_id=` |  |
| — | `courseapi/v3/sub-resource/get-sub-resource` |  |
| — | `courseapi/v3/tencent/tencent-task/get-meeting-info` |  |
| — | `courseapi/v3/train-config/get-train-type` |  |
| — | `courseapi/v3/train/get-train-class` |  |
| — | `courseapi/v3/train/get-train-plan` |  |
| — | `courseapi/v3/web-socket/search-trans-result` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/course-collect` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/course-note` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/exam-score` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/export-note` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-file` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-ppt` |  |
| — | `courseapi/vlabpassportapi/v1/account-profile/rcourse/export/download-sub-trans` |  |
| — | `courseapi/vlabpassportapi/v1/account-profiles/collect` |  |
| — | `courseapi/vlabpassportapi/v1/account-profiles/sub-score` |  |
| — | `courseapi/vlabpassportapi/v1/category` |  |
| — | `courseapi/vlabpassportapi/v1/category/tree` |  |
| — | `courseapi/vlabpassportapi/v1/common/teachers?pageSize=9999` |  |
| — | `courseapi/vlabpassportapi/v1/course/member/add` |  |
| — | `courseapi/vlabpassportapi/v1/course/source/pretrial` |  |
| — | `courseapi/vlabpassportapi/v1/course/source/study/stats` |  |
| — | `courseapi/vlabpassportapi/v1/courselive` |  |
| — | `courseapi/vlabpassportapi/v1/courselive/subject` |  |
| — | `courseapi/vlabpassportapi/v1/courselives` |  |
| — | `courseapi/vlabpassportapi/v1/grade-tpl/create-tpl` |  |
| — | `courseapi/vlabpassportapi/v1/grade-tpl/del-tpl` |  |
| — | `courseapi/vlabpassportapi/v1/grade-tpl/tpl-list` |  |
| — | `courseapi/vlabpassportapi/v1/grade-tpl/update-tpl` |  |
| — | `courseapi/vlabpassportapi/v1/interactive` |  |
| — | `courseapi/vlabpassportapi/v1/interactive/subject` |  |
| — | `courseapi/vlabpassportapi/v1/member/list` |  |
| — | `courseapi/vlabpassportapi/v1/project-subjects` |  |
| — | `courseapi/vlabpassportapi/v1/projects` |  |
| — | `courseapi/vlabpassportapi/v1/teachclass/addmember` |  |
| — | `courseapi/vlabpassportapi/v1/teachclass/create?tenant_id=` |  |
| — | `courseapi/vlabpassportapi/v1/teachclass/importmember` |  |
| — | `courseapi/vlabpassportapi/v1/user/structure/members` |  |

## 3. coursesourceapi（待办/资源）（66 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| DELETE | `coursesourceapi/course/todo` |  |
| DELETE | `coursesourceapi/teachclass/mutildelete?tenant_id=` |  |
| GET | `coursesourceapi/course/todo` |  |
| GET | `coursesourceapi/v2/course/multitask/action` |  |
| GET | `coursesourceapi/v2/course/recommended` |  |
| GET | `coursesourceapi/v2/course/recommended/all` |  |
| GET | `coursesourceapi/v2/course/recommended/today` |  |
| GET | `coursesourceapi/v2/course/task-manage/grade` |  |
| POST | `coursesourceapi/course/todo` |  |
| POST | `coursesourceapi/device/camera/import` |  |
| PUT | `coursesourceapi/course/todo/done` |  |
| — | `coursesourceapi/behavior` |  |
| — | `coursesourceapi/behavior/peak` |  |
| — | `coursesourceapi/behavior/suspend` |  |
| — | `coursesourceapi/course/acr/reset` |  |
| — | `coursesourceapi/course/coursenotify` |  |
| — | `coursesourceapi/course/cr/baijiayun/room` |  |
| — | `coursesourceapi/course/cr/dingtalk_video_conference` |  |
| — | `coursesourceapi/course/cr/tencent-tcic/class` |  |
| — | `coursesourceapi/course/exercise` |  |
| — | `coursesourceapi/course/member-import` |  |
| — | `coursesourceapi/course/permission` |  |
| — | `coursesourceapi/course/pretrial` |  |
| — | `coursesourceapi/course/progress` |  |
| — | `coursesourceapi/course/stats/distribute` |  |
| — | `coursesourceapi/course/stats/study` |  |
| — | `coursesourceapi/course/stats/task` |  |
| — | `coursesourceapi/course/study-auth` |  |
| — | `coursesourceapi/course/subject-auth` |  |
| — | `coursesourceapi/course/subject-members` |  |
| — | `coursesourceapi/device/camera` |  |
| — | `coursesourceapi/device/camera/bind-room` |  |
| — | `coursesourceapi/device/camera/bind-stream` |  |
| — | `coursesourceapi/device/camera/call` |  |
| — | `coursesourceapi/device/camera/export` |  |
| — | `coursesourceapi/device/camera/lists` |  |
| — | `coursesourceapi/device/camera/scan-stream` |  |
| — | `coursesourceapi/device/camera/scan?type=` |  |
| — | `coursesourceapi/teachclass` |  |
| — | `coursesourceapi/teachclass/allmember` |  |
| — | `coursesourceapi/teachclass/delmember` |  |
| — | `coursesourceapi/teachclass/delschedule` |  |
| — | `coursesourceapi/teachclass/import` |  |
| — | `coursesourceapi/teachclass/schedulelist` |  |
| — | `coursesourceapi/teachclass/searchmember` |  |
| — | `coursesourceapi/v2/activity/add-user-by-self` |  |
| — | `coursesourceapi/v2/activity/info` |  |
| — | `coursesourceapi/v2/activity/list` |  |
| — | `coursesourceapi/v2/activity/my-activity-role` |  |
| — | `coursesourceapi/v2/activity/user-group` |  |
| — | `coursesourceapi/v2/activity/user-group/list` |  |
| — | `coursesourceapi/v2/activity/user-group/save-members` |  |
| — | `coursesourceapi/v2/course/ai-digitized-human` |  |
| — | `coursesourceapi/v2/course/ai-digitized-human-yq-close` |  |
| — | `coursesourceapi/v2/course/ai-resource` |  |
| — | `coursesourceapi/v2/course/ai-resource-point/down` |  |
| — | `coursesourceapi/v2/course/ai-resource-point/page-view` |  |
| — | `coursesourceapi/v2/course/evaluation_template/eva_template` |  |
| — | `coursesourceapi/v2/course/multitask/ai-setting` |  |
| — | `coursesourceapi/v2/course/multitask/get-sub-play-url` |  |
| — | `coursesourceapi/v2/course/multitask/task` |  |
| — | `coursesourceapi/v2/course/questionnaire/info` |  |
| — | `coursesourceapi/v2/course/study/timer` |  |
| — | `coursesourceapi/v2/course/sub-commit/questionnaire` |  |
| — | `coursesourceapi/v2/course/task-manage/course/task` |  |
| — | `coursesourceapi/v2/course/trans-click` |  |

## 4. cmsapi（门户/菜单/公告）（19 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `cmsapi/v1/menus/get-login-menus` |  |
| GET | `cmsapi/v1/play-template/get-tenant-modules?pcode=homepage_modules` |  |
| GET | `cmsapi/v1/portal-setting/get-tenant-modules` |  |
| GET | `cmsapi/v1/web-notice/get-notice-detail` |  |
| GET | `cmsapi/v1/web-notice/get-notice-list` |  |
| — | `cmsapi/v1/adv/banner-lists?tag=Series_Course_Banner&tenant_code=` |  |
| — | `cmsapi/v1/collect-option/collect-option` |  |
| — | `cmsapi/v1/content/accumulation` |  |
| — | `cmsapi/v1/content/info` |  |
| — | `cmsapi/v1/content/lists` |  |
| — | `cmsapi/v1/nav/lists` |  |
| — | `cmsapi/v1/play-template/get-config` |  |
| — | `cmsapi/v1/play-template/problem` |  |
| — | `cmsapi/v1/setting/info` |  |
| — | `cmsapi/v1/style-module/get-tenant-use-module?use_web=homepage&type=header_footer` |  |
| — | `cmsapi/v1/web-notice/alert-notice` |  |
| — | `cmsapi/v1/web-notice/get-notice-alert` |  |
| — | `cmsapi/v1/web-notice/read-notice` |  |
| — | `cmsapi/v1/website/info` |  |

## 5. messageapi（消息通知）（2 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `messageapi/api/msg/info` |  |
| GET | `messageapi/api/msg/lists` |  |

## 6. pptnote（课件笔记）（16 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `pptnote/v1/searchhistory` |  |
| GET | `pptnote/v1/searchlist` |  |
| POST | `pptnote/v1/delhistory` |  |
| — | `pptnote/v1/course/add-dot` |  |
| — | `pptnote/v1/course/del-dot` |  |
| — | `pptnote/v1/course/dot-list` |  |
| — | `pptnote/v1/course/get-course-note-list` |  |
| — | `pptnote/v1/course/take-notes` |  |
| — | `pptnote/v1/delhistorybyname` |  |
| — | `pptnote/v1/get/course/watermark?type=` |  |
| — | `pptnote/v1/get/image?font-size=18&opacity=1&rotate=0&width=850&height=450&px=10&py=10&model=2&_token=` |  |
| — | `pptnote/v1/inserthistory` |  |
| — | `pptnote/v1/schedule/search-ppt` |  |
| — | `pptnote/v1/search/keywords/terms` |  |
| — | `pptnote/v1/search?` |  |
| — | `pptnote/v1/upload/image?sync=1` |  |

## 7. spidermaterial（知识图谱/智能体）（176 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `spidermaterial/spider-material/web/knowledgeGraph/getDifficulty` |  |
| GET | `spidermaterial/spider-material/web/knowledgeGraph/getImportant` |  |
| GET | `spidermaterial/spider-material/web/knowledgeGraph/getNodeType` |  |
| GET | `spidermaterial/spider-material/web/knowledgeGraph/getTemplate` |  |
| GET | `spidermaterial/spider-material/web/knowledgeGraph/platform/graph` |  |
| GET | `spidermaterial/spider-material/web/knowledgeGraph/platformsAndSystemIds` |  |
| GET | `spidermaterial/spider-material/web/productMainResource/allsearchResource` |  |
| GET | `spidermaterial/spider-material/web/productMainResource/findMyPage` |  |
| GET | `spidermaterial/spider-material/web/rp/resource/pageUserResource` |  |
| GET | `spidermaterial/spider-material/web/rpAdminResource/pageAdminResource` |  |
| POST | `spidermaterial/spider-material/client/chatgpt/transquestion` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/delete` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/findPage` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/matchResult` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/resource/findPage` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/resource/questions` |  |
| POST | `spidermaterial/spider-material/web/aiMatchingTaskList/retry` |  |
| POST | `spidermaterial/spider-material/web/knowledgeGraph/batchDeleteVertex` |  |
| POST | `spidermaterial/spider-material/web/knowledgeGraph/markDifficulty` |  |
| POST | `spidermaterial/spider-material/web/knowledgeGraph/markImportant` |  |
| POST | `spidermaterial/spider-material/web/knowledgeGraph/markNodeType` |  |
| POST | `spidermaterial/spider-material/web/knowledgeGraph/pullVertex` |  |
| POST | `spidermaterial/spider-material/web/knowledgePoints/confirm/import` |  |
| POST | `spidermaterial/spider-material/web/productGroupMainResource/findPage` |  |
| POST | `spidermaterial/spider-material/web/rp/ktsl/es/search` |  |
| POST | `spidermaterial/spider-material/web/rpa/sign` |  |
| POST | `spidermaterial/spider-material/web/upload/image` |  |
| — | `spidermaterial/spider-material/test/knowledgeGraph/getImproveTasks` |  |
| — | `spidermaterial/spider-material/web/aiMatchingTaskList/aiMatchResult` |  |
| — | `spidermaterial/spider-material/web/aiMatchingTaskList/updateMatchResultResourceVal` |  |
| — | `spidermaterial/spider-material/web/aitask/async/getPPTData` |  |
| — | `spidermaterial/spider-material/web/cloumnTemplate/viewTemplate` |  |
| — | `spidermaterial/spider-material/web/cmc/getTenantConfigFromCmc` |  |
| — | `spidermaterial/spider-material/web/download/dlUrl` |  |
| — | `spidermaterial/spider-material/web/graph/xkfl/getXkflData` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addAiMatchCourseVideo` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addChildVertexsByLevel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addCourseVideo` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addDescription` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addImproveTasks` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addNewElectronicTextbooks` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addRelation` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/addResource` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/aiAddQuestions` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/aiDeleteQuestions` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/aiDeleteResources` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchAddChildVertex` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchAddChildVertexs` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchAiAddQuestions` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchDeleteCourseVideo` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchDeleteResource` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchMoveQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/batchMoveResource` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/construct/enter` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/construct/exit?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/construct/query` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteCourseVideo` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteRelation` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteRelationPPT` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteTextBookCatalog?id=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/deleteVertex` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/editQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/exportGraph` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/exportGraphVersion1` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/exportWord` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/exportXmind` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/findEnableFrontOrBackVertexByPage` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/findEnableVertexByPage` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/findPublishedPage?keyword=&pageNumber=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/findRelationByPage?pageNumber=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getElectronicTextbooks?id=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getFailTextCatalog?graphId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getFrontAndBack` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getHistoryLabel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getImproveTasks` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getLabel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getOutLineAndRecommend?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getQuestionTemplateUrl` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getResourceList?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getResourceMountRate` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getRootVertex` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getSubTreeStruct` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getSubVertexAllChildLevel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getTemplateDownloadURL` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getTreeStruct` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/getVertexAllChildLevel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/graph/allVertext` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/graph/root` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/graph/tree` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/graphInfo?id=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/importLearnNavigate` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/initCognitiveGoals` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/kcdgImport` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPath` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPath/init` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPath/move` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPath/publish` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPath/remove` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/leaningPaths` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/maxRoute` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/modifyFrontBack` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/modifyLabel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/moveQuestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/moveResource` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/notInLeaningPath` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseExcel` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseExcelVersion1` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseExcelVersion2` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseTextCatalog` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseWord` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseXmind?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/parseZip?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platform/aimatchquestion` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platform/notMatchedQuestions` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platform/questionTypes` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platform/refresh` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platform?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/platforms` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/publish` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/queryTextBookRecProgress?batchTaskId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/question/parseExcel?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/recommend/subtree` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/relationCourseList` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/relationResourceList` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/removeElectronicTextbooks` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/removeImproveTasks` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/resource/knowledges` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/resource/rename` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/resource/xxt` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/search` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/static/publishedGraph/course` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/unfoldVertex` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/updateExtensionJson` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/updateVideoResourceTime` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/updateknowledgePointName` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/uploadTextBookCatalog` |  |
| — | `spidermaterial/spider-material/web/knowledgeGraph/viewTimes` |  |
| — | `spidermaterial/spider-material/web/knowledgeGroup/groups` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/confirm/remove` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/confirm/removed` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/confirm/restore` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/exportNotImported` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/findOneBatch` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/getRootVertex` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/getTreeStruct` |  |
| — | `spidermaterial/spider-material/web/knowledgePoints/getVertexAllChildLevel` |  |
| — | `spidermaterial/spider-material/web/knowledgeQuestion/confirImport` |  |
| — | `spidermaterial/spider-material/web/knowledgeQuestion/import` |  |
| — | `spidermaterial/spider-material/web/knowledgeQuestion/questions` |  |
| — | `spidermaterial/spider-material/web/knowledgeRelation/findPage` |  |
| — | `spidermaterial/spider-material/web/knowledgeSourceCognitivegoals/batchDelete` |  |
| — | `spidermaterial/spider-material/web/knowledgeSourceCognitivegoals/batchModifyCognitive` |  |
| — | `spidermaterial/spider-material/web/knowledgeSourceCognitivegoals/cognitivegoals` |  |
| — | `spidermaterial/spider-material/web/knowledgeSourceCognitivegoals/modifyCognitive?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgeSourceCognitivegoals/updateCognitivegoals?vertexId=` |  |
| — | `spidermaterial/spider-material/web/knowledgepoint/getMarkMessage` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/allProcess?graphId=` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/createAnnotationTask` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/getAnnotationPath` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/task` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/tasks` |  |
| — | `spidermaterial/spider-material/web/layoutAnalysis/uploadPdf` |  |
| — | `spidermaterial/spider-material/web/milvus/aiIntelligentMatch` |  |
| — | `spidermaterial/spider-material/web/milvus/aiIntelligentMatchProcess` |  |
| — | `spidermaterial/spider-material/web/productGroupMainResource/batchDelete` |  |
| — | `spidermaterial/spider-material/web/productGroupMainResource/batchSave` |  |
| — | `spidermaterial/spider-material/web/productGroupMainResource/delete` |  |
| — | `spidermaterial/spider-material/web/progressTask/getProgressTask/1` |  |
| — | `spidermaterial/spider-material/web/resourceRelationMap/getSlaveResourcesByMasterId` |  |
| — | `spidermaterial/spider-material/web/rp/resource/allSercherResource?keywords=` |  |
| — | `spidermaterial/spider-material/web/rp/resource/detail?id=` |  |
| — | `spidermaterial/spider-material/web/rp/resource/pageAllResource?keywords=` |  |
| — | `spidermaterial/spider-material/web/wps/signature` |  |

## 8. tenantapi（租户）（4 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `tenantapi/v1/education_lv` |  |
| — | `tenantapi/v1/configkey?key=tongjiapi.TONGJIAPI_CFG_XAPI` |  |
| — | `tenantapi/v1/systemkey` |  |
| — | `tenantapi/v1/tenantclient?id=` |  |

## 9. vlabpassportapi（实验/学习记录）（19 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `vlabpassportapi/v1/multis` |  |
| — | `vlabpassportapi/person/course-api/get-course-detail` | 课程元信息（multi-search，无流） |
| — | `vlabpassportapi/person/course-api/get-course-subject-info` |  |
| — | `vlabpassportapi/v1/account-profile/course` |  |
| — | `vlabpassportapi/v1/account-profile/study` |  |
| — | `vlabpassportapi/v1/course-apply/member-apply?id=` |  |
| — | `vlabpassportapi/v1/course/member/add` |  |
| — | `vlabpassportapi/v1/course/term-list` |  |
| — | `vlabpassportapi/v1/member/list` |  |
| — | `vlabpassportapi/v1/question/answer-list` |  |
| — | `vlabpassportapi/v1/question/create-answer` |  |
| — | `vlabpassportapi/v1/question/create-question` |  |
| — | `vlabpassportapi/v1/question/del-answer` |  |
| — | `vlabpassportapi/v1/question/del-question` |  |
| — | `vlabpassportapi/v1/question/question-list` |  |
| — | `vlabpassportapi/v1/question/update-answer` |  |
| — | `vlabpassportapi/v1/question/update-question` |  |
| — | `vlabpassportapi/v1/resources` |  |
| — | `vlabpassportapi/v1/user/structures` |  |

## 10. crmsapi（资源目录）（2 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `crmsapi/crms/product/api/getCatalogs` |  |
| POST | `crmsapi/crms/product/api/getResourceDetail` |  |

## 11. ermsapi（资源统计）（2 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `ermsapi/resource/statistics/public` |  |
| — | `ermsapi/user/resource/statistics` |  |

## 12. 其它（14 个）

| 方法 | 路径 | 说明 |
|---|---|---|
| DELETE | `activities/profile` |  |
| DELETE | `activities/state` |  |
| DELETE | `userapi/v1/mynav` |  |
| GET | `activities` |  |
| GET | `activities/profile` |  |
| GET | `activities/state` |  |
| GET | `statements` |  |
| GET | `userapi/v1/college/list` |  |
| GET | `userapi/v1/mynav` |  |
| POST | `statements` |  |
| POST | `userapi/v1/mynav` |  |
| POST | `userapi/v1/mynav/sort` |  |
| POST | `userapi/v1/tutor` |  |
| PUT | `userapi/v1/mynav` |  |

## 附：统计

- 提取到的 (方法,路径) 条目：**644**
- courseapi：324
- coursesourceapi：66
- cmsapi：19
- messageapi：2
- pptnote：16
- spidermaterial：176
- tenantapi：4
- vlabpassportapi：19
- crmsapi：2
- ermsapi：2
- other：14
