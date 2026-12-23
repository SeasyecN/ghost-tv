mod extension_installer;
mod handoff;
mod hotkeys;
mod overlay;
mod protocol;

use crate::handoff::HandoffAuth;
use crate::hotkeys::{HotkeyAction, HotkeyRegistry};
#[cfg(windows)]
use crate::overlay::webview_memory::WEBVIEW2_BROWSER_ARGS;
use crate::overlay::webview_memory::{resume_webview, set_memory_usage_low, suspend_webview};
use crate::overlay::{OverlayControl, OverlayEngine};
use ghost_core::config::{step_opacity, GhostConfig, HotkeyMap, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};
use ghost_core::deeplink::{
    extract_deep_link_from_args, parse_deep_link, resolve_clipboard_input, DeepLinkRequest,
};
use ghost_core::layout::{compute_dual_layout, snap_window_to_monitor, IntRect, LayoutMode};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, WebviewUrl,
    WindowEvent,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use url::Url;

const MAIN_WINDOW_LABEL: &str = "main";
const CHROME_WEBVIEW_LABEL: &str = "chrome";
const STAGE_WEBVIEW_LABEL: &str = "stage";
const STATE_EVENT: &str = "ghosttv://state";
const STAGE_BRIDGE_JS: &str = include_str!("../generated/stage-bridge.js");
const OAUTH_HOSTS: &[&str] = &["passport.bilibili.com", "accounts.google.com", "id.twitch.tv"];
const REQUEST_DEDUP_MAX: usize = 64;
const REQUEST_DEDUP_TTL: Duration = Duration::from_secs(60);
const MAIN_THREAD_DISPATCH_TIMEOUT: Duration = Duration::from_millis(2_500);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateSnapshot {
    pub current_url: String,
    pub last_url: String,
    pub is_local_stage: bool,
    pub click_through: bool,
    pub pure_mode: bool,
    pub cursor_dodge: bool,
    pub edge_snap: bool,
    pub minimize_to_tray: bool,
    pub boss_pause_media: bool,
    pub drawer_open: bool,
    pub visible: bool,
    pub opacity: f64,
    pub dodge_opacity: f64,
    pub hotkeys: HotkeyMap,
    pub hotkey_warnings: Vec<String>,
    /// True when `127.0.0.1:17892` could not be bound on startup.
    pub handoff_port_conflict: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingInfo {
    pub paired: bool,
    pub token: String,
    pub port_conflict: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub opacity: Option<f64>,
    pub dodge_opacity: Option<f64>,
    pub cursor_dodge: Option<bool>,
    pub pure_mode: Option<bool>,
    pub edge_snap: Option<bool>,
    pub minimize_to_tray: Option<bool>,
    pub boss_pause_media: Option<bool>,
}

#[derive(Debug, Clone)]
struct PendingSeek {
    target_url: String,
    seconds: u32,
    nav_gen: u64,
    navigation_id: Option<u64>,
}

struct DedupEntry {
    id: String,
    seen_at: Instant,
    cookies_applied: bool,
}

#[derive(Default)]
struct RequestDeduper {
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
    fn record_deeplink(&mut self, request_id: Option<&str>) -> bool {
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
    fn record_http_handoff(&mut self, request_id: Option<&str>, has_cookies: bool) -> bool {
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
struct SlotSuspendState {
    suspended: bool,
    suspending: bool,
    gen: u64,
}

#[derive(Clone, Copy)]
enum WebviewSlot {
    Chrome,
    Stage,
}

struct RuntimeState {
    config: GhostConfig,
    config_path: PathBuf,
    pairing_token_path: PathBuf,
    current_url: String,
    is_local_stage: bool,
    click_through: bool,
    drawer_open: bool,
    visible: bool,
    visibility_seq: u64,
    chrome_suspend: SlotSuspendState,
    stage_suspend: SlotSuspendState,
    nav_gen: u64,
    pending_seek: Option<PendingSeek>,
    deduper: RequestDeduper,
    hotkey_warnings: Vec<String>,
    handoff_port_conflict: bool,
}

impl RuntimeState {
    fn slot_suspend_mut(&mut self, slot: WebviewSlot) -> &mut SlotSuspendState {
        match slot {
            WebviewSlot::Chrome => &mut self.chrome_suspend,
            WebviewSlot::Stage => &mut self.stage_suspend,
        }
    }
}

struct AppState {
    runtime: Mutex<RuntimeState>,
    overlay: OverlayEngine,
    handoff_auth: HandoffAuth,
    snapping: AtomicBool,
    geometry_seq: AtomicU64,
}

impl AppState {
    fn snapshot(&self) -> AppStateSnapshot {
        let rt = self.runtime.lock().expect("runtime lock");
        AppStateSnapshot {
            current_url: rt.current_url.clone(),
            last_url: rt.config.last_url.clone(),
            is_local_stage: rt.is_local_stage,
            click_through: rt.click_through,
            pure_mode: rt.config.pure_mode,
            cursor_dodge: rt.config.cursor_dodge,
            edge_snap: rt.config.edge_snap,
            minimize_to_tray: rt.config.minimize_to_tray,
            boss_pause_media: rt.config.boss_pause_media,
            drawer_open: rt.drawer_open,
            visible: rt.visible,
            opacity: rt.config.opacity,
            dodge_opacity: rt.config.dodge_opacity,
            hotkeys: rt.config.hotkeys.clone(),
            hotkey_warnings: rt.hotkey_warnings.clone(),
            handoff_port_conflict: rt.handoff_port_conflict,
        }
    }

    fn overlay_control(&self) -> OverlayControl {
        let rt = self.runtime.lock().expect("runtime lock");
        OverlayControl {
            click_through: rt.click_through,
            cursor_dodge: rt.config.cursor_dodge,
            opacity: rt.config.opacity,
            dodge_opacity: rt.config.dodge_opacity,
            dodge_padding_px: rt.config.dodge_padding_px,
            visible: rt.visible,
        }
    }

    fn save_config(&self) {
        if let Ok(rt) = self.runtime.lock() {
            let _ = rt.config.save_to_path(&rt.config_path);
        }
    }
}

fn urls_match_for_seek(expected: &str, actual: &str) -> bool {
    let Ok(exp) = Url::parse(expected) else {
        return false;
    };
    let Ok(act) = Url::parse(actual) else {
        return false;
    };
    exp.scheme() == act.scheme()
        && exp.host_str() == act.host_str()
        && exp.port_or_known_default() == act.port_or_known_default()
        && exp.path() == act.path()
}

fn run_on_main_sync<T, F>(app: &AppHandle, work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&AppHandle) -> T + Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::sync_channel::<T>(1);
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let result = work(&handle);
        let _ = tx.send(result);
    })
    .map_err(|_| "操作分发失败，请稍后重试。".to_string())?;
    rx.recv_timeout(MAIN_THREAD_DISPATCH_TIMEOUT)
        .map_err(|_| "操作响应超时，请稍后重试。".to_string())
}

fn emit_state(app: &AppHandle) {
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

fn request_slot_suspend(app: &AppHandle, slot: WebviewSlot, webview: &tauri::Webview) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let suspend_gen = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let slot_state = rt.slot_suspend_mut(slot);
        if slot_state.suspended || slot_state.suspending {
            None
        } else {
            slot_state.suspending = true;
            slot_state.gen = slot_state.gen.wrapping_add(1);
            Some(slot_state.gen)
        }
    };

    let Some(gen) = suspend_gen else {
        let _ = webview.hide();
        return;
    };

    let app_cb = app.clone();
    suspend_webview(webview, move |succeeded| {
        let app_main = app_cb.clone();
        let _ = app_cb.run_on_main_thread(move || {
            let Some(state) = app_main.try_state::<AppState>() else {
                return;
            };
            let mut rt = state.runtime.lock().expect("runtime lock");
            let slot_state = rt.slot_suspend_mut(slot);
            if slot_state.gen == gen {
                slot_state.suspending = false;
                slot_state.suspended = succeeded;
            }
        });
    });
}

fn request_slot_resume(
    app: &AppHandle,
    slot: WebviewSlot,
    webview: &tauri::Webview,
    keep_low_memory: bool,
) {
    let Some(state) = app.try_state::<AppState>() else {
        let _ = webview.show();
        return;
    };
    let should_resume = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let slot_state = rt.slot_suspend_mut(slot);
        slot_state.gen = slot_state.gen.wrapping_add(1);
        let was_active = slot_state.suspended || slot_state.suspending;
        slot_state.suspended = false;
        slot_state.suspending = false;
        was_active
    };

    if should_resume {
        resume_webview(webview, keep_low_memory, true);
    } else {
        let _ = webview.show();
    }
}

/// Must run strictly on the main thread.
fn sync_dual_webview_layout(app: &AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(inner_size) = window.inner_size() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let logical_size = inner_size.to_logical::<f64>(scale);
    let (visible, mode) = {
        let rt = state.runtime.lock().expect("runtime lock");
        let mode = if rt.click_through {
            LayoutMode::GhostLocked
        } else if rt.drawer_open {
            LayoutMode::DrawerExpanded
        } else {
            LayoutMode::Interactive
        };
        (rt.visible, mode)
    };
    let layout = compute_dual_layout(logical_size.width, logical_size.height, mode);

    if let Some(chrome) = app.get_webview(CHROME_WEBVIEW_LABEL) {
        if layout.chrome.height <= 0.0 || !visible {
            request_slot_suspend(app, WebviewSlot::Chrome, &chrome);
        } else {
            let _ = chrome.set_position(LogicalPosition::new(layout.chrome.x, layout.chrome.y));
            let _ = chrome.set_size(LogicalSize::new(layout.chrome.width, layout.chrome.height));
            request_slot_resume(app, WebviewSlot::Chrome, &chrome, true);
        }
    }
    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        if layout.stage.height <= 0.0 {
            let _ = stage.hide();
        } else if visible {
            let _ = stage.set_position(LogicalPosition::new(layout.stage.x, layout.stage.y));
            let _ = stage.set_size(LogicalSize::new(layout.stage.width, layout.stage.height));
            request_slot_resume(app, WebviewSlot::Stage, &stage, false);
        }
    }
}

fn eval_stage(app: &AppHandle, js: &str) {
    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        let _ = stage.eval(js);
    }
}

fn show_stage_toast(app: &AppHandle, message: &str) {
    let escaped = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".into());
    eval_stage(
        app,
        &format!("window.__GHOST_TV__ && window.__GHOST_TV__.showToast({escaped});"),
    );
}

fn sync_stage_pure_mode(app: &AppHandle, enabled: bool, silent: bool) {
    let flag = if enabled { "true" } else { "false" };
    let silent_flag = if silent { "true" } else { "false" };
    eval_stage(
        app,
        &format!(
            "window.__GHOST_TV_PURE_PREF__ = {flag}; if (window.__GHOST_TV__) {{ window.__GHOST_TV__.setPureMode({flag}, {silent_flag}); }}"
        ),
    );
}

/// Must run strictly on the main thread.
fn apply_click_through(app: &AppHandle, enabled: bool, show_toast_if_changed: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let (changed, unlock_combo) = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let changed = rt.click_through != enabled;
        rt.click_through = enabled;
        if enabled {
            rt.drawer_open = false;
        }
        (changed, rt.config.hotkeys.toggle_click_through.clone())
    };

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        state.overlay.update_control(&window, state.overlay_control());
    }
    sync_dual_webview_layout(app);
    emit_state(app);

    if show_toast_if_changed && changed {
        if enabled {
            if unlock_combo.trim().is_empty() {
                show_stage_toast(app, "Ghost Locked (use tray menu to unlock)");
            } else {
                show_stage_toast(app, &format!("Ghost Locked ({unlock_combo} to unlock)"));
            }
        } else {
            show_stage_toast(app, "Interactive Mode");
        }
    }
}

/// Must run strictly on the main thread.
fn show_main_window(app: &AppHandle, resume_boss_media: bool) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Some(state) = app.try_state::<AppState>() else {
        let _ = window.unminimize();
        let _ = window.show();
        return;
    };

    let (was_hidden, boss_pause_media, should_resume_chrome) = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let was_hidden = !rt.visible;
        rt.visible = true;
        // Cancel any pending delayed stage suspend queued during hide.
        rt.visibility_seq = rt.visibility_seq.wrapping_add(1);
        let should_resume_chrome = !rt.click_through;
        (was_hidden, rt.config.boss_pause_media, should_resume_chrome)
    };

    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        request_slot_resume(app, WebviewSlot::Stage, &stage, false);
    }
    if should_resume_chrome {
        if let Some(chrome) = app.get_webview(CHROME_WEBVIEW_LABEL) {
            request_slot_resume(app, WebviewSlot::Chrome, &chrome, true);
        }
    }

    let _ = window.unminimize();
    let _ = window.show();

    if resume_boss_media && was_hidden && boss_pause_media {
        eval_stage(
            app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.resumeFromBoss();",
        );
    }

    state.overlay.update_control(&window, state.overlay_control());
    sync_dual_webview_layout(app);
    emit_state(app);
}

/// Must run strictly on the main thread.
fn hide_main_window(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };

    // Only advance visibility_seq on an actual visible -> hidden transition so repeated hide calls
    // cannot cancel an already-scheduled stage suspend task.
    let Some((seq, boss_pause_media)) = ({
        let mut rt = state.runtime.lock().expect("runtime lock");
        if !rt.visible {
            None
        } else {
            rt.visible = false;
            rt.visibility_seq = rt.visibility_seq.wrapping_add(1);
            Some((rt.visibility_seq, rt.config.boss_pause_media))
        }
    }) else {
        return;
    };

    if boss_pause_media {
        eval_stage(
            app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.pauseForBoss();",
        );
    }
    if let Some(chrome) = app.get_webview(CHROME_WEBVIEW_LABEL) {
        request_slot_suspend(app, WebviewSlot::Chrome, &chrome);
    }
    let _ = window.hide();
    state.overlay.update_control(&window, state.overlay_control());
    emit_state(app);

    if boss_pause_media {
        let handle = app.clone();
        std::thread::spawn(move || {
            // Give pauseForBoss() time to run in JS before requesting WebView2 suspension.
            std::thread::sleep(Duration::from_millis(150));
            let app_for_main = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let Some(state) = app_for_main.try_state::<AppState>() else {
                    return;
                };
                let should_suspend = {
                    let rt = state.runtime.lock().expect("runtime lock");
                    rt.visibility_seq == seq && !rt.visible && rt.config.boss_pause_media
                };
                if should_suspend {
                    if let Some(stage) = app_for_main.get_webview(STAGE_WEBVIEW_LABEL) {
                        request_slot_suspend(&app_for_main, WebviewSlot::Stage, &stage);
                    }
                }
            });
        });
    }
}

fn toggle_boss_visibility(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let is_visible = state.runtime.lock().expect("runtime lock").visible;
    if is_visible {
        hide_main_window(app);
    } else {
        show_main_window(app, true);
    }
}

/// Must run strictly on the main thread.
fn navigate_stage_on_main(app: &AppHandle, url: String) -> Result<AppStateSnapshot, String> {
    let trimmed = url.trim();
    let state = app.state::<AppState>();

    if trimmed.is_empty() || trimmed == "ghosttv://home" {
        let target = local_stage_url();
        {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.nav_gen = rt.nav_gen.wrapping_add(1);
            rt.pending_seek = None;
        }
        if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
            stage
                .navigate(target)
                .map_err(|_| "Could not load the GhostTV home screen.".to_string())?;
        }
        {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.current_url = "ghosttv://home".into();
            rt.is_local_stage = true;
            rt.drawer_open = false;
        }
        sync_dual_webview_layout(app);
        emit_state(app);
        return Ok(state.snapshot());
    }

    let parsed = Url::parse(trimmed)
        .map_err(|_| "Please enter a valid http:// or https:// address.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Only HTTP and HTTPS video links are supported.".into());
    }

    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.nav_gen = rt.nav_gen.wrapping_add(1);
        rt.pending_seek = None;
    }

    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        stage
            .navigate(parsed.clone())
            .map_err(|_| "Failed to open this video page.".to_string())?;
    }

    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.current_url = parsed.to_string();
        rt.config.last_url = parsed.to_string();
        rt.is_local_stage = false;
        rt.drawer_open = false;
    }
    state.save_config();
    sync_dual_webview_layout(app);
    emit_state(app);
    Ok(state.snapshot())
}

/// Must run strictly on the main thread.
fn apply_deep_link(
    app: &AppHandle,
    req: DeepLinkRequest,
    toast: Option<&str>,
    dedup_deeplink: bool,
) -> Result<AppStateSnapshot, String> {
    let parsed = Url::parse(&req.url)
        .map_err(|_| "Please enter a valid http:// or https:// address.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Only HTTP and HTTPS video links are supported.".into());
    }

    let state = app.state::<AppState>();
    if dedup_deeplink {
        let mut rt = state.runtime.lock().expect("runtime lock");
        if rt.deduper.record_deeplink(req.request_id.as_deref()) {
            return Ok(state.snapshot());
        }
    }

    show_main_window(app, false);

    if let Some(message) = toast {
        show_stage_toast(app, message);
    }

    let url_str = parsed.to_string();
    let nav_gen = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.nav_gen = rt.nav_gen.wrapping_add(1);
        let gen = rt.nav_gen;
        rt.pending_seek = req.start_seconds.map(|seconds| PendingSeek {
            target_url: url_str.clone(),
            seconds,
            nav_gen: gen,
            navigation_id: None,
        });
        gen
    };

    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        if stage.navigate(parsed).is_err() {
            if let Ok(mut rt) = state.runtime.lock() {
                if rt.pending_seek.as_ref().is_some_and(|p| p.nav_gen == nav_gen) {
                    rt.pending_seek = None;
                }
            }
            return Err("Failed to open this video page.".to_string());
        }
    }

    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.visible = true;
        rt.current_url = url_str.clone();
        rt.config.last_url = url_str;
        rt.is_local_stage = false;
        rt.drawer_open = false;
    }
    state.save_config();

    // Explicitly apply target lock state even when false so switching to window mode unlocks Ghost.
    apply_click_through(app, req.auto_ghost, true);

    Ok(state.snapshot())
}

fn apply_handoff(
    app: &AppHandle,
    handoff: ghost_core::session::ValidatedHandoff,
) -> Result<handoff::HandoffOutcome, String> {
    let parsed = Url::parse(&handoff.url)
        .map_err(|_| "Please enter a valid http:// or https:// address.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Only HTTP and HTTPS video links are supported.".into());
    }

    let has_cookies = !handoff.cookies.is_empty();
    let is_duplicate = {
        let state = app.state::<AppState>();
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.deduper
            .record_http_handoff(handoff.request_id.as_deref(), has_cookies)
    };
    if is_duplicate {
        return Ok(handoff::duplicate_outcome());
    }

    let cookies_rejected = handoff.cookies_rejected;
    let url_str = parsed.to_string();
    let req = DeepLinkRequest {
        url: url_str.clone(),
        start_seconds: handoff.start_seconds,
        auto_ghost: handoff.auto_ghost,
        request_id: handoff.request_id,
    };

    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelled_main = Arc::clone(&cancelled);

    #[cfg(windows)]
    if has_cookies {
        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(usize, usize), String>>(1);
        let tx_err = tx.clone();
        let handle = app.clone();
        let cookies = handoff.cookies;
        let run_res = app.run_on_main_thread(move || {
            if cancelled_main.load(Ordering::Acquire) {
                return;
            }
            show_main_window(&handle, false);

            let Some(stage) = handle.get_webview(STAGE_WEBVIEW_LABEL) else {
                let _ = tx.send(Err("Stage webview unavailable.".into()));
                return;
            };

            let current_url = stage.url().ok().map(|u| u.to_string());
            let state = handle.state::<AppState>();
            let nav_gen = {
                let mut rt = state.runtime.lock().expect("runtime lock");
                rt.visible = true;
                rt.current_url = url_str.clone();
                rt.config.last_url = url_str.clone();
                rt.is_local_stage = false;
                rt.drawer_open = false;
                rt.nav_gen = rt.nav_gen.wrapping_add(1);
                let gen = rt.nav_gen;
                rt.pending_seek = req.start_seconds.map(|seconds| PendingSeek {
                    target_url: url_str.clone(),
                    seconds,
                    nav_gen: gen,
                    navigation_id: None,
                });
                gen
            };
            state.save_config();

            let (inner_tx, inner_rx) =
                std::sync::mpsc::sync_channel::<Result<(usize, usize), String>>(1);
            handoff::enqueue_cookies_and_navigate(
                &stage,
                current_url,
                url_str,
                cookies,
                inner_tx,
            );
            // Forward inner result immediately without blocking the main thread.
            let handle_cleanup = handle.clone();
            let tx_forward = tx.clone();
            std::thread::spawn(move || {
                let res = inner_rx
                    .recv_timeout(handoff::DISPATCH_TIMEOUT)
                    .unwrap_or_else(|_| Err("Timed out waiting for WebView2 handoff.".into()));
                if res.is_err() {
                    if let Some(st) = handle_cleanup.try_state::<AppState>() {
                        if let Ok(mut rt) = st.runtime.lock() {
                            if rt.pending_seek.as_ref().is_some_and(|p| p.nav_gen == nav_gen) {
                                rt.pending_seek = None;
                            }
                        }
                    }
                }
                let _ = tx_forward.send(res);
            });

            apply_click_through(&handle, req.auto_ghost, true);
        });

        if run_res.is_err() {
            let _ = tx_err.send(Err("Failed to dispatch handoff.".into()));
        }

        let (applied, failed) = match rx.recv_timeout(handoff::DISPATCH_TIMEOUT) {
            Ok(Ok(counts)) => counts,
            Ok(Err(err)) => return Err(err),
            Err(_) => {
                cancelled.store(true, Ordering::Release);
                return Err("Timed out waiting for WebView2 handoff.".to_string());
            }
        };

        return Ok(handoff::HandoffOutcome {
            cookies_applied: applied,
            cookies_rejected,
            cookies_failed: failed,
            duplicate: false,
        });
    }

    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
    let handle = app.clone();
    #[cfg(not(windows))]
    let skipped = handoff.cookies.len();
    #[cfg(windows)]
    let skipped = 0usize;

    app.run_on_main_thread(move || {
        if cancelled_main.load(Ordering::Acquire) {
            return;
        }
        let res = apply_deep_link(&handle, req, None, false).map(|_| ());
        let _ = tx.send(res);
    })
    .map_err(|_| "Failed to dispatch handoff.".to_string())?;

    match rx.recv_timeout(MAIN_THREAD_DISPATCH_TIMEOUT) {
        Ok(Ok(())) => Ok(handoff::HandoffOutcome {
            cookies_applied: 0,
            cookies_rejected: cookies_rejected + skipped,
            cookies_failed: 0,
            duplicate: false,
        }),
        Ok(Err(err)) => Err(err),
        Err(_) => {
            cancelled.store(true, Ordering::Release);
            Err("Timed out waiting for handoff.".to_string())
        }
    }
}

/// Must run strictly on the main thread.
fn open_from_clipboard(app: &AppHandle) -> Result<AppStateSnapshot, String> {
    let raw = app.clipboard().read_text().unwrap_or_default();
    let request = parse_deep_link(&raw).or_else(|| {
        resolve_clipboard_input(&raw).map(|url| DeepLinkRequest {
            url,
            start_seconds: None,
            auto_ghost: false,
            request_id: None,
        })
    });

    match request {
        Some(req) => apply_deep_link(app, req, Some("Opening from clipboard"), true),
        None => {
            show_stage_toast(app, "No video link in clipboard");
            Err("剪贴板中未检测到可播放的视频链接，请先复制 B站 / YouTube / Twitch 链接或 BV 号。".into())
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn handle_single_instance(app: &AppHandle, args: Vec<String>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(req) = extract_deep_link_from_args(&args) {
            let _ = apply_deep_link(&handle, req, None, true);
            return;
        }
        show_main_window(&handle, true);
    });
}

fn adjust_opacity(app: &AppHandle, delta: f64) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let next_opacity = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.config.opacity = step_opacity(rt.config.opacity, delta);
        rt.config.dodge_opacity = rt.config.dodge_opacity.min(rt.config.opacity);
        rt.config.opacity
    };

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        state.overlay.update_control(&window, state.overlay_control());
    }
    state.save_config();
    emit_state(app);
    show_stage_toast(
        app,
        &format!("Opacity {}%", (next_opacity * 100.0).round() as i32),
    );
}

fn handle_hotkey(app: &AppHandle, action: HotkeyAction) {
    match action {
        HotkeyAction::ToggleClickThrough => {
            if let Some(state) = app.try_state::<AppState>() {
                let next = !state.runtime.lock().expect("runtime lock").click_through;
                apply_click_through(app, next, true);
            }
        }
        HotkeyAction::BossKey => toggle_boss_visibility(app),
        HotkeyAction::PlayPause => {
            eval_stage(app, "window.__GHOST_TV__ && window.__GHOST_TV__.playPause();");
        }
        HotkeyAction::SeekBackward => {
            eval_stage(app, "window.__GHOST_TV__ && window.__GHOST_TV__.seek(-10);");
        }
        HotkeyAction::SeekForward => {
            eval_stage(app, "window.__GHOST_TV__ && window.__GHOST_TV__.seek(10);");
        }
        HotkeyAction::OpacityUp => adjust_opacity(app, 0.10),
        HotkeyAction::OpacityDown => adjust_opacity(app, -0.10),
        HotkeyAction::TogglePureMode => {
            if let Some(state) = app.try_state::<AppState>() {
                let next = {
                    let mut rt = state.runtime.lock().expect("runtime lock");
                    rt.config.pure_mode = !rt.config.pure_mode;
                    rt.config.pure_mode
                };
                state.save_config();
                sync_stage_pure_mode(app, next, false);
                emit_state(app);
            }
        }
        HotkeyAction::ToggleDanmaku => {
            eval_stage(app, "window.__GHOST_TV__ && window.__GHOST_TV__.toggleDanmaku();");
        }
        HotkeyAction::ToggleMute => {
            eval_stage(app, "window.__GHOST_TV__ && window.__GHOST_TV__.toggleMute();");
        }
        HotkeyAction::PlayClipboard => {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = open_from_clipboard(&handle);
            });
        }
    }
}

fn local_stage_url() -> Url {
    #[cfg(debug_assertions)]
    {
        Url::parse("http://localhost:1420/player.html").expect("valid dev stage url")
    }
    #[cfg(not(debug_assertions))]
    {
        #[cfg(windows)]
        {
            Url::parse("http://tauri.localhost/player.html").expect("valid windows stage url")
        }
        #[cfg(not(windows))]
        {
            Url::parse("tauri://localhost/player.html").expect("valid stage url")
        }
    }
}

fn is_local_stage_url(url: &Url) -> bool {
    url.path().ends_with("/player.html")
        && matches!(
            url.host_str(),
            Some("localhost") | Some("tauri.localhost") | Some("127.0.0.1")
        )
}

#[cfg(windows)]
fn attach_stage_navigation_handlers(app: &AppHandle, stage: &tauri::Webview) {
    use webview2_com::{
        take_pwstr, NavigationCompletedEventHandler, NavigationStartingEventHandler,
    };
    use windows::core::{BOOL, PWSTR};

    let app_start = app.clone();
    let app_complete = app.clone();
    let _ = stage.with_webview(move |platform| {
        let controller = platform.controller();
        let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
            return;
        };

        let mut start_token: i64 = 0;
        let start_handler = NavigationStartingEventHandler::create(Box::new(move |_wv, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut nav_id: u64 = 0;
            if unsafe { args.NavigationId(&mut nav_id) }.is_err() {
                return Ok(());
            }
            if let Some(state) = app_start.try_state::<AppState>() {
                if let Ok(mut rt) = state.runtime.lock() {
                    if let Some(ref mut pending) = rt.pending_seek {
                        if pending.navigation_id.is_none() {
                            pending.navigation_id = Some(nav_id);
                        } else if pending.navigation_id != Some(nav_id) {
                            rt.pending_seek = None;
                        }
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_NavigationStarting(&start_handler, &mut start_token);
        }

        let mut complete_token: i64 = 0;
        let complete_handler =
            NavigationCompletedEventHandler::create(Box::new(move |wv, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut nav_id: u64 = 0;
                let mut is_success = BOOL(0);
                if unsafe { args.NavigationId(&mut nav_id) }.is_err()
                    || unsafe { args.IsSuccess(&mut is_success) }.is_err()
                {
                    return Ok(());
                }
                let source_url = wv
                    .and_then(|core_wv| {
                        let mut ptr = PWSTR::null();
                        unsafe { core_wv.Source(&mut ptr) }.ok()?;
                        Some(take_pwstr(ptr))
                    })
                    .unwrap_or_default();

                let seek_to_run = if let Some(state) = app_complete.try_state::<AppState>() {
                    if let Ok(mut rt) = state.runtime.lock() {
                        let matched = rt.pending_seek.as_ref().is_some_and(|pending| {
                            pending.navigation_id == Some(nav_id)
                                || (pending.navigation_id.is_none()
                                    && urls_match_for_seek(&pending.target_url, &source_url))
                        });
                        if matched {
                            let consumed = rt.pending_seek.take();
                            if is_success.as_bool() {
                                consumed.map(|p| p.seconds)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Some(secs) = seek_to_run {
                    eval_stage(
                        &app_complete,
                        &format!(
                            "window.__GHOST_TV_PENDING_SEEK__ = {secs}; window.__GHOST_TV__ && window.__GHOST_TV__.seekTo({secs});"
                        ),
                    );
                }
                Ok(())
            }));
        unsafe {
            let _ = core.add_NavigationCompleted(&complete_handler, &mut complete_token);
        }
    });
}

fn schedule_geometry_settle(app: &AppHandle, allow_snap: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let seq = state.geometry_seq.fetch_add(1, Ordering::Relaxed) + 1;
    let handle = app.clone();

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(180));
        let Some(state) = handle.try_state::<AppState>() else {
            return;
        };
        if state.geometry_seq.load(Ordering::Relaxed) != seq {
            return;
        }
        let app_for_main = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let Some(win) = app_for_main.get_window(MAIN_WINDOW_LABEL) else {
                return;
            };
            let Some(state) = app_for_main.try_state::<AppState>() else {
                return;
            };
            let (edge_snap, threshold) = {
                let rt = state.runtime.lock().expect("runtime lock");
                (rt.config.edge_snap, rt.config.snap_threshold_px)
            };

            let Ok(mut pos) = win.outer_position() else {
                return;
            };
            let Ok(outer_size) = win.outer_size() else {
                return;
            };
            let Ok(inner_size) = win.inner_size() else {
                return;
            };

            if allow_snap && edge_snap && !state.snapping.load(Ordering::Relaxed) {
                if let Ok(Some(monitor)) = win.current_monitor() {
                    let work = monitor.work_area();
                    let win_rect = IntRect {
                        x: pos.x,
                        y: pos.y,
                        width: outer_size.width as i32,
                        height: outer_size.height as i32,
                    };
                    let mon_rect = IntRect {
                        x: work.position.x,
                        y: work.position.y,
                        width: work.size.width as i32,
                        height: work.size.height as i32,
                    };
                    if let Some((sx, sy)) = snap_window_to_monitor(win_rect, mon_rect, threshold, 8)
                    {
                        state.snapping.store(true, Ordering::Relaxed);
                        let _ = win.set_position(PhysicalPosition::new(sx, sy));
                        state.snapping.store(false, Ordering::Relaxed);
                        pos = PhysicalPosition::new(sx, sy);
                    }
                }
            }

            let scale = win.scale_factor().unwrap_or(1.0);
            let logical_size = inner_size.to_logical::<f64>(scale);
            {
                let mut rt = state.runtime.lock().expect("runtime lock");
                rt.config.geometry.x = Some((pos.x as f64 / scale).round() as i32);
                rt.config.geometry.y = Some((pos.y as f64 / scale).round() as i32);
                rt.config.geometry.width = logical_size.width.max(MIN_WINDOW_WIDTH);
                rt.config.geometry.height = logical_size.height.max(MIN_WINDOW_HEIGHT);
            }
            state.save_config();
        });
    });
}

fn reset_window_position(app: &AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let _ = window.set_size(LogicalSize::new(560.0, 355.0));
    let _ = window.set_position(LogicalPosition::new(80.0, 80.0));
    if let Some(state) = app.try_state::<AppState>() {
        {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.config.geometry.x = Some(80);
            rt.config.geometry.y = Some(80);
            rt.config.geometry.width = 560.0;
            rt.config.geometry.height = 355.0;
        }
        state.save_config();
    }
    show_main_window(app, true);
}

#[tauri::command]
fn get_state(state: tauri::State<'_, AppState>) -> AppStateSnapshot {
    state.snapshot()
}

#[tauri::command]
async fn navigate_stage(app: AppHandle, url: String) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, move |handle| navigate_stage_on_main(handle, url))?
}

#[tauri::command]
async fn play_from_clipboard(app: AppHandle) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, open_from_clipboard)?
}

#[tauri::command]
fn set_click_through(app: AppHandle, enabled: bool) -> AppStateSnapshot {
    apply_click_through(&app, enabled, true);
    app.state::<AppState>().snapshot()
}

#[tauri::command]
fn set_drawer_open(app: AppHandle, open: bool) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.drawer_open = open && !rt.click_through;
    }
    sync_dual_webview_layout(&app);
    emit_state(&app);
    state.snapshot()
}

#[tauri::command]
fn update_settings(app: AppHandle, patch: SettingsPatch) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let pure_changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let prev_pure = rt.config.pure_mode;
        if let Some(v) = patch.opacity {
            rt.config.opacity = v;
        }
        if let Some(v) = patch.dodge_opacity {
            rt.config.dodge_opacity = v;
        }
        if let Some(v) = patch.cursor_dodge {
            rt.config.cursor_dodge = v;
        }
        if let Some(v) = patch.pure_mode {
            rt.config.pure_mode = v;
        }
        if let Some(v) = patch.edge_snap {
            rt.config.edge_snap = v;
        }
        if let Some(v) = patch.minimize_to_tray {
            rt.config.minimize_to_tray = v;
        }
        if let Some(v) = patch.boss_pause_media {
            rt.config.boss_pause_media = v;
        }
        rt.config = rt.config.clone().sanitized();
        if prev_pure != rt.config.pure_mode {
            Some(rt.config.pure_mode)
        } else {
            None
        }
    };

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        state.overlay.update_control(&window, state.overlay_control());
    }
    if let Some(pure_mode) = pure_changed {
        sync_stage_pure_mode(&app, pure_mode, false);
    }
    state.save_config();
    emit_state(&app);
    state.snapshot()
}

#[tauri::command]
async fn update_hotkeys(app: AppHandle, hotkeys: HotkeyMap) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, move |handle| {
        let sanitized = hotkeys.sanitized();
        let state = handle.state::<AppState>();
        let warnings = handle
            .state::<HotkeyRegistry>()
            .register_all(handle, &sanitized);
        {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.config.hotkeys = sanitized;
            rt.hotkey_warnings = warnings;
        }
        state.save_config();
        emit_state(handle);
        Ok(state.snapshot())
    })?
}

#[tauri::command]
async fn reset_hotkeys(app: AppHandle) -> Result<AppStateSnapshot, String> {
    update_hotkeys(app, HotkeyMap::default()).await
}

#[tauri::command]
fn get_pairing_info(state: tauri::State<'_, AppState>) -> PairingInfo {
    let token = state.handoff_auth.token();
    let port_conflict = state
        .runtime
        .lock()
        .map(|rt| rt.handoff_port_conflict)
        .unwrap_or(false);
    PairingInfo {
        paired: !token.is_empty(),
        token,
        port_conflict,
    }
}

#[tauri::command]
fn regenerate_pairing_token(app: AppHandle) -> Result<PairingInfo, String> {
    let state = app.state::<AppState>();
    let (token_path, port_conflict) = {
        let rt = state.runtime.lock().expect("runtime lock");
        (rt.pairing_token_path.clone(), rt.handoff_port_conflict)
    };
    let next_token = handoff::regenerate_pairing_token(&token_path)
        .map_err(|_| "重新生成配对密钥失败，请检查本地应用目录权限。".to_string())?;
    state.handoff_auth.set_token(next_token.clone());
    extension_installer::sync_extension_pairing_if_installed(&app, &next_token);
    Ok(PairingInfo {
        paired: true,
        token: next_token,
        port_conflict,
    })
}

#[tauri::command]
fn stage_media_action(app: AppHandle, action: String) -> Result<(), String> {
    match action.as_str() {
        "playPause" => eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.playPause();"),
        "seekBack" => eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.seek(-10);"),
        "seekForward" => eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.seek(10);"),
        "toggleMute" => eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.toggleMute();"),
        "toggleDanmaku" => {
            eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.toggleDanmaku();")
        }
        "reload" => eval_stage(&app, "window.location.reload();"),
        "back" => eval_stage(&app, "window.history.back();"),
        _ => return Err("Unsupported playback action.".into()),
    }
    Ok(())
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    hide_main_window(&app);
}

#[tauri::command]
fn reset_position(app: AppHandle) {
    reset_window_position(&app);
}

#[tauri::command]
async fn install_browser_extension(
    app: AppHandle,
    browser: String,
) -> Result<extension_installer::ExtensionInstallResult, String> {
    let token = app.state::<AppState>().handoff_auth.token();
    extension_installer::install_browser_extension_impl(&app, &browser, &token)
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_show = MenuItemBuilder::with_id("toggle_show", "Show / Hide GhostTV").build(app)?;
    let toggle_ghost =
        MenuItemBuilder::with_id("toggle_ghost", "Toggle Ghost Click-Through").build(app)?;
    let toggle_pure = MenuItemBuilder::with_id("toggle_pure", "Toggle Pure TV Mode").build(app)?;
    let reset_pos = MenuItemBuilder::with_id("reset_pos", "Reset Window Position").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit GhostTV").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&toggle_show, &toggle_ghost, &toggle_pure, &reset_pos])
        .separator()
        .item(&quit)
        .build()?;

    let mut tray_builder = TrayIconBuilder::with_id("ghost-tv-tray")
        .tooltip("GhostTV — Floating Mini-TV")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle_show" => toggle_boss_visibility(app),
            "toggle_ghost" => handle_hotkey(app, HotkeyAction::ToggleClickThrough),
            "toggle_pure" => handle_hotkey(app, HotkeyAction::TogglePureMode),
            "reset_pos" => reset_window_position(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle(), true);
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray_builder = tray_builder.icon(icon.clone());
    }

    tray_builder.build(app)?;
    Ok(())
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        handle_single_instance(app, args);
    }));

    builder
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(HotkeyRegistry::default())
        .plugin(hotkeys::build_plugin(handle_hotkey))
        .setup(|app| {
            protocol::register_url_protocol();

            let initial_deep_link = extract_deep_link_from_args(std::env::args().skip(1));
            let initial_external_url = initial_deep_link.as_ref().and_then(|req| {
                Url::parse(&req.url)
                    .ok()
                    .filter(|u| u.scheme() == "http" || u.scheme() == "https")
            });

            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("ghost-tv"));
            let config_path = config_dir.join("config.json");
            let mut config = GhostConfig::load_from_path(&config_path);

            let local_data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("ghost-tv"));
            let pairing_token_path = local_data_dir.join("handoff-pairing.json");
            let pairing_token =
                handoff::load_or_create_pairing_token(&pairing_token_path).unwrap_or_default();
            let handoff_auth = HandoffAuth::new(pairing_token.clone());

            let mut deduper = RequestDeduper::default();
            let (
                stage_webview_url,
                initial_current_url,
                initial_is_local,
                initial_pending_seek,
                initial_auto_ghost,
            ) = if let Some(ext_url) = initial_external_url {
                let url_str = ext_url.to_string();
                config.last_url = url_str.clone();
                let _ = config.save_to_path(&config_path);
                let req_id = initial_deep_link
                    .as_ref()
                    .and_then(|r| r.request_id.as_deref());
                let _ = deduper.record_deeplink(req_id);
                let seek = initial_deep_link
                    .as_ref()
                    .and_then(|r| r.start_seconds)
                    .map(|seconds| PendingSeek {
                        target_url: url_str.clone(),
                        seconds,
                        nav_gen: 1,
                        navigation_id: None,
                    });
                let auto_ghost = initial_deep_link.as_ref().is_some_and(|r| r.auto_ghost);
                (
                    WebviewUrl::External(ext_url),
                    url_str,
                    false,
                    seek,
                    auto_ghost,
                )
            } else {
                (
                    WebviewUrl::App("player.html".into()),
                    "ghosttv://home".into(),
                    true,
                    None,
                    false,
                )
            };

            let profile_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("ghost-tv"))
                .join("webview-profile");

            let mut win_builder = WindowBuilder::new(app, MAIN_WINDOW_LABEL)
                .title("GhostTV")
                .decorations(false)
                .always_on_top(true)
                .resizable(true)
                .inner_size(config.geometry.width, config.geometry.height)
                .min_inner_size(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT);

            if let (Some(x), Some(y)) = (config.geometry.x, config.geometry.y) {
                win_builder = win_builder.position(x as f64, y as f64);
            }

            let window = win_builder.build()?;
            let initial_layout = compute_dual_layout(
                config.geometry.width,
                config.geometry.height,
                LayoutMode::Interactive,
            );

            // Top sleek control bar webview (local app assets only).
            let chrome_builder = WebviewBuilder::new(
                CHROME_WEBVIEW_LABEL,
                WebviewUrl::App("index.html".into()),
            )
            .data_directory(profile_dir.clone());
            #[cfg(windows)]
            let chrome_builder = chrome_builder.additional_browser_args(WEBVIEW2_BROWSER_ARGS);
            let chrome_webview = window.add_child(
                chrome_builder,
                LogicalPosition::new(initial_layout.chrome.x, initial_layout.chrome.y),
                LogicalSize::new(initial_layout.chrome.width, initial_layout.chrome.height),
            )?;
            set_memory_usage_low(&chrome_webview, true);

            // Stage webview (local launcher/player + external video sites with isolated IPC)
            let app_for_new_win = app.handle().clone();
            let app_for_page_load = app.handle().clone();
            let stage_builder = WebviewBuilder::new(STAGE_WEBVIEW_LABEL, stage_webview_url)
                .data_directory(profile_dir);
            #[cfg(windows)]
            let stage_builder = stage_builder.additional_browser_args(WEBVIEW2_BROWSER_ARGS);
            let stage_builder = stage_builder
                .initialization_script(STAGE_BRIDGE_JS)
                .on_new_window(move |url, _features| {
                    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
                    if OAUTH_HOSTS.iter().any(|h| *h == host) {
                        return NewWindowResponse::Allow;
                    }
                    if url.scheme() == "http" || url.scheme() == "https" {
                        let handle = app_for_new_win.clone();
                        let _ = app_for_new_win.run_on_main_thread(move || {
                            if let Some(stage) = handle.get_webview(STAGE_WEBVIEW_LABEL) {
                                let _ = stage.navigate(url);
                            }
                        });
                    }
                    NewWindowResponse::Deny
                })
                .on_page_load(move |webview, payload| {
                    let url = payload.url();
                    let is_local = is_local_stage_url(url);
                    let is_http = url.scheme() == "http" || url.scheme() == "https";
                    let is_finished = matches!(payload.event(), PageLoadEvent::Finished);
                    let (pure_mode, pending_seek) =
                        if let Some(state) = app_for_page_load.try_state::<AppState>() {
                            let mut rt = state.runtime.lock().expect("runtime lock");
                            if is_local {
                                rt.current_url = "ghosttv://home".into();
                                rt.is_local_stage = true;
                            } else if is_http {
                                let url_str = url.to_string();
                                rt.current_url = url_str.clone();
                                rt.config.last_url = url_str;
                                rt.is_local_stage = false;
                                let _ = rt.config.save_to_path(&rt.config_path);
                            }
                            #[cfg(not(windows))]
                            let seek = if is_finished && !is_local && is_http {
                                let url_str = url.as_str();
                                if rt
                                    .pending_seek
                                    .as_ref()
                                    .is_some_and(|p| urls_match_for_seek(&p.target_url, url_str))
                                {
                                    rt.pending_seek.take().map(|p| p.seconds)
                                } else {
                                    None
                                }
                            } else {
                                None
                            };
                            #[cfg(windows)]
                            let seek: Option<u32> = None;
                            (rt.config.pure_mode, seek)
                        } else {
                            (true, None)
                        };

                    if is_finished {
                        let flag = if pure_mode { "true" } else { "false" };
                        let _ = webview.eval(format!(
                            "window.__GHOST_TV_PURE_PREF__ = {flag}; if (window.__GHOST_TV__) {{ window.__GHOST_TV__.setPureMode({flag}, true); }}"
                        ));
                        if let Some(secs) = pending_seek {
                            let _ = webview.eval(format!(
                                "window.__GHOST_TV_PENDING_SEEK__ = {secs}; window.__GHOST_TV__ && window.__GHOST_TV__.seekTo({secs});"
                            ));
                        }
                        emit_state(&app_for_page_load);
                    }
                });

            let stage_webview = window.add_child(
                stage_builder,
                LogicalPosition::new(initial_layout.stage.x, initial_layout.stage.y),
                LogicalSize::new(initial_layout.stage.width, initial_layout.stage.height),
            )?;
            #[cfg(windows)]
            attach_stage_navigation_handlers(app.handle(), &stage_webview);
            #[cfg(not(windows))]
            let _ = stage_webview;

            let initial_overlay = OverlayControl {
                click_through: false,
                cursor_dodge: config.cursor_dodge,
                opacity: config.opacity,
                dodge_opacity: config.dodge_opacity,
                dodge_padding_px: config.dodge_padding_px,
                visible: true,
            };
            let overlay = OverlayEngine::attach(&window, initial_overlay);

            let hotkey_warnings = app
                .state::<HotkeyRegistry>()
                .register_all(app.handle(), &config.hotkeys);

            let handoff_port_conflict =
                handoff::start_handoff_server(app.handle().clone(), handoff_auth.clone(), apply_handoff)
                    .is_err();

            if !pairing_token.is_empty() {
                extension_installer::sync_extension_pairing_if_installed(
                    app.handle(),
                    &pairing_token,
                );
            }

            app.manage(AppState {
                runtime: Mutex::new(RuntimeState {
                    config,
                    config_path,
                    pairing_token_path,
                    current_url: initial_current_url,
                    is_local_stage: initial_is_local,
                    click_through: false,
                    drawer_open: false,
                    visible: true,
                    visibility_seq: 0,
                    chrome_suspend: SlotSuspendState::default(),
                    stage_suspend: SlotSuspendState::default(),
                    nav_gen: 1,
                    pending_seek: initial_pending_seek,
                    deduper,
                    hotkey_warnings,
                    handoff_port_conflict,
                }),
                overlay,
                handoff_auth,
                snapping: AtomicBool::new(false),
                geometry_seq: AtomicU64::new(0),
            });

            setup_tray(app)?;

            if initial_auto_ghost {
                apply_click_through(app.handle(), true, true);
            }

            let app_for_events = app.handle().clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Resized(size) => {
                    if size.width == 0 || size.height == 0 {
                        return;
                    }
                    sync_dual_webview_layout(&app_for_events);
                    schedule_geometry_settle(&app_for_events, false);
                }
                WindowEvent::Moved(_) => {
                    if let Some(state) = app_for_events.try_state::<AppState>() {
                        if state.snapping.load(Ordering::Relaxed) {
                            return;
                        }
                    }
                    schedule_geometry_settle(&app_for_events, true);
                }
                WindowEvent::CloseRequested { api, .. } => {
                    if let Some(state) = app_for_events.try_state::<AppState>() {
                        let hide_to_tray =
                            state.runtime.lock().expect("runtime lock").config.minimize_to_tray;
                        if hide_to_tray {
                            api.prevent_close();
                            hide_window(app_for_events.clone());
                        }
                    }
                }
                _ => {}
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            navigate_stage,
            play_from_clipboard,
            set_click_through,
            set_drawer_open,
            update_settings,
            update_hotkeys,
            reset_hotkeys,
            get_pairing_info,
            regenerate_pairing_token,
            stage_media_action,
            hide_window,
            reset_position,
            install_browser_extension,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GhostTV");
}
