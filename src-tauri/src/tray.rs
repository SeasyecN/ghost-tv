use crate::hotkeys::HotkeyAction;
use crate::i18n::tray_labels;
use crate::navigation::handle_hotkey;
use crate::sleep_timer::apply_sleep_timer;
use crate::window_ops::{
    apply_opacity, apply_window_size_preset, cycle_window_monitor, reset_window_position,
    show_main_window, toggle_boss_visibility,
};
use ghost_core::config::Locale;
use ghost_core::layout::WindowSizePreset;
use ghost_core::sleep_timer::SleepTimerAction;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder, Submenu, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub(crate) struct TrayMenuHandles {
    toggle_show: MenuItem<Wry>,
    toggle_ghost: MenuItem<Wry>,
    toggle_pure: MenuItem<Wry>,
    playback_submenu: Submenu<Wry>,
    play_pause: MenuItem<Wry>,
    toggle_mute: MenuItem<Wry>,
    volume_up: MenuItem<Wry>,
    volume_down: MenuItem<Wry>,
    cycle_speed: MenuItem<Wry>,
    toggle_danmaku: MenuItem<Wry>,
    size_submenu: Submenu<Wry>,
    size_small: MenuItem<Wry>,
    size_medium: MenuItem<Wry>,
    size_large: MenuItem<Wry>,
    size_xlarge: MenuItem<Wry>,
    opacity_submenu: Submenu<Wry>,
    sleep_submenu: Submenu<Wry>,
    sleep_off: MenuItem<Wry>,
    sleep_15: MenuItem<Wry>,
    sleep_30: MenuItem<Wry>,
    sleep_60: MenuItem<Wry>,
    cycle_corner: MenuItem<Wry>,
    next_monitor: MenuItem<Wry>,
    reset_pos: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    tray: TrayIcon<Wry>,
}

pub(crate) fn update_tray_locale(app: &AppHandle, locale: Locale) {
    let Some(handles) = app.try_state::<TrayMenuHandles>() else {
        return;
    };
    let labels = tray_labels(locale);
    let _ = handles.toggle_show.set_text(labels.toggle_show);
    let _ = handles.toggle_ghost.set_text(labels.toggle_ghost);
    let _ = handles.toggle_pure.set_text(labels.toggle_pure);
    let _ = handles.playback_submenu.set_text(labels.playback_menu);
    let _ = handles.play_pause.set_text(labels.play_pause);
    let _ = handles.toggle_mute.set_text(labels.toggle_mute);
    let _ = handles.volume_up.set_text(labels.volume_up);
    let _ = handles.volume_down.set_text(labels.volume_down);
    let _ = handles.cycle_speed.set_text(labels.cycle_speed);
    let _ = handles.toggle_danmaku.set_text(labels.toggle_danmaku);
    let _ = handles.size_submenu.set_text(labels.size_menu);
    let _ = handles.size_small.set_text(labels.size_small);
    let _ = handles.size_medium.set_text(labels.size_medium);
    let _ = handles.size_large.set_text(labels.size_large);
    let _ = handles.size_xlarge.set_text(labels.size_xlarge);
    let _ = handles.opacity_submenu.set_text(labels.opacity_menu);
    let _ = handles.sleep_submenu.set_text(labels.sleep_menu);
    let _ = handles.sleep_off.set_text(labels.sleep_off);
    let _ = handles.sleep_15.set_text(labels.sleep_15);
    let _ = handles.sleep_30.set_text(labels.sleep_30);
    let _ = handles.sleep_60.set_text(labels.sleep_60);
    let _ = handles.cycle_corner.set_text(labels.cycle_corner);
    let _ = handles.next_monitor.set_text(labels.next_monitor);
    let _ = handles.reset_pos.set_text(labels.reset_pos);
    let _ = handles.quit.set_text(labels.quit);
    let _ = handles.tray.set_tooltip(Some(labels.tooltip));
}

pub(crate) fn setup_tray(app: &tauri::App, locale: Locale) -> tauri::Result<()> {
    let labels = tray_labels(locale);
    let toggle_show = MenuItemBuilder::with_id("toggle_show", labels.toggle_show).build(app)?;
    let toggle_ghost = MenuItemBuilder::with_id("toggle_ghost", labels.toggle_ghost).build(app)?;
    let toggle_pure = MenuItemBuilder::with_id("toggle_pure", labels.toggle_pure).build(app)?;

    let play_pause = MenuItemBuilder::with_id("play_pause", labels.play_pause).build(app)?;
    let toggle_mute = MenuItemBuilder::with_id("toggle_mute", labels.toggle_mute).build(app)?;
    let volume_up = MenuItemBuilder::with_id("volume_up", labels.volume_up).build(app)?;
    let volume_down = MenuItemBuilder::with_id("volume_down", labels.volume_down).build(app)?;
    let cycle_speed = MenuItemBuilder::with_id("cycle_speed", labels.cycle_speed).build(app)?;
    let toggle_danmaku =
        MenuItemBuilder::with_id("toggle_danmaku", labels.toggle_danmaku).build(app)?;
    let playback_submenu = SubmenuBuilder::new(app, labels.playback_menu)
        .items(&[
            &play_pause,
            &toggle_mute,
            &volume_up,
            &volume_down,
            &cycle_speed,
            &toggle_danmaku,
        ])
        .build()?;

    let size_small = MenuItemBuilder::with_id("size_small", labels.size_small).build(app)?;
    let size_medium = MenuItemBuilder::with_id("size_medium", labels.size_medium).build(app)?;
    let size_large = MenuItemBuilder::with_id("size_large", labels.size_large).build(app)?;
    let size_xlarge = MenuItemBuilder::with_id("size_xlarge", labels.size_xlarge).build(app)?;
    let size_submenu = SubmenuBuilder::new(app, labels.size_menu)
        .items(&[&size_small, &size_medium, &size_large, &size_xlarge])
        .build()?;

    let opacity_50 = MenuItemBuilder::with_id("opacity_50", "50%").build(app)?;
    let opacity_75 = MenuItemBuilder::with_id("opacity_75", "75%").build(app)?;
    let opacity_92 = MenuItemBuilder::with_id("opacity_92", "92%").build(app)?;
    let opacity_100 = MenuItemBuilder::with_id("opacity_100", "100%").build(app)?;
    let opacity_submenu = SubmenuBuilder::new(app, labels.opacity_menu)
        .items(&[&opacity_50, &opacity_75, &opacity_92, &opacity_100])
        .build()?;

    let sleep_off = MenuItemBuilder::with_id("sleep_off", labels.sleep_off).build(app)?;
    let sleep_15 = MenuItemBuilder::with_id("sleep_15", labels.sleep_15).build(app)?;
    let sleep_30 = MenuItemBuilder::with_id("sleep_30", labels.sleep_30).build(app)?;
    let sleep_60 = MenuItemBuilder::with_id("sleep_60", labels.sleep_60).build(app)?;
    let sleep_submenu = SubmenuBuilder::new(app, labels.sleep_menu)
        .items(&[&sleep_off, &sleep_15, &sleep_30, &sleep_60])
        .build()?;

    let cycle_corner = MenuItemBuilder::with_id("cycle_corner", labels.cycle_corner).build(app)?;
    let next_monitor = MenuItemBuilder::with_id("next_monitor", labels.next_monitor).build(app)?;
    let reset_pos = MenuItemBuilder::with_id("reset_pos", labels.reset_pos).build(app)?;
    let quit = MenuItemBuilder::with_id("quit", labels.quit).build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&toggle_show, &toggle_ghost, &toggle_pure])
        .separator()
        .items(&[
            &playback_submenu,
            &size_submenu,
            &opacity_submenu,
            &sleep_submenu,
        ])
        .separator()
        .items(&[&cycle_corner, &next_monitor, &reset_pos])
        .separator()
        .item(&quit)
        .build()?;

    let mut tray_builder = TrayIconBuilder::with_id("ghost-tv-tray")
        .tooltip(labels.tooltip)
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle_show" => toggle_boss_visibility(app),
            "toggle_ghost" => handle_hotkey(app, HotkeyAction::ToggleClickThrough),
            "toggle_pure" => handle_hotkey(app, HotkeyAction::TogglePureMode),
            "play_pause" => handle_hotkey(app, HotkeyAction::PlayPause),
            "toggle_mute" => handle_hotkey(app, HotkeyAction::ToggleMute),
            "volume_up" => handle_hotkey(app, HotkeyAction::VolumeUp),
            "volume_down" => handle_hotkey(app, HotkeyAction::VolumeDown),
            "cycle_speed" => handle_hotkey(app, HotkeyAction::CycleSpeed),
            "toggle_danmaku" => handle_hotkey(app, HotkeyAction::ToggleDanmaku),
            "size_small" => {
                let _ = apply_window_size_preset(app, WindowSizePreset::Small);
            }
            "size_medium" => {
                let _ = apply_window_size_preset(app, WindowSizePreset::Medium);
            }
            "size_large" => {
                let _ = apply_window_size_preset(app, WindowSizePreset::Large);
            }
            "size_xlarge" => {
                let _ = apply_window_size_preset(app, WindowSizePreset::XLarge);
            }
            "opacity_50" => apply_opacity(app, 0.50),
            "opacity_75" => apply_opacity(app, 0.75),
            "opacity_92" => apply_opacity(app, 0.92),
            "opacity_100" => apply_opacity(app, 1.00),
            "sleep_off" => {
                let _ = apply_sleep_timer(app, Some(0), None, true);
            }
            "sleep_15" => {
                let _ = apply_sleep_timer(app, Some(15), Some(SleepTimerAction::PauseAndHide), true);
            }
            "sleep_30" => {
                let _ = apply_sleep_timer(app, Some(30), Some(SleepTimerAction::PauseAndHide), true);
            }
            "sleep_60" => {
                let _ = apply_sleep_timer(app, Some(60), Some(SleepTimerAction::PauseAndHide), true);
            }
            "cycle_corner" => handle_hotkey(app, HotkeyAction::CycleCorner),
            "next_monitor" => cycle_window_monitor(app),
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

    let tray = tray_builder.build(app)?;
    app.manage(TrayMenuHandles {
        toggle_show,
        toggle_ghost,
        toggle_pure,
        playback_submenu,
        play_pause,
        toggle_mute,
        volume_up,
        volume_down,
        cycle_speed,
        toggle_danmaku,
        size_submenu,
        size_small,
        size_medium,
        size_large,
        size_xlarge,
        opacity_submenu,
        sleep_submenu,
        sleep_off,
        sleep_15,
        sleep_30,
        sleep_60,
        cycle_corner,
        next_monitor,
        reset_pos,
        quit,
        tray,
    });
    Ok(())
}
