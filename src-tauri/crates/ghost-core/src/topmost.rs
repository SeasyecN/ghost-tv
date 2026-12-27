//! Pure scheduling, occlusion-geometry, and backoff logic for GhostTV's zero-injection
//! topmost Z-order guard.
//!
//! Keeps GhostTV reliably layered above borderless games (such as League of Legends when a new
//! match window spawns and grabs foreground focus) without stealing focus, flickering, or
//! spinning CPU against exclusive-fullscreen / elevated windows.

/// Minimum gap between immediate probes triggered by consecutive foreground changes.
pub const NEW_FOREGROUND_MIN_GAP_MS: u64 = 100;
/// Follow-up probe delay after a foreground change to catch post-focus swapchain raises.
pub const FOREGROUND_FOLLOWUP_DELAY_MS: u64 = 450;
/// Normal periodic heartbeat interval while GhostTV is visible.
pub const PERIODIC_PROBE_INTERVAL_MS: u64 = 750;
/// Minimum cooldown between two `SetWindowPos(HWND_TOPMOST)` reassertions.
pub const MIN_REASSERT_COOLDOWN_MS: u64 = 400;
/// Backoff interval once an occluding window resists repeated reassertion (e.g. Exclusive
/// Fullscreen or an elevated Admin game under Windows UIPI).
pub const BACKOFF_INTERVAL_MS: u64 = 2_500;
/// Number of consecutive occluded probes on the same foreground window before backing off.
pub const MAX_RAPID_OCCLUSIONS: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectBounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RectBounds {
    pub fn is_non_empty(self) -> bool {
        self.right > self.left && self.bottom > self.top
    }
}

/// Returns `true` when two screen rectangles have a strictly positive intersection area.
pub fn rects_intersect(a: RectBounds, b: RectBounds) -> bool {
    a.is_non_empty()
        && b.is_non_empty()
        && a.left < b.right
        && b.left < a.right
        && a.top < b.bottom
        && b.top < a.bottom
}

/// Returns `true` for transient Windows shell / menu / IME / tooltip window classes that
/// GhostTV should never jump on top of (such as context menus, the tray popup menu, Alt-Tab
/// switcher, taskbar, or IME candidates).
pub fn is_transient_overlay_class(class_name: &str) -> bool {
    let trimmed = class_name.trim();
    if trimmed.is_empty() {
        return false;
    }
    matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "#32768"
            | "shell_traywnd"
            | "shell_secondarytraywnd"
            | "notifyiconoverflowwindow"
            | "toplevelwindowforoverflowxamlisland"
            | "multitaskingviewframe"
            | "tasklistthumbnailwnd"
            | "xamlexplorerhostislandwindow"
            | "tooltips_class32"
            | "ime"
            | "default ime"
            | "msctfime ui"
    )
}

#[derive(Debug, Default)]
pub struct TopmostGuard {
    last_external_fg: isize,
    last_probe_ms: Option<u64>,
    last_reassert_ms: Option<u64>,
    followup_due_ms: Option<u64>,
    consecutive_occlusions: u8,
}

impl TopmostGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets backoff and foreground tracking (e.g., when GhostTV becomes visible again).
    pub fn reset(&mut self) {
        self.last_external_fg = 0;
        self.last_probe_ms = None;
        self.last_reassert_ms = None;
        self.followup_due_ms = None;
        self.consecutive_occlusions = 0;
    }

    pub fn is_backed_off(&self) -> bool {
        self.consecutive_occlusions >= MAX_RAPID_OCCLUSIONS
    }

    fn effective_probe_interval(&self) -> u64 {
        if self.is_backed_off() {
            BACKOFF_INTERVAL_MS
        } else {
            PERIODIC_PROBE_INTERVAL_MS
        }
    }

    fn effective_reassert_cooldown(&self) -> u64 {
        if self.is_backed_off() {
            BACKOFF_INTERVAL_MS
        } else {
            MIN_REASSERT_COOLDOWN_MS
        }
    }

    fn elapsed_since(last: Option<u64>, now_ms: u64) -> u64 {
        match last {
            Some(prev) => now_ms.saturating_sub(prev),
            None => u64::MAX,
        }
    }

    /// Returns `true` when the polling loop should inspect Z-order and reassert `HWND_TOPMOST`
    /// if GhostTV is occluded.
    pub fn should_probe(&mut self, now_ms: u64, foreground_hwnd: isize, self_hwnd: isize) -> bool {
        let is_new_external_fg = foreground_hwnd != 0
            && foreground_hwnd != self_hwnd
            && foreground_hwnd != self.last_external_fg;

        if is_new_external_fg {
            self.last_external_fg = foreground_hwnd;
            self.consecutive_occlusions = 0;
            self.followup_due_ms = Some(now_ms.saturating_add(FOREGROUND_FOLLOWUP_DELAY_MS));
            if Self::elapsed_since(self.last_reassert_ms, now_ms) >= NEW_FOREGROUND_MIN_GAP_MS {
                self.last_probe_ms = Some(now_ms);
                return true;
            }
            return false;
        }

        if let Some(due_ms) = self.followup_due_ms {
            if now_ms >= due_ms {
                self.followup_due_ms = None;
                if Self::elapsed_since(self.last_reassert_ms, now_ms)
                    >= self.effective_reassert_cooldown()
                {
                    self.last_probe_ms = Some(now_ms);
                    return true;
                }
            }
        }

        if Self::elapsed_since(self.last_probe_ms, now_ms) >= self.effective_probe_interval()
            && Self::elapsed_since(self.last_reassert_ms, now_ms)
                >= self.effective_reassert_cooldown()
        {
            self.last_probe_ms = Some(now_ms);
            return true;
        }

        false
    }

    /// Records the outcome of a Win32 Z-order probe so backoff and cooldown stay accurate.
    pub fn record_probe_result(&mut self, now_ms: u64, occluded: bool, reasserted: bool) {
        if !occluded {
            self.consecutive_occlusions = 0;
            return;
        }
        self.consecutive_occlusions = self.consecutive_occlusions.saturating_add(1);
        if reasserted {
            self.last_reassert_ms = Some(now_ms);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersects_overlapping_rects_and_ignores_touching_or_empty_rects() {
        let overlay = RectBounds {
            left: 1350,
            top: 20,
            right: 1910,
            bottom: 375,
        };
        let fullscreen_game = RectBounds {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert!(rects_intersect(overlay, fullscreen_game));

        let touching_right = RectBounds {
            left: 1910,
            top: 20,
            right: 2560,
            bottom: 375,
        };
        assert!(!rects_intersect(overlay, touching_right));

        let empty = RectBounds {
            left: 1400,
            top: 100,
            right: 1400,
            bottom: 200,
        };
        assert!(!rects_intersect(overlay, empty));
    }

    #[test]
    fn filters_transient_shell_and_menu_classes_but_keeps_game_windows() {
        for cls in [
            "#32768",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
            "NotifyIconOverflowWindow",
            "MultitaskingViewFrame",
            "tooltips_class32",
            "MSCTFIME UI",
            "IME",
        ] {
            assert!(
                is_transient_overlay_class(cls),
                "expected transient class: {cls}"
            );
        }

        for game_cls in [
            "RiotWindowClass",
            "UnityWndClass",
            "UnrealWindow",
            "Chrome_WidgetWin_1",
            "",
        ] {
            assert!(
                !is_transient_overlay_class(game_cls),
                "expected non-transient class: {game_cls}"
            );
        }
    }

    #[test]
    fn probes_immediately_on_new_game_foreground_and_schedules_followup() {
        let mut guard = TopmostGuard::new();
        let self_hwnd = 100;
        let lol_hwnd = 200;

        // First focus into LOL triggers an immediate probe.
        assert!(guard.should_probe(1_000, lol_hwnd, self_hwnd));
        guard.record_probe_result(1_000, true, true);

        // Within cooldown & before follow-up, stays quiet.
        assert!(!guard.should_probe(1_100, lol_hwnd, self_hwnd));
        assert!(!guard.should_probe(1_400, lol_hwnd, self_hwnd));

        // At +450ms follow-up fires to catch post-focus DXGI swapchain raises.
        assert!(guard.should_probe(1_450, lol_hwnd, self_hwnd));
        guard.record_probe_result(1_450, false, false);
        assert!(!guard.is_backed_off());

        // Next periodic check waits 750ms.
        assert!(!guard.should_probe(2_100, lol_hwnd, self_hwnd));
        assert!(guard.should_probe(2_200, lol_hwnd, self_hwnd));
    }

    #[test]
    fn backs_off_when_elevated_or_exclusive_window_resists_and_recovers_on_new_fg() {
        let mut guard = TopmostGuard::new();
        let self_hwnd = 100;
        let elevated_game = 300;
        let browser = 400;

        assert!(guard.should_probe(1_000, elevated_game, self_hwnd));
        guard.record_probe_result(1_000, true, true);

        assert!(guard.should_probe(1_450, elevated_game, self_hwnd));
        guard.record_probe_result(1_450, true, true);

        assert!(guard.should_probe(2_200, elevated_game, self_hwnd));
        guard.record_probe_result(2_200, true, true);
        assert!(guard.is_backed_off());

        // Backed off: skips normal 750ms interval until 2500ms elapse.
        assert!(!guard.should_probe(3_000, elevated_game, self_hwnd));
        assert!(!guard.should_probe(4_699, elevated_game, self_hwnd));
        assert!(guard.should_probe(4_700, elevated_game, self_hwnd));
        guard.record_probe_result(4_700, true, true);

        // Switching to a different foreground window resets backoff immediately.
        assert!(guard.should_probe(4_850, browser, self_hwnd));
        assert!(!guard.is_backed_off());

        // Reset clears all state cleanly.
        guard.reset();
        assert!(!guard.is_backed_off());
        assert!(guard.should_probe(4_900, elevated_game, self_hwnd));
    }
}
