pub const LOCKED_CLIP_MAX_EXTENT: i32 = 8;

/// Pure opacity smoothing & hit-test helpers for Cursor Auto-Dodge.
#[derive(Debug, Clone, Copy)]
pub struct DodgeAnimator {
    current_alpha: f64,
    last_sent_byte: Option<u8>,
}

impl DodgeAnimator {
    pub fn new(initial_alpha: f64) -> Self {
        Self {
            current_alpha: initial_alpha.clamp(0.0, 1.0),
            last_sent_byte: None,
        }
    }

    /// Advances smooth exponential interpolation toward `target_alpha`.
    /// Returns `Some(alpha_byte)` only when the quantized 0..=255 alpha changes.
    pub fn step(&mut self, target_alpha: f64, smoothing: f64) -> Option<u8> {
        let target = target_alpha.clamp(0.0, 1.0);
        let factor = smoothing.clamp(0.05, 1.0);
        let diff = target - self.current_alpha;
        if diff.abs() < 0.004 {
            self.current_alpha = target;
        } else {
            self.current_alpha += diff * factor;
        }
        let byte = (self.current_alpha * 255.0).round().clamp(1.0, 255.0) as u8;
        if self.last_sent_byte != Some(byte) {
            self.last_sent_byte = Some(byte);
            Some(byte)
        } else {
            None
        }
    }

    pub fn force_set(&mut self, alpha: f64) -> u8 {
        self.current_alpha = alpha.clamp(0.0, 1.0);
        let byte = (self.current_alpha * 255.0).round().clamp(1.0, 255.0) as u8;
        self.last_sent_byte = Some(byte);
        byte
    }

    pub fn invalidate_cache(&mut self) {
        self.last_sent_byte = None;
    }

    /// Returns `true` when the animator has converged to `target_alpha` and already emitted
    /// the corresponding quantized alpha byte.
    pub fn is_settled(&self, target_alpha: f64) -> bool {
        let target = target_alpha.clamp(0.0, 1.0);
        let target_byte = (target * 255.0).round().clamp(1.0, 255.0) as u8;
        (target - self.current_alpha).abs() < 0.004 && self.last_sent_byte == Some(target_byte)
    }
}

pub fn point_in_padded_rect(
    px: i32,
    py: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    padding: i32,
) -> bool {
    let pad = padding.max(0);
    px >= left - pad && px <= right + pad && py >= top - pad && py <= bottom + pad
}

/// Returns `true` when the overlay should fade out to dodge the cursor.
/// Suppresses dodging when the cursor is hidden or clipped to a tiny lock box
/// (e.g. FPS/3D camera lock).
pub fn should_dodge_cursor(
    cursor_visible: bool,
    clip_size: Option<(i32, i32)>,
    cursor_in_window: bool,
) -> bool {
    if !cursor_visible {
        return false;
    }
    if matches!(
        clip_size,
        Some((w, h)) if (0..=LOCKED_CLIP_MAX_EXTENT).contains(&w)
            && (0..=LOCKED_CLIP_MAX_EXTENT).contains(&h)
    ) {
        return false;
    }
    cursor_in_window
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothly_converges_and_deduplicates_bytes() {
        let mut anim = DodgeAnimator::new(0.92);
        let mut updates = 0;
        let mut final_byte = 0;
        for _ in 0..40 {
            if let Some(b) = anim.step(0.10, 0.30) {
                updates += 1;
                final_byte = b;
            }
        }
        assert!(updates > 3);
        assert_eq!(final_byte, 26); // round(0.10 * 255)
        // Once converged, no further redundant updates are emitted
        assert_eq!(anim.step(0.10, 0.30), None);
        assert!(anim.is_settled(0.10));
        assert!(!anim.is_settled(0.92));
        anim.invalidate_cache();
        assert!(!anim.is_settled(0.10));
    }

    #[test]
    fn detects_cursor_inside_padded_window_rect() {
        assert!(point_in_padded_rect(90, 100, 100, 100, 500, 400, 16));
        assert!(!point_in_padded_rect(80, 100, 100, 100, 500, 400, 16));
    }

    #[test]
    fn suppresses_dodge_when_cursor_hidden_or_locked_to_small_clip() {
        // Hidden cursor always suppresses dodge
        assert!(!should_dodge_cursor(false, None, true));
        assert!(!should_dodge_cursor(false, Some((1920, 1080)), true));
        assert!(!should_dodge_cursor(false, Some((1, 1)), false));

        // Tiny clip boxes (0..=8 on both axes) indicate camera lock
        for clip in [(0, 0), (1, 1), (8, 8)] {
            assert!(!should_dodge_cursor(true, Some(clip), true));
            assert!(!should_dodge_cursor(true, Some(clip), false));
        }

        // Larger, partial-axis, negative, or absent clips follow cursor_in_window
        for clip in [
            None,
            Some((9, 9)),
            Some((9, 1)),
            Some((1, 9)),
            Some((1920, 1080)),
            Some((-1, -1)),
            Some((-1, 4)),
            Some((4, -1)),
        ] {
            assert!(should_dodge_cursor(true, clip, true));
            assert!(!should_dodge_cursor(true, clip, false));
        }
    }
}
