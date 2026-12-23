//! Window management commands: window_command and widget_set_geometry.
//!
//! Every command checks the calling window label and an explicit per-action
//! allowlist. All layout work is performed by the Rust `WindowManager`.

use blay_core::model::settings::{
    parse_setting_update, SettingKey, SettingUpdate, WIDGET_WIDTH_MAX, WIDGET_WIDTH_MIN,
};
use blay_core::WindowKind;
use serde_json::json;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::app_state::AppState;
use crate::commands::validation::ensure_window;
use crate::ipc::dto::{
    PetGeometryDto, PetMoveInput, PetMoveResultDto, PetPointerCaptureInput, PetRestingInput,
    WidgetExpandedInput, WidgetGeometryDto, WidgetGeometryInput, WindowActionInput,
    WindowCommandInput,
};
use crate::ipc::error::AppError;
use crate::lifecycle::Lifecycle;
use crate::settings_service;
use crate::window_manager::{WindowCommand, WindowManager};

/// Per-caller-label action allowlist. The caller label comes from the
/// WebviewWindow (never from the payload) and an action not listed here is
/// rejected before any window operation runs.
pub fn action_allowed(caller: WindowKind, action: WindowActionInput) -> bool {
    match caller {
        WindowKind::Main => matches!(
            action,
            WindowActionInput::OpenDashboard
                | WindowActionInput::CloseDashboard
                | WindowActionInput::HideWidget
                | WindowActionInput::ShowWidget
                | WindowActionInput::OpenRelax
                | WindowActionInput::CloseRelax
                | WindowActionInput::Minimize
                | WindowActionInput::MinimizeToWidget
                | WindowActionInput::ToggleAlwaysOnTop
                | WindowActionInput::Quit
        ),
        WindowKind::Widget => matches!(
            action,
            WindowActionInput::StartDragging
                | WindowActionInput::StartResizeRight
                | WindowActionInput::OpenDashboard
                | WindowActionInput::HideWidget
                | WindowActionInput::ShowWidget
                | WindowActionInput::OpenRelax
                | WindowActionInput::CloseRelax
                | WindowActionInput::Minimize
                | WindowActionInput::MinimizeToWidget
                | WindowActionInput::ToggleAlwaysOnTop
        ),
        WindowKind::Relax => matches!(
            action,
            WindowActionInput::OpenDashboard
                | WindowActionInput::CloseDashboard
                | WindowActionInput::CloseRelax
        ),
        WindowKind::Pet => matches!(action, WindowActionInput::OpenDashboard),
    }
}

/// Executes a window management command from the frontend.
#[tauri::command]
pub fn window_command(
    app: AppHandle,
    window: WebviewWindow,
    input: WindowCommandInput,
) -> Result<(), AppError> {
    let caller = WindowKind::from_label(window.label())
        .ok_or_else(|| AppError::permission("Unknown window."))?;
    if !action_allowed(caller, input.action) {
        tracing::warn!(
            caller = caller.label(),
            action = ?input.action,
            "blocked window action not allowed for caller"
        );
        return Err(AppError::permission(
            "This window is not allowed to perform that action.",
        ));
    }

    if input.action == WindowActionInput::Quit {
        // Fallback path when the tray is not reachable (e.g. GNOME without an
        // AppIndicator extension): only the dashboard's Settings may quit.
        app.state::<Lifecycle>().request_quit(&app);
        return Ok(());
    }

    if input.action == WindowActionInput::ToggleAlwaysOnTop {
        let state = app.state::<AppState>();
        let next = !state.settings().widget_always_on_top;
        let update = parse_setting_update(SettingKey::WidgetAlwaysOnTop, &json!(next))
            .map_err(|error| AppError::validation(error.message))?;
        settings_service::apply_setting_update(&app, update)?;
        return Ok(());
    }

    let command = match input.action {
        WindowActionInput::StartDragging => WindowCommand::StartDragging,
        WindowActionInput::StartResizeRight => WindowCommand::StartResizeRight,
        WindowActionInput::OpenDashboard => WindowCommand::OpenDashboard,
        WindowActionInput::CloseDashboard => WindowCommand::CloseDashboard,
        WindowActionInput::HideWidget => WindowCommand::HideWidget,
        WindowActionInput::ShowWidget => WindowCommand::ShowWidget,
        WindowActionInput::OpenRelax => WindowCommand::OpenRelax,
        WindowActionInput::CloseRelax => WindowCommand::CloseRelax,
        WindowActionInput::Minimize => WindowCommand::Minimize,
        WindowActionInput::MinimizeToWidget => WindowCommand::MinimizeToWidget,
        WindowActionInput::ToggleAlwaysOnTop | WindowActionInput::Quit => {
            unreachable!("handled above")
        }
    };
    app.state::<WindowManager>().execute(command)
}

/// Updates the widget's logical width, opacity ratio, and/or always-on-top
/// state. All supplied fields are validated before anything is persisted;
/// width is stored in `window_state`, the rest in `settings`.
#[tauri::command]
pub fn widget_set_geometry(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    input: WidgetGeometryInput,
) -> Result<WidgetGeometryDto, AppError> {
    ensure_window(&window, &[WindowKind::Widget, WindowKind::Main])?;

    if input.width.is_none() && input.opacity.is_none() && input.always_on_top.is_none() {
        return Err(AppError::validation(
            "At least one widget geometry value is required.",
        ));
    }

    if let Some(width) = input.width {
        if !width.is_finite() || !(WIDGET_WIDTH_MIN..=WIDGET_WIDTH_MAX).contains(&width) {
            return Err(AppError::validation(
                "Widget width must be between 320 and 640 pixels.",
            ));
        }
    }

    let mut updates: Vec<SettingUpdate> = Vec::new();
    if let Some(opacity) = input.opacity {
        updates.push(
            parse_setting_update(SettingKey::WidgetOpacity, &json!(opacity))
                .map_err(|error| AppError::validation(error.message))?,
        );
    }
    if let Some(always_on_top) = input.always_on_top {
        updates.push(
            parse_setting_update(SettingKey::WidgetAlwaysOnTop, &json!(always_on_top))
                .map_err(|error| AppError::validation(error.message))?,
        );
    }

    // Settings (opacity / always-on-top) are applied first so a rejected
    // setting never leaves a persisted width change behind.
    for update in updates {
        settings_service::apply_setting_update(&app, update)?;
    }
    if let Some(width) = input.width {
        app.state::<WindowManager>().set_widget_width(width)?;
    }

    // Touch the state handle to keep the command signature uniform with the
    // other main-window settings commands.
    let _ = state.settings();
    Ok(app.state::<WindowManager>().widget_metrics())
}

/// Expands or collapses the side-by-side Companion drawer on the widget window.
#[tauri::command]
pub fn widget_set_expanded(
    app: AppHandle,
    window: WebviewWindow,
    input: WidgetExpandedInput,
) -> Result<bool, AppError> {
    ensure_window(&window, &[WindowKind::Widget])?;
    app.state::<WindowManager>()
        .set_widget_expanded(input.expanded)
}

/// Current desktop-pet geometry, monitor layout, and platform capabilities.
#[tauri::command]
pub fn pet_get_state(app: AppHandle, window: WebviewWindow) -> Result<PetGeometryDto, AppError> {
    ensure_window(&window, &[WindowKind::Pet])?;
    Ok(app.state::<WindowManager>().pet_geometry())
}

/// Moves the pet window to a clamped on-screen position. `allowPartial` is
/// used only for intentional screen-edge peeks.
#[tauri::command]
pub fn pet_move(
    app: AppHandle,
    window: WebviewWindow,
    input: PetMoveInput,
) -> Result<PetMoveResultDto, AppError> {
    ensure_window(&window, &[WindowKind::Pet])?;
    app.state::<WindowManager>()
        .move_pet(input.x, input.y, input.allow_partial)
}

/// Resets the pet to the default bottom-right position of the primary monitor.
/// Allowed from the dashboard settings and from the pet itself.
#[tauri::command]
pub fn pet_reset_position(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<PetGeometryDto, AppError> {
    ensure_window(&window, &[WindowKind::Main, WindowKind::Pet])?;
    app.state::<WindowManager>().reset_pet_position()
}

/// Enables/disables temporary pointer capture while the user drags or pets
/// the mascot.
#[tauri::command]
pub fn pet_set_pointer_capture(
    app: AppHandle,
    window: WebviewWindow,
    input: PetPointerCaptureInput,
) -> Result<(), AppError> {
    ensure_window(&window, &[WindowKind::Pet])?;
    app.state::<WindowManager>()
        .set_pet_pointer_capture(input.active)
}

/// Hides the desktop pet window between cameo visits after its walk-out
/// animation completes, or reveals it immediately when `resting` is false.
#[tauri::command]
pub fn pet_set_resting(
    app: AppHandle,
    window: WebviewWindow,
    input: PetRestingInput,
) -> Result<(), AppError> {
    ensure_window(&window, &[WindowKind::Pet])?;
    app.state::<WindowManager>()
        .set_pet_resting(input.resting, input.rest_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_can_drag_but_cannot_close_dashboard() {
        assert!(action_allowed(
            WindowKind::Widget,
            WindowActionInput::StartDragging
        ));
        assert!(action_allowed(
            WindowKind::Widget,
            WindowActionInput::StartResizeRight
        ));
        assert!(!action_allowed(
            WindowKind::Main,
            WindowActionInput::StartResizeRight
        ));
        assert!(action_allowed(WindowKind::Main, WindowActionInput::Quit));
        assert!(!action_allowed(WindowKind::Widget, WindowActionInput::Quit));
        assert!(!action_allowed(WindowKind::Relax, WindowActionInput::Quit));
        assert!(!action_allowed(
            WindowKind::Relax,
            WindowActionInput::StartResizeRight
        ));
        assert!(!action_allowed(
            WindowKind::Widget,
            WindowActionInput::CloseDashboard
        ));
        assert!(action_allowed(
            WindowKind::Widget,
            WindowActionInput::OpenDashboard
        ));
    }

    #[test]
    fn main_cannot_drag_itself_via_widget_command() {
        assert!(!action_allowed(
            WindowKind::Main,
            WindowActionInput::StartDragging
        ));
        assert!(action_allowed(
            WindowKind::Main,
            WindowActionInput::ToggleAlwaysOnTop
        ));
        assert!(action_allowed(
            WindowKind::Main,
            WindowActionInput::MinimizeToWidget
        ));
    }

    #[test]
    fn relax_is_limited_to_leaving_relax_and_opening_dashboard() {
        assert!(action_allowed(
            WindowKind::Relax,
            WindowActionInput::CloseRelax
        ));
        assert!(action_allowed(
            WindowKind::Relax,
            WindowActionInput::OpenDashboard
        ));
        assert!(!action_allowed(
            WindowKind::Relax,
            WindowActionInput::HideWidget
        ));
        assert!(!action_allowed(
            WindowKind::Relax,
            WindowActionInput::StartDragging
        ));
    }

    #[test]
    fn pet_can_open_the_dashboard_but_not_close_or_quit() {
        assert!(action_allowed(
            WindowKind::Pet,
            WindowActionInput::OpenDashboard
        ));
        assert!(!action_allowed(
            WindowKind::Pet,
            WindowActionInput::CloseDashboard
        ));
        assert!(!action_allowed(WindowKind::Pet, WindowActionInput::Quit));
        assert!(!action_allowed(
            WindowKind::Pet,
            WindowActionInput::StartDragging
        ));
        assert!(!action_allowed(
            WindowKind::Pet,
            WindowActionInput::HideWidget
        ));
    }
}
