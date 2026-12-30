use ghost_core::config::HotkeyMap;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    ToggleClickThrough,
    BossKey,
    PlayPause,
    SeekBackward,
    SeekForward,
    OpacityUp,
    OpacityDown,
    TogglePureMode,
    ToggleDanmaku,
    ToggleMute,
    PlayClipboard,
    CycleCorner,
    VolumeUp,
    VolumeDown,
    CycleSpeed,
}

impl HotkeyAction {
    pub fn key_name(self) -> &'static str {
        match self {
            Self::ToggleClickThrough => "toggleClickThrough",
            Self::BossKey => "bossKey",
            Self::PlayPause => "playPause",
            Self::SeekBackward => "seekBackward",
            Self::SeekForward => "seekForward",
            Self::OpacityUp => "opacityUp",
            Self::OpacityDown => "opacityDown",
            Self::TogglePureMode => "togglePureMode",
            Self::ToggleDanmaku => "toggleDanmaku",
            Self::ToggleMute => "toggleMute",
            Self::PlayClipboard => "playClipboard",
            Self::CycleCorner => "cycleCorner",
            Self::VolumeUp => "volumeUp",
            Self::VolumeDown => "volumeDown",
            Self::CycleSpeed => "cycleSpeed",
        }
    }
}

#[derive(Default)]
pub struct HotkeyRegistry {
    bindings: Mutex<HashMap<u32, HotkeyAction>>,
}

impl HotkeyRegistry {
    /// Registers all non-empty shortcuts in `map`.
    /// Returns the camelCase action keys (e.g. `"toggleClickThrough"`) that failed to parse
    /// or conflicted with another application, without leaking raw OS error strings.
    pub fn register_all(&self, app: &AppHandle, map: &HotkeyMap) -> Vec<String> {
        let manager = app.global_shortcut();
        let _ = manager.unregister_all();

        let entries: [(&str, HotkeyAction); 15] = [
            (&map.toggle_click_through, HotkeyAction::ToggleClickThrough),
            (&map.boss_key, HotkeyAction::BossKey),
            (&map.play_pause, HotkeyAction::PlayPause),
            (&map.seek_backward, HotkeyAction::SeekBackward),
            (&map.seek_forward, HotkeyAction::SeekForward),
            (&map.opacity_up, HotkeyAction::OpacityUp),
            (&map.opacity_down, HotkeyAction::OpacityDown),
            (&map.toggle_pure_mode, HotkeyAction::TogglePureMode),
            (&map.toggle_danmaku, HotkeyAction::ToggleDanmaku),
            (&map.toggle_mute, HotkeyAction::ToggleMute),
            (&map.play_clipboard, HotkeyAction::PlayClipboard),
            (&map.cycle_corner, HotkeyAction::CycleCorner),
            (&map.volume_up, HotkeyAction::VolumeUp),
            (&map.volume_down, HotkeyAction::VolumeDown),
            (&map.cycle_speed, HotkeyAction::CycleSpeed),
        ];

        let mut next_map = HashMap::new();
        let mut conflicts = Vec::new();

        for (combo, action) in entries {
            let trimmed = combo.trim();
            if trimmed.is_empty() {
                continue;
            }
            match trimmed.parse::<Shortcut>() {
                Ok(shortcut) => {
                    if next_map.contains_key(&shortcut.id()) {
                        conflicts.push(action.key_name().to_string());
                        continue;
                    }
                    if manager.register(shortcut).is_err() {
                        conflicts.push(action.key_name().to_string());
                    } else {
                        next_map.insert(shortcut.id(), action);
                    }
                }
                Err(_) => {
                    conflicts.push(action.key_name().to_string());
                }
            }
        }

        if let Ok(mut guard) = self.bindings.lock() {
            *guard = next_map;
        }
        conflicts
    }

    pub fn lookup(&self, shortcut: &Shortcut) -> Option<HotkeyAction> {
        self.bindings
            .lock()
            .ok()
            .and_then(|guard| guard.get(&shortcut.id()).copied())
    }
}

pub fn build_plugin<F>(on_action: F) -> tauri::plugin::TauriPlugin<tauri::Wry>
where
    F: Fn(&AppHandle, HotkeyAction) + Send + Sync + 'static,
{
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            if let Some(registry) = app.try_state::<HotkeyRegistry>() {
                if let Some(action) = registry.lookup(shortcut) {
                    on_action(app, action);
                }
            }
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_corner_key_name_and_default_shortcut() {
        assert_eq!(HotkeyAction::CycleCorner.key_name(), "cycleCorner");
        assert_eq!(HotkeyAction::VolumeUp.key_name(), "volumeUp");
        assert_eq!(HotkeyAction::VolumeDown.key_name(), "volumeDown");
        assert_eq!(HotkeyAction::CycleSpeed.key_name(), "cycleSpeed");
        let default_map = HotkeyMap::default();
        assert_eq!(default_map.cycle_corner, "Ctrl+Alt+Shift+C");
        for combo in [
            &default_map.toggle_click_through,
            &default_map.boss_key,
            &default_map.play_pause,
            &default_map.seek_backward,
            &default_map.seek_forward,
            &default_map.opacity_up,
            &default_map.opacity_down,
            &default_map.toggle_pure_mode,
            &default_map.toggle_danmaku,
            &default_map.toggle_mute,
            &default_map.play_clipboard,
            &default_map.cycle_corner,
            &default_map.volume_up,
            &default_map.volume_down,
            &default_map.cycle_speed,
        ] {
            assert!(
                combo.parse::<Shortcut>().is_ok(),
                "expected default shortcut {combo} to parse"
            );
        }
    }

    #[test]
    fn parses_numpad_and_function_shortcuts() {
        let keys = [
            "Numpad0",
            "Numpad1",
            "Numpad2",
            "Numpad3",
            "Numpad4",
            "Numpad5",
            "Numpad6",
            "Numpad7",
            "Numpad8",
            "Numpad9",
            "NumpadAdd",
            "NumpadSubtract",
            "NumpadMultiply",
            "NumpadDivide",
            "NumpadDecimal",
            "NumpadEnter",
            "MediaPlayPause",
            "MediaStop",
            "MediaTrackNext",
            "MediaTrackPrevious",
            "AudioVolumeMute",
            "AudioVolumeUp",
            "AudioVolumeDown",
            "F6",
            "F7",
            "F8",
            "F9",
            "F10",
            "Ctrl+Alt+V",
            "Alt+Left",
            "Alt+Right",
            "Alt+Up",
            "Alt+Down",
            "Alt+D",
            "Alt+Equal",
            "Alt+Minus",
            "Alt+S",
        ];

        for key in keys {
            assert!(
                key.parse::<Shortcut>().is_ok(),
                "expected shortcut {key} to parse"
            );
        }
    }
}
