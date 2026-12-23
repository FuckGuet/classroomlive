# pcportal 多因子绕过可行性复测（2026-12-23 15:5x）

> 目标：`https://pcportal.guet.edu.cn/`
> 账号：`<测试学号>`（学校提供、授权测试；口令不在此文档明文记录）
> 依据：`docs/mfa-ticket-flow.md`（课堂站 CAS 直签 ticket 流程）
> 结论一句话：**不能。** 该账号在 pcportal 上同样被"非可信浏览器多因子"拦截，文档里的
> `skipTmpReAuth=true` 直签 ticket 在 pcportal **不生效**，且该账号只开通了"微信扫码"一种因子，
> 纯程序（仅账号+密码）无法完成二次认证。

---

## 1. 站点与认证拓扑（实测）

| 项 | 值 |
|---|---|
| pcportal 入口 | `GET https://pcportal.guet.edu.cn/` → `301` |
| 跳转授权 | `https://cas.guet.edu.cn/authserver/oauth2.0/authorize?client_id=1127287017640329216&redirect_uri=https%3A%2F%2Fpcportal.guet.edu.cn%2Fsopcb&response_type=code&scope=user_info&state=...&nonce=SUDY_NONCE` |
| CAS 登录页 | `https://cas.guet.edu.cn/authserver/login?service=<callbackAuthorize...>`，`200`，页面含 `execution=e1s1`、`pwdEncryptSalt=<16字符>` |
| 结论 | **与 classroom 同一套 Apereo CAS（`cas.guet.edu.cn`）**，登录页结构、密码 AES 加密方式完全一致，仅 `client_id` / `redirect_uri` 不同（classroom=`1222565521865736192`，pcportal=`1127287017640329216`）。 |

因此"迁移到其它 CAS 服务"的前置条件成立——**能不能绕过，取决于 CAS 对该 service 的多因子策略，而不是站点本身。**

## 2. 逐条实测结果（账号密码正确，已进主认证）

| 步骤 | 请求 | 结果 |
|---|---|---|
| 主认证 | `POST /authserver/login`（username + `encryptAES(pwd,pwdEncryptSalt)` + execution + `skipTmpReAuth=true`） | `302 → /authserver/reAuthCheck/reAuthLoginView.do?isMultifactor=true&service=<pcportal callback>`，并下发 `CASTGC`（说明**密码校验通过**） |
| 多因子页 | `GET reAuthLoginView.do` | `200`；可见文本「你好，<用户姓名> / 你本次登录为非可信浏览器登录，需完成多因子认证」；`reAuthParams.reAuthType="8"`，`pluginId=REAL_PERSON_PLUGIN_ALI_PAY` → **微信 APP 扫码** |
| 关键绕过 ① | `GET /authserver/login?service=<同一service>&skipTmpReAuth=true`（携带 CASTGC） | `302 → reAuthLoginView.do`，**没有 `code=ST-`**（未出票） |
| 关键绕过 ② | 同上，`skipTmpReAuth=1` | `302 → reAuthLoginView.do`，未出票 |
| 关键绕过 ③ | `GET /authserver/login?service=...&isMultifactor=false` | `302 → reAuthLoginView.do`，未出票 |
| 关键绕过 ④ | `GET /authserver/login?service=...&reAuth=false` | `302 → reAuthLoginView.do`，未出票 |
| 认证密码因子 | `POST /authserver/reAuthCheck/reAuthSubmit.do`（reAuthType=2/7/""，password=encryptAES(pwd, reAuthParams.pwdEncryptSalt)） | `{"msg":"认证失败","code":"reAuth_failed"}`（用登录口令）/ `{"msg":"应用未注册","code":"reAuth_unauthorized"}`（service 参数处理不同时）。该账号未开通"认证密码"因子，走不通 |

要点：
- `CASTGC`（TGC）确实拿到了，但它是"**仅主认证、MFA 未完成**"的半成品票据；
  `skipTmpReAuth` 只能跳过"临时二次认证"，**跳不过"该浏览器/该次登录被判定需要 MFA"这一强制态**。
- 该账号在 pcportal 可用的因子只有 **微信扫码（type 8）**，属于"真人认证插件"，
  不存在可程序化的密码/OTP 因子。

### 2.1 机制（来自 CAS 官方 `reAuth.js`，本地留存于 `<local>/reAuth.js`）

- `skipTmpReAuth` **不是独立的取票开关**。页面 `doLogin()` 在提交前先弹「可信设备」弹窗：
  - 「仅本次登录」→ `loginParams.skipTmpReAuth = false` → 提交
  - 「信任此设备」→ `loginParams.skipTmpReAuth = true` → 提交
- 两者都走 `POST /reAuthCheck/reAuthSubmit.do`，而且**必须同时带一次真实因子**
  （微信扫码的 `uuid` / 短信 `dynamicCode` / 认证密码 `password`，按 `reAuthType` 取其一）。
- 成功后前端只做 `window.location.href = /login?service=…`，**URL 里并不带 `skipTmpReAuth`**；
  "下次免二次认证"靠的是服务器在 `reAuthSubmit.do` 成功时种下的**可信设备 cookie（`happyVoyage`）**。
- 结论：只有"**刚完成过一次真实 MFA / 已被记为可信设备**"的会话，`skipTmpReAuth`（或带可信 cookie 的 `/login`）
  才会被放行。**冷会话（新 cookie jar、没做过 MFA）一律回到 reAuth 页**——这正是本次复测的现象。


## 3. 为什么 classroom 站"刚开始可以"？（更正 v2）

> 前面两版解释（"有人扫码"、"本机已有可信会话"）都被否掉了：
> - 无扫码（Edge 里微信页最早 14:52，14:43 前后无浏览器动作）；
> - **该账号从未在这台设备上登录过**——所以本机不存在"它的登录态/信任"。Edge 里那些 guet 的 SSO/微信记录只能说明这台机器登过学校系统，不能证明是 `<测试学号>`，不能拿来当证据。

**唯一能站住的硬事实（文件时间戳）：**
- `data/reAuth.html` 最后写入 `14:40:28`，内容是 **classroom 的**二次认证页（`client_id=1222565521865736192`）。
- `data/session.json` 写入 `14:43:28`（该账号 JWT，`exp`=次日 14:43）。
- `src/client/cas.rs` 的逻辑：只有登录 `POST` 落到 `reAuth` 页时才会重写 `data/reAuth.html`。若 14:43 真的在本机用密码登录并撞到多因子，这个文件应在 **14:43** 被重写；实际停在 **14:40**。
- ⇒ **14:43 那次并没有在本机触发 MFA 页**，JWT 不是"本机密码登录→撞 MFA→跳过"得来的。

**结合"账号从没在这台设备登录过"，只有两种可能，且都不是"绕过 MFA"：**
1. **JWT 是从别处已认证的会话导进来的**（程序自带"浏览器登录取票" `/api/login/token`：把别处的 `_token` 粘进来）。这最符合"从没在本机登录"——本机根本没登，只是导入了一张别处签发的票。`data/state.json` 里 `credentials` 为 `null` 也与"没走过密码登录并 save"吻合。
2. 当时该账号对 classroom 的**二次认证恰好没生效**（例如在「个人中心/偏好设置」把它关了，或系统彼时未强制），密码登录直接出票；后来又被要求。

不管哪种：**都不存在"本机冷登录绕过 MFA"的方法。** 现在对 pcportal 没有任何现成会话可导入，冷登录（账号+密码）必然弹微信 MFA；classroom 那条 JWT 还在有效期（`exp` 明天 14:43），所以旧 API 还能用，但再想"重新登录一次"一样要 MFA。

> 说明：此前的"14:43 搭了本机已有信任"结论**作废**（基于对 Edge 历史的误用）。真实来源仍无法仅凭本机文件 100% 断定是导入还是当时未强制，上面两种是仅有的自洽解释。




## 4. 真正可用的替代路径（按可靠性排序）

1. **首次在浏览器完成微信扫码并勾选"信任此设备/信任此浏览器"**，之后同一浏览器持有的
   `CASTGC` + `happyVoyage` cookie 即为"可信设备"。此后程序只要复用这两个 cookie 请求
   `authorize`，即可直接拿到 pcportal 的 `code`（无需再 MFA），再 `GET /sopcb?code=` 完成会话。
   —— 这是最贴近原流程的可行做法。
2. **在「个人中心 / 偏好设置」取消 pcportal 这个应用的多因子校验**。reAuth 页明确写：
   「当前应用校验属于用户可选行为，若无需校验，可前往 个人中心/偏好设置 中取消 微信扫码 短信验证码」。
   关掉后，该账号对 pcportal 的密码登录将不再要求二次认证。
3. **浏览器登录取票**：在浏览器正常登录 pcportal（完成微信扫码）后，导出其会话
   （pcportal 侧 cookie / `_token`）导入本地客户端，等价于"人肉完成 MFA 一次"。

## 5. 复现方式

```powershell
# tools/probe_cas_mfa.ps1：对任意"会跳 CAS 的入口"跑一遍 主认证 -> 各跳过开关 -> reAuthSubmit
$env:PROBE_USER='<测试学号>'
$env:PROBE_PWD='<测试账号口令>'
$env:PROBE_START='https://pcportal.guet.edu.cn/'   # 换成 classroom 的 casapi 入口即测课堂站
powershell -NoProfile -ExecutionPolicy Bypass -File tools\probe_cas_mfa.ps1
```
密码 AES 加密由 `tools/_aesenc.py`（AES-128-CBC / PKCS7，`random64+pwd`，key=pwdEncryptSalt, iv=random16）生成，
与 `src/client/cas.rs::encrypt_password` 完全一致。

---

附：本次保存的现场页面 `data/pcportal-reAuth.html`（pcportal 的二次认证页，含 `reAuthParams`）。
