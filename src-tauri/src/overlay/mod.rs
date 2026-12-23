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
}

pub struct OverlayEngine {
    handle: Option<NativeWindowHandle>,
    shared: Arc<Mutex<SharedState>>,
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
        }));
        let running = Arc::new(AtomicBool::new(true));

        let thread_shared = Arc::clone(&shared);
        let thread_running = Arc::clone(&running);

        thread::spawn(move || {
            while thread_running.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(33));

                let next_byte = {
                    let Ok(mut guard) = thread_shared.lock() else {
                        continue;
                    };
                    let snap = guard.control;
                    if !snap.visible {
                        continue;
                    }
                    let target_alpha = if snap.click_through && snap.cursor_dodge {
                        if is_cursor_over(handle, snap.dodge_padding_px) {
                            snap.dodge_opacity
                        } else {
                            snap.opacity
                        }
                    } else {
                        snap.opacity
                    };
                    guard.animator.step(target_alpha, 0.28)
                };

                if let Some(alpha_byte) = next_byte {
                    apply_alpha(handle, alpha_byte);
                }
            }
        });

        Self {
            handle,
            shared,
            running,
        }
    }

    pub fn update_control(&self, window: &Window, next: OverlayControl) {
        let (prev_click_through, alpha_byte) = {
            let Ok(mut guard) = self.shared.lock() else {
                return;
            };
            let prev = guard.control.click_through;
            guard.control = next;
            let byte = guard.animator.force_set(next.opacity);
            (prev, byte)
        };

        if prev_click_through != next.click_through {
            let _ = window.set_ignore_cursor_events(next.click_through);
            let _ = window.set_focusable(!next.click_through);
            #[cfg(windows)]
            if let Some(h) = self.handle {
                windows::set_ghost_styles(h, next.click_through, alpha_byte);
            }
        } else {
            apply_alpha(self.handle, alpha_byte);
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
        .map(|hwnd| NativeWindowHandle::from_raw_ptr(hwnd.0 as *mut std::ffi::c_void))
}

#[cfg(not(windows))]
fn extract_native_handle(_window: &Window) -> Option<NativeWindowHandle> {
    None
}

#[cfg(windows)]
fn apply_alpha(handle: Option<NativeWindowHandle>, alpha: u8) {
    if let Some(h) = handle {
        windows::set_window_alpha(h, alpha);
    }
}

#[cfg(not(windows))]
fn apply_alpha(_handle: Option<NativeWindowHandle>, _alpha: u8) {}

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
