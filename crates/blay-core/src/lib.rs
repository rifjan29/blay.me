//! Pure domain model and ports for blay.me.
//!
//! This crate never talks to the operating system, Tauri, or SQLite. Platform
//! adapters implement the ports; engines and the desktop shell depend on these
//! types.

#![forbid(unsafe_code)]

pub mod model;
pub mod ports;
pub mod time;

pub use model::capability::{Capability, CapabilityId};
pub use model::sensor::{SensorValue, UnavailabilityReason};
pub use model::telemetry::TelemetrySnapshot;
pub use model::theme::{SurfaceStyle, Theme, ThemeColor, ThemeId, ThemeIdError, DEFAULT_THEME_ID};
pub use model::wellbeing::{
    ActivitySegment, ActivityState, BreakSession, BreakSource, BreakStatus, DailyStatistics,
    FocusSession, FocusStatus, HourlyActivity, NotificationAction, NotificationKind,
    NotificationRecord, NotificationSeverity, WellbeingConfig, WellbeingState,
};
pub use model::window::{
    HiddenReasons, HideReason, MonitorInfo, PhysicalRect, SavedWindowState, WindowKind,
};
