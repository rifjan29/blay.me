-- 0001_init.sql — initial blay.me schema.
-- Applied inside a transaction by blay_storage::migrator.
-- NULL metric columns mean "unavailable / not measured"; never write 0 as a
-- substitute for an unavailable sensor. Raw timestamps are Unix seconds.

CREATE TABLE settings (
    key        TEXT PRIMARY KEY NOT NULL,
    value      TEXT NOT NULL,              -- JSON scalar or object
    updated_at INTEGER NOT NULL
);

CREATE TABLE themes (
    id            TEXT PRIMARY KEY NOT NULL, -- "<color>:<surface>", e.g. dark:glass
    name          TEXT NOT NULL,
    color_theme   TEXT NOT NULL CHECK (color_theme IN ('dark', 'light', 'neon')),
    surface_style TEXT NOT NULL CHECK (surface_style IN ('glass', 'flat', 'clay')),
    is_builtin    INTEGER NOT NULL DEFAULT 1 CHECK (is_builtin IN (0, 1)),
    tokens_json   TEXT,                      -- reserved for future custom themes
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL
);

CREATE TABLE system_snapshots (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    ts                  INTEGER NOT NULL UNIQUE, -- start of the 1-minute bucket
    cpu_pct             REAL,
    cpu_freq_mhz        REAL,
    ram_used_bytes      INTEGER,
    ram_total_bytes     INTEGER,
    swap_used_bytes     INTEGER,
    swap_total_bytes    INTEGER,
    gpu_pct             REAL,
    gpu_temp_c          REAL,
    temp_c              REAL,
    fan_rpm             INTEGER,
    disk_used_bytes     INTEGER,
    disk_total_bytes    INTEGER,
    battery_pct         REAL,
    battery_charging    INTEGER CHECK (battery_charging IS NULL OR battery_charging IN (0, 1)),
    battery_health_pct  REAL,
    battery_power_w     REAL,
    net_rx_bps          INTEGER,
    net_tx_bps          INTEGER,
    uptime_s            INTEGER,
    health_score        INTEGER,
    health_coverage_pct INTEGER,
    extra_json          TEXT,                -- peaks, sensor availability reasons
    created_at          INTEGER NOT NULL
);

CREATE TABLE hourly_statistics (
    ts_hour         INTEGER PRIMARY KEY NOT NULL, -- Unix seconds at hour start
    avg_cpu_pct     REAL,
    avg_ram_used_bytes REAL,
    max_temp_c      REAL,
    avg_battery_pct REAL,
    avg_net_rx_bps  REAL,
    avg_net_tx_bps  REAL,
    sample_count    INTEGER NOT NULL CHECK (sample_count >= 0),
    created_at      INTEGER NOT NULL
);

CREATE TABLE daily_statistics (
    day_key             TEXT PRIMARY KEY NOT NULL CHECK (length(day_key) = 10), -- YYYY-MM-DD local
    active_seconds      INTEGER NOT NULL DEFAULT 0 CHECK (active_seconds >= 0),
    idle_seconds        INTEGER NOT NULL DEFAULT 0 CHECK (idle_seconds >= 0),
    locked_seconds      INTEGER NOT NULL DEFAULT 0 CHECK (locked_seconds >= 0),
    focus_seconds       INTEGER NOT NULL DEFAULT 0 CHECK (focus_seconds >= 0),
    break_seconds       INTEGER NOT NULL DEFAULT 0 CHECK (break_seconds >= 0),
    breaks_completed    INTEGER NOT NULL DEFAULT 0 CHECK (breaks_completed >= 0),
    avg_cpu_pct         REAL,
    avg_ram_pct         REAL,
    max_temp_c          REAL,
    min_battery_pct     REAL,
    health_score_avg    INTEGER,
    health_coverage_pct INTEGER,
    updated_at          INTEGER NOT NULL
);

CREATE TABLE activity_sessions (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    day_key    TEXT NOT NULL CHECK (length(day_key) = 10),
    state      TEXT NOT NULL CHECK (state IN ('active', 'idle', 'locked', 'asleep')),
    started_at INTEGER NOT NULL,
    ended_at   INTEGER NOT NULL,
    duration_s INTEGER NOT NULL CHECK (duration_s >= 0),
    created_at INTEGER NOT NULL,
    CHECK (ended_at >= started_at)
);

CREATE INDEX idx_activity_sessions_day_started
    ON activity_sessions (day_key, started_at);
CREATE INDEX idx_activity_sessions_started
    ON activity_sessions (started_at);

CREATE TABLE break_sessions (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at       INTEGER NOT NULL,
    ended_at         INTEGER,
    planned_seconds  INTEGER NOT NULL CHECK (planned_seconds >= 0),
    actual_seconds   INTEGER CHECK (actual_seconds IS NULL OR actual_seconds >= 0),
    status           TEXT NOT NULL CHECK (status IN ('in_progress', 'completed', 'skipped', 'snoozed', 'interrupted')),
    source           TEXT NOT NULL CHECK (source IN ('reminder', 'manual')),
    created_at       INTEGER NOT NULL,
    CHECK (ended_at IS NULL OR ended_at >= started_at)
);

CREATE INDEX idx_break_sessions_started
    ON break_sessions (started_at);

CREATE TABLE focus_sessions (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at     INTEGER NOT NULL,
    ended_at       INTEGER,
    active_seconds INTEGER NOT NULL DEFAULT 0 CHECK (active_seconds >= 0),
    status         TEXT NOT NULL CHECK (status IN ('in_progress', 'completed', 'cancelled', 'interrupted')),
    created_at     INTEGER NOT NULL,
    CHECK (ended_at IS NULL OR ended_at >= started_at)
);

CREATE INDEX idx_focus_sessions_started
    ON focus_sessions (started_at);

CREATE TABLE notification_history (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    ts           INTEGER NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN ('break', 'thermal', 'storage', 'battery', 'system')),
    severity     TEXT NOT NULL CHECK (severity IN ('info', 'warning', 'critical')),
    action       TEXT NOT NULL CHECK (action IN ('shown', 'snoozed', 'opened_relax', 'dismissed')),
    snooze_until INTEGER,
    created_at   INTEGER NOT NULL
);

CREATE INDEX idx_notification_history_ts
    ON notification_history (ts);
