use crate::hotkeys::HotkeyAction;
use crate::i18n::tray_labels;
use crate::navigation::handle_hotkey;
use crate::window_ops::{
    cycle_window_monitor, reset_window_position, show_main_window, toggle_boss_visibility,
};
use ghost_core::config::Locale;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub(crate) struct TrayMenuHandles {
    toggle_show: MenuItem<Wry>,
    toggle_ghost: MenuItem<Wry>,
    toggle_pure: MenuItem<Wry>,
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
    let cycle_corner = MenuItemBuilder::with_id("cycle_corner", labels.cycle_corner).build(app)?;
    let next_monitor = MenuItemBuilder::with_id("next_monitor", labels.next_monitor).build(app)?;
    let reset_pos = MenuItemBuilder::with_id("reset_pos", labels.reset_pos).build(app)?;
    let quit = MenuItemBuilder::with_id("quit", labels.quit).build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[
            &toggle_show,
            &toggle_ghost,
            &toggle_pure,
            &cycle_corner,
            &next_monitor,
            &reset_pos,
        ])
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
        cycle_corner,
        next_monitor,
        reset_pos,
        quit,
        tray,
    });
    Ok(())
}
