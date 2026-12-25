//! Pure-Rust deep-link URI parser (`ghosttv://play?...` / `ghosttv://open?...`)
//! and clipboard video link resolver (HTTP/HTTPS URLs, share text, Bilibili BV/av tokens).

use crate::session::sanitize_request_id;

pub const MAX_START_SECONDS: u32 = 86_400;

const UNSAFE_SCHEME_PREFIXES: &[&str] = &[
    "javascript:",
    "vbscript:",
    "data:",
    "file:",
    "blob:",
    "about:",
    "mailto:",
    "tel:",
    "chrome:",
    "edge:",
    "ms-settings:",
    "ftp://",
    "ftps://",
    "ws://",
    "wss://",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeepLinkRequest {
    pub url: String,
    pub start_seconds: Option<u32>,
    pub auto_ghost: bool,
    pub request_id: Option<String>,
}

/// Parses a `ghosttv://play?url=...&t=...&ghost=...` or `ghosttv://open?...` deep link.
///
/// Security: strictly validates that the decoded `url` uses `http://` or `https://`
/// with a non-empty host and no whitespace/control characters.
pub fn parse_deep_link(raw: &str) -> Option<DeepLinkRequest> {
    let trimmed = raw.trim();
    let rest = strip_prefix_ignore_ascii_case(trimmed, "ghosttv://")?;
    let (action_part, query_with_frag) = rest.split_once('?')?;
    let action = action_part.trim_end_matches('/');
    if !action.eq_ignore_ascii_case("play") && !action.eq_ignore_ascii_case("open") {
        return None;
    }

    let query = query_with_frag.split('#').next().unwrap_or(query_with_frag);

    let mut target_url: Option<String> = None;
    let mut start_seconds: Option<u32> = None;
    let mut auto_ghost = false;
    let mut request_id: Option<String> = None;

    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_key, raw_val) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_decode(raw_key);
        let val = percent_decode(raw_val);

        if key.eq_ignore_ascii_case("url") {
            let normalized = normalize_http_url(&val)?;
            target_url = Some(normalized);
        } else if key.eq_ignore_ascii_case("t") {
            let trimmed_val = val.trim();
            if let Ok(secs) = trimmed_val.parse::<u64>() {
                start_seconds = Some(secs.min(u64::from(MAX_START_SECONDS)) as u32);
            }
        } else if key.eq_ignore_ascii_case("ghost") {
            let trimmed_val = val.trim();
            auto_ghost = trimmed_val == "1" || trimmed_val.eq_ignore_ascii_case("true");
        } else if key.eq_ignore_ascii_case("rid") || key.eq_ignore_ascii_case("requestId") {
            request_id = sanitize_request_id(Some(&val));
        }
    }

    let url = target_url?;
    Some(DeepLinkRequest {
        url,
        start_seconds,
        auto_ghost,
        request_id,
    })
}

/// Extracts the first valid `ghosttv://` deep link from process arguments.
pub fn extract_deep_link_from_args<I, S>(args: I) -> Option<DeepLinkRequest>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .find_map(|arg| parse_deep_link(arg.as_ref()))
}

/// Extracts a playable `http://` or `https://` URL from arbitrary clipboard text.
///
/// Supports:
/// - `ghosttv://play?...` / `ghosttv://open?...` deep links
/// - Direct `http://` or `https://` URLs
/// - Share texts containing URLs (e.g. `【视频标题】 https://b23.tv/xxxx`)
/// - Bilibili `BV[0-9A-Za-z]{8,14}` or `av[0-9]{3,14}` tokens (standalone or inside share text)
///
/// Rejects unsafe schemes (`javascript:`, `file:`, `data:`, `ftp://`, etc.).
pub fn resolve_clipboard_input(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if starts_with_unsafe_scheme(trimmed) {
        return None;
    }

    // If the clipboard starts with `ghosttv://`, either parse it strictly or reject.
    if strip_prefix_ignore_ascii_case(trimmed, "ghosttv://").is_some() {
        return parse_deep_link(trimmed).map(|req| req.url);
    }

    // Reject single-token unknown URI schemes like `custom-app://foo`
    if !trimmed.chars().any(char::is_whitespace) && starts_with_unknown_scheme_authority(trimmed) {
        return None;
    }

    // Check for embedded `ghosttv://` deep link in share text
    if let Some(deep) = extract_embedded_deep_link(trimmed) {
        return Some(deep.url);
    }

    // Extract first valid `http://` or `https://` URL
    if let Some(url) = extract_http_url(trimmed) {
        return Some(url);
    }

    // Fallback: extract Bilibili BV or av token
    if let Some(bv) = extract_bilibili_bv(trimmed) {
        return Some(format!("https://www.bilibili.com/video/{bv}"));
    }
    if let Some(av_digits) = extract_bilibili_av(trimmed) {
        return Some(format!("https://www.bilibili.com/video/av{av_digits}"));
    }

    None
}

fn strip_prefix_ignore_ascii_case<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let head = input.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        Some(&input[prefix.len()..])
    } else {
        None
    }
}

fn starts_with_unsafe_scheme(input: &str) -> bool {
    UNSAFE_SCHEME_PREFIXES
        .iter()
        .any(|prefix| strip_prefix_ignore_ascii_case(input, prefix).is_some())
}

fn starts_with_unknown_scheme_authority(input: &str) -> bool {
    let Some(idx) = input.find("://") else {
        return false;
    };
    let scheme = &input[..idx];
    if scheme.is_empty() {
        return false;
    }
    let valid_scheme = scheme.as_bytes()[0].is_ascii_alphabetic()
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
    valid_scheme
        && !scheme.eq_ignore_ascii_case("http")
        && !scheme.eq_ignore_ascii_case("https")
        && !scheme.eq_ignore_ascii_case("ghosttv")
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Returns `true` when `raw` is an HTTP(S) URL suitable for persisting as `config.last_url`.
/// Excludes OAuth login flows, search/account utility pages, and reserved non-content paths.
pub fn should_persist_last_url(raw: &str) -> bool {
    let Some(normalized) = normalize_http_url(raw) else {
        return false;
    };
    let rest = strip_prefix_ignore_ascii_case(&normalized, "https://")
        .or_else(|| strip_prefix_ignore_ascii_case(&normalized, "http://"))
        .unwrap_or(&normalized);
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, hp)| hp)
        .unwrap_or(authority);
    let host = if let Some(bracket_rest) = host_port.strip_prefix('[') {
        bracket_rest
            .find(']')
            .map(|close| &bracket_rest[..close])
            .unwrap_or(host_port)
    } else if let Some((h, _)) = host_port.rsplit_once(':') {
        h
    } else {
        host_port
    }
    .to_ascii_lowercase();

    let path = rest[authority_end..]
        .split(['?', '#'])
        .next()
        .unwrap_or("/");
    let path_lower = path.to_ascii_lowercase();

    if matches!(
        host.as_str(),
        "passport.bilibili.com"
            | "accounts.google.com"
            | "id.twitch.tv"
            | "search.bilibili.com"
            | "account.bilibili.com"
    ) {
        return false;
    }

    if (host == "bilibili.com" || host.ends_with(".bilibili.com"))
        && ["/search", "/account", "/correspond", "/blackboard"]
            .iter()
            .any(|p| path_lower == *p || path_lower.starts_with(&format!("{p}/")))
    {
        return false;
    }

    if (host == "youtube.com" || host.ends_with(".youtube.com"))
        && (path_lower == "/results"
            || path_lower.starts_with("/results/")
            || path_lower == "/feed"
            || path_lower.starts_with("/feed/"))
    {
        return false;
    }

    if host == "twitch.tv" || host.ends_with(".twitch.tv") {
        let first_seg = path_lower.trim_start_matches('/').split('/').next().unwrap_or("");
        if matches!(
            first_seg,
            "login"
                | "signup"
                | "settings"
                | "wallet"
                | "turbo"
                | "jobs"
                | "downloads"
                | "inventory"
                | "drops"
                | "subscriptions"
                | "search"
        ) {
            return false;
        }
    }

    true
}

pub(crate) fn normalize_http_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let (scheme, rest) = if let Some(rest) = strip_prefix_ignore_ascii_case(trimmed, "https://") {
        ("https://", rest)
    } else {
        let rest = strip_prefix_ignore_ascii_case(trimmed, "http://")?;
        ("http://", rest)
    };

    if rest.is_empty()
        || rest
            .bytes()
            .any(|b| b <= 0x20 || b == 0x7F || matches!(b, b'<' | b'>' | b'"'))
    {
        return None;
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }

    // Strip optional userinfo@
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, hp)| hp)
        .unwrap_or(authority);
    if host_port.is_empty() {
        return None;
    }

    // Validate host part (supporting IPv6 bracketed hosts and standard hostnames)
    let host = if let Some(bracket_rest) = host_port.strip_prefix('[') {
        let close = bracket_rest.find(']')?;
        let inner = &bracket_rest[..close];
        if inner.is_empty() {
            return None;
        }
        let after = &bracket_rest[close + 1..];
        if let Some(port) = after.strip_prefix(':') {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
        } else if !after.is_empty() {
            return None;
        }
        inner
    } else if let Some((h, port)) = host_port.rsplit_once(':') {
        if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        h
    } else {
        host_port
    };

    if host.is_empty() || host == "." || host == ".." || host.starts_with('.') {
        return None;
    }

    Some(format!("{scheme}{rest}"))
}

fn is_url_stop_char(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(ch, '"' | '\'' | '<' | '>' | '`')
        || matches!(
            ch,
            '\u{3000}'..='\u{303F}' | '\u{4E00}'..='\u{9FFF}' | '\u{FF00}'..='\u{FFEF}'
        )
}

fn trim_trailing_url_punctuation(mut s: &str) -> &str {
    while let Some(last) = s.chars().next_back() {
        let should_trim = match last {
            '.' | ',' | ';' | '!' | '?' => true,
            ')' => s.matches(')').count() > s.matches('(').count(),
            ']' => s.matches(']').count() > s.matches('[').count(),
            '}' => s.matches('}').count() > s.matches('{').count(),
            _ => false,
        };
        if should_trim {
            s = &s[..s.len() - last.len_utf8()];
        } else {
            break;
        }
    }
    s
}

fn extract_embedded_deep_link(input: &str) -> Option<DeepLinkRequest> {
    let mut offset = 0;
    while offset < input.len() {
        let slice = &input[offset..];
        let Some(pos) = find_ascii_case_insensitive(slice, "ghosttv://") else {
            break;
        };
        let start = offset + pos;
        let boundary_ok = input[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if boundary_ok {
            let tail = &input[start..];
            let end = tail.find(is_url_stop_char).unwrap_or(tail.len());
            let candidate = trim_trailing_url_punctuation(&tail[..end]);
            if let Some(req) = parse_deep_link(candidate) {
                return Some(req);
            }
        }
        offset = start + "ghosttv://".len();
    }
    None
}

fn extract_http_url(input: &str) -> Option<String> {
    let mut offset = 0;
    while offset < input.len() {
        let slice = &input[offset..];
        let next_https = find_ascii_case_insensitive(slice, "https://");
        let next_http = find_ascii_case_insensitive(slice, "http://");
        let rel_pos = match (next_https, next_http) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => break,
        };

        let start = offset + rel_pos;
        let boundary_ok = input[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        if boundary_ok {
            let tail = &input[start..];
            let end = tail.find(is_url_stop_char).unwrap_or(tail.len());
            let candidate = trim_trailing_url_punctuation(&tail[..end]);
            if let Some(normalized) = normalize_http_url(candidate) {
                return Some(normalized);
            }
        }
        offset = start + 4;
    }
    None
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    for i in 0..=(h.len() - n.len()) {
        if h[i..i + n.len()].eq_ignore_ascii_case(n) {
            return Some(i);
        }
    }
    None
}

fn extract_bilibili_bv(input: &str) -> Option<&str> {
    let bytes = input.as_bytes();
    let mut i = 0;
    while i + 10 <= bytes.len() {
        if bytes[i] == b'B' && bytes[i + 1] == b'V' {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            if prev_ok {
                let mut end = i + 2;
                while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
                    end += 1;
                }
                let body_len = end - (i + 2);
                if (8..=14).contains(&body_len) {
                    return Some(&input[i..end]);
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    None
}

fn extract_bilibili_av(input: &str) -> Option<&str> {
    let bytes = input.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if matches!(bytes[i], b'a' | b'A') && matches!(bytes[i + 1], b'v' | b'V') {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            if prev_ok {
                let mut end = i + 2;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
                let digit_len = end - (i + 2);
                let next_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
                if (3..=14).contains(&digit_len) && next_ok {
                    return Some(&input[i + 2..end]);
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_bilibili_and_youtube_deep_links() {
        let bili = parse_deep_link(
            "ghosttv://play?url=https%3A%2F%2Fwww.bilibili.com%2Fvideo%2FBV1xx411c7mD&t=125&ghost=1",
        )
        .expect("valid bilibili deep link");
        assert_eq!(
            bili,
            DeepLinkRequest {
                url: "https://www.bilibili.com/video/BV1xx411c7mD".into(),
                start_seconds: Some(125),
                auto_ghost: true,
                request_id: None,
            }
        );

        let yt = parse_deep_link(
            "ghosttv://open?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ%26list%3DPL123&t=42&ghost=TRUE&rid=req-abc_123",
        )
        .expect("valid youtube open alias");
        assert_eq!(
            yt,
            DeepLinkRequest {
                url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PL123".into(),
                start_seconds: Some(42),
                auto_ghost: true,
                request_id: Some("req-abc_123".into()),
            }
        );
    }

    #[test]
    fn clamps_start_seconds_and_handles_optional_flags() {
        let clamped = parse_deep_link(
            "ghosttv://play?url=https%3A%2F%2Fwww.twitch.tv%2Fshroud&t=999999&ghost=false",
        )
        .expect("clamped link");
        assert_eq!(clamped.start_seconds, Some(86_400));
        assert!(!clamped.auto_ghost);

        let zero = parse_deep_link("ghosttv://play?url=http%3A%2F%2Fexample.com%2Fvideo&t=0")
            .expect("zero seek");
        assert_eq!(zero.start_seconds, Some(0));
        assert!(!zero.auto_ghost);

        let neg = parse_deep_link("ghosttv://play?url=https%3A%2F%2Fexample.com%2Fv&t=-15")
            .expect("negative t ignored");
        assert_eq!(neg.start_seconds, None);
    }

    #[test]
    fn rejects_unsafe_and_malformed_deep_links() {
        assert_eq!(
            parse_deep_link("ghosttv://play?url=javascript%3Aalert(1)"),
            None
        );
        assert_eq!(
            parse_deep_link("ghosttv://play?url=file%3A%2F%2F%2FC%3A%2FWindows%2Fwin.ini"),
            None
        );
        assert_eq!(
            parse_deep_link("ghosttv://play?url=data%3Atext%2Fhtml%2C%3Cscript%3E%3C%2Fscript%3E"),
            None
        );
        assert_eq!(parse_deep_link("ghosttv://home"), None);
        assert_eq!(
            parse_deep_link("ghosttv://evil?url=https%3A%2F%2Fexample.com"),
            None
        );
        assert_eq!(parse_deep_link("ghosttv://play?url=https%3A%2F%2F"), None);
        assert_eq!(
            parse_deep_link("https://www.bilibili.com/video/BV1xx411c7mD"),
            None
        );
    }

    #[test]
    fn extracts_deep_link_from_process_args() {
        let args = vec![
            r"C:\Program Files\GhostTV\ghost-tv.exe",
            "--flag",
            "ghosttv://play?url=https%3A%2F%2Fb23.tv%2Fabcd123&t=18",
        ];
        let req = extract_deep_link_from_args(args).expect("extract from args");
        assert_eq!(req.url, "https://b23.tv/abcd123");
        assert_eq!(req.start_seconds, Some(18));
        assert!(!req.auto_ghost);
    }

    #[test]
    fn resolves_bilibili_share_text_and_urls_from_clipboard() {
        assert_eq!(
            resolve_clipboard_input("【黑神话悟空 实机演示】 https://b23.tv/abcd123"),
            Some("https://b23.tv/abcd123".into())
        );
        assert_eq!(
            resolve_clipboard_input("快来看这个视频：https://www.bilibili.com/video/BV1xx411c7mD?p=2（来自哔哩哔哩）"),
            Some("https://www.bilibili.com/video/BV1xx411c7mD?p=2".into())
        );
        assert_eq!(
            resolve_clipboard_input("Check (https://youtu.be/dQw4w9WgXcQ?t=42)!"),
            Some("https://youtu.be/dQw4w9WgXcQ?t=42".into())
        );
        assert_eq!(
            resolve_clipboard_input(
                "ghosttv://play?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ&ghost=1"
            ),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ".into())
        );
    }

    #[test]
    fn resolves_bilibili_bv_and_av_tokens_from_clipboard() {
        assert_eq!(
            resolve_clipboard_input("BV1xx411c7mD"),
            Some("https://www.bilibili.com/video/BV1xx411c7mD".into())
        );
        assert_eq!(
            resolve_clipboard_input("【推荐视频】BV1GJ411x7h7 必看！"),
            Some("https://www.bilibili.com/video/BV1GJ411x7h7".into())
        );
        assert_eq!(
            resolve_clipboard_input("av170001"),
            Some("https://www.bilibili.com/video/av170001".into())
        );
        assert_eq!(
            resolve_clipboard_input("老番回顾 AV170001 经典"),
            Some("https://www.bilibili.com/video/av170001".into())
        );
        // Should not match partial/overlong or embedded tokens inside words
        assert_eq!(resolve_clipboard_input("obvious wav12345 BV123"), None);
        assert_eq!(resolve_clipboard_input("BV1234567890123456789"), None);
    }

    #[test]
    fn rejects_unsafe_clipboard_schemes() {
        assert_eq!(resolve_clipboard_input("javascript:alert(1)"), None);
        assert_eq!(
            resolve_clipboard_input("javascript:alert('https://example.com')"),
            None
        );
        assert_eq!(
            resolve_clipboard_input("file:///C:/Users/gamer/BV1xx411c7mD.mp4"),
            None
        );
        assert_eq!(
            resolve_clipboard_input("data:text/html,https://example.com"),
            None
        );
        assert_eq!(
            resolve_clipboard_input("ftp://files.example.com/video.mp4"),
            None
        );
        assert_eq!(
            resolve_clipboard_input("ghosttv://play?url=javascript%3Aalert(1)"),
            None
        );
        assert_eq!(resolve_clipboard_input("   "), None);
    }

    #[test]
    fn filters_oauth_search_and_utility_pages_from_last_url_persistence() {
        assert!(should_persist_last_url("https://www.bilibili.com/video/BV1xx411c7mD"));
        assert!(should_persist_last_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
        assert!(should_persist_last_url("https://www.twitch.tv/shroud"));
        assert!(should_persist_last_url("https://example.com/custom-video"));

        for skip in [
            "ghosttv://home",
            "https://passport.bilibili.com/login",
            "https://accounts.google.com/o/oauth2/auth",
            "https://id.twitch.tv/oauth2/authorize",
            "https://search.bilibili.com/all?keyword=rust",
            "https://www.bilibili.com/account/history",
            "https://www.bilibili.com/correspond/1/token",
            "https://www.youtube.com/results?search_query=rust",
            "https://www.youtube.com/feed/subscriptions",
            "https://www.twitch.tv/settings",
            "https://www.twitch.tv/login",
        ] {
            assert!(!should_persist_last_url(skip), "should skip persisting: {skip}");
        }
    }
}
