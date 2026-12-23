//! Write-only local loopback handoff server (`127.0.0.1:17892`) with mutual authentication.
//!
//! Enables GhostTV's browser companion extension to hand off the active video URL,
//! playback timestamp, ghost-lock preference, and whitelisted site cookies directly into
//! WebView2's native `ICoreWebView2CookieManager` — eliminating browser protocol prompts
//! without ever reading/decrypting browser cookie databases on disk.
//!
//! Security boundaries:
//! - Binds strictly to `127.0.0.1:17892` (loopback only) and rejects non-loopback peers.
//! - Reports bind/port conflicts explicitly instead of failing silently.
//! - Mutual authentication using a locally persisted 256-bit random pairing token (stored in
//!   the app local data directory, never in `config.json`, logs, or Git):
//!   - `GET /health?nonce=...` returns HMAC-SHA256 proof so the extension verifies the real
//!     GhostTV process BEFORE sending any cookies.
//!   - `POST /handoff` enforces `X-GhostTV-Token` in constant time, plus `Host` and
//!     extension `Origin` checks, BEFORE reading any request body.
//! - Enforces a single absolute wall-clock deadline across each TCP request (prevents slowloris
//!   connection slot exhaustion).
//! - Exposes NO endpoint to read cookies or state; never logs cookie values or stores them in
//!   `config.json` or `ghosttv://` URLs.

use ghost_core::session::{
    compute_handoff_challenge_proof, hex_encode_lower, is_allowed_extension_origin, is_valid_nonce,
    is_valid_handoff_token, validate_handoff_request, verify_handoff_token, HandoffPayload,
    ValidatedCookie, DEFAULT_HANDOFF_PORT,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

const MAX_ACTIVE_CONNECTIONS: usize = 8;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_HEADER_COUNT: usize = 64;
const MAX_BODY_BYTES: usize = 256 * 1024;
const BODY_CHUNK_BYTES: usize = 4 * 1024;
const IO_TIMEOUT: Duration = Duration::from_millis(800);
const TOTAL_REQUEST_DEADLINE: Duration = Duration::from_millis(2_500);
#[cfg(windows)]
pub const DISPATCH_TIMEOUT: Duration = Duration::from_millis(2_500);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PairingFile {
    version: u32,
    token: String,
}

#[derive(Clone)]
pub struct HandoffAuth {
    token: Arc<Mutex<String>>,
}

impl HandoffAuth {
    pub fn new(initial_token: String) -> Self {
        Self {
            token: Arc::new(Mutex::new(initial_token)),
        }
    }

    pub fn token(&self) -> String {
        self.token
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn set_token(&self, next: String) {
        if let Ok(mut guard) = self.token.lock() {
            *guard = next;
        }
    }
}

pub struct HandoffOutcome {
    pub cookies_applied: usize,
    pub cookies_rejected: usize,
    pub cookies_failed: usize,
    pub duplicate: bool,
}

pub fn duplicate_outcome() -> HandoffOutcome {
    HandoffOutcome {
        cookies_applied: 0,
        cookies_rejected: 0,
        cookies_failed: 0,
        duplicate: true,
    }
}

struct ActiveConnGuard(Arc<AtomicUsize>);

impl Drop for ActiveConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

struct ParsedHeaders {
    method: String,
    path: String,
    query: Option<String>,
    host: Option<String>,
    origin: Option<String>,
    content_type: Option<String>,
    token: Option<String>,
    content_length: usize,
}

enum ParseError {
    BadRequest,
    PayloadTooLarge,
    Timeout,
}

/// Loads a persisted 256-bit pairing token, or generates and saves a fresh one if absent/invalid.
pub fn load_or_create_pairing_token(token_path: &Path) -> std::io::Result<String> {
    if let Ok(raw) = fs::read_to_string(token_path) {
        if let Ok(parsed) = serde_json::from_str::<PairingFile>(&raw) {
            if is_valid_handoff_token(&parsed.token) {
                return Ok(parsed.token.trim().to_string());
            }
        }
    }
    regenerate_pairing_token(token_path)
}

/// Generates a fresh 256-bit OS-CSPRNG pairing token and persists it to `token_path`.
pub fn regenerate_pairing_token(token_path: &Path) -> std::io::Result<String> {
    let token = generate_pairing_token()?;
    write_pairing_json(token_path, &token)?;
    Ok(token)
}

/// Writes the local extension pairing config (`pairing.json`) into the extracted extension folder.
pub fn write_extension_pairing_file(ext_dir: &Path, token: &str) -> std::io::Result<()> {
    if !is_valid_handoff_token(token) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid pairing token",
        ));
    }
    write_pairing_json(&ext_dir.join("pairing.json"), token.trim())
}

fn write_pairing_json(path: &Path, token: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(&PairingFile {
        version: 1,
        token: token.to_string(),
    })
    .map_err(|_| std::io::Error::other("serialize pairing file failed"))?;

    let tmp_path = path.with_extension("json.tmp");
    write_private_file(&tmp_path, body.as_bytes())?;
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

#[cfg(unix)]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(unix))]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(windows)]
fn generate_pairing_token() -> std::io::Result<String> {
    use windows::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };

    let mut bytes = [0u8; 32];
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_err() {
        return Err(std::io::Error::other("os csprng failed"));
    }
    Ok(hex_encode_lower(&bytes))
}

#[cfg(not(windows))]
fn generate_pairing_token() -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    let mut file = fs::File::open("/dev/urandom")?;
    file.read_exact(&mut bytes)?;
    Ok(hex_encode_lower(&bytes))
}

/// Starts the loopback handoff server on a dedicated background thread.
/// Returns `Err` when `127.0.0.1:17892` cannot be bound so the UI can explicitly warn the user.
pub fn start_handoff_server<F>(app: AppHandle, auth: HandoffAuth, handler: F) -> Result<(), String>
where
    F: Fn(&AppHandle, ghost_core::session::ValidatedHandoff) -> Result<HandoffOutcome, String>
        + Send
        + Sync
        + 'static,
{
    let addr = SocketAddr::from(([127, 0, 0, 1], DEFAULT_HANDOFF_PORT));
    let listener = TcpListener::bind(addr).map_err(|_| {
        format!(
            "本地直连端口 {DEFAULT_HANDOFF_PORT} 已被其他程序占用，浏览器扩展将暂停发送登录态 Cookie；你仍可使用剪贴板热键或 ghosttv:// 链接播放。"
        )
    })?;

    let handler = Arc::new(handler);
    let active = Arc::new(AtomicUsize::new(0));

    std::thread::Builder::new()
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
                let auth_clone = auth.clone();
                let handler_clone = Arc::clone(&handler);
                let _ = std::thread::Builder::new()
                    .name("ghosttv-handoff-req".into())
                    .spawn(move || {
                        let _guard = guard;
                        let expected = auth_clone.token();
                        handle_connection(
                            stream,
                            &expected,
                            TOTAL_REQUEST_DEADLINE,
                            &app_clone,
                            &*handler_clone,
                        );
                    });
            }
        })
        .map_err(|_| "启动本地直连服务线程失败，请重启 GhostTV 后重试。".to_string())?;

    Ok(())
}

fn handle_connection<C, F>(
    mut stream: TcpStream,
    expected_token: &str,
    total_deadline: Duration,
    ctx: &C,
    handler: &F,
) where
    F: Fn(&C, ghost_core::session::ValidatedHandoff) -> Result<HandoffOutcome, String>,
{
    let deadline = Instant::now() + total_deadline;
    if !apply_read_timeout(&stream, deadline) || !apply_write_timeout(&stream, deadline) {
        return;
    }

    let mut reader = BufReader::new(&mut stream);
    let headers = match read_http_headers(&mut reader, deadline) {
        Ok(headers) => headers,
        Err(ParseError::PayloadTooLarge) => {
            drop(reader);
            let _ = write_json_with_deadline(
                &mut stream,
                deadline,
                413,
                "Payload Too Large",
                None,
                r#"{"ok":false,"error":"payload_too_large"}"#,
            );
            return;
        }
        Err(ParseError::Timeout) => {
            return;
        }
        Err(ParseError::BadRequest) => {
            drop(reader);
            let _ = write_json_with_deadline(
                &mut stream,
                deadline,
                400,
                "Bad Request",
                None,
                r#"{"ok":false,"error":"bad_request"}"#,
            );
            return;
        }
    };

    // Validate Host before touching any route handler or request body.
    match headers.host.as_deref() {
        Some(host) if is_allowed_loopback_host(host) => {}
        _ => {
            drop(reader);
            let _ = write_json_with_deadline(
                &mut stream,
                deadline,
                403,
                "Forbidden",
                None,
                r#"{"ok":false,"error":"forbidden_host"}"#,
            );
            return;
        }
    }

    match (headers.method.as_str(), headers.path.as_str()) {
        ("OPTIONS", "/handoff") | ("OPTIONS", "/health") => {
            let origin = headers.origin.clone();
            drop(reader);
            let Some(origin) = origin.as_deref() else {
                let _ = write_empty_with_deadline(&mut stream, deadline, 403, "Forbidden", None);
                return;
            };
            if !is_allowed_extension_origin(origin) {
                let _ = write_empty_with_deadline(&mut stream, deadline, 403, "Forbidden", None);
                return;
            }
            let _ = write_preflight_with_deadline(&mut stream, deadline, origin);
        }
        ("GET", "/health") => {
            let origin = headers.origin.clone();
            let query = headers.query.clone();
            drop(reader);

            let allowed_origin = match origin.as_deref() {
                Some(o) => {
                    if !is_allowed_extension_origin(o) {
                        let _ = write_json_with_deadline(
                            &mut stream,
                            deadline,
                            403,
                            "Forbidden",
                            None,
                            r#"{"ok":false,"error":"forbidden_origin"}"#,
                        );
                        return;
                    }
                    Some(o)
                }
                None => None,
            };

            let mut resp = serde_json::json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
            });

            if let Some(nonce) = extract_query_param(query.as_deref(), "nonce") {
                if !is_valid_nonce(&nonce) {
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        400,
                        "Bad Request",
                        allowed_origin,
                        r#"{"ok":false,"error":"invalid_nonce"}"#,
                    );
                    return;
                }
                if is_valid_handoff_token(expected_token) {
                    resp["proof"] = serde_json::Value::String(compute_handoff_challenge_proof(
                        expected_token,
                        &nonce,
                    ));
                }
            }

            let body = resp.to_string();
            let _ = write_json_with_deadline(&mut stream, deadline, 200, "OK", allowed_origin, &body);
        }
        ("POST", "/handoff") => {
            let Some(origin) = headers.origin.clone() else {
                drop(reader);
                let _ = write_json_with_deadline(
                    &mut stream,
                    deadline,
                    403,
                    "Forbidden",
                    None,
                    r#"{"ok":false,"error":"origin_required"}"#,
                );
                return;
            };
            if !is_allowed_extension_origin(&origin) {
                drop(reader);
                let _ = write_json_with_deadline(
                    &mut stream,
                    deadline,
                    403,
                    "Forbidden",
                    None,
                    r#"{"ok":false,"error":"forbidden_origin"}"#,
                );
                return;
            }

            // Enforce Content-Type & pairing token BEFORE reading any request body.
            if let Some(ref ct) = headers.content_type {
                let lower = ct.trim().to_ascii_lowercase();
                if !lower.starts_with("application/json") {
                    drop(reader);
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        415,
                        "Unsupported Media Type",
                        Some(&origin),
                        r#"{"ok":false,"error":"unsupported_media_type"}"#,
                    );
                    return;
                }
            }

            let provided_token = headers.token.as_deref().unwrap_or("");
            if !verify_handoff_token(provided_token, expected_token) {
                drop(reader);
                let _ = write_json_with_deadline(
                    &mut stream,
                    deadline,
                    401,
                    "Unauthorized",
                    Some(&origin),
                    r#"{"ok":false,"error":"unauthorized"}"#,
                );
                return;
            }

            let body = match read_body_with_deadline(&mut reader, headers.content_length, deadline) {
                Ok(buf) => buf,
                Err(ParseError::Timeout) => return,
                Err(ParseError::PayloadTooLarge) => {
                    drop(reader);
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        413,
                        "Payload Too Large",
                        Some(&origin),
                        r#"{"ok":false,"error":"payload_too_large"}"#,
                    );
                    return;
                }
                Err(ParseError::BadRequest) => {
                    drop(reader);
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        400,
                        "Bad Request",
                        Some(&origin),
                        r#"{"ok":false,"error":"bad_request"}"#,
                    );
                    return;
                }
            };
            drop(reader);

            // Never echo serde parse error details because they can contain cookie fragments.
            let Ok(payload) = serde_json::from_slice::<HandoffPayload>(&body) else {
                let _ = write_json_with_deadline(
                    &mut stream,
                    deadline,
                    400,
                    "Bad Request",
                    Some(&origin),
                    r#"{"ok":false,"error":"invalid_payload"}"#,
                );
                return;
            };

            let now_unix = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| d.as_secs_f64());
            let Ok(validated) = validate_handoff_request(&payload, now_unix) else {
                let _ = write_json_with_deadline(
                    &mut stream,
                    deadline,
                    400,
                    "Bad Request",
                    Some(&origin),
                    r#"{"ok":false,"error":"validation_failed"}"#,
                );
                return;
            };

            match handler(ctx, validated) {
                Ok(outcome) => {
                    let resp = serde_json::json!({
                        "ok": true,
                        "duplicate": outcome.duplicate,
                        "cookiesApplied": outcome.cookies_applied,
                        "cookiesRejected": outcome.cookies_rejected,
                        "cookiesFailed": outcome.cookies_failed,
                    })
                    .to_string();
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        200,
                        "OK",
                        Some(&origin),
                        &resp,
                    );
                }
                Err(_) => {
                    let _ = write_json_with_deadline(
                        &mut stream,
                        deadline,
                        500,
                        "Internal Server Error",
                        Some(&origin),
                        r#"{"ok":false,"error":"handoff_failed"}"#,
                    );
                }
            }
        }
        _ => {
            drop(reader);
            let _ = write_json_with_deadline(
                &mut stream,
                deadline,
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
    trimmed == "127.0.0.1" || trimmed == format!("127.0.0.1:{DEFAULT_HANDOFF_PORT}")
}

fn extract_query_param(query: Option<&str>, key: &str) -> Option<String> {
    let q = query?;
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == key {
            return Some(v.to_string());
        }
    }
    None
}

fn remaining_timeout(deadline: Instant) -> Option<Duration> {
    let now = Instant::now();
    if now >= deadline {
        return None;
    }
    Some((deadline - now).min(IO_TIMEOUT))
}

fn apply_read_timeout(stream: &TcpStream, deadline: Instant) -> bool {
    let Some(timeout) = remaining_timeout(deadline) else {
        return false;
    };
    stream.set_read_timeout(Some(timeout)).is_ok()
}

fn apply_write_timeout(stream: &TcpStream, deadline: Instant) -> bool {
    let Some(timeout) = remaining_timeout(deadline) else {
        return false;
    };
    stream.set_write_timeout(Some(timeout)).is_ok()
}

fn read_http_headers(
    reader: &mut BufReader<&mut TcpStream>,
    deadline: Instant,
) -> Result<ParsedHeaders, ParseError> {
    let mut header_bytes = 0usize;

    let mut request_line = String::new();
    let n = read_bounded_line(reader, &mut request_line, MAX_HEADER_BYTES, deadline)?;
    if n == 0 {
        return Err(ParseError::BadRequest);
    }
    header_bytes += n;

    let mut parts = request_line.trim_end_matches(['\r', '\n']).split_whitespace();
    let method = parts
        .next()
        .ok_or(ParseError::BadRequest)?
        .to_ascii_uppercase();
    let target = parts.next().ok_or(ParseError::BadRequest)?;
    let _version = parts.next().ok_or(ParseError::BadRequest)?;
    if parts.next().is_some() {
        return Err(ParseError::BadRequest);
    }

    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), Some(q.to_string())),
        None => (target.to_string(), None),
    };

    let mut host = None;
    let mut origin = None;
    let mut content_type = None;
    let mut token = None;
    let mut content_length = 0usize;
    let mut header_count = 0usize;

    loop {
        let mut line = String::new();
        let read =
            read_bounded_line(reader, &mut line, MAX_HEADER_BYTES - header_bytes, deadline)?;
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
            "x-ghosttv-token" => token = Some(value),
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

    Ok(ParsedHeaders {
        method,
        path,
        query,
        host,
        origin,
        content_type,
        token,
        content_length,
    })
}

fn read_body_with_deadline(
    reader: &mut BufReader<&mut TcpStream>,
    content_length: usize,
    deadline: Instant,
) -> Result<Vec<u8>, ParseError> {
    if content_length > MAX_BODY_BYTES {
        return Err(ParseError::PayloadTooLarge);
    }
    let mut body = vec![0u8; content_length];
    let mut offset = 0usize;
    while offset < content_length {
        if !apply_read_timeout(reader.get_ref(), deadline) {
            return Err(ParseError::Timeout);
        }
        let end = (offset + BODY_CHUNK_BYTES).min(content_length);
        match reader.read(&mut body[offset..end]) {
            Ok(0) => return Err(ParseError::BadRequest),
            Ok(read) => offset += read,
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(ParseError::Timeout);
                }
            }
            Err(_) => return Err(ParseError::BadRequest),
        }
    }
    Ok(body)
}

fn read_bounded_line(
    reader: &mut BufReader<&mut TcpStream>,
    out: &mut String,
    max_bytes: usize,
    deadline: Instant,
) -> Result<usize, ParseError> {
    let mut total = 0usize;
    let mut raw = Vec::new();
    loop {
        if !apply_read_timeout(reader.get_ref(), deadline) {
            return Err(ParseError::Timeout);
        }
        let available = match reader.fill_buf() {
            Ok(buf) => buf,
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(ParseError::Timeout);
                }
                continue;
            }
            Err(_) => return Err(ParseError::BadRequest),
        };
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

fn write_preflight_with_deadline(
    stream: &mut TcpStream,
    deadline: Instant,
    origin: &str,
) -> std::io::Result<()> {
    if !apply_write_timeout(stream, deadline) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "request deadline exceeded",
        ));
    }
    let resp = format!(
        "HTTP/1.1 204 No Content\r\n\
         Access-Control-Allow-Origin: {origin}\r\n\
         Vary: Origin\r\n\
         Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, X-GhostTV-Token\r\n\
         Access-Control-Allow-Private-Network: true\r\n\
         Access-Control-Max-Age: 600\r\n\
         Content-Length: 0\r\n\
         Connection: close\r\n\r\n"
    );
    stream.write_all(resp.as_bytes())
}

fn write_empty_with_deadline(
    stream: &mut TcpStream,
    deadline: Instant,
    status: u16,
    reason: &str,
    origin: Option<&str>,
) -> std::io::Result<()> {
    if !apply_write_timeout(stream, deadline) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "request deadline exceeded",
        ));
    }
    let cors = origin
        .map(|o| format!("Access-Control-Allow-Origin: {o}\r\nVary: Origin\r\n"))
        .unwrap_or_default();
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\n{cors}Content-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(resp.as_bytes())
}

fn write_json_with_deadline(
    stream: &mut TcpStream,
    deadline: Instant,
    status: u16,
    reason: &str,
    origin: Option<&str>,
    body: &str,
) -> std::io::Result<()> {
    if !apply_write_timeout(stream, deadline) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "request deadline exceeded",
        ));
    }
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

/// Checks whether two HTTP(S) URLs refer to the same document ignoring `#fragment`,
/// so WebView2 can call `Reload()` instead of a no-op fragment navigation after cookie injection.
pub fn is_same_navigation_url(current: &str, target: &str) -> bool {
    fn strip_frag(u: &str) -> &str {
        u.split('#').next().unwrap_or(u)
    }
    let Ok(cur_parsed) = url::Url::parse(strip_frag(current)) else {
        return false;
    };
    let Ok(tgt_parsed) = url::Url::parse(strip_frag(target)) else {
        return false;
    };
    cur_parsed.scheme() == tgt_parsed.scheme()
        && cur_parsed.host_str() == tgt_parsed.host_str()
        && cur_parsed.port_or_known_default() == tgt_parsed.port_or_known_default()
        && cur_parsed.path() == tgt_parsed.path()
        && cur_parsed.query() == tgt_parsed.query()
}

/// Enqueues WebView2 cookie injection followed strictly by `ICoreWebView2::Navigate`
/// (or `Reload` when targeting the already-loaded URL) on the WebView2 UI thread,
/// reporting `(cookies_applied, cookies_failed)` back over `tx`.
///
/// Important: never block on the corresponding receiver from the main/UI thread!
#[cfg(windows)]
pub fn enqueue_cookies_and_navigate(
    stage: &tauri::Webview,
    current_url: Option<String>,
    target_url: String,
    cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<(usize, usize), String>>,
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
        let result = (|| -> Result<(usize, usize), String> {
            let core = unsafe { controller.CoreWebView2() }
                .map_err(|_| "WebView2 core unavailable.".to_string())?;
            let wv2 = core
                .cast::<ICoreWebView2_2>()
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;
            let manager = unsafe { wv2.CookieManager() }
                .map_err(|_| "WebView2 cookie manager unavailable.".to_string())?;

            let mut applied = 0usize;
            let mut failed = 0usize;
            for cookie in &cookies {
                let name = HSTRING::from(cookie.name.as_str());
                let value = HSTRING::from(cookie.value.as_str());
                let domain = HSTRING::from(cookie.domain.as_str());
                let path = HSTRING::from(cookie.path.as_str());

                let Ok(wv_cookie) =
                    (unsafe { manager.CreateCookie(&name, &value, &domain, &path) })
                else {
                    failed += 1;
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
                } else {
                    failed += 1;
                }
            }

            let should_reload = current_url
                .as_deref()
                .is_some_and(|cur| is_same_navigation_url(cur, &target_url));
            if should_reload {
                unsafe { core.Reload() }
                    .map_err(|_| "Failed to reload stage webview.".to_string())?;
            } else {
                let nav_url = HSTRING::from(target_url.as_str());
                unsafe { core.Navigate(&nav_url) }
                    .map_err(|_| "Failed to navigate stage webview.".to_string())?;
            }

            Ok((applied, failed))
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
    _current_url: Option<String>,
    _target_url: String,
    _cookies: Vec<ValidatedCookie>,
    tx: std::sync::mpsc::SyncSender<Result<(usize, usize), String>>,
) {
    let _ = tx.send(Err(
        "Native WebView2 cookie injection is only available on Windows.".into(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn send_raw_http_with_deadline(
        raw: &str,
        deadline: Duration,
        handler_log: &Arc<Mutex<Vec<String>>>,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral loopback port");
        let addr = listener.local_addr().expect("local addr");
        let log = Arc::clone(handler_log);

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            handle_connection(stream, TEST_TOKEN, deadline, &(), &|_, validated| {
                log.lock().expect("lock").push(format!(
                    "{}|{:?}|{}|{:?}|{}|{}",
                    validated.url,
                    validated.start_seconds,
                    validated.auto_ghost,
                    validated.request_id,
                    validated.cookies.len(),
                    validated.cookies_rejected
                ));
                Ok(HandoffOutcome {
                    cookies_applied: validated.cookies.len(),
                    cookies_rejected: validated.cookies_rejected,
                    cookies_failed: 0,
                    duplicate: false,
                })
            });
        });

        let mut client = TcpStream::connect(addr).expect("connect");
        client.write_all(raw.as_bytes()).expect("write request");
        let mut resp = String::new();
        let _ = client.read_to_string(&mut resp);
        server.join().expect("server thread");
        resp
    }

    fn send_raw_http(raw: &str, handler_log: &Arc<Mutex<Vec<String>>>) -> String {
        send_raw_http_with_deadline(raw, TOTAL_REQUEST_DEADLINE, handler_log)
    }

    #[test]
    fn health_challenge_preflight_host_and_origin_enforcement() {
        let log = Arc::new(Mutex::new(Vec::new()));

        let nonce = "nonce_0123456789abcdef";
        let expected_proof = compute_handoff_challenge_proof(TEST_TOKEN, nonce);
        let health = send_raw_http(
            &format!(
                "GET /health?nonce={nonce} HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\n\r\n"
            ),
            &log,
        );
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(health.contains("Access-Control-Allow-Origin: chrome-extension://abcdef\r\n"));
        assert!(health.contains(&format!(r#""proof":"{expected_proof}""#)));

        let bad_nonce = send_raw_http(
            "GET /health?nonce=short HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\n\r\n",
            &log,
        );
        assert!(bad_nonce.starts_with("HTTP/1.1 400 Bad Request\r\n"));

        let preflight = send_raw_http(
            "OPTIONS /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\n\r\n",
            &log,
        );
        assert!(preflight.starts_with("HTTP/1.1 204 No Content\r\n"));
        assert!(preflight.contains("X-GhostTV-Token"));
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

        let missing_token = send_raw_http(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            &log,
        );
        assert!(missing_token.starts_with("HTTP/1.1 401 Unauthorized\r\n"));

        let wrong_token = send_raw_http(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            &log,
        );
        assert!(wrong_token.starts_with("HTTP/1.1 401 Unauthorized\r\n"));

        let missing_host = send_raw_http("GET /health HTTP/1.1\r\n\r\n", &log);
        assert!(missing_host.starts_with("HTTP/1.1 403 Forbidden\r\n"));

        let bad_host = send_raw_http(
            "GET /health HTTP/1.1\r\nHost: rebind.attacker.example\r\n\r\n",
            &log,
        );
        assert!(bad_host.starts_with("HTTP/1.1 403 Forbidden\r\n"));
        assert!(log.lock().expect("lock").is_empty());
    }

    #[test]
    fn handoff_filters_cookies_tracks_request_id_and_never_echoes_secrets() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let secret = "SECRET_VALUE_MUST_NOT_ECHO";
        let payload = serde_json::json!({
            "url": "https://www.bilibili.com/video/BV1xx411c7mD",
            "t": 88.7,
            "ghost": true,
            "requestId": "req-001",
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
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            payload.len(),
            payload
        );
        let resp = send_raw_http(&req, &log);
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(resp.contains(r#""cookiesApplied":1"#));
        assert!(resp.contains(r#""cookiesRejected":1"#));
        assert!(resp.contains(r#""cookiesFailed":0"#));
        assert!(!resp.contains(secret));
        assert_eq!(
            log.lock().expect("lock").as_slice(),
            &["https://www.bilibili.com/video/BV1xx411c7mD|Some(88)|true|Some(\"req-001\")|1|1"]
        );

        let broken = format!("{{\"url\":123,\"value\":\"{secret}\"}}");
        let broken_req = format!(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            broken.len(),
            broken
        );
        let broken_resp = send_raw_http(&broken_req, &log);
        assert!(broken_resp.starts_with("HTTP/1.1 400 Bad Request\r\n"));
        assert!(!broken_resp.contains(secret));
    }

    #[test]
    fn enforces_absolute_deadline_on_slow_body_and_rejects_unauth_before_reading_body() {
        // Unauthorized request without sending the advertised body still returns 401 immediately.
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            handle_connection(
                stream,
                TEST_TOKEN,
                Duration::from_millis(500),
                &(),
                &|_, _| {
                    panic!("must not call handler");
                },
            );
        });
        let mut client = TcpStream::connect(addr).expect("connect");
        client
            .write_all(b"POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nContent-Type: application/json\r\nContent-Length: 1024\r\n\r\n")
            .expect("write headers");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read resp");
        server.join().expect("join");
        assert!(resp.starts_with("HTTP/1.1 401 Unauthorized\r\n"));

        // Slow body drip terminates at the absolute deadline instead of resetting per byte.
        let listener2 = TcpListener::bind("127.0.0.1:0").expect("bind2");
        let addr2 = listener2.local_addr().expect("addr2");
        let start = Instant::now();
        let server2 = std::thread::spawn(move || {
            let (stream, _) = listener2.accept().expect("accept2");
            handle_connection(
                stream,
                TEST_TOKEN,
                Duration::from_millis(180),
                &(),
                &|_, _| {
                    panic!("must not call handler");
                },
            );
        });
        let mut client2 = TcpStream::connect(addr2).expect("connect2");
        let header = format!(
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n"
        );
        client2.write_all(header.as_bytes()).expect("hdr");
        for _ in 0..8 {
            let _ = client2.write_all(b"{");
            let _ = client2.flush();
            std::thread::sleep(Duration::from_millis(45));
        }
        server2.join().expect("join2");
        assert!(start.elapsed() < Duration::from_millis(600));
    }

    #[test]
    fn compares_urls_ignoring_fragment_for_reload_detection() {
        assert!(is_same_navigation_url(
            "https://www.bilibili.com/video/BV1xx411c7mD?p=1#reply",
            "https://www.bilibili.com/video/BV1xx411c7mD?p=1"
        ));
        assert!(!is_same_navigation_url(
            "https://www.bilibili.com/video/BV1xx411c7mD?p=1",
            "https://www.bilibili.com/video/BV1xx411c7mD?p=2"
        ));
        assert!(!is_same_navigation_url("ghosttv://home", "https://www.bilibili.com/"));
    }

    #[test]
    fn persists_and_regenerates_csprng_pairing_token() {
        let dir = std::env::temp_dir().join(format!("ghosttv-pair-test-{}", std::process::id()));
        let path = dir.join("handoff-pairing.json");
        let t1 = load_or_create_pairing_token(&path).expect("create");
        assert!(is_valid_handoff_token(&t1));
        assert_eq!(t1.len(), 64);

        let t2 = load_or_create_pairing_token(&path).expect("reload");
        assert_eq!(t1, t2);

        let t3 = regenerate_pairing_token(&path).expect("regen");
        assert!(is_valid_handoff_token(&t3));
        assert_ne!(t1, t3);

        let _ = fs::remove_dir_all(&dir);
    }
}
