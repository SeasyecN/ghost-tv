use crate::autostart;
use crate::extension_installer;
use crate::handoff;
use crate::hotkeys::HotkeyRegistry;
use crate::i18n;
use crate::navigation::{
    eval_stage, navigate_stage_on_main, now_unix_secs, open_from_clipboard, sync_stage_locale,
    sync_stage_memory_saver, sync_stage_pure_mode,
};
use crate::overlay::webview_memory::set_memory_usage_low;
use crate::sleep_timer::apply_sleep_timer;
use crate::state::{
    emit_state, locale_of, run_on_main_sync, AppState, AppStateSnapshot, ImportBackupResult,
    MonitorInfo, PairingInfo, SettingsPatch, MAIN_WINDOW_LABEL, STAGE_WEBVIEW_LABEL,
};
use crate::tray::update_tray_locale;
use crate::updater;
use crate::window_ops::{
    apply_click_through, apply_window_size_preset, cycle_window_corner, hide_main_window,
    list_monitors, move_window_to_monitor, reset_window_position, sync_dual_webview_layout,
};
use ghost_core::backup::{
    apply_imported_config, export_backup_json, parse_backup_json, BackupError, ImportMode,
};
use ghost_core::config::HotkeyMap;
use ghost_core::layout::WindowSizePreset;
use ghost_core::sleep_timer::SleepTimerAction;
use ghost_core::updater::UpdateCheckInfo;
use ghost_core::library::{
    clear_history as clear_history_items, pin_favorite as pin_favorite_item,
    remove_favorite_item, remove_history_item as remove_history_entry,
    rename_favorite as rename_favorite_item, toggle_favorite as toggle_favorite_item,
    RenameFavoriteError,
};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn get_state(state: tauri::State<'_, AppState>) -> AppStateSnapshot {
    state.snapshot()
}

#[tauri::command]
pub async fn navigate_stage(app: AppHandle, url: String) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, move |handle| navigate_stage_on_main(handle, url))?
}

#[tauri::command]
pub async fn play_from_clipboard(app: AppHandle) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, open_from_clipboard)?
}

#[tauri::command]
pub fn set_click_through(app: AppHandle, enabled: bool) -> AppStateSnapshot {
    apply_click_through(&app, enabled, true);
    app.state::<AppState>().snapshot()
}

#[tauri::command]
pub fn set_drawer_open(app: AppHandle, open: bool) -> AppStateSnapshot {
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
pub fn update_settings(app: AppHandle, patch: SettingsPatch) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let (pure_changed, memory_saver_changed, locale_changed, next_pure, next_memory_saver) = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let prev_pure = rt.config.pure_mode;
        let prev_memory_saver = rt.config.memory_saver;
        let prev_locale = rt.config.locale;
        if let Some(v) = patch.opacity {
            rt.config.opacity = v;
        }
        if let Some(v) = patch.dodge_opacity {
            rt.config.dodge_opacity = v;
        }
        if let Some(v) = patch.dodge_padding_px {
            rt.config.dodge_padding_px = v;
        }
        if let Some(v) = patch.cursor_dodge {
            rt.config.cursor_dodge = v;
        }
        if let Some(v) = patch.restore_game_focus {
            rt.config.restore_game_focus = v;
        }
        if let Some(v) = patch.remember_click_through {
            rt.config.remember_click_through = v;
            if v {
                rt.config.last_click_through = rt.click_through;
            }
        }
        if let Some(v) = patch.locale {
            rt.config.locale = v;
        }
        if let Some(v) = patch.theme_mode {
            rt.config.theme_mode = v;
        }
        if let Some(v) = patch.search_engine {
            rt.config.search_engine = v;
        }
        if let Some(v) = patch.pure_mode {
            rt.config.pure_mode = v;
        }
        if let Some(v) = patch.memory_saver {
            rt.config.memory_saver = v;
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
        (
            (prev_pure != rt.config.pure_mode).then_some(rt.config.pure_mode),
            (prev_memory_saver != rt.config.memory_saver).then_some(rt.config.memory_saver),
            (prev_locale != rt.config.locale).then_some(rt.config.locale),
            rt.config.pure_mode,
            rt.config.memory_saver,
        )
    };
    state.sync_resource_filter_flag(next_pure, next_memory_saver);

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        state
            .overlay
            .update_control(&window, state.overlay_control());
    }
    if let Some(pure_mode) = pure_changed {
        sync_stage_pure_mode(&app, pure_mode, false);
    }
    if let Some(memory_saver) = memory_saver_changed {
        if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
            set_memory_usage_low(&stage, memory_saver);
        }
        sync_stage_memory_saver(&app, memory_saver);
    }
    if let Some(locale) = locale_changed {
        update_tray_locale(&app, locale);
        sync_stage_locale(&app, locale);
    }
    state.save_config();
    emit_state(&app);
    state.snapshot()
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<AppStateSnapshot, String> {
    let locale = locale_of(&app);
    autostart::set_enabled(enabled).map_err(|msg| i18n::err_autostart(locale, &msg))?;
    let state = app.state::<AppState>();
    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.autostart = enabled;
    }
    emit_state(&app);
    Ok(state.snapshot())
}

#[tauri::command]
pub async fn update_hotkeys(
    app: AppHandle,
    hotkeys: HotkeyMap,
) -> Result<AppStateSnapshot, String> {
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
pub async fn reset_hotkeys(app: AppHandle) -> Result<AppStateSnapshot, String> {
    update_hotkeys(app, HotkeyMap::default()).await
}

#[tauri::command]
pub fn get_pairing_info(state: tauri::State<'_, AppState>) -> PairingInfo {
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
pub fn regenerate_pairing_token(app: AppHandle) -> Result<PairingInfo, String> {
    let state = app.state::<AppState>();
    let (token_path, port_conflict) = {
        let rt = state.runtime.lock().expect("runtime lock");
        (rt.pairing_token_path.clone(), rt.handoff_port_conflict)
    };
    let next_token = handoff::regenerate_pairing_token(&token_path)
        .map_err(|_| i18n::err_regen_pairing(locale_of(&app)).to_string())?;
    state.handoff_auth.set_token(next_token.clone());
    extension_installer::sync_extension_pairing_if_installed(&app, &next_token);
    Ok(PairingInfo {
        paired: true,
        token: next_token,
        port_conflict,
    })
}

#[tauri::command]
pub fn stage_media_action(app: AppHandle, action: String) -> Result<(), String> {
    match action.as_str() {
        "playPause" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.playPause();",
        ),
        "seekBack" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.seek(-10);",
        ),
        "seekForward" => eval_stage(&app, "window.__GHOST_TV__ && window.__GHOST_TV__.seek(10);"),
        "toggleMute" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.toggleMute();",
        ),
        "volumeUp" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.adjustVolume(0.1);",
        ),
        "volumeDown" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.adjustVolume(-0.1);",
        ),
        "cycleSpeed" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.cyclePlaybackRate();",
        ),
        "resetSpeed" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.setPlaybackRate(1);",
        ),
        "toggleDanmaku" => eval_stage(
            &app,
            "window.__GHOST_TV__ && window.__GHOST_TV__.toggleDanmaku();",
        ),
        "reload" => eval_stage(&app, "window.location.reload();"),
        "back" => eval_stage(&app, "window.history.back();"),
        _ => return Err(i18n::err_unsupported_media_action(locale_of(&app)).into()),
    }
    Ok(())
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    hide_main_window(&app);
}

#[tauri::command]
pub async fn cycle_corner(app: AppHandle) -> Result<(), String> {
    run_on_main_sync(&app, cycle_window_corner)
}

#[tauri::command]
pub async fn set_window_size_preset(app: AppHandle, preset: String) -> Result<(), String> {
    let locale = locale_of(&app);
    let parsed = WindowSizePreset::parse(&preset)
        .ok_or_else(|| i18n::err_invalid_size_preset(locale).to_string())?;
    run_on_main_sync(&app, move |handle| apply_window_size_preset(handle, parsed))?
}

#[tauri::command]
pub async fn get_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    run_on_main_sync(&app, list_monitors)
}

#[tauri::command]
pub async fn move_to_monitor(app: AppHandle, index: usize) -> Result<Vec<MonitorInfo>, String> {
    run_on_main_sync(&app, move |handle| move_window_to_monitor(handle, index))?
}

#[tauri::command]
pub fn reset_position(app: AppHandle) {
    reset_window_position(&app);
}

#[tauri::command]
pub async fn install_browser_extension(
    app: AppHandle,
    browser: String,
) -> Result<extension_installer::ExtensionInstallResult, String> {
    let token = app.state::<AppState>().handoff_auth.token();
    let locale = locale_of(&app);
    extension_installer::install_browser_extension_impl(&app, &browser, &token, locale)
}

#[tauri::command]
pub fn toggle_favorite(
    app: AppHandle,
    url: String,
    title: Option<String>,
) -> Result<AppStateSnapshot, String> {
    let state = app.state::<AppState>();
    let result = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let history_clone = rt.config.history.clone();
        toggle_favorite_item(
            &mut rt.config.favorites,
            &url,
            title.as_deref(),
            &history_clone,
            now_unix_secs(),
        )
        .map_err(str::to_string)
    };
    result?;
    state.save_config();
    emit_state(&app);
    Ok(state.snapshot())
}

#[tauri::command]
pub fn pin_favorite(app: AppHandle, url: String) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        pin_favorite_item(&mut rt.config.favorites, &url)
    };
    if changed {
        state.save_config();
        emit_state(&app);
    }
    state.snapshot()
}

#[tauri::command]
pub fn rename_favorite(
    app: AppHandle,
    url: String,
    title: String,
) -> Result<AppStateSnapshot, String> {
    let locale = locale_of(&app);
    let state = app.state::<AppState>();
    let changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rename_favorite_item(&mut rt.config.favorites, &url, &title).map_err(|err| match err {
            RenameFavoriteError::EmptyTitle => i18n::err_empty_favorite_title(locale).to_string(),
            RenameFavoriteError::NotFound => i18n::err_favorite_missing(locale).to_string(),
        })?
    };
    if changed {
        state.save_config();
        emit_state(&app);
    }
    Ok(state.snapshot())
}

#[tauri::command]
pub fn remove_favorite(app: AppHandle, url: String) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        remove_favorite_item(&mut rt.config.favorites, &url)
    };
    if changed {
        state.save_config();
        emit_state(&app);
    }
    state.snapshot()
}

#[tauri::command]
pub fn remove_history_item(app: AppHandle, url: String) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        remove_history_entry(&mut rt.config.history, &url)
    };
    if changed {
        state.save_config();
        emit_state(&app);
    }
    state.snapshot()
}

#[tauri::command]
pub fn clear_history(app: AppHandle) -> AppStateSnapshot {
    let state = app.state::<AppState>();
    let changed = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        clear_history_items(&mut rt.config.history)
    };
    if changed {
        state.save_config();
        emit_state(&app);
    }
    state.snapshot()
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> Result<UpdateCheckInfo, String> {
    let locale = locale_of(&app);
    tauri::async_runtime::spawn_blocking(move || updater::check_latest_release(locale))
        .await
        .map_err(|_| i18n::err_update_network(locale).to_string())?
}

#[tauri::command]
pub fn open_release_page(app: AppHandle, url: Option<String>) -> Result<(), String> {
    let locale = locale_of(&app);
    updater::open_trusted_release_url(url.as_deref(), locale)
}

#[tauri::command]
pub async fn set_sleep_timer(
    app: AppHandle,
    minutes: Option<u32>,
    action: Option<SleepTimerAction>,
) -> Result<AppStateSnapshot, String> {
    run_on_main_sync(&app, move |handle| {
        apply_sleep_timer(handle, minutes, action, true)
    })?
}

#[tauri::command]
pub fn export_config_backup(app: AppHandle) -> Result<String, String> {
    let locale = locale_of(&app);
    let config = {
        let state = app.state::<AppState>();
        let rt = state.runtime.lock().expect("runtime lock");
        rt.config.clone()
    };
    export_backup_json(&config, env!("CARGO_PKG_VERSION"), now_unix_secs())
        .map_err(|_| i18n::err_backup_invalid_json(locale).to_string())
}

#[tauri::command]
pub async fn import_config_backup(
    app: AppHandle,
    raw_json: String,
    mode: Option<ImportMode>,
) -> Result<ImportBackupResult, String> {
    let locale = locale_of(&app);
    let parsed = parse_backup_json(&raw_json).map_err(|err| match err {
        BackupError::EmptyPayload => i18n::err_backup_empty(locale).to_string(),
        BackupError::PayloadTooLarge => i18n::err_backup_too_large(locale).to_string(),
        BackupError::InvalidJson => i18n::err_backup_invalid_json(locale).to_string(),
        BackupError::InvalidFormat => i18n::err_backup_invalid_format(locale).to_string(),
        BackupError::UnsupportedSchemaVersion(ver) => {
            i18n::err_backup_unsupported_version(locale, ver)
        }
    })?;
    let import_mode = mode.unwrap_or(ImportMode::Merge);

    run_on_main_sync(&app, move |handle| {
        let state = handle.state::<AppState>();
        let (next_config, pure_changed, memory_saver_changed, locale_changed) = {
            let rt = state.runtime.lock().expect("runtime lock");
            let mut next = apply_imported_config(&rt.config, parsed, import_mode);
            next.last_click_through = rt.click_through;
            (
                next.clone(),
                (rt.config.pure_mode != next.pure_mode).then_some(next.pure_mode),
                (rt.config.memory_saver != next.memory_saver).then_some(next.memory_saver),
                (rt.config.locale != next.locale).then_some(next.locale),
            )
        };

        let warnings = handle
            .state::<HotkeyRegistry>()
            .register_all(handle, &next_config.hotkeys);
        let (favorites_count, history_count, next_pure, next_memory_saver) = {
            let mut rt = state.runtime.lock().expect("runtime lock");
            let favs = next_config.favorites.len();
            let hist = next_config.history.len();
            let pure = next_config.pure_mode;
            let mem = next_config.memory_saver;
            rt.config = next_config;
            rt.hotkey_warnings = warnings;
            (favs, hist, pure, mem)
        };

        state.sync_resource_filter_flag(next_pure, next_memory_saver);
        if let Some(window) = handle.get_window(MAIN_WINDOW_LABEL) {
            state
                .overlay
                .update_control(&window, state.overlay_control());
        }
        if let Some(pure_mode) = pure_changed {
            sync_stage_pure_mode(handle, pure_mode, false);
        }
        if let Some(memory_saver) = memory_saver_changed {
            if let Some(stage) = handle.get_webview(STAGE_WEBVIEW_LABEL) {
                set_memory_usage_low(&stage, memory_saver);
            }
            sync_stage_memory_saver(handle, memory_saver);
        }
        if let Some(next_locale) = locale_changed {
            update_tray_locale(handle, next_locale);
            sync_stage_locale(handle, next_locale);
        }

        state.save_config();
        emit_state(handle);
        Ok(ImportBackupResult {
            snapshot: state.snapshot(),
            favorites_count,
            history_count,
        })
    })?
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
