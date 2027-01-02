//! Pure-Rust versioned JSON backup export/import for GhostTV settings and library.
//!
//! Security boundary: backups never include handoff pairing tokens, browser cookies,
//! or OS registry state (such as autostart).

use crate::config::GhostConfig;
use crate::library::{
    normalize_library_url, sanitize_library, LibraryItem, MAX_FAVORITE_ITEMS, MAX_HISTORY_ITEMS,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const BACKUP_FORMAT: &str = "ghosttv-config-backup";
pub const BACKUP_SCHEMA_VERSION: u32 = 1;
pub const MAX_BACKUP_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ImportMode {
    #[default]
    Merge,
    Replace,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackupEnvelope {
    pub format: String,
    pub schema_version: u32,
    pub app_version: String,
    pub exported_at: u64,
    pub config: GhostConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupError {
    EmptyPayload,
    PayloadTooLarge,
    InvalidJson,
    InvalidFormat,
    UnsupportedSchemaVersion(u32),
}

pub fn export_backup_json(
    config: &GhostConfig,
    app_version: &str,
    now_unix: u64,
) -> Result<String, BackupError> {
    let mut sanitized = config.clone().sanitized();
    // Never carry transient click-through lock state across machines.
    sanitized.last_click_through = false;

    let envelope = BackupEnvelope {
        format: BACKUP_FORMAT.to_string(),
        schema_version: BACKUP_SCHEMA_VERSION,
        app_version: app_version.to_string(),
        exported_at: now_unix,
        config: sanitized,
    };
    serde_json::to_string_pretty(&envelope).map_err(|_| BackupError::InvalidJson)
}

pub fn parse_backup_json(raw: &str) -> Result<GhostConfig, BackupError> {
    if raw.len() > MAX_BACKUP_BYTES {
        return Err(BackupError::PayloadTooLarge);
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(BackupError::EmptyPayload);
    }

    let envelope: BackupEnvelope =
        serde_json::from_str(trimmed).map_err(|_| BackupError::InvalidJson)?;
    if envelope.format != BACKUP_FORMAT {
        return Err(BackupError::InvalidFormat);
    }
    if envelope.schema_version != BACKUP_SCHEMA_VERSION {
        return Err(BackupError::UnsupportedSchemaVersion(
            envelope.schema_version,
        ));
    }

    let mut sanitized = envelope.config.sanitized();
    sanitized.last_click_through = false;
    Ok(sanitized)
}

pub fn merge_library_items(
    existing: &[LibraryItem],
    imported: &[LibraryItem],
    max_len: usize,
) -> Vec<LibraryItem> {
    let mut merged = sanitize_library(existing.to_vec(), max_len);
    let mut index_by_url: HashMap<String, usize> = merged
        .iter()
        .enumerate()
        .map(|(idx, item)| (item.url.clone(), idx))
        .collect();

    for incoming in sanitize_library(imported.to_vec(), max_len) {
        let Some(url) = normalize_library_url(&incoming.url) else {
            continue;
        };
        if let Some(&idx) = index_by_url.get(&url) {
            let entry = &mut merged[idx];
            if !entry.custom_title && incoming.custom_title {
                entry.title = incoming.title;
                entry.custom_title = true;
            }
            entry.updated_at = entry.updated_at.max(incoming.updated_at);
        } else if merged.len() < max_len {
            let next_idx = merged.len();
            index_by_url.insert(url, next_idx);
            merged.push(incoming);
        }
    }

    merged
}

pub fn apply_imported_config(
    current: &GhostConfig,
    imported: GhostConfig,
    mode: ImportMode,
) -> GhostConfig {
    let imported = imported.sanitized();
    match mode {
        ImportMode::Replace => {
            let mut next = imported;
            next.last_click_through = current.last_click_through;
            if next.last_url == "ghosttv://home" && current.last_url != "ghosttv://home" {
                next.last_url = current.last_url.clone();
            }
            next.sanitized()
        }
        ImportMode::Merge => {
            let favorites =
                merge_library_items(&current.favorites, &imported.favorites, MAX_FAVORITE_ITEMS);
            let history =
                merge_library_items(&current.history, &imported.history, MAX_HISTORY_ITEMS);
            let last_url = if current.last_url != "ghosttv://home" {
                current.last_url.clone()
            } else {
                imported.last_url
            };
            GhostConfig {
                last_click_through: current.last_click_through,
                last_url,
                favorites,
                history,
                ..imported
            }
            .sanitized()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Locale, SearchEngine, ThemeMode};

    fn sample_item(url: &str, title: &str, updated_at: u64, custom_title: bool) -> LibraryItem {
        LibraryItem {
            url: url.into(),
            title: title.into(),
            updated_at,
            custom_title,
        }
    }

    #[test]
    fn round_trips_backup_and_clears_transient_lock() {
        let cfg = GhostConfig {
            opacity: 0.78,
            dodge_padding_px: 28,
            locale: Locale::EnUs,
            theme_mode: ThemeMode::Light,
            search_engine: SearchEngine::YouTube,
            last_click_through: true,
            favorites: vec![sample_item(
                "https://www.bilibili.com/video/BV1xx411c7mD",
                "My Favorite",
                100,
                true,
            )],
            ..Default::default()
        };

        let json = export_backup_json(&cfg, "0.8.0", 1_700_000_000).expect("export");
        assert!(json.contains("\"format\": \"ghosttv-config-backup\""));
        assert!(!json.contains("pairing"));

        let parsed = parse_backup_json(&json).expect("parse");
        assert_eq!(parsed.opacity, 0.78);
        assert_eq!(parsed.dodge_padding_px, 28);
        assert_eq!(parsed.locale, Locale::EnUs);
        assert_eq!(parsed.theme_mode, ThemeMode::Light);
        assert_eq!(parsed.search_engine, SearchEngine::YouTube);
        assert!(!parsed.last_click_through);
        assert_eq!(parsed.favorites.len(), 1);
        assert!(parsed.favorites[0].custom_title);
    }

    #[test]
    fn rejects_empty_oversized_wrong_format_and_future_schema() {
        assert_eq!(parse_backup_json("   "), Err(BackupError::EmptyPayload));
        let huge = "a".repeat(MAX_BACKUP_BYTES + 1);
        assert_eq!(parse_backup_json(&huge), Err(BackupError::PayloadTooLarge));
        assert_eq!(parse_backup_json("{bad json"), Err(BackupError::InvalidJson));

        let wrong_fmt = r#"{"format":"other","schemaVersion":1,"appVersion":"0.8.0","exportedAt":1,"config":{}}"#;
        assert_eq!(parse_backup_json(wrong_fmt), Err(BackupError::InvalidFormat));

        let future = r#"{"format":"ghosttv-config-backup","schemaVersion":99,"appVersion":"9.0.0","exportedAt":1,"config":{}}"#;
        assert_eq!(
            parse_backup_json(future),
            Err(BackupError::UnsupportedSchemaVersion(99))
        );
    }

    #[test]
    fn merge_mode_preserves_existing_favorites_and_adopts_imported_custom_titles() {
        let current = GhostConfig {
            last_click_through: true,
            last_url: "https://www.twitch.tv/shroud".into(),
            favorites: vec![
                sample_item(
                    "https://www.bilibili.com/video/BV1xx411c7mD",
                    "Original Auto Title",
                    100,
                    false,
                ),
                sample_item(
                    "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                    "Local Custom Name",
                    200,
                    true,
                ),
            ],
            ..Default::default()
        };

        let imported = GhostConfig {
            opacity: 0.65,
            search_engine: SearchEngine::Twitch,
            favorites: vec![
                sample_item(
                    "https://www.bilibili.com/video/BV1xx411c7mD?vd_source=abc",
                    "Renamed On Desktop",
                    150,
                    true,
                ),
                sample_item(
                    "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                    "Imported Custom Name",
                    300,
                    true,
                ),
                sample_item(
                    "https://live.bilibili.com/21452505",
                    "New Stream",
                    180,
                    false,
                ),
            ],
            ..Default::default()
        };

        let merged = apply_imported_config(&current, imported, ImportMode::Merge);
        assert_eq!(merged.opacity, 0.65);
        assert_eq!(merged.search_engine, SearchEngine::Twitch);
        assert!(merged.last_click_through);
        assert_eq!(merged.last_url, "https://www.twitch.tv/shroud");
        assert_eq!(merged.favorites.len(), 3);
        // Existing auto-title upgraded to imported custom title.
        assert_eq!(merged.favorites[0].title, "Renamed On Desktop");
        assert!(merged.favorites[0].custom_title);
        assert_eq!(merged.favorites[0].updated_at, 150);
        // Existing custom title stays untouched, timestamp updated.
        assert_eq!(merged.favorites[1].title, "Local Custom Name");
        assert_eq!(merged.favorites[1].updated_at, 300);
        // New favorite appended.
        assert_eq!(merged.favorites[2].url, "https://live.bilibili.com/21452505");
    }

    #[test]
    fn replace_mode_replaces_favorites_and_sanitizes_invalid_urls() {
        let current = GhostConfig {
            favorites: vec![sample_item(
                "https://live.bilibili.com/123",
                "Old Fav",
                10,
                false,
            )],
            ..Default::default()
        };

        let imported = GhostConfig {
            opacity: 1.9,
            favorites: vec![
                sample_item("javascript:alert(1)", "Evil", 10, false),
                sample_item(
                    "https://www.youtube.com/watch?v=abc12345678",
                    "Good",
                    20,
                    false,
                ),
            ],
            ..Default::default()
        };

        let replaced = apply_imported_config(&current, imported, ImportMode::Replace);
        assert_eq!(replaced.opacity, 1.0);
        assert_eq!(replaced.favorites.len(), 1);
        assert_eq!(
            replaced.favorites[0].url,
            "https://www.youtube.com/watch?v=abc12345678"
        );
    }
}
