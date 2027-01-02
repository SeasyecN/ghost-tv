//! Zero-polling sleep timer scheduler backed by a parked `Mutex + Condvar` worker.
//!
//! When unarmed, the background thread blocks indefinitely on the condition variable
//! (0% CPU, zero periodic wakeups). When armed, it waits directly until the deadline
//! and dispatches the configured expiry action onto the Tauri main thread.

use crate::i18n;
use crate::navigation::{eval_stage, show_stage_toast};
use crate::state::{emit_state, locale_of, AppState, AppStateSnapshot};
use crate::window_ops::hide_main_window;
use ghost_core::sleep_timer::{
    compute_deadline_ms, validate_sleep_minutes, SleepTimerAction, SleepTimerError,
};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

#[derive(Default)]
struct SleepTimerSchedule {
    deadline: Option<Instant>,
    ends_at_ms: Option<u64>,
    action: SleepTimerAction,
    gen: u64,
}

#[derive(Clone)]
pub(crate) struct SleepTimerController {
    inner: Arc<(Mutex<SleepTimerSchedule>, Condvar)>,
}

impl SleepTimerController {
    pub(crate) fn start(app: AppHandle) -> Self {
        let inner = Arc::new((Mutex::new(SleepTimerSchedule::default()), Condvar::new()));
        let worker_inner = Arc::clone(&inner);

        let _ = std::thread::Builder::new()
            .name("ghosttv-sleep-timer".into())
            .spawn(move || {
                let (mutex, cv) = &*worker_inner;
                loop {
                    let (fired_gen, action) = {
                        let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            let Some(deadline) = guard.deadline else {
                                guard = cv.wait(guard).unwrap_or_else(|e| e.into_inner());
                                continue;
                            };
                            let now = Instant::now();
                            if now >= deadline {
                                let fired_gen = guard.gen;
                                let action = guard.action;
                                guard.deadline = None;
                                guard.ends_at_ms = None;
                                break (fired_gen, action);
                            }
                            let wait_dur = deadline.saturating_duration_since(now);
                            let (next_guard, _) = cv
                                .wait_timeout(guard, wait_dur)
                                .unwrap_or_else(|e| e.into_inner());
                            guard = next_guard;
                        }
                    };

                    let app_main = app.clone();
                    let verify_inner = Arc::clone(&worker_inner);
                    let _ = app.run_on_main_thread(move || {
                        let still_valid = {
                            let guard = verify_inner.0.lock().unwrap_or_else(|e| e.into_inner());
                            guard.gen == fired_gen
                        };
                        if !still_valid {
                            return;
                        }
                        execute_sleep_action(&app_main, action);
                    });
                }
            });

        Self { inner }
    }

    pub(crate) fn arm(
        &self,
        minutes: u32,
        action: Option<SleepTimerAction>,
    ) -> Result<(u64, SleepTimerAction), SleepTimerError> {
        let valid = validate_sleep_minutes(minutes)?;
        let ends_at_ms = compute_deadline_ms(now_unix_ms(), valid)?;
        let deadline = Instant::now() + Duration::from_secs(u64::from(valid) * 60);

        let (mutex, cv) = &*self.inner;
        let resolved_action = {
            let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
            guard.gen = guard.gen.wrapping_add(1);
            if let Some(next_action) = action {
                guard.action = next_action;
            }
            guard.deadline = Some(deadline);
            guard.ends_at_ms = Some(ends_at_ms);
            guard.action
        };
        cv.notify_one();
        Ok((ends_at_ms, resolved_action))
    }

    pub(crate) fn set_action(&self, action: SleepTimerAction) {
        let (mutex, _) = &*self.inner;
        let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        guard.action = action;
    }

    pub(crate) fn cancel(&self) -> bool {
        let (mutex, cv) = &*self.inner;
        let was_armed = {
            let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
            let armed = guard.deadline.is_some();
            guard.gen = guard.gen.wrapping_add(1);
            guard.deadline = None;
            guard.ends_at_ms = None;
            armed
        };
        cv.notify_one();
        was_armed
    }

    pub(crate) fn status(&self) -> (Option<u64>, SleepTimerAction) {
        let (mutex, _) = &*self.inner;
        let guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        (guard.ends_at_ms, guard.action)
    }
}

fn execute_sleep_action(app: &AppHandle, action: SleepTimerAction) {
    let locale = locale_of(app);
    match action {
        SleepTimerAction::PauseAndHide => {
            // Pause without marking boss-resume so reopening later never auto-plays unexpectedly.
            eval_stage(
                app,
                "window.__GHOST_TV__ && (window.__GHOST_TV__.pauseOnly ? window.__GHOST_TV__.pauseOnly() : window.__GHOST_TV__.pauseForBoss());",
            );
            hide_main_window(app);
        }
        SleepTimerAction::PauseOnly => {
            eval_stage(
                app,
                "window.__GHOST_TV__ && (window.__GHOST_TV__.pauseOnly ? window.__GHOST_TV__.pauseOnly() : window.__GHOST_TV__.pauseForBoss());",
            );
            show_stage_toast(app, i18n::toast_sleep_timer_paused(locale));
            emit_state(app);
        }
        SleepTimerAction::QuitApp => {
            app.exit(0);
        }
    }
}

pub(crate) fn apply_sleep_timer(
    app: &AppHandle,
    minutes: Option<u32>,
    action: Option<SleepTimerAction>,
    show_toast: bool,
) -> Result<AppStateSnapshot, String> {
    let locale = locale_of(app);
    let state = app.state::<AppState>();

    match minutes {
        Some(0) => {
            if let Some(next_action) = action {
                state.sleep_timer.set_action(next_action);
            }
            let was_armed = state.sleep_timer.cancel();
            emit_state(app);
            if show_toast && was_armed {
                show_stage_toast(app, i18n::toast_sleep_timer_cancelled(locale));
            }
        }
        Some(mins) => {
            state
                .sleep_timer
                .arm(mins, action)
                .map_err(|_| i18n::err_invalid_sleep_minutes(locale).to_string())?;
            emit_state(app);
            if show_toast {
                show_stage_toast(app, &i18n::toast_sleep_timer_set(locale, mins));
            }
        }
        None => {
            if let Some(next_action) = action {
                state.sleep_timer.set_action(next_action);
            } else {
                let was_armed = state.sleep_timer.cancel();
                if show_toast && was_armed {
                    show_stage_toast(app, i18n::toast_sleep_timer_cancelled(locale));
                }
            }
            emit_state(app);
        }
    }

    Ok(state.snapshot())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_unspawned_controller() -> SleepTimerController {
        SleepTimerController {
            inner: Arc::new((Mutex::new(SleepTimerSchedule::default()), Condvar::new())),
        }
    }

    #[test]
    fn arm_set_action_and_cancel_state_transitions() {
        let controller = new_unspawned_controller();
        assert_eq!(controller.status(), (None, SleepTimerAction::PauseAndHide));
        assert!(!controller.cancel());

        assert!(controller.arm(0, None).is_err());
        assert!(controller.arm(481, None).is_err());

        let (ends_at, action) = controller
            .arm(30, Some(SleepTimerAction::PauseOnly))
            .expect("arm 30m");
        assert!(ends_at > now_unix_ms());
        assert_eq!(action, SleepTimerAction::PauseOnly);
        assert_eq!(controller.status(), (Some(ends_at), SleepTimerAction::PauseOnly));

        controller.set_action(SleepTimerAction::QuitApp);
        assert_eq!(controller.status(), (Some(ends_at), SleepTimerAction::QuitApp));

        assert!(controller.cancel());
        assert_eq!(controller.status(), (None, SleepTimerAction::QuitApp));
    }
}
