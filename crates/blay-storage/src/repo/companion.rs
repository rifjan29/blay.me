//! Local SQLite persistence for Companion v2 modules:
//! - `companion_state` (ActivityMode, Pomodoro, ModuleVisibility, WeatherConfig,
//!   PrayerConfig, NotificationIntelligenceConfig, DeveloperConfig)
//! - `weather_cache` (latest cached weather payload)
//! - `daily_reminders` (water, meal, break, stretch, sleep, work, custom)
//! - `developer_workspaces` (registered local git/dev folders)
//! - extended `notification_history` with priority, rule_id, title, body

use blay_core::model::companion::{
    CompanionConfig, DailyReminder, DailyReminderKind, DeveloperWorkspace, NotificationPriority,
    ReminderScheduleType,
};
use blay_core::model::wellbeing::{NotificationAction, NotificationKind, NotificationSeverity};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Serialize};

use crate::error::StorageError;

pub const KEY_ACTIVITY_MODE: &str = "activity_mode";
pub const KEY_POMODORO: &str = "pomodoro";
pub const KEY_MODULES: &str = "modules";
pub const KEY_NOTIFICATIONS: &str = "notifications";
pub const KEY_WEATHER_CONFIG: &str = "weather_config";
pub const KEY_PRAYER_CONFIG: &str = "prayer_config";
pub const KEY_DEVELOPER_CONFIG: &str = "developer_config";

#[derive(Debug, Clone, PartialEq)]
pub struct CachedWeatherRow {
    pub location_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub source: String,
    pub payload_json: String,
    pub fetched_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichNotificationRecord {
    pub id: i64,
    pub ts: i64,
    pub kind: NotificationKind,
    pub severity: NotificationSeverity,
    pub priority: NotificationPriority,
    pub rule_id: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub action: NotificationAction,
    pub snooze_until: Option<i64>,
}

pub fn get_state_json<T: DeserializeOwned>(
    conn: &Connection,
    key: &str,
) -> Result<Option<T>, StorageError> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT value_json FROM companion_state WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;
    match raw {
        None => Ok(None),
        Some(text) => Ok(serde_json::from_str(&text).ok()),
    }
}

pub fn set_state_json<T: Serialize>(
    conn: &Connection,
    key: &str,
    value: &T,
    now_unix: i64,
) -> Result<(), StorageError> {
    let encoded = serde_json::to_string(value)?;
    conn.execute(
        "INSERT INTO companion_state (key, value_json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, encoded, now_unix],
    )?;
    Ok(())
}

pub fn load_companion_config(conn: &Connection) -> Result<CompanionConfig, StorageError> {
    let mut cfg = CompanionConfig::default();
    if let Some(mode) = get_state_json(conn, KEY_ACTIVITY_MODE)? {
        cfg.activity_mode = mode;
    }
    if let Some(pomodoro) =
        get_state_json::<blay_core::model::companion::PomodoroConfig>(conn, KEY_POMODORO)?
    {
        cfg.pomodoro = pomodoro.clamped();
    }
    if let Some(modules) = get_state_json(conn, KEY_MODULES)? {
        cfg.modules = modules;
    }
    if let Some(notif) = get_state_json::<
        blay_core::model::companion::NotificationIntelligenceConfig,
    >(conn, KEY_NOTIFICATIONS)?
    {
        cfg.notifications = notif.sanitized();
    }
    if let Some(weather) =
        get_state_json::<blay_core::model::companion::WeatherConfig>(conn, KEY_WEATHER_CONFIG)?
    {
        cfg.weather = weather.sanitized();
    }
    if let Some(prayer) =
        get_state_json::<blay_core::model::companion::PrayerConfig>(conn, KEY_PRAYER_CONFIG)?
    {
        cfg.prayer = prayer.sanitized();
    }
    if let Some(dev) =
        get_state_json::<blay_core::model::companion::DeveloperConfig>(conn, KEY_DEVELOPER_CONFIG)?
    {
        cfg.developer = dev.sanitized();
    }
    Ok(cfg)
}

pub fn save_companion_config(
    conn: &Connection,
    cfg: &CompanionConfig,
    now_unix: i64,
) -> Result<(), StorageError> {
    set_state_json(conn, KEY_ACTIVITY_MODE, &cfg.activity_mode, now_unix)?;
    set_state_json(conn, KEY_POMODORO, &cfg.pomodoro.clamped(), now_unix)?;
    set_state_json(conn, KEY_MODULES, &cfg.modules, now_unix)?;
    set_state_json(
        conn,
        KEY_NOTIFICATIONS,
        &cfg.notifications.clone().sanitized(),
        now_unix,
    )?;
    set_state_json(
        conn,
        KEY_WEATHER_CONFIG,
        &cfg.weather.clone().sanitized(),
        now_unix,
    )?;
    set_state_json(
        conn,
        KEY_PRAYER_CONFIG,
        &cfg.prayer.clone().sanitized(),
        now_unix,
    )?;
    set_state_json(
        conn,
        KEY_DEVELOPER_CONFIG,
        &cfg.developer.clone().sanitized(),
        now_unix,
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Weather cache
// ---------------------------------------------------------------------------

pub fn load_weather_cache(conn: &Connection) -> Result<Option<CachedWeatherRow>, StorageError> {
    conn.query_row(
        "SELECT location_name, latitude, longitude, source, payload_json, fetched_at
         FROM weather_cache WHERE id = 1",
        [],
        |row| {
            Ok(CachedWeatherRow {
                location_name: row.get(0)?,
                latitude: row.get(1)?,
                longitude: row.get(2)?,
                source: row.get(3)?,
                payload_json: row.get(4)?,
                fetched_at: row.get(5)?,
            })
        },
    )
    .optional()
    .map_err(StorageError::from)
}

pub fn save_weather_cache(conn: &Connection, row: &CachedWeatherRow) -> Result<(), StorageError> {
    conn.execute(
        "INSERT INTO weather_cache (id, location_name, latitude, longitude, source, payload_json, fetched_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
           location_name = excluded.location_name,
           latitude = excluded.latitude,
           longitude = excluded.longitude,
           source = excluded.source,
           payload_json = excluded.payload_json,
           fetched_at = excluded.fetched_at",
        params![
            row.location_name,
            row.latitude,
            row.longitude,
            row.source,
            row.payload_json,
            row.fetched_at,
        ],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Daily life reminders
// ---------------------------------------------------------------------------

pub fn seed_default_reminders(conn: &Connection, now_unix: i64) -> Result<(), StorageError> {
    let existing: i64 = conn.query_row("SELECT COUNT(*) FROM daily_reminders", [], |r| r.get(0))?;
    if existing > 0 {
        return Ok(());
    }
    let defaults = [
        (
            "builtin_water",
            "water",
            "Minum air putih",
            1,
            "interval",
            Some(60_i64),
            None::<&str>,
            127,
        ),
        (
            "builtin_stretch",
            "stretch",
            "Peregangan bahu & mata",
            1,
            "interval",
            Some(90_i64),
            None,
            127,
        ),
        (
            "builtin_break",
            "break",
            "Istirahat sejenak",
            1,
            "interval",
            Some(50_i64),
            None,
            127,
        ),
        (
            "builtin_meal",
            "meal",
            "Waktunya makan siang",
            1,
            "fixed_time",
            None,
            Some("12:00"),
            127,
        ),
        (
            "builtin_work_start",
            "work_start",
            "Mulai sesi kerja",
            0,
            "fixed_time",
            None,
            Some("09:00"),
            31,
        ),
        (
            "builtin_work_end",
            "work_end",
            "Waktunya tutup laptop",
            0,
            "fixed_time",
            None,
            Some("17:30"),
            31,
        ),
        (
            "builtin_sleep",
            "sleep",
            "Siap-siap tidur",
            1,
            "fixed_time",
            None,
            Some("22:30"),
            127,
        ),
    ];
    for (id, kind, title, enabled, schedule_type, interval_min, time_hhmm, days_mask) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO daily_reminders (
                id, kind, title, enabled, schedule_type, interval_min, time_hhmm,
                days_mask, sound_enabled, snoozed_until, last_triggered_at, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, NULL, NULL, ?9, ?9)",
            params![
                id,
                kind,
                title,
                enabled,
                schedule_type,
                interval_min,
                time_hhmm,
                days_mask,
                now_unix,
            ],
        )?;
    }
    Ok(())
}

pub fn list_daily_reminders(conn: &Connection) -> Result<Vec<DailyReminder>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, enabled, schedule_type, interval_min, time_hhmm,
                days_mask, sound_enabled, snoozed_until, last_triggered_at
         FROM daily_reminders
         ORDER BY created_at ASC, id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, Option<i64>>(5)?,
            row.get::<_, Option<String>>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, i64>(8)?,
            row.get::<_, Option<i64>>(9)?,
            row.get::<_, Option<i64>>(10)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (
            id,
            kind_str,
            title,
            enabled,
            sched_str,
            interval_min,
            time_hhmm,
            days_mask,
            sound_enabled,
            snoozed_until,
            last_triggered_at,
        ) = row?;
        let Some(kind) = DailyReminderKind::parse(&kind_str) else {
            continue;
        };
        let Some(schedule_type) = ReminderScheduleType::parse(&sched_str) else {
            continue;
        };
        out.push(DailyReminder {
            id,
            kind,
            title,
            enabled: enabled != 0,
            schedule_type,
            interval_min: interval_min.and_then(|v| u16::try_from(v).ok()),
            time_hhmm,
            days_mask: u8::try_from(days_mask).unwrap_or(127),
            sound_enabled: sound_enabled != 0,
            snoozed_until,
            last_triggered_at,
        });
    }
    Ok(out)
}

pub fn upsert_daily_reminder(
    conn: &Connection,
    reminder: &DailyReminder,
    now_unix: i64,
) -> Result<(), StorageError> {
    conn.execute(
        "INSERT INTO daily_reminders (
            id, kind, title, enabled, schedule_type, interval_min, time_hhmm,
            days_mask, sound_enabled, snoozed_until, last_triggered_at, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)
        ON CONFLICT(id) DO UPDATE SET
            kind = excluded.kind,
            title = excluded.title,
            enabled = excluded.enabled,
            schedule_type = excluded.schedule_type,
            interval_min = excluded.interval_min,
            time_hhmm = excluded.time_hhmm,
            days_mask = excluded.days_mask,
            sound_enabled = excluded.sound_enabled,
            snoozed_until = excluded.snoozed_until,
            last_triggered_at = excluded.last_triggered_at,
            updated_at = excluded.updated_at",
        params![
            reminder.id,
            reminder.kind.as_str(),
            reminder.title,
            if reminder.enabled { 1_i64 } else { 0_i64 },
            reminder.schedule_type.as_str(),
            reminder.interval_min.map(i64::from),
            reminder.time_hhmm,
            i64::from(reminder.days_mask),
            if reminder.sound_enabled { 1_i64 } else { 0_i64 },
            reminder.snoozed_until,
            reminder.last_triggered_at,
            now_unix,
        ],
    )?;
    Ok(())
}

pub fn delete_daily_reminder(conn: &Connection, id: &str) -> Result<bool, StorageError> {
    let deleted = conn.execute("DELETE FROM daily_reminders WHERE id = ?1", params![id])?;
    Ok(deleted > 0)
}

pub fn snooze_daily_reminder(
    conn: &Connection,
    id: &str,
    snoozed_until: i64,
    now_unix: i64,
) -> Result<bool, StorageError> {
    let updated = conn.execute(
        "UPDATE daily_reminders SET snoozed_until = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, snoozed_until, now_unix],
    )?;
    Ok(updated > 0)
}

pub fn mark_reminder_triggered(
    conn: &Connection,
    id: &str,
    triggered_at: i64,
) -> Result<(), StorageError> {
    conn.execute(
        "UPDATE daily_reminders
         SET last_triggered_at = ?2, snoozed_until = NULL, updated_at = ?2
         WHERE id = ?1",
        params![id, triggered_at],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Developer workspaces
// ---------------------------------------------------------------------------

pub fn list_developer_workspaces(
    conn: &Connection,
) -> Result<Vec<DeveloperWorkspace>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, path, dev_ports_json FROM developer_workspaces ORDER BY created_at ASC, name ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, name, path, ports_json) = row?;
        let dev_ports: Vec<u16> = serde_json::from_str(&ports_json).unwrap_or_default();
        out.push(DeveloperWorkspace {
            id,
            name,
            path,
            dev_ports,
        });
    }
    Ok(out)
}

pub fn upsert_developer_workspace(
    conn: &Connection,
    ws: &DeveloperWorkspace,
    now_unix: i64,
) -> Result<(), StorageError> {
    let ports_json = serde_json::to_string(&ws.dev_ports)?;
    conn.execute(
        "INSERT INTO developer_workspaces (id, name, path, dev_ports_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            path = excluded.path,
            dev_ports_json = excluded.dev_ports_json",
        params![ws.id, ws.name, ws.path, ports_json, now_unix],
    )?;
    Ok(())
}

pub fn delete_developer_workspace(conn: &Connection, id: &str) -> Result<bool, StorageError> {
    let deleted = conn.execute(
        "DELETE FROM developer_workspaces WHERE id = ?1",
        params![id],
    )?;
    Ok(deleted > 0)
}

// ---------------------------------------------------------------------------
// Rich Notification Intelligence History
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn insert_rich_notification(
    conn: &Connection,
    ts: i64,
    kind: NotificationKind,
    severity: NotificationSeverity,
    priority: NotificationPriority,
    rule_id: Option<&str>,
    title: Option<&str>,
    body: Option<&str>,
    action: NotificationAction,
    snooze_until: Option<i64>,
    now_unix: i64,
) -> Result<i64, StorageError> {
    conn.execute(
        "INSERT INTO notification_history (
            ts, kind, severity, priority, rule_id, title, body, action, snooze_until, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            ts,
            kind.as_str(),
            severity.as_str(),
            priority.as_str(),
            rule_id,
            title,
            body,
            action.as_str(),
            snooze_until,
            now_unix,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list_rich_notifications(
    conn: &Connection,
    limit: u32,
) -> Result<Vec<RichNotificationRecord>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, ts, kind, severity, priority, rule_id, title, body, action, snooze_until
         FROM notification_history
         ORDER BY ts DESC, id DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![i64::from(limit.max(1))], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, Option<String>>(5)?,
            row.get::<_, Option<String>>(6)?,
            row.get::<_, Option<String>>(7)?,
            row.get::<_, String>(8)?,
            row.get::<_, Option<i64>>(9)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, ts, kind_s, sev_s, prio_s, rule_id, title, body, act_s, snooze_until) = row?;
        let kind = match kind_s.as_str() {
            "break" => NotificationKind::Break,
            "thermal" => NotificationKind::Thermal,
            "storage" => NotificationKind::Storage,
            "battery" => NotificationKind::Battery,
            "weather" => NotificationKind::Weather,
            "prayer" => NotificationKind::Prayer,
            "reminder" => NotificationKind::Reminder,
            "developer" => NotificationKind::Developer,
            "focus" => NotificationKind::Focus,
            _ => NotificationKind::System,
        };
        let severity = match sev_s.as_str() {
            "critical" => NotificationSeverity::Critical,
            "warning" => NotificationSeverity::Warning,
            _ => NotificationSeverity::Info,
        };
        let priority = NotificationPriority::parse(&prio_s).unwrap_or(NotificationPriority::Normal);
        let action = match act_s.as_str() {
            "snoozed" => NotificationAction::Snoozed,
            "opened_relax" => NotificationAction::OpenedRelax,
            "dismissed" => NotificationAction::Dismissed,
            _ => NotificationAction::Shown,
        };
        out.push(RichNotificationRecord {
            id,
            ts,
            kind,
            severity,
            priority,
            rule_id,
            title,
            body,
            action,
            snooze_until,
        });
    }
    Ok(out)
}
