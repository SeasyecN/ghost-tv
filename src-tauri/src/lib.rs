mod autostart;
mod commands;
mod extension_installer;
mod handoff;
mod hotkeys;
mod i18n;
mod navigation;
mod overlay;
mod protocol;
mod sleep_timer;
#[cfg(windows)]
mod stage_filter;
mod state;
mod tray;
mod updater;
mod window_ops;

use crate::handoff::HandoffAuth;
use crate::hotkeys::HotkeyRegistry;
#[cfg(windows)]
use crate::navigation::attach_stage_navigation_handlers;
use crate::navigation::{
    apply_deep_link, apply_handoff, handle_hotkey, handle_stage_new_window, handle_stage_page_load,
    resolve_initial_stage,
};
use crate::overlay::webview_memory::set_memory_usage_low;
#[cfg(windows)]
use crate::overlay::webview_memory::WEBVIEW2_BROWSER_ARGS;
use crate::overlay::{OverlayControl, OverlayEngine};
use crate::sleep_timer::SleepTimerController;
use crate::state::{
    AppState, RequestDeduper, RuntimeState, SlotSuspendState, CHROME_WEBVIEW_LABEL,
    MAIN_WINDOW_LABEL, STAGE_WEBVIEW_LABEL,
};
use crate::tray::setup_tray;
use crate::window_ops::{
    apply_click_through, hide_main_window, schedule_geometry_settle, show_main_window,
    sync_dual_webview_layout,
};
use ghost_core::config::{GhostConfig, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};
use ghost_core::deeplink::extract_deep_link_from_args;
use ghost_core::layout::{compute_dual_layout, LayoutMode};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::webview::{PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent};

const STAGE_BRIDGE_JS: &str = include_str!("../generated/stage-bridge.js");

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn handle_single_instance(app: &tauri::AppHandle, args: Vec<String>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(req) = extract_deep_link_from_args(&args) {
            let _ = apply_deep_link(&handle, req, None, true);
            return;
        }
        show_main_window(&handle, true);
    });
}

fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    protocol::register_url_protocol();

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
    let initial = resolve_initial_stage(
        extract_deep_link_from_args(std::env::args().skip(1)),
        &mut config,
        &config_path,
        &mut deduper,
    );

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
    let layout = compute_dual_layout(
        config.geometry.width,
        config.geometry.height,
        LayoutMode::Interactive,
    );

    // Top sleek control bar webview (local app assets only).
    let chrome_builder =
        WebviewBuilder::new(CHROME_WEBVIEW_LABEL, WebviewUrl::App("index.html".into()))
            .data_directory(profile_dir.clone());
    #[cfg(windows)]
    let chrome_builder = chrome_builder.additional_browser_args(WEBVIEW2_BROWSER_ARGS);
    let chrome_webview = window.add_child(
        chrome_builder,
        LogicalPosition::new(layout.chrome.x, layout.chrome.y),
        LogicalSize::new(layout.chrome.width, layout.chrome.height),
    )?;
    set_memory_usage_low(&chrome_webview, true);

    // Stage webview (local launcher/player + external video sites with isolated IPC).
    let app_for_new_win = app.handle().clone();
    let app_for_page_load = app.handle().clone();
    let stage_builder =
        WebviewBuilder::new(STAGE_WEBVIEW_LABEL, initial.webview_url).data_directory(profile_dir);
    #[cfg(windows)]
    let stage_builder = stage_builder.additional_browser_args(WEBVIEW2_BROWSER_ARGS);
    let stage_builder = stage_builder
        .initialization_script(STAGE_BRIDGE_JS)
        .on_new_window(move |url, _features| handle_stage_new_window(&app_for_new_win, url))
        .on_page_load(move |webview, payload| {
            let is_finished = matches!(payload.event(), PageLoadEvent::Finished);
            handle_stage_page_load(&app_for_page_load, &webview, payload.url(), is_finished);
        });
    let stage_webview = window.add_child(
        stage_builder,
        LogicalPosition::new(layout.stage.x, layout.stage.y),
        LogicalSize::new(layout.stage.width, layout.stage.height),
    )?;
    set_memory_usage_low(&stage_webview, config.memory_saver);
    #[cfg(windows)]
    attach_stage_navigation_handlers(app.handle(), &stage_webview);

    let overlay = OverlayEngine::attach(
        &window,
        OverlayControl {
            click_through: false,
            cursor_dodge: config.cursor_dodge,
            restore_game_focus: config.restore_game_focus,
            opacity: config.opacity,
            dodge_opacity: config.dodge_opacity,
            dodge_padding_px: config.dodge_padding_px,
            visible: true,
        },
    );
    let hotkey_warnings = app
        .state::<HotkeyRegistry>()
        .register_all(app.handle(), &config.hotkeys);
    let handoff_port_conflict =
        handoff::start_handoff_server(app.handle().clone(), handoff_auth.clone(), apply_handoff)
            .is_err();

    if !pairing_token.is_empty() {
        extension_installer::sync_extension_pairing_if_installed(app.handle(), &pairing_token);
    }

    let autostart_enabled = autostart::is_enabled();
    let initial_locale = config.locale;
    let initial_filter_active = config.pure_mode && config.memory_saver;
    let restore_locked =
        initial.auto_ghost || (config.remember_click_through && config.last_click_through);

    app.manage(AppState {
        runtime: Mutex::new(RuntimeState {
            config,
            config_path,
            pairing_token_path,
            current_url: initial.current_url,
            is_local_stage: initial.is_local,
            click_through: false,
            autostart: autostart_enabled,
            drawer_open: false,
            visible: true,
            visibility_seq: 0,
            chrome_suspend: SlotSuspendState::default(),
            stage_suspend: SlotSuspendState::default(),
            nav_gen: 1,
            pending_seek: initial.pending_seek,
            deduper,
            hotkey_warnings,
            handoff_port_conflict,
        }),
        overlay,
        sleep_timer: SleepTimerController::start(app.handle().clone()),
        handoff_auth,
        snapping: AtomicBool::new(false),
        geometry_seq: AtomicU64::new(0),
        resource_filter_active: AtomicBool::new(initial_filter_active),
    });

    setup_tray(app, initial_locale)?;
    if restore_locked {
        apply_click_through(app.handle(), true, true);
    }

    let app_for_events = app.handle().clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
            sync_dual_webview_layout(&app_for_events);
            schedule_geometry_settle(&app_for_events, false);
        }
        WindowEvent::Moved(_) => {
            if app_for_events
                .try_state::<AppState>()
                .is_some_and(|s| s.snapping.load(Ordering::Relaxed))
            {
                return;
            }
            schedule_geometry_settle(&app_for_events, true);
        }
        WindowEvent::CloseRequested { api, .. }
            if app_for_events.try_state::<AppState>().is_some_and(|s| {
                s.runtime
                    .lock()
                    .expect("runtime lock")
                    .config
                    .minimize_to_tray
            }) =>
        {
            api.prevent_close();
            hide_main_window(&app_for_events);
        }
        _ => {}
    });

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
        .setup(setup_app)
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::navigate_stage,
            commands::play_from_clipboard,
            commands::set_click_through,
            commands::set_drawer_open,
            commands::update_settings,
            commands::set_autostart,
            commands::update_hotkeys,
            commands::reset_hotkeys,
            commands::get_pairing_info,
            commands::regenerate_pairing_token,
            commands::stage_media_action,
            commands::hide_window,
            commands::cycle_corner,
            commands::set_window_size_preset,
            commands::get_monitors,
            commands::move_to_monitor,
            commands::reset_position,
            commands::install_browser_extension,
            commands::toggle_favorite,
            commands::pin_favorite,
            commands::rename_favorite,
            commands::remove_favorite,
            commands::remove_history_item,
            commands::clear_history,
            commands::check_for_updates,
            commands::open_release_page,
            commands::set_sleep_timer,
            commands::export_config_backup,
            commands::import_config_backup,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GhostTV");
}
