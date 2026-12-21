//! Live telemetry command: get_telemetry returns the latest real snapshot
//! plus the fixed-size real-time series. The frontend never polls sensor APIs;
//! it calls this on mount and then listens to throttled `telemetry:update`.

use blay_core::WindowKind;
use tauri::{State, WebviewWindow};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{SeriesDto, TelemetryUpdateDto};
use crate::ipc::error::AppError;

#[tauri::command]
pub fn get_telemetry(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<TelemetryUpdateDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Widget])?;
    Ok(TelemetryUpdateDto {
        snapshot: state.monitor().latest(),
        series: SeriesDto::from(state.monitor().series()),
    })
}
