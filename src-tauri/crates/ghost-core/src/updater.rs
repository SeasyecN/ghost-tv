//! Pure-Rust SemVer comparison, trusted release URL validation, and GitHub Releases API
//! JSON parsing for GhostTV's manual "Check for Updates" feature.
//!
//! Security guarantees:
//! - Strictly allowlists `https://github.com/SeasyecN/ghost-tv/releases/` for any release URL
//!   handed back to the UI or opened in the user's browser.
//! - Rejects draft releases and refuses to auto-download or execute any remote binary.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

pub const GITHUB_RELEASES_API_HOST: &str = "api.github.com";
pub const GITHUB_RELEASES_API_PATH: &str = "/repos/SeasyecN/ghost-tv/releases/latest";
pub const GITHUB_RELEASES_PREFIX: &str = "https://github.com/SeasyecN/ghost-tv/releases/";
pub const LATEST_RELEASE_PAGE_URL: &str = "https://github.com/SeasyecN/ghost-tv/releases/latest";
pub const MAX_RELEASE_RESPONSE_BYTES: usize = 256 * 1024;
const MAX_RELEASE_URL_LEN: usize = 256;
const MAX_HIGHLIGHT_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub prerelease: Option<String>,
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| compare_prerelease(self.prerelease.as_deref(), other.prerelease.as_deref()))
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(pa), Some(pb)) => {
            for (ia, ib) in pa.split('.').zip(pb.split('.')) {
                let ord = match (ia.parse::<u64>(), ib.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => na.cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => ia.cmp(ib),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            pa.split('.').count().cmp(&pb.split('.').count())
        }
    }
}

/// Parses a SemVer string such as `0.5.1`, `v0.6.0`, or `v0.6.0-rc.1`.
pub fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim();
    let without_v = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let without_build = without_v.split('+').next()?;
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => {
            if p.is_empty()
                || !p
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            {
                return None;
            }
            (c, Some(p.to_string()))
        }
        None => (without_build, None),
    };

    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }

    Some(SemVer {
        major,
        minor,
        patch,
        prerelease: pre,
    })
}

/// Returns `true` when both versions parse cleanly and `latest > current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

/// Strictly validates that `url` points to a GhostTV GitHub Releases page.
pub fn is_trusted_release_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.len() > MAX_RELEASE_URL_LEN || !trimmed.starts_with(GITHUB_RELEASES_PREFIX) {
        return false;
    }
    if trimmed
        .bytes()
        .any(|b| b <= 0x20 || b == 0x7F || matches!(b, b'"' | b'\'' | b'\\' | b'<' | b'>'))
    {
        return false;
    }
    let tail = &trimmed[GITHUB_RELEASES_PREFIX.len()..];
    if tail.is_empty() {
        return false;
    }
    let path_only = tail.split(['?', '#']).next().unwrap_or(tail);
    !path_only.split('/').any(|seg| matches!(seg, "." | ".."))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub published_at: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateParseError {
    InvalidJson,
    InvalidVersion,
    DraftRelease,
}

#[derive(Debug, Deserialize)]
struct GithubReleasePayload {
    tag_name: Option<String>,
    html_url: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
}

/// Parses a GitHub `releases/latest` JSON payload into a sanitized [`UpdateCheckInfo`].
pub fn parse_github_release_json(
    current_version: &str,
    raw_json: &str,
) -> Result<UpdateCheckInfo, UpdateParseError> {
    let payload: GithubReleasePayload =
        serde_json::from_str(raw_json).map_err(|_| UpdateParseError::InvalidJson)?;
    if payload.draft {
        return Err(UpdateParseError::DraftRelease);
    }
    let tag_raw = payload.tag_name.as_deref().unwrap_or_default().trim();
    let latest_parsed = parse_semver(tag_raw).ok_or(UpdateParseError::InvalidVersion)?;
    let latest_version = format_semver(&latest_parsed);
    let current_norm = parse_semver(current_version)
        .map(|v| format_semver(&v))
        .unwrap_or_else(|| current_version.trim().to_string());

    let has_update = !payload.prerelease && is_newer_version(&current_norm, &latest_version);
    let release_url = payload
        .html_url
        .as_deref()
        .map(str::trim)
        .filter(|u| is_trusted_release_url(u))
        .unwrap_or(LATEST_RELEASE_PAGE_URL)
        .to_string();

    let published_at = payload
        .published_at
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 32)
        .map(ToString::to_string);

    let notes = payload
        .body
        .as_deref()
        .map(|b| extract_release_highlights(b, 4))
        .unwrap_or_default();

    Ok(UpdateCheckInfo {
        current_version: current_norm,
        latest_version,
        has_update,
        release_url,
        published_at,
        notes,
    })
}

fn format_semver(v: &SemVer) -> String {
    match &v.prerelease {
        Some(pre) => format!("{}.{}.{}-{pre}", v.major, v.minor, v.patch),
        None => format!("{}.{}.{}", v.major, v.minor, v.patch),
    }
}

/// Extracts concise plain-text bullet highlights from release Markdown notes.
pub fn extract_release_highlights(body: &str, max_items: usize) -> Vec<String> {
    if max_items == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        else {
            continue;
        };
        let cleaned = clean_markdown_inline(rest);
        if cleaned.is_empty() {
            continue;
        }
        out.push(truncate_chars(&cleaned, MAX_HIGHLIGHT_CHARS));
        if out.len() >= max_items {
            break;
        }
    }
    out
}

fn clean_markdown_inline(input: &str) -> String {
    // Strip markdown links `[text](url)` -> `text` and remove emphasis/code markers.
    let mut result = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']') {
                let bracket_idx = i + 1 + close_bracket;
                if chars.get(bracket_idx + 1) == Some(&'(') {
                    if let Some(close_paren) =
                        chars[bracket_idx + 2..].iter().position(|&c| c == ')')
                    {
                        for &ch in &chars[i + 1..bracket_idx] {
                            result.push(ch);
                        }
                        i = bracket_idx + 2 + close_paren + 1;
                        continue;
                    }
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }

    result
        .replace("**", "")
        .replace("__", "")
        .replace('`', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut iter = input.chars();
    let prefix: String = iter.by_ref().take(max_chars).collect();
    if iter.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_semver_versions_correctly() {
        assert!(is_newer_version("0.5.1", "0.6.0"));
        assert!(is_newer_version("v0.5.1", "v0.5.2"));
        assert!(is_newer_version("0.5.9", "0.5.10"));
        assert!(is_newer_version("0.6.0-rc.1", "0.6.0"));
        assert!(is_newer_version("0.6.0-rc.2", "0.6.0-rc.10"));
        assert!(!is_newer_version("0.6.0", "0.6.0"));
        assert!(!is_newer_version("0.6.0", "0.5.9"));
        assert!(!is_newer_version("0.6.0", "0.6.0-rc.1"));
        assert!(!is_newer_version("invalid", "0.6.0"));
        assert_eq!(parse_semver("1.2"), None);
        assert_eq!(parse_semver("1.2.3-"), None);
    }

    #[test]
    fn allowlists_only_official_ghost_tv_release_urls() {
        assert!(is_trusted_release_url(
            "https://github.com/SeasyecN/ghost-tv/releases/tag/v0.6.0"
        ));
        assert!(is_trusted_release_url(
            "https://github.com/SeasyecN/ghost-tv/releases/latest"
        ));

        for bad in [
            "http://github.com/SeasyecN/ghost-tv/releases/tag/v0.6.0",
            "https://github.com/SeasyecN/ghost-tv/releases/",
            "https://github.com/SeasyecN/ghost-tv/releases/../issues",
            "https://github.com/evil/ghost-tv/releases/tag/v0.6.0",
            "javascript:alert(1)",
            "file:///C:/Windows/calc.exe",
            "https://github.com/SeasyecN/ghost-tv/releases/tag/v0.6.0 \"calc\"",
        ] {
            assert!(!is_trusted_release_url(bad), "expected reject: {bad}");
        }
    }

    #[test]
    fn parses_github_release_payload_and_sanitizes_untrusted_urls() {
        let json = r####"{
            "tag_name": "v0.6.0",
            "html_url": "https://github.com/SeasyecN/ghost-tv/releases/tag/v0.6.0",
            "published_at": "2026-12-30T08:00:00Z",
            "draft": false,
            "prerelease": false,
            "body": "### Highlights\n- **音量与倍速**：支持 [热键](https://example.com) 调节 `±10%`\n- **16:9 尺寸预设**：四档智能靠边缩放\n"
        }"####;

        let info = parse_github_release_json("0.5.1", json).expect("parse release");
        assert_eq!(info.current_version, "0.5.1");
        assert_eq!(info.latest_version, "0.6.0");
        assert!(info.has_update);
        assert_eq!(
            info.release_url,
            "https://github.com/SeasyecN/ghost-tv/releases/tag/v0.6.0"
        );
        assert_eq!(info.published_at.as_deref(), Some("2026-12-30T08:00:00Z"));
        assert_eq!(
            info.notes,
            vec![
                "音量与倍速：支持 热键 调节 ±10%",
                "16:9 尺寸预设：四档智能靠边缩放"
            ]
        );

        let untrusted_url_json = r#"{
            "tag_name": "v0.6.0",
            "html_url": "https://evil.example.com/phish",
            "draft": false,
            "prerelease": false
        }"#;
        let sanitized = parse_github_release_json("0.6.0", untrusted_url_json).expect("parse");
        assert!(!sanitized.has_update);
        assert_eq!(sanitized.release_url, LATEST_RELEASE_PAGE_URL);

        let draft_json = r#"{"tag_name": "v0.7.0", "draft": true}"#;
        assert_eq!(
            parse_github_release_json("0.6.0", draft_json),
            Err(UpdateParseError::DraftRelease)
        );
    }
}
