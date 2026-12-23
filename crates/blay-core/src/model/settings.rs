use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::wellbeing::{
    WellbeingConfig, BREAK_DURATION_MAX_MINS, BREAK_DURATION_MIN_MINS, BREAK_INTERVAL_MAX_MINS,
    BREAK_INTERVAL_MIN_MINS, IDLE_THRESHOLD_MAX_SECS, IDLE_THRESHOLD_MIN_SECS, RELAX_VOLUME_MAX,
    RELAX_VOLUME_MIN, SNOOZE_MAX_MINS, SNOOZE_MIN_MINS,
};

/// Widget opacity is stored as a ratio (0.60..=1.00) and shown as 60–100 %.
pub const WIDGET_OPACITY_MIN: f64 = 0.60;
pub const WIDGET_OPACITY_MAX: f64 = 1.0;
pub const WIDGET_OPACITY_DEFAULT: f64 = 0.94;

/// Widget logical width limits and the three resize presets.
pub const WIDGET_WIDTH_MIN: f64 = 320.0;
pub const WIDGET_WIDTH_MAX: f64 = 640.0;
pub const WIDGET_WIDTH_DEFAULT: f64 = 380.0;
pub const WIDGET_WIDTH_COMPACT: f64 = 340.0;
pub const WIDGET_WIDTH_WIDE: f64 = 460.0;
pub const WIDGET_HEIGHT_LOGICAL: f64 = 412.0;

/// Default and maximum number of processes returned by `list_processes`.
pub const PROCESS_LIMIT_DEFAULT: u32 = 5;
pub const PROCESS_LIMIT_MAX: u32 = 20;

/// Desktop pet tuning bounds. Speed is a multiplier of the base walking speed.
pub const PET_ROAMING_SPEED_MIN: f64 = 0.5;
pub const PET_ROAMING_SPEED_MAX: f64 = 2.0;
pub const PET_ROAMING_SPEED_DEFAULT: f64 = 1.0;
pub const PET_SURPRISE_FREQUENCY_MIN: f64 = 0.0;
pub const PET_SURPRISE_FREQUENCY_MAX: f64 = 1.0;
pub const PET_SURPRISE_FREQUENCY_DEFAULT: f64 = 0.25;
pub const PET_INTERACTION_INTENSITY_MIN: f64 = 0.0;
pub const PET_INTERACTION_INTENSITY_MAX: f64 = 1.0;
pub const PET_INTERACTION_INTENSITY_DEFAULT: f64 = 0.5;
/// Quiet-hours bounds are minutes from local midnight (0..=1439).
pub const PET_QUIET_HOURS_MAX_MIN: u16 = 23 * 60 + 59;
pub const PET_QUIET_HOURS_START_DEFAULT_MIN: u16 = 22 * 60;
pub const PET_QUIET_HOURS_END_DEFAULT_MIN: u16 = 7 * 60;

/// Independent desktop companion configuration. Defaults are intentionally
/// subtle: the pet is visible, roams occasionally, and surprises rarely.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopPetConfig {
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

impl Default for DesktopPetConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            free_roaming: true,
            screen_edge_surprises: true,
            cursor_interaction: true,
            random_behaviors: true,
            smart_reactions: true,
            always_on_top: true,
            roaming_speed: PET_ROAMING_SPEED_DEFAULT,
            surprise_frequency: PET_SURPRISE_FREQUENCY_DEFAULT,
            interaction_intensity: PET_INTERACTION_INTENSITY_DEFAULT,
            quiet_hours_enabled: false,
            quiet_hours_start_min: PET_QUIET_HOURS_START_DEFAULT_MIN,
            quiet_hours_end_min: PET_QUIET_HOURS_END_DEFAULT_MIN,
        }
    }
}

/// Retention limits (days). Every category is clamped by validation.
pub const RETENTION_MIN_DAYS: u16 = 1;
pub const RETENTION_MAX_DAYS: u16 = 3650;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Id,
    En,
}

impl Language {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "id" => Some(Self::Id),
            "en" => Some(Self::En),
            _ => None,
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    Floating,
    TrayOnly,
    AutoHide,
}

impl DisplayMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Floating => "floating",
            Self::TrayOnly => "tray_only",
            Self::AutoHide => "auto_hide",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "floating" => Some(Self::Floating),
            "tray_only" => Some(Self::TrayOnly),
            "auto_hide" => Some(Self::AutoHide),
            _ => None,
        }
    }
}

impl fmt::Display for DisplayMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Inclusive bounds for one polling interval, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntervalLimit {
    pub min_secs: u64,
    pub max_secs: u64,
    pub default_secs: u64,
}

impl IntervalLimit {
    pub fn accepts(self, secs: u64) -> bool {
        (self.min_secs..=self.max_secs).contains(&secs)
    }
}

/// Foreground polling intervals per sensor group (ADR-0005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollingConfig {
    pub cpu_ram: Duration,
    pub network: Duration,
    pub thermal: Duration,
    pub gpu: Duration,
    pub battery: Duration,
    pub storage: Duration,
    pub system: Duration,
    pub processes: Duration,
}

impl Default for PollingConfig {
    fn default() -> Self {
        Self {
            cpu_ram: Duration::from_secs(2),
            network: Duration::from_secs(3),
            thermal: Duration::from_secs(5),
            gpu: Duration::from_secs(5),
            battery: Duration::from_secs(30),
            storage: Duration::from_secs(60),
            system: Duration::from_secs(60),
            processes: Duration::from_secs(5),
        }
    }
}

impl PollingConfig {
    pub fn set_seconds(&mut self, key: SettingKey, secs: u64) -> bool {
        let slot = match key {
            SettingKey::CpuRamSec => &mut self.cpu_ram,
            SettingKey::NetworkSec => &mut self.network,
            SettingKey::ThermalSec => &mut self.thermal,
            SettingKey::GpuSec => &mut self.gpu,
            SettingKey::BatterySec => &mut self.battery,
            SettingKey::StorageSec => &mut self.storage,
            SettingKey::SystemSec => &mut self.system,
            SettingKey::ProcessesSec => &mut self.processes,
            _ => return false,
        };
        *slot = Duration::from_secs(secs);
        true
    }
}

/// Default retention per category, in days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetentionConfig {
    pub snapshots_days: u16,
    pub hourly_days: u16,
    pub daily_days: u16,
    pub notifications_days: u16,
    pub activity_sessions_days: u16,
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            snapshots_days: 7,
            hourly_days: 90,
            daily_days: 365,
            notifications_days: 90,
            activity_sessions_days: 365,
        }
    }
}

/// Every user-configurable setting exposed to the dashboard. Settings are
/// stored as individual JSON scalar rows in the `settings` table.
#[derive(Debug, Clone, PartialEq)]
pub struct AppSettings {
    pub language: Language,
    pub display_mode: DisplayMode,
    pub widget_always_on_top: bool,
    pub widget_opacity: f64,
    pub launch_at_startup: bool,
    pub notifications_enabled: bool,
    pub polling: PollingConfig,
    pub retention: RetentionConfig,
    pub wellbeing: WellbeingConfig,
    pub desktop_pet: DesktopPetConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Language::Id,
            display_mode: DisplayMode::Floating,
            widget_always_on_top: true,
            widget_opacity: WIDGET_OPACITY_DEFAULT,
            launch_at_startup: false,
            notifications_enabled: true,
            polling: PollingConfig::default(),
            retention: RetentionConfig::default(),
            wellbeing: WellbeingConfig::default(),
            desktop_pet: DesktopPetConfig::default(),
        }
    }
}

impl AppSettings {
    pub fn apply(&mut self, update: &SettingUpdate) {
        match update {
            SettingUpdate::Language(value) => self.language = *value,
            SettingUpdate::DisplayMode(value) => self.display_mode = *value,
            SettingUpdate::WidgetAlwaysOnTop(value) => self.widget_always_on_top = *value,
            SettingUpdate::WidgetOpacity(value) => self.widget_opacity = *value,
            SettingUpdate::LaunchAtStartup(value) => self.launch_at_startup = *value,
            SettingUpdate::NotificationsEnabled(value) => self.notifications_enabled = *value,
            SettingUpdate::Interval { key, seconds } => {
                self.polling.set_seconds(*key, u64::from(*seconds));
            }
            SettingUpdate::Retention { scope, days } => match scope {
                RetentionScope::Snapshots => self.retention.snapshots_days = *days,
                RetentionScope::Hourly => self.retention.hourly_days = *days,
                RetentionScope::Daily => self.retention.daily_days = *days,
                RetentionScope::Notifications => self.retention.notifications_days = *days,
                RetentionScope::ActivitySessions => self.retention.activity_sessions_days = *days,
            },
            SettingUpdate::TrackingEnabled(value) => self.wellbeing.tracking_enabled = *value,
            SettingUpdate::IdleThresholdSecs(value) => self.wellbeing.idle_threshold_secs = *value,
            SettingUpdate::BreakIntervalMins(value) => {
                self.wellbeing.break_interval_secs = u64::from(*value) * 60
            }
            SettingUpdate::BreakDurationMins(value) => {
                self.wellbeing.break_duration_secs = u64::from(*value) * 60
            }
            SettingUpdate::SnoozeMins(value) => self.wellbeing.snooze_secs = u64::from(*value) * 60,
            SettingUpdate::BreakNotificationsEnabled(value) => {
                self.wellbeing.break_notifications_enabled = *value
            }
            SettingUpdate::RelaxVolume(value) => self.wellbeing.relax_volume = *value,
            SettingUpdate::DailyTargetMins(value) => {
                self.wellbeing.daily_target_secs = u64::from(*value) * 60
            }
            SettingUpdate::DesktopPetEnabled(value) => self.desktop_pet.enabled = *value,
            SettingUpdate::PetFreeRoaming(value) => self.desktop_pet.free_roaming = *value,
            SettingUpdate::PetScreenEdgeSurprises(value) => {
                self.desktop_pet.screen_edge_surprises = *value
            }
            SettingUpdate::PetCursorInteraction(value) => {
                self.desktop_pet.cursor_interaction = *value
            }
            SettingUpdate::PetRandomBehaviors(value) => self.desktop_pet.random_behaviors = *value,
            SettingUpdate::PetSmartReactions(value) => self.desktop_pet.smart_reactions = *value,
            SettingUpdate::PetAlwaysOnTop(value) => self.desktop_pet.always_on_top = *value,
            SettingUpdate::PetRoamingSpeed(value) => self.desktop_pet.roaming_speed = *value,
            SettingUpdate::PetSurpriseFrequency(value) => {
                self.desktop_pet.surprise_frequency = *value
            }
            SettingUpdate::PetInteractionIntensity(value) => {
                self.desktop_pet.interaction_intensity = *value
            }
            SettingUpdate::PetQuietHoursEnabled(value) => {
                self.desktop_pet.quiet_hours_enabled = *value
            }
            SettingUpdate::PetQuietHoursStartMin(value) => {
                self.desktop_pet.quiet_hours_start_min = *value
            }
            SettingUpdate::PetQuietHoursEndMin(value) => {
                self.desktop_pet.quiet_hours_end_min = *value
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionScope {
    Snapshots,
    Hourly,
    Daily,
    Notifications,
    ActivitySessions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    Language,
    DisplayMode,
    WidgetAlwaysOnTop,
    WidgetOpacity,
    LaunchAtStartup,
    NotificationsEnabled,
    CpuRamSec,
    NetworkSec,
    ThermalSec,
    GpuSec,
    BatterySec,
    StorageSec,
    SystemSec,
    ProcessesSec,
    RetentionSnapshotsDays,
    RetentionHourlyDays,
    RetentionDailyDays,
    RetentionNotificationsDays,
    RetentionActivityDays,
    TrackingActivityEnabled,
    WellbeingIdleThresholdSec,
    WellbeingBreakIntervalMin,
    WellbeingBreakDurationMin,
    WellbeingSnoozeMin,
    WellbeingBreakNotifications,
    RelaxVolume,
    WellbeingDailyTargetMin,
    DesktopPetEnabled,
    PetFreeRoaming,
    PetScreenEdgeSurprises,
    PetCursorInteraction,
    PetRandomBehaviors,
    PetSmartReactions,
    PetAlwaysOnTop,
    PetRoamingSpeed,
    PetSurpriseFrequency,
    PetInteractionIntensity,
    PetQuietHoursEnabled,
    PetQuietHoursStartMin,
    PetQuietHoursEndMin,
}

impl SettingKey {
    pub const ALL: [Self; 40] = [
        Self::Language,
        Self::DisplayMode,
        Self::WidgetAlwaysOnTop,
        Self::WidgetOpacity,
        Self::LaunchAtStartup,
        Self::NotificationsEnabled,
        Self::CpuRamSec,
        Self::NetworkSec,
        Self::ThermalSec,
        Self::GpuSec,
        Self::BatterySec,
        Self::StorageSec,
        Self::SystemSec,
        Self::ProcessesSec,
        Self::RetentionSnapshotsDays,
        Self::RetentionHourlyDays,
        Self::RetentionDailyDays,
        Self::RetentionNotificationsDays,
        Self::RetentionActivityDays,
        Self::TrackingActivityEnabled,
        Self::WellbeingIdleThresholdSec,
        Self::WellbeingBreakIntervalMin,
        Self::WellbeingBreakDurationMin,
        Self::WellbeingSnoozeMin,
        Self::WellbeingBreakNotifications,
        Self::RelaxVolume,
        Self::WellbeingDailyTargetMin,
        Self::DesktopPetEnabled,
        Self::PetFreeRoaming,
        Self::PetScreenEdgeSurprises,
        Self::PetCursorInteraction,
        Self::PetRandomBehaviors,
        Self::PetSmartReactions,
        Self::PetAlwaysOnTop,
        Self::PetRoamingSpeed,
        Self::PetSurpriseFrequency,
        Self::PetInteractionIntensity,
        Self::PetQuietHoursEnabled,
        Self::PetQuietHoursStartMin,
        Self::PetQuietHoursEndMin,
    ];

    /// Parses the camelCase name sent by the frontend.
    pub fn parse_wire(value: &str) -> Option<Self> {
        match value {
            "language" => Some(Self::Language),
            "displayMode" => Some(Self::DisplayMode),
            "widgetAlwaysOnTop" => Some(Self::WidgetAlwaysOnTop),
            "widgetOpacity" => Some(Self::WidgetOpacity),
            "launchAtStartup" => Some(Self::LaunchAtStartup),
            "notificationsEnabled" => Some(Self::NotificationsEnabled),
            "monitorCpuRamSec" => Some(Self::CpuRamSec),
            "monitorNetworkSec" => Some(Self::NetworkSec),
            "monitorThermalSec" => Some(Self::ThermalSec),
            "monitorGpuSec" => Some(Self::GpuSec),
            "monitorBatterySec" => Some(Self::BatterySec),
            "monitorStorageSec" => Some(Self::StorageSec),
            "monitorSystemSec" => Some(Self::SystemSec),
            "monitorProcessesSec" => Some(Self::ProcessesSec),
            "retentionSnapshotsDays" => Some(Self::RetentionSnapshotsDays),
            "retentionHourlyDays" => Some(Self::RetentionHourlyDays),
            "retentionDailyDays" => Some(Self::RetentionDailyDays),
            "retentionNotificationsDays" => Some(Self::RetentionNotificationsDays),
            "retentionActivityDays" => Some(Self::RetentionActivityDays),
            "trackingActivityEnabled" => Some(Self::TrackingActivityEnabled),
            "wellbeingIdleThresholdSec" => Some(Self::WellbeingIdleThresholdSec),
            "wellbeingBreakIntervalMin" => Some(Self::WellbeingBreakIntervalMin),
            "wellbeingBreakDurationMin" => Some(Self::WellbeingBreakDurationMin),
            "wellbeingSnoozeMin" => Some(Self::WellbeingSnoozeMin),
            "wellbeingBreakNotifications" => Some(Self::WellbeingBreakNotifications),
            "relaxVolume" => Some(Self::RelaxVolume),
            "wellbeingDailyTargetMin" => Some(Self::WellbeingDailyTargetMin),
            "desktopPetEnabled" => Some(Self::DesktopPetEnabled),
            "petFreeRoaming" => Some(Self::PetFreeRoaming),
            "petScreenEdgeSurprises" => Some(Self::PetScreenEdgeSurprises),
            "petCursorInteraction" => Some(Self::PetCursorInteraction),
            "petRandomBehaviors" => Some(Self::PetRandomBehaviors),
            "petSmartReactions" => Some(Self::PetSmartReactions),
            "petAlwaysOnTop" => Some(Self::PetAlwaysOnTop),
            "petRoamingSpeed" => Some(Self::PetRoamingSpeed),
            "petSurpriseFrequency" => Some(Self::PetSurpriseFrequency),
            "petInteractionIntensity" => Some(Self::PetInteractionIntensity),
            "petQuietHoursEnabled" => Some(Self::PetQuietHoursEnabled),
            "petQuietHoursStartMin" => Some(Self::PetQuietHoursStartMin),
            "petQuietHoursEndMin" => Some(Self::PetQuietHoursEndMin),
            _ => None,
        }
    }

    /// Canonical key stored in the SQLite `settings` table.
    pub const fn storage_key(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::DisplayMode => "display_mode",
            Self::WidgetAlwaysOnTop => "widget_always_on_top",
            Self::WidgetOpacity => "widget_opacity",
            Self::LaunchAtStartup => "launch_at_startup",
            Self::NotificationsEnabled => "notifications_enabled",
            Self::CpuRamSec => "monitor_cpu_ram_sec",
            Self::NetworkSec => "monitor_network_sec",
            Self::ThermalSec => "monitor_thermal_sec",
            Self::GpuSec => "monitor_gpu_sec",
            Self::BatterySec => "monitor_battery_sec",
            Self::StorageSec => "monitor_storage_sec",
            Self::SystemSec => "monitor_system_sec",
            Self::ProcessesSec => "monitor_processes_sec",
            Self::RetentionSnapshotsDays => "retention_snapshots_days",
            Self::RetentionHourlyDays => "retention_hourly_days",
            Self::RetentionDailyDays => "retention_daily_days",
            Self::RetentionNotificationsDays => "retention_notifications_days",
            Self::RetentionActivityDays => "retention_activity_days",
            Self::TrackingActivityEnabled => "tracking_activity_enabled",
            Self::WellbeingIdleThresholdSec => "wellbeing_idle_threshold_sec",
            Self::WellbeingBreakIntervalMin => "wellbeing_break_interval_min",
            Self::WellbeingBreakDurationMin => "wellbeing_break_duration_min",
            Self::WellbeingSnoozeMin => "wellbeing_snooze_min",
            Self::WellbeingBreakNotifications => "wellbeing_break_notifications",
            Self::RelaxVolume => "relax_volume",
            Self::WellbeingDailyTargetMin => "wellbeing_daily_target_min",
            Self::DesktopPetEnabled => "desktop_pet_enabled",
            Self::PetFreeRoaming => "pet_free_roaming",
            Self::PetScreenEdgeSurprises => "pet_screen_edge_surprises",
            Self::PetCursorInteraction => "pet_cursor_interaction",
            Self::PetRandomBehaviors => "pet_random_behaviors",
            Self::PetSmartReactions => "pet_smart_reactions",
            Self::PetAlwaysOnTop => "pet_always_on_top",
            Self::PetRoamingSpeed => "pet_roaming_speed",
            Self::PetSurpriseFrequency => "pet_surprise_frequency",
            Self::PetInteractionIntensity => "pet_interaction_intensity",
            Self::PetQuietHoursEnabled => "pet_quiet_hours_enabled",
            Self::PetQuietHoursStartMin => "pet_quiet_hours_start_min",
            Self::PetQuietHoursEndMin => "pet_quiet_hours_end_min",
        }
    }

    pub fn interval_limit(self) -> Option<IntervalLimit> {
        let limit = |min_secs, max_secs, default_secs| {
            Some(IntervalLimit {
                min_secs,
                max_secs,
                default_secs,
            })
        };
        match self {
            Self::CpuRamSec => limit(1, 60, 2),
            Self::NetworkSec => limit(1, 60, 3),
            Self::ThermalSec => limit(2, 60, 5),
            Self::GpuSec => limit(2, 60, 5),
            Self::BatterySec => limit(10, 600, 30),
            Self::StorageSec => limit(30, 3600, 60),
            Self::SystemSec => limit(30, 3600, 60),
            Self::ProcessesSec => limit(2, 60, 5),
            _ => None,
        }
    }
}

/// A validated single-setting change, ready to persist and apply.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingUpdate {
    Language(Language),
    DisplayMode(DisplayMode),
    WidgetAlwaysOnTop(bool),
    WidgetOpacity(f64),
    LaunchAtStartup(bool),
    NotificationsEnabled(bool),
    Interval { key: SettingKey, seconds: u32 },
    Retention { scope: RetentionScope, days: u16 },
    TrackingEnabled(bool),
    IdleThresholdSecs(u64),
    BreakIntervalMins(u16),
    BreakDurationMins(u16),
    SnoozeMins(u16),
    BreakNotificationsEnabled(bool),
    RelaxVolume(f64),
    DailyTargetMins(u16),
    DesktopPetEnabled(bool),
    PetFreeRoaming(bool),
    PetScreenEdgeSurprises(bool),
    PetCursorInteraction(bool),
    PetRandomBehaviors(bool),
    PetSmartReactions(bool),
    PetAlwaysOnTop(bool),
    PetRoamingSpeed(f64),
    PetSurpriseFrequency(f64),
    PetInteractionIntensity(f64),
    PetQuietHoursEnabled(bool),
    PetQuietHoursStartMin(u16),
    PetQuietHoursEndMin(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingError {
    pub key: String,
    pub message: String,
}

impl fmt::Display for SettingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.key, self.message)
    }
}

impl std::error::Error for SettingError {}

impl SettingUpdate {
    pub const fn storage_key(&self) -> &'static str {
        match self {
            Self::Language(_) => SettingKey::Language.storage_key(),
            Self::DisplayMode(_) => SettingKey::DisplayMode.storage_key(),
            Self::WidgetAlwaysOnTop(_) => SettingKey::WidgetAlwaysOnTop.storage_key(),
            Self::WidgetOpacity(_) => SettingKey::WidgetOpacity.storage_key(),
            Self::LaunchAtStartup(_) => SettingKey::LaunchAtStartup.storage_key(),
            Self::NotificationsEnabled(_) => SettingKey::NotificationsEnabled.storage_key(),
            Self::Interval { key, .. } => key.storage_key(),
            Self::Retention { scope, .. } => match scope {
                RetentionScope::Snapshots => SettingKey::RetentionSnapshotsDays.storage_key(),
                RetentionScope::Hourly => SettingKey::RetentionHourlyDays.storage_key(),
                RetentionScope::Daily => SettingKey::RetentionDailyDays.storage_key(),
                RetentionScope::Notifications => {
                    SettingKey::RetentionNotificationsDays.storage_key()
                }
                RetentionScope::ActivitySessions => SettingKey::RetentionActivityDays.storage_key(),
            },
            Self::TrackingEnabled(_) => SettingKey::TrackingActivityEnabled.storage_key(),
            Self::IdleThresholdSecs(_) => SettingKey::WellbeingIdleThresholdSec.storage_key(),
            Self::BreakIntervalMins(_) => SettingKey::WellbeingBreakIntervalMin.storage_key(),
            Self::BreakDurationMins(_) => SettingKey::WellbeingBreakDurationMin.storage_key(),
            Self::SnoozeMins(_) => SettingKey::WellbeingSnoozeMin.storage_key(),
            Self::BreakNotificationsEnabled(_) => {
                SettingKey::WellbeingBreakNotifications.storage_key()
            }
            Self::RelaxVolume(_) => SettingKey::RelaxVolume.storage_key(),
            Self::DailyTargetMins(_) => SettingKey::WellbeingDailyTargetMin.storage_key(),
            Self::DesktopPetEnabled(_) => SettingKey::DesktopPetEnabled.storage_key(),
            Self::PetFreeRoaming(_) => SettingKey::PetFreeRoaming.storage_key(),
            Self::PetScreenEdgeSurprises(_) => SettingKey::PetScreenEdgeSurprises.storage_key(),
            Self::PetCursorInteraction(_) => SettingKey::PetCursorInteraction.storage_key(),
            Self::PetRandomBehaviors(_) => SettingKey::PetRandomBehaviors.storage_key(),
            Self::PetSmartReactions(_) => SettingKey::PetSmartReactions.storage_key(),
            Self::PetAlwaysOnTop(_) => SettingKey::PetAlwaysOnTop.storage_key(),
            Self::PetRoamingSpeed(_) => SettingKey::PetRoamingSpeed.storage_key(),
            Self::PetSurpriseFrequency(_) => SettingKey::PetSurpriseFrequency.storage_key(),
            Self::PetInteractionIntensity(_) => SettingKey::PetInteractionIntensity.storage_key(),
            Self::PetQuietHoursEnabled(_) => SettingKey::PetQuietHoursEnabled.storage_key(),
            Self::PetQuietHoursStartMin(_) => SettingKey::PetQuietHoursStartMin.storage_key(),
            Self::PetQuietHoursEndMin(_) => SettingKey::PetQuietHoursEndMin.storage_key(),
        }
    }

    /// Normalized JSON scalar written to SQLite.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Language(value) => Value::String(value.as_str().to_owned()),
            Self::DisplayMode(value) => Value::String(value.as_str().to_owned()),
            Self::WidgetAlwaysOnTop(value)
            | Self::LaunchAtStartup(value)
            | Self::NotificationsEnabled(value)
            | Self::TrackingEnabled(value)
            | Self::BreakNotificationsEnabled(value)
            | Self::DesktopPetEnabled(value)
            | Self::PetFreeRoaming(value)
            | Self::PetScreenEdgeSurprises(value)
            | Self::PetCursorInteraction(value)
            | Self::PetRandomBehaviors(value)
            | Self::PetSmartReactions(value)
            | Self::PetAlwaysOnTop(value)
            | Self::PetQuietHoursEnabled(value) => Value::Bool(*value),
            Self::WidgetOpacity(value)
            | Self::RelaxVolume(value)
            | Self::PetRoamingSpeed(value)
            | Self::PetSurpriseFrequency(value)
            | Self::PetInteractionIntensity(value) => serde_json::json!(value),
            Self::Interval { seconds, .. } => serde_json::json!(seconds),
            Self::Retention { days, .. } => serde_json::json!(days),
            Self::IdleThresholdSecs(value) => serde_json::json!(value),
            Self::BreakIntervalMins(value)
            | Self::BreakDurationMins(value)
            | Self::SnoozeMins(value)
            | Self::DailyTargetMins(value)
            | Self::PetQuietHoursStartMin(value)
            | Self::PetQuietHoursEndMin(value) => serde_json::json!(value),
        }
    }
}

fn error(key: SettingKey, message: impl Into<String>) -> SettingError {
    SettingError {
        key: key.storage_key().to_owned(),
        message: message.into(),
    }
}

fn expect_bool(key: SettingKey, value: &Value) -> Result<bool, SettingError> {
    value
        .as_bool()
        .ok_or_else(|| error(key, "expected a boolean"))
}

/// Validates and normalizes an untrusted setting value from IPC.
pub fn parse_setting_update(key: SettingKey, value: &Value) -> Result<SettingUpdate, SettingError> {
    match key {
        SettingKey::Language => {
            let text = value
                .as_str()
                .ok_or_else(|| error(key, "expected a language string"))?;
            let language = Language::parse(text).ok_or_else(|| error(key, "expected id or en"))?;
            Ok(SettingUpdate::Language(language))
        }
        SettingKey::DisplayMode => {
            let text = value
                .as_str()
                .ok_or_else(|| error(key, "expected a display mode string"))?;
            let mode = DisplayMode::parse(text)
                .ok_or_else(|| error(key, "expected floating, tray_only, or auto_hide"))?;
            Ok(SettingUpdate::DisplayMode(mode))
        }
        SettingKey::WidgetAlwaysOnTop => {
            Ok(SettingUpdate::WidgetAlwaysOnTop(expect_bool(key, value)?))
        }
        SettingKey::LaunchAtStartup => Ok(SettingUpdate::LaunchAtStartup(expect_bool(key, value)?)),
        SettingKey::NotificationsEnabled => Ok(SettingUpdate::NotificationsEnabled(expect_bool(
            key, value,
        )?)),
        SettingKey::WidgetOpacity => {
            let number = value
                .as_f64()
                .ok_or_else(|| error(key, "expected a number between 0.60 and 1.00"))?;
            if !number.is_finite() || !(WIDGET_OPACITY_MIN..=WIDGET_OPACITY_MAX).contains(&number) {
                return Err(error(key, "opacity must be between 0.60 and 1.00"));
            }
            // Normalize to two decimal places (whole percentage points).
            let rounded = (number * 100.0).round() / 100.0;
            Ok(SettingUpdate::WidgetOpacity(rounded))
        }
        SettingKey::CpuRamSec
        | SettingKey::NetworkSec
        | SettingKey::ThermalSec
        | SettingKey::GpuSec
        | SettingKey::BatterySec
        | SettingKey::StorageSec
        | SettingKey::SystemSec
        | SettingKey::ProcessesSec => {
            let limit = key
                .interval_limit()
                .ok_or_else(|| error(key, "not an interval setting"))?;
            let Some(seconds) = value.as_u64() else {
                return Err(error(key, "expected a whole number of seconds"));
            };
            if !limit.accepts(seconds) {
                return Err(error(
                    key,
                    format!(
                        "interval must be between {} and {} seconds",
                        limit.min_secs, limit.max_secs
                    ),
                ));
            }
            let seconds =
                u32::try_from(seconds).map_err(|_| error(key, "interval is out of range"))?;
            Ok(SettingUpdate::Interval { key, seconds })
        }
        SettingKey::RetentionSnapshotsDays
        | SettingKey::RetentionHourlyDays
        | SettingKey::RetentionDailyDays
        | SettingKey::RetentionNotificationsDays
        | SettingKey::RetentionActivityDays => {
            let Some(days) = value.as_u64() else {
                return Err(error(key, "expected a whole number of days"));
            };
            if !(u64::from(RETENTION_MIN_DAYS)..=u64::from(RETENTION_MAX_DAYS)).contains(&days) {
                return Err(error(
                    key,
                    format!(
                        "retention must be between {RETENTION_MIN_DAYS} and {RETENTION_MAX_DAYS} days"
                    ),
                ));
            }
            let days = u16::try_from(days).map_err(|_| error(key, "retention is out of range"))?;
            let scope = match key {
                SettingKey::RetentionSnapshotsDays => RetentionScope::Snapshots,
                SettingKey::RetentionHourlyDays => RetentionScope::Hourly,
                SettingKey::RetentionDailyDays => RetentionScope::Daily,
                SettingKey::RetentionNotificationsDays => RetentionScope::Notifications,
                SettingKey::RetentionActivityDays => RetentionScope::ActivitySessions,
                _ => return Err(error(key, "not a retention setting")),
            };
            Ok(SettingUpdate::Retention { scope, days })
        }
        SettingKey::TrackingActivityEnabled => {
            Ok(SettingUpdate::TrackingEnabled(expect_bool(key, value)?))
        }
        SettingKey::WellbeingBreakNotifications => Ok(SettingUpdate::BreakNotificationsEnabled(
            expect_bool(key, value)?,
        )),
        SettingKey::WellbeingIdleThresholdSec => {
            let seconds = expect_bounded_int(
                key,
                value,
                IDLE_THRESHOLD_MIN_SECS,
                IDLE_THRESHOLD_MAX_SECS,
                "idle threshold",
            )?;
            Ok(SettingUpdate::IdleThresholdSecs(seconds))
        }
        SettingKey::WellbeingBreakIntervalMin => {
            let minutes = expect_bounded_int(
                key,
                value,
                u64::from(BREAK_INTERVAL_MIN_MINS),
                u64::from(BREAK_INTERVAL_MAX_MINS),
                "break interval",
            )?;
            Ok(SettingUpdate::BreakIntervalMins(minutes as u16))
        }
        SettingKey::WellbeingBreakDurationMin => {
            let minutes = expect_bounded_int(
                key,
                value,
                u64::from(BREAK_DURATION_MIN_MINS),
                u64::from(BREAK_DURATION_MAX_MINS),
                "break duration",
            )?;
            Ok(SettingUpdate::BreakDurationMins(minutes as u16))
        }
        SettingKey::WellbeingSnoozeMin => {
            let minutes = expect_bounded_int(
                key,
                value,
                u64::from(SNOOZE_MIN_MINS),
                u64::from(SNOOZE_MAX_MINS),
                "snooze duration",
            )?;
            Ok(SettingUpdate::SnoozeMins(minutes as u16))
        }
        SettingKey::RelaxVolume => {
            let number = value
                .as_f64()
                .ok_or_else(|| error(key, "expected a number between 0.0 and 1.0"))?;
            if !number.is_finite() || !(RELAX_VOLUME_MIN..=RELAX_VOLUME_MAX).contains(&number) {
                return Err(error(key, "relax volume must be between 0.0 and 1.0"));
            }
            let rounded = (number * 100.0).round() / 100.0;
            Ok(SettingUpdate::RelaxVolume(rounded))
        }
        SettingKey::WellbeingDailyTargetMin => {
            let minutes = expect_bounded_int(
                key,
                value,
                u64::from(super::wellbeing::DAILY_TARGET_MIN_MINS),
                u64::from(super::wellbeing::DAILY_TARGET_MAX_MINS),
                "daily target",
            )?;
            Ok(SettingUpdate::DailyTargetMins(minutes as u16))
        }
        SettingKey::DesktopPetEnabled => {
            Ok(SettingUpdate::DesktopPetEnabled(expect_bool(key, value)?))
        }
        SettingKey::PetFreeRoaming => Ok(SettingUpdate::PetFreeRoaming(expect_bool(key, value)?)),
        SettingKey::PetScreenEdgeSurprises => Ok(SettingUpdate::PetScreenEdgeSurprises(
            expect_bool(key, value)?,
        )),
        SettingKey::PetCursorInteraction => Ok(SettingUpdate::PetCursorInteraction(expect_bool(
            key, value,
        )?)),
        SettingKey::PetRandomBehaviors => {
            Ok(SettingUpdate::PetRandomBehaviors(expect_bool(key, value)?))
        }
        SettingKey::PetSmartReactions => {
            Ok(SettingUpdate::PetSmartReactions(expect_bool(key, value)?))
        }
        SettingKey::PetAlwaysOnTop => Ok(SettingUpdate::PetAlwaysOnTop(expect_bool(key, value)?)),
        SettingKey::PetRoamingSpeed => Ok(SettingUpdate::PetRoamingSpeed(expect_bounded_ratio(
            key,
            value,
            PET_ROAMING_SPEED_MIN,
            PET_ROAMING_SPEED_MAX,
            "roaming speed",
        )?)),
        SettingKey::PetSurpriseFrequency => {
            Ok(SettingUpdate::PetSurpriseFrequency(expect_bounded_ratio(
                key,
                value,
                PET_SURPRISE_FREQUENCY_MIN,
                PET_SURPRISE_FREQUENCY_MAX,
                "surprise frequency",
            )?))
        }
        SettingKey::PetInteractionIntensity => Ok(SettingUpdate::PetInteractionIntensity(
            expect_bounded_ratio(
                key,
                value,
                PET_INTERACTION_INTENSITY_MIN,
                PET_INTERACTION_INTENSITY_MAX,
                "interaction intensity",
            )?,
        )),
        SettingKey::PetQuietHoursEnabled => Ok(SettingUpdate::PetQuietHoursEnabled(expect_bool(
            key, value,
        )?)),
        SettingKey::PetQuietHoursStartMin | SettingKey::PetQuietHoursEndMin => {
            let minutes = expect_bounded_int(
                key,
                value,
                0,
                u64::from(PET_QUIET_HOURS_MAX_MIN),
                "quiet hours minute",
            )?;
            if key == SettingKey::PetQuietHoursStartMin {
                Ok(SettingUpdate::PetQuietHoursStartMin(minutes as u16))
            } else {
                Ok(SettingUpdate::PetQuietHoursEndMin(minutes as u16))
            }
        }
    }
}

fn expect_bounded_ratio(
    key: SettingKey,
    value: &Value,
    min: f64,
    max: f64,
    label: &str,
) -> Result<f64, SettingError> {
    let number = value
        .as_f64()
        .ok_or_else(|| error(key, format!("expected a number for {label}")))?;
    if !number.is_finite() || !(min..=max).contains(&number) {
        return Err(error(
            key,
            format!("{label} must be between {min} and {max}"),
        ));
    }
    // Normalize to two decimal places so persisted values stay canonical.
    Ok((number * 100.0).round() / 100.0)
}

fn expect_bounded_int(
    key: SettingKey,
    value: &Value,
    min: u64,
    max: u64,
    label: &str,
) -> Result<u64, SettingError> {
    let Some(number) = value.as_u64() else {
        return Err(error(key, format!("expected a whole number for {label}")));
    };
    if !(min..=max).contains(&number) {
        return Err(error(
            key,
            format!("{label} must be between {min} and {max}"),
        ));
    }
    Ok(number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_match_the_approved_phase_two_baseline() {
        let settings = AppSettings::default();
        assert_eq!(settings.language, Language::Id);
        assert_eq!(settings.display_mode, DisplayMode::Floating);
        assert!(settings.widget_always_on_top);
        assert!((settings.widget_opacity - 0.94).abs() < f64::EPSILON);
        assert!(!settings.launch_at_startup);
        assert!(settings.notifications_enabled);
        assert_eq!(settings.polling, PollingConfig::default());
        assert_eq!(
            settings.retention,
            RetentionConfig {
                snapshots_days: 7,
                hourly_days: 90,
                daily_days: 365,
                notifications_days: 90,
                activity_sessions_days: 365
            }
        );
    }

    #[test]
    fn every_setting_key_round_trips_its_wire_and_storage_names() {
        let mut storage_keys = std::collections::BTreeSet::new();
        for key in SettingKey::ALL {
            let storage = key.storage_key();
            assert!(
                storage_keys.insert(storage),
                "duplicate storage key {storage}"
            );
        }
        assert_eq!(SettingKey::ALL.len(), 40);
        assert_eq!(
            SettingKey::parse_wire("language"),
            Some(SettingKey::Language)
        );
        assert_eq!(
            parse_setting_update(SettingKey::Language, &json!("en")).unwrap(),
            SettingUpdate::Language(Language::En)
        );
        assert!(parse_setting_update(SettingKey::Language, &json!("fr")).is_err());
        assert_eq!(
            SettingKey::parse_wire("wellbeingBreakIntervalMin"),
            Some(SettingKey::WellbeingBreakIntervalMin)
        );
        assert_eq!(
            SettingKey::parse_wire("widgetOpacity"),
            Some(SettingKey::WidgetOpacity)
        );
        assert_eq!(SettingKey::parse_wire("widget_opacity"), None);
        assert_eq!(SettingKey::parse_wire("unknown"), None);
        assert_eq!(SettingKey::parse_wire(""), None);
    }

    #[test]
    fn interval_limits_reject_out_of_range_and_wrong_types() {
        let cases = [
            (SettingKey::CpuRamSec, 1, 60, 2),
            (SettingKey::NetworkSec, 1, 60, 3),
            (SettingKey::ThermalSec, 2, 60, 5),
            (SettingKey::GpuSec, 2, 60, 5),
            (SettingKey::BatterySec, 10, 600, 30),
            (SettingKey::StorageSec, 30, 3600, 60),
            (SettingKey::SystemSec, 30, 3600, 60),
            (SettingKey::ProcessesSec, 2, 60, 5),
        ];
        for (key, min, max, default) in cases {
            let limit = key.interval_limit().unwrap();
            assert_eq!(
                (limit.min_secs, limit.max_secs, limit.default_secs),
                (min, max, default)
            );
            for seconds in [min, max, default] {
                let update = parse_setting_update(key, &json!(seconds)).unwrap();
                assert_eq!(
                    update,
                    SettingUpdate::Interval {
                        key,
                        seconds: seconds as u32
                    }
                );
                let mut settings = AppSettings::default();
                settings.apply(&update);
                let stored = settings.polling.clone();
                let mut expected = PollingConfig::default();
                expected.set_seconds(key, seconds);
                assert_eq!(stored, expected);
            }
            assert!(
                parse_setting_update(key, &json!(min - 1)).is_err(),
                "{key:?} accepted below-minimum interval"
            );
            assert!(
                parse_setting_update(key, &json!(max + 1)).is_err(),
                "{key:?} accepted above-maximum interval"
            );
        }

        assert!(parse_setting_update(SettingKey::CpuRamSec, &json!(0)).is_err());
        assert!(parse_setting_update(SettingKey::CpuRamSec, &json!(61)).is_err());
        assert!(parse_setting_update(SettingKey::BatterySec, &json!(9)).is_err());
        assert!(parse_setting_update(SettingKey::StorageSec, &json!(29)).is_err());
        assert!(parse_setting_update(SettingKey::CpuRamSec, &json!(2.5)).is_err());
        assert!(parse_setting_update(SettingKey::CpuRamSec, &json!("2")).is_err());
        assert!(parse_setting_update(SettingKey::CpuRamSec, &json!(-2)).is_err());
    }

    #[test]
    fn opacity_and_retention_are_bounded_and_normalized() {
        assert_eq!(
            parse_setting_update(SettingKey::WidgetOpacity, &json!(0.6)).unwrap(),
            SettingUpdate::WidgetOpacity(0.6)
        );
        assert_eq!(
            parse_setting_update(SettingKey::WidgetOpacity, &json!(0.999)).unwrap(),
            SettingUpdate::WidgetOpacity(1.0)
        );
        for bad in [json!(0.59), json!(1.01), json!("0.9"), json!(true)] {
            assert!(parse_setting_update(SettingKey::WidgetOpacity, &bad).is_err());
        }

        let retention =
            parse_setting_update(SettingKey::RetentionSnapshotsDays, &json!(30)).unwrap();
        assert_eq!(retention.to_json(), json!(30));
        let mut settings = AppSettings::default();
        settings.apply(&retention);
        assert_eq!(settings.retention.snapshots_days, 30);
        assert_eq!(settings.retention.hourly_days, 90);

        for bad in [json!(0), json!(3651), json!(7.5), json!("7")] {
            assert!(parse_setting_update(SettingKey::RetentionHourlyDays, &bad).is_err());
        }
    }

    #[test]
    fn wellbeing_settings_are_bounded_and_persist_canonically() {
        let cases: [(SettingKey, Value, SettingUpdate); 8] = [
            (
                SettingKey::TrackingActivityEnabled,
                json!(false),
                SettingUpdate::TrackingEnabled(false),
            ),
            (
                SettingKey::WellbeingIdleThresholdSec,
                json!(120),
                SettingUpdate::IdleThresholdSecs(120),
            ),
            (
                SettingKey::WellbeingBreakIntervalMin,
                json!(45),
                SettingUpdate::BreakIntervalMins(45),
            ),
            (
                SettingKey::WellbeingBreakDurationMin,
                json!(7),
                SettingUpdate::BreakDurationMins(7),
            ),
            (
                SettingKey::WellbeingSnoozeMin,
                json!(15),
                SettingUpdate::SnoozeMins(15),
            ),
            (
                SettingKey::WellbeingBreakNotifications,
                json!(false),
                SettingUpdate::BreakNotificationsEnabled(false),
            ),
            (
                SettingKey::RelaxVolume,
                json!(0.42),
                SettingUpdate::RelaxVolume(0.42),
            ),
            (
                SettingKey::WellbeingDailyTargetMin,
                json!(300),
                SettingUpdate::DailyTargetMins(300),
            ),
        ];
        for (key, value, expected) in cases {
            assert_eq!(parse_setting_update(key, &value).unwrap(), expected);
        }

        let bad_cases = [
            (SettingKey::WellbeingIdleThresholdSec, json!(29)),
            (SettingKey::WellbeingIdleThresholdSec, json!(601)),
            (SettingKey::WellbeingIdleThresholdSec, json!(60.5)),
            (SettingKey::WellbeingBreakIntervalMin, json!(14)),
            (SettingKey::WellbeingBreakIntervalMin, json!(181)),
            (SettingKey::WellbeingBreakDurationMin, json!(1)),
            (SettingKey::WellbeingBreakDurationMin, json!(31)),
            (SettingKey::WellbeingSnoozeMin, json!(0)),
            (SettingKey::WellbeingSnoozeMin, json!(61)),
            (SettingKey::WellbeingDailyTargetMin, json!(29)),
            (SettingKey::WellbeingDailyTargetMin, json!(961)),
            (SettingKey::RelaxVolume, json!(-0.01)),
            (SettingKey::RelaxVolume, json!(1.01)),
            (SettingKey::RelaxVolume, json!("0.5")),
            (SettingKey::TrackingActivityEnabled, json!(1)),
            (SettingKey::WellbeingBreakNotifications, json!("yes")),
        ];
        for (key, value) in bad_cases {
            assert!(
                parse_setting_update(key, &value).is_err(),
                "{key:?} accepted {value}"
            );
        }

        let mut settings = AppSettings::default();
        settings.apply(
            &parse_setting_update(SettingKey::WellbeingBreakIntervalMin, &json!(45)).unwrap(),
        );
        settings.apply(
            &parse_setting_update(SettingKey::WellbeingBreakDurationMin, &json!(7)).unwrap(),
        );
        settings.apply(&parse_setting_update(SettingKey::WellbeingSnoozeMin, &json!(15)).unwrap());
        assert_eq!(settings.wellbeing.break_interval_secs, 45 * 60);
        assert_eq!(settings.wellbeing.break_duration_secs, 7 * 60);
        assert_eq!(settings.wellbeing.snooze_secs, 15 * 60);
    }

    #[test]
    fn desktop_pet_defaults_are_subtle_and_settings_validate() {
        let pet = DesktopPetConfig::default();
        assert!(pet.enabled);
        assert!(pet.free_roaming);
        assert!(pet.screen_edge_surprises);
        assert!(pet.cursor_interaction);
        assert!(pet.random_behaviors);
        assert!(pet.smart_reactions);
        assert!(pet.always_on_top);
        assert_eq!(pet.roaming_speed, 1.0);
        assert_eq!(pet.surprise_frequency, 0.25);
        assert_eq!(pet.interaction_intensity, 0.5);
        assert!(!pet.quiet_hours_enabled);
        assert_eq!(pet.quiet_hours_start_min, 22 * 60);
        assert_eq!(pet.quiet_hours_end_min, 7 * 60);

        let cases = [
            (SettingKey::DesktopPetEnabled, json!(false)),
            (SettingKey::PetFreeRoaming, json!(false)),
            (SettingKey::PetScreenEdgeSurprises, json!(false)),
            (SettingKey::PetCursorInteraction, json!(false)),
            (SettingKey::PetRandomBehaviors, json!(false)),
            (SettingKey::PetSmartReactions, json!(false)),
            (SettingKey::PetAlwaysOnTop, json!(false)),
            (SettingKey::PetQuietHoursEnabled, json!(true)),
        ];
        for (key, value) in cases {
            let update = parse_setting_update(key, &value).unwrap();
            let mut settings = AppSettings::default();
            settings.apply(&update);
            assert_eq!(
                serde_json::to_value(update.to_json()).unwrap(),
                value,
                "{key:?} did not persist its canonical value"
            );
        }

        assert_eq!(
            parse_setting_update(SettingKey::PetRoamingSpeed, &json!(1.756)).unwrap(),
            SettingUpdate::PetRoamingSpeed(1.76)
        );
        assert_eq!(
            parse_setting_update(SettingKey::PetSurpriseFrequency, &json!(0.555)).unwrap(),
            SettingUpdate::PetSurpriseFrequency(0.56)
        );
        assert_eq!(
            parse_setting_update(SettingKey::PetInteractionIntensity, &json!(0)).unwrap(),
            SettingUpdate::PetInteractionIntensity(0.0)
        );
        assert_eq!(
            parse_setting_update(SettingKey::PetQuietHoursStartMin, &json!(1439)).unwrap(),
            SettingUpdate::PetQuietHoursStartMin(1439)
        );
        assert_eq!(
            parse_setting_update(SettingKey::PetQuietHoursEndMin, &json!(0)).unwrap(),
            SettingUpdate::PetQuietHoursEndMin(0)
        );

        for (key, value) in [
            (SettingKey::PetRoamingSpeed, json!(0.49)),
            (SettingKey::PetRoamingSpeed, json!(2.01)),
            (SettingKey::PetRoamingSpeed, json!("1")),
            (SettingKey::PetSurpriseFrequency, json!(-0.01)),
            (SettingKey::PetSurpriseFrequency, json!(1.01)),
            (SettingKey::PetInteractionIntensity, json!(1.5)),
            (SettingKey::PetQuietHoursStartMin, json!(1440)),
            (SettingKey::PetQuietHoursEndMin, json!(-1)),
            (SettingKey::PetQuietHoursStartMin, json!(12.5)),
            (SettingKey::DesktopPetEnabled, json!(1)),
        ] {
            assert!(
                parse_setting_update(key, &value).is_err(),
                "{key:?} accepted {value}"
            );
        }

        let mut settings = AppSettings::default();
        settings.apply(&parse_setting_update(SettingKey::PetRoamingSpeed, &json!(1.5)).unwrap());
        settings
            .apply(&parse_setting_update(SettingKey::PetQuietHoursStartMin, &json!(1380)).unwrap());
        settings
            .apply(&parse_setting_update(SettingKey::DesktopPetEnabled, &json!(false)).unwrap());
        assert_eq!(settings.desktop_pet.roaming_speed, 1.5);
        assert_eq!(settings.desktop_pet.quiet_hours_start_min, 1380);
        assert!(!settings.desktop_pet.enabled);
    }

    #[test]
    fn booleans_and_display_mode_are_strictly_validated() {
        assert_eq!(
            parse_setting_update(SettingKey::DisplayMode, &json!("auto_hide")).unwrap(),
            SettingUpdate::DisplayMode(DisplayMode::AutoHide)
        );
        for bad in [json!("auto-hide"), json!("FLOATING"), json!(1), json!(null)] {
            assert!(parse_setting_update(SettingKey::DisplayMode, &bad).is_err());
        }
        assert!(parse_setting_update(SettingKey::WidgetAlwaysOnTop, &json!("true")).is_err());
        assert_eq!(
            parse_setting_update(SettingKey::WidgetAlwaysOnTop, &json!(false)).unwrap(),
            SettingUpdate::WidgetAlwaysOnTop(false)
        );
        assert!(parse_setting_update(SettingKey::LaunchAtStartup, &json!(0)).is_err());
        assert!(parse_setting_update(SettingKey::NotificationsEnabled, &json!({})).is_err());
    }
}
