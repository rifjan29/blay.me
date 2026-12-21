//! Shared setting-persistence pipeline used by IPC commands and the tray.
//!
//! One path validates side effects (autostart), writes through the single
//! database writer, refreshes the in-memory cache, reconfigures the monitoring
//! scheduler and window manager, and broadcasts `settings:changed`.

use blay_core::model::settings::SettingUpdate;
use blay_core::time::unix_now;
use blay_storage::repo::settings::save_setting_update;
use tauri::{AppHandle, Emitter, Manager};

use crate::app_state::AppState;
use crate::ipc::dto::SettingsDto;
use crate::ipc::error::AppError;
use crate::window_manager::WindowManager;

pub fn apply_setting_update(
    app: &AppHandle,
    update: SettingUpdate,
) -> Result<SettingsDto, AppError> {
    let state = app.state::<AppState>();
    let previous_autostart = state.settings().launch_at_startup;
    if let SettingUpdate::LaunchAtStartup(enabled) = &update {
        apply_autostart(app, *enabled)?;
    }

    let db_client = state.db_client().clone();
    let saved_update = update.clone();
    if let Err(error) =
        db_client.call(move |conn| save_setting_update(conn, &saved_update, unix_now()))
    {
        // Keep the OS registration aligned with the persisted value if the
        // database write fails after the autostart side effect ran.
        if matches!(update, SettingUpdate::LaunchAtStartup(_)) {
            if let Err(rollback) = apply_autostart(app, previous_autostart) {
                tracing::warn!(
                    error = %rollback,
                    previous = previous_autostart,
                    "autostart rollback after failed settings write failed"
                );
            }
        }
        return Err(AppError::from_storage(error));
    }

    let mut settings = state.settings();
    settings.apply(&update);
    state.replace_settings(settings.clone());
    state.monitor().update_polling(settings.polling.clone());
    if let Some(window_manager) = app.try_state::<WindowManager>() {
        window_manager.apply_settings(&settings);
    }
    if let Some(runtime) = app.try_state::<crate::wellbeing_runtime::WellbeingRuntime>() {
        runtime.apply_settings(&settings);
    }

    if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
        tray.set_mode(settings.display_mode);
        tray.set_tracking(settings.wellbeing.tracking_enabled);
        tray.set_language(settings.language);
    }

    let dto = SettingsDto::from(&settings);
    if let Err(error) = app.emit("settings:changed", &dto) {
        tracing::warn!(error = %error, "could not broadcast settings:changed");
    }
    Ok(dto)
}

fn apply_autostart(app: &AppHandle, enabled: bool) -> Result<(), AppError> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|error| {
        tracing::warn!(error = %error, enabled, "autostart change failed");
        AppError::internal("Launch at startup could not be changed on this system.")
    })
}
