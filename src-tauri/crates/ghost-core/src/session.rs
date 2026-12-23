//! Pure domain validation for browser companion session handoff & whitelisted cookies.
//!
//! Security guarantees:
//! - Strictly whitelists only `.bilibili.com`, `.youtube.com`, and `.twitch.tv` (matching
//!   the target video URL's site domain). Generic `.google.com` and arbitrary domains are rejected.
//! - Validates cookie `name`, `value`, `domain`, `path`, `sameSite`, and `expirationDate`.
//! - Never prints or exposes raw cookie `value` in `Debug` or error messages.

use crate::deeplink::{normalize_http_url, MAX_START_SECONDS};
use serde::Deserialize;
use std::fmt;

pub const DEFAULT_HANDOFF_PORT: u16 = 17892;
pub const MAX_COOKIES_PER_HANDOFF: usize = 128;
pub const MAX_COOKIE_NAME_LEN: usize = 256;
pub const MAX_COOKIE_VALUE_LEN: usize = 16_384;
pub const MAX_COOKIE_DOMAIN_LEN: usize = 253;
pub const MAX_COOKIE_PATH_LEN: usize = 1_024;
/// 2100-01-01T00:00:00Z in Unix seconds.
pub const MAX_COOKIE_EXPIRES_UNIX: f64 = 4_102_444_800.0;

const WHITELISTED_COOKIE_DOMAINS: &[&str] = &[".bilibili.com", ".youtube.com", ".twitch.tv"];

fn default_cookie_path() -> String {
    "/".to_string()
}

fn default_same_site() -> String {
    "unspecified".to_string()
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    #[serde(default = "default_cookie_path")]
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub http_only: bool,
    #[serde(default = "default_same_site")]
    pub same_site: String,
    #[serde(default, alias = "expires")]
    pub expiration_date: Option<f64>,
}

impl fmt::Debug for RawCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawCookie")
            .field("name", &self.name)
            .field("value", &"[REDACTED]")
            .field("domain", &self.domain)
            .field("path", &self.path)
            .field("secure", &self.secure)
            .field("http_only", &self.http_only)
            .field("same_site", &self.same_site)
            .field("expiration_date", &self.expiration_date)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieSameSite {
    Unspecified,
    None,
    Lax,
    Strict,
}

#[derive(Clone, PartialEq)]
pub struct ValidatedCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: CookieSameSite,
    pub expiration_date: Option<f64>,
}

impl fmt::Debug for ValidatedCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValidatedCookie")
            .field("name", &self.name)
            .field("value", &"[REDACTED]")
            .field("domain", &self.domain)
            .field("path", &self.path)
            .field("secure", &self.secure)
            .field("http_only", &self.http_only)
            .field("same_site", &self.same_site)
            .field("expiration_date", &self.expiration_date)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieValidationError {
    DomainNotAllowed,
    InvalidName,
    InvalidValue,
    InvalidPath,
    InvalidSameSite,
    InsecureSameSiteNone,
    InvalidExpiration,
    Expired,
}

impl fmt::Display for CookieValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::DomainNotAllowed => "cookie domain is not allowed for this target site",
            Self::InvalidName => "cookie name is invalid",
            Self::InvalidValue => "cookie value is invalid",
            Self::InvalidPath => "cookie path is invalid",
            Self::InvalidSameSite => "cookie sameSite attribute is invalid",
            Self::InsecureSameSiteNone => "SameSite=None cookie must set Secure",
            Self::InvalidExpiration => "cookie expiration is invalid",
            Self::Expired => "cookie is already expired",
        };
        f.write_str(msg)
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandoffPayload {
    pub url: String,
    #[serde(default)]
    pub t: Option<f64>,
    #[serde(default)]
    pub ghost: bool,
    #[serde(default)]
    pub cookies: Vec<RawCookie>,
}

impl fmt::Debug for HandoffPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HandoffPayload")
            .field("url", &self.url)
            .field("t", &self.t)
            .field("ghost", &self.ghost)
            .field("cookie_count", &self.cookies.len())
            .finish()
    }
}

#[derive(Clone, PartialEq)]
pub struct ValidatedHandoff {
    pub url: String,
    pub start_seconds: Option<u32>,
    pub auto_ghost: bool,
    pub cookies: Vec<ValidatedCookie>,
    pub cookies_rejected: usize,
}

impl fmt::Debug for ValidatedHandoff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValidatedHandoff")
            .field("url", &self.url)
            .field("start_seconds", &self.start_seconds)
            .field("auto_ghost", &self.auto_ghost)
            .field("cookie_count", &self.cookies.len())
            .field("cookies_rejected", &self.cookies_rejected)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoffValidationError {
    InvalidUrl,
    TooManyCookies,
}

impl fmt::Display for HandoffValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidUrl => "invalid target URL",
            Self::TooManyCookies => "too many cookies in handoff request",
        };
        f.write_str(msg)
    }
}

/// Checks that an HTTP `Origin` header belongs to a browser extension (`chrome-extension://`
/// or `extension://`) with a valid non-empty extension ID and no path/query/userinfo.
pub fn is_allowed_extension_origin(origin: &str) -> bool {
    let trimmed = origin.trim();
    let rest = if let Some(r) = strip_prefix_ci(trimmed, "chrome-extension://") {
        r
    } else if let Some(r) = strip_prefix_ci(trimmed, "extension://") {
        r
    } else {
        return false;
    };

    !rest.is_empty()
        && rest.len() <= 128
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Returns the whitelisted cookie root domain (`.bilibili.com`, `.youtube.com`, or `.twitch.tv`)
/// if and only if `url` is a valid HTTP/HTTPS URL whose host belongs to that site.
pub fn allowed_site_domain_for_url(url: &str) -> Option<&'static str> {
    let normalized = normalize_http_url(url)?;
    let host = extract_host_lowercase(&normalized)?;
    WHITELISTED_COOKIE_DOMAINS
        .iter()
        .copied()
        .find(|&root| {
            let bare = &root[1..];
            host == bare || host.ends_with(root)
        })
}

/// Validates a single browser cookie against the target site's whitelisted cookie domain.
///
/// Pass `now_unix: Some(secs)` to also reject already-expired cookies.
pub fn validate_cookie(
    raw: &RawCookie,
    allowed_site_domain: &str,
    now_unix: Option<f64>,
) -> Result<ValidatedCookie, CookieValidationError> {
    let normalized_root = normalize_allowed_root(allowed_site_domain)
        .ok_or(CookieValidationError::DomainNotAllowed)?;

    let domain = validate_cookie_domain(&raw.domain, normalized_root)
        .ok_or(CookieValidationError::DomainNotAllowed)?;

    if !is_valid_cookie_name(&raw.name) {
        return Err(CookieValidationError::InvalidName);
    }

    if !is_valid_cookie_value(&raw.value) {
        return Err(CookieValidationError::InvalidValue);
    }

    if !is_valid_cookie_path(&raw.path) {
        return Err(CookieValidationError::InvalidPath);
    }

    let same_site = parse_same_site(&raw.same_site)
        .ok_or(CookieValidationError::InvalidSameSite)?;

    if same_site == CookieSameSite::None && !raw.secure {
        return Err(CookieValidationError::InsecureSameSiteNone);
    }

    let expiration_date = match raw.expiration_date {
        None => None,
        Some(exp) => {
            if !exp.is_finite() || exp <= 0.0 || exp > MAX_COOKIE_EXPIRES_UNIX {
                return Err(CookieValidationError::InvalidExpiration);
            }
            if let Some(now) = now_unix {
                if exp <= now {
                    return Err(CookieValidationError::Expired);
                }
            }
            Some(exp)
        }
    };

    Ok(ValidatedCookie {
        name: raw.name.clone(),
        value: raw.value.clone(),
        domain,
        path: raw.path.clone(),
        secure: raw.secure,
        http_only: raw.http_only,
        same_site,
        expiration_date,
    })
}

/// Validates a full `/handoff` payload:
/// - `url` must be valid `http://` or `https://`.
/// - `t` is floored and clamped to `0..=MAX_START_SECONDS`.
/// - `cookies` count is capped at `MAX_COOKIES_PER_HANDOFF`.
/// - Any cookie targeting a non-whitelisted URL, wrong domain (e.g. `.google.com`), or invalid
///   attribute is strictly rejected and counted in `cookies_rejected` without storing its value.
pub fn validate_handoff_request(
    payload: &HandoffPayload,
    now_unix: Option<f64>,
) -> Result<ValidatedHandoff, HandoffValidationError> {
    let url = normalize_http_url(&payload.url).ok_or(HandoffValidationError::InvalidUrl)?;

    if payload.cookies.len() > MAX_COOKIES_PER_HANDOFF {
        return Err(HandoffValidationError::TooManyCookies);
    }

    let start_seconds = payload.t.and_then(|raw| {
        if !raw.is_finite() || raw < 0.0 {
            return None;
        }
        Some(raw.floor().min(f64::from(MAX_START_SECONDS)) as u32)
    });

    let allowed_site = allowed_site_domain_for_url(&url);
    let mut cookies = Vec::with_capacity(payload.cookies.len());
    let mut cookies_rejected = 0usize;

    match allowed_site {
        Some(site_domain) => {
            for raw in &payload.cookies {
                match validate_cookie(raw, site_domain, now_unix) {
                    Ok(valid) => cookies.push(valid),
                    Err(_) => cookies_rejected += 1,
                }
            }
        }
        None => {
            cookies_rejected = payload.cookies.len();
        }
    }

    Ok(ValidatedHandoff {
        url,
        start_seconds,
        auto_ghost: payload.ghost,
        cookies,
        cookies_rejected,
    })
}

fn strip_prefix_ci<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let head = input.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        Some(&input[prefix.len()..])
    } else {
        None
    }
}

fn extract_host_lowercase(normalized_http_url: &str) -> Option<String> {
    let rest = if let Some(r) = strip_prefix_ci(normalized_http_url, "https://") {
        r
    } else {
        strip_prefix_ci(normalized_http_url, "http://")?
    };

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.contains('@') {
        return None;
    }
    let host_port = authority;
    if host_port.starts_with('[') {
        return None;
    }
    let host = match host_port.rsplit_once(':') {
        Some((h, port)) => {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            h
        }
        None => host_port,
    };

    let lower = host.to_ascii_lowercase();
    if !is_valid_hostname(&lower) {
        return None;
    }
    Some(lower)
}

fn normalize_allowed_root(domain: &str) -> Option<&'static str> {
    let lower = domain.trim().to_ascii_lowercase();
    WHITELISTED_COOKIE_DOMAINS
        .iter()
        .copied()
        .find(|&root| lower == root || lower == root[1..])
}

fn validate_cookie_domain(raw_domain: &str, allowed_root: &str) -> Option<String> {
    let trimmed = raw_domain.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_COOKIE_DOMAIN_LEN {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("..") || lower.ends_with('.') {
        return None;
    }
    let bare = lower.strip_prefix('.').unwrap_or(&lower);
    if !is_valid_hostname(bare) {
        return None;
    }
    let allowed_bare = &allowed_root[1..];
    if bare == allowed_bare || bare.ends_with(allowed_root) {
        Some(lower)
    } else {
        None
    }
}

fn is_valid_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > MAX_COOKIE_DOMAIN_LEN {
        return false;
    }
    for label in host.split('.') {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return false;
        }
    }
    true
}

fn is_valid_cookie_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_COOKIE_NAME_LEN
        && name.bytes().all(is_rfc6265_token_char)
}

fn is_rfc6265_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn is_valid_cookie_value(value: &str) -> bool {
    value.len() <= MAX_COOKIE_VALUE_LEN
        && !value
            .bytes()
            .any(|b| b < 0x20 || b == 0x7F || b == b';')
}

fn is_valid_cookie_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= MAX_COOKIE_PATH_LEN
        && path.starts_with('/')
        && !path
            .bytes()
            .any(|b| b <= 0x20 || b == 0x7F || b == b';')
}

fn parse_same_site(raw: &str) -> Option<CookieSameSite> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "unspecified" => Some(CookieSameSite::Unspecified),
        "no_restriction" | "none" => Some(CookieSameSite::None),
        "lax" => Some(CookieSameSite::Lax),
        "strict" => Some(CookieSameSite::Strict),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cookie(name: &str, value: &str, domain: &str) -> RawCookie {
        RawCookie {
            name: name.into(),
            value: value.into(),
            domain: domain.into(),
            path: "/".into(),
            secure: true,
            http_only: true,
            same_site: "lax".into(),
            expiration_date: Some(1_900_000_000.0),
        }
    }

    #[test]
    fn matches_whitelisted_video_site_domains_only() {
        assert_eq!(
            allowed_site_domain_for_url("https://www.bilibili.com/video/BV1xx411c7mD"),
            Some(".bilibili.com")
        );
        assert_eq!(
            allowed_site_domain_for_url("https://live.bilibili.com/12345"),
            Some(".bilibili.com")
        );
        assert_eq!(
            allowed_site_domain_for_url("https://youtube.com/watch?v=abc"),
            Some(".youtube.com")
        );
        assert_eq!(
            allowed_site_domain_for_url("https://m.youtube.com/watch?v=abc"),
            Some(".youtube.com")
        );
        assert_eq!(
            allowed_site_domain_for_url("https://www.twitch.tv/shroud"),
            Some(".twitch.tv")
        );

        // Must reject unrelated, lookalike, or userinfo-spoofed URLs
        assert_eq!(
            allowed_site_domain_for_url("https://accounts.google.com/"),
            None
        );
        assert_eq!(allowed_site_domain_for_url("https://evilbilibili.com/"), None);
        assert_eq!(
            allowed_site_domain_for_url("https://bilibili.com.evil.com/video/BV1"),
            None
        );
        assert_eq!(
            allowed_site_domain_for_url("https://bilibili.com@evil.com/video/BV1"),
            None
        );
        assert_eq!(allowed_site_domain_for_url("https://example.com/v"), None);
        assert_eq!(
            allowed_site_domain_for_url("javascript:alert(1)"),
            None
        );
    }

    #[test]
    fn validates_extension_origin_strictly() {
        assert!(is_allowed_extension_origin(
            "chrome-extension://abcdefghijklmnopabcdefghijklmnop"
        ));
        assert!(is_allowed_extension_origin("extension://ghost-tv_helper-1"));

        assert!(!is_allowed_extension_origin("https://www.bilibili.com"));
        assert!(!is_allowed_extension_origin("http://127.0.0.1:17892"));
        assert!(!is_allowed_extension_origin("null"));
        assert!(!is_allowed_extension_origin(""));
        assert!(!is_allowed_extension_origin("chrome-extension://"));
        assert!(!is_allowed_extension_origin("chrome-extension://abc/evil"));
        assert!(!is_allowed_extension_origin("chrome-extension://evil.com"));
    }

    #[test]
    fn rejects_google_and_cross_site_and_lookalike_cookie_domains() {
        assert!(validate_cookie(
            &sample_cookie("SESSDATA", "secret", ".bilibili.com"),
            ".bilibili.com",
            Some(1_700_000_000.0)
        )
        .is_ok());
        assert!(validate_cookie(
            &sample_cookie("bili_jct", "secret", "www.bilibili.com"),
            ".bilibili.com",
            Some(1_700_000_000.0)
        )
        .is_ok());

        for bad_domain in [
            ".google.com",
            "google.com",
            "accounts.google.com",
            ".youtube.com",
            ".twitch.tv",
            "evilbilibili.com",
            "not-bilibili.com",
            "..bilibili.com",
            ".bilibili.com.",
            "bilibili.com.evil.com",
            "api..bilibili.com",
        ] {
            let err = validate_cookie(
                &sample_cookie("SID", "secret", bad_domain),
                ".bilibili.com",
                Some(1_700_000_000.0),
            )
            .expect_err("must reject disallowed domain");
            assert_eq!(err, CookieValidationError::DomainNotAllowed);
        }
    }

    #[test]
    fn validates_cookie_name_value_path_same_site_and_expiration() {
        let bad_name = sample_cookie("bad;name", "v", ".youtube.com");
        assert_eq!(
            validate_cookie(&bad_name, ".youtube.com", None),
            Err(CookieValidationError::InvalidName)
        );

        let bad_value = sample_cookie("SID", "abc;def", ".youtube.com");
        assert_eq!(
            validate_cookie(&bad_value, ".youtube.com", None),
            Err(CookieValidationError::InvalidValue)
        );

        let mut bad_path = sample_cookie("SID", "v", ".youtube.com");
        bad_path.path = "no-leading-slash".into();
        assert_eq!(
            validate_cookie(&bad_path, ".youtube.com", None),
            Err(CookieValidationError::InvalidPath)
        );

        let mut bad_ss = sample_cookie("SID", "v", ".youtube.com");
        bad_ss.same_site = "wildcard".into();
        assert_eq!(
            validate_cookie(&bad_ss, ".youtube.com", None),
            Err(CookieValidationError::InvalidSameSite)
        );

        let mut insecure_none = sample_cookie("SID", "v", ".youtube.com");
        insecure_none.same_site = "no_restriction".into();
        insecure_none.secure = false;
        assert_eq!(
            validate_cookie(&insecure_none, ".youtube.com", None),
            Err(CookieValidationError::InsecureSameSiteNone)
        );

        let mut secure_none = insecure_none;
        secure_none.secure = true;
        let ok = validate_cookie(&secure_none, ".youtube.com", None).expect("valid SameSite=None");
        assert_eq!(ok.same_site, CookieSameSite::None);

        let mut nan_exp = sample_cookie("SID", "v", ".youtube.com");
        nan_exp.expiration_date = Some(f64::NAN);
        assert_eq!(
            validate_cookie(&nan_exp, ".youtube.com", None),
            Err(CookieValidationError::InvalidExpiration)
        );

        let mut far_exp = sample_cookie("SID", "v", ".youtube.com");
        far_exp.expiration_date = Some(9_999_999_999.0);
        assert_eq!(
            validate_cookie(&far_exp, ".youtube.com", None),
            Err(CookieValidationError::InvalidExpiration)
        );

        let mut expired = sample_cookie("SID", "v", ".youtube.com");
        expired.expiration_date = Some(1_600_000_000.0);
        assert_eq!(
            validate_cookie(&expired, ".youtube.com", Some(1_700_000_000.0)),
            Err(CookieValidationError::Expired)
        );
    }

    #[test]
    fn redacts_cookie_values_in_debug_and_errors() {
        let secret = "SUPER_SECRET_SESSDATA_VALUE_987654321";
        let raw = sample_cookie("SESSDATA", secret, ".bilibili.com");
        let raw_dbg = format!("{raw:?}");
        assert!(!raw_dbg.contains(secret));
        assert!(raw_dbg.contains("[REDACTED]"));

        let valid = validate_cookie(&raw, ".bilibili.com", Some(1_700_000_000.0))
            .expect("valid cookie");
        let valid_dbg = format!("{valid:?}");
        assert!(!valid_dbg.contains(secret));
        assert!(valid_dbg.contains("[REDACTED]"));

        let payload = HandoffPayload {
            url: "https://www.bilibili.com/video/BV1xx411c7mD".into(),
            t: Some(42.9),
            ghost: true,
            cookies: vec![
                raw,
                sample_cookie("SID", secret, ".google.com"),
            ],
        };
        assert!(!format!("{payload:?}").contains(secret));

        let validated = validate_handoff_request(&payload, Some(1_700_000_000.0))
            .expect("valid handoff");
        assert!(!format!("{validated:?}").contains(secret));
        assert_eq!(validated.start_seconds, Some(42));
        assert!(validated.auto_ghost);
        assert_eq!(validated.cookies.len(), 1);
        assert_eq!(validated.cookies[0].domain, ".bilibili.com");
        assert_eq!(validated.cookies_rejected, 1);

        let err = validate_cookie(
            &sample_cookie("SID", secret, ".google.com"),
            ".bilibili.com",
            None,
        )
        .expect_err("must reject");
        assert!(!format!("{err:?}").contains(secret));
        assert!(!err.to_string().contains(secret));
    }

    #[test]
    fn validates_handoff_clamps_time_drops_non_site_cookies_and_caps_count() {
        let non_site = HandoffPayload {
            url: "https://example.com/watch?v=1".into(),
            t: Some(999_999.0),
            ghost: false,
            cookies: vec![sample_cookie("SID", "secret", ".google.com")],
        };
        let result = validate_handoff_request(&non_site, None).expect("url allowed, cookies dropped");
        assert_eq!(result.start_seconds, Some(MAX_START_SECONDS));
        assert!(result.cookies.is_empty());
        assert_eq!(result.cookies_rejected, 1);

        let bad_url = HandoffPayload {
            url: "javascript:alert(1)".into(),
            t: None,
            ghost: false,
            cookies: vec![],
        };
        assert_eq!(
            validate_handoff_request(&bad_url, None),
            Err(HandoffValidationError::InvalidUrl)
        );

        let too_many = HandoffPayload {
            url: "https://www.twitch.tv/shroud".into(),
            t: Some(-5.0),
            ghost: true,
            cookies: (0..=MAX_COOKIES_PER_HANDOFF)
                .map(|i| sample_cookie(&format!("c{i}"), "v", ".twitch.tv"))
                .collect(),
        };
        assert_eq!(
            validate_handoff_request(&too_many, None),
            Err(HandoffValidationError::TooManyCookies)
        );

        let neg_time = HandoffPayload {
            url: "https://www.twitch.tv/shroud".into(),
            t: Some(-5.0),
            ghost: true,
            cookies: vec![],
        };
        assert_eq!(
            validate_handoff_request(&neg_time, None)
                .expect("negative t becomes None")
                .start_seconds,
            None
        );
    }
}
