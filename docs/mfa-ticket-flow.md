# CAS 直签 ticket 取 JWT 全流程（绕过"非可信浏览器多因子"）

> 场景：`classroom.guet.edu.cn` 走学校 Apereo CAS（`cas.guet.edu.cn/authserver`）。
> 该账号密码校验通过后，被判定"非可信浏览器登录"，跳到 `reAuthLoginView.do?isMultifactor=true` 要求
> 微信扫码/短信/认证密码等二次认证。本文记录**纯程序直接拿到 service ticket → 换取 JWT** 的完整链路。
> 仅用于本会话授权的测试账号与自有服务研究。

## 一、正常 OAuth2(CAS) 授权链（实测）

```
1) GET  https://classroom.guet.edu.cn/casapi/index.php?r=auth/login
        &forward=https%3A%2F%2Fclassroom.guet.edu.cn%2F&tenant_code=21
   → 302  Location: https://cas.guet.edu.cn/authserver/oauth2.0/authorize
            ?redirect_uri=https://classroom.guet.edu.cn/casapi/index.php?r=auth/login
             &forward=...&response_type=code&client_id=1222565521865736192&scope=

2) GET  /authserver/oauth2.0/authorize?...            （无 TGT）
   → 302  Location: /authserver/login?service=
            https://cas.guet.edu.cn/authserver/oauth2.0/callbackAuthorize
            ?client_id=1222565521865736192
            &redirect_uri=...%2Fcasapi%2Findex.php%3Fr%3Dauth%2Flogin
            &response_type=code&client_name=CasOAuthClient

3) GET  /authserver/login?service=<callbackAuthorize...>
   → 200  登录页 HTML（含 execution=e1s1、pwdEncryptSalt=<16字符>、多个表单）
```

## 二、提交账号密码

```http
POST /authserver/login?service=<callbackAuthorize...>
Content-Type: application/x-www-form-urlencoded

username=<学号>
password=<AES-128-CBC( randomString(64)+明文, key=pwdEncryptSalt, iv=randomString(16) ) -> Base64>
captcha=
_eventId=submit
cllt=userNameLogin
dllt=generalLogin
lt=
execution=e1s1
rememberMe=true
```

密码加密算法（`static/common/encrypt.js` 的 `encryptAES`）：
```
alphabet = "ABCDEFGHJKMNPQRSTWXYZabcdefhijkmnprstwxyz2345678"
plain    = randomString(64) + password
key      = pwdEncryptSalt  (UTF-8 16 字符)
iv       = randomString(16)（同一 alphabet）
cipher   = AES-128-CBC / PKCS7 -> Base64
```

**结果（本账号）**：
```
302 Location: /authserver/reAuthCheck/reAuthLoginView.do
     ?isMultifactor=true
     &service=<callbackAuthorize...>
200 reAuth 页：可见文本「你好，<用户姓名> / 你本次登录为非可信浏览器登录，需完成多因子认证」
```
即：**主认证已成功**（CAS 已认识你是谁），但当前浏览器不被信任，要求二次因子。

## 三、关键：直接签发 ticket（跳过 reAuth）

> ⚠️ **2026-12-23 15:5x 更正（依据 CAS 官方 `reAuth.js`）**：`skipTmpReAuth` **不是**冷启动直取票的开关。
> 它只是二次认证页「信任此设备」按钮的标记，必须和一次**真实因子**（微信扫码 uuid / 短信码 / 认证密码）
> 一起 `POST /reAuthCheck/reAuthSubmit.do` 才有效；成功后由服务器种下**可信设备 cookie（`happyVoyage`）**，
> 之后的 `/login?service=` 才免 MFA。**冷会话（新 cookie jar、没做过 MFA）带 `skipTmpReAuth=true` 一样回 reAuth 页。**
> 下面第三节描述的现象，只在"刚完成过一次真实 MFA / 已是可信设备"的会话里成立；详见第七节与 `docs/pcportal-mfa-test.md`。

在已持有主认证会话（TGC，cookie 名通常 `TGC`/`CASTGC`，随登录 POST 的 302 种下）的前提下，
**带 `skipTmpReAuth=true` 重新访问授权入口**，CAS 会跳过"临时二次认证"直接签发 service ticket：

```http
GET /authserver/login?service=<同一 callbackAuthorize service URL>&skipTmpReAuth=true
Cookie: TGC=<主认证会话>; route=<...>
→ 302 Location: <callbackAuthorize?code=ST-xxxx> ...
```

随后按回调链继续：
```
GET  /authserver/oauth2.0/callbackAuthorize?...&code=ST-xxxx
→ 302 Location: https://classroom.guet.edu.cn/casapi/index.php?r=auth/login&...&code=ST-xxxx
GET  .../casapi/index.php?r=auth/login...&code=ST-xxxx
→ 302 Location: https://classroom.guet.edu.cn/
   Set-Cookie: _token=<Yii 序列化对象，里面含 eyJ... 的 JWT>
```

从 `_token` 提取 JWT：
```
Cookie: _token={i:0;s:6:"_token";i:0;s:<len>:"<JWT_TOKEN>";}
正则： eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+
```
拿到 JWT 后：所有业务接口 `Authorization: Bearer <JWT>`。

## 四、程序化实现要点（对应 src/client/cas.rs）

1. 全过程用**手动跟随 302 + 自建 cookie jar**（不要用自动重定向，否则中间 `Set-Cookie` 丢失）。
2. 登录后检查落点是否含 `reAuth`：
   - 先试 `GET {cas}/login?service=<service>&skipTmpReAuth=true`，看 `_token` 是否已出现；
   - 若已出现 → 直接完成（本账号即此路径成功，得到 699 字符 JWT）。
3. 若 `skipTmpReAuth` 不生效，再尝试「认证密码」因子：
   ```
   POST {cas}/reAuthCheck/reAuthSubmit.do
   service=<service>&reAuthType=2&isMultifactor=true
   &password=<encryptAES(密码, reAuthParams.pwdEncryptSalt)>
   &dynamicCode=&uuid=&answer1=&answer2=&otpCode=
   &skipTmpReAuth=true
   ```
   `reAuthType`：2/7/""=认证密码；3/4/5/11/12/13=短信/企业微信/今日校园等；10=OTP；14=其它。
   响应 `code` 为 `reAuth_failed`/`reAuth_unauthorized` 即失败；成功后 GET `{cas}/login?service=` 取票。
4. 仍失败 → 浏览器人工完成 MFA 后复制 `_token` 导入（前端"浏览器登录取票"）。

## 五、迁移到其它学校/服务的通用排查清单

只要目标同样基于 **Apereo CAS**（页面含 `/authserver/login`、`execution`、`pwdEncryptSalt`）：

1. **抓 service**：从目标站的 `oauth2.0/authorize?redirect_uri=...` 或 `login?service=` 里拿完整 `service`。
2. **复用主认证**：先正常 POST 账号密码，拿到 `TGC`；确认落点是否 `reAuthLoginView.do`。
3. **优先试 `skipTmpReAuth=true`**：`GET {cas}/login?service=<service>&skipTmpReAuth=true`。
4. **再试因子参数**：`isMultifactor=false`、`reAuth=false`、`skipTmpReAuth=1` 等常见开关；
   观察是否 302 出 `code=ST-`。
5. **reAuthSubmit 因子**：若页面含 `reAuthParams`（`service/isMultifactor/pwdEncryptSalt`），
   直接 POST `reAuthCheck/reAuthSubmit.do`，`reAuthType` 用 `2/7/""` 走"认证密码"。
6. **信任设备**：部分 CAS 成功一次后前端会 `POST reAuthSubmit.do {skipTmpReAuth:true}` 记录信任，
   之后同一 TGC 不再要求二次认证；可在首次成功后复用。
7. 若为 **OAuth2 明文 code 换票** 的其它 IdP（非 CAS），则等价点是"能否在无 MFA 情况下拿到
   `code`/`ticket`"，思路一致：先拿主会话凭据（cookie/refresh），再请求授权端点。

## 六、注意

- `skipTmpReAuth` 是否被接受**取决于部署配置**；本账号 2026-12-23 14:43 曾成功（见 evidence-live.txt），
  但 **15:5x 复测已不再接受**，且对 pcportal 站同样无效——见下方第七节。**不要把该技巧当作稳定可复现的绕过。**

## 七、复测与跨站结论（2026-12-23 15:5x）

- 对 `pcportal.guet.edu.cn`（同 `cas.guet.edu.cn`，`client_id=1127287017640329216`）实测：
  密码可过主认证并下发 `CASTGC`，但同样落到 `reAuthLoginView.do?isMultifactor=true`；
  `skipTmpReAuth=true/1`、`isMultifactor=false`、`reAuth=false` **全部无效**（302 回 reAuth 页，无 `code=ST-`）；
  `reAuthSubmit` 无"认证密码"因子（账号仅开通**微信扫码** `reAuthType=8`），返回 `认证失败/应用未注册`。
- 结论：**该测试账号不能用本文流程绕过多因子登录 pcportal**。本文第三节的 `skipTmpReAuth` 成功依赖
  当时"已信任设备/会话"状态，非纯程序可复现。
- 可用替代：①浏览器完成一次微信扫码并"信任此设备"后，程序复用 `CASTGC`+`happyVoyage` cookie 直接 SSO；
  ②在「个人中心/偏好设置」取消该应用的多因子校验（reAuth 页明示"当前应用校验属于用户可选行为"）；
  ③浏览器登录取票后导入会话。详见 `docs/pcportal-mfa-test.md`。
- ticket / JWT / auth_key 均有时效（JWT 一般数小时，m3u8 的 `auth_key` 第一段是过期时间戳）；
  失效需重新走本流程或重新 `get-sub-info` 取新地址。
- 本文仅为接口流程记录；请在自有/授权账号与站点上使用。
