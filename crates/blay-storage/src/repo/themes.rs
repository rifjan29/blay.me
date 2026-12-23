use blay_core::model::theme::{SurfaceStyle, Theme, ThemeColor, ThemeId};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use super::settings::{get_setting, set_setting, THEME_ACTIVE_ID_KEY, THEME_FOLLOW_SYSTEM_KEY};
use crate::error::StorageError;

fn row_to_theme(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<(String, String, String, String, i64)> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn map_theme_row(
    (id_text, name, color_text, surface_text, is_builtin): (String, String, String, String, i64),
) -> Result<Theme, StorageError> {
    let color = ThemeColor::parse(&color_text).ok_or_else(|| {
        StorageError::InvalidThemeId(format!("{id_text} (unknown color {color_text})"))
    })?;
    let surface = SurfaceStyle::parse(&surface_text).ok_or_else(|| {
        StorageError::InvalidThemeId(format!("{id_text} (unknown surface {surface_text})"))
    })?;
    let id = ThemeId::new(color, surface);
    if id.to_string() != id_text {
        return Err(StorageError::InvalidThemeId(format!(
            "{id_text} (columns are {color_text}:{surface_text})"
        )));
    }
    Ok(Theme {
        id,
        name,
        is_builtin: is_builtin != 0,
    })
}

const THEME_COLUMNS: &str = "id, name, color_theme, surface_style, is_builtin";

/// Lists themes in color-major, surface-minor order (dark glass, dark flat, …).
pub fn list_themes(conn: &Connection) -> Result<Vec<Theme>, StorageError> {
    let sql = format!(
        "SELECT {THEME_COLUMNS} FROM themes
         ORDER BY
            CASE color_theme
                WHEN 'dark' THEN 0
                WHEN 'light' THEN 1
                WHEN 'neon' THEN 2
                WHEN 'mono' THEN 3
                WHEN 'soft' THEN 4
                WHEN 'terminal' THEN 5
                ELSE 6
            END,
            CASE surface_style WHEN 'glass' THEN 0 WHEN 'flat' THEN 1 WHEN 'clay' THEN 2 ELSE 3 END,
            id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], row_to_theme)?;
    let mut themes = Vec::new();
    for row in rows {
        themes.push(map_theme_row(row?)?);
    }
    Ok(themes)
}

pub fn get_theme(conn: &Connection, id: ThemeId) -> Result<Option<Theme>, StorageError> {
    let sql = format!("SELECT {THEME_COLUMNS} FROM themes WHERE id = ?1");
    let row: Option<(String, String, String, String, i64)> = conn
        .query_row(&sql, params![id.to_string()], row_to_theme)
        .optional()?;
    row.map(map_theme_row).transpose()
}

pub fn get_active_theme(conn: &Connection) -> Result<Theme, StorageError> {
    let raw = get_setting(conn, THEME_ACTIVE_ID_KEY)?;
    let id_text = match raw {
        Some(Value::String(value)) => value,
        Some(_) => {
            return Err(StorageError::InvalidSetting {
                key: THEME_ACTIVE_ID_KEY.to_owned(),
                message: "expected a JSON string theme id".to_owned(),
            });
        }
        None => {
            return Err(StorageError::InvalidSetting {
                key: THEME_ACTIVE_ID_KEY.to_owned(),
                message: "active theme setting is missing".to_owned(),
            });
        }
    };
    let id: ThemeId = id_text
        .parse()
        .map_err(|_| StorageError::InvalidThemeId(id_text))?;
    get_theme(conn, id)?.ok_or_else(|| StorageError::ThemeNotFound(id.to_string()))
}

/// Validates that the theme exists, then saves it as the active theme.
pub fn set_active_theme(
    conn: &Connection,
    id: ThemeId,
    now_unix: i64,
) -> Result<Theme, StorageError> {
    let theme = get_theme(conn, id)?.ok_or_else(|| StorageError::ThemeNotFound(id.to_string()))?;
    set_setting(
        conn,
        THEME_ACTIVE_ID_KEY,
        &Value::String(id.to_string()),
        now_unix,
    )?;
    Ok(theme)
}

/// Saves the active theme and whether it follows the OS color preference.
/// Both rows are written in one transaction so a failure cannot leave the two
/// settings disagreeing.
pub fn set_theme_selection(
    conn: &Connection,
    id: ThemeId,
    follow_system: bool,
    now_unix: i64,
) -> Result<Theme, StorageError> {
    let theme = get_theme(conn, id)?.ok_or_else(|| StorageError::ThemeNotFound(id.to_string()))?;
    let transaction = conn.unchecked_transaction()?;
    set_setting(
        &transaction,
        THEME_ACTIVE_ID_KEY,
        &Value::String(id.to_string()),
        now_unix,
    )?;
    set_setting(
        &transaction,
        THEME_FOLLOW_SYSTEM_KEY,
        &Value::Bool(follow_system),
        now_unix,
    )?;
    transaction.commit()?;
    Ok(theme)
}
