-- 0003_companion_modules.sql — companion modules, themes (Mono/Soft/Terminal),
-- daily reminders, weather cache, developer workspaces, and expanded
-- notification intelligence history. Preserves all existing user data.

-- 1. Expand `themes.color_theme` CHECK constraint for Mono, Soft, Terminal.
CREATE TABLE themes_v3 (
    id            TEXT PRIMARY KEY NOT NULL,
    name          TEXT NOT NULL,
    color_theme   TEXT NOT NULL CHECK (color_theme IN ('dark', 'light', 'neon', 'mono', 'soft', 'terminal')),
    surface_style TEXT NOT NULL CHECK (surface_style IN ('glass', 'flat', 'clay')),
    is_builtin    INTEGER NOT NULL DEFAULT 1 CHECK (is_builtin IN (0, 1)),
    tokens_json   TEXT,
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL
);

INSERT INTO themes_v3 (id, name, color_theme, surface_style, is_builtin, tokens_json, created_at, updated_at)
SELECT id, name, color_theme, surface_style, is_builtin, tokens_json, created_at, updated_at
FROM themes;

DROP TABLE themes;
ALTER TABLE themes_v3 RENAME TO themes;

-- 2. Expand `notification_history` to support Blay Sense priorities, rule IDs,
-- deduplication, and companion module categories.
CREATE TABLE notification_history_v3 (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    ts           INTEGER NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN (
        'break', 'thermal', 'storage', 'battery', 'system',
        'weather', 'prayer', 'reminder', 'developer', 'focus'
    )),
    severity     TEXT NOT NULL CHECK (severity IN ('info', 'warning', 'critical')),
    priority     TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('critical', 'important', 'normal', 'low')),
    rule_id      TEXT,
    title        TEXT,
    body         TEXT,
    action       TEXT NOT NULL CHECK (action IN ('shown', 'snoozed', 'opened_relax', 'dismissed')),
    snooze_until INTEGER,
    created_at   INTEGER NOT NULL
);

INSERT INTO notification_history_v3 (id, ts, kind, severity, priority, rule_id, title, body, action, snooze_until, created_at)
SELECT
    id,
    ts,
    kind,
    severity,
    CASE severity
        WHEN 'critical' THEN 'critical'
        WHEN 'warning' THEN 'important'
        ELSE 'normal'
    END,
    NULL,
    NULL,
    NULL,
    action,
    snooze_until,
    created_at
FROM notification_history;

DROP TABLE notification_history;
ALTER TABLE notification_history_v3 RENAME TO notification_history;

CREATE INDEX idx_notification_history_ts
    ON notification_history (ts);
CREATE INDEX idx_notification_history_rule_ts
    ON notification_history (rule_id, ts);

-- 3. Structured local configuration store for companion modules (weather,
-- prayer, pomodoro, activity mode, notification intelligence, module visibility).
CREATE TABLE companion_state (
    key        TEXT PRIMARY KEY NOT NULL,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

-- 4. Local weather cache (single active row id = 1).
CREATE TABLE weather_cache (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    location_name TEXT NOT NULL,
    latitude      REAL NOT NULL,
    longitude     REAL NOT NULL,
    source        TEXT NOT NULL,
    payload_json  TEXT NOT NULL,
    fetched_at    INTEGER NOT NULL
);

-- 5. Daily life reminders (water, meal, break, stretch, sleep, work start/end, custom).
CREATE TABLE daily_reminders (
    id                TEXT PRIMARY KEY NOT NULL,
    kind              TEXT NOT NULL CHECK (kind IN (
        'water', 'meal', 'break', 'stretch', 'sleep', 'work_start', 'work_end', 'custom'
    )),
    title             TEXT NOT NULL,
    enabled           INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    schedule_type     TEXT NOT NULL CHECK (schedule_type IN ('interval', 'fixed_time')),
    interval_min      INTEGER CHECK (interval_min IS NULL OR interval_min >= 5),
    time_hhmm         TEXT,
    days_mask         INTEGER NOT NULL DEFAULT 127 CHECK (days_mask >= 0 AND days_mask <= 127),
    sound_enabled     INTEGER NOT NULL DEFAULT 1 CHECK (sound_enabled IN (0, 1)),
    snoozed_until     INTEGER,
    last_triggered_at INTEGER,
    created_at        INTEGER NOT NULL,
    updated_at        INTEGER NOT NULL
);

-- 6. Developer companion registered local workspaces.
CREATE TABLE developer_workspaces (
    id             TEXT PRIMARY KEY NOT NULL,
    name           TEXT NOT NULL,
    path           TEXT NOT NULL UNIQUE,
    dev_ports_json TEXT NOT NULL DEFAULT '[]',
    created_at     INTEGER NOT NULL
);
