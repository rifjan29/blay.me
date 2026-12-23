//! Theme command: persists a manual theme selection (leaving System-follow
//! mode) and broadcasts `theme:selection_changed`.

use blay_core::model::theme::ThemeId;
use blay_core::time::unix_now;
use blay_core::WindowKind;
use blay_storage::repo::themes::set_theme_selection as persist_theme_selection;
use tauri::{AppHandle, Emitter, State, WebviewWindow};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{SetThemeInput, ThemeDto, ThemeSelectionDto};
use crate::ipc::error::AppError;

/// Parses a theme id from untrusted input with length and enum validation.
pub fn parse_theme_id(value: &str) -> Result<ThemeId, AppError> {
    if value.is_empty() || value.len() > 64 {
        return Err(AppError::validation("Theme id is not valid."));
    }
    value
        .parse::<ThemeId>()
        .map_err(|_| AppError::validation("Unknown theme id."))
}

/// Persists the active theme as a manual selection and returns its DTO.
#[tauri::command]
pub fn set_theme(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    input: SetThemeInput,
) -> Result<ThemeDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;

    let theme_id = parse_theme_id(&input.theme_id)?;
    let theme = state
        .db_client()
        .call(move |conn| persist_theme_selection(conn, theme_id, false, unix_now()))
        .map_err(AppError::from_storage)?;

    let selection = ThemeSelectionDto::new(&theme, false);
    if let Err(error) = app.emit("theme:selection_changed", &selection) {
        tracing::warn!(error = %error, "could not broadcast theme selection");
    }
    tracing::info!(theme = %theme.id, "active theme updated");
    Ok(ThemeDto::from(&theme))
}
