use blay_core::model::window::SavedWindowState;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::StorageError;

fn validate_label(label: &str) -> Result<(), StorageError> {
    match label {
        "main" | "widget" | "pet" => Ok(()),
        other => Err(StorageError::InvalidWindowLabel(other.to_owned())),
    }
}

fn validate_state(state: &SavedWindowState) -> Result<(), StorageError> {
    if state.width == 0 || state.height == 0 {
        return Err(StorageError::InvalidWindowState(
            "width and height must be positive".to_owned(),
        ));
    }
    if !state.scale_factor.is_finite() || state.scale_factor <= 0.0 {
        return Err(StorageError::InvalidWindowState(
            "scale factor must be finite and positive".to_owned(),
        ));
    }
    Ok(())
}

/// Reads the last saved geometry for `main`, `widget`, or `pet`.
pub fn get_window_state(
    conn: &Connection,
    label: &str,
) -> Result<Option<SavedWindowState>, StorageError> {
    validate_label(label)?;
    let row = conn
        .query_row(
            "SELECT x, y, width, height, monitor_name, scale_factor
             FROM window_state WHERE window_label = ?1",
            params![label],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, f64>(5)?,
                ))
            },
        )
        .optional()?;

    let Some((x, y, width, height, monitor_name, scale_factor)) = row else {
        return Ok(None);
    };
    let width = u32::try_from(width)
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| StorageError::InvalidWindowState("stored width is invalid".to_owned()))?;
    let height = u32::try_from(height)
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| StorageError::InvalidWindowState("stored height is invalid".to_owned()))?;
    let x = i32::try_from(x)
        .map_err(|_| StorageError::InvalidWindowState("stored x is out of range".to_owned()))?;
    let y = i32::try_from(y)
        .map_err(|_| StorageError::InvalidWindowState("stored y is out of range".to_owned()))?;
    Ok(Some(SavedWindowState {
        x,
        y,
        width,
        height,
        monitor_name,
        scale_factor,
    }))
}

/// Inserts or updates the saved geometry for `main`, `widget`, or `pet`.
pub fn save_window_state(
    conn: &Connection,
    label: &str,
    state: &SavedWindowState,
    now: i64,
) -> Result<(), StorageError> {
    validate_label(label)?;
    validate_state(state)?;
    conn.execute(
        "INSERT INTO window_state
            (window_label, x, y, width, height, monitor_name, scale_factor, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(window_label) DO UPDATE SET
            x = excluded.x,
            y = excluded.y,
            width = excluded.width,
            height = excluded.height,
            monitor_name = excluded.monitor_name,
            scale_factor = excluded.scale_factor,
            updated_at = excluded.updated_at",
        params![
            label,
            i64::from(state.x),
            i64::from(state.y),
            i64::from(state.width),
            i64::from(state.height),
            state.monitor_name,
            state.scale_factor,
            now,
        ],
    )?;
    Ok(())
}
