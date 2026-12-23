-- 0004_pet_window.sql — allow persisted geometry for the desktop pet window.
-- SQLite cannot alter a CHECK constraint in place, so rebuild the table while
-- preserving the existing dashboard/widget geometry rows.
CREATE TABLE window_state_new (
    window_label TEXT PRIMARY KEY NOT NULL CHECK (window_label IN ('main', 'widget', 'pet')),
    x            INTEGER NOT NULL,
    y            INTEGER NOT NULL,
    width        INTEGER NOT NULL CHECK (width > 0),
    height       INTEGER NOT NULL CHECK (height > 0),
    monitor_name TEXT,
    scale_factor REAL NOT NULL CHECK (scale_factor > 0),
    updated_at   INTEGER NOT NULL
);

INSERT INTO window_state_new
    (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
SELECT window_label, x, y, width, height, monitor_name, scale_factor, updated_at
FROM window_state;

DROP TABLE window_state;
ALTER TABLE window_state_new RENAME TO window_state;
