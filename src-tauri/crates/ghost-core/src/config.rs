use crate::library::{sanitize_library, LibraryItem, MAX_FAVORITE_ITEMS, MAX_HISTORY_ITEMS};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const MIN_OPACITY: f64 = 0.20;
pub const MAX_OPACITY: f64 = 1.00;
pub const MIN_DODGE_OPACITY: f64 = 0.04;
pub const MAX_DODGE_OPACITY: f64 = 0.50;
pub const MIN_WINDOW_WIDTH: f64 = 320.0;
pub const MIN_WINDOW_HEIGHT: f64 = 200.0;

fn default_play_clipboard() -> String {
    "Ctrl+Alt+Shift+V".into()
}

fn default_cycle_corner() -> String {
    "Ctrl+Alt+Shift+C".into()
}

fn default_volume_up() -> String {
    "Ctrl+Alt+Shift+Equal".into()
}

fn default_volume_down() -> String {
    "Ctrl+Alt+Shift+Minus".into()
}

fn default_cycle_speed() -> String {
    "Ctrl+Alt+Shift+S".into()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl Locale {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SearchEngine {
    #[default]
    #[serde(rename = "bilibili")]
    Bilibili,
    #[serde(rename = "youtube")]
    YouTube,
    #[serde(rename = "twitch")]
    Twitch,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "light")]
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyMap {
    pub toggle_click_through: String,
    pub boss_key: String,
    pub play_pause: String,
    pub seek_backward: String,
    pub seek_forward: String,
    pub opacity_up: String,
    pub opacity_down: String,
    pub toggle_pure_mode: String,
    pub toggle_danmaku: String,
    pub toggle_mute: String,
    #[serde(default = "default_play_clipboard")]
    pub play_clipboard: String,
    #[serde(default = "default_cycle_corner")]
    pub cycle_corner: String,
    #[serde(default = "default_volume_up")]
    pub volume_up: String,
    #[serde(default = "default_volume_down")]
    pub volume_down: String,
    #[serde(default = "default_cycle_speed")]
    pub cycle_speed: String,
}

impl Default for HotkeyMap {
    fn default() -> Self {
        Self {
            toggle_click_through: "Ctrl+Alt+Shift+G".into(),
            boss_key: "Ctrl+Alt+Shift+H".into(),
            play_pause: "Ctrl+Alt+Shift+P".into(),
            seek_backward: "Ctrl+Alt+Shift+Left".into(),
            seek_forward: "Ctrl+Alt+Shift+Right".into(),
            opacity_up: "Ctrl+Alt+Shift+Up".into(),
            opacity_down: "Ctrl+Alt+Shift+Down".into(),
            toggle_pure_mode: "Ctrl+Alt+Shift+T".into(),
            toggle_danmaku: "Ctrl+Alt+Shift+D".into(),
            toggle_mute: "Ctrl+Alt+Shift+M".into(),
            play_clipboard: default_play_clipboard(),
            cycle_corner: default_cycle_corner(),
            volume_up: default_volume_up(),
            volume_down: default_volume_down(),
            cycle_speed: default_cycle_speed(),
        }
    }
}

impl HotkeyMap {
    pub fn sanitized(mut self) -> Self {
        self.toggle_click_through = self.toggle_click_through.trim().into();
        self.boss_key = self.boss_key.trim().into();
        self.play_pause = self.play_pause.trim().into();
        self.seek_backward = self.seek_backward.trim().into();
        self.seek_forward = self.seek_forward.trim().into();
        self.opacity_up = self.opacity_up.trim().into();
        self.opacity_down = self.opacity_down.trim().into();
        self.toggle_pure_mode = self.toggle_pure_mode.trim().into();
        self.toggle_danmaku = self.toggle_danmaku.trim().into();
        self.toggle_mute = self.toggle_mute.trim().into();
        self.play_clipboard = self.play_clipboard.trim().into();
        self.cycle_corner = self.cycle_corner.trim().into();
        self.volume_up = self.volume_up.trim().into();
        self.volume_down = self.volume_down.trim().into();
        self.cycle_speed = self.cycle_speed.trim().into();
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowGeometry {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: f64,
    pub height: f64,
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 560.0,
            height: 355.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GhostConfig {
    pub opacity: f64,
    pub dodge_opacity: f64,
    pub cursor_dodge: bool,
    pub dodge_padding_px: i32,
    pub pure_mode: bool,
    #[serde(default = "default_true")]
    pub memory_saver: bool,
    pub edge_snap: bool,
    pub snap_threshold_px: i32,
    pub minimize_to_tray: bool,
    pub boss_pause_media: bool,
    #[serde(default = "default_true")]
    pub restore_game_focus: bool,
    #[serde(default)]
    pub remember_click_through: bool,
    #[serde(default)]
    pub last_click_through: bool,
    #[serde(default)]
    pub locale: Locale,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub search_engine: SearchEngine,
    pub last_url: String,
    #[serde(default)]
    pub history: Vec<LibraryItem>,
    #[serde(default)]
    pub favorites: Vec<LibraryItem>,
    pub geometry: WindowGeometry,
    pub hotkeys: HotkeyMap,
}

impl Default for GhostConfig {
    fn default() -> Self {
        Self {
            opacity: 0.92,
            dodge_opacity: 0.10,
            cursor_dodge: true,
            dodge_padding_px: 16,
            pure_mode: true,
            memory_saver: true,
            edge_snap: true,
            snap_threshold_px: 20,
            minimize_to_tray: true,
            boss_pause_media: true,
            restore_game_focus: true,
            remember_click_through: false,
            last_click_through: false,
            locale: Locale::ZhCn,
            theme_mode: ThemeMode::System,
            search_engine: SearchEngine::Bilibili,
            last_url: "ghosttv://home".into(),
            history: Vec::new(),
            favorites: Vec::new(),
            geometry: WindowGeometry::default(),
            hotkeys: HotkeyMap::default(),
        }
    }
}

impl GhostConfig {
    pub fn sanitized(mut self) -> Self {
        self.opacity = clamp_f64(self.opacity, MIN_OPACITY, MAX_OPACITY);
        self.dodge_opacity = clamp_f64(
            self.dodge_opacity,
            MIN_DODGE_OPACITY,
            MAX_DODGE_OPACITY.min(self.opacity),
        );
        self.dodge_padding_px = self.dodge_padding_px.clamp(0, 64);
        self.snap_threshold_px = self.snap_threshold_px.clamp(0, 64);
        self.geometry.width = self.geometry.width.max(MIN_WINDOW_WIDTH);
        self.geometry.height = self.geometry.height.max(MIN_WINDOW_HEIGHT);
        self.hotkeys = self.hotkeys.sanitized();
        if self.last_url.trim().is_empty() {
            self.last_url = "ghosttv://home".into();
        }
        self.history = sanitize_library(self.history, MAX_HISTORY_ITEMS);
        self.favorites = sanitize_library(self.favorites, MAX_FAVORITE_ITEMS);
        self
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str::<GhostConfig>(&raw)
                .map(GhostConfig::sanitized)
                .unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = serde_json::to_string_pretty(&self.clone().sanitized())
            .map_err(std::io::Error::other)?;
        fs::write(path, payload)
    }
}

pub fn step_opacity(current: f64, delta: f64) -> f64 {
    let raw = (current + delta).clamp(MIN_OPACITY, MAX_OPACITY);
    (raw * 100.0).round() / 100.0
}

fn clamp_f64(value: f64, min: f64, max: f64) -> f64 {
    if !value.is_finite() {
        return max;
    }
    value.clamp(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_out_of_bounds_values() {
        let cfg = GhostConfig {
            opacity: 1.8,
            dodge_opacity: 0.9,
            dodge_padding_px: -10,
            snap_threshold_px: 999,
            geometry: WindowGeometry {
                x: Some(10),
                y: Some(20),
                width: 100.0,
                height: 50.0,
            },
            last_url: "   ".into(),
            ..Default::default()
        }
        .sanitized();

        assert_eq!(cfg.opacity, MAX_OPACITY);
        assert_eq!(cfg.dodge_opacity, MAX_DODGE_OPACITY);
        assert_eq!(cfg.dodge_padding_px, 0);
        assert_eq!(cfg.snap_threshold_px, 64);
        assert_eq!(cfg.geometry.width, MIN_WINDOW_WIDTH);
        assert_eq!(cfg.geometry.height, MIN_WINDOW_HEIGHT);
        assert_eq!(cfg.last_url, "ghosttv://home");
    }

    #[test]
    fn steps_opacity_within_limits() {
        assert_eq!(step_opacity(0.92, 0.10), 1.0);
        assert_eq!(step_opacity(0.25, -0.10), 0.20);
        assert_eq!(step_opacity(0.50, 0.10), 0.60);
    }

    #[test]
    fn round_trips_config_json() {
        let original = GhostConfig::default();
        let json = serde_json::to_string(&original).expect("serialize");
        let decoded: GhostConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(original, decoded);
    }

    #[test]
    fn deserializes_v0_1_config_with_v0_2_defaults() {
        let v0_1_json = r#"{
            "opacity": 0.85,
            "dodgeOpacity": 0.12,
            "cursorDodge": true,
            "dodgePaddingPx": 16,
            "pureMode": true,
            "edgeSnap": true,
            "snapThresholdPx": 20,
            "minimizeToTray": true,
            "lastUrl": "https://www.bilibili.com/video/BV1xx411c7mD",
            "geometry": {
                "x": 100,
                "y": 120,
                "width": 640.0,
                "height": 360.0
            },
            "hotkeys": {
                "toggleClickThrough": "Alt+Shift+G",
                "bossKey": "Alt+Shift+H",
                "playPause": "Alt+Shift+P",
                "seekBackward": "Alt+Shift+Left",
                "seekForward": "Alt+Shift+Right",
                "opacityUp": "Alt+Shift+Up",
                "opacityDown": "Alt+Shift+Down",
                "togglePureMode": "Alt+Shift+T",
                "toggleDanmaku": "Alt+Shift+D",
                "toggleMute": "Alt+Shift+M"
            }
        }"#;

        let decoded: GhostConfig = serde_json::from_str(v0_1_json).expect("deserialize v0.1 json");
        assert_eq!(decoded.opacity, 0.85);
        assert!(decoded.boss_pause_media);
        assert!(decoded.restore_game_focus);
        assert!(decoded.memory_saver);
        assert!(!decoded.remember_click_through);
        assert!(!decoded.last_click_through);
        assert_eq!(decoded.locale, Locale::ZhCn);
        assert_eq!(decoded.theme_mode, ThemeMode::System);
        assert_eq!(decoded.search_engine, SearchEngine::Bilibili);
        assert!(decoded.history.is_empty());
        assert!(decoded.favorites.is_empty());
        assert_eq!(decoded.hotkeys.toggle_click_through, "Alt+Shift+G");
        assert_eq!(decoded.hotkeys.play_clipboard, "Ctrl+Alt+Shift+V");
        assert_eq!(decoded.hotkeys.cycle_corner, "Ctrl+Alt+Shift+C");
        assert_eq!(decoded.hotkeys.volume_up, "Ctrl+Alt+Shift+Equal");
        assert_eq!(decoded.hotkeys.volume_down, "Ctrl+Alt+Shift+Minus");
        assert_eq!(decoded.hotkeys.cycle_speed, "Ctrl+Alt+Shift+S");
    }

    #[test]
    fn deserializes_legacy_config_with_restore_focus_and_cycle_corner_defaults() {
        let legacy_json = r#"{
            "opacity": 0.90,
            "bossPauseMedia": false,
            "hotkeys": {
                "toggleClickThrough": "Ctrl+Alt+Shift+G",
                "bossKey": "Ctrl+Alt+Shift+H",
                "playPause": "Ctrl+Alt+Shift+P",
                "seekBackward": "Ctrl+Alt+Shift+Left",
                "seekForward": "Ctrl+Alt+Shift+Right",
                "opacityUp": "Ctrl+Alt+Shift+Up",
                "opacityDown": "Ctrl+Alt+Shift+Down",
                "togglePureMode": "Ctrl+Alt+Shift+T",
                "toggleDanmaku": "Ctrl+Alt+Shift+D",
                "toggleMute": "Ctrl+Alt+Shift+M",
                "playClipboard": "Ctrl+Alt+Shift+V"
            }
        }"#;

        let decoded: GhostConfig = serde_json::from_str(legacy_json).expect("deserialize legacy");
        assert!(!decoded.boss_pause_media);
        assert!(decoded.restore_game_focus);
        assert!(decoded.memory_saver);
        assert_eq!(decoded.hotkeys.cycle_corner, "Ctrl+Alt+Shift+C");

        let mut custom = decoded;
        custom.restore_game_focus = false;
        custom.memory_saver = false;
        custom.remember_click_through = true;
        custom.last_click_through = true;
        custom.locale = Locale::EnUs;
        custom.hotkeys.cycle_corner = " Numpad0 ".into();
        let custom = custom.sanitized();
        assert_eq!(custom.hotkeys.cycle_corner, "Numpad0");

        let encoded = serde_json::to_string(&custom).expect("serialize");
        assert!(encoded.contains(r#""locale":"en-US""#));
        let round_tripped: GhostConfig = serde_json::from_str(&encoded).expect("round-trip");
        assert_eq!(custom, round_tripped);
        assert!(!round_tripped.restore_game_focus);
        assert!(!round_tripped.memory_saver);
        assert!(round_tripped.remember_click_through);
        assert!(round_tripped.last_click_through);
        assert_eq!(round_tripped.locale, Locale::EnUs);
        assert_eq!(round_tripped.hotkeys.cycle_corner, "Numpad0");
    }
}
