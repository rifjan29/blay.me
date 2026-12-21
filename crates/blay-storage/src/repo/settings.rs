use blay_core::model::settings::{parse_setting_update, AppSettings, SettingKey, SettingUpdate};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use crate::error::StorageError;

/// Setting key holding the active theme id as a JSON string.
pub const THEME_ACTIVE_ID_KEY: &str = "theme.active_id";

/// Setting key holding whether the effective theme follows the OS color
/// preference (`true` → dark:glass/light:glass resolved by the UI).
pub const THEME_FOLLOW_SYSTEM_KEY: &str = "theme.follow_system";

/// Keys are short ASCII-ish identifiers. Rejecting unknown shapes keeps the
/// settings table tidy and prevents accidental newline/control characters.
fn validate_key(key: &str) -> Result<(), StorageError> {
    let valid = !key.is_empty()
        && key.len() <= 128
        && key.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        });
    if valid {
        Ok(())
    } else {
        Err(StorageError::InvalidSetting {
            key: key.to_owned(),
            message: "key must be 1..=128 characters of [A-Za-z0-9._-]".to_owned(),
        })
    }
}

/// Reads a JSON setting. A missing key is `None`; malformed stored JSON is an
/// explicit error instead of being silently replaced.
pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<Value>, StorageError> {
    validate_key(key)?;
    let raw: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;

    match raw {
        None => Ok(None),
        Some(encoded) => {
            serde_json::from_str(&encoded)
                .map(Some)
                .map_err(|error| StorageError::InvalidSetting {
                    key: key.to_owned(),
                    message: format!("stored value is not valid JSON: {error}"),
                })
        }
    }
}

/// Upserts a scalar JSON setting value (`string`, `number`, or `boolean`).
pub fn set_setting(
    conn: &Connection,
    key: &str,
    value: &Value,
    now_unix: i64,
) -> Result<(), StorageError> {
    validate_key(key)?;
    if !(value.is_string() || value.is_number() || value.is_boolean()) {
        return Err(StorageError::InvalidSetting {
            key: key.to_owned(),
            message: "setting values must be JSON scalars (string, number, or boolean)".to_owned(),
        });
    }
    let encoded = serde_json::to_string(value)?;
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        params![key, encoded, now_unix],
    )?;
    Ok(())
}

/// Convenience helper for string settings.
pub fn get_string_setting(conn: &Connection, key: &str) -> Result<Option<String>, StorageError> {
    match get_setting(conn, key)? {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value)),
        Some(_) => Err(StorageError::InvalidSetting {
            key: key.to_owned(),
            message: "expected a JSON string".to_owned(),
        }),
    }
}

/// Loads every validated application setting, falling back to its default when
/// a row is missing or was corrupted outside the app. Validation on write keeps
/// stored values canonical; a manually edited bad value must not prevent boot.
pub fn load_app_settings(conn: &Connection) -> Result<AppSettings, StorageError> {
    let mut settings = AppSettings::default();
    for key in SettingKey::ALL {
        let Some(value) = get_setting(conn, key.storage_key())? else {
            continue;
        };
        if let Ok(update) = parse_setting_update(key, &value) {
            settings.apply(&update);
        }
    }
    Ok(settings)
}

/// Persists one already-validated setting update.
pub fn save_setting_update(
    conn: &Connection,
    update: &SettingUpdate,
    now_unix: i64,
) -> Result<(), StorageError> {
    set_setting(conn, update.storage_key(), &update.to_json(), now_unix)
}

/// Reads the stored theme-follow-system flag (defaults to `false`).
pub fn theme_follows_system(conn: &Connection) -> Result<bool, StorageError> {
    match get_setting(conn, THEME_FOLLOW_SYSTEM_KEY)? {
        None => Ok(false),
        Some(Value::Bool(value)) => Ok(value),
        Some(_) => Ok(false),
    }
}
