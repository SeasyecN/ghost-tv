//! Windows native overlay controls using standard OS window styles ONLY.
//!
//! Anti-cheat guarantee: Zero DLL injection, zero DirectX/Vulkan hooks, zero game memory reads.
//! Uses standard Win32 extended styles (`WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`),
//! `SetLayeredWindowAttributes` for GPU-composited opacity, `GetCursorInfo` + `GetClipCursor` +
//! `GetCursorPos` + `GetWindowRect` for lock-aware cursor auto-dodge, and
//! `GetForegroundWindow` + `SetForegroundWindow` for seamless focus restoration.

use ghost_core::dodge::{point_in_padded_rect, should_dodge_cursor};
use std::ffi::c_void;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClipCursor, GetCursorInfo, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW,
    GetWindowRect, IsIconic, IsWindow, IsWindowVisible, SetForegroundWindow,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, CURSORINFO, CURSOR_SHOWING,
    GWL_EXSTYLE, HWND_TOPMOST, LWA_ALPHA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeWindowHandle(isize);

// HWND values are process-global Win32 handles safe to pass to our polling thread.
unsafe impl Send for NativeWindowHandle {}
unsafe impl Sync for NativeWindowHandle {}

impl NativeWindowHandle {
    pub fn from_raw_ptr(raw: *mut c_void) -> Self {
        Self(raw as isize)
    }

    pub fn from_isize(raw: isize) -> Option<Self> {
        (raw != 0).then_some(Self(raw))
    }

    pub fn as_isize(self) -> isize {
        self.0
    }

    pub fn is_valid(self) -> bool {
        self.0 != 0
    }

    fn as_hwnd(self) -> HWND {
        HWND(self.0 as *mut c_void)
    }
}

/// Ensures `WS_EX_LAYERED` is enabled on the main overlay window so `SetLayeredWindowAttributes`
/// can control full-window opacity (including WebView2 hardware video) without repainting.
pub fn init_layered_window(handle: NativeWindowHandle, initial_alpha: u8) {
    let hwnd = handle.as_hwnd();
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let layered = style | (WS_EX_LAYERED.0 as isize);
        if layered != style {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, layered);
        }
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), initial_alpha.max(1), LWA_ALPHA);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Applies or removes click-through & no-activate extended window styles, and immediately
/// re-applies `alpha` so toggling `WS_EX_LAYERED` can never blank the window.
/// Returns `true` when `SetLayeredWindowAttributes` succeeded.
pub fn set_ghost_styles(handle: NativeWindowHandle, click_through: bool, alpha: u8) -> bool {
    let hwnd = handle.as_hwnd();
    let ghost_mask = (WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) as isize;
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let base = current | (WS_EX_LAYERED.0 as isize);
        let next = if click_through {
            base | ghost_mask
        } else {
            base & !ghost_mask
        };
        if next != current {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha.max(1), LWA_ALPHA).is_ok()
    }
}

/// Updates DWM-composited window opacity (`1..=255`).
///
/// Re-asserts `WS_EX_LAYERED` whenever Tao/Win32 window visibility updates strip it
/// (e.g., interactive hide/show cycles) so opacity never silently stops working.
pub fn set_window_alpha(handle: NativeWindowHandle, alpha: u8) -> bool {
    let hwnd = handle.as_hwnd();
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let layered_flag = WS_EX_LAYERED.0 as isize;
        if (current & layered_flag) == 0 {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, current | layered_flag);
        }
        SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha.max(1), LWA_ALPHA).is_ok()
    }
}

fn get_clip_cursor_size() -> Option<(i32, i32)> {
    let mut clip = RECT::default();
    unsafe {
        if GetClipCursor(&mut clip).is_err() {
            return None;
        }
    }
    Some((
        clip.right.saturating_sub(clip.left),
        clip.bottom.saturating_sub(clip.top),
    ))
}

/// Checks whether cursor auto-dodge should trigger based on cursor visibility,
/// clip confinement (FPS camera lock detection), and padded window bounds.
pub fn is_cursor_over_window(handle: NativeWindowHandle, padding_px: i32) -> bool {
    let hwnd = handle.as_hwnd();
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        let mut ci = CURSORINFO {
            cbSize: std::mem::size_of::<CURSORINFO>() as u32,
            ..Default::default()
        };
        if GetCursorInfo(&mut ci).is_err() {
            return false;
        }
        let cursor_visible = (ci.flags.0 & CURSOR_SHOWING.0) != 0 && !ci.hCursor.is_invalid();
        let clip_size = get_clip_cursor_size();
        let mut cursor = POINT::default();
        if GetCursorPos(&mut cursor).is_err() {
            return false;
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let cursor_in_window = point_in_padded_rect(
            cursor.x,
            cursor.y,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            padding_px,
        );
        should_dodge_cursor(cursor_visible, clip_size, cursor_in_window)
    }
}

/// Captures the current foreground window when it is a valid window other than our overlay.
pub fn capture_foreground_window(
    self_handle: Option<NativeWindowHandle>,
) -> Option<NativeWindowHandle> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || !IsWindow(Some(fg)).as_bool() {
            return None;
        }
        let handle = NativeWindowHandle::from_raw_ptr(fg.0);
        if Some(handle) == self_handle {
            return None;
        }
        Some(handle)
    }
}

/// Returns `true` when `handle` is currently the foreground window.
pub fn is_foreground_window(handle: NativeWindowHandle) -> bool {
    if !handle.is_valid() {
        return false;
    }
    unsafe { GetForegroundWindow() == handle.as_hwnd() }
}

/// Activates our overlay window if it is not already the foreground window.
pub fn activate_window(handle: NativeWindowHandle) {
    if !handle.is_valid() {
        return;
    }
    let hwnd = handle.as_hwnd();
    unsafe {
        if GetForegroundWindow() != hwnd {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// Restores foreground focus to a previously captured external window if still valid, visible,
/// and not minimized.
pub fn restore_foreground_window(
    target: NativeWindowHandle,
    self_handle: Option<NativeWindowHandle>,
) {
    if !target.is_valid() || Some(target) == self_handle {
        return;
    }
    let target_hwnd = target.as_hwnd();
    unsafe {
        if !IsWindow(Some(target_hwnd)).as_bool()
            || !IsWindowVisible(target_hwnd).as_bool()
            || IsIconic(target_hwnd).as_bool()
        {
            return;
        }
        let _ = SetForegroundWindow(target_hwnd);
    }
}
