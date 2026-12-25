use crate::hotkeys::HotkeyAction;
use crate::navigation::handle_hotkey;
use crate::window_ops::{
    cycle_window_monitor, reset_window_position, show_main_window, toggle_boss_visibility,
};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

pub(crate) fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_show = MenuItemBuilder::with_id("toggle_show", "显示 / 隐藏 GhostTV").build(app)?;
    let toggle_ghost =
        MenuItemBuilder::with_id("toggle_ghost", "切换鼠标穿透锁定").build(app)?;
    let toggle_pure = MenuItemBuilder::with_id("toggle_pure", "切换纯净小电视模式").build(app)?;
    let cycle_corner =
        MenuItemBuilder::with_id("cycle_corner", "切换四角位置").build(app)?;
    let next_monitor =
        MenuItemBuilder::with_id("next_monitor", "移至下一块屏幕").build(app)?;
    let reset_pos = MenuItemBuilder::with_id("reset_pos", "重置窗口位置与尺寸").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "退出 GhostTV").build(app)?;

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
        .tooltip("GhostTV — 悬浮小电视")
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

    tray_builder.build(app)?;
    Ok(())
}
