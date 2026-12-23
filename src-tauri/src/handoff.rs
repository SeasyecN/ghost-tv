//! Write-only local loopback handoff server (`127.0.0.1:17892`).
//!
//! Enables GhostTV's browser companion extension to hand off the active video URL,
//! playback timestamp, ghost-lock preference, and whitelisted site cookies directly into
//! WebView2's native `ICoreWebView2CookieManager` — eliminating browser protocol prompts
//! without ever reading/decrypting browser cookie databases on disk.
//!
//! Security boundaries:
//! - Binds strictly to `127.0.0.1:17892` (loopback only) and rejects non-loopback peers.
//! - Rejects DNS-rebinding `Host` headers outside `127.0.0.1` / `127.0.0.1:17892`.
//! - Enforces `Origin` starting with `chrome-extension://` or `extension://` on `POST /handoff`,
//!   `OPTIONS` preflights, and any `Origin`-bearing `GET /health`.
//! - Exposes NO endpoint to read cookies or state; never logs cookie values or stores them in
//!   `config.json` or `ghosttv://` URLs.

use ghost_core::session::{
    is_allowed_extension_origin, validate_handoff_request, HandoffPayload, ValidatedCookie,
    DEFAULT_HANDOFF_PORT,
};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

const MAX_ACTIVE_CONNECTIONS: usize = 8;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_HEADER_COUNT: usize = 64;
const MAX_BODY_BYTES: usize = 256 * 1024;
const IO_TIMEOUT: Duration = Duration::from_millis(800);
#[cfg(windows)]
pub const DISPATCH_TIMEOUT: Duration = Duration::from_millis(2_500);

pub struct HandoffOutcome {
    pub cookies_applied: usize,
    pub cookies_rejected: usize,
}

struct ActiveConnGuard(Arc<AtomicUsize>);

impl Drop for ActiveConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

struct ParsedRequest {
    method: String,
    path: String,
    host: Option<String>,
    origin: Option<String>,
    content_type: Option<String>,
    body: Vec<u8>,
}

enum ParseError {
    BadRequest,
    PayloadTooLarge,
}

/// Starts the loopback handoff server on a dedicated background thread.
/// Fails softly if the port is already occupied so GhostTV continues launching normally.
pub fn start_handoff_server<F>(app: AppHandle, handler: F)
where
    F: Fn(&AppHandle, ghost_core::session::ValidatedHandoff) -> Result<HandoffOutcome, String>
        + Send
        + Sync
        + 'static,
{
    let addr = SocketAddr::from(([127, 0, 0, 1], DEFAULT_HANDOFF_PORT));
    let Ok(listener) = TcpListener::bind(addr) else {
        return;
    };

    let handler = Arc::new(handler);
    let active = Arc::new(AtomicUsize::new(0));

    let _ = std::thread::Builder::new()
        .name("ghosttv-handoff".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let is_loopback = stream
                    .peer_addr()
                    .map(|peer| peer.ip().is_loopback())
                    .unwrap_or(false);
                if !is_loopback {
                    continue;
                }
                if active.fetch_add(1, Ordering::Relaxed) >= MAX_ACTIVE_CONNECTIONS {
                    active.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                let guard = ActiveConnGuard(Arc::clone(&active));
                let app_clone = app.clone();
                let handler_clone = Arc::clone(&handler);
                let _ = std::thread::Builder::new()
                    .name("ghosttv-handoff-req".into())
                    .spawn(move || {
                        let _guard = guard;
                        handle_connection(stream, &app_clone, &*handler_clone);
                    });
            }
        });
}

fn handle_connection<C, F>(mut stream: TcpStream, ctx: &C, handler: &F)
where
    F: Fn(&C, ghost_core::session::ValidatedHandoff) -> Result<HandoffOutcome, String>,
{
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let req = match read_http_request(&mut stream) {
        Ok(req) => req,
        Err(ParseError::PayloadTooLarge) => {
            let _ = write_json(
                &mut stream,
                413,
                "Payload Too Large",
                None,
                r#"{"ok":false,"error":"payload_too_large"}"#,
            );
            return;
        }
        Err(ParseError::BadRequest) => {
            let _ = write_json(
                &mut stream,
                400,
                "Bad Request",
                None,
                r#"{"ok":false,"error":"bad_request"}"#,
            );
            return;
        }
    };

    if let Some(ref host) = req.host {
        if !is_allowed_loopback_host(host) {
            let _ = write_json(
                &mut stream,
                403,
                "Forbidden",
                None,
                r#"{"ok":false,"error":"forbidden_host"}"#,
            );
            return;
        }
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("OPTIONS", "/handoff") | ("OPTIONS", "/health") => {
            let Some(origin) = req.origin.as_deref() else {
                let _ = write_empty(&mut stream, 403, "Forbidden", None);
                return;
            };
            if !is_allowed_extension_origin(origin) {
                let _ = write_empty(&mut stream, 403, "Forbidden", None);
                return;
            }
            let _ = write_preflight(&mut stream, origin);
        }
        ("GET", "/health") => {
            let allowed_origin = match req.origin.as_deref() {
                Some(origin) => {
                    if !is_allowed_extension_origin(origin) {
                        let _ = write_json(
                            &mut stream,
                            403,
                            "Forbidden",
                            None,
                            r#"{"ok":false,"error":"forbidden_origin"}"#,
                        );
                        return;
                    }
                    Some(origin)
                }
                None => None,
            };
            let body = serde_json::json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
            })
            .to_string();
            let _ = write_json(&mut stream, 200, "OK", allowed_origin, &body);
        }
        ("POST", "/handoff") => {
            let Some(origin) = req.origin.as_deref() else {
                let _ = write_json(
                    &mut stream,
                    403,
                    "Forbidden",
                    None,
                    r#"{"ok":false,"error":"origin_required"}"#,
                );
                return;
            };
            if !is_allowed_extension_origin(origin) {
                let _ = write_json(
                    &mut stream,
                    403,
                    "Forbidden",
                    None,
                    r#"{"ok":false,"error":"forbidden_origin"}"#,
                );
                return;
            }

            if let Some(ref ct) = req.content_type {
                let lower = ct.trim().to_ascii_lowercase();
                if !lower.starts_with("application/json") {
                    let _ = write_json(
                        &mut stream,
                        415,
                        "Unsupported Media Type",
                        Some(origin),
                        r#"{"ok":false,"error":"unsupported_media_type"}"#,
                    );
                    return;
                }
            }

            // Never echo serde parse error details because they can contain cookie fragments.
            let Ok(payload) = serde_json::from_slice::<HandoffPayload>(&req.body) else {
                let _ = write_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    Some(origin),
                    r#"{"ok":false,"error":"invalid_payload"}"#,
                );
                return;
            };

            let now_unix = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| d.as_secs_f64());
            let Ok(validated) = validate_handoff_request(&payload, now_unix) else {
                let _ = write_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    Some(origin),
                    r#"{"ok":false,"error":"validation_failed"}"#,
                );
                return;
            };

            match handler(ctx, validated) {
                Ok(outcome) => {
                    let body = serde_json::json!({
                        "ok": true,
                        "cookiesApplied": outcome.cookies_applied,
                        "cookiesRejected": outcome.cookies_rejected,
                    })
                    .to_string();
                    let _ = write_json(&mut stream, 200, "OK", Some(origin), &body);
                }
                Err(_) => {
                    let _ = write_json(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        Some(origin),
                        r#"{"ok":false,"error":"handoff_failed"}"#,
                    );
                }
            }
        }
        _ => {
            let _ = write_json(
                &mut stream,
                404,
                "Not Found",
                None,
                r#"{"ok":false,"error":"not_found"}"#,
            );
        }
    }
}

fn is_allowed_loopback_host(host: &str) -> bool {
    let trimmed = host.trim().to_ascii_lowercase();
    trimmed == "127.0.0.1"
        || trimmed == format!("127.0.0.1:{DEFAULT_HANDOFF_PORT}")
}

fn read_http_request(stream: &mut TcpStream) -> Result<ParsedRequest, ParseError> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|_| ParseError::BadRequest)?);
    let mut header_bytes = 0usize;

    let mut request_line = String::new();
    let n = read_bounded_line(&mut reader, &mut request_line, MAX_HEADER_BYTES)?;
    if n == 0 {
        return Err(ParseError::BadRequest);
    }
    header_bytes += n;

    let mut parts = request_line.trim_end_matches(['\r', '\n']).split_whitespace();
    let method = parts.next().ok_or(ParseError::BadRequest)?.to_ascii_uppercase();
    let target = parts.next().ok_or(ParseError::BadRequest)?;
    let _version = parts.next().ok_or(ParseError::BadRequest)?;
    if parts.next().is_some() {
        return Err(ParseError::BadRequest);
    }
    let path = target.split('?').next().unwrap_or(target).to_string();

    let mut host = None;
    let mut origin = None;
    let mut content_type = None;
    let mut content_length = 0usize;
    let mut header_count = 0usize;

    loop {
        let mut line = String::new();
        let read = read_bounded_line(&mut reader, &mut line, MAX_HEADER_BYTES - header_bytes)?;
        if read == 0 {
            return Err(ParseError::BadRequest);
        }
        header_bytes += read;
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        header_count += 1;
        if header_count > MAX_HEADER_COUNT {
            return Err(ParseError::BadRequest);
        }

        let Some((name, val)) = trimmed.split_once(':') else {
            return Err(ParseError::BadRequest);
        };
        let name_lower = name.trim().to_ascii_lowercase();
        let value = val.trim().to_string();
        match name_lower.as_str() {
            "host" => host = Some(value),
            "origin" => origin = Some(value),
            "content-type" => content_type = Some(value),
            "transfer-encoding" => return Err(ParseError::BadRequest),
            "content-length" => {
                let parsed = value.parse::<usize>().map_err(|_| ParseError::BadRequest)?;
                if parsed > MAX_BODY_BYTES {
                    return Err(ParseError::PayloadTooLarge);
                }
                content_length = parsed;
            }
            _ => {}
        }
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).map_err(|_| ParseError::BadRequest)?;
    }

    Ok(ParsedRequest {
        method,
        path,
        host,
        origin,
        content_type,
        body,
    })
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    out: &mut String,
    max_bytes: usize,
) -> Result<usize, ParseError> {
    let mut total = 0usize;
    let mut raw = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|_| ParseError::BadRequest)?;
        if available.is_empty() {
            break;
        }
        let newline_pos = available.iter().position(|&b| b == b'\n');
        let take = newline_pos.map(|idx| idx + 1).unwrap_or(available.len());
        if total + take > max_bytes {
            return Err(ParseError::BadRequest);
        }
        raw.extend_from_slice(&available[..take]);
        reader.consume(take);
        total += take;
        if newline_pos.is_some() {
            break;
        }
    }
    let decoded = String::from_utf8(raw).map_err(|_| ParseError::BadRequest)?;
    out.push_str(&decoded);
    Ok(total)
}

fn write_preflight(stream: &mut TcpStream, origin: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 204 No Content\r\n\
         Access-Control-Allow-Origin: {origin}\r\n\
         Vary: Origin\r\n\
         Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Access-Control-Allow-Private-Network: true\r\n\
         Access-Control-Max-Age: 600\r\n\
         Content-Length: 0\r\n\
         Connection: close\r\n\r\n"
    );
    stream.write_all(resp.as_bytes())
}

fn write_empty(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    origin: Option<&str>,
) -> std::io::Result<()> {
    let cors = origin
        .map(|o| format!("Access-Control-Allow-Origin: {o}\r\nVary: Origin\r\n"))
        .unwrap_or_default();
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\n{cors}Content-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(resp.as_bytes())
}

fn write_json(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    origin: Option<&str>,
    body: &str,
) -> std::io::Result<()> {
    let cors = origin
        .map(|o| {
            format!(
                "Access-Control-Allow-Origin: {o}\r\n\
                 Vary: Origin\r\n\
                 Access-Control-Allow-Private-Network: true\r\n"
            )
        })
        .unwrap_or_default();
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         {cors}\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n\
         {body}",
        body.len()
    );
    stream.write_all(resp.as_bytes())
}

/// Enqueues WebView2 cookie injection followed strictly by `ICoreWebView2::Navigate`
/// on the WebView2 UI thread, reporting the outcome back over `tx`.
///
/// Important: never block on the corresponding receiver from the main/UI thread!
#[cfg(windows)]
pub fn enqueue_cookies_and_navigate(
    stage: &tauri::Webview,
    target_url: String,
    cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<usize, String>>,
) {
    use ghost_core::session::CookieSameSite;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX,
        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
    };
    use windows::core::{Interface, HSTRING};

    let tx_err = tx.clone();
    let dispatch_res = stage.with_webview(move |platform| {
        let controller = platform.controller();
        let result = (|| -> Result<usize, String> {
            let core = unsafe { controller.CoreWebView2() }
                .map_err(|_| "WebView2 core unavailable.".to_string())?;
            let wv2 = core
                .cast::<ICoreWebView2_2>()
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;
            let manager = unsafe { wv2.CookieManager() }
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;

            let mut applied = 0usize;
            for cookie in &cookies {
                let name = HSTRING::from(cookie.name.as_str());
                let value = HSTRING::from(cookie.value.as_str());
                let domain = HSTRING::from(cookie.domain.as_str());
                let path = HSTRING::from(cookie.path.as_str());

                let Ok(wv_cookie) =
                    (unsafe { manager.CreateCookie(&name, &value, &domain, &path) })
                else {
                    continue;
                };

                let same_site = match cookie.same_site {
                    CookieSameSite::Unspecified | CookieSameSite::Lax => {
                        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX
                    }
                    CookieSameSite::None => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE,
                    CookieSameSite::Strict => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
                };

                let ok = unsafe {
                    wv_cookie.SetIsHttpOnly(cookie.http_only).is_ok()
                        && wv_cookie.SetIsSecure(cookie.secure).is_ok()
                        && wv_cookie.SetSameSite(same_site).is_ok()
                        && cookie
                            .expiration_date
                            .map(|exp| wv_cookie.SetExpires(exp).is_ok())
                            .unwrap_or(true)
                        && manager.AddOrUpdateCookie(&wv_cookie).is_ok()
                };
                if ok {
                    applied += 1;
                }
            }

            let nav_url = HSTRING::from(target_url.as_str());
            unsafe { core.Navigate(&nav_url) }
                .map_err(|_| "Failed to navigate stage webview.".to_string())?;

            Ok(applied)
        })();
        let _ = tx.send(result);
    });

    if dispatch_res.is_err() {
        let _ = tx_err.send(Err("Failed to dispatch cookie injection.".into()));
    }
}

#[cfg(not(windows))]
#[allow(dead_code)]
pub fn enqueue_cookies_and_navigate(
    _stage: &tauri::Webview,
    _target_url: String,
    _cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<usize, String>>,
) {
    let _ = tx.send(Err(
        "Native WebView2 cookie injection is only available on Windows.".into(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn send_raw_http(raw: &str, handler_log: &Arc<Mutex<Vec<String>>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral loopback port");
        let addr = listener.local_addr().expect("local addr");
        let log = Arc::clone(handler_log);

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            handle_connection(stream, &(), &|_, validated| {
                log.lock().expect("lock").push(format!(
                    "{}|{:?}|{}|{}|{}",
                    validated.url,
                    validated.start_seconds,
                    validated.auto_ghost,
                    validated.cookies.len(),
                    validated.cookies_rejected
                ));
                Ok(HandoffOutcome {
                    cookies_applied: validated.cookies.len(),
                    cookies_rejected: validated.cookies_rejected,
                })
            });
        });

        let mut client = TcpStream::connect(addr).expect("connect");
        client.write_all(raw.as_bytes()).expect("write request");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read response");
        server.join().expect("server thread");
        resp
    }

    #[test]
    fn health_preflight_and_origin_enforcement() {
        let log = Arc::new(Mutex::new(Vec::new()));

        let health = send_raw_http(
            "GET /health HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\n\r\n",
            &log,
        );
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(health.contains("Access-Control-Allow-Origin: chrome-extension://abcdef\r\n"));
        assert!(health.contains(r#""ok":true"#));

        let preflight = send_raw_http(
            "OPTIONS /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\n\r\n",
            &log,
        );
        assert!(preflight.starts_with("HTTP/1.1 204 No Content\r\n"));
        assert!(preflight.contains("Access-Control-Allow-Private-Network: true\r\n"));

        let web_origin = send_raw_http(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: https://evil.example\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            &log,
        );
        assert!(web_origin.starts_with("HTTP/1.1 403 Forbidden\r\n"));

        let missing_origin = send_raw_http(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            &log,
        );
        assert!(missing_origin.starts_with("HTTP/1.1 403 Forbidden\r\n"));

        let bad_host = send_raw_http(
            "GET /health HTTP/1.1\r\nHost: rebind.attacker.example\r\n\r\n",
            &log,
        );
        assert!(bad_host.starts_with("HTTP/1.1 403 Forbidden\r\n"));
        assert!(log.lock().expect("lock").is_empty());
    }

    #[test]
    fn handoff_filters_cookies_and_never_echoes_secrets_on_error() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let secret = "SECRET_VALUE_MUST_NOT_ECHO";
        let payload = serde_json::json!({
            "url": "https://www.bilibili.com/video/BV1xx411c7mD",
            "t": 88.7,
            "ghost": true,
            "cookies": [
                {
                    "name": "SESSDATA",
                    "value": secret,
                    "domain": ".bilibili.com",
                    "path": "/",
                    "secure": true,
                    "httpOnly": true,
                    "sameSite": "lax"
                },
                {
                    "name": "SID",
                    "value": secret,
                    "domain": ".google.com",
                    "path": "/",
                    "secure": true,
                    "httpOnly": true,
                    "sameSite": "lax"
                }
            ]
        })
        .to_string();

        let req = format!(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            payload.len(),
            payload
        );
        let resp = send_raw_http(&req, &log);
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(resp.contains(r#""cookiesApplied":1"#));
        assert!(resp.contains(r#""cookiesRejected":1"#));
        assert!(!resp.contains(secret));
        assert_eq!(
            log.lock().expect("lock").as_slice(),
            &["https://www.bilibili.com/video/BV1xx411c7mD|Some(88)|true|1|1"]
        );

        let broken = format!("{{\"url\":123,\"value\":\"{secret}\"}}");
        let broken_req = format!(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            broken.len(),
            broken
        );
        let broken_resp = send_raw_http(&broken_req, &log);
        assert!(broken_resp.starts_with("HTTP/1.1 400 Bad Request\r\n"));
        assert!(!broken_resp.contains(secret));
    }
}
