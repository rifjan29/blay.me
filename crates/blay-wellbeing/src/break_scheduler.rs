//! Break reminder scheduler driven by accumulated active time (ADR-0008).
//!
//! Active milliseconds are fed from credited `Active` time only. A reminder
//! fires once when the configured interval is reached, respects optional DND
//! and the notification toggle, and is suppressed while snoozed.

/// Signal emitted by the break scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakSignal {
    ReminderDue { wall_secs: i64 },
}

/// Snapshot for the wellbeing UI and tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BreakScheduleSnapshot {
    pub active_since_reset_secs: u64,
    pub interval_secs: u64,
    pub snoozed_until: Option<i64>,
    pub reminder_pending: bool,
}

#[derive(Debug, Clone)]
pub struct BreakScheduler {
    interval_secs: u64,
    snooze_secs: u64,
    active_ms_since_reset: u64,
    snoozed_until: Option<i64>,
    reminder_pending: bool,
}

impl BreakScheduler {
    pub fn new(interval_secs: u64, snooze_secs: u64) -> Self {
        Self {
            interval_secs: interval_secs.max(1),
            snooze_secs: snooze_secs.max(1),
            active_ms_since_reset: 0,
            snoozed_until: None,
            reminder_pending: false,
        }
    }

    pub fn set_config(&mut self, interval_secs: u64, snooze_secs: u64) {
        self.interval_secs = interval_secs.max(1);
        self.snooze_secs = snooze_secs.max(1);
    }

    /// Adds credited active time since the previous tick.
    pub fn add_active_ms(&mut self, credited_ms: u64) {
        self.active_ms_since_reset = self.active_ms_since_reset.saturating_add(credited_ms);
    }

    /// Removes active time that was previously credited but later corrected
    /// by an idle edge (ADR-0008 point 5).
    pub fn remove_active_ms(&mut self, corrected_ms: u64) {
        self.active_ms_since_reset = self.active_ms_since_reset.saturating_sub(corrected_ms);
    }

    /// Evaluates the schedule for one tick. Returns at most one reminder.
    pub fn on_tick(
        &mut self,
        wall_secs: i64,
        active_now: bool,
        dnd_active: Option<bool>,
        notifications_enabled: bool,
    ) -> Option<BreakSignal> {
        if let Some(until) = self.snoozed_until {
            if wall_secs < until {
                return None;
            }
            // Snooze elapsed: reset the accumulation and remind again once
            // the user is active (unless DND/notifications block it).
            self.snoozed_until = None;
            self.active_ms_since_reset = 0;
            if active_now
                && notifications_enabled
                && dnd_active != Some(true)
                && !self.reminder_pending
            {
                self.reminder_pending = true;
                return Some(BreakSignal::ReminderDue { wall_secs });
            }
            return None;
        }

        if !notifications_enabled || dnd_active == Some(true) {
            return None;
        }
        if self.reminder_pending || !active_now {
            return None;
        }
        let threshold_ms = self.interval_secs.saturating_mul(1000);
        if self.active_ms_since_reset >= threshold_ms {
            self.reminder_pending = true;
            return Some(BreakSignal::ReminderDue { wall_secs });
        }
        None
    }

    pub fn on_snooze(&mut self, wall_secs: i64) {
        self.reminder_pending = false;
        self.active_ms_since_reset = 0;
        self.snoozed_until = Some(wall_secs.saturating_add(self.snooze_secs as i64));
    }

    pub fn on_dismiss(&mut self) {
        self.reminder_pending = false;
        self.active_ms_since_reset = 0;
        self.snoozed_until = None;
    }

    pub fn on_break_started(&mut self) {
        self.reminder_pending = false;
        self.active_ms_since_reset = 0;
        self.snoozed_until = None;
    }

    pub fn on_break_finished(&mut self) {
        self.reminder_pending = false;
        self.active_ms_since_reset = 0;
        self.snoozed_until = None;
    }

    pub fn reset_active_accumulation(&mut self) {
        self.active_ms_since_reset = 0;
        self.reminder_pending = false;
        self.snoozed_until = None;
    }

    pub fn snapshot(&self) -> BreakScheduleSnapshot {
        BreakScheduleSnapshot {
            active_since_reset_secs: self.active_ms_since_reset / 1000,
            interval_secs: self.interval_secs,
            snoozed_until: self.snoozed_until,
            reminder_pending: self.reminder_pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reminder_fires_once_when_interval_reached_while_active() {
        let mut scheduler = BreakScheduler::new(50 * 60, 10 * 60);
        for _ in 0..10 {
            scheduler.add_active_ms(5 * 60 * 1000);
        }
        assert_eq!(
            scheduler.on_tick(1_000, true, None, true),
            Some(BreakSignal::ReminderDue { wall_secs: 1_000 })
        );
        // No repeated reminders until the user acts.
        assert_eq!(scheduler.on_tick(1_005, true, None, true), None);
    }

    #[test]
    fn disabled_notifications_and_dnd_suppress_then_defer() {
        let mut scheduler = BreakScheduler::new(60, 10);
        scheduler.add_active_ms(60_000);

        assert_eq!(scheduler.on_tick(100, true, None, false), None);
        assert_eq!(scheduler.on_tick(105, true, Some(true), true), None);
        // DND ends: the overdue reminder is delivered once.
        assert_eq!(
            scheduler.on_tick(110, true, Some(false), true),
            Some(BreakSignal::ReminderDue { wall_secs: 110 })
        );
        assert_eq!(scheduler.on_tick(115, true, None, true), None);
    }

    #[test]
    fn snooze_suppresses_until_expiry_then_reminds_when_active() {
        let mut scheduler = BreakScheduler::new(60, 10);
        scheduler.add_active_ms(60_000);
        assert!(scheduler.on_tick(100, true, None, true).is_some());

        scheduler.on_snooze(100);
        assert_eq!(scheduler.snapshot().snoozed_until, Some(110));
        assert_eq!(scheduler.snapshot().active_since_reset_secs, 0);
        for t in 101..110 {
            assert_eq!(scheduler.on_tick(t, true, None, true), None);
        }
        assert_eq!(
            scheduler.on_tick(110, true, None, true),
            Some(BreakSignal::ReminderDue { wall_secs: 110 })
        );
        // Snooze expiry while idle waits for the next Active tick.
        scheduler.on_snooze(120);
        assert_eq!(scheduler.on_tick(130, false, None, true), None);
        assert_eq!(scheduler.on_tick(131, false, None, true), None);
        assert!(scheduler.snapshot().snoozed_until.is_none());
    }

    #[test]
    fn dismiss_and_break_reset_accumulation() {
        let mut scheduler = BreakScheduler::new(60, 10);
        scheduler.add_active_ms(60_000);
        assert!(scheduler.on_tick(100, true, None, true).is_some());
        scheduler.on_dismiss();
        assert_eq!(scheduler.snapshot().active_since_reset_secs, 0);
        assert_eq!(scheduler.on_tick(105, true, None, true), None);

        scheduler.add_active_ms(60_000);
        assert!(scheduler.on_tick(200, true, None, true).is_some());
        scheduler.on_break_started();
        assert_eq!(scheduler.on_tick(205, true, None, true), None);
    }
}
