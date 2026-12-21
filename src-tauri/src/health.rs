//! Device health runtime: gathers the real latest telemetry, 5-minute CPU
//! series, and wellbeing break schedule into a pure `blay-recommendations`
//! `EvalInput`, persists the transparent score, broadcasts `health:update` to a
//! visible dashboard, and sends rate-limited Critical notifications.
//!
//! The engine itself has no IO and no clock; this module is the composition
//! root that supplies inputs, timestamps, and the single DB writer.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::telemetry::{BatteryReading, BatteryState, TelemetrySnapshot};
use blay_core::model::wellbeing::{NotificationAction, NotificationKind, NotificationSeverity};
use blay_core::time::unix_now;
use blay_monitoring::{MonitorHandle, SeriesSnapshot};
use blay_recommendations::{
    evaluate, notifiable_criticals, DimensionReasons, EvalInput, Evaluation, Severity, Thresholds,
    TopProcessSummary,
};
use blay_storage::repo::data_control::last_critical_notification_ts;
use blay_storage::repo::metrics::persist_health_evaluation;
use blay_storage::repo::wellbeing::insert_notification_history;
use blay_storage::DbClient;
use blay_wellbeing::BreakScheduleSnapshot;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::{NotificationExt, PermissionState};
use tokio_util::sync::CancellationToken;

use crate::app_state::AppState;
use crate::ipc::dto::HealthEvaluationDto;
use crate::wellbeing_runtime::WellbeingRuntime;
use crate::window_manager::{WindowLabel, WindowManager};

const HEALTH_TICK_INTERVAL: Duration = Duration::from_secs(5);
const HEALTH_PERSIST_INTERVAL: Duration = Duration::from_secs(60);
/// Foreground CPU series holds one sample every 2 s; the most recent 150
/// samples span the documented 5-minute average window.
const CPU_WINDOW_SAMPLES: usize = 150;
const NOTIFICATION_TITLE_MAX: usize = 120;
const NOTIFICATION_BODY_MAX: usize = 500;

fn sensor_value<T: Copy>(sensor: Option<&SensorValue<T>>) -> Option<T> {
    match sensor? {
        SensorValue::Available(value) => Some(*value),
        SensorValue::Unavailable(_) => None,
    }
}

fn unavailable_reason<T>(sensor: Option<&SensorValue<T>>) -> Option<UnavailabilityReason> {
    sensor.and_then(|value| value.reason())
}

/// Average of the most recent available CPU series samples (up to 150), or
/// the current snapshot reading when the series has no samples yet. Only real
/// samples enter the average; unavailable readings are skipped.
pub fn cpu_avg_5m(series: &SeriesSnapshot, snapshot: &TelemetrySnapshot) -> Option<f64> {
    let samples: Vec<f64> = series
        .cpu_pct
        .iter()
        .copied()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .collect();
    if !samples.is_empty() {
        let start = samples.len().saturating_sub(CPU_WINDOW_SAMPLES);
        let window = &samples[start..];
        let sum: f64 = window.iter().sum();
        return Some(sum / window.len() as f64);
    }
    let current = sensor_value(snapshot.cpu.as_ref().map(|cpu| &cpu.usage_pct))?;
    (current.is_finite() && current >= 0.0).then_some(current)
}

fn extract_thermal(snapshot: &TelemetrySnapshot) -> (Option<f64>, Option<UnavailabilityReason>) {
    let thermal = snapshot.thermal.as_ref().map(|reading| &reading.hottest_c);
    let gpu = snapshot.gpu.as_ref().map(|reading| &reading.temperature_c);
    let thermal_c = sensor_value(thermal).filter(|value| value.is_finite());
    let gpu_c = sensor_value(gpu).filter(|value| value.is_finite());
    let hottest = match (thermal_c, gpu_c) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    let reason = unavailable_reason(thermal).or_else(|| unavailable_reason(gpu));
    (hottest, reason)
}

fn battery_charging(battery: Option<&BatteryReading>) -> Option<bool> {
    match &battery?.state {
        SensorValue::Available(BatteryState::Charging) => Some(true),
        SensorValue::Available(
            BatteryState::Discharging | BatteryState::Full | BatteryState::NotCharging,
        ) => Some(false),
        SensorValue::Available(BatteryState::Unknown) | SensorValue::Unavailable(_) => None,
    }
}

/// Builds the pure-engine input from the newest real readings only. Any group
/// that has not been sampled or is explicitly unavailable stays `None` with
/// its reason, and is never replaced with a zero.
pub fn build_eval_input(
    snapshot: &TelemetrySnapshot,
    series: &SeriesSnapshot,
    schedule: Option<&BreakScheduleSnapshot>,
) -> EvalInput {
    let cpu = cpu_avg_5m(series, snapshot);

    let memory = snapshot.memory.as_ref();
    let ram_used_bytes = sensor_value(memory.map(|reading| &reading.used_bytes));
    let ram_total_bytes = sensor_value(memory.map(|reading| &reading.total_bytes));
    let swap_used_bytes = sensor_value(memory.map(|reading| &reading.swap_used_bytes));
    let swap_total_bytes = sensor_value(memory.map(|reading| &reading.swap_total_bytes));
    let ram_reason = unavailable_reason(memory.map(|reading| &reading.used_bytes))
        .or_else(|| unavailable_reason(memory.map(|reading| &reading.total_bytes)));

    let (thermal_hottest_c, thermal_reason) = extract_thermal(snapshot);

    let storage = snapshot.storage.as_ref();
    let storage_used_bytes = sensor_value(storage.map(|reading| &reading.used_bytes));
    let storage_total_bytes = sensor_value(storage.map(|reading| &reading.total_bytes));
    let storage_reason = unavailable_reason(storage.map(|reading| &reading.used_bytes))
        .or_else(|| unavailable_reason(storage.map(|reading| &reading.total_bytes)));

    let battery = snapshot.battery.as_ref();
    let battery_health_pct =
        sensor_value(battery.map(|reading| &reading.health_pct)).filter(|value| value.is_finite());
    let battery_level_pct =
        sensor_value(battery.map(|reading| &reading.percent)).filter(|value| value.is_finite());
    let battery_reason = unavailable_reason(battery.map(|reading| &reading.health_pct))
        .or_else(|| unavailable_reason(battery.map(|reading| &reading.percent)));

    let (wellbeing_active, wellbeing_interval, wellbeing_reason) = match schedule {
        Some(schedule) if schedule.interval_secs > 0 => (
            Some(schedule.active_since_reset_secs),
            Some(schedule.interval_secs),
            None,
        ),
        _ => (None, None, Some(UnavailabilityReason::Unknown)),
    };

    let top_process = match &snapshot.processes {
        Some(SensorValue::Available(processes)) => processes
            .iter()
            .filter(|process| !process.name.trim().is_empty())
            .max_by(|a, b| {
                a.memory_bytes
                    .cmp(&b.memory_bytes)
                    .then_with(|| b.pid.cmp(&a.pid))
            })
            .map(|process| TopProcessSummary {
                name: process.name.clone(),
                memory_bytes: process.memory_bytes,
            }),
        _ => None,
    };

    EvalInput {
        cpu_avg_5m_pct: cpu,
        ram_used_bytes,
        ram_total_bytes,
        swap_used_bytes,
        swap_total_bytes,
        thermal_hottest_c,
        storage_used_bytes,
        storage_total_bytes,
        battery_health_pct,
        battery_level_pct,
        battery_charging: battery_charging(battery),
        wellbeing_active_since_break_secs: wellbeing_active,
        wellbeing_break_interval_secs: wellbeing_interval,
        top_process,
        reasons: DimensionReasons {
            cpu: unavailable_reason(snapshot.cpu.as_ref().map(|reading| &reading.usage_pct)),
            ram: ram_reason,
            thermal: thermal_reason,
            storage: storage_reason,
            battery: battery_reason,
            wellbeing: wellbeing_reason,
        },
    }
}

/// Runs the default thresholds over the provided real state. Pure with respect
/// to its inputs, so repeated calls with identical data return the same value.
pub fn evaluate_latest(
    snapshot: &TelemetrySnapshot,
    series: &SeriesSnapshot,
    schedule: Option<&BreakScheduleSnapshot>,
) -> Evaluation {
    let input = build_eval_input(snapshot, series, schedule);
    evaluate(&input, &Thresholds::default())
}

/// Computes the current evaluation from in-memory state without touching the
/// database. Used by `get_health_evaluation` and the background health task.
pub fn evaluate_from_app(app: &AppHandle, state: &AppState) -> HealthEvaluationDto {
    let schedule = app
        .try_state::<WellbeingRuntime>()
        .map(|runtime| runtime.break_schedule());
    let evaluation = evaluate_latest(
        &state.monitor().latest(),
        &state.monitor().series(),
        schedule.as_ref(),
    );
    HealthEvaluationDto {
        evaluation,
        evaluated_at: unix_now(),
    }
}

/// Maps a recommendation rule to the closed notification-history category.
/// Critical rules record kind, severity, and action only — never body text.
pub fn notification_kind_for_rule(rule_id: &str) -> NotificationKind {
    match rule_id {
        "thermal_high" => NotificationKind::Thermal,
        "storage_near_full" => NotificationKind::Storage,
        "wellbeing_break_due" => NotificationKind::Break,
        "battery_info" => NotificationKind::Battery,
        _ => NotificationKind::System,
    }
}

/// Broadcasts an up-to-date `health:update` to the dashboard if visible.
/// Called after explicit data deletions or backup restores so UI state stays
/// aligned immediately instead of waiting for the next 5 s tick.
pub fn publish_health_now(app: &AppHandle, state: &AppState) {
    let main_visible = app
        .try_state::<WindowManager>()
        .and_then(|manager| manager.visibility_map().get(&WindowLabel::Main).copied())
        .unwrap_or(false);
    if !main_visible {
        return;
    }
    let dto = evaluate_from_app(app, state);
    if let Err(error) = app.emit_to("main", "health:update", &dto) {
        tracing::debug!(error = %error, "health:update emit after storage change failed");
    }
}

/// Tracks per-rule Critical notification cooldown timestamps in memory while
/// falling back to persisted `notification_history` on cold start for rules
/// that have not yet fired in this session (AC-REC-06). This prevents two
/// distinct rules sharing `NotificationKind::System` (`cpu_sustained_high` and
/// `ram_dominant_process`) from suppressing each other.
#[derive(Debug, Default)]
pub struct CriticalCooldownTracker {
    sent_by_rule: HashMap<String, i64>,
    sent_kinds_in_session: Vec<&'static str>,
}

impl CriticalCooldownTracker {
    pub fn last_notified(
        &self,
        rule_id: &str,
        db_last_by_kind: &HashMap<&'static str, Option<i64>>,
    ) -> Option<i64> {
        if let Some(&ts) = self.sent_by_rule.get(rule_id) {
            return Some(ts);
        }
        let kind = notification_kind_for_rule(rule_id).as_str();
        // If another rule sharing this kind already fired in this session,
        // the DB max timestamp for `kind` belongs to that other rule — do not
        // let it suppress this distinct rule.
        if self.sent_kinds_in_session.contains(&kind) {
            return None;
        }
        db_last_by_kind.get(kind).copied().flatten()
    }

    pub fn record_sent(&mut self, rule_id: &str, ts: i64) {
        self.sent_by_rule.insert(rule_id.to_owned(), ts);
        let kind = notification_kind_for_rule(rule_id).as_str();
        if !self.sent_kinds_in_session.contains(&kind) {
            self.sent_kinds_in_session.push(kind);
        }
    }
}

/// Spawns the 5-second health evaluation task. Evaluations and broadcasts run
/// while the dashboard is visible; the persisted score refreshes at most once
/// per minute through the single DB writer.
pub fn spawn_health_task(
    app: AppHandle,
    db_client: DbClient,
    handle: MonitorHandle,
    window_manager: WindowManager,
    cancel: CancellationToken,
) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(HEALTH_TICK_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last_persist: Option<Instant> = None;
        let mut cooldown = CriticalCooldownTracker::default();
        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => break,
                _ = interval.tick() => {
                    tick_health(
                        &app,
                        &db_client,
                        &handle,
                        &window_manager,
                        &mut last_persist,
                        &mut cooldown,
                    );
                }
            }
        }
    });
}

fn tick_health(
    app: &AppHandle,
    db_client: &DbClient,
    handle: &MonitorHandle,
    window_manager: &WindowManager,
    last_persist: &mut Option<Instant>,
    cooldown: &mut CriticalCooldownTracker,
) {
    let schedule = app
        .try_state::<WellbeingRuntime>()
        .map(|runtime| runtime.break_schedule());
    let snapshot = handle.latest();
    let series = handle.series();
    let evaluation = evaluate_latest(&snapshot, &series, schedule.as_ref());
    let now = unix_now();

    let main_visible = window_manager
        .visibility_map()
        .get(&WindowLabel::Main)
        .copied()
        .unwrap_or(false);
    if main_visible {
        let dto = HealthEvaluationDto {
            evaluation: evaluation.clone(),
            evaluated_at: now,
        };
        if let Err(error) = app.emit_to("main", "health:update", &dto) {
            tracing::debug!(error = %error, "health:update emit to main failed");
        }
    }

    let persist_due = last_persist.is_none_or(|at| at.elapsed() >= HEALTH_PERSIST_INTERVAL);
    if persist_due {
        let score = evaluation.score;
        let coverage = evaluation.coverage_pct;
        match db_client.call(move |conn| persist_health_evaluation(conn, score, coverage, now)) {
            Ok(true) => *last_persist = Some(Instant::now()),
            Ok(false) => {}
            Err(error) => tracing::warn!(error = %error, "health evaluation persistence failed"),
        }
    }

    deliver_critical_notifications(app, db_client, &evaluation, now, cooldown);
}

fn deliver_critical_notifications(
    app: &AppHandle,
    db_client: &DbClient,
    evaluation: &Evaluation,
    now: i64,
    cooldown: &mut CriticalCooldownTracker,
) {
    let settings = app.state::<AppState>().settings();
    if !settings.notifications_enabled {
        return;
    }
    if app
        .try_state::<WellbeingRuntime>()
        .and_then(|runtime| runtime.is_dnd_active())
        == Some(true)
    {
        tracing::debug!("critical notification deferred: Do Not Disturb active");
        return;
    }
    let has_critical = evaluation
        .recommendations
        .iter()
        .any(|recommendation| recommendation.severity == Severity::Critical);
    if !has_critical {
        return;
    }

    let mut kinds: Vec<&'static str> = Vec::new();
    for recommendation in &evaluation.recommendations {
        if recommendation.severity != Severity::Critical {
            continue;
        }
        let key = notification_kind_for_rule(&recommendation.id).as_str();
        if !kinds.contains(&key) {
            kinds.push(key);
        }
    }
    let last_by_kind = match db_client.call(move |conn| {
        let mut map: HashMap<&'static str, Option<i64>> = HashMap::new();
        for kind in kinds {
            map.insert(kind, last_critical_notification_ts(conn, kind)?);
        }
        Ok(map)
    }) {
        Ok(map) => map,
        Err(error) => {
            tracing::warn!(error = %error, "critical notification cooldown lookup failed");
            return;
        }
    };

    let break_notifications_enabled = settings.wellbeing.break_notifications_enabled;
    let allowed = notifiable_criticals(evaluation, now, |rule_id| {
        if rule_id == "wellbeing_break_due" && !break_notifications_enabled {
            // Treat a disabled reminder category as "just notified" so the
            // pure rate-limit helper suppresses it without special cases.
            return Some(now);
        }
        cooldown.last_notified(rule_id, &last_by_kind)
    });
    if allowed.is_empty() {
        return;
    }

    if !matches!(
        app.notification().permission_state(),
        Ok(PermissionState::Granted)
    ) {
        tracing::debug!("critical notification skipped: permission not granted");
        return;
    }

    for recommendation in allowed {
        let title: String = recommendation
            .title
            .chars()
            .take(NOTIFICATION_TITLE_MAX)
            .collect();
        let body: String = format!(
            "{} {}",
            recommendation.facts.join(" "),
            recommendation.suggestion
        )
        .chars()
        .take(NOTIFICATION_BODY_MAX)
        .collect();
        match app
            .notification()
            .builder()
            .title(&title)
            .body(&body)
            .show()
        {
            Ok(()) => {
                cooldown.record_sent(&recommendation.id, now);
                let kind = notification_kind_for_rule(&recommendation.id);
                let rule_id = recommendation.id.clone();
                if let Err(error) = db_client.call(move |conn| {
                    insert_notification_history(
                        conn,
                        now,
                        kind,
                        NotificationSeverity::Critical,
                        NotificationAction::Shown,
                        None,
                        now,
                    )?;
                    Ok(())
                }) {
                    tracing::warn!(
                        error = %error,
                        rule = %rule_id,
                        "could not record critical notification history"
                    );
                }
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    rule = %recommendation.id,
                    "critical notification could not be shown"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blay_core::model::telemetry::{
        CpuReading, MemoryReading, ProcessInfo, StorageReading, ThermalReading,
    };
    use blay_recommendations::Category;

    fn unavailable<T>(reason: UnavailabilityReason) -> SensorValue<T> {
        SensorValue::Unavailable(reason)
    }

    fn empty_snapshot() -> TelemetrySnapshot {
        TelemetrySnapshot::empty()
    }

    fn empty_series() -> SeriesSnapshot {
        SeriesSnapshot::default()
    }

    fn full_snapshot() -> TelemetrySnapshot {
        TelemetrySnapshot {
            updated_at: 1_700_000_000,
            cpu: Some(CpuReading {
                usage_pct: SensorValue::Available(38.0),
                frequency_mhz: SensorValue::Available(2400.0),
            }),
            memory: Some(MemoryReading {
                used_bytes: SensorValue::Available(8 * 1024 * 1024 * 1024),
                total_bytes: SensorValue::Available(16 * 1024 * 1024 * 1024),
                swap_used_bytes: SensorValue::Available(0),
                swap_total_bytes: SensorValue::Available(2 * 1024 * 1024 * 1024),
            }),
            storage: Some(StorageReading {
                used_bytes: SensorValue::Available(200 * 1024 * 1024 * 1024),
                total_bytes: SensorValue::Available(500 * 1024 * 1024 * 1024),
                available_bytes: SensorValue::Available(300 * 1024 * 1024 * 1024),
                volumes: SensorValue::Available(Vec::new()),
            }),
            battery: Some(BatteryReading {
                percent: SensorValue::Available(76.0),
                state: SensorValue::Available(BatteryState::Discharging),
                health_pct: SensorValue::Available(88.0),
                power_w: unavailable(UnavailabilityReason::NotSupported),
                cycle_count: unavailable(UnavailabilityReason::NotSupported),
            }),
            thermal: Some(ThermalReading {
                hottest_c: SensorValue::Available(58.0),
                hottest_label: Some("Package".to_owned()),
                fan_rpm: SensorValue::Available(2100),
                sensor_count: 2,
            }),
            processes: Some(SensorValue::Available(vec![
                ProcessInfo {
                    pid: 10,
                    name: "small".to_owned(),
                    cpu_pct: 1.0,
                    memory_bytes: 100 * 1024 * 1024,
                },
                ProcessInfo {
                    pid: 20,
                    name: "large".to_owned(),
                    cpu_pct: 2.0,
                    memory_bytes: 900 * 1024 * 1024,
                },
            ])),
            network: None,
            gpu: None,
            system: None,
        }
    }

    fn schedule(active: u64, interval: u64) -> BreakScheduleSnapshot {
        BreakScheduleSnapshot {
            active_since_reset_secs: active,
            interval_secs: interval,
            snoozed_until: None,
            reminder_pending: false,
        }
    }

    #[test]
    fn all_unavailable_sensors_report_unavailable_not_a_fake_low_score() {
        let evaluation = evaluate_latest(&empty_snapshot(), &empty_series(), None);
        assert_eq!(evaluation.status, Category::Unavailable);
        assert_eq!(evaluation.score, None);
        assert!(!evaluation.sufficient);
        assert_eq!(evaluation.coverage_pct, 0);
        assert!(evaluation
            .dimensions
            .iter()
            .all(|dimension| dimension.category == Category::Unavailable));
        assert!(evaluation.recommendations.is_empty());
        assert_eq!(evaluation.disclaimer, blay_recommendations::DISCLAIMER);
    }

    #[test]
    fn real_readings_produce_available_breakdown_and_top_process() {
        let input = build_eval_input(
            &full_snapshot(),
            &empty_series(),
            Some(&schedule(600, 3000)),
        );
        assert_eq!(input.cpu_avg_5m_pct, Some(38.0));
        assert_eq!(input.ram_used_bytes, Some(8 * 1024 * 1024 * 1024));
        assert_eq!(input.thermal_hottest_c, Some(58.0));
        assert_eq!(input.battery_charging, Some(false));
        assert_eq!(input.wellbeing_active_since_break_secs, Some(600));
        assert_eq!(input.wellbeing_break_interval_secs, Some(3000));
        let top = input.top_process.expect("top process");
        assert_eq!(top.name, "large");
        assert_eq!(top.memory_bytes, 900 * 1024 * 1024);

        let evaluation = evaluate_latest(
            &full_snapshot(),
            &empty_series(),
            Some(&schedule(600, 3000)),
        );
        assert_eq!(evaluation.coverage_pct, 100);
        assert!(evaluation.sufficient);
        assert!(evaluation.score.is_some());
        assert_eq!(evaluation.dimensions.len(), 6);
        assert_eq!(evaluation.status, Category::Good);
        assert!(evaluation.recommendations.is_empty());
    }

    #[test]
    fn unavailable_sensor_reasons_are_preserved_and_never_become_zero() {
        let mut snapshot = full_snapshot();
        snapshot.memory = Some(MemoryReading {
            used_bytes: unavailable(UnavailabilityReason::PermissionDenied),
            total_bytes: unavailable(UnavailabilityReason::PermissionDenied),
            swap_used_bytes: unavailable(UnavailabilityReason::PermissionDenied),
            swap_total_bytes: unavailable(UnavailabilityReason::PermissionDenied),
        });
        snapshot.thermal = Some(ThermalReading {
            hottest_c: unavailable(UnavailabilityReason::NoHardware),
            hottest_label: None,
            fan_rpm: unavailable(UnavailabilityReason::NoHardware),
            sensor_count: 0,
        });
        let input = build_eval_input(&snapshot, &empty_series(), None);
        assert_eq!(input.ram_used_bytes, None);
        assert_eq!(input.ram_total_bytes, None);
        assert_eq!(
            input.reasons.ram,
            Some(UnavailabilityReason::PermissionDenied)
        );
        assert_eq!(input.thermal_hottest_c, None);
        assert_eq!(
            input.reasons.thermal,
            Some(UnavailabilityReason::NoHardware)
        );
        assert_eq!(input.wellbeing_active_since_break_secs, None);
        assert_eq!(input.reasons.wellbeing, Some(UnavailabilityReason::Unknown));

        let evaluation = evaluate_latest(&snapshot, &empty_series(), None);
        // RAM is required for a numeric score, so the score is withheld.
        assert_eq!(evaluation.score, None);
        assert!(!evaluation.sufficient);
        assert_eq!(evaluation.status, Category::Insufficient);
        let ram = evaluation
            .dimensions
            .iter()
            .find(|dimension| dimension.dimension.as_str() == "ram")
            .unwrap();
        assert_eq!(ram.category, Category::Unavailable);
        assert_eq!(
            ram.unavailability,
            Some(UnavailabilityReason::PermissionDenied)
        );
        assert_eq!(ram.subscore, None);
        assert_eq!(ram.effective_weight, 0);
    }

    #[test]
    fn cpu_average_uses_only_the_most_recent_150_series_samples() {
        let mut series = empty_series();
        series.cpu_pct = vec![100.0; 10];
        series.cpu_pct.extend(vec![20.0; CPU_WINDOW_SAMPLES]);
        let snapshot = full_snapshot();
        let average = cpu_avg_5m(&series, &snapshot).unwrap();
        assert!((average - 20.0).abs() < 1e-9);

        let mut unavailable_series = empty_series();
        unavailable_series.cpu_pct = vec![10.0, 20.0, 60.0];
        let average = cpu_avg_5m(&unavailable_series, &snapshot).unwrap();
        assert!((average - 30.0).abs() < 1e-9);

        // Empty series falls back to the latest real snapshot reading.
        assert_eq!(cpu_avg_5m(&empty_series(), &snapshot), Some(38.0));
    }

    #[test]
    fn thermal_takes_hottest_available_of_thermal_and_gpu_and_battery_state_maps_charging() {
        let mut snapshot = full_snapshot();
        snapshot.gpu = Some(blay_core::model::telemetry::GpuReading {
            usage_pct: SensorValue::Available(10.0),
            temperature_c: SensorValue::Available(71.5),
        });
        let input = build_eval_input(&snapshot, &empty_series(), None);
        assert_eq!(input.thermal_hottest_c, Some(71.5));

        snapshot.thermal.as_mut().unwrap().hottest_c =
            unavailable(UnavailabilityReason::ReadFailed);
        let input = build_eval_input(&snapshot, &empty_series(), None);
        assert_eq!(input.thermal_hottest_c, Some(71.5));
        assert_eq!(
            input.reasons.thermal,
            Some(UnavailabilityReason::ReadFailed)
        );

        snapshot.battery.as_mut().unwrap().state = SensorValue::Available(BatteryState::Charging);
        assert_eq!(
            build_eval_input(&snapshot, &empty_series(), None).battery_charging,
            Some(true)
        );
        snapshot.battery.as_mut().unwrap().state = SensorValue::Available(BatteryState::Unknown);
        assert_eq!(
            build_eval_input(&snapshot, &empty_series(), None).battery_charging,
            None
        );
    }

    #[test]
    fn critical_cooldown_tracks_cpu_and_ram_rules_independently() {
        let mut tracker = CriticalCooldownTracker::default();
        let mut db_map: HashMap<&'static str, Option<i64>> = HashMap::new();
        // Cold start: DB shows a recent "system" alert from an earlier run.
        db_map.insert("system", Some(1_000));
        assert_eq!(
            tracker.last_notified("cpu_sustained_high", &db_map),
            Some(1_000)
        );

        // After CPU fires at t=2_000, DB also has 2_000 for "system", yet RAM
        // (a distinct rule) is not suppressed by CPU's in-session delivery.
        tracker.record_sent("cpu_sustained_high", 2_000);
        db_map.insert("system", Some(2_000));
        assert_eq!(
            tracker.last_notified("cpu_sustained_high", &db_map),
            Some(2_000)
        );
        assert_eq!(tracker.last_notified("ram_dominant_process", &db_map), None);

        // Once RAM fires at t=2_010, RAM has its own 15-minute cooldown too.
        tracker.record_sent("ram_dominant_process", 2_010);
        assert_eq!(
            tracker.last_notified("ram_dominant_process", &db_map),
            Some(2_010)
        );
        assert_eq!(
            tracker.last_notified("cpu_sustained_high", &db_map),
            Some(2_000)
        );
    }

    #[test]
    fn rule_to_notification_kind_mapping_is_closed() {
        assert_eq!(
            notification_kind_for_rule("thermal_high"),
            NotificationKind::Thermal
        );
        assert_eq!(
            notification_kind_for_rule("storage_near_full"),
            NotificationKind::Storage
        );
        assert_eq!(
            notification_kind_for_rule("battery_info"),
            NotificationKind::Battery
        );
        assert_eq!(
            notification_kind_for_rule("wellbeing_break_due"),
            NotificationKind::Break
        );
        assert_eq!(
            notification_kind_for_rule("cpu_sustained_high"),
            NotificationKind::System
        );
        assert_eq!(
            notification_kind_for_rule("ram_dominant_process"),
            NotificationKind::System
        );
    }
}
