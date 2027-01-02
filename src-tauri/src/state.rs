use crate::handoff::HandoffAuth;
use crate::i18n;
use crate::overlay::{OverlayControl, OverlayEngine};
use crate::sleep_timer::SleepTimerController;
use ghost_core::config::{GhostConfig, HotkeyMap, Locale, SearchEngine, ThemeMode};
use ghost_core::library::LibraryItem;
use ghost_core::sleep_timer::SleepTimerAction;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub(crate) const MAIN_WINDOW_LABEL: &str = "main";
pub(crate) const CHROME_WEBVIEW_LABEL: &str = "chrome";
pub(crate) const STAGE_WEBVIEW_LABEL: &str = "stage";
const STATE_EVENT: &str = "ghosttv://state";
const REQUEST_DEDUP_MAX: usize = 64;
const REQUEST_DEDUP_TTL: Duration = Duration::from_secs(60);
pub(crate) const MAIN_THREAD_DISPATCH_TIMEOUT: Duration = Duration::from_millis(2_500);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateSnapshot {
    pub app_version: String,
    pub current_url: String,
    pub last_url: String,
    pub history: Vec<LibraryItem>,
    pub favorites: Vec<LibraryItem>,
    pub is_local_stage: bool,
    pub click_through: bool,
    pub remember_click_through: bool,
    pub autostart: bool,
    pub locale: Locale,
    pub theme_mode: ThemeMode,
    pub search_engine: SearchEngine,
    pub restore_game_focus: bool,
    pub pure_mode: bool,
    pub memory_saver: bool,
    pub cursor_dodge: bool,
    pub dodge_padding_px: i32,
    pub edge_snap: bool,
    pub minimize_to_tray: bool,
    pub boss_pause_media: bool,
    pub drawer_open: bool,
    pub visible: bool,
    pub opacity: f64,
    pub dodge_opacity: f64,
    pub sleep_timer_ends_at_ms: Option<u64>,
    pub sleep_timer_action: SleepTimerAction,
    pub hotkeys: HotkeyMap,
    pub hotkey_warnings: Vec<String>,
    /// True when `127.0.0.1:17892` could not be bound on startup.
    pub handoff_port_conflict: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportBackupResult {
    pub snapshot: AppStateSnapshot,
    pub favorites_count: usize,
    pub history_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingInfo {
    pub paired: bool,
    pub token: String,
    pub port_conflict: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub index: usize,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
    pub is_current: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub opacity: Option<f64>,
    pub dodge_opacity: Option<f64>,
    pub dodge_padding_px: Option<i32>,
    pub cursor_dodge: Option<bool>,
    pub restore_game_focus: Option<bool>,
    pub remember_click_through: Option<bool>,
    pub locale: Option<Locale>,
    pub theme_mode: Option<ThemeMode>,
    pub search_engine: Option<SearchEngine>,
    pub pure_mode: Option<bool>,
    pub memory_saver: Option<bool>,
    pub edge_snap: Option<bool>,
    pub minimize_to_tray: Option<bool>,
    pub boss_pause_media: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingSeek {
    pub(crate) target_url: String,
    pub(crate) seconds: u32,
    pub(crate) nav_gen: u64,
    pub(crate) navigation_id: Option<u64>,
}

struct DedupEntry {
    id: String,
    seen_at: Instant,
    cookies_applied: bool,
}

#[derive(Default)]
pub(crate) struct RequestDeduper {
    entries: VecDeque<DedupEntry>,
}

impl RequestDeduper {
    fn prune(&mut self, now: Instant) {
        while let Some(front) = self.entries.front() {
            if now.duration_since(front.seen_at) > REQUEST_DEDUP_TTL {
                self.entries.pop_front();
            } else {
                break;
            }
        }
        while self.entries.len() > REQUEST_DEDUP_MAX {
            self.entries.pop_front();
        }
    }

    /// Returns `true` if a `ghosttv://` deep link with this `request_id` should be skipped.
    pub(crate) fn record_deeplink(&mut self, request_id: Option<&str>) -> bool {
        let Some(id) = request_id else {
            return false;
        };
        let now = Instant::now();
        self.prune(now);
        if self.entries.iter().any(|e| e.id == id) {
            return true;
        }
        self.entries.push_back(DedupEntry {
            id: id.to_string(),
            seen_at: now,
            cookies_applied: false,
        });
        false
    }

    /// Checks whether an HTTP handoff with `request_id` is a duplicate.
    /// Allows a cold-start cookie follow-up (`has_cookies == true`) after a cookie-less
    /// `ghosttv://` deep link with the same `request_id`, while blocking duplicate POSTs.
    pub(crate) fn record_http_handoff(
        &mut self,
        request_id: Option<&str>,
        has_cookies: bool,
    ) -> bool {
        let Some(id) = request_id else {
            return false;
        };
        let now = Instant::now();
        self.prune(now);
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            if entry.cookies_applied || !has_cookies {
                return true;
            }
            entry.cookies_applied = true;
            entry.seen_at = now;
            return false;
        }
        self.entries.push_back(DedupEntry {
            id: id.to_string(),
            seen_at: now,
            cookies_applied: has_cookies,
        });
        false
    }
}

#[derive(Default)]
pub(crate) struct SlotSuspendState {
    pub(crate) suspended: bool,
    pub(crate) suspending: bool,
    pub(crate) gen: u64,
}

#[derive(Clone, Copy)]
pub(crate) enum WebviewSlot {
    Chrome,
    Stage,
}

pub(crate) struct RuntimeState {
    pub(crate) config: GhostConfig,
    pub(crate) config_path: PathBuf,
    pub(crate) pairing_token_path: PathBuf,
    pub(crate) current_url: String,
    pub(crate) is_local_stage: bool,
    pub(crate) click_through: bool,
    pub(crate) autostart: bool,
    pub(crate) drawer_open: bool,
    pub(crate) visible: bool,
    pub(crate) visibility_seq: u64,
    pub(crate) chrome_suspend: SlotSuspendState,
    pub(crate) stage_suspend: SlotSuspendState,
    pub(crate) nav_gen: u64,
    pub(crate) pending_seek: Option<PendingSeek>,
    pub(crate) deduper: RequestDeduper,
    pub(crate) hotkey_warnings: Vec<String>,
    pub(crate) handoff_port_conflict: bool,
}

impl RuntimeState {
    pub(crate) fn slot_suspend_mut(&mut self, slot: WebviewSlot) -> &mut SlotSuspendState {
        match slot {
            WebviewSlot::Chrome => &mut self.chrome_suspend,
            WebviewSlot::Stage => &mut self.stage_suspend,
        }
    }
}

pub(crate) struct AppState {
    pub(crate) runtime: Mutex<RuntimeState>,
    pub(crate) overlay: OverlayEngine,
    pub(crate) sleep_timer: SleepTimerController,
    pub(crate) handoff_auth: HandoffAuth,
    pub(crate) snapping: AtomicBool,
    pub(crate) geometry_seq: AtomicU64,
    pub(crate) resource_filter_active: AtomicBool,
}

impl AppState {
    pub(crate) fn snapshot(&self) -> AppStateSnapshot {
        let (sleep_timer_ends_at_ms, sleep_timer_action) = self.sleep_timer.status();
        let rt = self.runtime.lock().expect("runtime lock");
        AppStateSnapshot {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            current_url: rt.current_url.clone(),
            last_url: rt.config.last_url.clone(),
            history: rt.config.history.clone(),
            favorites: rt.config.favorites.clone(),
            is_local_stage: rt.is_local_stage,
            click_through: rt.click_through,
            remember_click_through: rt.config.remember_click_through,
            autostart: rt.autostart,
            locale: rt.config.locale,
            theme_mode: rt.config.theme_mode,
            search_engine: rt.config.search_engine,
            restore_game_focus: rt.config.restore_game_focus,
            pure_mode: rt.config.pure_mode,
            memory_saver: rt.config.memory_saver,
            cursor_dodge: rt.config.cursor_dodge,
            dodge_padding_px: rt.config.dodge_padding_px,
            edge_snap: rt.config.edge_snap,
            minimize_to_tray: rt.config.minimize_to_tray,
            boss_pause_media: rt.config.boss_pause_media,
            drawer_open: rt.drawer_open,
            visible: rt.visible,
            opacity: rt.config.opacity,
            dodge_opacity: rt.config.dodge_opacity,
            sleep_timer_ends_at_ms,
            sleep_timer_action,
            hotkeys: rt.config.hotkeys.clone(),
            hotkey_warnings: rt.hotkey_warnings.clone(),
            handoff_port_conflict: rt.handoff_port_conflict,
        }
    }

    pub(crate) fn overlay_control(&self) -> OverlayControl {
        let rt = self.runtime.lock().expect("runtime lock");
        OverlayControl {
            click_through: rt.click_through,
            restore_game_focus: rt.config.restore_game_focus,
            cursor_dodge: rt.config.cursor_dodge,
            opacity: rt.config.opacity,
            dodge_opacity: rt.config.dodge_opacity,
            dodge_padding_px: rt.config.dodge_padding_px,
            visible: rt.visible,
        }
    }

    pub(crate) fn current_locale(&self) -> Locale {
        self.runtime
            .lock()
            .map(|rt| rt.config.locale)
            .unwrap_or(Locale::ZhCn)
    }

    pub(crate) fn sync_resource_filter_flag(&self, pure_mode: bool, memory_saver: bool) {
        self.resource_filter_active
            .store(pure_mode && memory_saver, Ordering::Relaxed);
    }

    #[cfg(windows)]
    pub(crate) fn is_resource_filter_active(&self) -> bool {
        self.resource_filter_active.load(Ordering::Relaxed)
    }

    pub(crate) fn save_config(&self) {
        let snapshot = self
            .runtime
            .lock()
            .ok()
            .map(|rt| (rt.config.clone(), rt.config_path.clone()));
        if let Some((config, path)) = snapshot {
            let _ = config.save_to_path(&path);
        }
    }
}

pub(crate) fn locale_of(app: &AppHandle) -> Locale {
    app.try_state::<AppState>()
        .map(|s| s.current_locale())
        .unwrap_or(Locale::ZhCn)
}

pub(crate) fn run_on_main_sync<T, F>(app: &AppHandle, work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&AppHandle) -> T + Send + 'static,
{
    let locale = locale_of(app);
    let (tx, rx) = std::sync::mpsc::sync_channel::<T>(1);
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let result = work(&handle);
        let _ = tx.send(result);
    })
    .map_err(|_| i18n::err_dispatch_failed(locale).to_string())?;
    rx.recv_timeout(MAIN_THREAD_DISPATCH_TIMEOUT)
        .map_err(|_| i18n::err_dispatch_timeout(locale).to_string())
}

pub(crate) fn emit_state(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        let snap = state.snapshot();
        if snap.visible && !snap.click_through {
            let _ = app.emit_to(CHROME_WEBVIEW_LABEL, STATE_EVENT, &snap);
        }
        if snap.visible {
            let _ = app.emit_to(STAGE_WEBVIEW_LABEL, STATE_EVENT, &snap);
        }
    }
}
