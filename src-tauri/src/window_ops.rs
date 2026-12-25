use crate::navigation::{eval_stage, show_stage_toast};
use crate::overlay::webview_memory::{resume_webview, suspend_webview};
use crate::state::{
    emit_state, AppState, MonitorInfo, WebviewSlot, CHROME_WEBVIEW_LABEL, MAIN_WINDOW_LABEL,
    STAGE_WEBVIEW_LABEL,
};
use ghost_core::config::{step_opacity, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH};
use ghost_core::layout::{
    center_window_on_monitor, compute_dual_layout, find_current_monitor_index,
    next_corner_position, snap_window_to_monitor, Corner, IntRect, LayoutMode,
};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition};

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
pub(crate) fn sync_dual_webview_layout(app: &AppHandle) {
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
    let (visible, mode, stage_low_memory) = {
        let rt = state.runtime.lock().expect("runtime lock");
        let mode = if rt.click_through {
            LayoutMode::GhostLocked
        } else if rt.drawer_open {
            LayoutMode::DrawerExpanded
        } else {
            LayoutMode::Interactive
        };
        (rt.visible, mode, rt.config.memory_saver)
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
            request_slot_resume(app, WebviewSlot::Stage, &stage, stage_low_memory);
        }
    }
}

/// Must run strictly on the main thread.
pub(crate) fn apply_click_through(app: &AppHandle, enabled: bool, show_toast_if_changed: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let (changed, should_save_lock, unlock_combo) = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let changed = rt.click_through != enabled;
        let should_save_lock =
            rt.config.remember_click_through && rt.config.last_click_through != enabled;
        rt.click_through = enabled;
        if rt.config.remember_click_through {
            rt.config.last_click_through = enabled;
        }
        if enabled {
            rt.drawer_open = false;
        }
        (
            changed,
            should_save_lock,
            rt.config.hotkeys.toggle_click_through.clone(),
        )
    };
    if should_save_lock {
        state.save_config();
    }

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        state
            .overlay
            .update_control(&window, state.overlay_control());
    }
    sync_dual_webview_layout(app);
    emit_state(app);

    if show_toast_if_changed && changed {
        if enabled {
            if unlock_combo.trim().is_empty() {
                show_stage_toast(app, "已锁定穿透（可在托盘菜单解锁）");
            } else {
                show_stage_toast(app, &format!("已锁定穿透（按 {unlock_combo} 解锁）"));
            }
        } else {
            show_stage_toast(app, "已切回交互模式");
        }
    }
}

/// Must run strictly on the main thread.
pub(crate) fn show_main_window(app: &AppHandle, resume_boss_media: bool) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Some(state) = app.try_state::<AppState>() else {
        let _ = window.unminimize();
        let _ = window.show();
        return;
    };

    let (was_hidden, boss_pause_media, should_resume_chrome, stage_low_memory) = {
        let mut rt = state.runtime.lock().expect("runtime lock");
        let was_hidden = !rt.visible;
        rt.visible = true;
        // Cancel any pending delayed stage suspend queued during hide.
        rt.visibility_seq = rt.visibility_seq.wrapping_add(1);
        let should_resume_chrome = !rt.click_through;
        (
            was_hidden,
            rt.config.boss_pause_media,
            should_resume_chrome,
            rt.config.memory_saver,
        )
    };

    if let Some(stage) = app.get_webview(STAGE_WEBVIEW_LABEL) {
        request_slot_resume(app, WebviewSlot::Stage, &stage, stage_low_memory);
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

    state
        .overlay
        .update_control(&window, state.overlay_control());
    sync_dual_webview_layout(app);
    emit_state(app);
}

/// Must run strictly on the main thread.
pub(crate) fn hide_main_window(app: &AppHandle) {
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
    state
        .overlay
        .update_control(&window, state.overlay_control());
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

pub(crate) fn toggle_boss_visibility(app: &AppHandle) {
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

pub(crate) fn adjust_opacity(app: &AppHandle, delta: f64) {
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
        state
            .overlay
            .update_control(&window, state.overlay_control());
    }
    state.save_config();
    emit_state(app);
    show_stage_toast(
        app,
        &format!("透明度 {}%", (next_opacity * 100.0).round() as i32),
    );
}

pub(crate) fn schedule_geometry_settle(app: &AppHandle, allow_snap: bool) {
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

/// Must run strictly on the main thread.
pub(crate) fn cycle_window_corner(app: &AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let Ok(pos) = window.outer_position() else {
        return;
    };
    let Ok(outer_size) = window.outer_size() else {
        return;
    };
    let Ok(inner_size) = window.inner_size() else {
        return;
    };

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
    let (corner, nx, ny) = next_corner_position(win_rect, mon_rect, 8);

    state.geometry_seq.fetch_add(1, Ordering::Relaxed);
    state.snapping.store(true, Ordering::Relaxed);
    let move_res = window.set_position(PhysicalPosition::new(nx, ny));
    state.snapping.store(false, Ordering::Relaxed);
    if move_res.is_err() {
        return;
    }

    let scale = window.scale_factor().unwrap_or(1.0);
    let logical_size = inner_size.to_logical::<f64>(scale);
    {
        let mut rt = state.runtime.lock().expect("runtime lock");
        rt.config.geometry.x = Some((nx as f64 / scale).round() as i32);
        rt.config.geometry.y = Some((ny as f64 / scale).round() as i32);
        rt.config.geometry.width = logical_size.width.max(MIN_WINDOW_WIDTH);
        rt.config.geometry.height = logical_size.height.max(MIN_WINDOW_HEIGHT);
    }
    state.save_config();

    let corner_label = match corner {
        Corner::TopRight => "右上角",
        Corner::BottomRight => "右下角",
        Corner::BottomLeft => "左下角",
        Corner::TopLeft => "左上角",
    };
    show_stage_toast(app, &format!("已切换至{corner_label}"));
}

pub(crate) fn list_monitors(app: &AppHandle) -> Vec<MonitorInfo> {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return Vec::new();
    };
    let Ok(monitors) = window.available_monitors() else {
        return Vec::new();
    };
    if monitors.is_empty() {
        return Vec::new();
    }

    let primary_sig = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height));

    let rects: Vec<IntRect> = monitors
        .iter()
        .map(|m| {
            let work = m.work_area();
            IntRect {
                x: work.position.x,
                y: work.position.y,
                width: work.size.width as i32,
                height: work.size.height as i32,
            }
        })
        .collect();

    let current_idx = match (window.outer_position(), window.outer_size()) {
        (Ok(pos), Ok(size)) => find_current_monitor_index(
            IntRect {
                x: pos.x,
                y: pos.y,
                width: size.width as i32,
                height: size.height as i32,
            },
            &rects,
        ),
        _ => None,
    };

    monitors
        .iter()
        .enumerate()
        .map(|(index, mon)| {
            let sig = (
                mon.position().x,
                mon.position().y,
                mon.size().width,
                mon.size().height,
            );
            let is_primary = primary_sig == Some(sig);
            let size = mon.size();
            let suffix = if is_primary { "（主屏）" } else { "" };
            MonitorInfo {
                index,
                label: format!("显示器 {} · {}×{}{}", index + 1, size.width, size.height, suffix),
                width: size.width,
                height: size.height,
                scale_factor: mon.scale_factor(),
                is_primary,
                is_current: current_idx == Some(index),
            }
        })
        .collect()
}

/// Must run strictly on the main thread.
pub(crate) fn move_window_to_monitor(app: &AppHandle, index: usize) -> Result<Vec<MonitorInfo>, String> {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return Err("主窗口尚未就绪。".into());
    };
    let Some(state) = app.try_state::<AppState>() else {
        return Err("应用状态尚未就绪。".into());
    };
    let monitors = window
        .available_monitors()
        .map_err(|_| "获取显示器列表失败，请稍后重试。".to_string())?;
    let Some(target) = monitors.get(index) else {
        return Err("目标显示器已断开或不存在，请刷新列表后重试。".into());
    };
    let outer_size = window
        .outer_size()
        .map_err(|_| "读取窗口尺寸失败，请稍后重试。".to_string())?;

    let work = target.work_area();
    let mon_rect = IntRect {
        x: work.position.x,
        y: work.position.y,
        width: work.size.width as i32,
        height: work.size.height as i32,
    };
    let (nx, ny) =
        center_window_on_monitor((outer_size.width as i32, outer_size.height as i32), mon_rect, 8);

    state.geometry_seq.fetch_add(1, Ordering::Relaxed);
    state.snapping.store(true, Ordering::Relaxed);
    let move_res = window.set_position(PhysicalPosition::new(nx, ny));
    state.snapping.store(false, Ordering::Relaxed);
    move_res.map_err(|_| "移动窗口到目标显示器失败。".to_string())?;

    if let Ok(inner_size) = window.inner_size() {
        let scale = window.scale_factor().unwrap_or(target.scale_factor());
        let logical_size = inner_size.to_logical::<f64>(scale);
        {
            let mut rt = state.runtime.lock().expect("runtime lock");
            rt.config.geometry.x = Some((nx as f64 / scale).round() as i32);
            rt.config.geometry.y = Some((ny as f64 / scale).round() as i32);
            rt.config.geometry.width = logical_size.width.max(MIN_WINDOW_WIDTH);
            rt.config.geometry.height = logical_size.height.max(MIN_WINDOW_HEIGHT);
        }
        state.save_config();
    }

    show_stage_toast(app, &format!("已移至显示器 {}", index + 1));
    Ok(list_monitors(app))
}

/// Must run strictly on the main thread.
pub(crate) fn cycle_window_monitor(app: &AppHandle) {
    let monitors = list_monitors(app);
    if monitors.len() < 2 {
        show_stage_toast(app, "当前仅检测到 1 台显示器");
        return;
    }
    let current = monitors.iter().position(|m| m.is_current).unwrap_or(0);
    let next = (current + 1) % monitors.len();
    let _ = move_window_to_monitor(app, next);
}

pub(crate) fn reset_window_position(app: &AppHandle) {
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
