use serde::{Deserialize, Serialize};

/// Bounds and defaults for the wellbeing settings (SRS WELL-01..15).
pub const IDLE_THRESHOLD_MIN_SECS: u64 = 30;
pub const IDLE_THRESHOLD_MAX_SECS: u64 = 600;
pub const IDLE_THRESHOLD_DEFAULT_SECS: u64 = 60;

pub const BREAK_INTERVAL_MIN_MINS: u16 = 15;
pub const BREAK_INTERVAL_MAX_MINS: u16 = 180;
pub const BREAK_INTERVAL_DEFAULT_MINS: u16 = 50;

pub const BREAK_DURATION_MIN_MINS: u16 = 2;
pub const BREAK_DURATION_MAX_MINS: u16 = 30;
pub const BREAK_DURATION_DEFAULT_MINS: u16 = 5;

pub const SNOOZE_MIN_MINS: u16 = 1;
pub const SNOOZE_MAX_MINS: u16 = 60;
pub const SNOOZE_DEFAULT_MINS: u16 = 10;

pub const DAILY_TARGET_MIN_MINS: u16 = 30;
pub const DAILY_TARGET_MAX_MINS: u16 = 960;
pub const DAILY_TARGET_DEFAULT_MINS: u16 = 480;

pub const RELAX_VOLUME_MIN: f64 = 0.0;
pub const RELAX_VOLUME_MAX: f64 = 1.0;
pub const RELAX_VOLUME_DEFAULT: f64 = 0.6;

/// State exposed by the wellbeing state machine (ADR-0008). Durations are
/// tracked with a monotonic clock; `Closed` segments carry wall timestamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WellbeingState {
    Initializing,
    Active,
    Idle,
    Locked,
    Asleep,
    Paused,
}

impl WellbeingState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Initializing => "initializing",
            Self::Active => "active",
            Self::Idle => "idle",
            Self::Locked => "locked",
            Self::Asleep => "asleep",
            Self::Paused => "paused",
        }
    }

    /// Activity segments only exist for the four non-paused states.
    pub const fn activity_state(self) -> Option<ActivityState> {
        match self {
            Self::Active => Some(ActivityState::Active),
            Self::Idle => Some(ActivityState::Idle),
            Self::Locked => Some(ActivityState::Locked),
            Self::Asleep => Some(ActivityState::Asleep),
            Self::Initializing | Self::Paused => None,
        }
    }
}

/// Persisted segment state (`activity_sessions.state` CHECK constraint).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityState {
    Active,
    Idle,
    Locked,
    Asleep,
}

impl ActivityState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Idle => "idle",
            Self::Locked => "locked",
            Self::Asleep => "asleep",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "idle" => Some(Self::Idle),
            "locked" => Some(Self::Locked),
            "asleep" => Some(Self::Asleep),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakStatus {
    InProgress,
    Completed,
    Skipped,
    Snoozed,
    Interrupted,
}

impl BreakStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Skipped => "skipped",
            Self::Snoozed => "snoozed",
            Self::Interrupted => "interrupted",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            "skipped" => Some(Self::Skipped),
            "snoozed" => Some(Self::Snoozed),
            "interrupted" => Some(Self::Interrupted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakSource {
    Reminder,
    Manual,
}

impl BreakSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reminder => "reminder",
            Self::Manual => "manual",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "reminder" => Some(Self::Reminder),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusStatus {
    InProgress,
    Completed,
    Cancelled,
    Interrupted,
}

impl FocusStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Interrupted => "interrupted",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            "cancelled" => Some(Self::Cancelled),
            "interrupted" => Some(Self::Interrupted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Break,
    Thermal,
    Storage,
    Battery,
    System,
    Weather,
    Prayer,
    Reminder,
    Developer,
    Focus,
}

impl NotificationKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Break => "break",
            Self::Thermal => "thermal",
            Self::Storage => "storage",
            Self::Battery => "battery",
            Self::System => "system",
            Self::Weather => "weather",
            Self::Prayer => "prayer",
            Self::Reminder => "reminder",
            Self::Developer => "developer",
            Self::Focus => "focus",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationSeverity {
    Info,
    Warning,
    Critical,
}

impl NotificationSeverity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationAction {
    Shown,
    Snoozed,
    OpenedRelax,
    Dismissed,
}

impl NotificationAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shown => "shown",
            Self::Snoozed => "snoozed",
            Self::OpenedRelax => "opened_relax",
            Self::Dismissed => "dismissed",
        }
    }
}

/// Validated wellbeing configuration derived from `AppSettings`.
#[derive(Debug, Clone, PartialEq)]
pub struct WellbeingConfig {
    pub tracking_enabled: bool,
    pub idle_threshold_secs: u64,
    pub break_interval_secs: u64,
    pub break_duration_secs: u64,
    pub snooze_secs: u64,
    pub break_notifications_enabled: bool,
    pub relax_volume: f64,
    pub daily_target_secs: u64,
}

impl Default for WellbeingConfig {
    fn default() -> Self {
        Self {
            tracking_enabled: true,
            idle_threshold_secs: IDLE_THRESHOLD_DEFAULT_SECS,
            break_interval_secs: u64::from(BREAK_INTERVAL_DEFAULT_MINS) * 60,
            break_duration_secs: u64::from(BREAK_DURATION_DEFAULT_MINS) * 60,
            snooze_secs: u64::from(SNOOZE_DEFAULT_MINS) * 60,
            break_notifications_enabled: true,
            relax_volume: RELAX_VOLUME_DEFAULT,
            daily_target_secs: u64::from(DAILY_TARGET_DEFAULT_MINS) * 60,
        }
    }
}

/// One closed activity segment ready to persist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivitySegment {
    pub day_key: String,
    pub state: ActivityState,
    pub started_at: i64,
    pub ended_at: i64,
    pub duration_s: u64,
}

/// One daily wellbeing+metric summary row (`daily_statistics`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailyStatistics {
    pub day_key: String,
    pub active_seconds: u64,
    pub idle_seconds: u64,
    pub locked_seconds: u64,
    pub focus_seconds: u64,
    pub break_seconds: u64,
    pub breaks_completed: u64,
    pub avg_cpu_pct: Option<f64>,
    pub avg_ram_pct: Option<f64>,
    pub max_temp_c: Option<f64>,
    pub min_battery_pct: Option<f64>,
    pub health_score_avg: Option<i64>,
    pub health_coverage_pct: Option<i64>,
}

/// One hourly slice of today's activity timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HourlyActivity {
    pub hour: u8,
    pub active_seconds: u64,
    pub idle_seconds: u64,
    pub locked_seconds: u64,
}

/// One persisted break/relax session (`break_sessions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakSession {
    pub id: i64,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub planned_seconds: u64,
    pub actual_seconds: Option<u64>,
    pub status: BreakStatus,
    pub source: BreakSource,
}

/// One persisted focus session (`focus_sessions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSession {
    pub id: i64,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub active_seconds: u64,
    pub status: FocusStatus,
}

/// One notification history row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationRecord {
    pub id: i64,
    pub ts: i64,
    pub kind: NotificationKind,
    pub severity: NotificationSeverity,
    pub action: NotificationAction,
    pub snooze_until: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_adr_0008() {
        let config = WellbeingConfig::default();
        assert!(config.tracking_enabled);
        assert_eq!(config.idle_threshold_secs, 60);
        assert_eq!(config.break_interval_secs, 50 * 60);
        assert_eq!(config.break_duration_secs, 5 * 60);
        assert_eq!(config.snooze_secs, 10 * 60);
        assert!(config.break_notifications_enabled);
        assert!((config.relax_volume - 0.6).abs() < f64::EPSILON);
        assert_eq!(config.daily_target_secs, 480 * 60);
    }

    #[test]
    fn state_strings_round_trip_closed_enums() {
        for state in [
            ActivityState::Active,
            ActivityState::Idle,
            ActivityState::Locked,
            ActivityState::Asleep,
        ] {
            assert_eq!(ActivityState::parse(state.as_str()), Some(state));
        }
        assert_eq!(ActivityState::parse("paused"), None);
        assert_eq!(
            WellbeingState::Active.activity_state(),
            Some(ActivityState::Active)
        );
        assert_eq!(WellbeingState::Paused.activity_state(), None);
        assert_eq!(WellbeingState::Initializing.activity_state(), None);

        for status in [
            BreakStatus::InProgress,
            BreakStatus::Completed,
            BreakStatus::Skipped,
            BreakStatus::Snoozed,
            BreakStatus::Interrupted,
        ] {
            assert_eq!(BreakStatus::parse(status.as_str()), Some(status));
        }
        for status in [
            FocusStatus::InProgress,
            FocusStatus::Completed,
            FocusStatus::Cancelled,
            FocusStatus::Interrupted,
        ] {
            assert_eq!(FocusStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(BreakSource::parse("reminder"), Some(BreakSource::Reminder));
        assert_eq!(BreakSource::parse("auto"), None);
    }
}
