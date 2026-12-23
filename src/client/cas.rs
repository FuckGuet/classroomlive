//! GUET 统一身份认证（Apereo CAS）登录。
//!
//! 链路（实测 classroom.guet.edu.cn）：
//!   GET  {casapi}/index.php?r=auth/login&forward=..&tenant_code=21
//!    302 -> https://cas.guet.edu.cn/authserver/oauth2.0/authorize?...
//!    302 -> https://cas.guet.edu.cn/authserver/login?service=.../oauth2.0/callbackAuthorize?...
//!   GET  登录页（含 execution / pwdEncryptSalt）
//!   若 checkNeedCaptcha 返回 needCaptcha=true，则需要人工过验证码（本工具会明确报错并提示用浏览器模式）
//!   POST 登录页  username=学号 password=AES(随机64前缀+密码, salt) _eventId=submit cllt=userNameLogin ...
//!    302 -> callbackAuthorize -> 302 -> {casapi}/index.php?r=auth/login ...(code)
//!        -> Set-Cookie: _token=<Yii 序列化>   （JWT 藏在里面）
//!    302 -> https://classroom.guet.edu.cn/
//!
//! 密码加密：Apereo 定制 encrypt.js 的 encryptAES：
//!   plaintext = randomString(64) + password
//!   key = pwdEncryptSalt(16 chars)
//!   iv  = randomString(16)（同一字母表）
//!   AES-128-CBC / PKCS7 -> Base64

use crate::config::Config;
use aes::Aes128;
use base64::Engine;
use cbc::Encryptor;
use cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};
use rand::Rng;

type Enc = Encryptor<Aes128>;

const AES_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTWXYZabcdefhijkmnprstwxyz2345678";

fn random_string(n: usize) -> String {
    let mut rng = rand::thread_rng();
    (0..n)
        .map(|_| AES_ALPHABET[rng.gen_range(0..AES_ALPHABET.len())] as char)
        .collect()
}

/// 复刻 encryptAES(password, salt)
pub fn encrypt_password(password: &str, salt: &str) -> String {
    if salt.is_empty() {
        return password.to_string();
    }
    let plain = format!("{}{}", random_string(64), password);
    let iv = random_string(16);
    let key = salt.as_bytes();
    let key16: [u8; 16] = {
        let mut k = [0u8; 16];
        for (i, b) in key.iter().take(16).enumerate() {
            k[i] = *b;
        }
        k
    };
    let iv16: [u8; 16] = {
        let mut v = [0u8; 16];
        for (i, b) in iv.as_bytes().iter().take(16).enumerate() {
            v[i] = *b;
        }
        v
    };
    let ct = Enc::new(&key16.into(), &iv16.into())
        .encrypt_padded_vec_mut::<Pkcs7>(plain.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(ct)
}

// ---------------- 极简 cookie jar ----------------
#[derive(Clone, Debug)]
struct Cookie {
    name: String,
    value: String,
    domain: String,
    path: String,
    host_only: bool,
}

#[derive(Default)]
pub struct Jar {
    cookies: Vec<Cookie>,
}

impl Jar {
    fn set_from(&mut self, url: &str, set_cookies: &[String]) {
        let host = host_of(url);
        for sc in set_cookies {
            let mut parts = sc.split(';');
            let nv = parts.next().unwrap_or("");
            let eq = match nv.find('=') {
                Some(i) => i,
                None => continue,
            };
            let name = nv[..eq].trim().to_string();
            let value = nv[eq + 1..].trim().to_string();
            let mut domain = host.clone();
            let mut host_only = true;
            let mut path = "/".to_string();
            for a in parts {
                let a = a.trim();
                if let Some(i) = a.find('=') {
                    let k = a[..i].trim().to_lowercase();
                    let v = a[i + 1..].trim().to_string();
                    match k.as_str() {
                        "domain" if !v.is_empty() => {
                            domain = v.trim_start_matches('.').to_string();
                            host_only = false;
                        }
                        "path" if !v.is_empty() => path = v,
                        _ => {}
                    }
                }
            }
            self.cookies
                .retain(|c| !(c.name == name && c.domain == domain && c.path == path));
            self.cookies.push(Cookie {
                name,
                value,
                domain,
                path,
                host_only,
            });
        }
    }

    fn header_for(&self, url: &str) -> String {
        let host = host_of(url);
        let path = path_of(url);
        self.cookies
            .iter()
            .filter(|c| {
                let dom_ok = if c.host_only {
                    host == c.domain
                } else {
                    host == c.domain || host.ends_with(&format!(".{}", c.domain))
                };
                dom_ok && path.starts_with(&c.path)
            })
            .map(|c| format!("{}={}", c.name, c.value))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.cookies
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.value.as_str())
    }
}

fn host_of(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
        .unwrap_or_default()
}
fn path_of(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .map(|u| u.path().to_string())
        .unwrap_or_else(|| "/".to_string())
}

fn absolutize(base: &str, loc: &str) -> String {
    url::Url::parse(base)
        .ok()
        .and_then(|b| b.join(loc).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| loc.to_string())
}

pub struct LoginError(pub String);
impl std::fmt::Display for LoginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Debug for LoginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub struct CasClient<'a> {
    pub http: &'a reqwest::Client,
    pub cfg: &'a Config,
}

const UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";

impl<'a> CasClient<'a> {
    /// 手动跟随跳转（带 jar），返回 (status, final_url, body)
    async fn follow(
        &self,
        jar: &mut Jar,
        url: &str,
        method: &str,
        form: Option<&[(String, String)]>,
    ) -> Result<(u16, String, String), LoginError> {
        let mut cur = url.to_string();
        let mut method = method.to_string();
        let mut body: Option<Vec<(String, String)>> = form.map(|f| f.to_vec());
        for _hop in 0..15 {
            let mut req = self
                .http
                .request(
                    method.parse().map_err(|_| LoginError("bad method".into()))?,
                    &cur,
                )
                .header("user-agent", UA)
                .header("accept", "text/html,application/json,*/*");
            let cookie = jar.header_for(&cur);
            if !cookie.is_empty() {
                req = req.header("cookie", cookie);
            }
            if let Some(f) = &body {
                req = req.form(f);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| LoginError(format!("请求失败 {}: {}", cur, e)))?;
            let status = resp.status().as_u16();
            let setc: Vec<String> = resp
                .headers()
                .get_all("set-cookie")
                .iter()
                .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
                .collect();
            jar.set_from(&cur, &setc);
            if (300..400).contains(&status) {
                if let Some(loc) = resp.headers().get("location").and_then(|v| v.to_str().ok()) {
                    if std::env::var("CAS_TRACE").is_ok() {
                        eprintln!("[cas] {} {} -> {} -> {}", method, cur, status, loc);
                    }
                    cur = absolutize(&cur, loc);
                    method = "GET".to_string();
                    body = None;
                    continue;
                }
            }
            let text = resp.text().await.unwrap_or_default();
            if std::env::var("CAS_TRACE").is_ok() {
                eprintln!(
                    "[cas] {} {} -> {} | set-cookie: {:?} | body {}B",
                    method, cur, status, setc, text.len()
                );
            }
            return Ok((status, cur, text));
        }
        Err(LoginError("跳转次数过多".into()))
    }

    /// 检查是否需要验证码（Apereo 定制接口）
    async fn need_captcha(&self, jar: &mut Jar, username: &str) -> bool {
        let url = format!(
            "{}/checkNeedCaptcha.htl?username={}&_={}",
            self.cfg.cas_base,
            urlencoding::encode(username),
            chrono::Utc::now().timestamp_millis()
        );
        match self.follow(jar, &url, "GET", None).await {
            Ok((_, _, body)) => serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("needCaptcha").and_then(|b| b.as_bool()))
                .unwrap_or(false),
            Err(_) => false,
        }
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<String, LoginError> {
        let mut jar = Jar::default();
        let start = format!(
            "{}/index.php?r=auth/login&forward={}&tenant_code={}",
            self.cfg.casapi_base,
            urlencoding::encode(&self.cfg.forward),
            urlencoding::encode(&self.cfg.tenant_code)
        );
        let (_, page_url, page) = self.follow(&mut jar, &start, "GET", None).await?;
        if !page_url.contains("/authserver/login") && !page_url.contains("/cas/login") {
            return Err(LoginError(format!(
                "未进入 CAS 登录页，落点：{}",
                page_url
            )));
        }
        let execution = extract_attr(&page, "name=\"execution\"")
            .or_else(|| extract_input_value(&page, "execution"))
            .ok_or_else(|| LoginError("登录页缺少 execution".into()))?;
        let salt = extract_input_value(&page, "pwdEncryptSalt").unwrap_or_default();
        let lt = extract_input_value(&page, "lt").unwrap_or_default();

        if self.need_captcha(&mut jar, username).await {
            return Err(LoginError(
                "该账号/该时段需要图形验证码，无法纯程序登录；请改用「浏览器登录取票」方式导入 JWT（见 README）".into(),
            ));
        }

        let enc = encrypt_password(password, &salt);
        let form = vec![
            ("username".into(), username.to_string()),
            ("password".into(), enc),
            ("captcha".into(), String::new()),
            ("_eventId".into(), "submit".into()),
            ("cllt".into(), "userNameLogin".into()),
            ("dllt".into(), "generalLogin".into()),
            ("lt".into(), lt),
            ("execution".into(), execution),
            ("rememberMe".into(), "true".into()),
            ("skipTmpReAuth".into(), "true".into()),
        ];
        let (post_status, final_url, mut post_body) =
            self.follow(&mut jar, &page_url, "POST", Some(&form)).await?;

        if final_url.contains("reAuth") {
            let _ = std::fs::create_dir_all("data");
            let _ = std::fs::write("data/reAuth.html", &post_body);
            // 多因子二次认证：若配置了「认证密码」因子，可用登录密码完成
            let params = extract_json_object(&post_body, "var reAuthParams")
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .ok_or_else(|| {
                    LoginError("需要多因子认证，但未能解析 reAuthParams；请改用浏览器登录取票".into())
                })?;
            let service = params.get("service").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let is_mfa = json_str(params.get("isMultifactor"));
            let salt = params.get("pwdEncryptSalt").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let enc = encrypt_password(password, &salt);
            // 先尝试 skipTmpReAuth 直接取票（部分部署支持）
            if !service.is_empty() {
                let u = format!(
                    "{}/login?service={}&skipTmpReAuth=true",
                    self.cfg.cas_base,
                    urlencoding::encode(&service)
                );
                let _ = self.follow(&mut jar, &u, "GET", None).await;
            }
            let already = jar.get("_token").is_some();
            let mut last_msg = String::new();
            let mut ok = already;
            if !already {
                for rt in ["2", "7", ""] {
                let rform = vec![
                    ("service".to_string(), service.clone()),
                    ("reAuthType".to_string(), rt.to_string()),
                    ("isMultifactor".to_string(), is_mfa.clone()),
                    ("password".to_string(), enc.clone()),
                    ("dynamicCode".to_string(), String::new()),
                    ("uuid".to_string(), String::new()),
                    ("answer1".to_string(), String::new()),
                    ("answer2".to_string(), String::new()),
                    ("otpCode".to_string(), String::new()),
                    ("skipTmpReAuth".to_string(), "true".to_string()),
                ];
                let url = format!("{}/reAuthCheck/reAuthSubmit.do", self.cfg.cas_base);
                let (st, _u, body) = self.follow(&mut jar, &url, "POST", Some(&rform)).await?;
                let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                let code = v.get("code").map(|c| json_str(Some(c))).unwrap_or_default();
                if st == 200 && code != "reAuth_failed" && code != "reAuth_unauthorized" {
                    ok = true;
                    break;
                }
                last_msg = v.get("msg").and_then(|m| m.as_str()).unwrap_or("").to_string();
                }
            }
            if !ok {
                return Err(LoginError(format!(
                    "多因子二次认证未通过（{}）。请在 个人中心/偏好设置 关闭该应用的多因子校验，或改用浏览器登录取票",
                    if last_msg.is_empty() { "无可用认证密码因子".to_string() } else { last_msg }
                )));
            }
            // 二次认证通过后回到 service 取票
            let login_again = if service.is_empty() {
                format!("{}/login", self.cfg.cas_base)
            } else {
                format!("{}/login?service={}", self.cfg.cas_base, urlencoding::encode(&service))
            };
            let (_s2, f2, b2) = self.follow(&mut jar, &login_again, "GET", None).await?;
            post_body = b2;
            let _ = f2;
        }

        // 从 cookie 中取 _token
        let token_raw = jar.get("_token").ok_or_else(|| {
            LoginError(format!(
                "登录后未获得 _token（POST {} → {}, 落点 {}；页面提示：{}）",
                post_status,
                final_url,
                final_url,
                visible_text(&post_body)
            ))
        })?;
        let decoded = urlencoding::decode(token_raw)
            .map(|c| c.to_string())
            .unwrap_or_else(|_| token_raw.to_string());
        let jwt = extract_jwt(&decoded)
            .ok_or_else(|| LoginError("_token 中未解析到 JWT".into()))?;
        Ok(jwt)
    }
}

fn extract_input_value(html: &str, id_or_name: &str) -> Option<String> {
    // 匹配 id="X" ... value="Y" 或 name="X" ... value="Y"（同一标签内）
    let re = regex::Regex::new(&format!(
        r#"<input[^>]*(?:id|name)="{}"[^>]*value="([^"]*)""#,
        regex::escape(id_or_name)
    ))
    .ok()?;
    re.captures(html).map(|c| c[1].to_string())
}

fn extract_attr(html: &str, needle: &str) -> Option<String> {
    // 从 needle 位置向后找首个 value="..."
    let idx = html.find(needle)?;
    let rest = &html[idx..];
    let vpos = rest.find("value=\"")?;
    let after = &rest[vpos + 7..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

/// 粗略提取页面可见文本，便于定位 CAS 报错（如"密码有误""请输入验证码"）
fn json_str(v: Option<&serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// 从 `var reAuthParams = { ... };` 中提取完整 JSON 对象（忽略字符串内的花括号）
fn extract_json_object(text: &str, marker: &str) -> Option<String> {
    let start = text.find(marker)?;
    let rest = &text[start..];
    let brace = rest.find('{')?;
    let bytes = rest.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut begin = 0usize;
    for i in brace..bytes.len() {
        let c = bytes[i] as char;
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    begin = i;
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(rest[begin..=i].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

fn visible_text(html: &str) -> String {
    let re_script = regex::Regex::new(r"(?is)<script.*?</script>").unwrap();
    let s = re_script.replace_all(html, " ");
    let re_tag = regex::Regex::new(r"(?s)<[^>]+>").unwrap();
    let s = re_tag.replace_all(&s, " ");
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(240).collect()
}

pub fn extract_jwt(s: &str) -> Option<String> {
    let re = regex::Regex::new(r"eyJ[A-Za-z0-9_\-]+\.[A-Za-z0-9_\-]+\.[A-Za-z0-9_\-]+").ok()?;
    re.find(s).map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_jwt_from_yii_cookie() {
        let cookie = r#"a:2:{i:0;s:5:"token";i:1;s:50:"eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.sig_value1";}"#;
        assert_eq!(
            extract_jwt(cookie).as_deref(),
            Some("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.sig_value1")
        );
        assert!(extract_jwt("no-token-here").is_none());
    }

    #[test]
    fn encrypt_password_returns_base64_when_salted() {
        assert_eq!(encrypt_password("secret", ""), "secret");
        let enc = encrypt_password("secret", "1234567890abcdef");
        assert!(!enc.is_empty());
        assert_ne!(enc, "secret");
        assert!(base64::engine::general_purpose::STANDARD.decode(&enc).is_ok());
    }
}

