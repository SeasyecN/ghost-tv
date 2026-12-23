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
}

#[derive(Default)]
pub struct HotkeyRegistry {
    bindings: Mutex<HashMap<u32, HotkeyAction>>,
}

impl HotkeyRegistry {
    pub fn register_all(&self, app: &AppHandle, map: &HotkeyMap) -> Vec<String> {
        let manager = app.global_shortcut();
        let _ = manager.unregister_all();

        let entries: [(&str, HotkeyAction); 11] = [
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
        ];

        let mut next_map = HashMap::new();
        let mut warnings = Vec::new();

        for (combo, action) in entries {
            let trimmed = combo.trim();
            if trimmed.is_empty() {
                continue;
            }
            match trimmed.parse::<Shortcut>() {
                Ok(shortcut) => {
                    if let Err(err) = manager.register(shortcut) {
                        warnings.push(format!("{trimmed}: {err}"));
                    } else {
                        next_map.insert(shortcut.id(), action);
                    }
                }
                Err(err) => {
                    warnings.push(format!("invalid shortcut '{trimmed}': {err}"));
                }
            }
        }

        if let Ok(mut guard) = self.bindings.lock() {
            *guard = next_map;
        }
        warnings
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
