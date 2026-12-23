//! Tauri composition root for blay.me.
//!
//! This crate wires engines, storage, windows, monitoring, tray, and IPC.
//! Domain logic lives in the `blay-*` workspace crates.

pub mod app_state;
pub mod commands;
pub mod companion_runtime;
pub mod health;
pub mod ipc;
pub mod lifecycle;
pub mod logging;
pub mod monitoring;
pub mod settings_service;
pub mod tray;
pub mod wellbeing_runtime;
pub mod window_manager;

use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartExt};

use blay_storage::repo::settings::load_app_settings;
use blay_storage::DbWriter;

use crate::app_state::AppState;
use crate::commands::{
    audio::get_voice_clip,
    bootstrap::bootstrap,
    companion::{
        delete_daily_reminder, delete_developer_workspace, detect_weather_location,
        dismiss_blay_sense, get_companion_state, list_notification_history, pomodoro_start,
        pomodoro_stop, refresh_developer_snapshot, refresh_weather, search_weather_locations,
        set_activity_mode, snooze_daily_reminder, stop_docker_container, update_companion_config,
        upsert_daily_reminder, upsert_developer_workspace,
    },
    data::{
        create_backup, delete_all_history, delete_metrics_history, delete_notification_history,
        list_backups, restore_backup,
    },
    health::get_health_evaluation,
    notification::test_notification,
    settings::{get_settings, get_theme_follows_system, set_theme_selection, update_setting},
    telemetry::get_telemetry,
    theme::set_theme,
    wellbeing::{
        focus_start, focus_stop, get_wellbeing_state, relax_session_finish, relax_session_start,
        relax_set_volume, wellbeing_delete_history, wellbeing_dismiss, wellbeing_snooze,
        wellbeing_start_break,
    },
    window::{
        pet_get_state, pet_move, pet_reset_position, pet_set_pointer_capture, pet_set_resting,
        widget_set_expanded, widget_set_geometry, window_command,
    },
};
use crate::companion_runtime::CompanionRuntime;
use crate::lifecycle::Lifecycle;
use crate::wellbeing_runtime::WellbeingRuntime;
use crate::window_manager::{WindowLabel, WindowManager};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // A second launch ensures the widget is visible if hidden/tray-only,
            // or opens the dashboard if the widget is already on screen.
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let Some(window_manager) = handle.try_state::<WindowManager>() else {
                    return;
                };
                let vis = window_manager.visibility_map();
                let widget_visible = vis.get(&WindowLabel::Widget).copied().unwrap_or(false);
                let main_visible = vis.get(&WindowLabel::Main).copied().unwrap_or(false);
                if window_manager.widget_collapsed() && !main_visible {
                    // Relaunching while the widget is a pill expands it again.
                    let _ = window_manager.show_widget();
                } else if !widget_visible && !main_visible {
                    if let Some(state) = handle.try_state::<AppState>() {
                        if state.settings().display_mode
                            == blay_core::model::settings::DisplayMode::TrayOnly
                        {
                            let _ = crate::settings_service::apply_setting_update(
                                &handle,
                                blay_core::model::settings::SettingUpdate::DisplayMode(
                                    blay_core::model::settings::DisplayMode::Floating,
                                ),
                            );
                        }
                    }
                    if let Err(error) = window_manager.show_widget() {
                        tracing::warn!(error = %error, "single-instance show widget failed");
                    }
                } else if let Err(error) = window_manager.open_dashboard(true) {
                    tracing::warn!(error = %error, "single-instance open dashboard failed");
                }
            });
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;

            let log_dir = data_dir.join("logs");
            if let Err(error) = crate::logging::init(&log_dir) {
                eprintln!("blay.me: could not initialize file logging: {error}");
            }

            let database_path = data_dir.join("blay.db");
            let (db_writer, storage_health) =
                DbWriter::open_with_recovery(&database_path, 32, blay_core::time::unix_now())
                    .map_err(|error| -> Box<dyn std::error::Error> { Box::new(error) })?;
            let db_client = db_writer.client();

            let settings = db_client
                .call(|conn| load_app_settings(conn))
                .map_err(|error| -> Box<dyn std::error::Error> { Box::new(error) })?;

            // Keep the OS autostart registration aligned with the persisted
            // preference (best-effort; bootstrap reports availability).
            if settings.launch_at_startup {
                if let Err(error) = app.autolaunch().enable() {
                    tracing::warn!(error = %error, "could not re-apply autostart registration");
                }
            }

            let window_manager =
                WindowManager::new(app.handle().clone(), db_client.clone(), settings.clone());
            let (monitor, monitor_handle) =
                monitoring::start_monitoring(&settings, db_client.clone(), &window_manager)?;
            let wellbeing_runtime = WellbeingRuntime::new(
                app.handle().clone(),
                db_client.clone(),
                window_manager.clone(),
                &settings,
                blay_platform::wellbeing_monitors(),
            );

            let lifecycle = Lifecycle::new();
            lifecycle.install_writer(db_writer);
            lifecycle.install_monitor(monitor);
            let shutdown_token = lifecycle.shutdown_token();

            let app_state = AppState::new(
                db_client.clone(),
                storage_health,
                settings.clone(),
                monitor_handle.clone(),
            );
            let companion_runtime = CompanionRuntime::new(
                app.handle().clone(),
                db_client.clone(),
                monitor_handle.clone(),
                window_manager.clone(),
                wellbeing_runtime.clone(),
            );
            app.manage(app_state);
            app.manage(window_manager.clone());
            app.manage(wellbeing_runtime.clone());
            app.manage(companion_runtime.clone());
            app.manage(lifecycle);

            // A missing tray daemon (e.g. GNOME without an AppIndicator
            // extension) must not prevent the app from starting; Settings
            // carries the display-mode controls and the Quit fallback.
            match tray::create_tray(
                app.handle(),
                window_manager.clone(),
                settings.display_mode,
                settings.wellbeing.tracking_enabled,
                settings.language,
            )
            {
                Ok(tray_icon) => {
                    app.manage(tray_icon);
                }
                Err(error) => {
                    tracing::error!(error = %error, "system tray unavailable; continuing without it");
                }
            }

            crate::health::spawn_health_task(
                app.handle().clone(),
                db_client.clone(),
                monitor_handle.clone(),
                window_manager.clone(),
                shutdown_token.child_token(),
            );
            monitoring::spawn_monitoring_tasks(
                app.handle().clone(),
                db_client,
                monitor_handle,
                window_manager.clone(),
                shutdown_token.child_token(),
            );
            // Manual launch opens directly as the floating widget box. If the
            // user previously left it in `tray_only`, switch back to `floating`
            // so launching the app visibly brings up the widget. Autostart at
            // login (`--autostart`) respects whatever mode was saved.
            let launched_at_login = std::env::args().any(|arg| arg == "--autostart");
            if !launched_at_login
                && settings.display_mode == blay_core::model::settings::DisplayMode::TrayOnly
            {
                let _ = crate::settings_service::apply_setting_update(
                    app.handle(),
                    blay_core::model::settings::SettingUpdate::DisplayMode(
                        blay_core::model::settings::DisplayMode::Floating,
                    ),
                );
            }
            window_manager.initialize(shutdown_token.child_token(), false)?;
            companion_runtime.spawn(shutdown_token.child_token());
            wellbeing_runtime.clone().spawn(shutdown_token);
            if let Ok(dto) = wellbeing_runtime.state_dto() {
                if let Some(tray_state) = app.try_state::<tray::TrayMenuState>() {
                    tray_state.set_screen_time(dto.today.active_seconds);
                }
            }

            tracing::info!(
                version = env!("CARGO_PKG_VERSION"),
                database = %database_path.display(),
                "blay.me initialized"
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            get_voice_clip,
            get_settings,
            update_setting,
            set_theme_selection,
            get_theme_follows_system,
            set_theme,
            window_command,
            widget_set_geometry,
            widget_set_expanded,
            pet_get_state,
            pet_move,
            pet_reset_position,
            pet_set_pointer_capture,
            pet_set_resting,
            get_companion_state,
            update_companion_config,
            set_activity_mode,
            pomodoro_start,
            pomodoro_stop,
            refresh_weather,
            search_weather_locations,
            detect_weather_location,
            upsert_daily_reminder,
            delete_daily_reminder,
            snooze_daily_reminder,
            dismiss_blay_sense,
            list_notification_history,
            refresh_developer_snapshot,
            stop_docker_container,
            upsert_developer_workspace,
            delete_developer_workspace,
            get_telemetry,
            test_notification,
            get_wellbeing_state,
            wellbeing_start_break,
            wellbeing_snooze,
            wellbeing_dismiss,
            wellbeing_delete_history,
            focus_start,
            focus_stop,
            relax_session_start,
            relax_session_finish,
            relax_set_volume,
            get_health_evaluation,
            delete_metrics_history,
            delete_notification_history,
            delete_all_history,
            create_backup,
            list_backups,
            restore_backup,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let Some(label) = WindowLabel::from_label(window.label()) else {
                    return;
                };
                if let Some(window_manager) = window.app_handle().try_state::<WindowManager>() {
                    if window_manager.handle_close_request(label) {
                        api.prevent_close();
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running blay.me")
        .run(|app_handle, event| match event {
            RunEvent::ExitRequested { api, code, .. } => {
                // Explicit quits (`app.exit`, tray Quit) carry Some(code).
                // A user closing the last window must only hide/destroy that
                // window and keep the tray process alive.
                let explicit_quit = code.is_some();
                let tray_quit = app_handle
                    .try_state::<Lifecycle>()
                    .is_some_and(|lifecycle| lifecycle.quit_requested());
                if !explicit_quit && !tray_quit {
                    api.prevent_exit();
                }
            }
            RunEvent::Exit => {
                if let Some(window_manager) = app_handle.try_state::<WindowManager>() {
                    window_manager.flush_all_now();
                }
                if let Some(runtime) = app_handle.try_state::<WellbeingRuntime>() {
                    runtime.shutdown();
                }
                if let Some(lifecycle) = app_handle.try_state::<Lifecycle>() {
                    lifecycle.shutdown();
                }
            }
            _ => {}
        });
}
