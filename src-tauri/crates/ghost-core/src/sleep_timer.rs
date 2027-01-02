//! Pure-Rust sleep timer domain logic (presets, validation, and deadline math).

use serde::{Deserialize, Serialize};

pub const MIN_SLEEP_MINUTES: u32 = 1;
pub const MAX_SLEEP_MINUTES: u32 = 480;
pub const SLEEP_PRESET_MINUTES: [u32; 5] = [15, 30, 45, 60, 90];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum SleepTimerAction {
    #[default]
    PauseAndHide,
    PauseOnly,
    QuitApp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SleepTimerError {
    InvalidDuration,
}

pub fn validate_sleep_minutes(minutes: u32) -> Result<u32, SleepTimerError> {
    if !(MIN_SLEEP_MINUTES..=MAX_SLEEP_MINUTES).contains(&minutes) {
        return Err(SleepTimerError::InvalidDuration);
    }
    Ok(minutes)
}

pub fn compute_deadline_ms(now_ms: u64, minutes: u32) -> Result<u64, SleepTimerError> {
    let valid = validate_sleep_minutes(minutes)?;
    Ok(now_ms.saturating_add(u64::from(valid) * 60_000))
}

pub fn remaining_seconds(now_ms: u64, ends_at_ms: u64) -> u64 {
    let diff = ends_at_ms.saturating_sub(now_ms);
    if diff == 0 {
        0
    } else {
        diff.div_ceil(1_000)
    }
}

pub fn remaining_minutes_ceil(now_ms: u64, ends_at_ms: u64) -> u32 {
    let secs = remaining_seconds(now_ms, ends_at_ms);
    if secs == 0 {
        0
    } else {
        secs.div_ceil(60).min(u64::from(u32::MAX)) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_duration_bounds() {
        assert_eq!(validate_sleep_minutes(0), Err(SleepTimerError::InvalidDuration));
        assert_eq!(
            validate_sleep_minutes(MAX_SLEEP_MINUTES + 1),
            Err(SleepTimerError::InvalidDuration)
        );
        assert_eq!(validate_sleep_minutes(1), Ok(1));
        assert_eq!(validate_sleep_minutes(30), Ok(30));
        assert_eq!(validate_sleep_minutes(MAX_SLEEP_MINUTES), Ok(MAX_SLEEP_MINUTES));
    }

    #[test]
    fn computes_deadline_and_remaining_time() {
        let now = 1_700_000_000_000u64;
        let deadline = compute_deadline_ms(now, 30).expect("valid deadline");
        assert_eq!(deadline, now + 1_800_000);
        assert_eq!(remaining_seconds(now, deadline), 1800);
        assert_eq!(remaining_minutes_ceil(now, deadline), 30);

        // 500ms before expiry still rounds up to 1s / 1m so UI never shows 0m while armed.
        assert_eq!(remaining_seconds(deadline - 500, deadline), 1);
        assert_eq!(remaining_minutes_ceil(deadline - 500, deadline), 1);

        // At or past expiry reports 0.
        assert_eq!(remaining_seconds(deadline, deadline), 0);
        assert_eq!(remaining_seconds(deadline + 5_000, deadline), 0);
        assert_eq!(remaining_minutes_ceil(deadline + 5_000, deadline), 0);
    }

    #[test]
    fn round_trips_action_json() {
        for (action, expected) in [
            (SleepTimerAction::PauseAndHide, "\"pauseAndHide\""),
            (SleepTimerAction::PauseOnly, "\"pauseOnly\""),
            (SleepTimerAction::QuitApp, "\"quitApp\""),
        ] {
            let encoded = serde_json::to_string(&action).expect("serialize");
            assert_eq!(encoded, expected);
            let decoded: SleepTimerAction = serde_json::from_str(&encoded).expect("deserialize");
            assert_eq!(decoded, action);
        }
    }
}
