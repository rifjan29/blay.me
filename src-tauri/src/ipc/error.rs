use std::fmt;

use blay_storage::StorageError;
use serde::Serialize;

/// Stable error shape returned across IPC. Internal details are logged locally
/// and never included in the message shown to the webview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

impl AppError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new("Validation", message)
    }

    pub fn permission(message: impl Into<String>) -> Self {
        Self::new("Permission", message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new("Internal", message)
    }

    pub fn storage(message: impl Into<String>) -> Self {
        Self::new("Storage", message)
    }

    /// Converts a storage failure without leaking SQL, paths, or schema details
    /// to the UI. The full error is written to the local log.
    pub fn from_storage(error: StorageError) -> Self {
        match &error {
            StorageError::ThemeNotFound(id) => {
                tracing::warn!(theme_id = %id, "requested theme does not exist");
                Self::validation("The requested theme is not available.")
            }
            StorageError::InvalidThemeId(id) => {
                tracing::warn!(theme_id = %id, "invalid theme id in storage");
                Self::validation("The requested theme is not valid.")
            }
            other => {
                tracing::error!(error = %other, "local storage operation failed");
                Self::storage("Local data could not be read or written.")
            }
        }
    }
}
