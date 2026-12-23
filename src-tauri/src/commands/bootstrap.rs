//! Bootstrap command: returns static app metadata, active theme, cached
//! settings, capability availability, latest real telemetry, widget state,
//! monitor layout, and honest session environment notes.

use blay_core::model::capability::{Capability, CapabilityId};
use blay_core::model::sensor::UnavailabilityReason;
use blay_core::WindowKind;
use blay_storage::repo::settings::theme_follows_system;
use blay_storage::repo::themes::get_active_theme;
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_notification::{NotificationExt, PermissionState};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{
    BootstrapPayload, CapabilityDto, MonitorDto, SeriesDto, SettingsDto, StorageStatusDto,
    TelemetryUpdateDto, ThemeDto, WidgetGeometryDto,
};
use crate::ipc::error::AppError;
use crate::wellbeing_runtime::WellbeingRuntime;

/// Returns the complete initial UI state. Never includes stubbed or simulated
/// telemetry: the initial snapshot is whatever the real engine has produced so
/// far (empty groups are `null` and render as pending).
#[tauri::command]
pub async fn bootstrap(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<BootstrapPayload, AppError> {
    ensure_window(
        &window,
        &[
            WindowKind::Main,
            WindowKind::Widget,
            WindowKind::Relax,
            WindowKind::Pet,
        ],
    )?;

    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let db_client = state.db_client();
        let active_theme = db_client
            .call(|conn| get_active_theme(conn))
            .map_err(AppError::from_storage)?;
        let follows_system = db_client
            .call(|conn| theme_follows_system(conn))
            .map_err(AppError::from_storage)?;
        let settings = state.settings();

        let window_manager = app.state::<crate::window_manager::WindowManager>();
        let monitors: Vec<MonitorDto> = window_manager
            .monitors()
            .iter()
            .map(MonitorDto::from)
            .collect();

        let capabilities = capability_snapshot(&app);
        let initial_telemetry = TelemetryUpdateDto {
            snapshot: state.monitor().latest(),
            series: SeriesDto::from(state.monitor().series()),
        };
        let initial_wellbeing = match app.try_state::<WellbeingRuntime>() {
            Some(runtime) => runtime.state_dto()?,
            None => crate::ipc::dto::WellbeingStateDto {
                state: blay_core::model::wellbeing::WellbeingState::Initializing,
                tracking_enabled: settings.wellbeing.tracking_enabled,
                daily_target_secs: settings.wellbeing.daily_target_secs,
                today: crate::ipc::dto::DailyStatisticsDto::zero("1970-01-01"),
                hourly: Vec::new(),
                weekly: Vec::new(),
                break_schedule: crate::ipc::dto::BreakScheduleDto {
                    active_since_reset_secs: 0,
                    interval_secs: settings.wellbeing.break_interval_secs,
                    snoozed_until: None,
                    reminder_pending: false,
                },
                focus: crate::ipc::dto::FocusSessionDto {
                    active: false,
                    started_at: None,
                    active_seconds: 0,
                },
                relax: crate::ipc::dto::RelaxSessionDto {
                    active: false,
                    session_id: None,
                    started_at: None,
                    planned_seconds: settings.wellbeing.break_duration_secs,
                    source: None,
                },
                notifications: Vec::new(),
                dnd_active: None,
            },
        };

        Ok(BootstrapPayload {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            active_theme: ThemeDto::from(&active_theme),
            theme_follows_system: follows_system,
            settings: SettingsDto::from(&settings),
            widget_geometry: WidgetGeometryDto {
                width_logical: window_manager.widget_metrics().width_logical,
                opacity: settings.widget_opacity,
                always_on_top: settings.widget_always_on_top,
            },
            capabilities: capabilities.iter().map(CapabilityDto::from).collect(),
            initial_telemetry,
            initial_wellbeing,
            monitors,
            environment_notes: blay_platform::environment_notes(),
            window_positioning_supported: blay_platform::window_positioning_supported(),
            transparency_supported: blay_platform::transparency_supported(),
            storage_status: StorageStatusDto::from(state.storage_health()),
        })
    })
    .await
    .map_err(|error| {
        tracing::error!(error = %error, "bootstrap task failed");
        AppError::internal("Local workspace could not be initialized.")
    })?
}

/// Combines sensor capabilities reported by the platform provider with the
/// desktop-shell integrations owned by this crate.
pub fn capability_snapshot(app: &AppHandle) -> Vec<Capability> {
    let provider = blay_platform::platform_provider();
    let mut capabilities = provider.probe_capabilities();

    let notifications_available = matches!(
        app.notification().permission_state(),
        Ok(PermissionState::Granted)
    );
    push_shell_capability(
        &mut capabilities,
        if notifications_available {
            Capability::available(CapabilityId::Notifications)
        } else {
            Capability::unavailable(
                CapabilityId::Notifications,
                UnavailabilityReason::PermissionDenied,
            )
        },
    );

    let autostart_available = app.autolaunch().is_enabled().is_ok();
    push_shell_capability(
        &mut capabilities,
        if autostart_available {
            Capability::available(CapabilityId::Autostart)
        } else {
            Capability::unavailable(CapabilityId::Autostart, UnavailabilityReason::NotSupported)
        },
    );

    let tray_available = app
        .try_state::<tauri::tray::TrayIcon<tauri::Wry>>()
        .is_some();
    push_shell_capability(
        &mut capabilities,
        if tray_available {
            Capability::available(CapabilityId::Tray)
        } else {
            Capability::unavailable(CapabilityId::Tray, UnavailabilityReason::NotSupported)
        },
    );
    push_shell_capability(
        &mut capabilities,
        if blay_platform::transparency_supported() {
            Capability::available(CapabilityId::Transparency)
        } else {
            Capability::unavailable(
                CapabilityId::Transparency,
                UnavailabilityReason::NotSupported,
            )
        },
    );
    push_shell_capability(
        &mut capabilities,
        if blay_platform::window_positioning_supported() {
            Capability::available(CapabilityId::WindowPositioning)
        } else {
            Capability::unavailable(
                CapabilityId::WindowPositioning,
                UnavailabilityReason::NotSupported,
            )
        },
    );
    if let Some(runtime) = app.try_state::<WellbeingRuntime>() {
        for capability in runtime.capabilities() {
            push_shell_capability(&mut capabilities, capability);
        }
    }

    capabilities
}

fn push_shell_capability(capabilities: &mut Vec<Capability>, capability: Capability) {
    if !capabilities
        .iter()
        .any(|existing| existing.id == capability.id)
    {
        capabilities.push(capability);
    }
}
