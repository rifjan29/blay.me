-- 0002_window_state.sql — persisted window geometry for the dashboard and
-- floating widget (CORE-05, WIDGET-02/03/08). Coordinates are physical pixels
-- captured from the OS at save time; scale_factor and monitor_name let the
-- Rust geometry resolver re-normalize logical size on DPI/monitor changes.
CREATE TABLE window_state (
    window_label TEXT PRIMARY KEY NOT NULL CHECK (window_label IN ('main', 'widget')),
    x            INTEGER NOT NULL,
    y            INTEGER NOT NULL,
    width        INTEGER NOT NULL CHECK (width > 0),
    height       INTEGER NOT NULL CHECK (height > 0),
    monitor_name TEXT,
    scale_factor REAL NOT NULL CHECK (scale_factor > 0),
    updated_at   INTEGER NOT NULL
);
