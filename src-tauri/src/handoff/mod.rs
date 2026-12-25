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

mod cookies;
mod http;
mod pairing;

use ghost_core::session::ValidatedHandoff;
use tauri::AppHandle;

#[cfg(windows)]
pub use cookies::{enqueue_cookies_and_navigate, DISPATCH_TIMEOUT};
pub use pairing::{
    load_or_create_pairing_token, regenerate_pairing_token, write_extension_pairing_file,
    HandoffAuth,
};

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

/// Starts the loopback handoff server on a dedicated background thread.
/// Returns `Err` when `127.0.0.1:17892` cannot be bound so the UI can explicitly warn the user.
pub fn start_handoff_server<F>(app: AppHandle, auth: HandoffAuth, handler: F) -> Result<(), String>
where
    F: Fn(&AppHandle, ValidatedHandoff) -> Result<HandoffOutcome, String> + Send + Sync + 'static,
{
    let listener = http::bind_loopback_listener()?;

    std::thread::Builder::new()
        .name("ghosttv-handoff".into())
        .spawn(move || {
            http::accept_loop(listener, app, auth, handler);
        })
        .map_err(|_| "启动本地直连服务线程失败，请重启 GhostTV 后重试。".to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::cookies::is_same_navigation_url;
    use super::http::{handle_connection, TOTAL_REQUEST_DEADLINE};
    use super::*;
    use ghost_core::session::{compute_handoff_challenge_proof, is_valid_handoff_token};
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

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

        let missing_ct = send_raw_http(
            &format!(
                "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Length: 2\r\n\r\n{{}}"
            ),
            &log,
        );
        assert!(missing_ct.starts_with("HTTP/1.1 415 Unsupported Media Type\r\n"));

        let plain_ct = send_raw_http(
            &format!(
                "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\n{{}}"
            ),
            &log,
        );
        assert!(plain_ct.starts_with("HTTP/1.1 415 Unsupported Media Type\r\n"));

        let jsonp_ct = send_raw_http(
            &format!(
                "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: application/jsonp\r\nContent-Length: 2\r\n\r\n{{}}"
            ),
            &log,
        );
        assert!(jsonp_ct.starts_with("HTTP/1.1 415 Unsupported Media Type\r\n"));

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
            "POST /handoff HTTP/1.1\r\nHost: 127.0.0.1:17892\r\nOrigin: chrome-extension://abcdef\r\nX-GhostTV-Token: {TEST_TOKEN}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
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
        assert!(!is_same_navigation_url(
            "ghosttv://home",
            "https://www.bilibili.com/"
        ));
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
