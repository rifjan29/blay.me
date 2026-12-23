//! Companion v2 runtime: owns ActivityMode (`Santai` vs `Fokus`), Pomodoro
//! timer, cached Smart Weather, offline Prayer & Ramadan schedule, Daily Life
//! Reminders scheduler, opt-in Developer Companion snapshot, and Blay Sense +
//! Notification Intelligence gate.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use blay_core::model::companion::{
    parse_hhmm_minutes, ActivityMode, CompanionConfig, DailyReminder, DeveloperWorkspace,
    NotificationPriority, PomodoroPhase, ReminderScheduleType,
};
use blay_core::model::sensor::SensorValue;
use blay_core::model::settings::Language;
use blay_core::model::telemetry::BatteryState;
use blay_core::model::wellbeing::{
    NotificationAction, NotificationKind, NotificationSeverity, WellbeingState,
};
use blay_core::time::{local_day_key, unix_now};
use blay_dev::{probe_developer_snapshot, stop_docker_container, DeveloperSnapshot};
use blay_monitoring::MonitorHandle;
use blay_prayer::{compute_schedule, PrayerDaySchedule};
use blay_recommendations::{
    evaluate_blay_sense, BlaySenseEvaluation, BlaySenseInput, BlaySenseSuggestion,
    DevContainerAlertSignal, DueReminderSignal, GateDecision, MascotMood, NotificationGate,
    PrayerAlertSignal,
};
use blay_storage::repo::companion as repo;
use blay_storage::DbClient;
use blay_weather::{
    detect_location_with_consent, fetch_weather, search_locations, LocationCandidate,
    WeatherSnapshot,
};
use chrono::{Datelike, Local, Timelike, Weekday};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::{NotificationExt, PermissionState};
use tokio_util::sync::CancellationToken;

use crate::app_state::AppState;
use crate::ipc::error::AppError;
use crate::wellbeing_runtime::WellbeingRuntime;
use crate::window_manager::{WindowLabel, WindowManager};

const COMPANION_TICK_SECS: u64 = 5;
const DEV_REFRESH_COOLDOWN_SECS: i64 = 60;
const CELEBRATION_WINDOW_SECS: i64 = 45;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PomodoroStateDto {
    pub phase: PomodoroPhase,
    pub work_min: u16,
    pub break_min: u16,
    pub auto_break_reminder: bool,
    pub started_at: Option<i64>,
    pub target_seconds: u64,
    pub elapsed_seconds: u64,
    pub remaining_seconds: u64,
    pub completed_cycles: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RichNotificationDto {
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

impl From<repo::RichNotificationRecord> for RichNotificationDto {
    fn from(r: repo::RichNotificationRecord) -> Self {
        Self {
            id: r.id,
            ts: r.ts,
            kind: r.kind,
            severity: r.severity,
            priority: r.priority,
            rule_id: r.rule_id,
            title: r.title,
            body: r.body,
            action: r.action,
            snooze_until: r.snooze_until,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionAlertEvent {
    pub rule_id: String,
    pub kind: NotificationKind,
    pub priority: NotificationPriority,
    pub mood: MascotMood,
    pub title: String,
    pub body: String,
    pub target_tab: String,
    pub with_sound: bool,
    pub play_azan: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionStateDto {
    pub config: CompanionConfig,
    pub pomodoro: PomodoroStateDto,
    pub weather: Option<WeatherSnapshot>,
    pub weather_error: Option<String>,
    pub prayer: PrayerDaySchedule,
    pub reminders: Vec<DailyReminder>,
    pub developer: DeveloperSnapshot,
    pub blay_sense: BlaySenseEvaluation,
    pub notifications: Vec<RichNotificationDto>,
}

#[derive(Debug, Clone)]
struct PomodoroRuntime {
    phase: PomodoroPhase,
    started_at: Option<i64>,
    target_seconds: u64,
    completed_cycles: u32,
    just_finished_at: Option<i64>,
}

impl Default for PomodoroRuntime {
    fn default() -> Self {
        Self {
            phase: PomodoroPhase::Idle,
            started_at: None,
            target_seconds: 25 * 60,
            completed_cycles: 0,
            just_finished_at: None,
        }
    }
}

struct CompanionInner {
    startup_ts: i64,
    config: CompanionConfig,
    pomodoro: PomodoroRuntime,
    weather: Option<WeatherSnapshot>,
    weather_error: Option<String>,
    reminders: Vec<DailyReminder>,
    workspaces: Vec<DeveloperWorkspace>,
    developer: DeveloperSnapshot,
    last_dev_probe_ts: i64,
    last_sense: BlaySenseEvaluation,
    gate: NotificationGate,
}

#[derive(Clone)]
pub struct CompanionRuntime {
    app: AppHandle,
    db_client: DbClient,
    monitor: MonitorHandle,
    window_manager: WindowManager,
    wellbeing: WellbeingRuntime,
    weather_in_flight: Arc<AtomicBool>,
    dev_in_flight: Arc<AtomicBool>,
    inner: Arc<Mutex<CompanionInner>>,
}

impl CompanionRuntime {
    pub fn new(
        app: AppHandle,
        db_client: DbClient,
        monitor: MonitorHandle,
        window_manager: WindowManager,
        wellbeing: WellbeingRuntime,
    ) -> Self {
        let now = unix_now();
        let config = db_client
            .call(|conn| repo::load_companion_config(conn))
            .unwrap_or_default();
        let reminders = db_client
            .call(|conn| repo::list_daily_reminders(conn))
            .unwrap_or_default();
        let workspaces = db_client
            .call(|conn| repo::list_developer_workspaces(conn))
            .unwrap_or_default();
        let cached_weather = db_client
            .call(|conn| repo::load_weather_cache(conn))
            .ok()
            .flatten()
            .and_then(|row| {
                serde_json::from_str::<WeatherSnapshot>(&row.payload_json)
                    .ok()
                    .map(|mut snap| {
                        snap.from_cache = true;
                        snap
                    })
            });

        let initial_dev = DeveloperSnapshot {
            enabled: config.developer.enabled,
            docker: blay_dev::DockerSnapshot {
                available: false,
                error: None,
                running_count: 0,
                containers: Vec::new(),
                disk_usage: None,
            },
            workspaces: Vec::new(),
            dev_servers: Vec::new(),
            recommendations: Vec::new(),
            sampled_at: 0,
        };

        let target_seconds = u64::from(config.pomodoro.work_min) * 60;
        let runtime = Self {
            app,
            db_client,
            monitor,
            window_manager,
            wellbeing,
            weather_in_flight: Arc::new(AtomicBool::new(false)),
            dev_in_flight: Arc::new(AtomicBool::new(false)),
            inner: Arc::new(Mutex::new(CompanionInner {
                startup_ts: now,
                config,
                pomodoro: PomodoroRuntime {
                    target_seconds,
                    ..Default::default()
                },
                weather: cached_weather,
                weather_error: None,
                reminders,
                workspaces,
                developer: initial_dev,
                last_dev_probe_ts: 0,
                last_sense: BlaySenseEvaluation {
                    mood: MascotMood::Relaxed,
                    suggestions: Vec::new(),
                },
                gate: NotificationGate::new(),
            })),
        };
        runtime.evaluate_sense_and_deliver(now, Vec::new());
        runtime
    }

    fn lock(&self) -> MutexGuard<'_, CompanionInner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn spawn(self, cancel: CancellationToken) {
        // Trigger initial background weather fetch if enabled and cache is stale/absent.
        self.maybe_refresh_weather_async(false);

        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(COMPANION_TICK_SECS));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return,
                _ = interval.tick() => {}
            }
            let mut tick_count: u64 = 0;
            loop {
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => break,
                    _ = interval.tick() => {
                        tick_count = tick_count.wrapping_add(1);
                        self.tick_once(tick_count);
                    }
                }
            }
        });
    }

    fn tick_once(&self, tick_count: u64) {
        let now = unix_now();
        let mut pomodoro_completed = false;
        let mut should_stop_focus_session = false;
        let mut pomodoro_active = false;

        {
            let mut inner = self.lock();
            if let Some(started) = inner.pomodoro.started_at {
                let elapsed = now.saturating_sub(started).max(0) as u64;
                if elapsed >= inner.pomodoro.target_seconds {
                    match inner.pomodoro.phase {
                        PomodoroPhase::Work => {
                            inner.pomodoro.completed_cycles =
                                inner.pomodoro.completed_cycles.saturating_add(1);
                            inner.pomodoro.just_finished_at = Some(now);
                            pomodoro_completed = true;
                            should_stop_focus_session = true;
                            if inner.config.pomodoro.auto_break_reminder {
                                inner.pomodoro.phase = PomodoroPhase::Break;
                                inner.pomodoro.started_at = Some(now);
                                inner.pomodoro.target_seconds =
                                    u64::from(inner.config.pomodoro.break_min) * 60;
                            } else {
                                inner.pomodoro.phase = PomodoroPhase::Idle;
                                inner.pomodoro.started_at = None;
                            }
                        }
                        PomodoroPhase::Break => {
                            inner.pomodoro.phase = PomodoroPhase::Idle;
                            inner.pomodoro.started_at = None;
                            inner.pomodoro.target_seconds =
                                u64::from(inner.config.pomodoro.work_min) * 60;
                        }
                        PomodoroPhase::Idle => {}
                    }
                }
                pomodoro_active = inner.pomodoro.phase != PomodoroPhase::Idle;
            }
        }

        if should_stop_focus_session {
            let _ = self.wellbeing.focus_stop();
        }

        // Check reminders & Blay Sense every 15s (every 3rd 5s tick) or immediately on Pomodoro completion.
        let sense_due = pomodoro_completed || tick_count.is_multiple_of(3);
        if sense_due {
            let due_reminders = self.collect_due_reminders(now);
            self.evaluate_sense_and_deliver(now, due_reminders);
        }

        // Auto-refresh weather when stale (checks interval internally; light check every 60s).
        if tick_count.is_multiple_of(12) {
            self.maybe_refresh_weather_async(false);
            self.maybe_probe_developer_async(false);
        }

        if pomodoro_active || pomodoro_completed || sense_due {
            self.publish_update();
        }
    }

    fn collect_due_reminders(&self, now: i64) -> Vec<DueReminderSignal> {
        let local_now = Local::now();
        let today_key = local_day_key(now);
        let weekday_bit: u8 = match local_now.weekday() {
            Weekday::Mon => 1,
            Weekday::Tue => 2,
            Weekday::Wed => 4,
            Weekday::Thu => 8,
            Weekday::Fri => 16,
            Weekday::Sat => 32,
            Weekday::Sun => 64,
        };
        let local_min = (local_now.hour() * 60 + local_now.minute()) as u16;

        let mut due = Vec::new();
        let mut triggered_ids = Vec::new();
        {
            let mut inner = self.lock();
            let startup_ts = inner.startup_ts;
            for reminder in &mut inner.reminders {
                if !reminder.enabled {
                    continue;
                }
                if reminder.days_mask & weekday_bit == 0 {
                    continue;
                }
                if reminder.snoozed_until.is_some_and(|until| until > now) {
                    continue;
                }
                let is_due = match reminder.schedule_type {
                    ReminderScheduleType::Interval => {
                        let mins = i64::from(reminder.interval_min.unwrap_or(60).max(5));
                        let baseline = reminder.last_triggered_at.unwrap_or(startup_ts);
                        now.saturating_sub(baseline) >= mins * 60
                    }
                    ReminderScheduleType::FixedTime => {
                        if let Some(target_min) =
                            reminder.time_hhmm.as_deref().and_then(parse_hhmm_minutes)
                        {
                            let within_window = local_min >= target_min
                                && local_min <= target_min.saturating_add(2);
                            let already_today = reminder
                                .last_triggered_at
                                .is_some_and(|ts| local_day_key(ts) == today_key);
                            within_window && !already_today
                        } else {
                            false
                        }
                    }
                };
                if is_due {
                    reminder.last_triggered_at = Some(now);
                    reminder.snoozed_until = None;
                    triggered_ids.push(reminder.id.clone());
                    due.push(DueReminderSignal {
                        id: reminder.id.clone(),
                        kind: reminder.kind.as_str().to_owned(),
                        title: reminder.title.clone(),
                        sound_enabled: reminder.sound_enabled,
                    });
                }
            }
        }

        if !triggered_ids.is_empty() {
            let client = self.db_client.clone();
            let _ = client.submit(move |conn| {
                for id in &triggered_ids {
                    repo::mark_reminder_triggered(conn, id, now)?;
                }
                Ok(())
            });
        }
        due
    }

    fn evaluate_sense_and_deliver(&self, now: i64, due_reminders: Vec<DueReminderSignal>) {
        let snapshot = self.monitor.latest();
        let wellbeing_state = self
            .wellbeing
            .state_dto()
            .map(|w| w.state)
            .unwrap_or(WellbeingState::Active);
        let break_schedule = self.wellbeing.break_schedule();
        let os_dnd = self.wellbeing.is_dnd_active().unwrap_or(false);

        let local_now = Local::now();
        let local_minute_of_day = (local_now.hour() * 60 + local_now.minute()) as u16;

        let cpu_pct = snapshot.cpu.as_ref().and_then(|c| match c.usage_pct {
            SensorValue::Available(v) => Some(v),
            _ => None,
        });
        let ram_pct =
            snapshot
                .memory
                .as_ref()
                .and_then(|m| match (&m.used_bytes, &m.total_bytes) {
                    (SensorValue::Available(u), SensorValue::Available(t)) if *t > 0 => {
                        Some((*u as f64 / *t as f64) * 100.0)
                    }
                    _ => None,
                });
        let temp_c = snapshot.thermal.as_ref().and_then(|t| match t.hottest_c {
            SensorValue::Available(v) => Some(v),
            _ => None,
        });
        let storage_pct =
            snapshot
                .storage
                .as_ref()
                .and_then(|s| match (&s.used_bytes, &s.total_bytes) {
                    (SensorValue::Available(u), SensorValue::Available(t)) if *t > 0 => {
                        Some((*u as f64 / *t as f64) * 100.0)
                    }
                    _ => None,
                });
        let battery_pct = snapshot.battery.as_ref().and_then(|b| match b.percent {
            SensorValue::Available(v) => Some(v),
            _ => None,
        });
        let battery_charging = snapshot.battery.as_ref().and_then(|b| match b.state {
            SensorValue::Available(BatteryState::Charging | BatteryState::Full) => Some(true),
            SensorValue::Available(_) => Some(false),
            _ => None,
        });
        let (top_ram_process, top_ram_mb) = snapshot
            .processes
            .as_ref()
            .and_then(|p| match p {
                SensorValue::Available(list) => list.iter().max_by_key(|proc| proc.memory_bytes),
                SensorValue::Unavailable(_) => None,
            })
            .map(|proc| {
                (
                    Some(proc.name.clone()),
                    Some(proc.memory_bytes / (1024 * 1024)),
                )
            })
            .unwrap_or((None, None));

        let language = self
            .app
            .try_state::<AppState>()
            .map(|s| s.settings().language)
            .unwrap_or(Language::Id);
        let app_notif_enabled = self
            .app
            .try_state::<AppState>()
            .map(|s| s.settings().notifications_enabled)
            .unwrap_or(true);

        let mut alerts_to_deliver: Vec<(BlaySenseSuggestion, bool, bool)> = Vec::new();
        {
            let mut inner = self.lock();
            let prayer_sched = compute_schedule(&inner.config.prayer, now);

            let prayer_alert = prayer_sched
                .upcoming_alert
                .as_ref()
                .map(|a| PrayerAlertSignal {
                    rule_id: format!(
                        "prayer_{}_{}_{}",
                        a.kind, a.prayer_id, prayer_sched.date_gregorian
                    ),
                    prayer_name: prayer_display_name(&a.prayer_id, &a.kind),
                    minutes_until: a.minutes_left,
                    is_ramadan_event: a.kind == "sahur" || a.kind == "iftar",
                });

            let weather_ref = if inner.config.weather.enabled {
                inner.weather.as_ref()
            } else {
                None
            };

            let dev_alerts: Vec<DevContainerAlertSignal> = if inner.config.developer.enabled {
                inner
                    .developer
                    .docker
                    .containers
                    .iter()
                    .filter(|c| c.warning_high_ram || c.warning_long_running)
                    .take(2)
                    .map(|c| DevContainerAlertSignal {
                        container_name: c.name.clone(),
                        memory_mb: c.ram_mb.map(|m| m.round() as u64),
                        uptime_hours: Some(c.uptime_hours.floor() as u64),
                    })
                    .collect()
            } else {
                Vec::new()
            };

            let pomodoro_just_finished = inner
                .pomodoro
                .just_finished_at
                .is_some_and(|ts| now.saturating_sub(ts) <= CELEBRATION_WINDOW_SECS);

            let input = BlaySenseInput {
                now_unix: now,
                local_minute_of_day,
                activity_mode: inner.config.activity_mode,
                wellbeing_state,
                pomodoro_active: inner.pomodoro.phase == PomodoroPhase::Work,
                pomodoro_just_finished,
                active_since_break_secs: break_schedule.active_since_reset_secs,
                break_interval_secs: break_schedule.interval_secs,
                cpu_pct,
                ram_pct,
                temp_c,
                storage_pct,
                battery_pct,
                battery_charging,
                top_ram_process,
                top_ram_mb,
                weather_raining_now: weather_ref.is_some_and(|w| w.is_raining_now),
                weather_rain_prob_pct: weather_ref.and_then(|w| {
                    if inner.config.weather.rain_alerts_enabled {
                        Some(w.next_rain_prob_pct)
                    } else {
                        None
                    }
                }),
                weather_temp_c: weather_ref.map(|w| w.current_temp_c),
                weather_extreme_code: weather_ref.and_then(|w| {
                    if inner.config.weather.extreme_alerts_enabled {
                        w.extreme_alert.clone()
                    } else {
                        None
                    }
                }),
                prayer_alert,
                fasting_sunnah_today: prayer_sched.enabled && prayer_sched.sunnah_fasting_note,
                due_reminders,
                dev_alerts,
            };

            let eval = evaluate_blay_sense(&input);
            let notif_cfg = inner.config.notifications.clone();
            let mode = inner.config.activity_mode;
            let azan_enabled = inner.config.prayer.azan_sound_enabled;

            if app_notif_enabled {
                for suggestion in &eval.suggestions {
                    if let GateDecision::Deliver { with_sound } = inner.gate.should_deliver(
                        suggestion,
                        &notif_cfg,
                        mode,
                        os_dnd,
                        local_minute_of_day,
                        now,
                    ) {
                        let play_azan = suggestion.kind == NotificationKind::Prayer
                            && azan_enabled
                            && with_sound;
                        alerts_to_deliver.push((suggestion.clone(), with_sound, play_azan));
                    }
                }
            }
            inner.last_sense = eval;
        }

        for (suggestion, with_sound, play_azan) in alerts_to_deliver {
            let (title, body) = match language {
                Language::Id => (suggestion.title_id.clone(), suggestion.body_id.clone()),
                Language::En => (suggestion.title_en.clone(), suggestion.body_en.clone()),
            };
            let severity = match suggestion.priority {
                NotificationPriority::Critical => NotificationSeverity::Critical,
                NotificationPriority::Important => NotificationSeverity::Warning,
                _ => NotificationSeverity::Info,
            };

            // Record to local SQLite notification history
            let client = self.db_client.clone();
            let kind = suggestion.kind;
            let prio = suggestion.priority;
            let rule_id = suggestion.rule_id.clone();
            let title_db = title.clone();
            let body_db = body.clone();
            let _ = client.submit(move |conn| {
                repo::insert_rich_notification(
                    conn,
                    now,
                    kind,
                    severity,
                    prio,
                    Some(&rule_id),
                    Some(&title_db),
                    Some(&body_db),
                    NotificationAction::Shown,
                    None,
                    now,
                )?;
                Ok(())
            });

            // Deliver native OS notification for Important/Critical events
            if suggestion.priority.rank() >= NotificationPriority::Important.rank()
                && matches!(
                    self.app.notification().permission_state(),
                    Ok(PermissionState::Granted)
                )
            {
                let _ = self
                    .app
                    .notification()
                    .builder()
                    .title(&title)
                    .body(&body)
                    .show();
            }

            // Emit live companion:alert to visible windows (for mascot bubble + optional chime)
            let event = CompanionAlertEvent {
                rule_id: suggestion.rule_id,
                kind: suggestion.kind,
                priority: suggestion.priority,
                mood: suggestion.mood,
                title,
                body,
                target_tab: suggestion.target_tab,
                with_sound,
                play_azan,
                created_at: now,
            };
            let vis = self.window_manager.visibility_map();
            if vis.get(&WindowLabel::Widget).copied().unwrap_or(false) {
                let _ = self.app.emit_to("widget", "companion:alert", &event);
            }
            if vis.get(&WindowLabel::Main).copied().unwrap_or(false) {
                let _ = self.app.emit_to("main", "companion:alert", &event);
            }
            if vis.get(&WindowLabel::Pet).copied().unwrap_or(false)
                || self.window_manager.pet_can_receive_alerts()
            {
                let _ = self.app.emit_to("pet", "companion:alert", &event);
                self.window_manager.schedule_pet_wake_now();
            }
        }
    }

    pub fn state_dto(&self) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        let notifications = self
            .db_client
            .call(|conn| repo::list_rich_notifications(conn, 25))
            .unwrap_or_default()
            .into_iter()
            .map(RichNotificationDto::from)
            .collect();

        let inner = self.lock();
        let prayer = compute_schedule(&inner.config.prayer, now);
        let (elapsed_seconds, remaining_seconds) = match inner.pomodoro.started_at {
            Some(started) if inner.pomodoro.phase != PomodoroPhase::Idle => {
                let elapsed = now.saturating_sub(started).max(0) as u64;
                let clamped = elapsed.min(inner.pomodoro.target_seconds);
                (
                    clamped,
                    inner.pomodoro.target_seconds.saturating_sub(clamped),
                )
            }
            _ => (0, u64::from(inner.config.pomodoro.work_min) * 60),
        };

        let pomodoro = PomodoroStateDto {
            phase: inner.pomodoro.phase,
            work_min: inner.config.pomodoro.work_min,
            break_min: inner.config.pomodoro.break_min,
            auto_break_reminder: inner.config.pomodoro.auto_break_reminder,
            started_at: inner.pomodoro.started_at,
            target_seconds: inner.pomodoro.target_seconds,
            elapsed_seconds,
            remaining_seconds,
            completed_cycles: inner.pomodoro.completed_cycles,
        };

        Ok(CompanionStateDto {
            config: inner.config.clone(),
            pomodoro,
            weather: inner.weather.clone(),
            weather_error: inner.weather_error.clone(),
            prayer,
            reminders: inner.reminders.clone(),
            developer: inner.developer.clone(),
            blay_sense: inner.last_sense.clone(),
            notifications,
        })
    }

    pub fn publish_update(&self) {
        let Ok(dto) = self.state_dto() else {
            return;
        };
        let vis = self.window_manager.visibility_map();
        if vis.get(&WindowLabel::Widget).copied().unwrap_or(false) {
            let _ = self.app.emit_to("widget", "companion:update", &dto);
        }
        if vis.get(&WindowLabel::Main).copied().unwrap_or(false) {
            let _ = self.app.emit_to("main", "companion:update", &dto);
        }
        if vis.get(&WindowLabel::Pet).copied().unwrap_or(false) {
            let _ = self.app.emit_to("pet", "companion:update", &dto);
        }
    }

    // -----------------------------------------------------------------------
    // Mutations & Actions
    // -----------------------------------------------------------------------

    pub fn set_activity_mode(&self, mode: ActivityMode) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        let cfg = {
            let mut inner = self.lock();
            inner.config.activity_mode = mode;
            match mode {
                ActivityMode::Fokus => {
                    if inner.pomodoro.phase == PomodoroPhase::Idle {
                        inner.pomodoro.phase = PomodoroPhase::Work;
                        inner.pomodoro.started_at = Some(now);
                        inner.pomodoro.target_seconds =
                            u64::from(inner.config.pomodoro.work_min) * 60;
                        inner.pomodoro.just_finished_at = None;
                    }
                }
                ActivityMode::Santai => {
                    // Never locks desktop or blocks apps; calmly ends active Pomodoro.
                    inner.pomodoro.phase = PomodoroPhase::Idle;
                    inner.pomodoro.started_at = None;
                    inner.pomodoro.target_seconds = u64::from(inner.config.pomodoro.work_min) * 60;
                }
            }
            inner.config.clone()
        };

        self.db_client
            .call(move |conn| repo::save_companion_config(conn, &cfg, now))
            .map_err(AppError::from_storage)?;

        match mode {
            ActivityMode::Fokus => {
                let _ = self.wellbeing.focus_start();
            }
            ActivityMode::Santai => {
                let _ = self.wellbeing.focus_stop();
            }
        }

        self.evaluate_sense_and_deliver(now, Vec::new());
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn pomodoro_start(
        &self,
        work_min: Option<u16>,
        break_min: Option<u16>,
    ) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        let cfg = {
            let mut inner = self.lock();
            if let Some(w) = work_min {
                inner.config.pomodoro.work_min = w.clamp(5, 120);
            }
            if let Some(b) = break_min {
                inner.config.pomodoro.break_min = b.clamp(1, 45);
            }
            inner.config.activity_mode = ActivityMode::Fokus;
            inner.pomodoro.phase = PomodoroPhase::Work;
            inner.pomodoro.started_at = Some(now);
            inner.pomodoro.target_seconds = u64::from(inner.config.pomodoro.work_min) * 60;
            inner.pomodoro.just_finished_at = None;
            inner.config.clone()
        };

        self.db_client
            .call(move |conn| repo::save_companion_config(conn, &cfg, now))
            .map_err(AppError::from_storage)?;
        let _ = self.wellbeing.focus_start();

        self.evaluate_sense_and_deliver(now, Vec::new());
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn pomodoro_stop(&self) -> Result<CompanionStateDto, AppError> {
        self.set_activity_mode(ActivityMode::Santai)
    }

    pub fn update_config(&self, mut next: CompanionConfig) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        next.pomodoro = next.pomodoro.clamped();
        next.notifications = next.notifications.sanitized();
        next.weather = next.weather.sanitized();
        next.prayer = next.prayer.sanitized();
        next.developer = next.developer.sanitized();

        let (weather_changed, dev_enabled_now) = {
            let mut inner = self.lock();
            let weather_changed = inner.config.weather.enabled != next.weather.enabled
                || (inner.config.weather.latitude - next.weather.latitude).abs() > 0.001
                || (inner.config.weather.longitude - next.weather.longitude).abs() > 0.001;
            let dev_enabled_now = !inner.config.developer.enabled && next.developer.enabled;
            inner.config = next.clone();
            if inner.pomodoro.phase == PomodoroPhase::Idle {
                inner.pomodoro.target_seconds = u64::from(next.pomodoro.work_min) * 60;
            }
            (weather_changed, dev_enabled_now)
        };

        self.db_client
            .call(move |conn| repo::save_companion_config(conn, &next, now))
            .map_err(AppError::from_storage)?;

        if weather_changed {
            self.maybe_refresh_weather_async(true);
        }
        if dev_enabled_now {
            self.maybe_probe_developer_async(true);
        }

        self.evaluate_sense_and_deliver(now, Vec::new());
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn maybe_refresh_weather_async(&self, force: bool) {
        let (enabled, weather_cfg, needs_fetch) = {
            let inner = self.lock();
            if !inner.config.weather.enabled {
                return;
            }
            let now = unix_now();
            let interval_secs = i64::from(inner.config.weather.refresh_interval_min) * 60;
            let stale = inner
                .weather
                .as_ref()
                .is_none_or(|w| now.saturating_sub(w.fetched_at) >= interval_secs);
            (
                inner.config.weather.enabled,
                inner.config.weather.clone(),
                force || stale,
            )
        };
        if !enabled || !needs_fetch {
            return;
        }
        if self.weather_in_flight.swap(true, Ordering::AcqRel) {
            return;
        }

        let runtime = self.clone();
        tauri::async_runtime::spawn(async move {
            let now = unix_now();
            let res = tokio::task::spawn_blocking(move || fetch_weather(&weather_cfg, now)).await;
            runtime.weather_in_flight.store(false, Ordering::Release);
            match res {
                Ok(Ok(snap)) => {
                    if let Ok(payload_json) = serde_json::to_string(&snap) {
                        let row = repo::CachedWeatherRow {
                            location_name: snap.location_name.clone(),
                            latitude: snap.latitude,
                            longitude: snap.longitude,
                            source: snap.source.clone(),
                            payload_json,
                            fetched_at: snap.fetched_at,
                        };
                        let _ = runtime
                            .db_client
                            .submit(move |conn| repo::save_weather_cache(conn, &row));
                    }
                    {
                        let mut inner = runtime.lock();
                        inner.weather = Some(snap);
                        inner.weather_error = None;
                    }
                    runtime.evaluate_sense_and_deliver(unix_now(), Vec::new());
                    runtime.publish_update();
                }
                Ok(Err(err)) => {
                    let mut inner = runtime.lock();
                    inner.weather_error = Some(err.to_string());
                    drop(inner);
                    runtime.publish_update();
                }
                Err(_) => {}
            }
        });
    }

    pub async fn refresh_weather_now(&self) -> Result<CompanionStateDto, AppError> {
        let weather_cfg = self.lock().config.weather.clone();
        let now = unix_now();
        let snap = tokio::task::spawn_blocking(move || fetch_weather(&weather_cfg, now))
            .await
            .map_err(|_| AppError::internal("Weather refresh task failed."))?
            .map_err(|err| AppError::internal(err.to_string()))?;

        if let Ok(payload_json) = serde_json::to_string(&snap) {
            let row = repo::CachedWeatherRow {
                location_name: snap.location_name.clone(),
                latitude: snap.latitude,
                longitude: snap.longitude,
                source: snap.source.clone(),
                payload_json,
                fetched_at: snap.fetched_at,
            };
            let _ = self
                .db_client
                .call(move |conn| repo::save_weather_cache(conn, &row));
        }

        {
            let mut inner = self.lock();
            inner.weather = Some(snap);
            inner.weather_error = None;
        }
        self.evaluate_sense_and_deliver(unix_now(), Vec::new());
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub async fn search_weather_locations(
        query: String,
    ) -> Result<Vec<LocationCandidate>, AppError> {
        tokio::task::spawn_blocking(move || search_locations(&query))
            .await
            .map_err(|_| AppError::internal("Location search failed."))?
            .map_err(|err| AppError::internal(err.to_string()))
    }

    pub async fn detect_weather_location(
        &self,
        consent: bool,
    ) -> Result<CompanionStateDto, AppError> {
        if !consent {
            return Err(AppError::validation(
                "Automatic location detection requires explicit user consent.",
            ));
        }
        let loc = tokio::task::spawn_blocking(move || detect_location_with_consent(true))
            .await
            .map_err(|_| AppError::internal("Location detection task failed."))?
            .map_err(|err| AppError::internal(err.to_string()))?;

        let mut cfg = self.lock().config.clone();
        cfg.weather.auto_location_consent = true;
        cfg.weather.location_name = loc.name.clone();
        cfg.weather.latitude = loc.latitude;
        cfg.weather.longitude = loc.longitude;
        cfg.prayer.location_name = loc.name;
        cfg.prayer.latitude = loc.latitude;
        cfg.prayer.longitude = loc.longitude;
        self.update_config(cfg)?;
        self.refresh_weather_now().await
    }

    pub fn upsert_reminder(
        &self,
        mut reminder: DailyReminder,
    ) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        reminder.title = reminder.title.trim().chars().take(80).collect();
        if reminder.title.is_empty() {
            return Err(AppError::validation("Reminder title is required."));
        }
        if reminder.id.trim().is_empty() {
            reminder.id = format!("custom_{now}");
        }
        if reminder.schedule_type == ReminderScheduleType::Interval {
            reminder.interval_min = Some(reminder.interval_min.unwrap_or(60).clamp(5, 720));
            reminder.time_hhmm = None;
        } else {
            let hhmm = reminder.time_hhmm.as_deref().unwrap_or("09:00");
            if parse_hhmm_minutes(hhmm).is_none() {
                return Err(AppError::validation(
                    "Invalid time format (expected HH:MM).",
                ));
            }
            reminder.time_hhmm = Some(hhmm.to_owned());
            reminder.interval_min = None;
        }
        if reminder.days_mask == 0 {
            reminder.days_mask = 127;
        }

        let rem_for_db = reminder.clone();
        self.db_client
            .call(move |conn| repo::upsert_daily_reminder(conn, &rem_for_db, now))
            .map_err(AppError::from_storage)?;

        let list = self
            .db_client
            .call(|conn| repo::list_daily_reminders(conn))
            .map_err(AppError::from_storage)?;
        self.lock().reminders = list;

        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn delete_reminder(&self, id: String) -> Result<CompanionStateDto, AppError> {
        self.db_client
            .call(move |conn| repo::delete_daily_reminder(conn, &id))
            .map_err(AppError::from_storage)?;
        let list = self
            .db_client
            .call(|conn| repo::list_daily_reminders(conn))
            .map_err(AppError::from_storage)?;
        self.lock().reminders = list;
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn snooze_reminder(&self, id: String, minutes: u16) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        let mins = i64::from(minutes.clamp(1, 240));
        let until = now.saturating_add(mins * 60);
        let id_db = id.clone();
        self.db_client
            .call(move |conn| repo::snooze_daily_reminder(conn, &id_db, until, now))
            .map_err(AppError::from_storage)?;
        let list = self
            .db_client
            .call(|conn| repo::list_daily_reminders(conn))
            .map_err(AppError::from_storage)?;
        {
            let mut inner = self.lock();
            inner.reminders = list;
            inner.gate.dismiss_key(&format!("sense_reminder_{id}"), now);
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn dismiss_sense(&self, rule_id: String) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        {
            let mut inner = self.lock();
            inner.gate.dismiss_key(&rule_id, now);
            inner
                .last_sense
                .suggestions
                .retain(|s| s.rule_id != rule_id);
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn maybe_probe_developer_async(&self, force: bool) {
        let (cfg, workspaces) = {
            let inner = self.lock();
            if !inner.config.developer.enabled {
                return;
            }
            let now = unix_now();
            if !force && now.saturating_sub(inner.last_dev_probe_ts) < DEV_REFRESH_COOLDOWN_SECS {
                return;
            }
            let vis = self.window_manager.visibility_map();
            let any_visible = vis.values().any(|&v| v);
            if !force && !any_visible {
                return;
            }
            (inner.config.developer.clone(), inner.workspaces.clone())
        };

        if self.dev_in_flight.swap(true, Ordering::AcqRel) {
            return;
        }
        let runtime = self.clone();
        tauri::async_runtime::spawn(async move {
            let now = unix_now();
            let snap = tokio::task::spawn_blocking(move || {
                probe_developer_snapshot(&cfg, &workspaces, now)
            })
            .await;
            runtime.dev_in_flight.store(false, Ordering::Release);
            if let Ok(snap) = snap {
                {
                    let mut inner = runtime.lock();
                    inner.developer = snap;
                    inner.last_dev_probe_ts = now;
                }
                runtime.evaluate_sense_and_deliver(unix_now(), Vec::new());
                runtime.publish_update();
            }
        });
    }

    pub async fn refresh_developer_now(&self) -> Result<CompanionStateDto, AppError> {
        let (cfg, workspaces) = {
            let inner = self.lock();
            (inner.config.developer.clone(), inner.workspaces.clone())
        };
        let now = unix_now();
        let snap =
            tokio::task::spawn_blocking(move || probe_developer_snapshot(&cfg, &workspaces, now))
                .await
                .map_err(|_| AppError::internal("Developer probe failed."))?;

        {
            let mut inner = self.lock();
            inner.developer = snap;
            inner.last_dev_probe_ts = now;
        }
        self.evaluate_sense_and_deliver(unix_now(), Vec::new());
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub async fn stop_container(
        &self,
        container_id: String,
        confirmed: bool,
    ) -> Result<CompanionStateDto, AppError> {
        if !confirmed {
            return Err(AppError::validation(
                "Explicit confirmation is required before stopping a Docker container.",
            ));
        }
        tokio::task::spawn_blocking(move || stop_docker_container(&container_id, confirmed))
            .await
            .map_err(|_| AppError::internal("Container stop task failed."))?
            .map_err(AppError::validation)?;
        self.refresh_developer_now().await
    }

    pub fn upsert_workspace(
        &self,
        mut ws: DeveloperWorkspace,
    ) -> Result<CompanionStateDto, AppError> {
        let now = unix_now();
        ws.name = ws.name.trim().chars().take(60).collect();
        ws.path = ws.path.trim().chars().take(260).collect();
        if ws.name.is_empty() || ws.path.is_empty() {
            return Err(AppError::validation(
                "Workspace name and path are required.",
            ));
        }
        if ws.id.trim().is_empty() {
            ws.id = format!("ws_{now}");
        }
        let ws_db = ws.clone();
        self.db_client
            .call(move |conn| repo::upsert_developer_workspace(conn, &ws_db, now))
            .map_err(AppError::from_storage)?;
        let list = self
            .db_client
            .call(|conn| repo::list_developer_workspaces(conn))
            .map_err(AppError::from_storage)?;
        self.lock().workspaces = list;
        self.maybe_probe_developer_async(true);
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn delete_workspace(&self, id: String) -> Result<CompanionStateDto, AppError> {
        self.db_client
            .call(move |conn| repo::delete_developer_workspace(conn, &id))
            .map_err(AppError::from_storage)?;
        let list = self
            .db_client
            .call(|conn| repo::list_developer_workspaces(conn))
            .map_err(AppError::from_storage)?;
        self.lock().workspaces = list;
        self.maybe_probe_developer_async(true);
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    pub fn list_notifications(
        &self,
        limit: Option<u32>,
    ) -> Result<Vec<RichNotificationDto>, AppError> {
        let count = limit.unwrap_or(30).clamp(1, 100);
        let rows = self
            .db_client
            .call(move |conn| repo::list_rich_notifications(conn, count))
            .map_err(AppError::from_storage)?;
        Ok(rows.into_iter().map(RichNotificationDto::from).collect())
    }
}

fn prayer_display_name(prayer_id: &str, kind: &str) -> String {
    if kind == "sahur" {
        return "Imsak / Sahur".to_owned();
    }
    if kind == "iftar" {
        return "Berbuka (Magrib)".to_owned();
    }
    match prayer_id {
        "fajr" => "Subuh".to_owned(),
        "dhuhr" => "Zuhur".to_owned(),
        "asr" => "Asar".to_owned(),
        "maghrib" => "Magrib".to_owned(),
        "isha" => "Isya".to_owned(),
        "imsak" => "Imsak".to_owned(),
        other => other.to_owned(),
    }
}
