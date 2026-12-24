use crate::hotkeys::HotkeyAction;
use crate::navigation::handle_hotkey;
use crate::window_ops::{reset_window_position, show_main_window, toggle_boss_visibility};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

pub(crate) fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_show = MenuItemBuilder::with_id("toggle_show", "Show / Hide GhostTV").build(app)?;
    let toggle_ghost =
        MenuItemBuilder::with_id("toggle_ghost", "Toggle Ghost Click-Through").build(app)?;
    let toggle_pure = MenuItemBuilder::with_id("toggle_pure", "Toggle Pure TV Mode").build(app)?;
    let cycle_corner =
        MenuItemBuilder::with_id("cycle_corner", "Cycle Corner Position").build(app)?;
    let reset_pos = MenuItemBuilder::with_id("reset_pos", "Reset Window Position").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit GhostTV").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[
            &toggle_show,
            &toggle_ghost,
            &toggle_pure,
            &cycle_corner,
            &reset_pos,
        ])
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
            "cycle_corner" => handle_hotkey(app, HotkeyAction::CycleCorner),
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
