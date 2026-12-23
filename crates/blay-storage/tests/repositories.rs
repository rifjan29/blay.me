use blay_core::model::theme::{ThemeId, DEFAULT_THEME_ID};
use blay_storage::repo::settings::{
    get_setting, get_string_setting, set_setting, THEME_ACTIVE_ID_KEY,
};
use blay_storage::repo::themes::{get_active_theme, get_theme, list_themes, set_active_theme};
use blay_storage::{Database, StorageError};
use rusqlite::params;
use serde_json::{json, Value};

fn theme_id(value: &str) -> ThemeId {
    value.parse().unwrap()
}

#[test]
fn seed_creates_twelve_builtin_themes_in_stable_order() {
    let db = Database::open_in_memory().unwrap();
    let themes = list_themes(db.conn()).unwrap();

    let ids: Vec<String> = themes.iter().map(|theme| theme.id.to_string()).collect();
    assert_eq!(
        ids,
        [
            "dark:glass",
            "dark:flat",
            "dark:clay",
            "light:glass",
            "light:flat",
            "light:clay",
            "neon:glass",
            "neon:flat",
            "neon:clay",
            "mono:flat",
            "soft:clay",
            "terminal:flat",
        ]
    );
    assert!(themes.iter().all(|theme| theme.is_builtin));
    assert_eq!(themes[6].name, "Neon Accent");
    assert_eq!(themes[9].name, "Mono");
    assert_eq!(themes[10].name, "Soft");
    assert_eq!(themes[11].name, "Terminal");

    let active = get_active_theme(db.conn()).unwrap();
    assert_eq!(active.id.to_string(), DEFAULT_THEME_ID);
    assert_eq!(active.name, "Dark Glass");
}

#[test]
fn active_theme_is_saved_in_settings_and_can_be_changed() {
    let db = Database::open_in_memory().unwrap();

    let saved = set_active_theme(db.conn(), theme_id("neon:clay"), 1_700_000_000).unwrap();
    assert_eq!(saved.id.to_string(), "neon:clay");
    assert_eq!(saved.name, "Neon Clay");

    assert_eq!(
        get_string_setting(db.conn(), THEME_ACTIVE_ID_KEY)
            .unwrap()
            .as_deref(),
        Some("neon:clay")
    );
    assert_eq!(
        get_active_theme(db.conn()).unwrap().id.to_string(),
        "neon:clay"
    );
}

#[test]
fn unknown_or_missing_theme_cannot_become_active() {
    let db = Database::open_in_memory().unwrap();
    db.conn()
        .execute("DELETE FROM themes WHERE id = 'light:flat'", [])
        .unwrap();

    let error = set_active_theme(db.conn(), theme_id("light:flat"), 1).unwrap_err();
    assert!(matches!(error, StorageError::ThemeNotFound(id) if id == "light:flat"));
    assert_eq!(
        get_active_theme(db.conn()).unwrap().id.to_string(),
        "dark:glass"
    );

    db.conn()
        .execute(
            "UPDATE settings SET value = '\"bogus:theme\"' WHERE key = ?1",
            params![THEME_ACTIVE_ID_KEY],
        )
        .unwrap();
    let error = get_active_theme(db.conn()).unwrap_err();
    assert!(matches!(error, StorageError::InvalidThemeId(id) if id == "bogus:theme"));
}

#[test]
fn theme_row_columns_must_match_the_id() {
    let db = Database::open_in_memory().unwrap();
    db.conn()
        .execute(
            "UPDATE themes SET color_theme = 'light' WHERE id = 'dark:glass'",
            [],
        )
        .unwrap();

    let error = get_theme(db.conn(), theme_id("dark:glass")).unwrap_err();
    assert!(matches!(error, StorageError::InvalidThemeId(_)));
}

#[test]
fn reopening_a_database_preserves_the_saved_theme() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("blay.db");

    {
        let db = Database::open(&path).unwrap();
        set_active_theme(db.conn(), theme_id("light:glass"), 1).unwrap();
    }

    let reopened = Database::open(&path).unwrap();
    assert_eq!(
        get_active_theme(reopened.conn()).unwrap().id.to_string(),
        "light:glass"
    );
    assert_eq!(list_themes(reopened.conn()).unwrap().len(), 12);
}

#[test]
fn settings_round_trip_json_scalars() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();

    assert_eq!(get_setting(conn, "widget.opacity").unwrap(), None);
    set_setting(conn, "widget.opacity", &json!(0.85), 10).unwrap();
    set_setting(conn, "widget.always_on_top", &json!(true), 11).unwrap();
    set_setting(conn, "ui.locale", &json!("en"), 12).unwrap();

    assert_eq!(
        get_setting(conn, "widget.opacity").unwrap(),
        Some(json!(0.85))
    );
    assert_eq!(
        get_setting(conn, "widget.always_on_top").unwrap(),
        Some(json!(true))
    );
    assert_eq!(
        get_string_setting(conn, "ui.locale").unwrap().as_deref(),
        Some("en")
    );

    let updated_at: i64 = conn
        .query_row(
            "SELECT updated_at FROM settings WHERE key = 'widget.opacity'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(updated_at, 10);
}

#[test]
fn settings_reject_non_scalars_bad_keys_and_corrupt_values() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();

    let object_error = set_setting(conn, "widget", &json!({ "opacity": 0.8 }), 1).unwrap_err();
    assert!(matches!(object_error, StorageError::InvalidSetting { .. }));

    let long_key = "x".repeat(129);
    for bad_key in ["", "has space", "line\nbreak", long_key.as_str()] {
        let error = set_setting(conn, bad_key, &Value::Bool(true), 1).unwrap_err();
        assert!(matches!(error, StorageError::InvalidSetting { .. }));
    }

    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES ('broken', '{not json', 1)",
        [],
    )
    .unwrap();
    let error = get_setting(conn, "broken").unwrap_err();
    assert!(matches!(error, StorageError::InvalidSetting { key, .. } if key == "broken"));
}

#[test]
fn companion_config_reminders_weather_workspaces_and_rich_notifications_round_trip() {
    use blay_core::model::companion::{
        ActivityMode, DailyReminder, DailyReminderKind, DeveloperWorkspace, NotificationPriority,
        ReminderScheduleType,
    };
    use blay_core::model::wellbeing::{NotificationAction, NotificationKind, NotificationSeverity};
    use blay_storage::repo::companion::{
        delete_daily_reminder, delete_developer_workspace, insert_rich_notification,
        list_daily_reminders, list_developer_workspaces, list_rich_notifications,
        load_companion_config, load_weather_cache, save_companion_config, save_weather_cache,
        snooze_daily_reminder, upsert_daily_reminder, upsert_developer_workspace, CachedWeatherRow,
    };

    let db = Database::open_in_memory().unwrap();
    let conn = db.conn();

    // Default reminders seeded automatically
    let seeded = list_daily_reminders(conn).unwrap();
    assert!(seeded.len() >= 7);

    // Config round-trip
    let mut cfg = load_companion_config(conn).unwrap();
    assert_eq!(cfg.activity_mode, ActivityMode::Santai);
    cfg.activity_mode = ActivityMode::Fokus;
    cfg.prayer.enabled = true;
    cfg.weather.location_name = "Bandung".to_owned();
    save_companion_config(conn, &cfg, 1_700_000_000).unwrap();
    let loaded = load_companion_config(conn).unwrap();
    assert_eq!(loaded.activity_mode, ActivityMode::Fokus);
    assert!(loaded.prayer.enabled);
    assert_eq!(loaded.weather.location_name, "Bandung");

    // Weather cache round-trip
    assert!(load_weather_cache(conn).unwrap().is_none());
    let row = CachedWeatherRow {
        location_name: "Bandung".to_owned(),
        latitude: -6.9175,
        longitude: 107.6191,
        source: "open-meteo".to_owned(),
        payload_json: "{\"temp\":24}".to_owned(),
        fetched_at: 1_700_000_123,
    };
    save_weather_cache(conn, &row).unwrap();
    assert_eq!(load_weather_cache(conn).unwrap(), Some(row));

    // Daily reminder CRUD & snooze
    let custom = DailyReminder {
        id: "custom_tea".to_owned(),
        kind: DailyReminderKind::Custom,
        title: "Teh sore".to_owned(),
        enabled: true,
        schedule_type: ReminderScheduleType::FixedTime,
        interval_min: None,
        time_hhmm: Some("16:00".to_owned()),
        days_mask: 127,
        sound_enabled: true,
        snoozed_until: None,
        last_triggered_at: None,
    };
    upsert_daily_reminder(conn, &custom, 1_700_000_200).unwrap();
    assert!(snooze_daily_reminder(conn, "custom_tea", 1_700_000_800, 1_700_000_200).unwrap());
    assert!(delete_daily_reminder(conn, "custom_tea").unwrap());

    // Developer workspaces CRUD
    let ws = DeveloperWorkspace {
        id: "ws_1".to_owned(),
        name: "blay.me".to_owned(),
        path: "/tmp/blay".to_owned(),
        dev_ports: vec![5173, 1420],
    };
    upsert_developer_workspace(conn, &ws, 1_700_000_300).unwrap();
    let workspaces = list_developer_workspaces(conn).unwrap();
    assert_eq!(workspaces, vec![ws]);
    assert!(delete_developer_workspace(conn, "ws_1").unwrap());

    // Rich notifications history
    let id = insert_rich_notification(
        conn,
        1_700_000_400,
        NotificationKind::Prayer,
        NotificationSeverity::Info,
        NotificationPriority::Important,
        Some("prayer_dhuhr"),
        Some("10 menit menuju Zuhur"),
        Some("Siapkan wudhu"),
        NotificationAction::Shown,
        None,
        1_700_000_400,
    )
    .unwrap();
    assert!(id > 0);
    let history = list_rich_notifications(conn, 10).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].kind, NotificationKind::Prayer);
    assert_eq!(history[0].priority, NotificationPriority::Important);
    assert_eq!(history[0].rule_id.as_deref(), Some("prayer_dhuhr"));
}
