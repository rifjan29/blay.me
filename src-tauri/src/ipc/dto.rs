//! IPC data transfer objects.
//!
//! Every payload crossing the Tauri IPC boundary is a typed struct with a
//! closed shape. Input structs use `#[serde(deny_unknown_fields)]` so unknown
//! or injected fields fail validation closed (ADR-0009).

use blay_core::model::capability::{Capability, CapabilityId};
use blay_core::model::settings::{
    AppSettings, DesktopPetConfig, DisplayMode, Language, PollingConfig, RetentionConfig,
};
use blay_core::model::telemetry::TelemetrySnapshot;
use blay_core::model::theme::Theme;
use blay_core::model::wellbeing::{
    BreakSource, DailyStatistics, HourlyActivity, NotificationAction, NotificationKind,
    NotificationRecord, NotificationSeverity, WellbeingState,
};
use blay_core::model::window::{HideReason, MonitorInfo};
use blay_monitoring::SeriesSnapshot;
use blay_recommendations::Evaluation;
use blay_storage::StorageHealth;
use blay_wellbeing::BreakScheduleSnapshot;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Theme DTOs
// ---------------------------------------------------------------------------

/// Wire representation of a persisted theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeDto {
    pub id: String,
    pub name: String,
    pub color_theme: String,
    pub surface_style: String,
}

impl From<&Theme> for ThemeDto {
    fn from(theme: &Theme) -> Self {
        Self {
            id: theme.id.to_string(),
            name: theme.name.clone(),
            color_theme: theme.id.color().as_str().to_owned(),
            surface_style: theme.id.surface().as_str().to_owned(),
        }
    }
}

/// Theme selection including the System mode flag. Broadcast as
/// `theme:selection_changed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeSelectionDto {
    pub theme_id: String,
    pub name: String,
    pub color_theme: String,
    pub surface_style: String,
    pub follows_system: bool,
}

impl ThemeSelectionDto {
    pub fn new(theme: &Theme, follows_system: bool) -> Self {
        Self {
            theme_id: theme.id.to_string(),
            name: theme.name.clone(),
            color_theme: theme.id.color().as_str().to_owned(),
            surface_style: theme.id.surface().as_str().to_owned(),
            follows_system,
        }
    }
}

// ---------------------------------------------------------------------------
// Settings DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PollingDto {
    pub cpu_ram_sec: u64,
    pub network_sec: u64,
    pub thermal_sec: u64,
    pub gpu_sec: u64,
    pub battery_sec: u64,
    pub storage_sec: u64,
    pub system_sec: u64,
    pub processes_sec: u64,
}

impl From<&PollingConfig> for PollingDto {
    fn from(config: &PollingConfig) -> Self {
        Self {
            cpu_ram_sec: config.cpu_ram.as_secs(),
            network_sec: config.network.as_secs(),
            thermal_sec: config.thermal.as_secs(),
            gpu_sec: config.gpu.as_secs(),
            battery_sec: config.battery.as_secs(),
            storage_sec: config.storage.as_secs(),
            system_sec: config.system.as_secs(),
            processes_sec: config.processes.as_secs(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetentionDto {
    pub snapshots_days: u16,
    pub hourly_days: u16,
    pub daily_days: u16,
    pub notifications_days: u16,
    pub activity_days: u16,
}

impl From<&RetentionConfig> for RetentionDto {
    fn from(config: &RetentionConfig) -> Self {
        Self {
            snapshots_days: config.snapshots_days,
            hourly_days: config.hourly_days,
            daily_days: config.daily_days,
            notifications_days: config.notifications_days,
            activity_days: config.activity_sessions_days,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WellbeingSettingsDto {
    pub tracking_enabled: bool,
    pub idle_threshold_sec: u64,
    pub break_interval_min: u16,
    pub break_duration_min: u16,
    pub snooze_min: u16,
    pub break_notifications_enabled: bool,
    pub relax_volume: f64,
    pub daily_target_min: u16,
}

impl From<&AppSettings> for WellbeingSettingsDto {
    fn from(settings: &AppSettings) -> Self {
        let wellbeing = &settings.wellbeing;
        Self {
            tracking_enabled: wellbeing.tracking_enabled,
            idle_threshold_sec: wellbeing.idle_threshold_secs,
            break_interval_min: u16::try_from(wellbeing.break_interval_secs / 60)
                .unwrap_or(u16::MAX),
            break_duration_min: u16::try_from(wellbeing.break_duration_secs / 60)
                .unwrap_or(u16::MAX),
            snooze_min: u16::try_from(wellbeing.snooze_secs / 60).unwrap_or(u16::MAX),
            break_notifications_enabled: wellbeing.break_notifications_enabled,
            relax_volume: wellbeing.relax_volume,
            daily_target_min: u16::try_from(wellbeing.daily_target_secs / 60).unwrap_or(u16::MAX),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopPetSettingsDto {
    pub enabled: bool,
    pub free_roaming: bool,
    pub screen_edge_surprises: bool,
    pub cursor_interaction: bool,
    pub random_behaviors: bool,
    pub smart_reactions: bool,
    pub always_on_top: bool,
    pub roaming_speed: f64,
    pub surprise_frequency: f64,
    pub interaction_intensity: f64,
    pub quiet_hours_enabled: bool,
    pub quiet_hours_start_min: u16,
    pub quiet_hours_end_min: u16,
}

impl From<&DesktopPetConfig> for DesktopPetSettingsDto {
    fn from(pet: &DesktopPetConfig) -> Self {
        Self {
            enabled: pet.enabled,
            free_roaming: pet.free_roaming,
            screen_edge_surprises: pet.screen_edge_surprises,
            cursor_interaction: pet.cursor_interaction,
            random_behaviors: pet.random_behaviors,
            smart_reactions: pet.smart_reactions,
            always_on_top: pet.always_on_top,
            roaming_speed: pet.roaming_speed,
            surprise_frequency: pet.surprise_frequency,
            interaction_intensity: pet.interaction_intensity,
            quiet_hours_enabled: pet.quiet_hours_enabled,
            quiet_hours_start_min: pet.quiet_hours_start_min,
            quiet_hours_end_min: pet.quiet_hours_end_min,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub language: Language,
    pub display_mode: DisplayMode,
    pub widget_always_on_top: bool,
    pub widget_opacity: f64,
    pub launch_at_startup: bool,
    pub notifications_enabled: bool,
    pub polling: PollingDto,
    pub retention: RetentionDto,
    pub wellbeing: WellbeingSettingsDto,
    pub desktop_pet: DesktopPetSettingsDto,
}

impl From<&AppSettings> for SettingsDto {
    fn from(settings: &AppSettings) -> Self {
        Self {
            language: settings.language,
            display_mode: settings.display_mode,
            widget_always_on_top: settings.widget_always_on_top,
            widget_opacity: settings.widget_opacity,
            launch_at_startup: settings.launch_at_startup,
            notifications_enabled: settings.notifications_enabled,
            polling: PollingDto::from(&settings.polling),
            retention: RetentionDto::from(&settings.retention),
            wellbeing: WellbeingSettingsDto::from(settings),
            desktop_pet: DesktopPetSettingsDto::from(&settings.desktop_pet),
        }
    }
}

// ---------------------------------------------------------------------------
// Wellbeing DTOs (Phase 3)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyStatisticsDto {
    pub day_key: String,
    pub active_seconds: u64,
    pub idle_seconds: u64,
    pub locked_seconds: u64,
    pub focus_seconds: u64,
    pub break_seconds: u64,
    pub breaks_completed: u64,
}

impl DailyStatisticsDto {
    pub fn zero(day_key: &str) -> Self {
        Self {
            day_key: day_key.to_owned(),
            active_seconds: 0,
            idle_seconds: 0,
            locked_seconds: 0,
            focus_seconds: 0,
            break_seconds: 0,
            breaks_completed: 0,
        }
    }
}

impl From<&DailyStatistics> for DailyStatisticsDto {
    fn from(row: &DailyStatistics) -> Self {
        Self {
            day_key: row.day_key.clone(),
            active_seconds: row.active_seconds,
            idle_seconds: row.idle_seconds,
            locked_seconds: row.locked_seconds,
            focus_seconds: row.focus_seconds,
            break_seconds: row.break_seconds,
            breaks_completed: row.breaks_completed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyActivityDto {
    pub hour: u8,
    pub active_seconds: u64,
    pub idle_seconds: u64,
    pub locked_seconds: u64,
}

impl From<&HourlyActivity> for HourlyActivityDto {
    fn from(slice: &HourlyActivity) -> Self {
        Self {
            hour: slice.hour,
            active_seconds: slice.active_seconds,
            idle_seconds: slice.idle_seconds,
            locked_seconds: slice.locked_seconds,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakScheduleDto {
    pub active_since_reset_secs: u64,
    pub interval_secs: u64,
    pub snoozed_until: Option<i64>,
    pub reminder_pending: bool,
}

impl From<BreakScheduleSnapshot> for BreakScheduleDto {
    fn from(snapshot: BreakScheduleSnapshot) -> Self {
        Self {
            active_since_reset_secs: snapshot.active_since_reset_secs,
            interval_secs: snapshot.interval_secs,
            snoozed_until: snapshot.snoozed_until,
            reminder_pending: snapshot.reminder_pending,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusSessionDto {
    pub active: bool,
    pub started_at: Option<i64>,
    pub active_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelaxSessionDto {
    pub active: bool,
    pub session_id: Option<i64>,
    pub started_at: Option<i64>,
    pub planned_seconds: u64,
    pub source: Option<BreakSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationRecordDto {
    pub id: i64,
    pub ts: i64,
    pub kind: NotificationKind,
    pub severity: NotificationSeverity,
    pub action: NotificationAction,
    pub snooze_until: Option<i64>,
}

impl From<&NotificationRecord> for NotificationRecordDto {
    fn from(record: &NotificationRecord) -> Self {
        Self {
            id: record.id,
            ts: record.ts,
            kind: record.kind,
            severity: record.severity,
            action: record.action,
            snooze_until: record.snooze_until,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WellbeingStateDto {
    pub state: WellbeingState,
    pub tracking_enabled: bool,
    pub daily_target_secs: u64,
    pub today: DailyStatisticsDto,
    pub hourly: Vec<HourlyActivityDto>,
    pub weekly: Vec<DailyStatisticsDto>,
    pub break_schedule: BreakScheduleDto,
    pub focus: FocusSessionDto,
    pub relax: RelaxSessionDto,
    pub notifications: Vec<NotificationRecordDto>,
    /// Cached OS Do Not Disturb reading (`None` when the platform cannot
    /// report it). The desktop pet uses this to suppress roaming/surprises.
    pub dnd_active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakStartedDto {
    pub session_id: i64,
    pub started_at: i64,
    pub planned_seconds: u64,
    pub source: BreakSource,
}

/// Payload of `app:toast` (reminder toast; action buttons live in the UI).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastDto {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub created_at: i64,
}

// ---------------------------------------------------------------------------
// Capabilities and monitors
// ---------------------------------------------------------------------------

/// Stable snake_case identifier for a capability.
pub fn capability_id_str(id: CapabilityId) -> &'static str {
    match id {
        CapabilityId::CpuUsage => "cpu_usage",
        CapabilityId::Memory => "memory",
        CapabilityId::Swap => "swap",
        CapabilityId::CpuFrequency => "cpu_frequency",
        CapabilityId::Gpu => "gpu",
        CapabilityId::Thermal => "thermal",
        CapabilityId::Fan => "fan",
        CapabilityId::Storage => "storage",
        CapabilityId::Battery => "battery",
        CapabilityId::BatteryHealth => "battery_health",
        CapabilityId::Network => "network",
        CapabilityId::Processes => "processes",
        CapabilityId::Uptime => "uptime",
        CapabilityId::IdleDetection => "idle_detection",
        CapabilityId::LockDetection => "lock_detection",
        CapabilityId::SuspendDetection => "suspend_detection",
        CapabilityId::ForegroundFullscreen => "foreground_fullscreen",
        CapabilityId::Dnd => "dnd",
        CapabilityId::Notifications => "notifications",
        CapabilityId::Autostart => "autostart",
        CapabilityId::Tray => "tray",
        CapabilityId::Transparency => "transparency",
        CapabilityId::WindowPositioning => "window_positioning",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityDto {
    pub id: String,
    pub available: bool,
    pub reason: Option<String>,
}

impl From<&Capability> for CapabilityDto {
    fn from(capability: &Capability) -> Self {
        Self {
            id: capability_id_str(capability.id).to_owned(),
            available: capability.available,
            reason: capability.reason.map(|reason| reason.code().to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDto {
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

impl From<&MonitorInfo> for MonitorDto {
    fn from(monitor: &MonitorInfo) -> Self {
        Self {
            name: monitor.name.clone(),
            x: monitor.x,
            y: monitor.y,
            width: monitor.width,
            height: monitor.height,
            scale_factor: monitor.scale_factor,
            is_primary: monitor.is_primary,
        }
    }
}

// ---------------------------------------------------------------------------
// Telemetry DTOs
// ---------------------------------------------------------------------------

/// Fixed-size real-time series (oldest → newest). Missing values are simply
/// absent from the series; no fake zeroes are inserted.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesDto {
    pub cpu_pct: Vec<f64>,
    pub memory_pct: Vec<f64>,
    pub net_rx_bps: Vec<f64>,
    pub net_tx_bps: Vec<f64>,
    pub temp_c: Vec<f64>,
}

impl From<SeriesSnapshot> for SeriesDto {
    fn from(series: SeriesSnapshot) -> Self {
        Self {
            cpu_pct: series.cpu_pct,
            memory_pct: series.memory_pct,
            net_rx_bps: series.net_rx_bps,
            net_tx_bps: series.net_tx_bps,
            temp_c: series.temp_c,
        }
    }
}

/// Payload of `telemetry:update`, `get_telemetry`, and bootstrap.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryUpdateDto {
    pub snapshot: TelemetrySnapshot,
    pub series: SeriesDto,
}

// ---------------------------------------------------------------------------
// Recommendation engine, device health, and data controls (Phase 4)
// ---------------------------------------------------------------------------

/// Payload of `get_health_evaluation` and `health:update`. The nested
/// evaluation carries the deterministic score, breakdown, recommendations,
/// and mandatory disclaimer.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthEvaluationDto {
    pub evaluation: Evaluation,
    pub evaluated_at: i64,
}

/// Row counts removed by an explicit user history deletion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryDeletionDto {
    pub snapshots: usize,
    pub hourly: usize,
    pub daily: usize,
    pub activity_sessions: usize,
    pub break_sessions: usize,
    pub focus_sessions: usize,
    pub notifications: usize,
}

impl From<blay_storage::repo::data_control::DeletionCounts> for HistoryDeletionDto {
    fn from(counts: blay_storage::repo::data_control::DeletionCounts) -> Self {
        Self {
            snapshots: counts.snapshots,
            hourly: counts.hourly,
            daily: counts.daily,
            activity_sessions: counts.activity_sessions,
            break_sessions: counts.break_sessions,
            focus_sessions: counts.focus_sessions,
            notifications: counts.notifications,
        }
    }
}

/// Managed backup metadata shown in Settings. The webview only receives the
/// generated file name, never an absolute filesystem path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfoDto {
    pub file_name: String,
    pub created_at: i64,
    pub size_bytes: u64,
}

/// Input for `restore_backup`. Only server-generated backup names inside the
/// managed `backups/` directory are accepted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RestoreBackupInput {
    pub file_name: String,
}

/// Settings and active theme reloaded after a validated restore.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreBackupDto {
    pub settings: SettingsDto,
    pub theme: ThemeSelectionDto,
}

// ---------------------------------------------------------------------------
// Widget geometry / state
// ---------------------------------------------------------------------------

/// Effective widget view state returned by `get_widget_state` and
/// `widget_set_geometry`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetGeometryDto {
    /// Logical width in CSS pixels (320–640).
    pub width_logical: f64,
    /// Window opacity ratio (0.60–1.00); the UI displays 60–100 %.
    pub opacity: f64,
    pub always_on_top: bool,
}

/// Startup storage status reported to the frontend so corruption quarantine
/// or read-only degradation is never silent (AC-DATA-03, AC-DATA-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStatusDto {
    pub status: &'static str,
    pub detail: Option<String>,
}

impl From<&StorageHealth> for StorageStatusDto {
    fn from(health: &StorageHealth) -> Self {
        match health {
            StorageHealth::Healthy => Self {
                status: "healthy",
                detail: None,
            },
            StorageHealth::RecoveredFromCorruption { quarantine_file } => Self {
                status: "recovered_from_corruption",
                detail: Some(quarantine_file.clone()),
            },
            StorageHealth::DegradedInMemory { reason } => Self {
                status: "degraded_in_memory",
                detail: Some(reason.clone()),
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Bootstrap payload
// ---------------------------------------------------------------------------

/// Bootstrap response. Never contains stubbed or simulated telemetry: the
/// initial snapshot is whatever the real monitoring engine has produced so far
/// (an empty snapshot means groups render as pending).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    pub app_version: String,
    pub active_theme: ThemeDto,
    pub theme_follows_system: bool,
    pub settings: SettingsDto,
    pub widget_geometry: WidgetGeometryDto,
    pub capabilities: Vec<CapabilityDto>,
    pub initial_telemetry: TelemetryUpdateDto,
    pub initial_wellbeing: WellbeingStateDto,
    pub monitors: Vec<MonitorDto>,
    pub environment_notes: Vec<String>,
    pub window_positioning_supported: bool,
    pub transparency_supported: bool,
    pub storage_status: StorageStatusDto,
}

// ---------------------------------------------------------------------------
// IPC inputs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetThemeInput {
    pub theme_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeSelectionInput {
    pub theme_id: String,
    pub follow_system: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingUpdateInput {
    pub key: String,
    pub value: serde_json::Value,
}

/// Actions accepted by `window_command` (SRS §10.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowActionInput {
    StartDragging,
    StartResizeRight,
    OpenDashboard,
    CloseDashboard,
    HideWidget,
    ShowWidget,
    OpenRelax,
    CloseRelax,
    Minimize,
    MinimizeToWidget,
    ToggleAlwaysOnTop,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WindowCommandInput {
    pub action: WindowActionInput,
}

/// Partial widget update. Every field is optional, but at least one must be
/// present and every supplied value is range-checked by the command.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidgetGeometryInput {
    /// Logical width in CSS pixels, 320–640.
    pub width: Option<f64>,
    /// Opacity ratio, 0.60–1.00.
    pub opacity: Option<f64>,
    pub always_on_top: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidgetExpandedInput {
    pub expanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TestNotificationInput {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelaxStartInput {
    pub source: BreakSource,
    pub planned_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelaxFinishReason {
    TimerFinished,
    Exited,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelaxFinishInput {
    pub reason: RelaxFinishReason,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelaxVolumeInput {
    pub volume: f64,
}

// ---------------------------------------------------------------------------
// Desktop pet geometry and cursor bridge
// ---------------------------------------------------------------------------

/// Full desktop-pet geometry snapshot used by the pet webview on startup and
/// after monitor/environment changes. All coordinates are physical pixels.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PetGeometryDto {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub monitor_name: Option<String>,
    pub monitors: Vec<MonitorDto>,
    pub positioning_supported: bool,
    pub cursor_tracking_supported: bool,
}

/// Result of a clamped pet move. `clamped_x`/`clamped_y` let the behavior
/// engine turn around naturally when it reaches a monitor edge.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PetMoveResultDto {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub monitor_name: Option<String>,
    pub clamped_x: bool,
    pub clamped_y: bool,
}

/// Requested pet position. `allow_partial` permits intentional screen-edge
/// peeks while still keeping a visible sliver on the monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PetMoveInput {
    pub x: i32,
    pub y: i32,
    pub allow_partial: bool,
}

/// Enables/disables temporary pointer capture while the user drags/pets the
/// pet, so click-through cannot interrupt an intentional interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PetPointerCaptureInput {
    pub active: bool,
}

/// Requests the native shell to hide the desktop pet after its walk-out exit
/// finishes (`resting: true`) and optionally wake it after `restMs` for the
/// next cameo visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PetRestingInput {
    pub resting: bool,
    #[serde(default)]
    pub rest_ms: Option<u64>,
}

/// Global cursor position relative to the pet window, emitted only when the
/// platform exposes a cheap global pointer query (X11). On other sessions the
/// pet relies on pointer events inside its own window instead.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PetCursorEvent {
    /// Cursor position in physical screen coordinates.
    pub x: i32,
    pub y: i32,
    /// True when the cursor is inside the mascot's interactive hitbox.
    pub over: bool,
    /// True when the cursor is anywhere inside the pet window.
    pub inside: bool,
    pub window_x: i32,
    pub window_y: i32,
    pub width: u32,
    pub height: u32,
}

/// Serializes a hidden-reason enum to the snake_case wire value used in
/// `window:state` events.
pub fn hide_reason_str(reason: HideReason) -> &'static str {
    match reason {
        HideReason::TrayOnly => "tray_only",
        HideReason::Manual => "manual",
        HideReason::Fullscreen => "fullscreen",
        HideReason::DashboardOrRelaxOpen => "dashboard_or_relax_open",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blay_core::model::capability::CapabilityId;
    use blay_core::model::sensor::UnavailabilityReason;
    use blay_core::model::theme::{SurfaceStyle, ThemeColor, ThemeId};

    #[test]
    fn theme_dto_uses_camel_case_wire_fields() {
        let theme = Theme {
            id: ThemeId::new(ThemeColor::Dark, SurfaceStyle::Glass),
            name: "Dark Glass".to_owned(),
            is_builtin: true,
        };
        let dto = ThemeDto::from(&theme);
        let json = serde_json::to_value(&dto).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "id": "dark:glass",
                "name": "Dark Glass",
                "colorTheme": "dark",
                "surfaceStyle": "glass"
            })
        );
    }

    #[test]
    fn settings_dto_exposes_flat_camel_case_fields() {
        let dto = SettingsDto::from(&AppSettings::default());
        let json = serde_json::to_value(&dto).unwrap();
        assert_eq!(json["displayMode"], "floating");
        assert_eq!(json["widgetAlwaysOnTop"], true);
        assert_eq!(json["widgetOpacity"], 0.94);
        assert_eq!(json["launchAtStartup"], false);
        assert_eq!(json["notificationsEnabled"], true);
        assert_eq!(json["polling"]["cpuRamSec"], 2);
        assert_eq!(json["polling"]["processesSec"], 5);
        assert_eq!(json["retention"]["snapshotsDays"], 7);
        assert_eq!(json["retention"]["hourlyDays"], 90);
        assert_eq!(json["retention"]["dailyDays"], 365);
        assert_eq!(json["wellbeing"]["trackingEnabled"], true);
        assert_eq!(json["wellbeing"]["idleThresholdSec"], 60);
        assert_eq!(json["wellbeing"]["breakIntervalMin"], 50);
        assert_eq!(json["wellbeing"]["breakDurationMin"], 5);
        assert_eq!(json["wellbeing"]["snoozeMin"], 10);
        assert_eq!(json["wellbeing"]["dailyTargetMin"], 480);
        assert_eq!(json["desktopPet"]["enabled"], true);
        assert_eq!(json["desktopPet"]["freeRoaming"], true);
        assert_eq!(json["desktopPet"]["screenEdgeSurprises"], true);
        assert_eq!(json["desktopPet"]["cursorInteraction"], true);
        assert_eq!(json["desktopPet"]["randomBehaviors"], true);
        assert_eq!(json["desktopPet"]["smartReactions"], true);
        assert_eq!(json["desktopPet"]["alwaysOnTop"], true);
        assert_eq!(json["desktopPet"]["roamingSpeed"], 1.0);
        assert_eq!(json["desktopPet"]["surpriseFrequency"], 0.25);
        assert_eq!(json["desktopPet"]["interactionIntensity"], 0.5);
        assert_eq!(json["desktopPet"]["quietHoursEnabled"], false);
        assert_eq!(json["desktopPet"]["quietHoursStartMin"], 1320);
        assert_eq!(json["desktopPet"]["quietHoursEndMin"], 420);
    }

    #[test]
    fn pet_move_inputs_are_strict_and_camel_case() {
        let parsed: PetMoveInput =
            serde_json::from_str(r#"{"x":10,"y":-20,"allowPartial":true}"#).unwrap();
        assert_eq!((parsed.x, parsed.y, parsed.allow_partial), (10, -20, true));
        assert!(serde_json::from_str::<PetMoveInput>(r#"{"x":10,"y":20}"#).is_err());
        assert!(serde_json::from_str::<PetMoveInput>(
            r#"{"x":10,"y":20,"allowPartial":false,"extra":1}"#
        )
        .is_err());
        let capture: PetPointerCaptureInput = serde_json::from_str(r#"{"active":true}"#).unwrap();
        assert!(capture.active);
        assert!(serde_json::from_str::<PetPointerCaptureInput>(r#"{"active":1}"#).is_err());

        let rest: PetRestingInput =
            serde_json::from_str(r#"{"resting":true,"restMs":75000}"#).unwrap();
        assert_eq!((rest.resting, rest.rest_ms), (true, Some(75_000)));
        assert!(
            serde_json::from_str::<PetRestingInput>(r#"{"resting":true,"unknown":1}"#).is_err()
        );
    }

    #[test]
    fn wellbeing_inputs_are_strict_and_camel_case() {
        let start: RelaxStartInput =
            serde_json::from_str(r#"{"source":"reminder","plannedSeconds":300}"#).unwrap();
        assert_eq!(start.source, BreakSource::Reminder);
        assert_eq!(start.planned_seconds, Some(300));
        assert!(serde_json::from_str::<RelaxStartInput>(
            r#"{"source":"reminder","plannedSeconds":300,"extra":1}"#
        )
        .is_err());
        assert!(serde_json::from_str::<RelaxStartInput>(r#"{"source":"auto"}"#).is_err());
        let finish: RelaxFinishInput =
            serde_json::from_str(r#"{"reason":"timer_finished"}"#).unwrap();
        assert_eq!(finish.reason, RelaxFinishReason::TimerFinished);
        assert!(serde_json::from_str::<RelaxFinishInput>(r#"{"reason":"done"}"#).is_err());
        let volume: RelaxVolumeInput = serde_json::from_str(r#"{"volume":0.4}"#).unwrap();
        assert!((volume.volume - 0.4).abs() < f64::EPSILON);
        assert!(serde_json::from_str::<RelaxVolumeInput>(r#"{"volume":0.4,"x":1}"#).is_err());
    }

    #[test]
    fn capability_ids_serialize_snake_case_with_reason() {
        let capability = Capability::unavailable(
            CapabilityId::ForegroundFullscreen,
            UnavailabilityReason::NotSupported,
        );
        let dto = CapabilityDto::from(&capability);
        assert_eq!(dto.id, "foreground_fullscreen");
        assert!(!dto.available);
        assert_eq!(dto.reason.as_deref(), Some("not_supported"));
    }

    #[test]
    fn bootstrap_payload_serializes_empty_groups_as_null_not_zero() {
        let payload = BootstrapPayload {
            app_version: "0.1.0".to_owned(),
            active_theme: ThemeDto::from(&Theme {
                id: ThemeId::new(ThemeColor::Dark, SurfaceStyle::Glass),
                name: "Dark Glass".to_owned(),
                is_builtin: true,
            }),
            theme_follows_system: false,
            settings: SettingsDto::from(&AppSettings::default()),
            widget_geometry: WidgetGeometryDto {
                width_logical: 475.0,
                opacity: 0.94,
                always_on_top: true,
            },
            capabilities: Vec::new(),
            initial_telemetry: TelemetryUpdateDto {
                snapshot: TelemetrySnapshot::empty(),
                series: SeriesDto::default(),
            },
            initial_wellbeing: WellbeingStateDto {
                state: WellbeingState::Initializing,
                tracking_enabled: true,
                daily_target_secs: 28_800,
                today: DailyStatisticsDto::zero("2026-01-01"),
                hourly: Vec::new(),
                weekly: Vec::new(),
                break_schedule: BreakScheduleDto {
                    active_since_reset_secs: 0,
                    interval_secs: 3_000,
                    snoozed_until: None,
                    reminder_pending: false,
                },
                focus: FocusSessionDto {
                    active: false,
                    started_at: None,
                    active_seconds: 0,
                },
                relax: RelaxSessionDto {
                    active: false,
                    session_id: None,
                    started_at: None,
                    planned_seconds: 300,
                    source: None,
                },
                notifications: Vec::new(),
                dnd_active: None,
            },
            monitors: Vec::new(),
            environment_notes: Vec::new(),
            window_positioning_supported: false,
            transparency_supported: true,
            storage_status: StorageStatusDto {
                status: "healthy",
                detail: None,
            },
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(
            json["initialTelemetry"]["snapshot"]["cpu"],
            serde_json::Value::Null
        );
        assert_eq!(
            json["initialTelemetry"]["snapshot"]["battery"],
            serde_json::Value::Null
        );
        assert_eq!(
            json["initialTelemetry"]["series"]["cpuPct"],
            serde_json::json!([])
        );
        assert_eq!(json["widgetGeometry"]["widthLogical"], 475.0);
    }

    #[test]
    fn set_theme_inputs_reject_unknown_and_missing_fields() {
        let parsed: SetThemeInput = serde_json::from_str(r#"{"themeId":"neon:glass"}"#).unwrap();
        assert_eq!(parsed.theme_id, "neon:glass");
        assert!(serde_json::from_str::<SetThemeInput>(r#"{}"#).is_err());
        assert!(
            serde_json::from_str::<SetThemeInput>(r#"{"themeId":"neon:glass","extra":true}"#)
                .is_err()
        );
        assert!(serde_json::from_str::<SetThemeInput>(r#"{"theme_id":"neon:glass"}"#).is_err());

        let selection: ThemeSelectionInput =
            serde_json::from_str(r#"{"themeId":"light:flat","followSystem":true}"#).unwrap();
        assert!(selection.follow_system);
        assert!(serde_json::from_str::<ThemeSelectionInput>(
            r#"{"themeId":"light:flat","followSystem":true,"extra":1}"#
        )
        .is_err());
    }

    #[test]
    fn setting_update_input_requires_key_and_value() {
        let parsed: SettingUpdateInput =
            serde_json::from_str(r#"{"key":"displayMode","value":"floating"}"#).unwrap();
        assert_eq!(parsed.key, "displayMode");
        assert_eq!(parsed.value, serde_json::json!("floating"));
        assert!(serde_json::from_str::<SettingUpdateInput>(r#"{"key":"displayMode"}"#).is_err());
        assert!(serde_json::from_str::<SettingUpdateInput>(r#"{"value":"floating"}"#).is_err());
        assert!(serde_json::from_str::<SettingUpdateInput>(
            r#"{"key":"displayMode","value":"floating","extra":true}"#
        )
        .is_err());
    }

    #[test]
    fn window_command_input_accepts_only_known_actions() {
        let parsed: WindowCommandInput =
            serde_json::from_str(r#"{"action":"open_dashboard"}"#).unwrap();
        assert_eq!(parsed.action, WindowActionInput::OpenDashboard);
        assert_eq!(
            serde_json::from_str::<WindowCommandInput>(r#"{"action":"start_dragging"}"#)
                .unwrap()
                .action,
            WindowActionInput::StartDragging
        );
        assert_eq!(
            serde_json::from_str::<WindowCommandInput>(r#"{"action":"start_resize_right"}"#)
                .unwrap()
                .action,
            WindowActionInput::StartResizeRight
        );
        assert!(serde_json::from_str::<WindowCommandInput>(r#"{}"#).is_err());
        assert!(serde_json::from_str::<WindowCommandInput>(r#"{"action":"maximize"}"#).is_err());
        assert!(serde_json::from_str::<WindowCommandInput>(
            r#"{"action":"open_dashboard","extra":true}"#
        )
        .is_err());
    }

    #[test]
    fn widget_geometry_input_is_strict_and_optional() {
        let parsed: WidgetGeometryInput =
            serde_json::from_str(r#"{"width":370,"opacity":0.8,"alwaysOnTop":false}"#).unwrap();
        assert_eq!(parsed.width, Some(370.0));
        assert_eq!(parsed.opacity, Some(0.8));
        assert_eq!(parsed.always_on_top, Some(false));
        assert!(serde_json::from_str::<WidgetGeometryInput>(r#"{}"#).is_ok());
        assert!(
            serde_json::from_str::<WidgetGeometryInput>(r#"{"width":370,"extra":true}"#).is_err()
        );
        assert!(serde_json::from_str::<WidgetGeometryInput>(r#"{"preset":"huge"}"#).is_err());
    }

    #[test]
    fn test_notification_input_requires_title_and_body() {
        let parsed: TestNotificationInput =
            serde_json::from_str(r#"{"title":"Test","body":"Hello world"}"#).unwrap();
        assert_eq!(parsed.title, "Test");
        assert_eq!(parsed.body, "Hello world");
        assert!(serde_json::from_str::<TestNotificationInput>(r#"{"title":"Test"}"#).is_err());
        assert!(serde_json::from_str::<TestNotificationInput>(
            r#"{"title":"Test","body":"Hi","icon":"x"}"#
        )
        .is_err());
    }
}
