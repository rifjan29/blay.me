use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::Duration;

use blay_core::model::sensor::UnavailabilityReason;
use blay_core::model::settings::{
    parse_setting_update, AppSettings, DisplayMode, RetentionConfig, SettingKey,
};
use blay_core::model::telemetry::{MinuteSnapshot, SnapshotPeaks};
use blay_core::model::theme::ThemeId;
use blay_core::model::window::SavedWindowState;
use blay_storage::repo::metrics::{persist_minute, run_retention};
use blay_storage::repo::settings::{load_app_settings, save_setting_update, theme_follows_system};
use blay_storage::repo::themes::set_theme_selection;
use blay_storage::repo::window_state::{get_window_state, save_window_state};
use blay_storage::{Database, DbWriter, StorageError};
use rusqlite::params;
use serde_json::json;

fn apply_ok(db: &Database, key: SettingKey, value: serde_json::Value) {
    let update = parse_setting_update(key, &value).unwrap();
    save_setting_update(db.conn(), &update, 1_700_000_000).unwrap();
}

#[test]
fn app_settings_load_defaults_and_persist_valid_updates() {
    let db = Database::open_in_memory().unwrap();
    assert_eq!(
        load_app_settings(db.conn()).unwrap(),
        AppSettings::default()
    );

    apply_ok(&db, SettingKey::DisplayMode, json!("auto_hide"));
    apply_ok(&db, SettingKey::WidgetAlwaysOnTop, json!(false));
    apply_ok(&db, SettingKey::WidgetOpacity, json!(0.8));
    apply_ok(&db, SettingKey::LaunchAtStartup, json!(true));
    apply_ok(&db, SettingKey::NotificationsEnabled, json!(false));
    apply_ok(&db, SettingKey::CpuRamSec, json!(3));
    apply_ok(&db, SettingKey::BatterySec, json!(45));
    apply_ok(&db, SettingKey::StorageSec, json!(120));
    apply_ok(&db, SettingKey::ThermalSec, json!(8));
    apply_ok(&db, SettingKey::NetworkSec, json!(4));
    apply_ok(&db, SettingKey::GpuSec, json!(7));
    apply_ok(&db, SettingKey::SystemSec, json!(90));
    apply_ok(&db, SettingKey::ProcessesSec, json!(6));
    apply_ok(&db, SettingKey::RetentionSnapshotsDays, json!(14));
    apply_ok(&db, SettingKey::RetentionHourlyDays, json!(120));
    apply_ok(&db, SettingKey::RetentionDailyDays, json!(400));

    let loaded = load_app_settings(db.conn()).unwrap();
    assert_eq!(loaded.display_mode, DisplayMode::AutoHide);
    assert!(!loaded.widget_always_on_top);
    assert!((loaded.widget_opacity - 0.8).abs() < f64::EPSILON);
    assert!(loaded.launch_at_startup);
    assert!(!loaded.notifications_enabled);
    assert_eq!(loaded.polling.cpu_ram.as_secs(), 3);
    assert_eq!(loaded.polling.network.as_secs(), 4);
    assert_eq!(loaded.polling.thermal.as_secs(), 8);
    assert_eq!(loaded.polling.gpu.as_secs(), 7);
    assert_eq!(loaded.polling.battery.as_secs(), 45);
    assert_eq!(loaded.polling.storage.as_secs(), 120);
    assert_eq!(loaded.polling.system.as_secs(), 90);
    assert_eq!(loaded.polling.processes.as_secs(), 6);
    assert_eq!(
        loaded.retention,
        RetentionConfig {
            snapshots_days: 14,
            hourly_days: 120,
            daily_days: 400,
            notifications_days: 90,
            activity_sessions_days: 365
        }
    );
}

#[test]
fn invalid_or_corrupted_stored_settings_fall_back_to_defaults() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, 0)",
        params![SettingKey::WidgetOpacity.storage_key(), "2.5"],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, 0)",
        params![SettingKey::DisplayMode.storage_key(), "42"],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, 0)",
        params![SettingKey::CpuRamSec.storage_key(), "0.5"],
    )
    .unwrap();

    apply_ok(&db, SettingKey::NetworkSec, json!(10));
    let loaded = load_app_settings(conn).unwrap();
    assert_eq!(loaded, {
        let mut expected = AppSettings::default();
        expected.polling.network = Duration::from_secs(10);
        expected
    });
}

#[test]
fn theme_selection_persists_theme_and_system_flag_atomically() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    assert!(!theme_follows_system(conn).unwrap());

    let theme_id: ThemeId = "light:glass".parse().unwrap();
    let theme = set_theme_selection(conn, theme_id, true, 10).unwrap();
    assert_eq!(theme.id.to_string(), "light:glass");
    assert!(theme_follows_system(conn).unwrap());
    let active: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'theme.active_id'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(active, "\"light:glass\"");

    let manual: ThemeId = "neon:clay".parse().unwrap();
    set_theme_selection(conn, manual, false, 11).unwrap();
    assert!(!theme_follows_system(conn).unwrap());

    let missing: ThemeId = "dark:glass".parse().unwrap();
    conn.execute("DELETE FROM themes WHERE id = 'dark:glass'", [])
        .unwrap();
    let error = set_theme_selection(conn, missing, true, 12).unwrap_err();
    assert!(matches!(error, StorageError::ThemeNotFound(id) if id == "dark:glass"));
    // The failed call must not flip the follow-system flag.
    assert!(!theme_follows_system(conn).unwrap());
}

#[test]
fn window_state_round_trips_for_main_and_widget_independently() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    assert_eq!(get_window_state(conn, "widget").unwrap(), None);

    let widget = SavedWindowState {
        x: 1400,
        y: 32,
        width: 560,
        height: 92,
        monitor_name: Some("HDMI-1".to_owned()),
        scale_factor: 1.25,
    };
    save_window_state(conn, "widget", &widget, 100).unwrap();
    assert_eq!(
        get_window_state(conn, "widget").unwrap(),
        Some(widget.clone())
    );
    assert_eq!(get_window_state(conn, "main").unwrap(), None);

    let moved = SavedWindowState {
        x: 10,
        y: -20,
        width: 370,
        height: 92,
        monitor_name: None,
        scale_factor: 1.0,
    };
    save_window_state(conn, "widget", &moved, 200).unwrap();
    assert_eq!(get_window_state(conn, "widget").unwrap(), Some(moved));

    let pet = SavedWindowState {
        x: 900,
        y: 600,
        width: 128,
        height: 128,
        monitor_name: Some("eDP-1".to_owned()),
        scale_factor: 1.0,
    };
    save_window_state(conn, "pet", &pet, 250).unwrap();
    assert_eq!(get_window_state(conn, "pet").unwrap(), Some(pet));

    let updated_at: i64 = conn
        .query_row(
            "SELECT updated_at FROM window_state WHERE window_label = 'widget'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(updated_at, 200);
}

#[test]
fn window_state_rejects_unknown_labels_and_bad_geometry() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let state = SavedWindowState {
        x: 0,
        y: 0,
        width: 475,
        height: 92,
        monitor_name: None,
        scale_factor: 1.0,
    };
    assert!(matches!(
        save_window_state(conn, "relax", &state, 1),
        Err(StorageError::InvalidWindowLabel(_))
    ));
    assert!(matches!(
        get_window_state(conn, "other"),
        Err(StorageError::InvalidWindowLabel(_))
    ));

    let mut zero = state.clone();
    zero.width = 0;
    assert!(matches!(
        save_window_state(conn, "widget", &zero, 1),
        Err(StorageError::InvalidWindowState(_))
    ));
    let mut bad_scale = state;
    bad_scale.scale_factor = f64::NAN;
    assert!(matches!(
        save_window_state(conn, "widget", &bad_scale, 1),
        Err(StorageError::InvalidWindowState(_))
    ));
    assert_eq!(get_window_state(conn, "widget").unwrap(), None);
}

fn sample_snapshot(
    bucket_ts: i64,
    cpu: f64,
    ram_used: u64,
    ram_total: u64,
    temp: f64,
    battery: Option<f64>,
) -> MinuteSnapshot {
    MinuteSnapshot {
        bucket_ts,
        cpu_pct: Some(cpu),
        ram_used_bytes: Some(ram_used),
        ram_total_bytes: Some(ram_total),
        temp_c: Some(0.0),
        battery_pct: battery,
        peaks: SnapshotPeaks {
            cpu_pct: Some(cpu + 5.0),
            temp_c: Some(temp),
            ..SnapshotPeaks::default()
        },
        unavailable: BTreeMap::from([("gpu".to_owned(), UnavailabilityReason::NoHardware)]),
        sample_counts: BTreeMap::from([("cpu_ram".to_owned(), 30)]),
        ..MinuteSnapshot::default()
    }
}

const BASE_MINUTE: i64 = 1_767_225_600;

#[test]
fn minute_snapshots_upsert_by_bucket_and_store_unavailable_as_null() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let mut first = sample_snapshot(BASE_MINUTE, 10.0, 4_000, 16_000, 55.0, None);
    first.ram_used_bytes = None;
    persist_minute(conn, &first, BASE_MINUTE + 15).unwrap();
    persist_minute(
        conn,
        &sample_snapshot(BASE_MINUTE, 20.0, 8_000, 16_000, 61.0, Some(80.0)),
        BASE_MINUTE + 25,
    )
    .unwrap();

    let (count, cpu, ram_used, temp, extra): (i64, f64, i64, f64, String) = conn
        .query_row(
            "SELECT COUNT(*), MAX(cpu_pct), MAX(ram_used_bytes), MAX(temp_c), MAX(extra_json)
             FROM system_snapshots",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(cpu, 20.0);
    assert_eq!(ram_used, 8_000);
    assert_eq!(
        temp, 0.0,
        "column stores the average; the peak lives in extra_json"
    );
    let extra: serde_json::Value = serde_json::from_str(&extra).unwrap();
    assert_eq!(extra["peaks"]["temp_c"], 61.0);
    assert_eq!(extra["unavailable"]["gpu"], "no_hardware");
    assert_eq!(extra["samples"]["cpu_ram"], 30);

    // Unavailable metrics are NULL columns, never zero.
    persist_minute(
        conn,
        &sample_snapshot(BASE_MINUTE + 60, 5.0, 4_000, 16_000, 50.0, None),
        BASE_MINUTE + 90,
    )
    .unwrap();
    let nulls: (Option<f64>, Option<f64>) = conn
        .query_row(
            "SELECT battery_pct, cpu_freq_mhz FROM system_snapshots WHERE ts = ?1",
            params![BASE_MINUTE + 60],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(nulls, (None, None));
}

#[test]
fn minute_flushes_maintain_hourly_and_daily_rollups_in_one_transaction() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let (day_key, _day_start, _day_end) = blay_core::time::local_day_bounds(BASE_MINUTE);

    // Pre-existing wellbeing counters on the daily row must be preserved.
    conn.execute(
        "INSERT INTO daily_statistics (day_key, active_seconds, breaks_completed, updated_at)
         VALUES (?1, 1234, 2, 1)",
        params![day_key],
    )
    .unwrap();

    persist_minute(
        conn,
        &sample_snapshot(BASE_MINUTE, 10.0, 250, 1000, 55.0, None),
        BASE_MINUTE + 30,
    )
    .unwrap();
    persist_minute(
        conn,
        &sample_snapshot(BASE_MINUTE + 60, 20.0, 500, 1000, 61.0, Some(80.0)),
        BASE_MINUTE + 90,
    )
    .unwrap();
    persist_minute(
        conn,
        &sample_snapshot(BASE_MINUTE + 120, 30.0, 750, 1000, 70.0, Some(60.0)),
        BASE_MINUTE + 150,
    )
    .unwrap();

    let hour_ts = BASE_MINUTE.div_euclid(3600) * 3600;
    let (avg_cpu, avg_ram_used, max_temp, avg_battery, count): (f64, f64, f64, f64, i64) = conn
        .query_row(
            "SELECT avg_cpu_pct, avg_ram_used_bytes, max_temp_c, avg_battery_pct, sample_count
             FROM hourly_statistics WHERE ts_hour = ?1",
            params![hour_ts],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert!((avg_cpu - 20.0).abs() < 1e-9);
    assert!((avg_ram_used - 500.0).abs() < 1e-9);
    assert!((max_temp - 70.0).abs() < 1e-9);
    assert!((avg_battery - 70.0).abs() < 1e-9);
    assert_eq!(count, 3);

    let (avg_cpu_day, avg_ram_pct, max_temp_day, min_battery, active, breaks): (
        f64,
        f64,
        f64,
        f64,
        i64,
        i64,
    ) = conn
        .query_row(
            "SELECT avg_cpu_pct, avg_ram_pct, max_temp_c, min_battery_pct, active_seconds, breaks_completed
             FROM daily_statistics WHERE day_key = ?1",
            params![day_key],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .unwrap();
    assert!((avg_cpu_day - 20.0).abs() < 1e-9);
    assert!((avg_ram_pct - 50.0).abs() < 1e-9);
    assert!((max_temp_day - 70.0).abs() < 1e-9);
    assert!((min_battery - 60.0).abs() < 1e-9);
    assert_eq!(active, 1234);
    assert_eq!(breaks, 2);
}

#[test]
fn unavailable_only_minute_keeps_null_metrics_but_records_reason() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let mut snapshot = MinuteSnapshot {
        bucket_ts: BASE_MINUTE,
        unavailable: BTreeMap::from([("thermal".to_owned(), UnavailabilityReason::NoHardware)]),
        ..MinuteSnapshot::default()
    };
    snapshot.sample_counts.insert("thermal".to_owned(), 12);
    persist_minute(conn, &snapshot, BASE_MINUTE + 60).unwrap();

    let (cpu, temp, extra): (Option<f64>, Option<f64>, String) = conn
        .query_row(
            "SELECT cpu_pct, temp_c, extra_json FROM system_snapshots WHERE ts = ?1",
            params![BASE_MINUTE],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(cpu, None);
    assert_eq!(temp, None);
    let extra: serde_json::Value = serde_json::from_str(&extra).unwrap();
    assert_eq!(extra["unavailable"]["thermal"], "no_hardware");
    assert_eq!(extra["samples"]["thermal"], 12);
}

#[test]
fn retention_deletes_rows_past_each_window_and_keeps_recent_data() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let day = 86_400_i64;
    let now = blay_core::time::local_day_bounds(BASE_MINUTE).1 + 12 * 3600;

    // Snapshots: default retention 7 days.
    for offset in [8 * day, 7 * day - 30, day] {
        conn.execute(
            "INSERT INTO system_snapshots (ts, cpu_pct, created_at) VALUES (?1, 1.0, ?1)",
            params![now - offset],
        )
        .unwrap();
    }
    // Hourly: default retention 90 days.
    for offset in [91 * day, 89 * day] {
        conn.execute(
            "INSERT INTO hourly_statistics (ts_hour, sample_count, created_at) VALUES (?1, 1, ?1)",
            params![now - offset],
        )
        .unwrap();
    }
    // Daily: default retention 365 days; old key must sort before the cutoff.
    let old_key = blay_core::time::local_day_key(now - 366 * day);
    let recent_key = blay_core::time::local_day_key(now - 2 * day);
    for key in [old_key.as_str(), recent_key.as_str()] {
        conn.execute(
            "INSERT INTO daily_statistics (day_key, updated_at) VALUES (?1, 1)",
            params![key],
        )
        .unwrap();
    }

    let outcome = run_retention(conn, now, &RetentionConfig::default()).unwrap();
    assert_eq!(
        outcome,
        blay_storage::repo::metrics::RetentionOutcome {
            snapshots_deleted: 1,
            hourly_deleted: 1,
            daily_deleted: 1,
            notifications_deleted: 0,
            activity_sessions_deleted: 0,
            break_sessions_deleted: 0,
            focus_sessions_deleted: 0,
        }
    );

    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(count("system_snapshots"), 2);
    assert_eq!(count("hourly_statistics"), 1);
    assert_eq!(count("daily_statistics"), 1);
    let remaining_day: String = conn
        .query_row("SELECT day_key FROM daily_statistics", [], |row| row.get(0))
        .unwrap();
    assert_eq!(remaining_day, recent_key);

    // Idempotent: nothing further to delete.
    let second = run_retention(conn, now, &RetentionConfig::default()).unwrap();
    assert_eq!(second, Default::default());

    // A shorter window configured by the user is honoured.
    let short = RetentionConfig {
        snapshots_days: 1,
        hourly_days: 30,
        daily_days: 1,
        notifications_days: 90,
        activity_sessions_days: 365,
    };
    let outcome = run_retention(conn, now, &short).unwrap();
    assert_eq!(outcome.snapshots_deleted, 1);
    assert_eq!(outcome.hourly_deleted, 1);
    assert_eq!(outcome.daily_deleted, 1);
}

#[test]
fn single_writer_serializes_calls_and_background_jobs() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("blay.db");
    let writer = DbWriter::open(&path, 16).unwrap();
    let client = writer.client();

    let snapshot = sample_snapshot(BASE_MINUTE, 42.0, 500, 1000, 50.0, Some(90.0));
    client
        .submit(move |conn| persist_minute(conn, &snapshot, BASE_MINUTE + 60))
        .unwrap();
    let state = SavedWindowState {
        x: 10,
        y: 20,
        width: 475,
        height: 92,
        monitor_name: Some("eDP-1".to_owned()),
        scale_factor: 1.0,
    };
    client
        .call(move |conn| save_window_state(conn, "widget", &state, 5))
        .unwrap();

    // FIFO: the queued background job is visible to the following call.
    let count: i64 = client
        .call(|conn| {
            Ok(
                conn.query_row("SELECT COUNT(*) FROM system_snapshots", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(count, 1);

    writer.shutdown().unwrap();
    assert!(matches!(
        client.call(|_| Ok(())),
        Err(StorageError::WriterUnavailable(_))
    ));

    // Reopening the file sees everything and the writer's WAL was flushed.
    let reopened = Database::open(&path).unwrap();
    assert_eq!(
        get_window_state(reopened.conn(), "widget")
            .unwrap()
            .unwrap()
            .x,
        10
    );
    let persisted_cpu: f64 = reopened
        .conn()
        .query_row("SELECT cpu_pct FROM system_snapshots", [], |row| row.get(0))
        .unwrap();
    assert!((persisted_cpu - 42.0).abs() < 1e-9);
}

#[test]
fn background_writes_are_rejected_when_the_queue_is_full_without_blocking() {
    let db = Database::open_in_memory().unwrap();
    let writer = DbWriter::spawn(db, 1).unwrap();
    let client = writer.client();

    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();

    let blocking_client = client.clone();
    let blocking_thread = std::thread::spawn(move || {
        blocking_client.call(move |_conn| {
            let _ = started_tx.send(());
            let _ = release_rx.recv_timeout(Duration::from_secs(10));
            Ok(7_u32)
        })
    });

    started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    // One background job fills the only queue slot while the writer is busy.
    client.submit(|_conn| Ok(())).unwrap();
    let third = client.submit(|_conn| Ok(()));
    assert!(matches!(third, Err(StorageError::WriterBusy)));

    release_tx.send(()).unwrap();
    assert_eq!(blocking_thread.join().unwrap().unwrap(), 7);
    writer.shutdown().unwrap();
}

#[test]
fn failed_background_job_does_not_kill_the_writer() {
    let db = Database::open_in_memory().unwrap();
    let writer = DbWriter::spawn(db, 4).unwrap();
    let client = writer.client();
    client
        .submit(|_conn| Err(StorageError::InvalidWindowLabel("boom".to_owned())))
        .unwrap();
    let value: i64 = client
        .call(|conn| Ok(conn.query_row("SELECT 1 + 1", [], |row| row.get(0))?))
        .unwrap();
    assert_eq!(value, 2);
    writer.shutdown().unwrap();
}
