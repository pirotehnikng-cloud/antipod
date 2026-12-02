use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::CoreError;

pub const DEFAULT_MOSTLOGIN_API_URL: &str = "http://127.0.0.1:30898";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AntidetectProvider {
    #[default]
    MostLogin,
    AdsPower,
    #[serde(alias = "dolphin_anty", alias = "dolphin-anty")]
    DolphinAnty,
    Octo,
    GoLogin,
    BitBrowser,
    Undetectable,
    #[serde(alias = "linken_sphere", alias = "linken-sphere")]
    LinkenSphere,
    Multilogin,
}

impl AntidetectProvider {
    pub fn default_api_url(self) -> &'static str {
        match self {
            Self::MostLogin => DEFAULT_MOSTLOGIN_API_URL,
            Self::AdsPower => "http://127.0.0.1:50325",
            Self::DolphinAnty => "http://127.0.0.1:3001",
            Self::Octo => "http://127.0.0.1:58888",
            Self::GoLogin => "http://127.0.0.1:36912",
            Self::BitBrowser => "http://127.0.0.1:54345",
            Self::Undetectable => "http://127.0.0.1:25325",
            Self::LinkenSphere => "http://127.0.0.1:40080",
            Self::Multilogin => "http://127.0.0.1:35000",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::MostLogin => "MostLogin",
            Self::AdsPower => "AdsPower",
            Self::DolphinAnty => "Dolphin{anty}",
            Self::Octo => "Octo Browser",
            Self::GoLogin => "GoLogin",
            Self::BitBrowser => "BitBrowser",
            Self::Undetectable => "Undetectable",
            Self::LinkenSphere => "Linken Sphere",
            Self::Multilogin => "Multilogin",
        }
    }

    pub fn default_port(self) -> u16 {
        match self {
            Self::MostLogin => 30898,
            Self::AdsPower => 50325,
            Self::DolphinAnty => 3001,
            Self::Octo => 58888,
            Self::GoLogin => 36912,
            Self::BitBrowser => 54345,
            Self::Undetectable => 25325,
            Self::LinkenSphere => 40080,
            Self::Multilogin => 35000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AntidetectProfileInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AntidetectLaunchInfo {
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub ws: Option<String>,
}

pub fn open_antidetect_profile(
    provider: AntidetectProvider,
    api_url: Option<&str>,
    api_token: Option<&str>,
    profile_id: &str,
    url: Option<&str>,
) -> Result<AntidetectLaunchInfo, CoreError> {
    let id = profile_id.trim();
    if id.is_empty() {
        return Err(CoreError::Config(format!(
            "Не указан profileId для {}",
            provider.display_name()
        )));
    }

    let resp = match provider {
        AntidetectProvider::MostLogin => {
            let mut payload = serde_json::json!({
                "profileId": id,
                "ignoreStartUrls": false,
            });
            if let Some(u) = url.map(str::trim).filter(|s| !s.is_empty()) {
                payload["urls"] = serde_json::json!([u]);
            }
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/api/browser/openBrowser",
                Some(&payload),
            )?
        }
        AntidetectProvider::AdsPower => {
            let endpoint = format!("/api/v1/browser/start?user_id={id}");
            http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?
        }
        AntidetectProvider::DolphinAnty => {
            let endpoint = format!("/v1.0/browser_profiles/{id}/start?automation=1");
            http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?
        }
        AntidetectProvider::Octo => {
            let payload = serde_json::json!({
                "uuid": id,
                "headless": false,
                "debug_port": true,
            });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/api/profiles/start",
                Some(&payload),
            )?
        }
        AntidetectProvider::GoLogin => {
            let payload = serde_json::json!({
                "profileId": id,
                "sync": true,
            });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/browser/start-profile",
                Some(&payload),
            )?
        }
        AntidetectProvider::BitBrowser => {
            let payload = serde_json::json!({ "id": id });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/browser/open",
                Some(&payload),
            )?
        }
        AntidetectProvider::Undetectable => {
            let endpoint = format!("/profile/start/{id}");
            http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?
        }
        AntidetectProvider::LinkenSphere => {
            let payload = serde_json::json!({
                "uuid": id,
                "debug_port": true,
            });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/sessions/start",
                Some(&payload),
            )?
        }
        AntidetectProvider::Multilogin => {
            let endpoint = format!("/api/v1/profile/start?automation=true&profileId={id}");
            http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?
        }
    };

    let info = extract_launch_info(&resp);
    if let Some(target_url) = url.map(str::trim).filter(|s| !s.is_empty()) {
        if provider != AntidetectProvider::MostLogin {
            if let Some(port) = info.port {
                let _ = open_url_via_cdp(port, target_url);
            }
        }
    }

    Ok(info)
}

pub fn close_antidetect_profile(
    provider: AntidetectProvider,
    api_url: Option<&str>,
    api_token: Option<&str>,
    profile_id: &str,
) -> Result<(), CoreError> {
    let id = profile_id.trim();
    if id.is_empty() {
        return Ok(());
    }

    match provider {
        AntidetectProvider::MostLogin => {
            let payload = serde_json::json!({ "profileIds": [id] });
            let _ = http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/api/browser/closeProfiles",
                Some(&payload),
            )?;
        }
        AntidetectProvider::AdsPower => {
            let endpoint = format!("/api/v1/browser/stop?user_id={id}");
            let _ = http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?;
        }
        AntidetectProvider::DolphinAnty => {
            let endpoint = format!("/v1.0/browser_profiles/{id}/stop");
            let _ = http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?;
        }
        AntidetectProvider::Octo => {
            let payload = serde_json::json!({ "uuid": id });
            let _ = http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/api/profiles/stop",
                Some(&payload),
            )?;
        }
        AntidetectProvider::GoLogin => {
            let payload = serde_json::json!({ "profileId": id });
            let _ = http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/browser/stop-profile",
                Some(&payload),
            )?;
        }
        AntidetectProvider::BitBrowser => {
            let payload = serde_json::json!({ "id": id });
            let _ = http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/browser/close",
                Some(&payload),
            )?;
        }
        AntidetectProvider::Undetectable => {
            let endpoint = format!("/profile/stop/{id}");
            let _ = http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?;
        }
        AntidetectProvider::LinkenSphere => {
            let payload = serde_json::json!({ "uuid": id });
            let _ = http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/sessions/stop",
                Some(&payload),
            )?;
        }
        AntidetectProvider::Multilogin => {
            let endpoint = format!("/api/v1/profile/stop?profileId={id}");
            let _ = http_request_json(provider, "GET", api_url, api_token, &endpoint, None)?;
        }
    }

    Ok(())
}

pub fn list_antidetect_profiles(
    provider: AntidetectProvider,
    api_url: Option<&str>,
    api_token: Option<&str>,
) -> Result<Vec<AntidetectProfileInfo>, CoreError> {
    let resp = match provider {
        AntidetectProvider::MostLogin => {
            let payload = serde_json::json!({ "page": 1, "pageSize": 100 });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/api/profile/getProfiles",
                Some(&payload),
            )?
        }
        AntidetectProvider::AdsPower => http_request_json(
            provider,
            "GET",
            api_url,
            api_token,
            "/api/v1/user/list?page=1&page_size=100",
            None,
        )?,
        AntidetectProvider::DolphinAnty => http_request_json(
            provider,
            "GET",
            api_url,
            api_token,
            "/v1.0/browser_profiles?limit=100",
            None,
        )?,
        AntidetectProvider::Octo => http_request_json(
            provider,
            "GET",
            api_url,
            api_token,
            "/api/profiles/active",
            None,
        )?,
        AntidetectProvider::GoLogin => {
            return Err(CoreError::Config(
                "GoLogin Local API не отдаёт список профилей — укажите Profile ID вручную в форме профиля".to_string(),
            ));
        }
        AntidetectProvider::BitBrowser => {
            let payload = serde_json::json!({ "page": 0, "pageSize": 100 });
            http_request_json(
                provider,
                "POST",
                api_url,
                api_token,
                "/browser/list",
                Some(&payload),
            )?
        }
        AntidetectProvider::Undetectable => {
            http_request_json(provider, "GET", api_url, api_token, "/list", None)?
        }
        AntidetectProvider::LinkenSphere => {
            http_request_json(provider, "GET", api_url, api_token, "/sessions", None)?
        }
        AntidetectProvider::Multilogin => {
            http_request_json(provider, "GET", api_url, api_token, "/api/v2/profile", None)?
        }
    };

    Ok(extract_profiles_from_json(&resp))
}

pub fn open_url_via_cdp(port: u16, url: &str) -> Result<(), CoreError> {
    let clean_url = url.trim().replace(' ', "%20");
    if clean_url.is_empty() || clean_url.contains('\r') || clean_url.contains('\n') {
        return Err(CoreError::Config(
            "Некорректный URL для открытия через CDP".to_string(),
        ));
    }

    let code = send_cdp_new_tab("PUT", port, &clean_url)?;
    if (200..300).contains(&code) {
        return Ok(());
    }
    if code == 405 {
        let fallback_code = send_cdp_new_tab("GET", port, &clean_url)?;
        if (200..300).contains(&fallback_code) {
            return Ok(());
        }
        return Err(CoreError::Process(format!(
            "CDP /json/new вернул HTTP {fallback_code}"
        )));
    }
    Err(CoreError::Process(format!(
        "CDP /json/new вернул HTTP {code}"
    )))
}

fn send_cdp_new_tab(method: &str, port: u16, clean_url: &str) -> Result<u16, CoreError> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|e| CoreError::Process(format!("CDP порт {port} недоступен: {e}")))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let req = format!(
        "{method} /json/new?{clean_url} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| CoreError::Process(format!("Ошибка записи в CDP порт {port}: {e}")))?;

    let mut buf = [0u8; 256];
    let n = stream
        .read(&mut buf)
        .map_err(|e| CoreError::Process(format!("Ошибка чтения ответа CDP ({port}): {e}")))?;
    let head = String::from_utf8_lossy(&buf[..n]);
    let status = head
        .split("\r\n")
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    Ok(status)
}

fn extract_launch_info(resp: &Value) -> AntidetectLaunchInfo {
    let node = resp
        .get("data")
        .filter(|v| v.is_object())
        .or_else(|| resp.get("automation").filter(|v| v.is_object()))
        .unwrap_or(resp);
    let automation = node.get("automation").filter(|v| v.is_object()).unwrap_or(node);

    let pid = node
        .get("pid")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok());

    let ws = automation
        .get("ws")
        .and_then(|v| v.as_str().or_else(|| v.get("puppeteer").and_then(Value::as_str)))
        .or_else(|| automation.get("wsEndpoint").and_then(Value::as_str))
        .or_else(|| automation.get("ws_endpoint").and_then(Value::as_str))
        .or_else(|| automation.get("wsUrl").and_then(Value::as_str))
        .or_else(|| automation.get("cdpUrl").and_then(Value::as_str))
        .map(ToString::to_string);

    let http_url = automation
        .get("http")
        .or_else(|| automation.get("httpUrl"))
        .or_else(|| automation.get("value"))
        .and_then(Value::as_str);

    let port = parse_u16_value(automation.get("debug_port"))
        .or_else(|| parse_u16_value(automation.get("port")))
        .or_else(|| http_url.and_then(extract_port_from_url))
        .or_else(|| ws.as_deref().and_then(extract_port_from_url));

    AntidetectLaunchInfo { pid, port, ws }
}

fn parse_u16_value(v: Option<&Value>) -> Option<u16> {
    let v = v?;
    v.as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u16>().ok()))
        .filter(|&p| p > 0)
}

fn extract_port_from_url(raw: &str) -> Option<u16> {
    let rest = raw
        .trim()
        .split_once("://")
        .map(|(_, r)| r)
        .unwrap_or(raw.trim());
    let authority = rest.split('/').next()?;
    let (_, port_str) = authority.rsplit_once(':')?;
    port_str.parse::<u16>().ok().filter(|&p| p > 0)
}

fn http_request_json(
    provider: AntidetectProvider,
    method: &str,
    api_url: Option<&str>,
    api_token: Option<&str>,
    endpoint: &str,
    payload: Option<&Value>,
) -> Result<Value, CoreError> {
    let label = provider.display_name();
    let base = api_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_api_url());
    let (host, port, base_path) = parse_api_base(base, provider)?;
    let full_path = format!("{base_path}{endpoint}");

    let body_bytes = match payload {
        Some(v) => serde_json::to_vec(v)?,
        None => Vec::new(),
    };
    let mut stream = connect_local(&host, port, label)?;

    let mut req = format!(
        "{method} {full_path} HTTP/1.1\r\nHost: {host}:{port}\r\nAccept: application/json\r\nConnection: close\r\n"
    );
    if !body_bytes.is_empty() {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body_bytes.len()
        ));
    }
    if let Some(tok) = api_token.map(str::trim).filter(|s| !s.is_empty()) {
        req.push_str(&format!("Authorization: {tok}\r\n"));
    }
    req.push_str("\r\n");

    stream
        .write_all(req.as_bytes())
        .and_then(|()| {
            if body_bytes.is_empty() {
                Ok(())
            } else {
                stream.write_all(&body_bytes)
            }
        })
        .map_err(|e| CoreError::Process(format!("Ошибка отправки запроса в {label} API: {e}")))?;

    let mut raw = Vec::new();
    stream
        .take(2 * 1024 * 1024)
        .read_to_end(&mut raw)
        .map_err(|e| CoreError::Process(format!("Нет ответа от {label} API ({base}): {e}")))?;

    let split_pos = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| CoreError::Process(format!("{label} API вернул некорректный HTTP-ответ")))?;

    let headers_str = String::from_utf8_lossy(&raw[..split_pos]);
    let raw_body = &raw[split_pos + 4..];

    let status_code = headers_str
        .split("\r\n")
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);

    let is_chunked = headers_str.split("\r\n").skip(1).any(|line| {
        line.split_once(':').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
        })
    });

    let decoded_body = if is_chunked {
        decode_chunked(raw_body).unwrap_or_else(|| raw_body.to_vec())
    } else {
        raw_body.to_vec()
    };

    let body_text = String::from_utf8_lossy(&decoded_body).trim().to_string();
    let parsed_json: Value = if body_text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&body_text).unwrap_or(Value::Null)
    };

    if !(200..300).contains(&status_code) {
        let detail = extract_error_message(&parsed_json)
            .or_else(|| (!body_text.is_empty()).then_some(body_text))
            .unwrap_or_else(|| format!("HTTP {status_code}"));
        return Err(CoreError::Process(format!(
            "{label} API вернул HTTP {status_code}: {detail}"
        )));
    }

    if let Some(err_msg) = check_logical_api_error(&parsed_json) {
        return Err(CoreError::Process(format!(
            "{label} API отклонил запрос: {err_msg}"
        )));
    }

    Ok(parsed_json)
}

fn connect_local(host: &str, port: u16, label: &str) -> Result<TcpStream, CoreError> {
    let connect_timeout = Duration::from_secs(5);
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| {
            CoreError::Config(format!("Некорректный адрес {label} API ({host}:{port}): {e}"))
        })?
        .collect();

    let mut last_err = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, connect_timeout) {
            Ok(stream) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Err(e) => last_err = Some(e),
        }
    }

    let detail = last_err
        .map(|e| e.to_string())
        .unwrap_or_else(|| "адрес недоступен".to_string());
    Err(CoreError::Process(format!(
        "Не удалось подключиться к {label} Local API ({host}:{port}). Убедись, что клиент {label} запущен и Local API включён ({detail})"
    )))
}

fn parse_api_base(
    input: &str,
    provider: AntidetectProvider,
) -> Result<(String, u16, String), CoreError> {
    let label = provider.display_name();
    let trimmed = input.trim().trim_end_matches('/');
    let rest = if let Some(r) = trimmed.strip_prefix("http://") {
        r
    } else if trimmed.starts_with("https://") {
        return Err(CoreError::Config(format!(
            "{label} Local API работает по http:// (например, {})",
            provider.default_api_url()
        )));
    } else {
        trimmed
    };

    let (authority, base_path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].trim_end_matches('/').to_string()),
        None => (rest, String::new()),
    };

    let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
        let parsed_port = p
            .parse::<u16>()
            .map_err(|_| CoreError::Config(format!("Некорректный порт {label} API: {p}")))?;
        (h.to_string(), parsed_port)
    } else {
        (authority.to_string(), provider.default_port())
    };

    if host.is_empty() || port == 0 {
        return Err(CoreError::Config(format!(
            "Некорректный URL {label} API: {input}"
        )));
    }

    Ok((host, port, base_path))
}

fn decode_chunked(input: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;

    while i < input.len() {
        let rel_end = input[i..].windows(2).position(|w| w == b"\r\n")?;
        let size_line = std::str::from_utf8(&input[i..i + rel_end]).ok()?;
        let size_hex = size_line.split(';').next()?.trim();
        let chunk_len = usize::from_str_radix(size_hex, 16).ok()?;
        i += rel_end + 2;

        if chunk_len == 0 {
            return Some(out);
        }
        if i + chunk_len > input.len() {
            return None;
        }
        out.extend_from_slice(&input[i..i + chunk_len]);
        i += chunk_len;

        if input.get(i..i + 2) == Some(b"\r\n") {
            i += 2;
        }
    }

    Some(out)
}

fn extract_error_message(val: &Value) -> Option<String> {
    for key in ["message", "msg", "error"] {
        if let Some(s) = val
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            return Some(s.to_string());
        }
    }
    None
}

fn check_logical_api_error(val: &Value) -> Option<String> {
    if val.get("success").and_then(Value::as_bool) == Some(false) {
        return Some(
            extract_error_message(val).unwrap_or_else(|| "операция не выполнена".to_string()),
        );
    }
    if let Some(code) = val.get("code").and_then(Value::as_i64) {
        if code != 0 && code != 200 {
            let msg = extract_error_message(val).unwrap_or_else(|| format!("код ошибки {code}"));
            return Some(msg);
        }
    }
    None
}

fn extract_profiles_from_json(val: &Value) -> Vec<AntidetectProfileInfo> {
    let candidates = [
        val.get("data").and_then(|d| d.get("list")),
        val.get("data").and_then(|d| d.get("records")),
        val.get("data").and_then(|d| d.get("items")),
        val.get("data").and_then(|d| d.get("profiles")),
        val.get("list"),
        val.get("records"),
        val.get("profiles"),
        val.get("data"),
        Some(val),
    ];

    let Some(arr) = candidates.into_iter().flatten().find_map(Value::as_array) else {
        return Vec::new();
    };

    arr.iter()
        .filter_map(|item| {
            let id = item
                .get("profileId")
                .or_else(|| item.get("user_id"))
                .or_else(|| item.get("uuid"))
                .or_else(|| item.get("id"))
                .or_else(|| item.get("profile_id"))
                .and_then(|v| {
                    v.as_str()
                        .map(ToString::to_string)
                        .or_else(|| v.as_i64().map(|n| n.to_string()))
                })?;

            let name = item
                .get("name")
                .or_else(|| item.get("profileName"))
                .or_else(|| item.get("title"))
                .or_else(|| item.get("username"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| id.clone());

            Some(AntidetectProfileInfo { id, name })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_api_base_url() {
        let (h, p, path) =
            parse_api_base("http://127.0.0.1:30898/", AntidetectProvider::MostLogin).expect("base");
        assert_eq!(h, "127.0.0.1");
        assert_eq!(p, 30898);
        assert_eq!(path, "");

        let (h2, p2, _) =
            parse_api_base("127.0.0.1:50325", AntidetectProvider::AdsPower).expect("short");
        assert_eq!(h2, "127.0.0.1");
        assert_eq!(p2, 50325);
    }

    #[test]
    fn extracts_cdp_port_from_urls() {
        assert_eq!(
            extract_port_from_url("ws://127.0.0.1:9222/devtools/browser/abc"),
            Some(9222)
        );
        assert_eq!(extract_port_from_url("http://127.0.0.1:41234"), Some(41234));
        assert_eq!(extract_port_from_url("http://127.0.0.1"), None);
    }

    #[test]
    fn decodes_chunked_transfer() {
        let raw = b"7\r\n{\"pid\":\r\n6\r\n12345}\r\n0\r\n\r\n";
        let out = decode_chunked(raw).expect("chunked");
        assert_eq!(out, b"{\"pid\":12345}");
    }

    #[test]
    fn extracts_profiles_from_various_providers() {
        let sample = serde_json::json!({
            "code": 0,
            "data": {
                "list": [
                    { "profileId": "d878e732552a422e87942b2a4938265c", "name": "Google US 1" },
                    { "user_id": "j9x2k1", "name": "AdsPower Acc" },
                    { "uuid": "octo-uuid-1", "title": "Octo Work" }
                ]
            }
        });
        let items = extract_profiles_from_json(&sample);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].id, "d878e732552a422e87942b2a4938265c");
        assert_eq!(items[1].id, "j9x2k1");
        assert_eq!(items[2].id, "octo-uuid-1");
        assert_eq!(items[2].name, "Octo Work");
    }

    #[test]
    fn extracts_adspower_and_dolphin_launch_info() {
        let adspower = serde_json::json!({
            "code": 0,
            "data": {
                "debug_port": "53124",
                "ws": { "puppeteer": "ws://127.0.0.1:53124/devtools/browser/xyz" }
            }
        });
        let info = extract_launch_info(&adspower);
        assert_eq!(info.port, Some(53124));

        let dolphin = serde_json::json!({
            "success": true,
            "automation": {
                "port": 44123,
                "wsEndpoint": "/devtools/browser/abc"
            }
        });
        let info2 = extract_launch_info(&dolphin);
        assert_eq!(info2.port, Some(44123));
    }
}
