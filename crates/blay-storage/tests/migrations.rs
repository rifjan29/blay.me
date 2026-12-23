use blay_storage::migrator::{apply, latest_applied, Migration, MIGRATIONS};
use blay_storage::{Database, StorageError};
use rusqlite::{params, Connection};

fn table_names(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

fn index_names(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND name LIKE 'idx_%' ORDER BY name")
        .unwrap();
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

fn table_exists(conn: &Connection, table: &str) -> bool {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )
        .unwrap();
    count == 1
}

#[test]
fn fresh_database_contains_every_planned_table_and_index() {
    let db = Database::open_in_memory().unwrap();
    let tables = table_names(db.conn());
    assert_eq!(
        tables,
        [
            "activity_sessions",
            "break_sessions",
            "companion_state",
            "daily_reminders",
            "daily_statistics",
            "developer_workspaces",
            "focus_sessions",
            "hourly_statistics",
            "notification_history",
            "schema_migrations",
            "settings",
            "system_snapshots",
            "themes",
            "weather_cache",
            "window_state",
        ]
    );

    let indexes = index_names(db.conn());
    assert_eq!(
        indexes,
        [
            "idx_activity_sessions_day_started",
            "idx_activity_sessions_started",
            "idx_break_sessions_started",
            "idx_focus_sessions_started",
            "idx_notification_history_rule_ts",
            "idx_notification_history_ts",
        ]
    );
    assert_eq!(db.schema_version().unwrap(), 4);
}

#[test]
fn unavailable_metric_columns_are_nullable_and_never_default_to_zero() {
    let db = Database::open_in_memory().unwrap();
    db.conn()
        .execute(
            "INSERT INTO system_snapshots (ts, created_at) VALUES (?1, ?2)",
            params![1_700_000_000_i64, 1_700_000_000_i64],
        )
        .unwrap();

    let (cpu, ram, temp, battery): (Option<f64>, Option<i64>, Option<f64>, Option<f64>) = db
        .conn()
        .query_row(
            "SELECT cpu_pct, ram_used_bytes, temp_c, battery_pct FROM system_snapshots WHERE ts = ?1",
            params![1_700_000_000_i64],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!((cpu, ram, temp, battery), (None, None, None, None));

    // A second snapshot in the same minute bucket must be rejected.
    let duplicate = db.conn().execute(
        "INSERT INTO system_snapshots (ts, created_at) VALUES (?1, ?2)",
        params![1_700_000_000_i64, 1_700_000_001_i64],
    );
    assert!(duplicate.is_err());
}

#[test]
fn schema_constraints_reject_invalid_rows() {
    let db = Database::open_in_memory().unwrap();

    let bad_day = db.conn().execute(
        "INSERT INTO daily_statistics (day_key, updated_at) VALUES ('2026-1-1', 0)",
        [],
    );
    assert!(bad_day.is_err());

    let bad_session = db.conn().execute(
        "INSERT INTO activity_sessions (day_key, state, started_at, ended_at, duration_s, created_at)
         VALUES ('2026-12-18', 'active', 100, 90, 0, 100)",
        [],
    );
    assert!(bad_session.is_err());

    let bad_state = db.conn().execute(
        "INSERT INTO activity_sessions (day_key, state, started_at, ended_at, duration_s, created_at)
         VALUES ('2026-12-18', 'gaming', 90, 100, 10, 100)",
        [],
    );
    assert!(bad_state.is_err());

    let bad_break = db.conn().execute(
        "INSERT INTO break_sessions (started_at, planned_seconds, status, source, created_at)
         VALUES (100, 300, 'paused', 'manual', 100)",
        [],
    );
    assert!(bad_break.is_err());

    let valid_day = db.conn().execute(
        "INSERT INTO daily_statistics (day_key, updated_at) VALUES ('2026-12-18', 1)",
        [],
    );
    assert!(valid_day.is_ok());
}

#[test]
fn applying_migrations_twice_is_idempotent() {
    let mut conn = Connection::open_in_memory().unwrap();
    assert_eq!(apply(&mut conn, MIGRATIONS).unwrap(), vec![1, 2, 3, 4]);
    assert_eq!(latest_applied(&conn).unwrap(), 4);

    assert!(apply(&mut conn, MIGRATIONS).unwrap().is_empty());
    assert_eq!(latest_applied(&conn).unwrap(), 4);
}

#[test]
fn pending_incremental_migrations_apply_in_order() {
    const V2: Migration = Migration::new(
        2,
        "add notes",
        "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);",
    );

    let mut conn = Connection::open_in_memory().unwrap();
    assert_eq!(apply(&mut conn, &MIGRATIONS[..1]).unwrap(), vec![1]);
    assert_eq!(apply(&mut conn, &[MIGRATIONS[0], V2]).unwrap(), vec![2]);

    let note_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(note_count, 0);
    assert_eq!(latest_applied(&conn).unwrap(), 2);

    let mut versions = Vec::new();
    let mut statement = conn
        .prepare("SELECT version FROM schema_migrations ORDER BY version")
        .unwrap();
    let rows = statement.query_map([], |row| row.get::<_, i64>(0)).unwrap();
    for row in rows {
        versions.push(row.unwrap());
    }
    assert_eq!(versions, [1, 2]);
}

#[test]
fn failed_migration_rolls_back_every_statement_and_version() {
    const V2_BAD: Migration = Migration::new(
        2,
        "broken migration",
        "CREATE TABLE should_rollback (id INTEGER PRIMARY KEY);
         INSERT INTO table_that_does_not_exist (value) VALUES (1);",
    );

    let mut conn = Connection::open_in_memory().unwrap();
    assert_eq!(apply(&mut conn, &MIGRATIONS[..1]).unwrap(), vec![1]);

    let error = apply(&mut conn, &[MIGRATIONS[0], V2_BAD]).unwrap_err();
    assert!(matches!(error, StorageError::Migration { version: 2, .. }));
    assert_eq!(latest_applied(&conn).unwrap(), 1);
    assert!(!table_exists(&conn, "should_rollback"));
}

#[test]
fn migrations_are_not_applied_when_definition_order_is_invalid() {
    const V1: Migration = Migration::new(1, "one", "CREATE TABLE a (id INTEGER);");
    const V2: Migration = Migration::new(2, "two", "CREATE TABLE b (id INTEGER);");

    let mut conn = Connection::open_in_memory().unwrap();
    let error = apply(&mut conn, &[V2, V1]).unwrap_err();
    assert!(matches!(error, StorageError::MigrationDefinition(_)));
    assert!(!table_exists(&conn, "a"));
    assert!(!table_exists(&conn, "b"));
}

#[test]
fn a_newer_schema_from_a_future_build_is_rejected() {
    let mut conn = Connection::open_in_memory().unwrap();
    apply(&mut conn, MIGRATIONS).unwrap();
    conn.execute(
        "INSERT INTO schema_migrations (version, applied_at, description) VALUES (999, 0, 'future')",
        [],
    )
    .unwrap();

    let error = apply(&mut conn, MIGRATIONS).unwrap_err();
    assert!(matches!(
        error,
        StorageError::SchemaTooNew {
            found: 999,
            supported: 4
        }
    ));
}

#[test]
fn file_database_uses_wal_pragmas_and_keeps_changes_across_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("blay.db");

    {
        let db = Database::open(&path).unwrap();
        let journal_mode: String = db
            .conn()
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();
        assert_eq!(journal_mode.to_lowercase(), "wal");

        let synchronous: i64 = db
            .conn()
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .unwrap();
        assert_eq!(synchronous, 1, "NORMAL synchronous mode");

        let foreign_keys: i64 = db
            .conn()
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);

        blay_storage::repo::themes::set_active_theme(
            db.conn(),
            "light:flat".parse().unwrap(),
            1_700_000_000,
        )
        .unwrap();
    }

    let reopened = Database::open(&path).unwrap();
    let active = blay_storage::repo::themes::get_active_theme(reopened.conn()).unwrap();
    assert_eq!(active.id.to_string(), "light:flat");
    assert_eq!(active.name, "Light Flat");
}

#[test]
fn existing_v1_database_upgrades_to_v2_without_losing_data() {
    let mut conn = Connection::open_in_memory().unwrap();
    assert_eq!(apply(&mut conn, &MIGRATIONS[..1]).unwrap(), vec![1]);
    assert_eq!(latest_applied(&conn).unwrap(), 1);
    assert!(!table_exists(&conn, "window_state"));
    conn.execute(
        "INSERT INTO themes (id, name, color_theme, surface_style, is_builtin, tokens_json, created_at, updated_at)
         VALUES ('dark:glass', 'Dark Glass', 'dark', 'glass', 1, NULL, 1, 1)",
        [],
    )
    .unwrap();

    assert_eq!(apply(&mut conn, MIGRATIONS).unwrap(), vec![2, 3, 4]);
    assert_eq!(latest_applied(&conn).unwrap(), 4);
    assert!(table_exists(&conn, "window_state"));
    assert!(table_exists(&conn, "companion_state"));
    assert!(table_exists(&conn, "daily_reminders"));
    assert!(table_exists(&conn, "weather_cache"));
    assert!(table_exists(&conn, "developer_workspaces"));
    let theme_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM themes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(theme_count, 1);
}

#[test]
fn window_state_schema_enforces_labels_and_positive_dimensions() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();
    let good = conn.execute(
        "INSERT INTO window_state (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
         VALUES ('widget', 10, 20, 475, 92, 'eDP-1', 1.0, 1)",
        [],
    );
    assert!(good.is_ok());
    let pet = conn.execute(
        "INSERT INTO window_state (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
         VALUES ('pet', 10, 20, 128, 128, NULL, 1.0, 1)",
        [],
    );
    assert!(pet.is_ok());
    let bad_label = conn.execute(
        "INSERT INTO window_state (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
         VALUES ('relax', 0, 0, 100, 100, NULL, 1.0, 1)",
        [],
    );
    assert!(bad_label.is_err());
    let bad_size = conn.execute(
        "INSERT INTO window_state (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
         VALUES ('main', 0, 0, 0, 100, NULL, 1.0, 1)",
        [],
    );
    assert!(bad_size.is_err());
    let bad_scale = conn.execute(
        "UPDATE window_state SET scale_factor = 0 WHERE window_label = 'widget'",
        [],
    );
    assert!(bad_scale.is_err());
}
