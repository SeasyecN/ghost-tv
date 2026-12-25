//! Loopback-only HTTP server transport with deadline enforcement and pre-body auth checks.

use crate::handoff::{HandoffAuth, HandoffOutcome};
use ghost_core::session::{
    compute_handoff_challenge_proof, is_allowed_extension_origin, is_valid_handoff_token,
    is_valid_nonce, validate_handoff_request, verify_handoff_token, HandoffPayload,
    ValidatedHandoff, DEFAULT_HANDOFF_PORT,
};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

const MAX_ACTIVE_CONNECTIONS: usize = 8;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_HEADER_COUNT: usize = 64;
const MAX_BODY_BYTES: usize = 256 * 1024;
const BODY_CHUNK_BYTES: usize = 4 * 1024;
const IO_TIMEOUT: Duration = Duration::from_millis(800);
pub(super) const TOTAL_REQUEST_DEADLINE: Duration = Duration::from_millis(2_500);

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

pub(super) fn bind_loopback_listener() -> Result<TcpListener, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], DEFAULT_HANDOFF_PORT));
    TcpListener::bind(addr).map_err(|_| {
        format!(
            "本地直连端口 {DEFAULT_HANDOFF_PORT} 已被其他程序占用，浏览器扩展将暂停发送登录态 Cookie；你仍可使用剪贴板热键或 ghosttv:// 链接播放。"
        )
    })
}

pub(super) fn accept_loop<F>(listener: TcpListener, app: AppHandle, auth: HandoffAuth, handler: F)
where
    F: Fn(&AppHandle, ValidatedHandoff) -> Result<HandoffOutcome, String> + Send + Sync + 'static,
{
    let handler = Arc::new(handler);
    let active = Arc::new(AtomicUsize::new(0));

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
}

pub(super) fn handle_connection<C, F>(
    mut stream: TcpStream,
    expected_token: &str,
    total_deadline: Duration,
    ctx: &C,
    handler: &F,
) where
    F: Fn(&C, ValidatedHandoff) -> Result<HandoffOutcome, String>,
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
            let _ = write_json_error(
                &mut stream,
                deadline,
                413,
                "Payload Too Large",
                None,
                "payload_too_large",
            );
            return;
        }
        Err(ParseError::Timeout) => return,
        Err(ParseError::BadRequest) => {
            drop(reader);
            let _ = write_json_error(
                &mut stream,
                deadline,
                400,
                "Bad Request",
                None,
                "bad_request",
            );
            return;
        }
    };

    // Validate Host before touching any route handler or request body.
    match headers.host.as_deref() {
        Some(host) if is_allowed_loopback_host(host) => {}
        _ => {
            drop(reader);
            let _ = write_json_error(
                &mut stream,
                deadline,
                403,
                "Forbidden",
                None,
                "forbidden_host",
            );
            return;
        }
    }

    match (headers.method.as_str(), headers.path.as_str()) {
        ("OPTIONS", "/handoff") | ("OPTIONS", "/health") => {
            drop(reader);
            handle_options(&mut stream, &headers, deadline);
        }
        ("GET", "/health") => {
            drop(reader);
            handle_health(&mut stream, expected_token, &headers, deadline);
        }
        ("POST", "/handoff") => {
            handle_handoff(reader, &headers, expected_token, deadline, ctx, handler);
        }
        _ => {
            drop(reader);
            let _ = write_json_error(&mut stream, deadline, 404, "Not Found", None, "not_found");
        }
    }
}

fn handle_options(stream: &mut TcpStream, headers: &ParsedHeaders, deadline: Instant) {
    let Some(origin) = headers.origin.as_deref() else {
        let _ = write_empty_with_deadline(stream, deadline, 403, "Forbidden", None);
        return;
    };
    if !is_allowed_extension_origin(origin) {
        let _ = write_empty_with_deadline(stream, deadline, 403, "Forbidden", None);
        return;
    }
    let _ = write_preflight_with_deadline(stream, deadline, origin);
}

fn handle_health(
    stream: &mut TcpStream,
    expected_token: &str,
    headers: &ParsedHeaders,
    deadline: Instant,
) {
    let allowed_origin = match headers.origin.as_deref() {
        Some(o) => {
            if !is_allowed_extension_origin(o) {
                let _ =
                    write_json_error(stream, deadline, 403, "Forbidden", None, "forbidden_origin");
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

    if let Some(nonce) = extract_query_param(headers.query.as_deref(), "nonce") {
        if !is_valid_nonce(&nonce) {
            let _ = write_json_error(
                stream,
                deadline,
                400,
                "Bad Request",
                allowed_origin,
                "invalid_nonce",
            );
            return;
        }
        if is_valid_handoff_token(expected_token) {
            resp["proof"] =
                serde_json::Value::String(compute_handoff_challenge_proof(expected_token, &nonce));
        }
    }

    let body = resp.to_string();
    let _ = write_json_with_deadline(stream, deadline, 200, "OK", allowed_origin, &body);
}

fn handle_handoff<C, F>(
    mut reader: BufReader<&mut TcpStream>,
    headers: &ParsedHeaders,
    expected_token: &str,
    deadline: Instant,
    ctx: &C,
    handler: &F,
) where
    F: Fn(&C, ValidatedHandoff) -> Result<HandoffOutcome, String>,
{
    let Some(origin) = headers.origin.as_deref() else {
        let stream = reader.into_inner();
        let _ = write_json_error(stream, deadline, 403, "Forbidden", None, "origin_required");
        return;
    };
    if !is_allowed_extension_origin(origin) {
        let stream = reader.into_inner();
        let _ = write_json_error(stream, deadline, 403, "Forbidden", None, "forbidden_origin");
        return;
    }

    // Enforce Content-Type & pairing token BEFORE reading any request body.
    let content_type_ok = headers
        .content_type
        .as_deref()
        .map(|ct| {
            ct.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("application/json")
        })
        .unwrap_or(false);
    if !content_type_ok {
        let stream = reader.into_inner();
        let _ = write_json_error(
            stream,
            deadline,
            415,
            "Unsupported Media Type",
            Some(origin),
            "unsupported_media_type",
        );
        return;
    }

    let provided_token = headers.token.as_deref().unwrap_or("");
    if !verify_handoff_token(provided_token, expected_token) {
        let stream = reader.into_inner();
        let _ = write_json_error(
            stream,
            deadline,
            401,
            "Unauthorized",
            Some(origin),
            "unauthorized",
        );
        return;
    }

    let body = match read_body_with_deadline(&mut reader, headers.content_length, deadline) {
        Ok(buf) => buf,
        Err(ParseError::Timeout) => return,
        Err(ParseError::PayloadTooLarge) => {
            let stream = reader.into_inner();
            let _ = write_json_error(
                stream,
                deadline,
                413,
                "Payload Too Large",
                Some(origin),
                "payload_too_large",
            );
            return;
        }
        Err(ParseError::BadRequest) => {
            let stream = reader.into_inner();
            let _ = write_json_error(
                stream,
                deadline,
                400,
                "Bad Request",
                Some(origin),
                "bad_request",
            );
            return;
        }
    };
    let stream = reader.into_inner();

    // Never echo serde parse error details because they can contain cookie fragments.
    let Ok(payload) = serde_json::from_slice::<HandoffPayload>(&body) else {
        let _ = write_json_error(
            stream,
            deadline,
            400,
            "Bad Request",
            Some(origin),
            "invalid_payload",
        );
        return;
    };

    let now_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs_f64());
    let Ok(validated) = validate_handoff_request(&payload, now_unix) else {
        let _ = write_json_error(
            stream,
            deadline,
            400,
            "Bad Request",
            Some(origin),
            "validation_failed",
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
            let _ = write_json_with_deadline(stream, deadline, 200, "OK", Some(origin), &resp);
        }
        Err(_) => {
            let _ = write_json_error(
                stream,
                deadline,
                500,
                "Internal Server Error",
                Some(origin),
                "handoff_failed",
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

    let mut parts = request_line
        .trim_end_matches(['\r', '\n'])
        .split_whitespace();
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
        let read = read_bounded_line(reader, &mut line, MAX_HEADER_BYTES - header_bytes, deadline)?;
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

fn write_json_error(
    stream: &mut TcpStream,
    deadline: Instant,
    status: u16,
    reason: &str,
    origin: Option<&str>,
    error_code: &str,
) -> std::io::Result<()> {
    let body = format!(r#"{{"ok":false,"error":"{error_code}"}}"#);
    write_json_with_deadline(stream, deadline, status, reason, origin, &body)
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
