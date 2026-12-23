//! Wellbeing commands: state, break reminder actions, focus sessions, history
//! deletion, and Relax session lifecycle (ADR-0008, ADR-0010).

use blay_core::model::settings::{parse_setting_update, SettingKey};
use blay_core::WindowKind;
use serde_json::json;
use tauri::{AppHandle, State, WebviewWindow};

use crate::commands::validation::ensure_window;
use crate::ipc::dto::{
    BreakStartedDto, RelaxFinishInput, RelaxStartInput, RelaxVolumeInput, SettingsDto,
    WellbeingStateDto,
};
use crate::ipc::error::AppError;
use crate::settings_service;
use crate::wellbeing_runtime::WellbeingRuntime;

/// Returns the current wellbeing state plus persisted daily totals, hourly
/// timeline, weekly rows, sessions, break schedule, and notification history.
#[tauri::command]
pub fn get_wellbeing_state(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    runtime.state_dto()
}

/// Starts a break (from the reminder or manually), persists the break session,
/// resets the break scheduler, and opens the Relax window.
#[tauri::command]
pub fn wellbeing_start_break(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<BreakStartedDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    runtime.start_break()
}

/// Snoozes the pending break reminder for the configured snooze duration.
#[tauri::command]
pub fn wellbeing_snooze(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    runtime.snooze()
}

/// Dismisses the pending break reminder and resets active accumulation.
#[tauri::command]
pub fn wellbeing_dismiss(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    runtime.dismiss()
}

/// Deletes activity, break/focus session, and notification history rows.
#[tauri::command]
pub fn wellbeing_delete_history(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    runtime.delete_history()
}

/// Starts a focus session; active seconds accrue only while Active.
#[tauri::command]
pub fn focus_start(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    runtime.focus_start()
}

/// Stops the active focus session and persists its active duration.
#[tauri::command]
pub fn focus_stop(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    runtime.focus_stop()
}

/// Starts (or returns) a Relax session linked to a `break_sessions` row.
#[tauri::command]
pub fn relax_session_start(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
    input: RelaxStartInput,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Relax])?;
    runtime.relax_start(input)
}

/// Finishes the linked break session when Relax exits or the timer completes.
#[tauri::command]
pub fn relax_session_finish(
    window: WebviewWindow,
    runtime: State<'_, WellbeingRuntime>,
    input: RelaxFinishInput,
) -> Result<WellbeingStateDto, AppError> {
    ensure_window(&window, &[WindowKind::Relax])?;
    runtime.relax_finish(input)
}

/// Persists the Relax ambient volume (0–1) through the settings pipeline.
#[tauri::command]
pub fn relax_set_volume(
    app: AppHandle,
    window: WebviewWindow,
    input: RelaxVolumeInput,
) -> Result<SettingsDto, AppError> {
    ensure_window(&window, &[WindowKind::Relax, WindowKind::Main])?;
    let update = parse_setting_update(SettingKey::RelaxVolume, &json!(input.volume))
        .map_err(|error| AppError::validation(error.message))?;
    settings_service::apply_setting_update(&app, update)
}
