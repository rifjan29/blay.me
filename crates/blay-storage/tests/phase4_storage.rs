//! Phase 4 storage integration tests: health persistence, explicit user data
//! deletions, and consistent SQLite backup/restore (ADR-0011, DATA-06, DATA-07,
//! DATA-11).

use std::fs;

use blay_core::model::settings::RetentionConfig;
use blay_core::model::settings::{parse_setting_update, SettingKey};
use blay_core::model::telemetry::MinuteSnapshot;
use blay_core::model::wellbeing::{NotificationAction, NotificationKind, NotificationSeverity};
use blay_core::time::local_day_bounds;
use blay_storage::repo::backup::{
    backup_file_name, create_backup, list_backups, prune_backups, restore_backup, validate_backup,
    BACKUP_PREFIX,
};
use blay_storage::repo::data_control::{
    delete_all_history, delete_metrics_history, delete_notification_history,
    last_critical_notification_ts,
};
use blay_storage::repo::metrics::{persist_health_evaluation, persist_minute, run_retention};
use blay_storage::repo::settings::{load_app_settings, save_setting_update};
use blay_storage::repo::themes::{get_active_theme, list_themes};
use blay_storage::{Database, DbWriter, StorageError};
use rusqlite::params;

const BASE_TS: i64 = 1_767_225_600; // 2026-01-01 00:00:00 UTC

fn snapshot_at(ts: i64, cpu: f64, score: Option<u8>) -> MinuteSnapshot {
    MinuteSnapshot {
        bucket_ts: ts,
        cpu_pct: Some(cpu),
        ram_used_bytes: Some(8 * 1024 * 1024 * 1024),
        ram_total_bytes: Some(16 * 1024 * 1024 * 1024),
        temp_c: Some(55.0),
        disk_used_bytes: Some(256 * 1024 * 1024 * 1024),
        disk_total_bytes: Some(512 * 1024 * 1024 * 1024),
        battery_pct: Some(80.0),
        health_score: score,
        health_coverage_pct: Some(100),
        ..MinuteSnapshot::default()
    }
}

fn count(conn: &rusqlite::Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn insert_notification(
    conn: &rusqlite::Connection,
    ts: i64,
    kind: NotificationKind,
    severity: NotificationSeverity,
    action: NotificationAction,
) -> i64 {
    blay_storage::repo::wellbeing::insert_notification_history(
        conn, ts, kind, severity, action, None, ts,
    )
    .unwrap()
}

#[test]
fn delete_metrics_history_clears_metrics_but_keeps_wellbeing_and_settings() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    persist_minute(conn, &snapshot_at(BASE_TS, 42.0, Some(80)), BASE_TS + 5).unwrap();
    conn.execute(
        "UPDATE daily_statistics SET active_seconds = 1234, updated_at = ?1",
        params![BASE_TS],
    )
    .unwrap();
    let update =
        parse_setting_update(SettingKey::NotificationsEnabled, &serde_json::json!(false)).unwrap();
    save_setting_update(conn, &update, BASE_TS).unwrap();
    insert_notification(
        conn,
        BASE_TS,
        NotificationKind::Break,
        NotificationSeverity::Info,
        NotificationAction::Shown,
    );

    let counts = delete_metrics_history(conn, BASE_TS + 100).unwrap();
    assert_eq!(counts.snapshots, 1);
    assert_eq!(counts.hourly, 1);
    assert_eq!(counts.daily, 0);
    assert_eq!(count(conn, "system_snapshots"), 0);
    assert_eq!(count(conn, "hourly_statistics"), 0);
    assert_eq!(count(conn, "notification_history"), 1);

    let (day_key, daily_active, avg_cpu, health_score, health_coverage): (
        String,
        i64,
        Option<f64>,
        Option<i64>,
        Option<i64>,
    ) = conn
        .query_row(
            "SELECT day_key, active_seconds, avg_cpu_pct, health_score_avg, health_coverage_pct
             FROM daily_statistics",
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
    let (expected_day, _, _) = local_day_bounds(BASE_TS);
    assert_eq!(day_key, expected_day);
    assert_eq!(daily_active, 1234);
    assert_eq!(avg_cpu, None);
    assert_eq!(health_score, None);
    assert_eq!(health_coverage, None);

    let settings = load_app_settings(conn).unwrap();
    assert!(!settings.notifications_enabled);
    assert_eq!(list_themes(conn).unwrap().len(), 12);
}

#[test]
fn delete_notification_history_counts_and_preserves_metrics() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    persist_minute(conn, &snapshot_at(BASE_TS, 40.0, Some(85)), BASE_TS + 5).unwrap();
    insert_notification(
        conn,
        BASE_TS,
        NotificationKind::System,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );
    insert_notification(
        conn,
        BASE_TS + 1,
        NotificationKind::Storage,
        NotificationSeverity::Warning,
        NotificationAction::Dismissed,
    );

    assert_eq!(delete_notification_history(conn).unwrap(), 2);
    assert_eq!(count(conn, "notification_history"), 0);
    assert_eq!(count(conn, "system_snapshots"), 1);
}

#[test]
fn delete_all_history_clears_every_history_table_but_keeps_configuration() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    persist_minute(conn, &snapshot_at(BASE_TS, 45.0, Some(78)), BASE_TS + 5).unwrap();
    insert_notification(
        conn,
        BASE_TS,
        NotificationKind::Thermal,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );
    blay_storage::repo::wellbeing::start_break_session(
        conn,
        BASE_TS,
        300,
        blay_core::model::wellbeing::BreakSource::Manual,
        BASE_TS,
    )
    .unwrap();
    blay_storage::repo::wellbeing::start_focus_session(conn, BASE_TS, BASE_TS).unwrap();
    conn.execute(
        "INSERT INTO activity_sessions (day_key, state, started_at, ended_at, duration_s, created_at)
         VALUES (?1, 'active', ?2, ?3, 60, ?2)",
        params!["2026-01-01", BASE_TS, BASE_TS + 60],
    )
    .unwrap();
    let update =
        parse_setting_update(SettingKey::DisplayMode, &serde_json::json!("tray_only")).unwrap();
    save_setting_update(conn, &update, BASE_TS).unwrap();

    let counts = delete_all_history(conn).unwrap();
    assert_eq!(counts.snapshots, 1);
    assert_eq!(counts.hourly, 1);
    assert_eq!(counts.daily, 1);
    assert_eq!(counts.activity_sessions, 1);
    assert_eq!(counts.break_sessions, 1);
    assert_eq!(counts.focus_sessions, 1);
    assert_eq!(counts.notifications, 1);
    for table in [
        "system_snapshots",
        "hourly_statistics",
        "daily_statistics",
        "activity_sessions",
        "break_sessions",
        "focus_sessions",
        "notification_history",
    ] {
        assert_eq!(count(conn, table), 0, "{table} should be empty");
    }
    assert_eq!(
        load_app_settings(conn).unwrap().display_mode,
        blay_core::model::settings::DisplayMode::TrayOnly
    );
    assert_eq!(get_active_theme(conn).unwrap().id.to_string(), "dark:glass");
    assert_eq!(count(conn, "themes"), 12);
}

#[test]
fn last_critical_notification_ts_filters_kind_severity_and_action() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    assert_eq!(
        last_critical_notification_ts(conn, "thermal").unwrap(),
        None
    );
    insert_notification(
        conn,
        BASE_TS + 100,
        NotificationKind::Thermal,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );
    // A newer warning and a newer dismissal never satisfy the Critical
    // delivery cooldown query.
    insert_notification(
        conn,
        BASE_TS + 500,
        NotificationKind::Thermal,
        NotificationSeverity::Warning,
        NotificationAction::Shown,
    );
    insert_notification(
        conn,
        BASE_TS + 900,
        NotificationKind::Thermal,
        NotificationSeverity::Critical,
        NotificationAction::Dismissed,
    );
    insert_notification(
        conn,
        BASE_TS + 1000,
        NotificationKind::Storage,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );

    assert_eq!(
        last_critical_notification_ts(conn, "thermal").unwrap(),
        Some(BASE_TS + 100)
    );
    assert_eq!(last_critical_notification_ts(conn, "system").unwrap(), None);
    assert_eq!(
        last_critical_notification_ts(conn, "storage").unwrap(),
        Some(BASE_TS + 1000)
    );
}

#[test]
fn health_evaluation_persists_on_latest_snapshot_and_daily_average() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();

    assert!(!persist_health_evaluation(conn, Some(80), 100, BASE_TS).unwrap());

    persist_minute(conn, &snapshot_at(BASE_TS, 40.0, None), BASE_TS + 5).unwrap();
    assert!(persist_health_evaluation(conn, Some(84), 100, BASE_TS + 10).unwrap());

    let (score, coverage): (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT health_score, health_coverage_pct FROM system_snapshots WHERE ts = ?1",
            params![BASE_TS],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(score, Some(84));
    assert_eq!(coverage, Some(100));

    let (daily_score, daily_coverage): (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT health_score_avg, health_coverage_pct FROM daily_statistics",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(daily_score, Some(84));
    assert_eq!(daily_coverage, Some(100));

    // Insufficient data persists NULL score with its real coverage instead of
    // a fake low score.
    assert!(persist_health_evaluation(conn, None, 45, BASE_TS + 20).unwrap());
    let (score, coverage): (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT health_score, health_coverage_pct FROM system_snapshots WHERE ts = ?1",
            params![BASE_TS],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(score, None);
    assert_eq!(coverage, Some(45));
    let (daily_score, daily_coverage): (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT health_score_avg, health_coverage_pct FROM daily_statistics",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(daily_score, None);
    assert_eq!(daily_coverage, Some(45));
}

#[test]
fn backup_create_validate_and_restore_round_trips_the_database() {
    let directory = tempfile::tempdir().unwrap();
    let backup_dir = directory.path().join("backups");
    let database = Database::open(directory.path().join("blay.db")).unwrap();
    let writer = DbWriter::spawn(database, 8).unwrap();
    let client = writer.client();

    client
        .call(move |conn| {
            persist_minute(conn, &snapshot_at(BASE_TS, 41.5, Some(79)), BASE_TS + 5)?;
            let update =
                parse_setting_update(SettingKey::WidgetOpacity, &serde_json::json!(0.81)).unwrap();
            save_setting_update(conn, &update, BASE_TS)?;
            Ok(())
        })
        .unwrap();

    let backup_path = backup_dir.join(backup_file_name(BASE_TS + 100));
    client
        .call({
            let backup_path = backup_path.clone();
            move |conn| create_backup(conn, &backup_path, BASE_TS + 100)
        })
        .unwrap();
    assert!(backup_path.exists());
    validate_backup(&backup_path).unwrap();
    assert_eq!(list_backups(&backup_dir), vec![backup_path.clone()]);

    // Mutate the live database after the backup.
    client.call(|conn| delete_all_history(conn)).unwrap();
    let cleared: i64 = client
        .call(|conn| {
            Ok(conn
                .query_row("SELECT COUNT(*) FROM system_snapshots", [], |row| {
                    row.get(0)
                })
                .unwrap())
        })
        .unwrap();
    assert_eq!(cleared, 0);

    client
        .call({
            let backup_path = backup_path.clone();
            move |conn| restore_backup(conn, &backup_path, BASE_TS + 200)
        })
        .unwrap();

    let (snapshots, cpu, opacity): (i64, Option<f64>, f64) = client
        .call(|conn| {
            let snapshots = conn.query_row("SELECT COUNT(*) FROM system_snapshots", [], |row| {
                row.get(0)
            })?;
            let cpu = conn
                .query_row("SELECT cpu_pct FROM system_snapshots", [], |row| row.get(0))
                .unwrap();
            let settings = load_app_settings(conn)?;
            Ok((snapshots, cpu, settings.widget_opacity))
        })
        .unwrap();
    assert_eq!(snapshots, 1);
    assert_eq!(cpu, Some(41.5));
    assert!((opacity - 0.81).abs() < f64::EPSILON);

    writer.shutdown().unwrap();
}

#[test]
fn corrupt_or_incomplete_backup_is_rejected_without_touching_live_data() {
    let directory = tempfile::tempdir().unwrap();
    let database = Database::open(directory.path().join("blay.db")).unwrap();
    let writer = DbWriter::spawn(database, 8).unwrap();
    let client = writer.client();
    client
        .call(|conn| persist_minute(conn, &snapshot_at(BASE_TS, 33.0, Some(90)), BASE_TS + 5))
        .unwrap();

    let corrupt = directory.path().join("blay-backup-corrupt.db");
    fs::write(&corrupt, b"not a sqlite database").unwrap();
    assert!(matches!(
        validate_backup(&corrupt),
        Err(StorageError::InvalidBackup(_))
    ));

    let incomplete = directory.path().join("blay-backup-incomplete.db");
    {
        let conn = rusqlite::Connection::open(&incomplete).unwrap();
        conn.execute("CREATE TABLE unrelated (id INTEGER)", [])
            .unwrap();
    }
    assert!(matches!(
        validate_backup(&incomplete),
        Err(StorageError::InvalidBackup(_))
    ));

    for path in [&corrupt, &incomplete] {
        let path = path.clone();
        let error = client
            .call(move |conn| restore_backup(conn, &path, BASE_TS + 50))
            .unwrap_err();
        assert!(matches!(error, StorageError::InvalidBackup(_)));
    }

    let (snapshots, cpu): (i64, Option<f64>) = client
        .call(|conn| {
            let snapshots = conn.query_row("SELECT COUNT(*) FROM system_snapshots", [], |row| {
                row.get(0)
            })?;
            let cpu = conn
                .query_row("SELECT cpu_pct FROM system_snapshots", [], |row| row.get(0))
                .unwrap();
            Ok((snapshots, cpu))
        })
        .unwrap();
    assert_eq!(snapshots, 1);
    assert_eq!(cpu, Some(33.0));

    writer.shutdown().unwrap();
}

#[test]
fn backup_listing_is_newest_first_and_pruning_keeps_latest_files() {
    let directory = tempfile::tempdir().unwrap();
    let backups = directory.path().join("backups");
    fs::create_dir_all(&backups).unwrap();
    let mut paths = Vec::new();
    for offset in [100_i64, 300, 200] {
        let path = backups.join(format!("{BACKUP_PREFIX}{offset}.db"));
        fs::write(&path, b"x").unwrap();
        paths.push(path);
    }
    // Unmanaged files in the same directory are ignored.
    fs::write(backups.join("notes.txt"), b"x").unwrap();

    let listed = list_backups(&backups);
    assert_eq!(listed.len(), 3);
    assert_eq!(
        listed[0].file_name().unwrap().to_str().unwrap(),
        "blay-backup-300.db"
    );
    assert_eq!(
        listed[1].file_name().unwrap().to_str().unwrap(),
        "blay-backup-200.db"
    );
    assert_eq!(
        listed[2].file_name().unwrap().to_str().unwrap(),
        "blay-backup-100.db"
    );

    let removed = prune_backups(&backups, 2);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("blay-backup-100.db"));
    assert_eq!(list_backups(&backups).len(), 2);
    assert!(backups.join("notes.txt").exists());
}

#[test]
fn retention_prunes_old_metrics_notifications_and_activity_by_configuration() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let now = BASE_TS + 40 * 86_400;
    persist_minute(conn, &snapshot_at(BASE_TS, 40.0, Some(80)), BASE_TS + 5).unwrap();
    insert_notification(
        conn,
        BASE_TS,
        NotificationKind::System,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );
    insert_notification(
        conn,
        now - 1_000,
        NotificationKind::System,
        NotificationSeverity::Critical,
        NotificationAction::Shown,
    );
    conn.execute(
        "INSERT INTO activity_sessions (day_key, state, started_at, ended_at, duration_s, created_at)
         VALUES (?1, 'active', ?2, ?3, 60, ?2)",
        params!["2025-01-01", BASE_TS, BASE_TS + 60],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO activity_sessions (day_key, state, started_at, ended_at, duration_s, created_at)
         VALUES (?1, 'active', ?2, ?3, 60, ?2)",
        params!["2026-01-01", now - 100, now - 40],
    )
    .unwrap();

    let retention = RetentionConfig {
        snapshots_days: 7,
        hourly_days: 30,
        daily_days: 30,
        notifications_days: 7,
        activity_sessions_days: 30,
    };
    let outcome = run_retention(conn, now, &retention).unwrap();
    assert_eq!(outcome.snapshots_deleted, 1);
    assert_eq!(outcome.hourly_deleted, 1);
    assert_eq!(outcome.notifications_deleted, 1);
    assert_eq!(outcome.activity_sessions_deleted, 1);
    assert_eq!(count(conn, "notification_history"), 1);
    assert_eq!(count(conn, "activity_sessions"), 1);
}
