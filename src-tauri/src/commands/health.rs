//! Health evaluation command: returns the latest deterministic scoring and
//! recommendation breakdown for the visible dashboard.

use blay_core::WindowKind;
use tauri::{AppHandle, State, WebviewWindow};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::HealthEvaluationDto;
use crate::ipc::error::AppError;

/// Evaluates the current in-memory telemetry, 5-minute CPU series, and
/// wellbeing break schedule with the documented default thresholds. Unread
/// sensors stay `Unavailable`/`Insufficient` instead of contributing fake low
/// scores, and no recommendation performs an automatic action.
#[tauri::command]
pub fn get_health_evaluation(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<HealthEvaluationDto, AppError> {
    ensure_window(&window, &[WindowKind::Main])?;
    Ok(crate::health::evaluate_from_app(&app, &state))
}
