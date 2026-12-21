//! Notification command: test_notification.

use blay_core::WindowKind;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_notification::{NotificationExt, PermissionState};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::TestNotificationInput;
use crate::ipc::error::AppError;

/// Sends a test notification after validating settings, input bounds, and the
/// OS permission state reported by the official notification plugin.
#[tauri::command]
pub fn test_notification(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    input: TestNotificationInput,
) -> Result<(), AppError> {
    ensure_window(&window, &[WindowKind::Main])?;

    let title = input.title.trim();
    let body = input.body.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return Err(AppError::validation(
            "Notification title must be 1–120 characters.",
        ));
    }
    if body.is_empty() || body.chars().count() > 500 {
        return Err(AppError::validation(
            "Notification body must be 1–500 characters.",
        ));
    }
    if !state.settings().notifications_enabled {
        return Err(AppError::validation(
            "Notifications are disabled in settings.",
        ));
    }

    let permission = app.notification().permission_state().map_err(|error| {
        tracing::warn!(error = %error, "notification permission state failed");
        AppError::internal("Notification permission could not be checked.")
    })?;
    if permission != PermissionState::Granted {
        return Err(AppError::permission(
            "Notification permission has not been granted by the system.",
        ));
    }

    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|error| {
            tracing::warn!(error = %error, "test notification failed to show");
            AppError::internal("The test notification could not be shown.")
        })?;
    tracing::info!("test notification sent");
    Ok(())
}
