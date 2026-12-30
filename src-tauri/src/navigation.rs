use crate::handoff;
use crate::hotkeys::HotkeyAction;
use crate::i18n;
use crate::state::{
    emit_state, locale_of, AppState, AppStateSnapshot, PendingSeek, RequestDeduper,
    MAIN_THREAD_DISPATCH_TIMEOUT, STAGE_WEBVIEW_LABEL,
};
use crate::window_ops::{
    adjust_opacity, apply_click_through, cycle_window_corner, show_main_window,
    sync_dual_webview_layout, toggle_boss_visibility,
};
use ghost_core::config::{GhostConfig, Locale};
use ghost_core::deeplink::{
    parse_deep_link, resolve_clipboard_input, should_persist_last_url, DeepLinkRequest,
};
use ghost_core::library::{record_history, update_item_title};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, WebviewUrl};
use tauri_plugin_clipboard_manager::ClipboardExt;
use url::Url;

const OAUTH_HOSTS: &[&str] = &[
    "passport.bilibili.com",
    "accounts.google.com",
    "id.twitch.tv",
];

pub(crate) fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn record_config_visit(config: &mut GhostConfig, url_str: &str) -> bool {
    let mut changed = false;
    if should_persist_last_url(url_str) && config.last_url != url_str {
        config.last_url = url_str.to_string();
        changed = true;
    }
    if record_history(&mut config.history, url_str, None, now_unix_secs()) {
        changed = true;
    }
    changed
}

pub(crate) struct InitialStage {
    pub(crate) webview_url: WebviewUrl,
    pub(crate) current_url: String,
    pub(crate) is_local: bool,
    pub(crate) pending_seek: Option<PendingSeek>,
    pub(crate) auto_ghost: bool,
}

pub(crate) fn resolve_initial_stage(
    initial_deep_link: Option<DeepLinkRequest>,
    config: &mut GhostConfig,
    config_path: &Path,
    deduper: &mut RequestDeduper,
) -> InitialStage {
    let external_url = initial_deep_link.as_ref().and_then(|req| {
        Url::parse(&req.url)
            .ok()
            .filter(|u| u.scheme() == "http" || u.scheme() == "https")
    });

    if let Some(ext_url) = external_url {
        let url_str = ext_url.to_string();
        if record_config_visit(config, &url_str) {
            let _ = config.save_to_path(config_path);
        }
        let req_id = initial_deep_link
            .as_ref()
            .and_then(|r| r.request_id.as_deref());
        let _ = deduper.record_deeplink(req_id);
        let pending_seek = initial_deep_link
            .as_ref()
            .and_then(|r| r.start_seconds)
            .map(|seconds| PendingSeek {
                target_url: url_str.clone(),
                seconds,
                nav_gen: 1,
                navigation_id: None,
            });
        let auto_ghost = initial_deep_link.as_ref().is_some_and(|r| r.auto_ghost);
        InitialStage {
            webview_url: WebviewUrl::External(ext_url),
            current_url: url_str,
            is_local: false,
            pending_seek,
            auto_ghost,
        }
    } else {
        InitialStage {
            webview_url: WebviewUrl::App("player.html".into()),
            current_url: "ghosttv://home".into(),
            is_local: true,
            pending_seek: None,
            auto_ghost: false,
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

pub(crate) fn eval_stage(app: &AppHandle, js: &str) {
    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        let _ = stage.eval(js);
    }
}

pub(crate) fn show_stage_toast(app: &AppHandle, message: &str) {
    let escaped = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".into());
    eval_stage(
        app,
        &format!("window.__GHOST_TV__ && window.__GHOST_TV__.showToast({escaped});"),
    );
}

pub(crate) fn sync_stage_pure_mode(app: &AppHandle, enabled: bool, silent: bool) {
    let flag = if enabled { "true" } else { "false" };
    let silent_flag = if silent { "true" } else { "false" };
    eval_stage(
        app,
        &format!(
            "window.__GHOST_TV_PURE_PREF__ = {flag}; if (window.__GHOST_TV__) {{ window.__GHOST_TV__.setPureMode({flag}, {silent_flag}); }}"
        ),
    );
}

pub(crate) fn sync_stage_memory_saver(app: &AppHandle, enabled: bool) {
    let flag = if enabled { "true" } else { "false" };
    eval_stage(
        app,
        &format!(
            "window.__GHOST_TV_MEMORY_SAVER__ = {flag}; if (window.__GHOST_TV__ && window.__GHOST_TV__.setMemorySaver) {{ window.__GHOST_TV__.setMemorySaver({flag}, false); }}"
        ),
    );
}

pub(crate) fn sync_stage_locale(app: &AppHandle, locale: Locale) {
    let code = serde_json::to_string(locale.as_code()).unwrap_or_else(|_| "\"zh-CN\"".into());
    eval_stage(
        app,
        &format!(
            "window.__GHOST_TV_LOCALE__ = {code}; if (window.__GHOST_TV__ && window.__GHOST_TV__.setLocale) {{ window.__GHOST_TV__.setLocale({code}); }}"
        ),
    );
}

/// Must run strictly on the main thread.
pub(crate) fn navigate_stage_on_main(
    app: &AppHandle,
    url: String,
) -> Result<AppStateSnapshot, String> {
    let locale = locale_of(app);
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
                .map_err(|_| i18n::err_load_home(locale).to_string())?;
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

    let parsed = Url::parse(trimmed).map_err(|_| i18n::err_invalid_url(locale).to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(i18n::err_only_http(locale).into());
    }

    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.nav_gen = rt.nav_gen.wrapping_add(1);
        rt.pending_seek = None;
    }

    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        stage
            .navigate(parsed.clone())
            .map_err(|_| i18n::err_open_page(locale).to_string())?;
    }

    let url_str = parsed.to_string();
    let should_save = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.current_url = url_str.clone();
        let save = record_config_visit(&mut rt.config, &url_str);
        rt.is_local_stage = false;
        rt.drawer_open = false;
        save
    };
    if should_save {
        state.save_config();
    }
    sync_dual_webview_layout(app);
    emit_state(app);
    Ok(state.snapshot())
}

/// Must run strictly on the main thread.
pub(crate) fn apply_deep_link(
    app: &AppHandle,
    req: DeepLinkRequest,
    toast: Option<&str>,
    dedup_deeplink: bool,
) -> Result<AppStateSnapshot, String> {
    let locale = locale_of(app);
    let parsed = Url::parse(&req.url).map_err(|_| i18n::err_invalid_url(locale).to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(i18n::err_only_http(locale).into());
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
                if rt
                    .pending_seek
                    .as_ref()
                    .is_some_and(|p| p.nav_gen == nav_gen)
                {
                    rt.pending_seek = None;
                }
            }
            return Err(i18n::err_open_page(locale).to_string());
        }
    }

    let should_save = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.visible = true;
        rt.current_url = url_str.clone();
        let save = record_config_visit(&mut rt.config, &url_str);
        rt.is_local_stage = false;
        rt.drawer_open = false;
        save
    };
    if should_save {
        state.save_config();
    }

    // Explicitly apply target lock state even when false so switching to window mode unlocks Ghost.
    apply_click_through(app, req.auto_ghost, true);

    Ok(state.snapshot())
}

#[cfg(windows)]
fn dispatch_cookie_handoff(
    app: &AppHandle,
    url_str: String,
    req: DeepLinkRequest,
    cookies: Vec<ghost_core::session::ValidatedCookie>,
    cookies_rejected: usize,
) -> Result<handoff::HandoffOutcome, String> {
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelled_main = Arc::clone(&cancelled);

    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(usize, usize), String>>(1);
    let tx_err = tx.clone();
    let handle = app.clone();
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
        let (nav_gen, should_save) = {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.visible = true;
            rt.current_url = url_str.clone();
            let save = record_config_visit(&mut rt.config, &url_str);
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
            (gen, save)
        };
        if should_save {
            state.save_config();
        }

        let (inner_tx, inner_rx) =
            std::sync::mpsc::sync_channel::<Result<(usize, usize), String>>(1);
        handoff::enqueue_cookies_and_navigate(&stage, current_url, url_str, cookies, inner_tx);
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
                        if rt
                            .pending_seek
                            .as_ref()
                            .is_some_and(|p| p.nav_gen == nav_gen)
                        {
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
            return Err("等待 WebView2 接力响应超时。".to_string());
        }
    };

    Ok(handoff::HandoffOutcome {
        cookies_applied: applied,
        cookies_rejected,
        cookies_failed: failed,
        duplicate: false,
    })
}

pub(crate) fn apply_handoff(
    app: &AppHandle,
    handoff: ghost_core::session::ValidatedHandoff,
) -> Result<handoff::HandoffOutcome, String> {
    let locale = locale_of(app);
    let parsed = Url::parse(&handoff.url).map_err(|_| i18n::err_invalid_url(locale).to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(i18n::err_only_http(locale).into());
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

    #[cfg(windows)]
    if has_cookies {
        return dispatch_cookie_handoff(app, url_str, req, handoff.cookies, cookies_rejected);
    }

    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelled_main = Arc::clone(&cancelled);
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
    .map_err(|_| "接力请求分发失败。".to_string())?;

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
            Err("等待接力响应超时。".to_string())
        }
    }
}

/// Must run strictly on the main thread.
pub(crate) fn open_from_clipboard(app: &AppHandle) -> Result<AppStateSnapshot, String> {
    let raw = app.clipboard().read_text().unwrap_or_default();
    let request = parse_deep_link(&raw).or_else(|| {
        resolve_clipboard_input(&raw).map(|url| DeepLinkRequest {
            url,
            start_seconds: None,
            auto_ghost: false,
            request_id: None,
        })
    });

    let locale = locale_of(app);
    match request {
        Some(req) => apply_deep_link(app, req, Some(i18n::toast_opening_clipboard(locale)), true),
        None => {
            show_stage_toast(app, i18n::toast_no_clipboard_url(locale));
            Err(i18n::err_no_clipboard_url(locale).into())
        }
    }
}

pub(crate) fn handle_hotkey(app: &AppHandle, action: HotkeyAction) {
    match action {
        HotkeyAction::ToggleClickThrough => {
            if let Some(state) = app.try_state::<AppState>() {
                let next = !state.runtime.lock().expect("runtime lock").click_through;
                apply_click_through(app, next, true);
            }
        }
        HotkeyAction::BossKey => toggle_boss_visibility(app),
        HotkeyAction::PlayPause => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.playPause();",
            );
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
                let (next, memory_saver) = {
                    let mut rt = state.runtime.lock().expect("runtime lock");
                    rt.config.pure_mode = !rt.config.pure_mode;
                    (rt.config.pure_mode, rt.config.memory_saver)
                };
                state.sync_resource_filter_flag(next, memory_saver);
                state.save_config();
                sync_stage_pure_mode(app, next, false);
                emit_state(app);
            }
        }
        HotkeyAction::ToggleDanmaku => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.toggleDanmaku();",
            );
        }
        HotkeyAction::ToggleMute => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.toggleMute();",
            );
        }
        HotkeyAction::PlayClipboard => {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = open_from_clipboard(&handle);
            });
        }
        HotkeyAction::CycleCorner => {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                cycle_window_corner(&handle);
            });
        }
        HotkeyAction::VolumeUp => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.adjustVolume(0.1);",
            );
        }
        HotkeyAction::VolumeDown => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.adjustVolume(-0.1);",
            );
        }
        HotkeyAction::CycleSpeed => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && window.__GHOST_TV__.cyclePlaybackRate();",
            );
        }
    }
}

pub(crate) fn handle_stage_new_window(
    app: &AppHandle,
    url: Url,
) -> NewWindowResponse<tauri::Wry> {
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    if OAUTH_HOSTS.iter().any(|h| *h == host) {
        return NewWindowResponse::Allow;
    }
    if url.scheme() == "http" || url.scheme() == "https" {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(stage) = handle.get_webview(STAGE_WEBVIEW_LABEL) {
                let _ = stage.navigate(url);
            }
        });
    }
    NewWindowResponse::Deny
}

pub(crate) fn handle_stage_page_load(
    app: &AppHandle,
    webview: &tauri::Webview,
    url: &Url,
    is_finished: bool,
) {
    let is_local = is_local_stage_url(url);
    let is_http = url.scheme() == "http" || url.scheme() == "https";
    let (pure_mode, memory_saver, locale, pending_seek, should_save) =
        if let Some(state) = app.try_state::<AppState>() {
            let mut rt = state.runtime.lock().expect("runtime lock");
            let mut save = false;
            if is_local {
                rt.current_url = "ghosttv://home".into();
                rt.is_local_stage = true;
            } else if is_http {
                let url_str = url.to_string();
                rt.current_url = url_str.clone();
                rt.is_local_stage = false;
                save = record_config_visit(&mut rt.config, &url_str);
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
            (
                rt.config.pure_mode,
                rt.config.memory_saver,
                rt.config.locale,
                seek,
                save,
            )
        } else {
            (true, true, Locale::ZhCn, None, false)
        };
    if should_save {
        if let Some(state) = app.try_state::<AppState>() {
            state.save_config();
        }
    }

    if is_finished {
        let pure_flag = if pure_mode { "true" } else { "false" };
        let memory_flag = if memory_saver { "true" } else { "false" };
        let locale_code = serde_json::to_string(locale.as_code()).unwrap_or_else(|_| "\"zh-CN\"".into());
        let _ = webview.eval(format!(
            "window.__GHOST_TV_PURE_PREF__ = {pure_flag}; window.__GHOST_TV_MEMORY_SAVER__ = {memory_flag}; window.__GHOST_TV_LOCALE__ = {locale_code}; if (window.__GHOST_TV__) {{ window.__GHOST_TV__.setLocale && window.__GHOST_TV__.setLocale({locale_code}); window.__GHOST_TV__.setPureMode({pure_flag}, true); if (window.__GHOST_TV__.setMemorySaver) {{ window.__GHOST_TV__.setMemorySaver({memory_flag}, true); }} }}"
        ));
        if let Some(secs) = pending_seek {
            let _ = webview.eval(format!(
                "window.__GHOST_TV_PENDING_SEEK__ = {secs}; window.__GHOST_TV__ && window.__GHOST_TV__.seekTo({secs});"
            ));
        }
        emit_state(app);
    }
}

#[cfg(windows)]
pub(crate) fn attach_stage_navigation_handlers(app: &AppHandle, stage: &tauri::Webview) {
    use webview2_com::{
        take_pwstr, DocumentTitleChangedEventHandler, NavigationCompletedEventHandler,
        NavigationStartingEventHandler,
    };
    use windows::core::{BOOL, PWSTR};

    let app_start = app.clone();
    let app_complete = app.clone();
    let app_title = app.clone();
    let app_filter = app.clone();
    let _ = stage.with_webview(move |platform| {
        let controller = platform.controller();
        let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
            return;
        };

        crate::stage_filter::attach_stage_resource_filter(&app_filter, &core);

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

        let mut title_token: i64 = 0;
        let title_handler = DocumentTitleChangedEventHandler::create(Box::new(move |wv, _args| {
            let Some(core_wv) = wv else {
                return Ok(());
            };
            let mut url_ptr = PWSTR::null();
            if unsafe { core_wv.Source(&mut url_ptr) }.is_err() {
                return Ok(());
            }
            let source_url = take_pwstr(url_ptr);
            let mut title_ptr = PWSTR::null();
            if unsafe { core_wv.DocumentTitle(&mut title_ptr) }.is_err() {
                return Ok(());
            }
            let doc_title = take_pwstr(title_ptr);

            let changed = app_title.try_state::<AppState>().is_some_and(|state| {
                let Ok(mut rt) = state.runtime.lock() else {
                    return false;
                };
                let cfg = &mut rt.config;
                update_item_title(&mut cfg.history, &mut cfg.favorites, &source_url, &doc_title)
            });
            if changed {
                if let Some(state) = app_title.try_state::<AppState>() {
                    state.save_config();
                }
                emit_state(&app_title);
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_DocumentTitleChanged(&title_handler, &mut title_token);
        }
    });
}
