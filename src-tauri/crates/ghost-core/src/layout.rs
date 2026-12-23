use serde::{Deserialize, Serialize};

pub const CHROME_BAR_HEIGHT: f64 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualWebviewLayout {
    pub chrome: LogicalRect,
    pub stage: LogicalRect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    /// Normal interactive mode: 40px top control bar + video stage underneath.
    Interactive,
    /// Click-through ghost mode: bar collapses to 0px, stage fills 100% edge-to-edge.
    GhostLocked,
    /// Settings / Help drawer open: chrome fills window while stage hides without unloading.
    DrawerExpanded,
}

pub fn compute_dual_layout(
    window_width: f64,
    window_height: f64,
    mode: LayoutMode,
) -> DualWebviewLayout {
    let w = window_width.max(1.0);
    let h = window_height.max(1.0);

    match mode {
        LayoutMode::GhostLocked => DualWebviewLayout {
            chrome: LogicalRect {
                x: 0.0,
                y: 0.0,
                width: w,
                height: 0.0,
            },
            stage: LogicalRect {
                x: 0.0,
                y: 0.0,
                width: w,
                height: h,
            },
        },
        LayoutMode::DrawerExpanded => DualWebviewLayout {
            chrome: LogicalRect {
                x: 0.0,
                y: 0.0,
                width: w,
                height: h,
            },
            stage: LogicalRect {
                x: 0.0,
                y: h,
                width: w,
                height: 0.0,
            },
        },
        LayoutMode::Interactive => {
            let bar_h = CHROME_BAR_HEIGHT.min(h);
            let stage_h = (h - bar_h).max(0.0);
            DualWebviewLayout {
                chrome: LogicalRect {
                    x: 0.0,
                    y: 0.0,
                    width: w,
                    height: bar_h,
                },
                stage: LogicalRect {
                    x: 0.0,
                    y: bar_h,
                    width: w,
                    height: stage_h,
                },
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Snaps a window position to monitor work-area edges/corners when within `threshold` pixels.
/// Returns `Some((snapped_x, snapped_y))` only when position changes.
pub fn snap_window_to_monitor(
    win: IntRect,
    monitor: IntRect,
    threshold: i32,
    margin: i32,
) -> Option<(i32, i32)> {
    if threshold <= 0 || win.width <= 0 || win.height <= 0 {
        return None;
    }

    let left_edge = monitor.x + margin;
    let right_edge = monitor.x + monitor.width - margin - win.width;
    let top_edge = monitor.y + margin;
    let bottom_edge = monitor.y + monitor.height - margin - win.height;

    let mut next_x = win.x;
    let mut next_y = win.y;

    if (win.x - left_edge).abs() <= threshold {
        next_x = left_edge;
    } else if (win.x - right_edge).abs() <= threshold {
        next_x = right_edge;
    }

    if (win.y - top_edge).abs() <= threshold {
        next_y = top_edge;
    } else if (win.y - bottom_edge).abs() <= threshold {
        next_y = bottom_edge;
    }

    if next_x != win.x || next_y != win.y {
        Some((next_x, next_y))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_interactive_ghost_and_drawer_layouts() {
        let interactive = compute_dual_layout(600.0, 400.0, LayoutMode::Interactive);
        assert_eq!(interactive.chrome.height, CHROME_BAR_HEIGHT);
        assert_eq!(interactive.stage.y, CHROME_BAR_HEIGHT);
        assert_eq!(interactive.stage.height, 360.0);

        let ghost = compute_dual_layout(600.0, 400.0, LayoutMode::GhostLocked);
        assert_eq!(ghost.chrome.height, 0.0);
        assert_eq!(ghost.stage.y, 0.0);
        assert_eq!(ghost.stage.height, 400.0);

        let drawer = compute_dual_layout(600.0, 400.0, LayoutMode::DrawerExpanded);
        assert_eq!(drawer.chrome.height, 400.0);
        assert_eq!(drawer.stage.height, 0.0);
    }

    #[test]
    fn snaps_window_to_monitor_corners_within_threshold() {
        let monitor = IntRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        let win = IntRect {
            x: 1352,
            y: 12,
            width: 560,
            height: 355,
        };
        // Right edge with margin=8 is 1920 - 8 - 560 = 1352, top edge is 8
        let snapped = snap_window_to_monitor(win, monitor, 20, 8);
        assert_eq!(snapped, Some((1352, 8)));

        // Far from all edges -> no snap
        let mid = IntRect {
            x: 500,
            y: 300,
            width: 560,
            height: 355,
        };
        assert_eq!(snap_window_to_monitor(mid, monitor, 20, 8), None);
    }
}
