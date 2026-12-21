//! Pure wellbeing state machine (ADR-0008).
//!
//! `evaluate` has no clock, no OS access, and no side effects; the engine in
//! `engine.rs` applies it on each tick while handling timing, segments, break
//! scheduling, and focus accounting.

use blay_core::model::wellbeing::{WellbeingConfig, WellbeingState};

/// Snapshot of the OS signals observed at one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Observation {
    pub tracking_enabled: bool,
    /// `Some(true/false)` when the session lock state is known, `None` when
    /// the platform cannot report it (degraded mode relies on events instead).
    pub locked: Option<bool>,
    /// OS idle seconds; `None` when idle detection is unavailable.
    pub idle_seconds: Option<u64>,
    /// True while the OS reports the machine suspended/asleep.
    pub suspended: bool,
}

/// Resolves the next wellbeing state from the current state and observation.
pub fn evaluate(
    current: WellbeingState,
    observation: &Observation,
    config: &WellbeingConfig,
) -> WellbeingState {
    if !observation.tracking_enabled {
        return WellbeingState::Paused;
    }
    if observation.suspended {
        return WellbeingState::Asleep;
    }

    let idle = observation
        .idle_seconds
        .is_some_and(|seconds| seconds >= config.idle_threshold_secs);
    let locked = observation.locked;

    match current {
        WellbeingState::Paused | WellbeingState::Initializing => {
            if locked == Some(true) {
                WellbeingState::Locked
            } else if idle {
                WellbeingState::Idle
            } else {
                WellbeingState::Active
            }
        }
        WellbeingState::Asleep => {
            if locked == Some(true) {
                WellbeingState::Locked
            } else if idle {
                WellbeingState::Idle
            } else {
                WellbeingState::Active
            }
        }
        WellbeingState::Locked => {
            if locked == Some(false) {
                if idle {
                    WellbeingState::Idle
                } else {
                    WellbeingState::Active
                }
            } else {
                WellbeingState::Locked
            }
        }
        WellbeingState::Idle => {
            if locked == Some(true) {
                WellbeingState::Locked
            } else if idle {
                WellbeingState::Idle
            } else {
                // Idle detection became unavailable or input returned.
                WellbeingState::Active
            }
        }
        WellbeingState::Active => {
            if locked == Some(true) {
                WellbeingState::Locked
            } else if idle {
                WellbeingState::Idle
            } else {
                WellbeingState::Active
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> WellbeingConfig {
        WellbeingConfig::default()
    }

    fn obs(
        tracking: bool,
        locked: Option<bool>,
        idle: Option<u64>,
        suspended: bool,
    ) -> Observation {
        Observation {
            tracking_enabled: tracking,
            locked,
            idle_seconds: idle,
            suspended,
        }
    }

    #[test]
    fn tracking_off_always_pauses() {
        for state in [
            WellbeingState::Initializing,
            WellbeingState::Active,
            WellbeingState::Idle,
            WellbeingState::Locked,
            WellbeingState::Asleep,
            WellbeingState::Paused,
        ] {
            assert_eq!(
                evaluate(state, &obs(false, Some(false), Some(0), false), &config()),
                WellbeingState::Paused
            );
        }
    }

    #[test]
    fn suspend_dominates_and_resume_resolves_from_signals() {
        let cfg = config();
        assert_eq!(
            evaluate(
                WellbeingState::Active,
                &obs(true, Some(false), Some(0), true),
                &cfg
            ),
            WellbeingState::Asleep
        );
        assert_eq!(
            evaluate(
                WellbeingState::Asleep,
                &obs(true, Some(false), Some(0), false),
                &cfg
            ),
            WellbeingState::Active
        );
        assert_eq!(
            evaluate(
                WellbeingState::Asleep,
                &obs(true, Some(true), Some(0), false),
                &cfg
            ),
            WellbeingState::Locked
        );
        assert_eq!(
            evaluate(
                WellbeingState::Asleep,
                &obs(true, None, Some(120), false),
                &cfg
            ),
            WellbeingState::Idle
        );
    }

    #[test]
    fn idle_threshold_boundary_is_inclusive() {
        let cfg = config();
        assert_eq!(
            evaluate(
                WellbeingState::Active,
                &obs(true, None, Some(59), false),
                &cfg
            ),
            WellbeingState::Active
        );
        assert_eq!(
            evaluate(
                WellbeingState::Active,
                &obs(true, None, Some(60), false),
                &cfg
            ),
            WellbeingState::Idle
        );
        assert_eq!(
            evaluate(
                WellbeingState::Idle,
                &obs(true, None, Some(59), false),
                &cfg
            ),
            WellbeingState::Active
        );
    }

    #[test]
    fn locked_requires_explicit_unlock_to_leave() {
        let cfg = config();
        assert_eq!(
            evaluate(
                WellbeingState::Locked,
                &obs(true, None, Some(0), false),
                &cfg
            ),
            WellbeingState::Locked
        );
        assert_eq!(
            evaluate(
                WellbeingState::Locked,
                &obs(true, Some(true), Some(0), false),
                &cfg
            ),
            WellbeingState::Locked
        );
        assert_eq!(
            evaluate(
                WellbeingState::Locked,
                &obs(true, Some(false), Some(0), false),
                &cfg
            ),
            WellbeingState::Active
        );
        assert_eq!(
            evaluate(
                WellbeingState::Locked,
                &obs(true, Some(false), Some(100), false),
                &cfg
            ),
            WellbeingState::Idle
        );
    }

    #[test]
    fn unavailable_idle_falls_back_to_lock_and_awake_signals() {
        let cfg = config();
        assert_eq!(
            evaluate(
                WellbeingState::Active,
                &obs(true, Some(false), None, false),
                &cfg
            ),
            WellbeingState::Active
        );
        assert_eq!(
            evaluate(
                WellbeingState::Idle,
                &obs(true, Some(false), None, false),
                &cfg
            ),
            WellbeingState::Active
        );
        assert_eq!(
            evaluate(
                WellbeingState::Active,
                &obs(true, Some(true), None, false),
                &cfg
            ),
            WellbeingState::Locked
        );
    }
}
