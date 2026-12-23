//! Domain models for blay.me Companion v2 modules:
//! - Activity modes (`Santai` vs `Fokus` + Pomodoro)
//! - Expandable panel module visibility
//! - Smart Weather Companion
//! - Prayer & Ramadan Companion
//! - Daily Life Reminders
//! - Notification Intelligence & Blay Sense context rules
//! - Developer Companion (opt-in)

use serde::{Deserialize, Serialize};

/// Primary behavioral mode of the desktop companion.
/// Neither mode blocks desktop applications or locks the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityMode {
    #[default]
    Santai,
    Fokus,
}

impl ActivityMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Santai => "santai",
            Self::Fokus => "fokus",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "santai" => Some(Self::Santai),
            "fokus" => Some(Self::Fokus),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroPhase {
    #[default]
    Idle,
    Work,
    Break,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PomodoroConfig {
    pub work_min: u16,
    pub break_min: u16,
    pub auto_break_reminder: bool,
}

impl Default for PomodoroConfig {
    fn default() -> Self {
        Self {
            work_min: 25,
            break_min: 5,
            auto_break_reminder: true,
        }
    }
}

impl PomodoroConfig {
    pub fn clamped(self) -> Self {
        Self {
            work_min: self.work_min.clamp(5, 120),
            break_min: self.break_min.clamp(1, 45),
            auto_break_reminder: self.auto_break_reminder,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleVisibility {
    pub life: bool,
    pub prayer: bool,
    pub weather: bool,
    pub focus: bool,
    pub developer: bool,
}

impl Default for ModuleVisibility {
    fn default() -> Self {
        Self {
            life: true,
            prayer: true,
            weather: true,
            focus: true,
            developer: false, // opt-in for developers
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPriority {
    Critical,
    Important,
    #[default]
    Normal,
    Low,
}

impl NotificationPriority {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::Important => "important",
            Self::Normal => "normal",
            Self::Low => "low",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "critical" => Some(Self::Critical),
            "important" => Some(Self::Important),
            "normal" => Some(Self::Normal),
            "low" => Some(Self::Low),
            _ => None,
        }
    }

    pub const fn rank(self) -> u8 {
        match self {
            Self::Critical => 4,
            Self::Important => 3,
            Self::Normal => 2,
            Self::Low => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MascotFrequency {
    Quiet,
    #[default]
    Balanced,
    Lively,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationIntelligenceConfig {
    pub dnd_enabled: bool,
    pub quiet_hours_enabled: bool,
    pub quiet_start_hhmm: String,
    pub quiet_end_hhmm: String,
    pub cooldown_minutes: u16,
    pub sound_enabled: bool,
    pub mascot_frequency: MascotFrequency,
    pub allow_important_in_focus: bool,
}

impl Default for NotificationIntelligenceConfig {
    fn default() -> Self {
        Self {
            dnd_enabled: false,
            quiet_hours_enabled: false,
            quiet_start_hhmm: "22:30".to_owned(),
            quiet_end_hhmm: "06:30".to_owned(),
            cooldown_minutes: 15,
            sound_enabled: true,
            mascot_frequency: MascotFrequency::Balanced,
            allow_important_in_focus: true,
        }
    }
}

impl NotificationIntelligenceConfig {
    pub fn sanitized(mut self) -> Self {
        self.cooldown_minutes = self.cooldown_minutes.clamp(1, 180);
        if !is_valid_hhmm(&self.quiet_start_hhmm) {
            self.quiet_start_hhmm = "22:30".to_owned();
        }
        if !is_valid_hhmm(&self.quiet_end_hhmm) {
            self.quiet_end_hhmm = "06:30".to_owned();
        }
        self
    }
}

pub fn is_valid_hhmm(value: &str) -> bool {
    let Some((h, m)) = value.split_once(':') else {
        return false;
    };
    if h.len() != 2 || m.len() != 2 {
        return false;
    }
    matches!((h.parse::<u8>(), m.parse::<u8>()), (Ok(hh), Ok(mm)) if hh < 24 && mm < 60)
}

pub fn parse_hhmm_minutes(value: &str) -> Option<u16> {
    if !is_valid_hhmm(value) {
        return None;
    }
    let (h, m) = value.split_once(':')?;
    let hh = h.parse::<u16>().ok()?;
    let mm = m.parse::<u16>().ok()?;
    Some(hh * 60 + mm)
}

/// Smart Weather user configuration (opt-in network refresh, manual default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherConfig {
    pub enabled: bool,
    pub location_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub auto_location_consent: bool,
    pub rain_alerts_enabled: bool,
    pub extreme_alerts_enabled: bool,
    pub refresh_interval_min: u16,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            location_name: "Jakarta, Indonesia".to_owned(),
            latitude: -6.2088,
            longitude: 106.8456,
            auto_location_consent: false,
            rain_alerts_enabled: true,
            extreme_alerts_enabled: true,
            refresh_interval_min: 30,
        }
    }
}

impl WeatherConfig {
    pub fn sanitized(mut self) -> Self {
        self.location_name = self.location_name.trim().chars().take(80).collect();
        if self.location_name.is_empty() {
            self.location_name = "Jakarta, Indonesia".to_owned();
        }
        if !self.latitude.is_finite() || !(-90.0..=90.0).contains(&self.latitude) {
            self.latitude = -6.2088;
        }
        if !self.longitude.is_finite() || !(-180.0..=180.0).contains(&self.longitude) {
            self.longitude = 106.8456;
        }
        self.refresh_interval_min = self.refresh_interval_min.clamp(15, 240);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrayerMethod {
    #[default]
    Kemenag,
    Mwl,
    Isna,
    UmmAlQura,
    Egyptian,
    Karachi,
    Singapore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsrMadhab {
    #[default]
    Shafi,
    Hanafi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrayerOffsets {
    pub fajr: i16,
    pub dhuhr: i16,
    pub asr: i16,
    pub maghrib: i16,
    pub isha: i16,
}

impl PrayerOffsets {
    pub fn clamped(self) -> Self {
        Self {
            fajr: self.fajr.clamp(-60, 60),
            dhuhr: self.dhuhr.clamp(-60, 60),
            asr: self.asr.clamp(-60, 60),
            maghrib: self.maghrib.clamp(-60, 60),
            isha: self.isha.clamp(-60, 60),
        }
    }
}

/// Optional Prayer & Ramadan Companion configuration (100% offline calculation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrayerConfig {
    pub enabled: bool,
    pub location_name: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Fixed UTC offset in minutes (e.g. +420 for WIB / UTC+7). `None` uses OS local timezone.
    pub timezone_offset_min: Option<i32>,
    pub method: PrayerMethod,
    pub madhab: AsrMadhab,
    pub offsets: PrayerOffsets,
    pub imsak_before_fajr_min: u8,
    pub reminder_before_min: u8,
    /// Never enabled automatically without explicit user opt-in.
    pub azan_sound_enabled: bool,
    pub sahur_reminder_enabled: bool,
    pub iftar_reminder_enabled: bool,
    pub monday_thursday_fasting: bool,
    pub hijri_day_adjustment: i8,
}

impl Default for PrayerConfig {
    fn default() -> Self {
        Self {
            enabled: false, // completely optional until enabled by user
            location_name: "Jakarta, Indonesia".to_owned(),
            latitude: -6.2088,
            longitude: 106.8456,
            timezone_offset_min: None,
            method: PrayerMethod::Kemenag,
            madhab: AsrMadhab::Shafi,
            offsets: PrayerOffsets::default(),
            imsak_before_fajr_min: 10,
            reminder_before_min: 10,
            azan_sound_enabled: false,
            sahur_reminder_enabled: true,
            iftar_reminder_enabled: true,
            monday_thursday_fasting: false,
            hijri_day_adjustment: 0,
        }
    }
}

impl PrayerConfig {
    pub fn sanitized(mut self) -> Self {
        self.location_name = self.location_name.trim().chars().take(80).collect();
        if self.location_name.is_empty() {
            self.location_name = "Jakarta, Indonesia".to_owned();
        }
        if !self.latitude.is_finite() || !(-90.0..=90.0).contains(&self.latitude) {
            self.latitude = -6.2088;
        }
        if !self.longitude.is_finite() || !(-180.0..=180.0).contains(&self.longitude) {
            self.longitude = 106.8456;
        }
        self.timezone_offset_min = self
            .timezone_offset_min
            .map(|offset| offset.clamp(-12 * 60, 14 * 60));
        self.offsets = self.offsets.clamped();
        self.imsak_before_fajr_min = self.imsak_before_fajr_min.clamp(5, 30);
        self.reminder_before_min = self.reminder_before_min.clamp(0, 60);
        self.hijri_day_adjustment = self.hijri_day_adjustment.clamp(-2, 2);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DailyReminderKind {
    Water,
    Meal,
    Break,
    Stretch,
    Sleep,
    WorkStart,
    WorkEnd,
    Custom,
}

impl DailyReminderKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Water => "water",
            Self::Meal => "meal",
            Self::Break => "break",
            Self::Stretch => "stretch",
            Self::Sleep => "sleep",
            Self::WorkStart => "work_start",
            Self::WorkEnd => "work_end",
            Self::Custom => "custom",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "water" => Some(Self::Water),
            "meal" => Some(Self::Meal),
            "break" => Some(Self::Break),
            "stretch" => Some(Self::Stretch),
            "sleep" => Some(Self::Sleep),
            "work_start" => Some(Self::WorkStart),
            "work_end" => Some(Self::WorkEnd),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderScheduleType {
    Interval,
    FixedTime,
}

impl ReminderScheduleType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Interval => "interval",
            Self::FixedTime => "fixed_time",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "interval" => Some(Self::Interval),
            "fixed_time" => Some(Self::FixedTime),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyReminder {
    pub id: String,
    pub kind: DailyReminderKind,
    pub title: String,
    pub enabled: bool,
    pub schedule_type: ReminderScheduleType,
    pub interval_min: Option<u16>,
    pub time_hhmm: Option<String>,
    /// Bitmask Mon=1..Sun=64 (127 = every day, 31 = Mon..Fri).
    pub days_mask: u8,
    pub sound_enabled: bool,
    pub snoozed_until: Option<i64>,
    pub last_triggered_at: Option<i64>,
}

/// Opt-in Developer Companion configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeveloperConfig {
    pub enabled: bool,
    pub docker_enabled: bool,
    pub dev_ports: Vec<u16>,
    pub long_running_hours_threshold: u16,
    pub high_ram_mb_threshold: u32,
}

impl Default for DeveloperConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            docker_enabled: false,
            dev_ports: vec![3000, 5173, 8000, 8080, 1420, 5432, 3306, 6379],
            long_running_hours_threshold: 8,
            high_ram_mb_threshold: 512,
        }
    }
}

impl DeveloperConfig {
    pub fn sanitized(mut self) -> Self {
        self.dev_ports.retain(|port| *port >= 1024);
        self.dev_ports.sort_unstable();
        self.dev_ports.dedup();
        self.dev_ports.truncate(16);
        self.long_running_hours_threshold = self.long_running_hours_threshold.clamp(1, 168);
        self.high_ram_mb_threshold = self.high_ram_mb_threshold.clamp(64, 32_768);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeveloperWorkspace {
    pub id: String,
    pub name: String,
    pub path: String,
    pub dev_ports: Vec<u16>,
}

/// Consolidated companion configuration persisted in SQLite `companion_state`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CompanionConfig {
    pub activity_mode: ActivityMode,
    pub pomodoro: PomodoroConfig,
    pub modules: ModuleVisibility,
    pub notifications: NotificationIntelligenceConfig,
    pub weather: WeatherConfig,
    pub prayer: PrayerConfig,
    pub developer: DeveloperConfig,
}
