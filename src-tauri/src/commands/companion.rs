//! IPC commands for Companion v2 modules (ActivityMode, Pomodoro, Weather,
//! Prayer, Daily Reminders, Blay Sense, Notification History, Developer).
//! Every command checks the caller window allowlist and denies unknown input fields.

use blay_core::model::companion::{
    ActivityMode, CompanionConfig, DailyReminder, DeveloperWorkspace,
};
use blay_core::WindowKind;
use blay_weather::LocationCandidate;
use serde::Deserialize;
use tauri::{State, WebviewWindow};

use crate::commands::validation::ensure_window;
use crate::companion_runtime::{CompanionRuntime, CompanionStateDto, RichNotificationDto};
use crate::ipc::error::AppError;

const COMPANION_WINDOWS: &[WindowKind] = &[WindowKind::Widget, WindowKind::Main];
const COMPANION_READ_WINDOWS: &[WindowKind] =
    &[WindowKind::Widget, WindowKind::Main, WindowKind::Pet];

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityModeInput {
    pub mode: ActivityMode,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PomodoroStartInput {
    pub work_min: Option<u16>,
    pub break_min: Option<u16>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WeatherSearchInput {
    pub query: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WeatherDetectInput {
    pub consent: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdInput {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnoozeReminderInput {
    pub id: String,
    pub minutes: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DismissSenseInput {
    pub rule_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StopContainerInput {
    pub container_id: String,
    pub confirmed: bool,
}

#[tauri::command]
pub fn get_companion_state(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_READ_WINDOWS)?;
    runtime.state_dto()
}

#[tauri::command]
pub fn update_companion_config(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    config: CompanionConfig,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.update_config(config)
}

#[tauri::command]
pub fn set_activity_mode(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: ActivityModeInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.set_activity_mode(input.mode)
}

#[tauri::command]
pub fn pomodoro_start(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: PomodoroStartInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.pomodoro_start(input.work_min, input.break_min)
}

#[tauri::command]
pub fn pomodoro_stop(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.pomodoro_stop()
}

#[tauri::command]
pub async fn refresh_weather(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.refresh_weather_now().await
}

#[tauri::command]
pub async fn search_weather_locations(
    window: WebviewWindow,
    input: WeatherSearchInput,
) -> Result<Vec<LocationCandidate>, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    CompanionRuntime::search_weather_locations(input.query).await
}

#[tauri::command]
pub async fn detect_weather_location(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: WeatherDetectInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.detect_weather_location(input.consent).await
}

#[tauri::command]
pub fn upsert_daily_reminder(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    reminder: DailyReminder,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.upsert_reminder(reminder)
}

#[tauri::command]
pub fn delete_daily_reminder(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: IdInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.delete_reminder(input.id)
}

#[tauri::command]
pub fn snooze_daily_reminder(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: SnoozeReminderInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.snooze_reminder(input.id, input.minutes)
}

#[tauri::command]
pub fn dismiss_blay_sense(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: DismissSenseInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.dismiss_sense(input.rule_id)
}

#[tauri::command]
pub fn list_notification_history(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    limit: Option<u32>,
) -> Result<Vec<RichNotificationDto>, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.list_notifications(limit)
}

#[tauri::command]
pub async fn refresh_developer_snapshot(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.refresh_developer_now().await
}

#[tauri::command]
pub async fn stop_docker_container(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: StopContainerInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime
        .stop_container(input.container_id, input.confirmed)
        .await
}

#[tauri::command]
pub fn upsert_developer_workspace(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    workspace: DeveloperWorkspace,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.upsert_workspace(workspace)
}

#[tauri::command]
pub fn delete_developer_workspace(
    window: WebviewWindow,
    runtime: State<'_, CompanionRuntime>,
    input: IdInput,
) -> Result<CompanionStateDto, AppError> {
    ensure_window(&window, COMPANION_WINDOWS)?;
    runtime.delete_workspace(input.id)
}
