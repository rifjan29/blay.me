use blay_core::WindowKind;
use tauri::WebviewWindow;

use crate::ipc::error::AppError;

/// Returns whether `label` is a known window kind included in `allowed`.
pub fn is_label_allowed(label: &str, allowed: &[WindowKind]) -> bool {
    WindowKind::from_label(label).is_some_and(|kind| allowed.contains(&kind))
}

/// Every command validates the calling window label. Unknown labels and
/// windows outside the command's allowlist are rejected before any work runs.
pub fn ensure_window(window: &WebviewWindow, allowed: &[WindowKind]) -> Result<(), AppError> {
    if is_label_allowed(window.label(), allowed) {
        Ok(())
    } else {
        tracing::warn!(
            window_label = window.label(),
            "blocked IPC call from a window not allowed to use this command"
        );
        Err(AppError::permission(
            "This window is not allowed to perform that action.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_matches_only_known_windows() {
        let all = [WindowKind::Main, WindowKind::Widget, WindowKind::Relax];
        let main_only = [WindowKind::Main];

        assert!(is_label_allowed("main", &main_only));
        assert!(!is_label_allowed("widget", &main_only));
        assert!(!is_label_allowed("relax", &main_only));
        assert!(is_label_allowed("widget", &all));
        assert!(!is_label_allowed("settings", &all));
        assert!(!is_label_allowed("main ", &all));
        assert!(!is_label_allowed("", &all));
    }
}
