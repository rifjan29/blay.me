//! Pure wellbeing engine (ADR-0008).
//!
//! The engine is driven by `step()` calls with monotonic milliseconds and
//! wall-clock seconds supplied by the caller. It never touches the OS or a
//! database: it emits closed (and periodically partial) activity segment
//! updates plus explicit signals (gap detection, break reminder). Storage and
//! notifications are handled by the runtime that owns the engine.

use std::collections::VecDeque;

use blay_core::model::wellbeing::{
    ActivitySegment, ActivityState, WellbeingConfig, WellbeingState,
};
use blay_core::time::local_day_bounds;

use crate::break_scheduler::{BreakScheduleSnapshot, BreakScheduler, BreakSignal};
use crate::state_machine::{evaluate, Observation};

/// Default wellbeing tick interval used by the desktop runtime.
pub const DEFAULT_TICK_MS: u64 = 5_000;
/// Maximum time an open segment may stay unflushed so a crash loses at most
/// about one minute of credited activity.
pub const PARTIAL_FLUSH_MS: u64 = 60_000;
/// Extra margin added to `2 * tick` when classifying a large gap as
/// suspend/clock-jump rather than ordinary scheduling jitter.
pub const GAP_MARGIN_MS: u64 = 2_000;

/// Everything the caller observed for one tick.
#[derive(Debug, Clone)]
pub struct StepInput {
    /// Monotonic milliseconds (arbitrary origin, strictly non-decreasing).
    pub mono_ms: u64,
    /// Wall-clock Unix seconds, used for timestamps and day buckets only.
    pub wall_secs: i64,
    pub observation: Observation,
    /// `Some(true/false)` when DND can be reported, `None` when unsupported.
    pub dnd_active: Option<bool>,
    /// True when notifications for break reminders are allowed right now.
    pub notifications_enabled: bool,
    /// Expected tick cadence in milliseconds (for gap classification).
    pub tick_ms: u64,
}

impl StepInput {
    pub fn new(mono_ms: u64, wall_secs: i64, observation: Observation) -> Self {
        Self {
            mono_ms,
            wall_secs,
            observation,
            dnd_active: None,
            notifications_enabled: true,
            tick_ms: DEFAULT_TICK_MS,
        }
    }
}

/// One activity segment snapshot to persist. `final_closed == false` is a
/// periodic partial flush that replaces the previous snapshot for the same
/// `segment_started_at`; `final_closed == true` closes the segment. `pieces`
/// is split per local calendar day when the segment crosses midnight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentUpdate {
    pub segment_started_at: i64,
    pub state: ActivityState,
    pub pieces: Vec<ActivitySegment>,
    pub final_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineSignal {
    ReminderDue { wall_secs: i64 },
    GapDetected { gap_ms: u64 },
}

/// Result of one engine step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutcome {
    pub state: WellbeingState,
    /// Net change in credited active milliseconds for this tick. Negative
    /// values correct time that was credited before an idle edge proved it
    /// belonged to idle time.
    pub active_delta_ms: i64,
    pub updates: Vec<SegmentUpdate>,
    pub signals: Vec<EngineSignal>,
}

#[derive(Debug, Clone)]
struct OpenSegment {
    state: ActivityState,
    start_mono_ms: u64,
    start_wall_secs: i64,
    last_flush_mono_ms: u64,
}

/// Pure wellbeing state machine + segment accounting + break scheduler.
#[derive(Debug, Clone)]
pub struct WellbeingEngine {
    config: WellbeingConfig,
    state: WellbeingState,
    last_mono_ms: Option<u64>,
    last_wall_secs: Option<i64>,
    open: Option<OpenSegment>,
    scheduler: BreakScheduler,
}

impl WellbeingEngine {
    pub fn new(config: WellbeingConfig) -> Self {
        let scheduler = BreakScheduler::new(config.break_interval_secs, config.snooze_secs);
        Self {
            config,
            state: WellbeingState::Initializing,
            last_mono_ms: None,
            last_wall_secs: None,
            open: None,
            scheduler,
        }
    }

    pub fn config(&self) -> &WellbeingConfig {
        &self.config
    }

    /// Applies a validated configuration change. Open segments retain their
    /// state; the break scheduler picks up the new interval immediately.
    pub fn set_config(&mut self, config: WellbeingConfig) {
        self.scheduler
            .set_config(config.break_interval_secs, config.snooze_secs);
        self.config = config;
    }

    pub fn state(&self) -> WellbeingState {
        self.state
    }

    pub fn break_schedule(&self) -> BreakScheduleSnapshot {
        self.scheduler.snapshot()
    }

    pub fn snooze_reminder(&mut self, wall_secs: i64) {
        self.scheduler.on_snooze(wall_secs);
    }

    pub fn dismiss_reminder(&mut self) {
        self.scheduler.on_dismiss();
    }

    pub fn break_started(&mut self) {
        self.scheduler.on_break_started();
    }

    pub fn break_finished(&mut self) {
        self.scheduler.on_break_finished();
    }

    /// Runs one tick. Segment updates are ordered by closure; partial flushes
    /// may be returned alongside transition updates.
    pub fn step(&mut self, input: StepInput) -> StepOutcome {
        let gap_limit_ms = input
            .tick_ms
            .saturating_mul(2)
            .saturating_add(GAP_MARGIN_MS);
        let mut updates: VecDeque<SegmentUpdate> = VecDeque::new();
        let mut signals: Vec<EngineSignal> = Vec::new();

        let previous_state = self.state;
        let previous_mono = self.last_mono_ms;
        let previous_wall = self.last_wall_secs;

        let mut elapsed_ms: u64 = 0;
        let mut gap = false;
        if let (Some(last_m), Some(last_w)) = (previous_mono, previous_wall) {
            elapsed_ms = input.mono_ms.saturating_sub(last_m);
            if elapsed_ms > gap_limit_ms {
                gap = true;
                signals.push(EngineSignal::GapDetected { gap_ms: elapsed_ms });
                // Close whatever was open at the last known tick; the gap
                // itself is never credited to any state.
                if let Some(open) = self.open.take() {
                    if let Some(update) = build_update(&open, last_m, last_w, open.state, true) {
                        updates.push_back(update);
                    }
                }
                self.state = WellbeingState::Initializing;
                elapsed_ms = 0;
            }
        }

        let next_state = evaluate(self.state, &input.observation, &self.config);
        let mut active_delta_ms: i64 = 0;

        if next_state == WellbeingState::Paused {
            self.scheduler.reset_active_accumulation();
        }

        // Idle edge: Active -> Idle closes the active segment at
        // `now - idle_seconds` (ADR-0008 point 5) instead of `now`.
        let idle_edge = !gap
            && previous_state == WellbeingState::Active
            && next_state == WellbeingState::Idle
            && self.open.is_some();

        let mut handled_idle_edge = false;
        if idle_edge {
            if let Some(open) = self.open.take() {
                handled_idle_edge = true;
                let idle_secs = input.observation.idle_seconds.unwrap_or(0);
                let edge_mono = input
                    .mono_ms
                    .saturating_sub(idle_secs.saturating_mul(1_000))
                    .max(open.start_mono_ms);
                let consumed = input.mono_ms.saturating_sub(edge_mono);
                let edge_wall = input
                    .wall_secs
                    .saturating_sub(i64::try_from(consumed / 1_000).unwrap_or(i64::MAX))
                    .max(open.start_wall_secs);

                if let Some(last_m) = previous_mono {
                    if edge_mono >= last_m {
                        active_delta_ms = i64::try_from(edge_mono - last_m).unwrap_or(0);
                    } else {
                        // The idle edge reaches back before the previous tick:
                        // correct active time that was already credited.
                        let over = last_m - edge_mono;
                        let bounded = over.min(last_m.saturating_sub(open.start_mono_ms));
                        active_delta_ms = -i64::try_from(bounded).unwrap_or(0);
                    }
                }
                if let Some(update) = build_update(&open, edge_mono, edge_wall, open.state, true) {
                    updates.push_back(update);
                }
                // The idle segment starts at the edge so its duration includes
                // the time between the edge and now.
                self.open = Some(OpenSegment {
                    state: ActivityState::Idle,
                    start_mono_ms: edge_mono,
                    start_wall_secs: edge_wall,
                    last_flush_mono_ms: input.mono_ms,
                });
            }
        }
        if handled_idle_edge {
            // Handled above; nothing else to account for this tick's segment.
        } else if gap {
            // Everything before the gap was closed above; open the new state
            // at the current tick. No active time is credited for the gap.
            if let Some(new_state) = next_state.activity_state() {
                self.open = Some(OpenSegment {
                    state: new_state,
                    start_mono_ms: input.mono_ms,
                    start_wall_secs: input.wall_secs,
                    last_flush_mono_ms: input.mono_ms,
                });
            }
        } else if next_state != previous_state {
            if let Some(open) = self.open.take() {
                if let Some(update) =
                    build_update(&open, input.mono_ms, input.wall_secs, open.state, true)
                {
                    updates.push_back(update);
                }
            }
            if previous_state == WellbeingState::Active && next_state != WellbeingState::Paused {
                active_delta_ms = i64::try_from(elapsed_ms).unwrap_or(i64::MAX);
            }
            if let Some(new_state) = next_state.activity_state() {
                self.open = Some(OpenSegment {
                    state: new_state,
                    start_mono_ms: input.mono_ms,
                    start_wall_secs: input.wall_secs,
                    last_flush_mono_ms: input.mono_ms,
                });
            }
        } else {
            // Same state.
            if let Some(open) = self.open.as_mut() {
                if open.state == ActivityState::Active {
                    active_delta_ms = i64::try_from(elapsed_ms).unwrap_or(i64::MAX);
                }
                if input.mono_ms.saturating_sub(open.last_flush_mono_ms) >= PARTIAL_FLUSH_MS {
                    if let Some(update) =
                        build_update(open, input.mono_ms, input.wall_secs, open.state, false)
                    {
                        updates.push_back(update);
                    }
                    open.last_flush_mono_ms = input.mono_ms;
                }
            } else if let Some(new_state) = next_state.activity_state() {
                self.open = Some(OpenSegment {
                    state: new_state,
                    start_mono_ms: input.mono_ms,
                    start_wall_secs: input.wall_secs,
                    last_flush_mono_ms: input.mono_ms,
                });
            }
        }

        self.state = next_state;
        self.last_mono_ms = Some(input.mono_ms);
        self.last_wall_secs = Some(input.wall_secs);

        if active_delta_ms > 0 {
            self.scheduler
                .add_active_ms(u64::try_from(active_delta_ms).unwrap_or(u64::MAX));
        } else if active_delta_ms < 0 {
            self.scheduler.remove_active_ms(
                u64::try_from(active_delta_ms.saturating_abs()).unwrap_or(u64::MAX),
            );
        }

        if let Some(signal) = self.scheduler.on_tick(
            input.wall_secs,
            next_state == WellbeingState::Active,
            input.dnd_active,
            input.notifications_enabled,
        ) {
            match signal {
                BreakSignal::ReminderDue { wall_secs } => {
                    signals.push(EngineSignal::ReminderDue { wall_secs })
                }
            }
        }

        StepOutcome {
            state: next_state,
            active_delta_ms,
            updates: updates.into_iter().collect(),
            signals,
        }
    }
}

fn build_update(
    open: &OpenSegment,
    close_mono_ms: u64,
    close_wall_secs: i64,
    state: ActivityState,
    final_closed: bool,
) -> Option<SegmentUpdate> {
    let duration_ms = close_mono_ms.saturating_sub(open.start_mono_ms);
    let total_secs = duration_ms / 1_000;
    if total_secs == 0 {
        return None;
    }
    let mut pieces = Vec::new();
    let mut cursor_wall = open.start_wall_secs;
    let mut remaining = total_secs;
    let mut guard = 0_u32;
    while remaining > 0 && guard < 400 {
        guard += 1;
        let (day_key, _day_start, day_end) = local_day_bounds(cursor_wall);
        let available = (day_end.saturating_sub(cursor_wall)).max(1) as u64;
        let take = remaining.min(available);
        let start = cursor_wall;
        let end = start.saturating_add(i64::try_from(take).unwrap_or(i64::MAX));
        pieces.push(ActivitySegment {
            day_key,
            state,
            started_at: start,
            ended_at: end,
            duration_s: take,
        });
        remaining -= take;
        cursor_wall = end;
    }
    if pieces.is_empty() {
        return None;
    }
    let _ = close_wall_secs;
    Some(SegmentUpdate {
        segment_started_at: open.start_wall_secs,
        state,
        pieces,
        final_closed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BreakScheduleSnapshot;
    use blay_core::model::wellbeing::WellbeingConfig;

    fn obs(
        tracking: bool,
        locked: Option<bool>,
        idle_seconds: Option<u64>,
        suspended: bool,
    ) -> Observation {
        Observation {
            tracking_enabled: tracking,
            locked,
            idle_seconds,
            suspended,
        }
    }

    fn input(mono_ms: u64, wall_secs: i64, observation: Observation) -> StepInput {
        StepInput::new(mono_ms, wall_secs, observation)
    }

    fn total_active(outcomes: &[StepOutcome]) -> i64 {
        outcomes.iter().map(|outcome| outcome.active_delta_ms).sum()
    }

    #[test]
    fn active_time_accumulates_and_split_segments_are_flushed() {
        let mut engine = WellbeingEngine::new(WellbeingConfig::default());
        let base_wall = 1_767_225_600_i64; // local day boundary is not assumed

        let first = engine.step(input(0, base_wall, obs(true, Some(false), Some(0), false)));
        assert_eq!(first.state, WellbeingState::Active);
        assert!(first.updates.is_empty());

        let second = engine.step(input(
            5_000,
            base_wall + 5,
            obs(true, Some(false), Some(0), false),
        ));
        assert_eq!(second.state, WellbeingState::Active);
        assert_eq!(second.active_delta_ms, 5_000);
        assert!(second.updates.is_empty());

        // Partial flush at 60 s, then an ordinary tick with no update.
        let mut partial = None;
        for step in 2..=13 {
            let outcome = engine.step(input(
                step * 5_000,
                base_wall + step as i64 * 5,
                obs(true, Some(false), Some(0), false),
            ));
            assert_eq!(outcome.active_delta_ms, 5_000);
            if !outcome.updates.is_empty() {
                assert!(partial.is_none(), "only one partial flush before 70 s");
                partial = Some(outcome);
            }
        }
        let partial = partial.expect("partial flush");
        assert_eq!(partial.updates.len(), 1);
        let update = &partial.updates[0];
        assert!(!update.final_closed);
        assert_eq!(update.pieces.len(), 1);
        assert_eq!(update.pieces[0].duration_s, 60);

        // Lock transition closes the segment at now (covers from t=0).
        let locked = engine.step(input(
            70_000,
            base_wall + 70,
            obs(true, Some(true), Some(0), false),
        ));
        assert_eq!(locked.state, WellbeingState::Locked);
        assert_eq!(locked.active_delta_ms, 5_000);
        assert_eq!(locked.updates.len(), 1);
        assert!(locked.updates[0].final_closed);
        assert_eq!(locked.updates[0].pieces[0].duration_s, 70);
        assert_eq!(locked.updates[0].pieces[0].state, ActivityState::Active);
    }

    #[test]
    fn idle_edge_closes_active_segment_at_now_minus_idle_seconds() {
        let mut engine = WellbeingEngine::new(WellbeingConfig::default());
        let wall = 1_767_225_600_i64;
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        // 65 s of confirmed active ticks at the 5 s cadence.
        for step in 1..=13 {
            let idle_secs = (step as i64 * 5).saturating_sub(10).max(0) as u64;
            let outcome = engine.step(input(
                step * 5_000,
                wall + step as i64 * 5,
                obs(true, Some(false), Some(idle_secs), false),
            ));
            assert_eq!(outcome.active_delta_ms, 5_000);
        }
        // At t=70 s the OS reports 60 s idle: edge = t=10 s.
        let idle = engine.step(input(
            70_000,
            wall + 70,
            obs(true, Some(false), Some(60), false),
        ));
        assert_eq!(idle.state, WellbeingState::Idle);
        assert_eq!(idle.updates.len(), 1);
        let update = &idle.updates[0];
        assert!(update.final_closed);
        assert_eq!(update.pieces.len(), 1);
        // 65s had been credited through t=65s; the edge at t=10s keeps 10s
        // and corrects the previously credited 55s back out.
        assert_eq!(update.pieces[0].duration_s, 10);
        assert_eq!(idle.active_delta_ms, -55_000);
    }

    #[test]
    fn lock_suspend_and_gap_are_not_credited_as_active() {
        let mut engine = WellbeingEngine::new(WellbeingConfig::default());
        let wall = 1_767_225_600_i64;
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        let active = engine.step(input(
            5_000,
            wall + 5,
            obs(true, Some(false), Some(0), false),
        ));
        assert_eq!(active.active_delta_ms, 5_000);

        let locked = engine.step(input(
            10_000,
            wall + 10,
            obs(true, Some(true), Some(0), false),
        ));
        assert_eq!(locked.state, WellbeingState::Locked);
        assert_eq!(locked.active_delta_ms, 5_000);

        let unlocked = engine.step(input(
            20_000,
            wall + 20,
            obs(true, Some(false), Some(0), false),
        ));
        assert_eq!(unlocked.state, WellbeingState::Active);

        // A suspend tick marks Asleep without crediting the interval.
        let asleep = engine.step(input(
            25_000,
            wall + 25,
            obs(true, Some(false), Some(0), true),
        ));
        assert_eq!(asleep.state, WellbeingState::Asleep);

        // A huge monotonic gap (sleep/clock jump) closes the open segment at
        // the last tick, emits GapDetected, and resets to a fresh state.
        let resumed = engine.step(input(
            125_000,
            wall + 125,
            obs(true, Some(false), Some(0), false),
        ));
        assert_eq!(resumed.state, WellbeingState::Active);
        assert_eq!(resumed.active_delta_ms, 0);
        assert!(resumed
            .signals
            .iter()
            .any(|signal| matches!(signal, EngineSignal::GapDetected { gap_ms: 100_000 })));
        assert_eq!(total_active(&[active]), 5_000);
    }

    #[test]
    fn midnight_splits_one_segment_into_two_local_days() {
        let mut engine = WellbeingEngine::new(WellbeingConfig::default());
        let (day_key, _start, end) = local_day_bounds(1_767_225_600);
        let wall = end - 30; // 30 seconds before local midnight
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        for step in 1..=11 {
            engine.step(input(
                step * 5_000,
                wall + step as i64 * 5,
                obs(true, Some(false), Some(0), false),
            ));
        }
        let outcome = engine.step(input(
            60_000,
            wall + 60,
            obs(true, Some(true), Some(0), false),
        ));
        assert_eq!(outcome.state, WellbeingState::Locked);
        let update = outcome
            .updates
            .iter()
            .find(|update| update.final_closed)
            .expect("final active update");
        assert_eq!(update.pieces.len(), 2);
        assert_eq!(update.pieces[0].day_key, day_key);
        assert_eq!(update.pieces[0].duration_s, 30);
        assert_eq!(update.pieces[0].started_at, wall);
        assert_eq!(update.pieces[0].ended_at, end);
        assert_eq!(update.pieces[1].duration_s, 30);
        assert_eq!(update.pieces[1].started_at, end);
        assert_eq!(update.pieces[0].day_key.len(), 10);
        assert_ne!(update.pieces[1].day_key, update.pieces[0].day_key);
    }

    #[test]
    fn tracking_disabled_pauses_and_stops_reminders() {
        let config = WellbeingConfig {
            break_interval_secs: 15,
            ..Default::default()
        };
        let mut engine = WellbeingEngine::new(config);
        let wall = 1_767_225_600_i64;
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        for step in 1..=4 {
            engine.step(input(
                step * 5_000,
                wall + step as i64 * 5,
                obs(true, Some(false), Some(0), false),
            ));
        }
        let paused = engine.step(input(
            25_000,
            wall + 25,
            obs(false, Some(false), Some(0), false),
        ));
        assert_eq!(paused.state, WellbeingState::Paused);
        assert!(paused.updates.iter().all(|update| update.final_closed));
        assert_eq!(
            engine.break_schedule(),
            BreakScheduleSnapshot {
                active_since_reset_secs: 0,
                interval_secs: 15,
                snoozed_until: None,
                reminder_pending: false,
            }
        );

        // Re-enabling resumes from Active without retroactive credit.
        let resumed = engine.step(input(
            35_000,
            wall + 35,
            obs(true, Some(false), Some(0), false),
        ));
        assert_eq!(resumed.state, WellbeingState::Active);
        assert_eq!(resumed.active_delta_ms, 0);
    }

    #[test]
    fn break_reminder_fires_once_respects_snooze_and_dismiss() {
        let config = WellbeingConfig {
            break_interval_secs: 20,
            snooze_secs: 10,
            ..Default::default()
        };
        let mut engine = WellbeingEngine::new(config);
        let wall = 1_767_225_600_i64;
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        let mut reminder = false;
        for step in 1..=5 {
            let outcome = engine.step(input(
                step * 5_000,
                wall + step as i64 * 5,
                obs(true, Some(false), Some(0), false),
            ));
            if outcome
                .signals
                .iter()
                .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. }))
            {
                reminder = true;
            }
        }
        assert!(reminder);
        assert!(engine.break_schedule().reminder_pending);

        // No repeat while pending.
        let again = engine.step(input(
            25_000,
            wall + 25,
            obs(true, Some(false), Some(0), false),
        ));
        assert!(!again
            .signals
            .iter()
            .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. })));

        engine.snooze_reminder(wall + 25);
        assert_eq!(engine.break_schedule().snoozed_until, Some(wall + 35));
        let mut after_snooze = false;
        for step in 6..=10 {
            let outcome = engine.step(input(
                step * 5_000,
                wall + step as i64 * 5,
                obs(true, Some(false), Some(0), false),
            ));
            if outcome
                .signals
                .iter()
                .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. }))
            {
                after_snooze = true;
            }
        }
        assert!(after_snooze);

        engine.dismiss_reminder();
        assert!(!engine.break_schedule().reminder_pending);
        assert_eq!(engine.break_schedule().active_since_reset_secs, 0);
    }

    #[test]
    fn notification_toggle_and_dnd_suppress_reminders() {
        let config = WellbeingConfig {
            break_interval_secs: 10,
            ..Default::default()
        };
        let mut engine = WellbeingEngine::new(config);
        let wall = 1_767_225_600_i64;
        engine.step(input(0, wall, obs(true, Some(false), Some(0), false)));
        let mut step_input = input(10_000, wall + 10, obs(true, Some(false), Some(0), false));
        step_input.notifications_enabled = false;
        let outcome = engine.step(step_input.clone());
        assert!(!outcome
            .signals
            .iter()
            .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. })));

        step_input.mono_ms = 15_000;
        step_input.wall_secs = wall + 15;
        step_input.notifications_enabled = true;
        step_input.dnd_active = Some(true);
        let outcome = engine.step(step_input);
        assert!(!outcome
            .signals
            .iter()
            .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. })));

        let mut resumed = input(20_000, wall + 20, obs(true, Some(false), Some(0), false));
        resumed.dnd_active = Some(false);
        let outcome = engine.step(resumed);
        assert!(outcome
            .signals
            .iter()
            .any(|signal| matches!(signal, EngineSignal::ReminderDue { .. })));
    }
}
