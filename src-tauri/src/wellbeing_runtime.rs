//! Wellbeing runtime: owns the single `WellbeingEngine`, drives it every 5 s
//! with native OS monitors, persists segment snapshots and sessions through
//! the single DB writer, and publishes `wellbeing:update` / `app:toast`.
//!
//! Only one task drives the engine. Commands mutate reminder/focus/Relax state
//! under the same mutex so ticks and IPC never race (ADR-0008, ADR-0010).

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use blay_core::model::capability::Capability;
use blay_core::model::sensor::SensorValue;
use blay_core::model::settings::AppSettings;
use blay_core::model::wellbeing::{
    BreakSource, BreakStatus, FocusStatus, NotificationAction, NotificationKind,
    NotificationSeverity, WellbeingConfig, WellbeingState,
};
use blay_core::ports::{SessionEvent, WellbeingMonitors};
use blay_core::time::{local_day_bounds, unix_now};
use blay_storage::repo::wellbeing as repo;
use blay_storage::DbClient;
use blay_wellbeing::{
    BreakScheduleSnapshot, EngineSignal, Observation, SegmentUpdate, StepInput, WellbeingEngine,
    DEFAULT_TICK_MS,
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::{NotificationExt, PermissionState};
use tokio_util::sync::CancellationToken;

use crate::ipc::dto::{
    BreakScheduleDto, BreakStartedDto, DailyStatisticsDto, FocusSessionDto, HourlyActivityDto,
    NotificationRecordDto, RelaxFinishInput, RelaxFinishReason, RelaxSessionDto, RelaxStartInput,
    ToastDto, WellbeingStateDto,
};
use crate::ipc::error::AppError;
use crate::window_manager::{WindowLabel, WindowManager};

const DND_CACHE_TTL: Duration = Duration::from_secs(30);
const RELAX_WINDOW_GRACE: Duration = Duration::from_secs(2);
const RELAX_PLANNED_MIN_SECS: u64 = 60;
const RELAX_PLANNED_MAX_SECS: u64 = 3_600;
const NOTIFICATION_HISTORY_LIMIT: u32 = 12;
const WEEK_DAYS: usize = 7;

#[derive(Debug, Clone, Copy)]
struct FocusState {
    id: i64,
    started_at: i64,
    active_ms: u64,
}

#[derive(Debug, Clone, Copy)]
struct RelaxState {
    session_id: i64,
    started_at: i64,
    planned_secs: u64,
    source: BreakSource,
    started_mono_ms: u64,
    paused_at_mono_ms: Option<u64>,
    paused_ms: u64,
    opened_at: Instant,
}

struct RuntimeInner {
    engine: WellbeingEngine,
    config: WellbeingConfig,
    notifications_enabled: bool,
    suspended: bool,
    last_dnd: Option<(Instant, Option<bool>)>,
    focus: Option<FocusState>,
    relax: Option<RelaxState>,
    /// Wall timestamp of the pending break reminder, if any.
    reminder: Option<i64>,
}

enum Effect {
    ReminderFired {
        wall_secs: i64,
    },
    RelaxFinished {
        session_id: i64,
        ended_at: i64,
        actual_seconds: u64,
        status: BreakStatus,
    },
}

struct PersistBatch {
    updates: Vec<SegmentUpdate>,
}

/// Cloneable handle managed by Tauri. All mutable state lives behind one mutex.
#[derive(Clone)]
pub struct WellbeingRuntime {
    app: AppHandle,
    db_client: DbClient,
    window_manager: WindowManager,
    monitors: WellbeingMonitors,
    capabilities: Arc<Vec<Capability>>,
    origin: Instant,
    inner: Arc<Mutex<RuntimeInner>>,
}

impl WellbeingRuntime {
    /// Creates the runtime, reconciles incomplete sessions left by a crash,
    /// probes capabilities, and runs the first tick synchronously so bootstrap
    /// already has a real state.
    pub fn new(
        app: AppHandle,
        db_client: DbClient,
        window_manager: WindowManager,
        settings: &AppSettings,
        monitors: WellbeingMonitors,
    ) -> Self {
        let capabilities = blay_platform::wellbeing_capabilities(&monitors);
        let now = unix_now();
        match db_client.call(move |conn| repo::reconcile_incomplete_sessions(conn, now)) {
            Ok((breaks, focus)) if breaks > 0 || focus > 0 => {
                tracing::info!(
                    breaks,
                    focus,
                    "reconciled incomplete wellbeing sessions from previous run"
                );
            }
            Ok(_) => {}
            Err(error) => tracing::warn!(error = %error, "wellbeing reconciliation failed"),
        }
        let runtime = Self {
            app,
            db_client,
            window_manager,
            monitors,
            capabilities: Arc::new(capabilities),
            origin: Instant::now(),
            inner: Arc::new(Mutex::new(RuntimeInner {
                engine: WellbeingEngine::new(settings.wellbeing.clone()),
                config: settings.wellbeing.clone(),
                notifications_enabled: settings.notifications_enabled,
                suspended: false,
                last_dnd: None,
                focus: None,
                relax: None,
                reminder: None,
            })),
        };
        runtime.tick_once();
        runtime
    }

    /// Starts the 5-second engine tick loop. Preferences are refreshed by
    /// `apply_settings` from the shared settings pipeline.
    pub fn spawn(self, cancel: CancellationToken) {
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(DEFAULT_TICK_MS));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            // The first immediate tick is already done by `new`; wait for the
            // next interval boundary.
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return,
                _ = interval.tick() => {}
            }
            loop {
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => break,
                    _ = interval.tick() => {
                        self.tick_once();
                    }
                }
            }
        });
    }

    pub fn capabilities(&self) -> Vec<Capability> {
        (*self.capabilities).clone()
    }

    /// Cached OS Do Not Disturb reading from the latest wellbeing tick.
    pub fn is_dnd_active(&self) -> Option<bool> {
        self.lock().last_dnd.and_then(|(_, value)| value)
    }

    /// Resets in-memory session state after an external storage change such as
    /// `delete_all_history` or `restore_backup`, optionally reconciling any
    /// in-progress rows present in a restored backup, then refreshes the tray
    /// and all visible windows.
    pub fn reset_after_storage_change(&self, reconcile_incomplete: bool) {
        {
            let mut inner = self.lock();
            inner.focus = None;
            inner.relax = None;
            inner.reminder = None;
            inner.engine.dismiss_reminder();
        }
        if reconcile_incomplete {
            let now = unix_now();
            let client = self.db_client.clone();
            if let Err(error) =
                client.call(move |conn| repo::reconcile_incomplete_sessions(conn, now))
            {
                tracing::warn!(error = %error, "reconciling restored wellbeing sessions failed");
            }
        }
        self.publish_update();
    }

    /// Lightweight break-schedule snapshot for health evaluation. Never
    /// performs database IO, so the health tick can call it on its own cadence.
    pub fn break_schedule(&self) -> BreakScheduleSnapshot {
        self.lock().engine.break_schedule()
    }

    fn lock(&self) -> MutexGuard<'_, RuntimeInner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn mono_ms(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Applies validated settings to the engine without restarting the task.
    pub fn apply_settings(&self, settings: &AppSettings) {
        let mut inner = self.lock();
        inner.engine.set_config(settings.wellbeing.clone());
        inner.config = settings.wellbeing.clone();
        inner.notifications_enabled = settings.notifications_enabled;
    }

    /// Runs one tick of the wellbeing engine and persists its effects.
    pub fn tick_once(&self) {
        let mut effects: Vec<Effect> = Vec::new();
        let batch;
        {
            let mut inner = self.lock();
            for event in self.monitors.session.drain_events() {
                match event {
                    SessionEvent::Suspended => inner.suspended = true,
                    SessionEvent::Resumed => inner.suspended = false,
                    SessionEvent::Locked | SessionEvent::Unlocked => {}
                }
            }

            let tracking_enabled = inner.config.tracking_enabled;
            let now_instant = Instant::now();
            let (locked, idle_seconds, dnd_active) = sample_monitors(
                &self.monitors,
                tracking_enabled,
                &mut inner.last_dnd,
                now_instant,
            );

            let wall_secs = unix_now();
            let mono_ms = self.mono_ms();
            let observation = Observation {
                tracking_enabled,
                locked,
                idle_seconds,
                suspended: inner.suspended,
            };
            let notifications_enabled =
                inner.notifications_enabled && inner.config.break_notifications_enabled;
            let outcome = inner.engine.step(StepInput {
                mono_ms,
                wall_secs,
                observation,
                dnd_active,
                notifications_enabled,
                tick_ms: DEFAULT_TICK_MS,
            });
            let state = outcome.state;

            if let Some(focus) = inner.focus.as_mut() {
                if outcome.active_delta_ms > 0 {
                    focus.active_ms = focus
                        .active_ms
                        .saturating_add(u64::try_from(outcome.active_delta_ms).unwrap_or(u64::MAX));
                } else if outcome.active_delta_ms < 0 {
                    focus.active_ms = focus
                        .active_ms
                        .saturating_sub(outcome.active_delta_ms.unsigned_abs());
                }
            }

            let suspend_paused = state == WellbeingState::Asleep || inner.suspended;
            if let Some(relax) = inner.relax.as_mut() {
                if suspend_paused {
                    if relax.paused_at_mono_ms.is_none() {
                        relax.paused_at_mono_ms = Some(mono_ms);
                    }
                } else if let Some(paused_at) = relax.paused_at_mono_ms.take() {
                    relax.paused_ms = relax
                        .paused_ms
                        .saturating_add(mono_ms.saturating_sub(paused_at));
                }
            }

            for signal in outcome.signals {
                match signal {
                    EngineSignal::ReminderDue { wall_secs } => {
                        inner.reminder = Some(wall_secs);
                        effects.push(Effect::ReminderFired { wall_secs });
                    }
                    EngineSignal::GapDetected { gap_ms } => {
                        // Treat the uncredited gap as paused time for an open
                        // Relax session so its countdown and persisted actual
                        // duration exclude suspend/clock jumps as well.
                        if let Some(relax) = inner.relax.as_mut() {
                            relax.paused_ms = relax.paused_ms.saturating_add(gap_ms);
                        }
                        tracing::info!(gap_ms, "wellbeing gap detected and left uncredited");
                    }
                }
            }
            batch = PersistBatch {
                updates: outcome.updates,
            };

            // A destroyed/closed Relax window ends its linked break session.
            let relax_window_visible = self
                .window_manager
                .visibility_map()
                .get(&WindowLabel::Relax)
                .copied()
                .unwrap_or(false);
            let relax_closed = match inner.relax {
                Some(relax) => {
                    !relax_window_visible
                        && now_instant.duration_since(relax.opened_at) >= RELAX_WINDOW_GRACE
                }
                None => false,
            };
            if relax_closed {
                if let Some(relax) = inner.relax.take() {
                    let actual_ms = relax_actual_ms(&relax, mono_ms);
                    let actual_seconds = actual_ms / 1_000;
                    let status = relax_status(
                        actual_seconds,
                        relax.planned_secs,
                        RelaxFinishReason::Exited,
                    );
                    inner.engine.break_finished();
                    effects.push(Effect::RelaxFinished {
                        session_id: relax.session_id,
                        ended_at: wall_secs,
                        actual_seconds,
                        status,
                    });
                }
            }
        }

        if !batch.updates.is_empty() {
            let client = self.db_client.clone();
            let now = unix_now();
            let updates = batch.updates;
            if let Err(error) = client.call(move |conn| {
                for update in &updates {
                    repo::apply_activity_segment(
                        conn,
                        update.segment_started_at,
                        &update.pieces,
                        now,
                    )?;
                }
                Ok(())
            }) {
                tracing::error!(error = %error, "activity segment persistence failed");
            }
        }

        for effect in effects {
            match effect {
                Effect::ReminderFired { wall_secs } => self.on_reminder_fired(wall_secs),
                Effect::RelaxFinished {
                    session_id,
                    ended_at,
                    actual_seconds,
                    status,
                } => {
                    let client = self.db_client.clone();
                    let now = unix_now();
                    if let Err(error) = client.call(move |conn| {
                        repo::finish_break_session(
                            conn,
                            session_id,
                            ended_at,
                            actual_seconds,
                            status,
                            now,
                        )?;
                        Ok(())
                    }) {
                        tracing::warn!(error = %error, "closing Relax break session failed");
                    }
                }
            }
        }

        self.publish_update();
    }

    fn on_reminder_fired(&self, wall_secs: i64) {
        let language = self
            .app
            .try_state::<crate::app_state::AppState>()
            .map(|state| state.settings().language)
            .unwrap_or(blay_core::model::settings::Language::Id);
        let (title, native_body, toast_body) = match language {
            blay_core::model::settings::Language::Id => (
                "Kelamaan melototin layar nih",
                "Mata kamu bukan layar OLED yang tahan burn-in. Istirahat bentar yuk?",
                "Udah lumayan lama mantengin layar. Rehat bentar atau tunda beberapa menit?",
            ),
            blay_core::model::settings::Language::En => (
                "Screen-staring streak detected",
                "Your eyes aren't OLED panels—they actually get tired. Take five?",
                "You've been locked onto the screen for a while. Take a breather or snooze for a bit?",
            ),
        };

        let mut delivered = false;
        if matches!(
            self.app.notification().permission_state(),
            Ok(PermissionState::Granted)
        ) {
            match self
                .app
                .notification()
                .builder()
                .title(title)
                .body(native_body)
                .show()
            {
                Ok(()) => delivered = true,
                Err(error) => {
                    tracing::warn!(error = %error, "break reminder notification failed")
                }
            }
        } else {
            tracing::debug!("native break notification skipped: permission not granted");
        }

        let toast = ToastDto {
            id: format!("break-reminder-{wall_secs}"),
            kind: "break_reminder".to_owned(),
            title: title.to_owned(),
            body: toast_body.to_owned(),
            created_at: wall_secs,
        };
        if self.main_visible() {
            match self.app.emit_to("main", "app:toast", &toast) {
                Ok(()) => delivered = true,
                Err(error) => tracing::debug!(error = %error, "app:toast emit failed"),
            }
        }
        self.window_manager.schedule_pet_wake_now();

        if delivered {
            let client = self.db_client.clone();
            if let Err(error) = client.call(move |conn| {
                repo::insert_notification_history(
                    conn,
                    wall_secs,
                    NotificationKind::Break,
                    NotificationSeverity::Info,
                    NotificationAction::Shown,
                    None,
                    wall_secs,
                )?;
                Ok(())
            }) {
                tracing::warn!(error = %error, "could not record break reminder history");
            }
        } else {
            tracing::warn!("break reminder was neither delivered natively nor shown as a toast");
        }
    }

    fn main_visible(&self) -> bool {
        self.window_manager
            .visibility_map()
            .get(&WindowLabel::Main)
            .copied()
            .unwrap_or(false)
    }

    fn widget_visible(&self) -> bool {
        self.window_manager
            .visibility_map()
            .get(&WindowLabel::Widget)
            .copied()
            .unwrap_or(false)
    }

    fn relax_visible(&self) -> bool {
        self.window_manager
            .visibility_map()
            .get(&WindowLabel::Relax)
            .copied()
            .unwrap_or(false)
    }

    fn pet_visible(&self) -> bool {
        self.window_manager
            .visibility_map()
            .get(&WindowLabel::Pet)
            .copied()
            .unwrap_or(false)
    }

    /// Emits the current state to visible wellbeing windows (including the
    /// floating widget so it shows live screen time, AC-WIDGET-01/09) and
    /// refreshes the tray screen-time label.
    pub fn publish_update(&self) {
        let Ok(dto) = self.state_dto() else {
            return;
        };
        if let Some(tray) = self.app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_screen_time(dto.today.active_seconds);
        }
        if self.main_visible() {
            if let Err(error) = self.app.emit_to("main", "wellbeing:update", &dto) {
                tracing::debug!(error = %error, "wellbeing:update emit to main failed");
            }
        }
        if self.widget_visible() {
            if let Err(error) = self.app.emit_to("widget", "wellbeing:update", &dto) {
                tracing::debug!(error = %error, "wellbeing:update emit to widget failed");
            }
        }
        if self.relax_visible() {
            if let Err(error) = self.app.emit_to("relax", "wellbeing:update", &dto) {
                tracing::debug!(error = %error, "wellbeing:update emit to relax failed");
            }
        }
        if self.pet_visible()
            || (dto.break_schedule.reminder_pending && self.window_manager.pet_can_receive_alerts())
        {
            if let Err(error) = self.app.emit_to("pet", "wellbeing:update", &dto) {
                tracing::debug!(error = %error, "wellbeing:update emit to pet failed");
            }
        }
    }

    /// Builds the complete wellbeing DTO from engine state plus local SQLite.
    pub fn state_dto(&self) -> Result<WellbeingStateDto, AppError> {
        let now = unix_now();
        let (today_key, today_start, _) = local_day_bounds(now);
        let mut week_keys = vec![today_key.clone()];
        let mut cursor = today_start.saturating_sub(1);
        for _ in 1..WEEK_DAYS {
            let (key, start, _) = local_day_bounds(cursor);
            if week_keys.contains(&key) {
                break;
            }
            week_keys.push(key);
            cursor = start.saturating_sub(1);
        }
        week_keys.reverse();
        let from_key = week_keys
            .first()
            .cloned()
            .unwrap_or_else(|| today_key.clone());
        let to_key = today_key.clone();
        let today_key_query = today_key.clone();
        let client = self.db_client.clone();
        let (today_row, hourly, daily_rows, notifications) = client
            .call(move |conn| {
                let today = repo::get_daily_statistics(conn, &today_key_query)?;
                let hourly = repo::hourly_activity(conn, &today_key_query)?;
                let daily = repo::list_daily_statistics(conn, &from_key, &to_key)?;
                let notifications =
                    repo::list_notification_history(conn, NOTIFICATION_HISTORY_LIMIT)?;
                Ok((today, hourly, daily, notifications))
            })
            .map_err(AppError::from_storage)?;

        let weekly = week_keys
            .iter()
            .map(|key| {
                daily_rows
                    .iter()
                    .find(|row| &row.day_key == key)
                    .map(DailyStatisticsDto::from)
                    .unwrap_or_else(|| DailyStatisticsDto::zero(key))
            })
            .collect();
        let today = today_row
            .as_ref()
            .map(DailyStatisticsDto::from)
            .unwrap_or_else(|| DailyStatisticsDto::zero(&today_key));

        let inner = self.lock();
        let dnd_active = inner.last_dnd.and_then(|(_, value)| value);
        let state = inner.engine.state();
        let schedule = inner.engine.break_schedule();
        let daily_target_secs = inner.config.daily_target_secs;
        let tracking_enabled = inner.config.tracking_enabled;
        let focus = match inner.focus {
            Some(focus) => FocusSessionDto {
                active: true,
                started_at: Some(focus.started_at),
                active_seconds: focus.active_ms / 1_000,
            },
            None => FocusSessionDto {
                active: false,
                started_at: None,
                active_seconds: 0,
            },
        };
        let relax = match inner.relax {
            Some(relax) => RelaxSessionDto {
                active: true,
                session_id: Some(relax.session_id),
                started_at: Some(relax.started_at),
                planned_seconds: relax.planned_secs,
                source: Some(relax.source),
            },
            None => RelaxSessionDto {
                active: false,
                session_id: None,
                started_at: None,
                planned_seconds: inner.config.break_duration_secs,
                source: None,
            },
        };

        Ok(WellbeingStateDto {
            state,
            tracking_enabled,
            daily_target_secs,
            today,
            hourly: hourly.iter().map(HourlyActivityDto::from).collect(),
            weekly,
            break_schedule: BreakScheduleDto::from(schedule),
            focus,
            relax,
            notifications: notifications
                .iter()
                .map(NotificationRecordDto::from)
                .collect(),
            dnd_active,
        })
    }

    /// Starts a break from the reminder or manually: creates the break
    /// session, resets the break scheduler, and opens the Relax window.
    pub fn start_break(&self) -> Result<BreakStartedDto, AppError> {
        let started = {
            let mut inner = self.lock();
            if let Some(relax) = inner.relax {
                // Already in a Relax session; surface it.
                return Ok(BreakStartedDto {
                    session_id: relax.session_id,
                    started_at: relax.started_at,
                    planned_seconds: relax.planned_secs,
                    source: relax.source,
                });
            }
            let source = if inner.engine.break_schedule().reminder_pending {
                BreakSource::Reminder
            } else {
                BreakSource::Manual
            };
            let planned_seconds = inner.config.break_duration_secs;
            let started_at = unix_now();
            let client = self.db_client.clone();
            let session_id = client
                .call(move |conn| {
                    repo::start_break_session(conn, started_at, planned_seconds, source, started_at)
                })
                .map_err(AppError::from_storage)?;
            if source == BreakSource::Reminder {
                let client = self.db_client.clone();
                if let Err(error) = client.call(move |conn| {
                    repo::insert_notification_history(
                        conn,
                        started_at,
                        NotificationKind::Break,
                        NotificationSeverity::Info,
                        NotificationAction::OpenedRelax,
                        None,
                        started_at,
                    )?;
                    Ok(())
                }) {
                    tracing::warn!(error = %error, "could not record opened_relax history");
                }
            }
            inner.engine.break_started();
            inner.reminder = None;
            inner.relax = Some(RelaxState {
                session_id,
                started_at,
                planned_secs: planned_seconds,
                source,
                started_mono_ms: self.mono_ms(),
                paused_at_mono_ms: None,
                paused_ms: 0,
                opened_at: Instant::now(),
            });
            BreakStartedDto {
                session_id,
                started_at,
                planned_seconds,
                source,
            }
        };

        if let Err(error) = self.window_manager.open_relax() {
            let mut inner = self.lock();
            if let Some(relax) = inner.relax.take() {
                let now = unix_now();
                let client = self.db_client.clone();
                let _ = client.call(move |conn| {
                    repo::finish_break_session(
                        conn,
                        relax.session_id,
                        now,
                        0,
                        BreakStatus::Skipped,
                        now,
                    )?;
                    Ok(())
                });
                inner.engine.break_finished();
            }
            drop(inner);
            self.publish_update();
            return Err(error);
        }
        self.publish_update();
        Ok(started)
    }

    /// Snoozes the pending reminder for the configured snooze duration.
    pub fn snooze(&self) -> Result<WellbeingStateDto, AppError> {
        let (now, snooze_until, was_pending) = {
            let mut inner = self.lock();
            let now = unix_now();
            let was_pending = inner.engine.break_schedule().reminder_pending;
            let snooze_until =
                now.saturating_add(i64::try_from(inner.config.snooze_secs).unwrap_or(i64::MAX));
            inner.engine.snooze_reminder(now);
            inner.reminder = None;
            (now, snooze_until, was_pending)
        };
        if was_pending {
            let client = self.db_client.clone();
            if let Err(error) = client.call(move |conn| {
                repo::insert_notification_history(
                    conn,
                    now,
                    NotificationKind::Break,
                    NotificationSeverity::Info,
                    NotificationAction::Snoozed,
                    Some(snooze_until),
                    now,
                )?;
                Ok(())
            }) {
                tracing::warn!(error = %error, "could not record snooze history");
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Dismisses the pending reminder and resets active accumulation.
    pub fn dismiss(&self) -> Result<WellbeingStateDto, AppError> {
        let (now, was_pending) = {
            let mut inner = self.lock();
            let now = unix_now();
            let was_pending = inner.engine.break_schedule().reminder_pending;
            inner.engine.dismiss_reminder();
            inner.reminder = None;
            (now, was_pending)
        };
        if was_pending {
            let client = self.db_client.clone();
            if let Err(error) = client.call(move |conn| {
                repo::insert_notification_history(
                    conn,
                    now,
                    NotificationKind::Break,
                    NotificationSeverity::Info,
                    NotificationAction::Dismissed,
                    None,
                    now,
                )?;
                Ok(())
            }) {
                tracing::warn!(error = %error, "could not record dismissal history");
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Starts a focus session (idempotent while one is active).
    pub fn focus_start(&self) -> Result<WellbeingStateDto, AppError> {
        {
            let mut inner = self.lock();
            if inner.focus.is_none() {
                let started_at = unix_now();
                let client = self.db_client.clone();
                let id = client
                    .call(move |conn| repo::start_focus_session(conn, started_at, started_at))
                    .map_err(AppError::from_storage)?;
                inner.focus = Some(FocusState {
                    id,
                    started_at,
                    active_ms: 0,
                });
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Stops the active focus session, persisting its Active-only duration.
    pub fn focus_stop(&self) -> Result<WellbeingStateDto, AppError> {
        let finished = {
            let mut inner = self.lock();
            inner.focus.take()
        };
        if let Some(focus) = finished {
            let now = unix_now();
            let active_seconds = focus.active_ms / 1_000;
            let client = self.db_client.clone();
            if let Err(error) = client.call(move |conn| {
                repo::finish_focus_session(
                    conn,
                    focus.id,
                    now,
                    active_seconds,
                    FocusStatus::Completed,
                    now,
                )?;
                Ok(())
            }) {
                tracing::warn!(error = %error, "finishing focus session failed");
                return Err(AppError::from_storage(error));
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Starts (or returns) a Relax session linked to a break session.
    pub fn relax_start(&self, input: RelaxStartInput) -> Result<WellbeingStateDto, AppError> {
        if let Some(planned) = input.planned_seconds {
            if !(RELAX_PLANNED_MIN_SECS..=RELAX_PLANNED_MAX_SECS).contains(&planned) {
                return Err(AppError::validation(
                    "Relax duration must be between 60 and 3600 seconds.",
                ));
            }
        }
        {
            let mut inner = self.lock();
            if inner.relax.is_none() {
                let planned_secs = input
                    .planned_seconds
                    .unwrap_or(inner.config.break_duration_secs);
                let started_at = unix_now();
                let client = self.db_client.clone();
                let session_id = client
                    .call(move |conn| {
                        repo::start_break_session(
                            conn,
                            started_at,
                            planned_secs,
                            input.source,
                            started_at,
                        )
                    })
                    .map_err(AppError::from_storage)?;
                if input.source == BreakSource::Reminder {
                    let client = self.db_client.clone();
                    if let Err(error) = client.call(move |conn| {
                        repo::insert_notification_history(
                            conn,
                            started_at,
                            NotificationKind::Break,
                            NotificationSeverity::Info,
                            NotificationAction::OpenedRelax,
                            None,
                            started_at,
                        )?;
                        Ok(())
                    }) {
                        tracing::warn!(error = %error, "could not record opened_relax history");
                    }
                }
                inner.engine.break_started();
                inner.reminder = None;
                inner.relax = Some(RelaxState {
                    session_id,
                    started_at,
                    planned_secs,
                    source: input.source,
                    started_mono_ms: self.mono_ms(),
                    paused_at_mono_ms: None,
                    paused_ms: 0,
                    opened_at: Instant::now(),
                });
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Finishes the linked break session when Relax exits or its timer ends.
    pub fn relax_finish(&self, input: RelaxFinishInput) -> Result<WellbeingStateDto, AppError> {
        let finished = {
            let mut inner = self.lock();
            let mono_ms = self.mono_ms();
            if let Some(relax) = inner.relax.take() {
                let actual_ms = relax_actual_ms(&relax, mono_ms);
                let actual_seconds = actual_ms / 1_000;
                let status = relax_status(actual_seconds, relax.planned_secs, input.reason);
                inner.engine.break_finished();
                Some((relax.session_id, actual_seconds, status))
            } else {
                None
            }
        };
        if let Some((session_id, actual_seconds, status)) = finished {
            let now = unix_now();
            let client = self.db_client.clone();
            if let Err(error) = client.call(move |conn| {
                repo::finish_break_session(conn, session_id, now, actual_seconds, status, now)?;
                Ok(())
            }) {
                tracing::warn!(error = %error, "finishing Relax break session failed");
            }
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Deletes all wellbeing history and resets in-memory session tracking.
    pub fn delete_history(&self) -> Result<WellbeingStateDto, AppError> {
        {
            let mut inner = self.lock();
            inner.focus = None;
            inner.relax = None;
            inner.engine.dismiss_reminder();
            inner.reminder = None;
            let now = unix_now();
            let client = self.db_client.clone();
            client
                .call(move |conn| repo::delete_wellbeing_history(conn, now))
                .map_err(AppError::from_storage)?;
        }
        let dto = self.state_dto()?;
        self.publish_update();
        Ok(dto)
    }

    /// Flushes the open segment, ends in-progress sessions, and reconciles any
    /// leftover rows during orderly shutdown before the DB writer closes.
    pub fn shutdown(&self) {
        let mono_ms = self.mono_ms();
        let now = unix_now();
        let updates: Vec<SegmentUpdate>;
        let mut focus_to_finish: Option<(FocusState, u64)> = None;
        let mut relax_to_finish: Option<(i64, u64, BreakStatus)> = None;
        {
            let mut inner = self.lock();
            if let Some(focus) = inner.focus.take() {
                focus_to_finish = Some((focus, focus.active_ms / 1_000));
            }
            if let Some(relax) = inner.relax.take() {
                let actual_seconds = relax_actual_ms(&relax, mono_ms) / 1_000;
                let status = relax_status(
                    actual_seconds,
                    relax.planned_secs,
                    RelaxFinishReason::Exited,
                );
                relax_to_finish = Some((relax.session_id, actual_seconds, status));
            }
            let observation = Observation {
                tracking_enabled: false,
                locked: None,
                idle_seconds: None,
                suspended: false,
            };
            let outcome = inner.engine.step(StepInput {
                mono_ms,
                wall_secs: now,
                observation,
                dnd_active: None,
                notifications_enabled: false,
                tick_ms: DEFAULT_TICK_MS,
            });
            updates = outcome.updates;
        }
        let client = self.db_client.clone();
        let result = client.call(move |conn| {
            for update in &updates {
                repo::apply_activity_segment(conn, update.segment_started_at, &update.pieces, now)?;
            }
            if let Some((focus, active_seconds)) = focus_to_finish {
                repo::finish_focus_session(
                    conn,
                    focus.id,
                    now,
                    active_seconds,
                    FocusStatus::Interrupted,
                    now,
                )?;
            }
            if let Some((session_id, actual_seconds, status)) = relax_to_finish {
                repo::finish_break_session(conn, session_id, now, actual_seconds, status, now)?;
            }
            repo::reconcile_incomplete_sessions(conn, now)?;
            Ok(())
        });
        if let Err(error) = result {
            tracing::warn!(error = %error, "wellbeing shutdown flush failed");
        }
    }
}

/// Reads the OS monitors for one tick. When `tracking_enabled` is false,
/// neither `IdleMonitor::idle_seconds` nor `DndMonitor::dnd_active` is called
/// (ADR-0008 point 9, AC-WELL-09).
fn sample_monitors(
    monitors: &WellbeingMonitors,
    tracking_enabled: bool,
    last_dnd: &mut Option<(Instant, Option<bool>)>,
    now_instant: Instant,
) -> (Option<bool>, Option<u64>, Option<bool>) {
    let locked = match monitors.session.locked() {
        SensorValue::Available(value) => Some(value),
        SensorValue::Unavailable(_) => None,
    };
    if !tracking_enabled {
        return (locked, None, None);
    }
    let idle_seconds = match monitors.idle.idle_seconds() {
        SensorValue::Available(seconds) => Some(seconds),
        SensorValue::Unavailable(_) => None,
    };
    let refresh = last_dnd.is_none_or(|(at, _)| now_instant.duration_since(at) >= DND_CACHE_TTL);
    let dnd_active = if refresh {
        let value = match monitors.dnd.dnd_active() {
            SensorValue::Available(active) => Some(active),
            SensorValue::Unavailable(_) => None,
        };
        *last_dnd = Some((now_instant, value));
        value
    } else {
        last_dnd.and_then(|(_, value)| value)
    };
    (locked, idle_seconds, dnd_active)
}

fn relax_actual_ms(relax: &RelaxState, mono_ms: u64) -> u64 {
    let elapsed = mono_ms.saturating_sub(relax.started_mono_ms);
    let paused = relax.paused_ms.saturating_add(
        relax
            .paused_at_mono_ms
            .map(|at| mono_ms.saturating_sub(at))
            .unwrap_or(0),
    );
    elapsed.saturating_sub(paused)
}

fn relax_status(
    actual_seconds: u64,
    planned_seconds: u64,
    reason: RelaxFinishReason,
) -> BreakStatus {
    if reason == RelaxFinishReason::TimerFinished
        || actual_seconds.saturating_mul(10) >= planned_seconds.max(1).saturating_mul(9)
    {
        BreakStatus::Completed
    } else if actual_seconds == 0 {
        BreakStatus::Skipped
    } else {
        BreakStatus::Interrupted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relax_state(planned: u64) -> RelaxState {
        RelaxState {
            session_id: 1,
            started_at: 0,
            planned_secs: planned,
            source: BreakSource::Manual,
            started_mono_ms: 1_000,
            paused_at_mono_ms: None,
            paused_ms: 0,
            opened_at: Instant::now(),
        }
    }

    #[test]
    fn relax_actual_time_excludes_suspended_span() {
        let mut relax = relax_state(300);
        assert_eq!(relax_actual_ms(&relax, 21_000), 20_000);
        relax.paused_at_mono_ms = Some(21_000);
        // 60 s later while paused, elapsed stays at 20 s.
        assert_eq!(relax_actual_ms(&relax, 81_000), 20_000);
        relax.paused_at_mono_ms = None;
        relax.paused_ms = 60_000;
        assert_eq!(relax_actual_ms(&relax, 101_000), 40_000);
        // Re-pausing preserves the previous accumulated pause.
        relax.paused_at_mono_ms = Some(101_000);
        assert_eq!(relax_actual_ms(&relax, 500_000), 40_000);
    }

    #[test]
    fn tracking_opt_out_never_calls_idle_or_dnd_monitors() {
        use blay_core::ports::{DndMonitor, IdleMonitor, SessionMonitor};
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct CountingIdle(Arc<AtomicUsize>);
        impl IdleMonitor for CountingIdle {
            fn idle_seconds(&self) -> SensorValue<u64> {
                self.0.fetch_add(1, Ordering::SeqCst);
                SensorValue::Available(5)
            }
        }
        struct CountingDnd(Arc<AtomicUsize>);
        impl DndMonitor for CountingDnd {
            fn dnd_active(&self) -> SensorValue<bool> {
                self.0.fetch_add(1, Ordering::SeqCst);
                SensorValue::Available(false)
            }
        }
        struct StubSession;
        impl SessionMonitor for StubSession {
            fn drain_events(&self) -> Vec<SessionEvent> {
                Vec::new()
            }
            fn locked(&self) -> SensorValue<bool> {
                SensorValue::Available(false)
            }
            fn suspend_supported(&self) -> bool {
                false
            }
        }

        let idle_calls = Arc::new(AtomicUsize::new(0));
        let dnd_calls = Arc::new(AtomicUsize::new(0));
        let monitors = WellbeingMonitors {
            idle: Arc::new(CountingIdle(idle_calls.clone())),
            session: Arc::new(StubSession),
            dnd: Arc::new(CountingDnd(dnd_calls.clone())),
        };
        let mut last_dnd = None;
        let now = Instant::now();

        for _ in 0..5 {
            let (_locked, idle, dnd) = sample_monitors(&monitors, false, &mut last_dnd, now);
            assert_eq!(idle, None);
            assert_eq!(dnd, None);
        }
        assert_eq!(idle_calls.load(Ordering::SeqCst), 0);
        assert_eq!(dnd_calls.load(Ordering::SeqCst), 0);

        let (_locked, idle, dnd) = sample_monitors(&monitors, true, &mut last_dnd, now);
        assert_eq!(idle, Some(5));
        assert_eq!(dnd, Some(false));
        assert_eq!(idle_calls.load(Ordering::SeqCst), 1);
        assert_eq!(dnd_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn relax_status_thresholds_and_skip() {
        assert_eq!(
            relax_status(300, 300, RelaxFinishReason::TimerFinished),
            BreakStatus::Completed
        );
        assert_eq!(
            relax_status(270, 300, RelaxFinishReason::Exited),
            BreakStatus::Completed
        );
        assert_eq!(
            relax_status(269, 300, RelaxFinishReason::Exited),
            BreakStatus::Interrupted
        );
        assert_eq!(
            relax_status(0, 300, RelaxFinishReason::Exited),
            BreakStatus::Skipped
        );
        // Timer finished with stored seconds below 90% still completes.
        assert_eq!(
            relax_status(10, 300, RelaxFinishReason::TimerFinished),
            BreakStatus::Completed
        );
    }
}
