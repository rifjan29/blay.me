use blay_core::model::theme::{Theme, DEFAULT_THEME_ID};
use rusqlite::{params, Connection};

use crate::error::StorageError;
use crate::repo::settings::{THEME_ACTIVE_ID_KEY, THEME_FOLLOW_SYSTEM_KEY};

/// Idempotently inserts/updates the nine built-in theme rows and the default
/// active-theme setting. A user's saved active theme is never overwritten.
pub fn seed_builtin_data(conn: &Connection, now_unix: i64) -> Result<(), StorageError> {
    for theme in Theme::builtins() {
        conn.execute(
            "INSERT INTO themes
                (id, name, color_theme, surface_style, is_builtin, tokens_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 1, NULL, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                color_theme = excluded.color_theme,
                surface_style = excluded.surface_style,
                is_builtin = 1,
                updated_at = excluded.updated_at
             WHERE themes.is_builtin = 1",
            params![
                theme.id.to_string(),
                theme.name,
                theme.id.color().as_str(),
                theme.id.surface().as_str(),
                now_unix,
            ],
        )?;
    }

    let default_value = serde_json::to_string(DEFAULT_THEME_ID)?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)",
        params![THEME_ACTIVE_ID_KEY, default_value, now_unix],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value, updated_at) VALUES (?1, 'false', ?2)",
        params![THEME_FOLLOW_SYSTEM_KEY, now_unix],
    )?;

    crate::repo::companion::seed_default_reminders(conn, now_unix)?;

    Ok(())
}
