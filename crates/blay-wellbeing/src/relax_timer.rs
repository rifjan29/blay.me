//! Timestamp-based Relax countdown (ADR-0010).
//!
//! The timer stores a wall-clock target (`end_at_ms`) rather than accumulating
//! `setInterval` ticks, so drift does not affect the countdown. System suspend
//! pauses the timer by preserving the remaining milliseconds and clearing the
//! target; resume anchors a fresh target.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelaxTimer {
    planned_secs: u64,
    remaining_ms: u64,
    end_at_ms: Option<i64>,
    paused: bool,
}

impl RelaxTimer {
    pub fn new(planned_secs: u64) -> Self {
        let planned = planned_secs.max(1);
        Self {
            planned_secs: planned,
            remaining_ms: planned.saturating_mul(1000),
            end_at_ms: None,
            paused: true,
        }
    }

    pub fn start(&mut self, now_ms: i64) {
        if self.remaining_ms == 0 {
            self.remaining_ms = self.planned_secs.saturating_mul(1000);
        }
        self.end_at_ms = Some(now_ms.saturating_add(self.remaining_ms as i64));
        self.paused = false;
    }

    pub fn pause(&mut self, now_ms: i64) {
        if let Some(end_at) = self.end_at_ms.take() {
            let remaining = end_at.saturating_sub(now_ms).max(0) as u64;
            self.remaining_ms = remaining.min(self.planned_secs.saturating_mul(1000));
        }
        self.paused = true;
    }

    pub fn resume(&mut self, now_ms: i64) {
        if self.remaining_ms > 0 {
            self.end_at_ms = Some(now_ms.saturating_add(self.remaining_ms as i64));
            self.paused = false;
        }
    }

    /// Resets the countdown to its planned duration. Preserves whether the
    /// timer was paused or running.
    pub fn reset(&mut self, now_ms: i64, planned_secs: Option<u64>) {
        if let Some(planned) = planned_secs {
            self.planned_secs = planned.max(1);
        }
        self.remaining_ms = self.planned_secs.saturating_mul(1000);
        if self.paused {
            self.end_at_ms = None;
        } else {
            self.end_at_ms = Some(now_ms.saturating_add(self.remaining_ms as i64));
        }
    }

    /// Remaining whole seconds (rounded up so the display reaches 0 only at
    /// the target).
    pub fn remaining_secs(&mut self, now_ms: i64) -> u64 {
        if let Some(end_at) = self.end_at_ms {
            let remaining = end_at.saturating_sub(now_ms).max(0) as u64;
            self.remaining_ms = remaining.min(self.planned_secs.saturating_mul(1000));
        }
        self.remaining_ms.div_ceil(1000)
    }

    pub fn remaining_ms(&self) -> u64 {
        self.remaining_ms
    }

    pub fn planned_secs(&self) -> u64 {
        self.planned_secs
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn is_finished(&self) -> bool {
        self.remaining_ms == 0
    }

    pub fn end_at_ms(&self) -> Option<i64> {
        self.end_at_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down_from_a_timestamp_and_finishes_at_zero() {
        let mut timer = RelaxTimer::new(5 * 60);
        assert!(timer.is_paused());
        assert_eq!(timer.remaining_secs(1_000), 300);

        timer.start(1_000);
        assert_eq!(timer.end_at_ms(), Some(301_000));
        assert_eq!(timer.remaining_secs(61_000), 240);
        assert_eq!(timer.remaining_secs(301_000), 0);
        assert!(timer.is_finished());
    }

    #[test]
    fn suspend_pause_preserves_remaining_and_resume_reanchors() {
        let mut timer = RelaxTimer::new(300);
        timer.start(0);
        assert_eq!(timer.remaining_secs(100_000), 200);
        // Suspend at t=100s; resume at t=1000s. The 900s gap is not counted.
        timer.pause(100_000);
        assert!(timer.is_paused());
        assert_eq!(timer.remaining_secs(1_000_000), 200);
        timer.resume(1_000_000);
        assert_eq!(timer.end_at_ms(), Some(1_200_000));
        assert_eq!(timer.remaining_secs(1_100_000), 100);
    }

    #[test]
    fn reset_restores_planned_duration_and_keeps_run_state() {
        let mut timer = RelaxTimer::new(300);
        timer.start(0);
        assert_eq!(timer.remaining_secs(250_000), 50);
        timer.reset(250_000, Some(120));
        assert_eq!(timer.planned_secs(), 120);
        assert_eq!(timer.remaining_secs(260_000), 110);
        timer.pause(260_000);
        timer.reset(300_000, None);
        assert_eq!(timer.remaining_secs(400_000), 120);
        assert!(timer.is_paused());
    }
}
