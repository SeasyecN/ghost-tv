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
    }

    #[test]
    fn detects_cursor_inside_padded_window_rect() {
        assert!(point_in_padded_rect(90, 100, 100, 100, 500, 400, 16));
        assert!(!point_in_padded_rect(80, 100, 100, 100, 500, 400, 16));
    }
}
