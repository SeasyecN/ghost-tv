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
pub enum Corner {
    TopRight,
    BottomRight,
    BottomLeft,
    TopLeft,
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

/// Computes the clockwise-next monitor corner and clamped `(x, y)` origin for `win`.
/// Picks the nearest corner using `i128` squared center distance to avoid overflow.
pub fn next_corner_position(win: IntRect, monitor: IntRect, margin: i32) -> (Corner, i32, i32) {
    let m = margin.max(0);
    let win_w = win.width.max(0);
    let win_h = win.height.max(0);

    let (left_x, right_x) = corner_axis_anchors(monitor.x, monitor.width, win_w, m);
    let (top_y, bottom_y) = corner_axis_anchors(monitor.y, monitor.height, win_h, m);

    let corners = [
        (Corner::TopRight, right_x, top_y),
        (Corner::BottomRight, right_x, bottom_y),
        (Corner::BottomLeft, left_x, bottom_y),
        (Corner::TopLeft, left_x, top_y),
    ];

    let cur_cx = i128::from(win.x) * 2 + i128::from(win_w);
    let cur_cy = i128::from(win.y) * 2 + i128::from(win_h);

    let mut nearest_idx = 0usize;
    let mut best_dist_sq = i128::MAX;
    for (idx, &(_, cx, cy)) in corners.iter().enumerate() {
        let target_cx = i128::from(cx) * 2 + i128::from(win_w);
        let target_cy = i128::from(cy) * 2 + i128::from(win_h);
        let dx = cur_cx - target_cx;
        let dy = cur_cy - target_cy;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq < best_dist_sq {
            best_dist_sq = dist_sq;
            nearest_idx = idx;
        }
    }

    let (_, cur_x, cur_y) = corners[nearest_idx];
    for step in 1..=corners.len() {
        let candidate = corners[(nearest_idx + step) % corners.len()];
        if (candidate.1, candidate.2) != (cur_x, cur_y) {
            return candidate;
        }
    }

    corners[(nearest_idx + 1) % corners.len()]
}

/// Centers a window inside `monitor` work area while clamping safely for oversized windows.
pub fn center_window_on_monitor(win_size: (i32, i32), monitor: IntRect, margin: i32) -> (i32, i32) {
    let m = margin.max(0);
    let win_w = win_size.0.max(0);
    let win_h = win_size.1.max(0);

    let (min_x, max_x) = corner_axis_anchors(monitor.x, monitor.width, win_w, m);
    let (min_y, max_y) = corner_axis_anchors(monitor.y, monitor.height, win_h, m);

    let ideal_x = monitor.x.saturating_add((monitor.width.saturating_sub(win_w)) / 2);
    let ideal_y = monitor.y.saturating_add((monitor.height.saturating_sub(win_h)) / 2);

    (ideal_x.clamp(min_x, max_x), ideal_y.clamp(min_y, max_y))
}

/// Finds the monitor index containing `win` center, falling back to largest overlap area,
/// then nearest monitor center squared distance.
pub fn find_current_monitor_index(win: IntRect, monitors: &[IntRect]) -> Option<usize> {
    if monitors.is_empty() {
        return None;
    }

    let win_w = i128::from(win.width.max(0));
    let win_h = i128::from(win.height.max(0));
    let cx2 = i128::from(win.x) * 2 + win_w;
    let cy2 = i128::from(win.y) * 2 + win_h;

    for (idx, mon) in monitors.iter().enumerate() {
        let left2 = i128::from(mon.x) * 2;
        let top2 = i128::from(mon.y) * 2;
        let right2 = left2 + i128::from(mon.width.max(0)) * 2;
        let bottom2 = top2 + i128::from(mon.height.max(0)) * 2;
        if cx2 >= left2 && cx2 < right2 && cy2 >= top2 && cy2 < bottom2 {
            return Some(idx);
        }
    }

    let win_left = i128::from(win.x);
    let win_top = i128::from(win.y);
    let win_right = win_left + win_w;
    let win_bottom = win_top + win_h;

    let mut best_overlap_idx = None;
    let mut best_overlap = 0i128;
    for (idx, mon) in monitors.iter().enumerate() {
        let mon_left = i128::from(mon.x);
        let mon_top = i128::from(mon.y);
        let mon_right = mon_left + i128::from(mon.width.max(0));
        let mon_bottom = mon_top + i128::from(mon.height.max(0));
        let ox = (win_right.min(mon_right) - win_left.max(mon_left)).max(0);
        let oy = (win_bottom.min(mon_bottom) - win_top.max(mon_top)).max(0);
        let area = ox * oy;
        if area > best_overlap {
            best_overlap = area;
            best_overlap_idx = Some(idx);
        }
    }
    if best_overlap_idx.is_some() {
        return best_overlap_idx;
    }

    let mut nearest_idx = 0usize;
    let mut best_dist_sq = i128::MAX;
    for (idx, mon) in monitors.iter().enumerate() {
        let mcx2 = i128::from(mon.x) * 2 + i128::from(mon.width.max(0));
        let mcy2 = i128::from(mon.y) * 2 + i128::from(mon.height.max(0));
        let dx = cx2 - mcx2;
        let dy = cy2 - mcy2;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq < best_dist_sq {
            best_dist_sq = dist_sq;
            nearest_idx = idx;
        }
    }
    Some(nearest_idx)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowSizePreset {
    /// 416×234 (16:9 stage) + 40px top bar = 416×274
    Small,
    /// 560×315 (16:9 stage) + 40px top bar = 560×355 (default)
    Medium,
    /// 720×405 (16:9 stage) + 40px top bar = 720×445
    Large,
    /// 960×540 (16:9 stage) + 40px top bar = 960×580
    XLarge,
}

impl WindowSizePreset {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "small" | "mini" => Some(Self::Small),
            "medium" | "default" => Some(Self::Medium),
            "large" => Some(Self::Large),
            "xlarge" | "cinema" => Some(Self::XLarge),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::XLarge => "xlarge",
        }
    }

    pub fn logical_size(self) -> (f64, f64) {
        match self {
            Self::Small => (416.0, 274.0),
            Self::Medium => (560.0, 355.0),
            Self::Large => (720.0, 445.0),
            Self::XLarge => (960.0, 580.0),
        }
    }
}

/// Resizes `win` to `target_size` inside `monitor` while anchoring to whichever screen edge
/// (left/right, top/bottom) the window is closer to so growing from a right/bottom corner expands
/// inward instead of pushing off-screen.
pub fn resize_window_in_monitor(
    win: IntRect,
    target_size: (i32, i32),
    monitor: IntRect,
    margin: i32,
) -> IntRect {
    let m = margin.max(0);
    let mon_w = monitor.width.max(1);
    let mon_h = monitor.height.max(1);
    let new_w = target_size.0.max(1).min(mon_w);
    let new_h = target_size.1.max(1).min(mon_h);

    let (min_x, max_x) = corner_axis_anchors(monitor.x, mon_w, new_w, m);
    let (min_y, max_y) = corner_axis_anchors(monitor.y, mon_h, new_h, m);

    let win_cx2 = i128::from(win.x) * 2 + i128::from(win.width.max(0));
    let mon_cx2 = i128::from(monitor.x) * 2 + i128::from(mon_w);
    let raw_x = if win_cx2 >= mon_cx2 {
        win.x
            .saturating_add(win.width.max(0))
            .saturating_sub(new_w)
    } else {
        win.x
    };

    let win_cy2 = i128::from(win.y) * 2 + i128::from(win.height.max(0));
    let mon_cy2 = i128::from(monitor.y) * 2 + i128::from(mon_h);
    let raw_y = if win_cy2 >= mon_cy2 {
        win.y
            .saturating_add(win.height.max(0))
            .saturating_sub(new_h)
    } else {
        win.y
    };

    IntRect {
        x: raw_x.clamp(min_x, max_x),
        y: raw_y.clamp(min_y, max_y),
        width: new_w,
        height: new_h,
    }
}

fn corner_axis_anchors(origin: i32, extent: i32, win_extent: i32, margin: i32) -> (i32, i32) {
    let fits_with_margin = i64::from(win_extent) + i64::from(margin) * 2 <= i64::from(extent);
    if fits_with_margin {
        let start = origin.saturating_add(margin);
        let end = origin
            .saturating_add(extent)
            .saturating_sub(margin)
            .saturating_sub(win_extent);
        (start, end.max(start))
    } else {
        let start = origin;
        let end = origin
            .saturating_add(extent)
            .saturating_sub(win_extent)
            .max(origin);
        (start, end)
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

    #[test]
    fn cycles_all_four_corners_clockwise() {
        let monitor = IntRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let mut win = IntRect {
            x: 1352,
            y: 8,
            width: 560,
            height: 355,
        };

        let expected = [
            (Corner::BottomRight, 1352, 717),
            (Corner::BottomLeft, 8, 717),
            (Corner::TopLeft, 8, 8),
            (Corner::TopRight, 1352, 8),
        ];

        for (exp_corner, exp_x, exp_y) in expected {
            let (corner, x, y) = next_corner_position(win, monitor, 8);
            assert_eq!((corner, x, y), (exp_corner, exp_x, exp_y));
            win.x = x;
            win.y = y;
        }
    }

    #[test]
    fn cycles_from_center_deterministically() {
        let monitor = IntRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let centered = IntRect {
            x: (1920 - 560) / 2,
            y: (1080 - 356) / 2,
            width: 560,
            height: 356,
        };
        // Exact tie breaks to TopRight as nearest, so next clockwise corner is BottomRight
        assert_eq!(
            next_corner_position(centered, monitor, 8),
            (Corner::BottomRight, 1352, 716)
        );
    }

    #[test]
    fn supports_negative_and_nonzero_monitor_origins() {
        let left_monitor = IntRect {
            x: -1920,
            y: -100,
            width: 1920,
            height: 1080,
        };
        let win = IntRect {
            x: -1912,
            y: -92,
            width: 560,
            height: 355,
        };
        assert_eq!(
            next_corner_position(win, left_monitor, 8),
            (Corner::TopRight, -568, -92)
        );

        let right_monitor = IntRect {
            x: 1920,
            y: 120,
            width: 1280,
            height: 720,
        };
        let win_br = IntRect {
            x: 2630,
            y: 470,
            width: 560,
            height: 355,
        };
        assert_eq!(
            next_corner_position(win_br, right_monitor, 10),
            (Corner::BottomLeft, 1930, 475)
        );
    }

    #[test]
    fn clamps_oversized_window_and_handles_zero_or_negative_margin() {
        let monitor = IntRect {
            x: 100,
            y: 50,
            width: 1000,
            height: 800,
        };

        // Window fits monitor without margin, but exceeds monitor with 2 * margin
        let tight = IntRect {
            x: 100,
            y: 50,
            width: 990,
            height: 790,
        };
        assert_eq!(
            next_corner_position(tight, monitor, 10),
            (Corner::TopRight, 110, 50)
        );

        // Window larger than monitor stays anchored at monitor origin
        let huge = IntRect {
            x: 200,
            y: 150,
            width: 1400,
            height: 1200,
        };
        assert_eq!(
            next_corner_position(huge, monitor, 8),
            (Corner::BottomRight, 100, 50)
        );

        // Zero and negative margins behave identically (clamped to 0)
        let normal = IntRect {
            x: 100,
            y: 50,
            width: 400,
            height: 300,
        };
        assert_eq!(
            next_corner_position(normal, monitor, 0),
            (Corner::TopRight, 700, 50)
        );
        assert_eq!(
            next_corner_position(normal, monitor, -15),
            (Corner::TopRight, 700, 50)
        );
    }

    #[test]
    fn skips_coincident_corners_when_window_matches_monitor_width() {
        let monitor = IntRect {
            x: 0,
            y: 0,
            width: 1000,
            height: 800,
        };
        let mut win = IntRect {
            x: 0,
            y: 8,
            width: 1000,
            height: 355,
        };
        let (c1, x1, y1) = next_corner_position(win, monitor, 8);
        assert_eq!((c1, x1, y1), (Corner::BottomRight, 0, 437));
        win.x = x1;
        win.y = y1;
        let (c2, x2, y2) = next_corner_position(win, monitor, 8);
        assert_eq!((c2, x2, y2), (Corner::TopLeft, 0, 8));
        win.x = x2;
        win.y = y2;
        let (c3, x3, y3) = next_corner_position(win, monitor, 8);
        assert_eq!((c3, x3, y3), (Corner::BottomRight, 0, 437));
    }

    #[test]
    fn centers_window_on_primary_negative_and_oversized_monitors() {
        let primary = IntRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(center_window_on_monitor((560, 355), primary, 8), (680, 342));

        let left = IntRect {
            x: -1920,
            y: -120,
            width: 1920,
            height: 1080,
        };
        assert_eq!(center_window_on_monitor((560, 355), left, 8), (-1240, 242));

        let small = IntRect {
            x: 1920,
            y: 0,
            width: 800,
            height: 600,
        };
        assert_eq!(center_window_on_monitor((1200, 900), small, 8), (1920, 0));
    }

    #[test]
    fn finds_current_monitor_by_center_overlap_and_nearest() {
        let monitors = [
            IntRect {
                x: -1920,
                y: 0,
                width: 1920,
                height: 1080,
            },
            IntRect {
                x: 0,
                y: 0,
                width: 2560,
                height: 1440,
            },
        ];

        assert_eq!(find_current_monitor_index(IntRect { x: 0, y: 0, width: 100, height: 100 }, &[]), None);

        // Center inside secondary right monitor
        assert_eq!(
            find_current_monitor_index(IntRect { x: 100, y: 100, width: 560, height: 355 }, &monitors),
            Some(1)
        );
        // Center inside left negative-origin monitor
        assert_eq!(
            find_current_monitor_index(IntRect { x: -400, y: 100, width: 560, height: 355 }, &monitors),
            Some(0)
        );
        // Center outside both monitors (above top edge), overlapping left monitor more
        assert_eq!(
            find_current_monitor_index(IntRect { x: -500, y: -300, width: 600, height: 350 }, &monitors),
            Some(0)
        );
        // Completely detached off-screen: falls back to nearest monitor center (right monitor)
        assert_eq!(
            find_current_monitor_index(IntRect { x: 5000, y: 5000, width: 560, height: 355 }, &monitors),
            Some(1)
        );
    }

    #[test]
    fn parses_window_size_presets_and_anchors_resize_within_monitor() {
        assert_eq!(WindowSizePreset::parse("small"), Some(WindowSizePreset::Small));
        assert_eq!(WindowSizePreset::parse("MEDIUM"), Some(WindowSizePreset::Medium));
        assert_eq!(WindowSizePreset::parse("large"), Some(WindowSizePreset::Large));
        assert_eq!(WindowSizePreset::parse("xlarge"), Some(WindowSizePreset::XLarge));
        assert_eq!(WindowSizePreset::parse("unknown"), None);
        for preset in [
            WindowSizePreset::Small,
            WindowSizePreset::Medium,
            WindowSizePreset::Large,
            WindowSizePreset::XLarge,
        ] {
            assert_eq!(WindowSizePreset::parse(preset.id()), Some(preset));
        }
        assert_eq!(WindowSizePreset::Small.logical_size(), (416.0, 274.0));
        assert_eq!(WindowSizePreset::Medium.logical_size(), (560.0, 355.0));
        assert_eq!(WindowSizePreset::Large.logical_size(), (720.0, 445.0));
        assert_eq!(WindowSizePreset::XLarge.logical_size(), (960.0, 580.0));

        let monitor = IntRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        // Parked at bottom-right: growing expands inward (up & left) keeping right/bottom anchored
        let bottom_right = IntRect {
            x: 1352,
            y: 677,
            width: 560,
            height: 355,
        };
        let grown = resize_window_in_monitor(bottom_right, (720, 445), monitor, 8);
        assert_eq!(
            grown,
            IntRect {
                x: 1192,
                y: 587,
                width: 720,
                height: 445,
            }
        );

        // Parked at top-left: growing keeps top-left anchored
        let top_left = IntRect {
            x: 8,
            y: 8,
            width: 416,
            height: 274,
        };
        assert_eq!(
            resize_window_in_monitor(top_left, (720, 445), monitor, 8),
            IntRect {
                x: 8,
                y: 8,
                width: 720,
                height: 445,
            }
        );

        // Oversized preset on a small secondary monitor clamps to monitor dimensions
        let tiny_mon = IntRect {
            x: -800,
            y: 0,
            width: 800,
            height: 500,
        };
        assert_eq!(
            resize_window_in_monitor(
                IntRect {
                    x: -600,
                    y: 40,
                    width: 416,
                    height: 274,
                },
                (960, 580),
                tiny_mon,
                8
            ),
            IntRect {
                x: -800,
                y: 0,
                width: 800,
                height: 500,
            }
        );
    }
}
