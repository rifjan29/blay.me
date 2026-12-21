//! Explicit user data controls: delete metric/notification/all history,
//! create and list consistent local SQLite backups, and validated restore
//! (DATA-06, DATA-07, DATA-11). Nothing here runs automatically.

use std::path::{Path, PathBuf};

use blay_core::time::unix_now;
use blay_core::WindowKind;
use blay_storage::error::StorageError;
use blay_storage::repo::backup::{
    backup_file_name, create_backup as write_backup, list_backups as list_managed_backups,
    prune_backups, restore_backup as apply_restore, BACKUP_EXTENSION, BACKUP_PREFIX,
};
use blay_storage::repo::data_control::{
    delete_all_history as delete_all_history_rows, delete_metrics_history as delete_metrics_rows,
    delete_notification_history as delete_notification_rows,
};
use blay_storage::repo::settings::{
    load_app_settings, theme_follows_system as read_theme_follows_system,
};
use blay_storage::repo::themes::get_active_theme;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_autostart::ManagerExt as AutostartExt;

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{
    BackupInfoDto, HistoryDeletionDto, RestoreBackupDto, RestoreBackupInput, SettingsDto,
    ThemeSelectionDto,
};
use crate::ipc::error::AppError;
use crate::wellbeing_runtime::WellbeingRuntime;
use crate::window_manager::WindowManager;

/// Managed backups keep the seven newest files per DATA-07.
pub const MANAGED_BACKUP_KEEP: usize = 7;

fn backups_directory(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_data_dir()
        .map(|directory| directory.join("backups"))
        .map_err(|error| {
            tracing::warn!(error = %error, "app data directory unavailable for backups");
            AppError::internal("The local backup folder is not available.")
        })
}

/// Accepts only generated `blay-backup-<digits>.db` names so the webview can
/// never point restore at an arbitrary path.
fn validate_backup_file_name(file_name: &str) -> Result<(), AppError> {
    let invalid = || AppError::validation("The selected backup name is not valid.");
    let suffix = format!(".{BACKUP_EXTENSION}");
    let Some(stamp) = file_name
        .strip_prefix(BACKUP_PREFIX)
        .and_then(|rest| rest.strip_suffix(&suffix))
    else {
        return Err(invalid());
    };
    if stamp.is_empty() || stamp.len() > 20 || !stamp.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid());
    }
    Ok(())
}

fn backup_created_at(file_name: &str) -> i64 {
    let suffix = format!(".{BACKUP_EXTENSION}");
    file_name
        .strip_prefix(BACKUP_PREFIX)
        .and_then(|rest| rest.strip_suffix(&suffix))
        .and_then(|stamp| stamp.parse::<i64>().ok())
        .unwrap_or(0)
}

fn backup_info(path: &Path) -> BackupInfoDto {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned();
    let size_bytes = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    BackupInfoDto {
        created_at: backup_created_at(&file_name),
        file_name,
        size_bytes,
    }
}

fn map_backup_error(error: StorageError) -> AppError {
    match error {
        StorageError::InvalidBackup(detail) => {
            tracing::warn!(error = %detail, "backup validation failed");
            AppError::validation(
                "The backup file failed integrity validation. Live data was not changed.",
            )
        }
        other => AppError::from_storage(other),
    }
}

/// Deletes minute snapshots, hourly rollups, and metric/health columns while
/// preserving wellbeing daily totals, settings, and theme selection.
#[tauri::command]
pub fn delete_metrics_history(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<HistoryDeletionDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    let now = unix_now();
    let client = state.db_client().clone();
    let counts = client
        .call(move |conn| delete_metrics_rows(conn, now))
        .map_err(AppError::from_storage)?;
    crate::health::publish_health_now(&app, &state);
    if let Some(runtime) = app.try_state::<WellbeingRuntime>() {
        runtime.publish_update();
    }
    tracing::info!(
        snapshots = counts.snapshots,
        hourly = counts.hourly,
        "metric history deleted by user"
    );
    Ok(counts.into())
}

/// Deletes notification delivery history (kind, severity, action only).
#[tauri::command]
pub fn delete_notification_history(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<HistoryDeletionDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    let client = state.db_client().clone();
    let deleted = client
        .call(|conn| delete_notification_rows(conn))
        .map_err(AppError::from_storage)?;
    if let Some(runtime) = app.try_state::<WellbeingRuntime>() {
        runtime.publish_update();
    }
    crate::health::publish_health_now(&app, &state);
    tracing::info!(
        notifications = deleted,
        "notification history deleted by user"
    );
    Ok(HistoryDeletionDto {
        notifications: deleted,
        ..HistoryDeletionDto::default()
    })
}

/// Deletes every history table (metrics, wellbeing sessions, daily rows, and
/// notifications) while keeping settings and themes.
#[tauri::command]
pub fn delete_all_history(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<HistoryDeletionDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    let client = state.db_client().clone();
    let counts = client
        .call(|conn| delete_all_history_rows(conn))
        .map_err(AppError::from_storage)?;
    if let Some(runtime) = app.try_state::<WellbeingRuntime>() {
        runtime.reset_after_storage_change(false);
    }
    crate::health::publish_health_now(&app, &state);
    tracing::info!("all local history deleted by user");
    Ok(counts.into())
}

/// Creates a consistent backup in the app's managed `backups/` directory and
/// prunes older managed files beyond the newest seven.
#[tauri::command]
pub fn create_backup(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<BackupInfoDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    let directory = backups_directory(&app)?;
    let now = unix_now();
    let client = state.db_client().clone();
    let directory_for_call = directory.clone();
    let path = client
        .call(move |conn| {
            let mut stamp = now;
            let mut destination = directory_for_call.join(backup_file_name(stamp));
            while destination.exists() {
                stamp = stamp.saturating_add(1);
                destination = directory_for_call.join(backup_file_name(stamp));
            }
            let created = write_backup(conn, &destination, stamp)?;
            let removed = prune_backups(&directory_for_call, MANAGED_BACKUP_KEEP);
            if !removed.is_empty() {
                tracing::info!(removed = removed.len(), "older managed backups pruned");
            }
            Ok(created)
        })
        .map_err(map_backup_error)?;
    tracing::info!(backup = %path.display(), "manual backup created");
    Ok(backup_info(&path))
}

/// Lists managed backup files newest-first. Only metadata is exposed.
#[tauri::command]
pub fn list_backups(app: AppHandle, window: WebviewWindow) -> Result<Vec<BackupInfoDto>, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    let directory = backups_directory(&app)?;
    Ok(list_managed_backups(&directory)
        .iter()
        .map(|path| backup_info(path))
        .collect())
}

/// Validates a managed backup with `PRAGMA quick_check` and required tables,
/// restores it through the single DB writer, then reloads cached settings and
/// broadcasts `settings:changed` / `theme:selection_changed`.
#[tauri::command]
pub fn restore_backup(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    input: RestoreBackupInput,
) -> Result<RestoreBackupDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    validate_backup_file_name(&input.file_name)?;
    let directory = backups_directory(&app)?;
    let path = directory.join(&input.file_name);
    if !path.is_file() {
        return Err(AppError::validation(
            "The selected backup file does not exist.",
        ));
    }

    let now = unix_now();
    let client = state.db_client().clone();
    let path_for_call = path.clone();
    client
        .call(move |conn| apply_restore(conn, &path_for_call, now))
        .map_err(map_backup_error)?;

    let client = state.db_client().clone();
    let (settings, active_theme, follows_system) = client
        .call(|conn| {
            Ok((
                load_app_settings(conn)?,
                get_active_theme(conn)?,
                read_theme_follows_system(conn)?,
            ))
        })
        .map_err(AppError::from_storage)?;

    let previous_autostart = state.settings().launch_at_startup;
    state.replace_settings(settings.clone());
    if previous_autostart != settings.launch_at_startup {
        let autostart_result = if settings.launch_at_startup {
            app.autolaunch().enable()
        } else {
            app.autolaunch().disable()
        };
        if let Err(error) = autostart_result {
            tracing::warn!(
                error = %error,
                enabled = settings.launch_at_startup,
                "could not sync OS autostart after backup restore"
            );
        }
    }
    state.monitor().update_polling(settings.polling.clone());
    if let Some(window_manager) = app.try_state::<WindowManager>() {
        window_manager.apply_settings(&settings);
    }
    if let Some(runtime) = app.try_state::<WellbeingRuntime>() {
        runtime.apply_settings(&settings);
        runtime.reset_after_storage_change(true);
    }
    if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
        tray.set_mode(settings.display_mode);
        tray.set_tracking(settings.wellbeing.tracking_enabled);
        tray.set_language(settings.language);
    }
    crate::health::publish_health_now(&app, &state);

    let settings_dto = SettingsDto::from(&settings);
    let theme_dto = ThemeSelectionDto::new(&active_theme, follows_system);
    if let Err(error) = app.emit("settings:changed", &settings_dto) {
        tracing::warn!(error = %error, "could not broadcast settings:changed after restore");
    }
    if let Err(error) = app.emit("theme:selection_changed", &theme_dto) {
        tracing::warn!(error = %error, "could not broadcast theme:selection_changed after restore");
    }
    tracing::info!(backup = %input.file_name, "backup restored by user");
    Ok(RestoreBackupDto {
        settings: settings_dto,
        theme: theme_dto,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_file_name_validation_accepts_only_generated_names() {
        assert!(validate_backup_file_name("blay-backup-1767225600.db").is_ok());
        for invalid in [
            "",
            "blay-backup-.db",
            "blay-backup-abc.db",
            "blay-backup-123.sqlite",
            "../blay-backup-123.db",
            "blay-backup-123.db/..",
            "other-123.db",
            "blay-backup-123.db.tmp",
            "blay-backup-123456789012345678901.db",
        ] {
            assert!(
                validate_backup_file_name(invalid).is_err(),
                "{invalid:?} should be rejected"
            );
        }
        assert_eq!(
            backup_created_at("blay-backup-1767225600.db"),
            1_767_225_600
        );
        assert_eq!(backup_created_at("unexpected.db"), 0);
    }
}
