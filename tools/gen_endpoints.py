# -*- coding: utf-8 -*-
"""从 GUET 前端 bundle 提取全部接口，生成 docs/endpoints.md。"""
import re, glob, io, os

BASE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.environ.get("GUET_DUMP_ROOT", os.path.dirname(BASE))
OUT = os.path.join(BASE, "docs", "endpoints.md")
files = [os.path.join(ROOT, "guet_app.js")] + glob.glob(os.path.join(ROOT, "chunks", "*.js"))

pat_a = re.compile(r'method\s*:\s*"(get|post|put|delete|patch)"\s*,\s*url\s*:\s*"([^"]+)"', re.I)
pat_b = re.compile(r'url\s*:\s*"([^"]+)"\s*,\s*method\s*:\s*"(get|post|put|delete|patch)"', re.I)
# 路径-only 扫描
svc = r"(courseapi|passportapi|coursesourceapi|cmsapi|messageapi|pptnote|spidermaterial|tenantapi|vlabpassportapi|crmsapi|ermsapi)"
pat_c = re.compile(r'["\'](\.?/?%s/[A-Za-z0-9_\-./]+(?:\?[^"\']*)?)["\']' % svc)

pairs = {}          # (method,path) -> True
paths_only = set()
for f in files:
    t = open(f, encoding="utf-8", errors="replace").read()
    for m in pat_a.finditer(t):
        pairs[(m.group(1).upper(), m.group(2))] = True
    for m in pat_b.finditer(t):
        pairs[(m.group(2).upper(), m.group(1))] = True
    for m in pat_c.finditer(t):
        paths_only.add(m.group(1))

def norm(p):
    p = p.strip()
    if p.startswith("./"):
        p = p[2:]
    if p.startswith("/"):
        p = p[1:]
    p = p.replace("courseapi/courseapi/", "courseapi/")
    p = re.sub(r"/{2,}", "/", p)
    p = p.rstrip("/")
    return p

def path_key(u):
    return u.split("?", 1)[0]

# (method, path_noquery) -> display path（优先带 query 的最长串）
buckets = {}
def put(mth, u):
    u = norm(u)
    if len(u) < 6:
        return
    k = (mth, path_key(u))
    old = buckets.get(k)
    if old is None or (("?" in u) and ("?" not in old)) or len(u) > len(old):
        buckets[k] = u

for (mth, u) in pairs:
    put(mth, u)
# 路径-only：仅当没有同 path 的 method 记录时加入
known_keys = {path_key(u) for (_m, u) in buckets.values()} if False else {k[1] for k in buckets}
for p in paths_only:
    p = norm(p)
    if path_key(p) not in known_keys:
        put("—", p)

rows = {(k[0], v) for k, v in buckets.items()}

def service_of(u):
    for s in ["courseapi", "passportapi", "coursesourceapi", "cmsapi", "messageapi", "pptnote",
              "spidermaterial", "tenantapi", "vlabpassportapi", "crmsapi", "ermsapi"]:
        if ("/%s/" % s in u) or u.startswith(s + "/") or ("/%s?" % s in u):
            return s
    return "other"

USED = [
    "courseapi/v2/course-live/search-live-course-list",
    "courseapi/v2/course-live/get-my-course-day",
    "courseapi/v2/course-live/get-my-course-month",
    "courseapi/v3/portal-home-setting/get-sub-info",
    "courseapi/index.php/v2/meta/getscreenstream",
    "courseapi/v3/multi-search/get-course-detail",
    "courseapi/v3/graduate/get-play-data",
    "courseapi/v2/resource/get-sign-info",
    "userapi/v1/infosimple",
]

NOTES = {
    "search-live-course-list": "今日/全部课程列表（本项目主用）：need_time_quantum,unique_course,with_sub_duration,with_sub_data,search_time,quantum_id,tenant",
    "get-my-course-day": "我的课程（当日，按日期时间戳分组的 {course:[],section:}）",
    "get-my-course-month": "我的课程（按月，list[] 每项含 course[]）",
    "get-sub-info": "场次详情＝真实取流入口：data.live_url.{output,output_student,output_tts}.m3u8；回放 data.video_list[].preview_url",
    "get-sub-detail": "场次基础信息（无流）",
    "getscreenstream": "RTC 机位：sub_id → result.data[{type,stream_id,is_gortc,stream_m3u8}]；非 gortc 用 /live/<stream_id>.m3u8",
    "get-course-detail": "课程元信息（multi-search，无流）",
    "get-play-data": "研究生回放口（本科返回 code=2003）",
    "download-play-data": "研究生回放下载口",
    "auth-play-data": "研究生回放鉴权口",
    "get-sign-info": "资源预览签名（tenant_id,username,resource_id → to_hash-hashed）",
    "infosimple": "当前登录用户简要信息",
}

def note_for(u):
    for k, v in NOTES.items():
        if u.endswith("/" + k) or ("/" + k + "?") in u or u.endswith(k):
            return v
    if any(x in u for x in USED):
        return "本项目已使用"
    return ""

def is_used(u):
    return any(x in u for x in USED)

groups = {}
for (mth, u) in rows:
    g = service_of(u)
    groups.setdefault(g, []).append((mth, u))

order = ["courseapi", "passportapi", "coursesourceapi", "cmsapi", "messageapi",
         "pptnote", "spidermaterial", "tenantapi", "vlabpassportapi", "crmsapi", "ermsapi", "other"]

o = io.StringIO()
o.write("# 全部接口清单（docs/endpoints.md）\n\n")
o.write("> 来源：`https://classroom.guet.edu.cn/static/js/app.*.js` 及其 68 个懒加载 chunk（真实抓取）。\n")
o.write("> 生成时间：2026-12-23。★ = 本项目直接使用；— 表示只在前端字符串里出现方法未定（多为 GET）。\n")
o.write("> 全部请求需 `Authorization: Bearer <JWT>`（除 CAS 登录相关）；域名根 `https://classroom.guet.edu.cn`。\n\n")

o.write("## 0. 认证 / CAS（手工补录，含真实链路）\n\n")
o.write("| 方法 | 路径 | 说明 |\n|---|---|---|\n")
cas = [
    ("GET", "/casapi/index.php?r=auth/login&forward=…&tenant_code=21", "登录入口，302 到 CAS authorize"),
    ("GET", "/casapi/index.php?r=auth/cmc-loginout&tenant_code=21", "退出登录"),
    ("GET", "/authserver/oauth2.0/authorize?redirect_uri=…&response_type=code&client_id=…", "OAuth2 授权，302 到 login"),
    ("GET", "/authserver/login?service=…callbackAuthorize…", "登录页（execution / pwdEncryptSalt）"),
    ("GET", "/authserver/checkNeedCaptcha.htl?username=…", "是否需要图形验证码"),
    ("GET", "/authserver/getCaptcha.htl", "取图形验证码"),
    ("POST", "/authserver/login", "提交账密（AES 加密）+ execution"),
    ("GET", "/authserver/oauth2.0/callbackAuthorize?…&code=ST-…", "ticket 回调"),
    ("GET", "/authserver/reAuthCheck/reAuthLoginView.do?isMultifactor=true&service=…", "多因子二次认证页"),
    ("POST", "/authserver/reAuthCheck/reAuthSubmit.do", "二次认证提交（reAuthType=2/7/'' 认证密码）"),
    ("GET", "/authserver/reAuthCheck/getRandomQuestion.do", "取安全问题"),
    ("GET", "/authserver/login?service=…&skipTmpReAuth=true", "★ 直签 ticket（跳过临时二次认证）"),
]
for m, u, d in cas:
    o.write("| %s | `%s` | %s |\n" % (m, u, d))

o.write("\n## 1. 本项目已使用的上游接口\n\n")
o.write("| 方法 | 路径 | 说明 |\n|---|---|---|\n")
for (mth, u) in sorted(rows):
    if is_used(u):
        o.write("| %s | `%s` | %s |\n" % (mth, u, note_for(u) or "本项目已使用"))

names = {"courseapi": "courseapi（课程/直播/回放主服务）",
         "passportapi": "passportapi（个人中心/学习记录）",
         "coursesourceapi": "coursesourceapi（待办/资源）",
         "cmsapi": "cmsapi（门户/菜单/公告）",
         "messageapi": "messageapi（消息通知）",
         "pptnote": "pptnote（课件笔记）",
         "spidermaterial": "spidermaterial（知识图谱/智能体）",
         "tenantapi": "tenantapi（租户）",
         "vlabpassportapi": "vlabpassportapi（实验/学习记录）",
         "crmsapi": "crmsapi（资源目录）",
         "ermsapi": "ermsapi（资源统计）",
         "other": "其它"}

idx = 2
for g in order:
    if g not in groups or not groups[g]:
        continue
    items = sorted(groups[g])
    o.write("\n## %d. %s（%d 个）\n\n" % (idx, names.get(g, g), len(items)))
    o.write("| 方法 | 路径 | 说明 |\n|---|---|---|\n")
    for (mth, u) in items:
        mark = " ★" if is_used(u) else ""
        o.write("| %s | `%s`%s | %s |\n" % (mth, u, mark, note_for(u)))
    idx += 1

o.write("\n## 附：统计\n\n")
o.write("- 提取到的 (方法,路径) 条目：**%d**\n" % len(rows))
for g in order:
    if g in groups:
        o.write("- %s：%d\n" % (g, len(groups[g])))

open(OUT, "w", encoding="utf-8").write(o.getvalue())
print("written", OUT, "rows", len(rows))
