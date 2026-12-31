//! Pure-Rust domain logic for watch history and pinned quick favorites.

use crate::deeplink::{normalize_http_url, should_persist_last_url};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_HISTORY_ITEMS: usize = 30;
pub const MAX_FAVORITE_ITEMS: usize = 40;
pub const MAX_TITLE_LEN: usize = 160;

const KNOWN_TITLE_SUFFIXES: &[&str] = &[
    " _哔哩哔哩_bilibili",
    "_哔哩哔哩_bilibili",
    " - 哔哩哔哩",
    "-bilibili",
    " - YouTube",
    " - Twitch",
];

const VOLATILE_QUERY_PARAMS: &[&str] = &[
    "t",
    "time_continue",
    "start",
    "spm_id_from",
    "vd_source",
    "trackid",
    "share_source",
    "share_medium",
    "share_plat",
    "share_session_id",
    "share_tag",
    "bbid",
    "ts",
    "feature",
    "pp",
    "si",
];

fn strip_volatile_query_params(url_without_frag: &str) -> String {
    let Some((base, query)) = url_without_frag.split_once('?') else {
        return url_without_frag.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            if pair.is_empty() {
                return false;
            }
            let key = pair.split_once('=').map(|(k, _)| k).unwrap_or(pair);
            !VOLATILE_QUERY_PARAMS.contains(&key)
        })
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    pub url: String,
    pub title: String,
    pub updated_at: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub custom_title: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameFavoriteError {
    EmptyTitle,
    NotFound,
}

/// Validates and normalizes a URL for history/favorites storage (strips `#fragment` and
/// volatile tracking query parameters such as `trackid`, `vd_source`, `spm_id_from`, and `t`).
pub fn normalize_library_url(raw: &str) -> Option<String> {
    let normalized = normalize_http_url(raw)?;
    let without_frag = normalized.split('#').next().unwrap_or(&normalized);
    if !should_persist_last_url(without_frag) {
        return None;
    }
    Some(strip_volatile_query_params(without_frag))
}

/// Cleans a document title by stripping control characters, collapsing whitespace,
/// removing known site suffixes, and truncating safely on UTF-8 char boundaries.
pub fn clean_page_title(raw: &str) -> String {
    let mut collapsed = String::with_capacity(raw.len());
    let mut prev_ws = true;
    for ch in raw.chars() {
        if ch.is_control() || ch.is_whitespace() {
            if !prev_ws {
                collapsed.push(' ');
                prev_ws = true;
            }
        } else {
            collapsed.push(ch);
            prev_ws = false;
        }
    }
    let mut title = collapsed.trim().to_string();

    for suffix in KNOWN_TITLE_SUFFIXES {
        if let Some(stripped) = title.strip_suffix(suffix) {
            let trimmed = stripped.trim();
            if !trimmed.is_empty() {
                title = trimmed.to_string();
                break;
            }
        }
    }

    if title.chars().count() > MAX_TITLE_LEN {
        title = title.chars().take(MAX_TITLE_LEN).collect();
        title = title.trim_end().to_string();
    }
    title
}

/// Builds a compact readable label from a URL when no document title is available yet.
pub fn fallback_title_for_url(normalized_url: &str) -> String {
    let without_scheme = normalized_url
        .strip_prefix("https://")
        .or_else(|| normalized_url.strip_prefix("http://"))
        .unwrap_or(normalized_url);
    let compact = without_scheme
        .strip_prefix("www.")
        .unwrap_or(without_scheme);
    let cleaned = clean_page_title(compact);
    if cleaned.is_empty() {
        normalized_url.to_string()
    } else {
        cleaned
    }
}

fn is_fallback_like(title: &str, normalized_url: &str) -> bool {
    let trimmed = title.trim();
    trimmed.is_empty()
        || trimmed == normalized_url
        || trimmed == fallback_title_for_url(normalized_url)
}

fn lookup_key(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_frag = trimmed.split('#').next().unwrap_or(trimmed);
    strip_volatile_query_params(without_frag)
}

/// Sanitizes persisted library lists (filters invalid URLs, deduplicates, cleans titles, caps length).
pub fn sanitize_library(items: Vec<LibraryItem>, max_len: usize) -> Vec<LibraryItem> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len().min(max_len));

    for item in items {
        let Some(url) = normalize_library_url(&item.url) else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let cleaned = clean_page_title(&item.title);
        let title = if cleaned.is_empty() {
            fallback_title_for_url(&url)
        } else {
            cleaned
        };
        out.push(LibraryItem {
            url,
            title,
            updated_at: item.updated_at,
            custom_title: item.custom_title,
        });
        if out.len() >= max_len {
            break;
        }
    }
    out
}

/// Inserts or moves a URL to the front of `history`. Returns `true` when state changed.
pub fn record_history(
    history: &mut Vec<LibraryItem>,
    raw_url: &str,
    raw_title: Option<&str>,
    now_unix: u64,
) -> bool {
    let Some(url) = normalize_library_url(raw_url) else {
        return false;
    };
    let incoming_clean = raw_title.map(clean_page_title).unwrap_or_default();
    let incoming_is_meaningful =
        !incoming_clean.is_empty() && !is_fallback_like(&incoming_clean, &url);

    if let Some(pos) = history.iter().position(|item| item.url == url) {
        let existing_title = history[pos].title.clone();
        let next_title = if incoming_is_meaningful {
            incoming_clean
        } else if !existing_title.is_empty() {
            existing_title.clone()
        } else {
            fallback_title_for_url(&url)
        };
        if pos == 0 && existing_title == next_title {
            return false;
        }
        let mut entry = history.remove(pos);
        entry.title = next_title;
        entry.updated_at = now_unix;
        history.insert(0, entry);
        history.truncate(MAX_HISTORY_ITEMS);
        return true;
    }

    let title = if incoming_is_meaningful {
        incoming_clean
    } else {
        fallback_title_for_url(&url)
    };
    history.insert(
        0,
        LibraryItem {
            url,
            title,
            updated_at: now_unix,
            custom_title: false,
        },
    );
    history.truncate(MAX_HISTORY_ITEMS);
    true
}

/// Updates the title of an existing history and/or favorite item when a real document title arrives.
pub fn update_item_title(
    history: &mut [LibraryItem],
    favorites: &mut [LibraryItem],
    raw_url: &str,
    raw_title: &str,
) -> bool {
    let Some(url) = normalize_library_url(raw_url) else {
        return false;
    };
    let cleaned = clean_page_title(raw_title);
    if cleaned.is_empty() || is_fallback_like(&cleaned, &url) {
        return false;
    }

    let mut changed = false;
    for item in history.iter_mut() {
        if item.url == url && item.title != cleaned {
            item.title = cleaned.clone();
            changed = true;
        }
    }
    for item in favorites.iter_mut() {
        if !item.custom_title && item.url == url && item.title != cleaned {
            item.title = cleaned.clone();
            changed = true;
        }
    }
    changed
}

/// Toggles a URL in `favorites`. Returns `Ok(true)` if added, `Ok(false)` if removed.
pub fn toggle_favorite(
    favorites: &mut Vec<LibraryItem>,
    raw_url: &str,
    raw_title: Option<&str>,
    fallback_history: &[LibraryItem],
    now_unix: u64,
) -> Result<bool, &'static str> {
    let key = lookup_key(raw_url);
    if let Some(pos) = favorites
        .iter()
        .position(|item| lookup_key(&item.url) == key)
    {
        favorites.remove(pos);
        return Ok(false);
    }

    let url = normalize_library_url(raw_url).ok_or("当前页面不支持加入收藏。")?;
    if let Some(pos) = favorites.iter().position(|item| item.url == url) {
        favorites.remove(pos);
        return Ok(false);
    }

    let explicit = raw_title.map(clean_page_title).unwrap_or_default();
    let title = if !explicit.is_empty() && !is_fallback_like(&explicit, &url) {
        explicit
    } else if let Some(hist) = fallback_history.iter().find(|h| h.url == url) {
        if !hist.title.is_empty() {
            hist.title.clone()
        } else {
            fallback_title_for_url(&url)
        }
    } else {
        fallback_title_for_url(&url)
    };

    favorites.insert(
        0,
        LibraryItem {
            url,
            title,
            updated_at: now_unix,
            custom_title: false,
        },
    );
    favorites.truncate(MAX_FAVORITE_ITEMS);
    Ok(true)
}

/// Moves an existing favorite to the front (pinned top). Returns `true` when position changed.
pub fn pin_favorite(favorites: &mut Vec<LibraryItem>, raw_url: &str) -> bool {
    let key = lookup_key(raw_url);
    let Some(pos) = favorites
        .iter()
        .position(|item| lookup_key(&item.url) == key)
    else {
        return false;
    };
    if pos == 0 {
        return false;
    }
    let item = favorites.remove(pos);
    favorites.insert(0, item);
    true
}

/// Renames an existing favorite and marks `custom_title = true` so subsequent
/// `DocumentTitleChanged` updates never overwrite the user's label.
pub fn rename_favorite(
    favorites: &mut [LibraryItem],
    raw_url: &str,
    raw_title: &str,
) -> Result<bool, RenameFavoriteError> {
    let cleaned = clean_page_title(raw_title);
    if cleaned.is_empty() {
        return Err(RenameFavoriteError::EmptyTitle);
    }
    let key = lookup_key(raw_url);
    let Some(item) = favorites
        .iter_mut()
        .find(|entry| lookup_key(&entry.url) == key)
    else {
        return Err(RenameFavoriteError::NotFound);
    };
    if item.title == cleaned && item.custom_title {
        return Ok(false);
    }
    item.title = cleaned;
    item.custom_title = true;
    Ok(true)
}

pub fn remove_history_item(history: &mut Vec<LibraryItem>, raw_url: &str) -> bool {
    let key = lookup_key(raw_url);
    let before = history.len();
    history.retain(|item| lookup_key(&item.url) != key);
    history.len() != before
}

pub fn remove_favorite_item(favorites: &mut Vec<LibraryItem>, raw_url: &str) -> bool {
    let key = lookup_key(raw_url);
    let before = favorites.len();
    favorites.retain(|item| lookup_key(&item.url) != key);
    favorites.len() != before
}

pub fn clear_history(history: &mut Vec<LibraryItem>) -> bool {
    if history.is_empty() {
        return false;
    }
    history.clear();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_site_suffixes_controls_and_truncates_utf8() {
        assert_eq!(
            clean_page_title("  黑神话\n实机演示 _哔哩哔哩_bilibili  "),
            "黑神话 实机演示"
        );
        assert_eq!(
            clean_page_title("哔哩哔哩 (゜-゜)つロ 干杯~-bilibili"),
            "哔哩哔哩 (゜-゜)つロ 干杯~"
        );
        assert_eq!(clean_page_title("Rust Conf - YouTube"), "Rust Conf");
        assert_eq!(clean_page_title("shroud - Twitch"), "shroud");

        let long_cjk = "中".repeat(200);
        let cleaned = clean_page_title(&long_cjk);
        assert_eq!(cleaned.chars().count(), MAX_TITLE_LEN);
    }

    #[test]
    fn records_dedups_updates_titles_and_caps_history() {
        let mut history = Vec::new();
        let mut favorites = Vec::new();

        assert!(!record_history(
            &mut history,
            "https://passport.bilibili.com/login",
            Some("登录"),
            100
        ));
        assert!(!record_history(&mut history, "ghosttv://home", None, 100));

        assert!(record_history(
            &mut history,
            "https://www.bilibili.com/video/BV1xx411c7mD#reply",
            None,
            100
        ));
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].url, "https://www.bilibili.com/video/BV1xx411c7mD");
        assert_eq!(history[0].title, "bilibili.com/video/BV1xx411c7mD");

        // Redundant revisit at index 0 without new title does not trigger save.
        assert!(!record_history(
            &mut history,
            "https://www.bilibili.com/video/BV1xx411c7mD",
            None,
            101
        ));

        // Document title updates both history and favorites.
        assert!(toggle_favorite(
            &mut favorites,
            "https://www.bilibili.com/video/BV1xx411c7mD",
            None,
            &history,
            102
        )
        .unwrap());
        assert!(update_item_title(
            &mut history,
            &mut favorites,
            "https://www.bilibili.com/video/BV1xx411c7mD#t=10",
            "经典演示 _哔哩哔哩_bilibili"
        ));
        assert_eq!(history[0].title, "经典演示");
        assert_eq!(favorites[0].title, "经典演示");
        assert!(!update_item_title(
            &mut history,
            &mut favorites,
            "https://www.bilibili.com/video/BV1xx411c7mD",
            "经典演示 _哔哩哔哩_bilibili"
        ));

        // Cap at MAX_HISTORY_ITEMS.
        for i in 0..35 {
            record_history(
                &mut history,
                &format!("https://www.youtube.com/watch?v=vid{i}"),
                Some(&format!("Video {i}")),
                200 + i,
            );
        }
        assert_eq!(history.len(), MAX_HISTORY_ITEMS);
        assert_eq!(history[0].title, "Video 34");
    }

    #[test]
    fn toggles_pins_removes_and_clears_library_items() {
        let mut favorites = Vec::new();
        let mut history = vec![LibraryItem {
            url: "https://www.twitch.tv/caedrel".into(),
            title: "Caedrel Live".into(),
            updated_at: 10,
            custom_title: false,
        }];

        assert!(toggle_favorite(
            &mut favorites,
            "https://www.twitch.tv/caedrel",
            None,
            &history,
            11
        )
        .unwrap());
        assert_eq!(favorites[0].title, "Caedrel Live");

        assert!(toggle_favorite(
            &mut favorites,
            "https://www.youtube.com/watch?v=abc123",
            Some("Talk - YouTube"),
            &history,
            12
        )
        .unwrap());
        assert_eq!(favorites[0].title, "Talk");

        assert!(pin_favorite(&mut favorites, "https://www.twitch.tv/caedrel"));
        assert_eq!(favorites[0].url, "https://www.twitch.tv/caedrel");
        assert!(!pin_favorite(&mut favorites, "https://www.twitch.tv/caedrel"));

        assert!(!toggle_favorite(
            &mut favorites,
            "https://www.twitch.tv/caedrel",
            None,
            &history,
            13
        )
        .unwrap());
        assert_eq!(favorites.len(), 1);

        assert!(toggle_favorite(
            &mut favorites,
            "ghosttv://home",
            None,
            &history,
            14
        )
        .is_err());
        assert!(remove_favorite_item(
            &mut favorites,
            "https://www.youtube.com/watch?v=abc123"
        ));
        assert!(favorites.is_empty());

        assert!(remove_history_item(
            &mut history,
            "https://www.twitch.tv/caedrel"
        ));
        assert!(!clear_history(&mut history));
        record_history(&mut history, "https://www.twitch.tv/shroud", None, 20);
        assert!(clear_history(&mut history));
        assert!(history.is_empty());
    }

    #[test]
    fn sanitizes_persisted_lists() {
        let raw = vec![
            LibraryItem {
                url: "javascript:alert(1)".into(),
                title: "evil".into(),
                updated_at: 1,
                custom_title: false,
            },
            LibraryItem {
                url: "https://www.bilibili.com/video/BV1GJ411x7h7#top".into(),
                title: "  ".into(),
                updated_at: 2,
                custom_title: false,
            },
            LibraryItem {
                url: "https://www.bilibili.com/video/BV1GJ411x7h7".into(),
                title: "dup".into(),
                updated_at: 3,
                custom_title: false,
            },
        ];
        let clean = sanitize_library(raw, 10);
        assert_eq!(clean.len(), 1);
        assert_eq!(clean[0].url, "https://www.bilibili.com/video/BV1GJ411x7h7");
        assert_eq!(clean[0].title, "bilibili.com/video/BV1GJ411x7h7");
    }

    #[test]
    fn deduplicates_volatile_tracking_params_while_keeping_episode_params() {
        let mut history = Vec::new();
        assert!(record_history(
            &mut history,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?t=10&trackid=abc.123",
            Some("试车视频 _哔哩哔哩_bilibili"),
            100
        ));
        // Same video with extra vd_source tracking param collapses into the existing entry.
        assert!(!record_history(
            &mut history,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?t=10&trackid=abc.123&vd_source=deadbeef",
            None,
            105
        ));
        assert_eq!(history.len(), 1);
        assert_eq!(
            history[0].url,
            "https://www.bilibili.com/video/BV16gUDzEEQo/"
        );

        // Multi-part `?p=2` stays distinct from default episode.
        assert!(record_history(
            &mut history,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?p=2&vd_source=deadbeef",
            Some("试车视频 P2"),
            110
        ));
        assert_eq!(history.len(), 2);
        assert_eq!(
            history[0].url,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?p=2"
        );

        // YouTube keeps `?v=` while dropping `t`/`feature`/`si`.
        assert_eq!(
            normalize_library_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42&si=xyz&feature=share"),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ".into())
        );

        // Toggle favorite works even when matching a live URL carrying tracking params.
        let mut favorites = Vec::new();
        assert!(toggle_favorite(
            &mut favorites,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?trackid=111",
            None,
            &history,
            120
        )
        .unwrap());
        assert!(!toggle_favorite(
            &mut favorites,
            "https://www.bilibili.com/video/BV16gUDzEEQo/?trackid=222&vd_source=333",
            None,
            &history,
            121
        )
        .unwrap());
        assert!(favorites.is_empty());
    }

    #[test]
    fn renames_favorite_and_preserves_custom_title_against_page_updates() {
        let mut history = vec![LibraryItem {
            url: "https://www.douyu.com/660000".into(),
            title: "douyu.com/660000".into(),
            updated_at: 100,
            custom_title: false,
        }];
        let mut favorites = vec![LibraryItem {
            url: "https://www.douyu.com/660000".into(),
            title: "douyu.com/660000".into(),
            updated_at: 100,
            custom_title: false,
        }];

        assert_eq!(
            rename_favorite(&mut favorites, "https://www.douyu.com/660000", "   \n "),
            Err(RenameFavoriteError::EmptyTitle)
        );
        assert_eq!(
            rename_favorite(&mut favorites, "https://www.douyu.com/999999", "Test"),
            Err(RenameFavoriteError::NotFound)
        );
        assert_eq!(
            rename_favorite(
                &mut favorites,
                "https://www.douyu.com/660000?vd_source=abc",
                "  LOL S赛主台  ",
            ),
            Ok(true)
        );
        assert_eq!(favorites[0].title, "LOL S赛主台");
        assert!(favorites[0].custom_title);
        // Repeating the exact same rename is a no-op.
        assert_eq!(
            rename_favorite(&mut favorites, "https://www.douyu.com/660000", "LOL S赛主台"),
            Ok(false)
        );
        // Subsequent page title refreshes update history but never clobber the custom favorite label.
        assert!(update_item_title(
            &mut history,
            &mut favorites,
            "https://www.douyu.com/660000",
            "斗鱼官方直播间"
        ));
        assert_eq!(history[0].title, "斗鱼官方直播间");
        assert_eq!(favorites[0].title, "LOL S赛主台");
        // Sanitization preserves custom_title.
        let sanitized = sanitize_library(favorites, 10);
        assert!(sanitized[0].custom_title);
    }
}
