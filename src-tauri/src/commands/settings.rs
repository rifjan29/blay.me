//! Settings commands: get_settings, update_setting, set_theme_selection, and
//! get_theme_follows_system.

use blay_core::model::settings::{parse_setting_update, SettingKey};
use blay_core::model::theme::ThemeId;
use blay_core::time::unix_now;
use blay_core::WindowKind;
use blay_storage::repo::settings::theme_follows_system as read_theme_follows_system;
use blay_storage::repo::themes::set_theme_selection as persist_theme_selection;
use tauri::{AppHandle, Emitter, State, WebviewWindow};

use crate::app_state::AppState;
use crate::commands::theme::parse_theme_id;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{SettingUpdateInput, SettingsDto, ThemeSelectionDto, ThemeSelectionInput};
use crate::ipc::error::AppError;
use crate::settings_service;

/// Returns the current validated settings from the in-memory cache.
#[tauri::command]
pub fn get_settings(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<SettingsDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    Ok(SettingsDto::from(&state.settings()))
}

/// Fully validates and persists one setting. Returns the updated settings.
#[tauri::command]
pub fn update_setting(
    app: AppHandle,
    window: WebviewWindow,
    input: SettingUpdateInput,
) -> Result<SettingsDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;

    let key = SettingKey::parse_wire(&input.key)
        .ok_or_else(|| AppError::validation("Unknown setting key."))?;
    let update = parse_setting_update(key, &input.value)
        .map_err(|error| AppError::validation(error.message))?;
    settings_service::apply_setting_update(&app, update)
}

/// Atomically persists the selected theme and whether it follows the OS color
/// preference. Broadcasts `theme:selection_changed`.
#[tauri::command]
pub fn set_theme_selection(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    input: ThemeSelectionInput,
) -> Result<ThemeSelectionDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;

    let theme_id = parse_theme_id(&input.theme_id)?;
    let follows_system = input.follow_system;
    let theme = state
        .db_client()
        .call(move |conn| persist_theme_selection(conn, theme_id, follows_system, unix_now()))
        .map_err(AppError::from_storage)?;

    let selection = ThemeSelectionDto::new(&theme, follows_system);
    if let Err(error) = app.emit("theme:selection_changed", &selection) {
        tracing::warn!(error = %error, "could not broadcast theme selection");
    }
    Ok(selection)
}

/// Returns whether the active theme follows the OS color preference.
#[tauri::command]
pub fn get_theme_follows_system(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    state
        .db_client()
        .call(|conn| read_theme_follows_system(conn))
        .map_err(AppError::from_storage)
}

// Re-exported helper for callers that parse theme ids alongside settings.
pub fn parse_theme_selection_id(value: &str) -> Result<ThemeId, AppError> {
    parse_theme_id(value)
}
