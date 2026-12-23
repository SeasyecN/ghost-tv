pub mod webview_memory;
#[cfg(windows)]
pub mod windows;

use ghost_core::dodge::DodgeAnimator;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::Window;

#[cfg(windows)]
use self::windows::NativeWindowHandle;

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy)]
pub struct NativeWindowHandle;

#[derive(Debug, Clone, Copy)]
pub struct OverlayControl {
    pub click_through: bool,
    pub cursor_dodge: bool,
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

pub struct OverlayEngine {
    handle: Option<NativeWindowHandle>,
    shared: Arc<Mutex<SharedState>>,
    /// Serializes native alpha/style writes between the UI thread and polling thread.
    /// Lock ordering is always `alpha_io` -> `shared`.
    alpha_io: Arc<Mutex<()>>,
    running: Arc<AtomicBool>,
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

        let thread_shared = Arc::clone(&shared);
        let thread_alpha_io = Arc::clone(&alpha_io);
        let thread_running = Arc::clone(&running);

        thread::spawn(move || {
            while thread_running.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(33));

                let (snap, sampled_gen) = {
                    let Ok(guard) = thread_shared.lock() else {
                        continue;
                    };
                    (guard.control, guard.alpha_gen)
                };
                if !snap.visible {
                    continue;
                }

                let cursor_over = if snap.click_through && snap.cursor_dodge {
                    is_cursor_over(handle, snap.dodge_padding_px)
                } else {
                    false
                };

                let Ok(_io_guard) = thread_alpha_io.lock() else {
                    continue;
                };
                let next_byte = {
                    let Ok(mut guard) = thread_shared.lock() else {
                        continue;
                    };
                    // Discard stale cursor sample if control state changed concurrently.
                    if guard.alpha_gen != sampled_gen || !guard.control.visible {
                        continue;
                    }
                    let target_alpha = if guard.control.click_through && guard.control.cursor_dodge
                    {
                        if cursor_over {
                            guard.control.dodge_opacity
                        } else {
                            guard.control.opacity
                        }
                    } else {
                        guard.control.opacity
                    };
                    guard.animator.step(target_alpha, 0.28)
                };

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
        }
    }

    pub fn update_control(&self, window: &Window, next: OverlayControl) {
        let Ok(_io_guard) = self.alpha_io.lock() else {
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

        if click_changed {
            let _ = window.set_ignore_cursor_events(next.click_through);
            let _ = window.set_focusable(!next.click_through);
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
