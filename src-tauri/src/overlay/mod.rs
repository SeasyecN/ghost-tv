pub mod webview_memory;
#[cfg(windows)]
pub mod windows;

use ghost_core::dodge::DodgeAnimator;
use ghost_core::topmost::TopmostGuard;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::Window;

#[cfg(windows)]
use self::windows::NativeWindowHandle;

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeWindowHandle;

#[derive(Debug, Clone, Copy)]
pub struct OverlayControl {
    pub click_through: bool,
    pub cursor_dodge: bool,
    pub restore_game_focus: bool,
    pub opacity: f64,
    pub dodge_opacity: f64,
    pub dodge_padding_px: i32,
    pub visible: bool,
}

impl Default for OverlayControl {
    fn default() -> Self {
        Self {
            click_through: false,
            cursor_dodge: true,
            restore_game_focus: true,
            opacity: 0.92,
            dodge_opacity: 0.10,
            dodge_padding_px: 16,
            visible: true,
        }
    }
}

struct SharedState {
    control: OverlayControl,
    animator: DodgeAnimator,
    alpha_gen: u64,
}

enum FocusAction {
    None,
    ActivateSelf,
    RestorePrevious(isize),
}

pub struct OverlayEngine {
    handle: Option<NativeWindowHandle>,
    shared: Arc<Mutex<SharedState>>,
    /// Serializes native alpha/style writes between the UI thread and polling thread.
    /// Lock ordering is always `alpha_io` -> `shared`.
    alpha_io: Arc<Mutex<()>>,
    running: Arc<AtomicBool>,
    /// Signals the polling loop to reset topmost Z-order backoff after explicit show/style updates.
    topmost_reset: Arc<AtomicBool>,
    /// Previously active external foreground HWND (0 means none).
    prev_foreground: AtomicIsize,
    /// Monotonic counter guarding out-of-order focus transitions after releasing locks.
    focus_seq: AtomicU64,
}

impl OverlayEngine {
    pub fn attach(window: &Window, initial: OverlayControl) -> Self {
        let handle = extract_native_handle(window);
        let mut animator = DodgeAnimator::new(initial.opacity);
        let initial_alpha = animator.force_set(initial.opacity);

        #[cfg(windows)]
        if let Some(h) = handle {
            windows::init_layered_window(h, initial_alpha);
        }
        #[cfg(not(windows))]
        let _ = initial_alpha;

        let shared = Arc::new(Mutex::new(SharedState {
            control: initial,
            animator,
            alpha_gen: 0,
        }));
        let alpha_io = Arc::new(Mutex::new(()));
        let running = Arc::new(AtomicBool::new(true));
        let topmost_reset = Arc::new(AtomicBool::new(false));

        let thread_shared = Arc::clone(&shared);
        let thread_alpha_io = Arc::clone(&alpha_io);
        let thread_running = Arc::clone(&running);
        let thread_topmost_reset = Arc::clone(&topmost_reset);

        thread::spawn(move || {
            let started_at = Instant::now();
            let mut topmost_guard = TopmostGuard::new();
            let mut next_sleep = Duration::from_millis(33);

            while thread_running.load(Ordering::Relaxed) {
                thread::sleep(next_sleep);
                next_sleep = Duration::from_millis(33);

                let (snap, sampled_gen, animator_settled) = {
                    let Ok(guard) = thread_shared.lock() else {
                        continue;
                    };
                    let settled = guard.animator.is_settled(guard.control.opacity);
                    (guard.control, guard.alpha_gen, settled)
                };
                if !snap.visible {
                    topmost_guard.reset();
                    next_sleep = Duration::from_millis(200);
                    continue;
                }

                if thread_topmost_reset.swap(false, Ordering::Relaxed) {
                    topmost_guard.reset();
                }

                let now_ms = started_at.elapsed().as_millis() as u64;
                let should_check_topmost = topmost_guard.should_probe(
                    now_ms,
                    current_foreground_isize(),
                    native_handle_isize(handle),
                );

                let dodge_active = snap.click_through && snap.cursor_dodge;
                if !dodge_active && animator_settled && !should_check_topmost {
                    next_sleep = Duration::from_millis(100);
                    continue;
                }

                let cursor_over = if dodge_active {
                    is_cursor_over(handle, snap.dodge_padding_px)
                } else {
                    false
                };

                let Ok(_io_guard) = thread_alpha_io.lock() else {
                    continue;
                };
                let (still_visible, next_byte) = {
                    let Ok(mut guard) = thread_shared.lock() else {
                        continue;
                    };
                    // Discard stale cursor sample if control state changed concurrently.
                    if !guard.control.visible {
                        continue;
                    }
                    let byte = if guard.alpha_gen == sampled_gen {
                        let target_alpha =
                            if guard.control.click_through && guard.control.cursor_dodge {
                                if cursor_over {
                                    guard.control.dodge_opacity
                                } else {
                                    guard.control.opacity
                                }
                            } else {
                                guard.control.opacity
                            };
                        guard.animator.step(target_alpha, 0.28)
                    } else {
                        None
                    };
                    (true, byte)
                };

                if still_visible && should_check_topmost {
                    let (occluded, reasserted) = ensure_topmost_if_occluded(handle);
                    topmost_guard.record_probe_result(now_ms, occluded, reasserted);
                }

                if let Some(alpha_byte) = next_byte {
                    if !apply_alpha(handle, alpha_byte) {
                        if let Ok(mut guard) = thread_shared.lock() {
                            guard.animator.invalidate_cache();
                        }
                    }
                }
            }
        });

        Self {
            handle,
            shared,
            alpha_io,
            running,
            topmost_reset,
            prev_foreground: AtomicIsize::new(0),
            focus_seq: AtomicU64::new(0),
        }
    }

    pub fn update_control(&self, window: &Window, next: OverlayControl) {
        let Ok(io_guard) = self.alpha_io.lock() else {
            return;
        };
        let (prev_click_through, prev_visible, alpha_byte) = {
            let Ok(mut guard) = self.shared.lock() else {
                return;
            };
            let prev_ct = guard.control.click_through;
            let prev_vis = guard.control.visible;
            guard.control = next;
            guard.alpha_gen = guard.alpha_gen.wrapping_add(1);
            let byte = guard.animator.force_set(next.opacity);
            (prev_ct, prev_vis, byte)
        };

        let click_changed = prev_click_through != next.click_through;
        let became_visible = !prev_visible && next.visible;
        let unlocking = prev_click_through && !next.click_through;
        let locking = !prev_click_through && next.click_through;
        // Check foreground ownership before mutating window styles on lock so we never
        // yank focus back to an older game if the user manually Alt+Tabbed elsewhere.
        let was_overlay_foreground = if locking {
            is_overlay_foreground(self.handle)
        } else {
            false
        };

        if !next.restore_game_focus {
            self.prev_foreground.store(0, Ordering::Relaxed);
            self.focus_seq.fetch_add(1, Ordering::Relaxed);
        } else if unlocking {
            // Capture the external foreground window before removing click-through / NOACTIVATE.
            let captured = if next.visible {
                capture_prev_foreground(self.handle)
            } else {
                0
            };
            self.prev_foreground.store(captured, Ordering::Relaxed);
        }

        if click_changed {
            let _ = window.set_ignore_cursor_events(next.click_through);
            let _ = window.set_focusable(!next.click_through);
        }

        if click_changed || became_visible {
            self.topmost_reset.store(true, Ordering::Relaxed);
        }

        let applied = if click_changed || became_visible {
            apply_styles(self.handle, next.click_through, alpha_byte)
        } else if next.visible {
            apply_alpha(self.handle, alpha_byte)
        } else {
            true
        };

        if !applied {
            if let Ok(mut guard) = self.shared.lock() {
                guard.animator.invalidate_cache();
            }
        }

        let focus_action = if unlocking && next.restore_game_focus && next.visible {
            FocusAction::ActivateSelf
        } else if locking {
            let prev_fg = self.prev_foreground.swap(0, Ordering::Relaxed);
            if was_overlay_foreground && next.restore_game_focus && next.visible && prev_fg != 0 {
                FocusAction::RestorePrevious(prev_fg)
            } else {
                FocusAction::None
            }
        } else {
            FocusAction::None
        };
        let my_focus_seq = if click_changed {
            Some(
                self.focus_seq
                    .fetch_add(1, Ordering::Relaxed)
                    .wrapping_add(1),
            )
        } else {
            None
        };

        // Release `alpha_io` (and `shared` is already released) before any Win32 focus switch.
        drop(io_guard);

        if let Some(seq) = my_focus_seq {
            if self.focus_seq.load(Ordering::Relaxed) == seq {
                match focus_action {
                    FocusAction::None => {}
                    FocusAction::ActivateSelf => activate_overlay(window, self.handle),
                    FocusAction::RestorePrevious(prev_fg) => {
                        restore_previous_foreground(prev_fg, self.handle);
                    }
                }
            }
        }
    }
}

impl Drop for OverlayEngine {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

#[cfg(windows)]
fn extract_native_handle(window: &Window) -> Option<NativeWindowHandle> {
    window
        .hwnd()
        .ok()
        .map(|hwnd| NativeWindowHandle::from_raw_ptr(hwnd.0))
}

#[cfg(not(windows))]
fn extract_native_handle(_window: &Window) -> Option<NativeWindowHandle> {
    None
}

#[cfg(windows)]
fn apply_styles(handle: Option<NativeWindowHandle>, click_through: bool, alpha: u8) -> bool {
    handle
        .map(|h| windows::set_ghost_styles(h, click_through, alpha))
        .unwrap_or(true)
}

#[cfg(not(windows))]
fn apply_styles(_handle: Option<NativeWindowHandle>, _click_through: bool, _alpha: u8) -> bool {
    true
}

#[cfg(windows)]
fn apply_alpha(handle: Option<NativeWindowHandle>, alpha: u8) -> bool {
    handle
        .map(|h| windows::set_window_alpha(h, alpha))
        .unwrap_or(true)
}

#[cfg(not(windows))]
fn apply_alpha(_handle: Option<NativeWindowHandle>, _alpha: u8) -> bool {
    true
}

#[cfg(windows)]
fn is_cursor_over(handle: Option<NativeWindowHandle>, padding_px: i32) -> bool {
    handle
        .map(|h| windows::is_cursor_over_window(h, padding_px))
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_cursor_over(_handle: Option<NativeWindowHandle>, _padding_px: i32) -> bool {
    false
}

#[cfg(windows)]
fn native_handle_isize(handle: Option<NativeWindowHandle>) -> isize {
    handle.map(NativeWindowHandle::as_isize).unwrap_or(0)
}

#[cfg(not(windows))]
fn native_handle_isize(_handle: Option<NativeWindowHandle>) -> isize {
    0
}

#[cfg(windows)]
fn current_foreground_isize() -> isize {
    windows::current_foreground_isize()
}

#[cfg(not(windows))]
fn current_foreground_isize() -> isize {
    0
}

#[cfg(windows)]
fn ensure_topmost_if_occluded(handle: Option<NativeWindowHandle>) -> (bool, bool) {
    handle
        .map(windows::ensure_topmost_if_occluded)
        .unwrap_or((false, false))
}

#[cfg(not(windows))]
fn ensure_topmost_if_occluded(_handle: Option<NativeWindowHandle>) -> (bool, bool) {
    (false, false)
}

#[cfg(windows)]
fn is_overlay_foreground(handle: Option<NativeWindowHandle>) -> bool {
    handle.is_some_and(windows::is_foreground_window)
}

#[cfg(not(windows))]
fn is_overlay_foreground(_handle: Option<NativeWindowHandle>) -> bool {
    true
}

#[cfg(windows)]
fn capture_prev_foreground(self_handle: Option<NativeWindowHandle>) -> isize {
    windows::capture_foreground_window(self_handle)
        .map(NativeWindowHandle::as_isize)
        .unwrap_or(0)
}

#[cfg(not(windows))]
fn capture_prev_foreground(_self_handle: Option<NativeWindowHandle>) -> isize {
    0
}

#[cfg(windows)]
fn activate_overlay(window: &Window, handle: Option<NativeWindowHandle>) {
    let _ = window.set_focus();
    if let Some(h) = handle {
        windows::activate_window(h);
    }
}

#[cfg(not(windows))]
fn activate_overlay(window: &Window, _handle: Option<NativeWindowHandle>) {
    let _ = window.set_focus();
}

#[cfg(windows)]
fn restore_previous_foreground(raw_handle: isize, self_handle: Option<NativeWindowHandle>) {
    if let Some(prev) = NativeWindowHandle::from_isize(raw_handle) {
        windows::restore_foreground_window(prev, self_handle);
    }
}

#[cfg(not(windows))]
fn restore_previous_foreground(_raw_handle: isize, _self_handle: Option<NativeWindowHandle>) {}
