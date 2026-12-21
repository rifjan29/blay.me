use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("migration definition is invalid: {0}")]
    MigrationDefinition(String),

    #[error("migration {version} ({description}) failed: {source}")]
    Migration {
        version: i64,
        description: String,
        #[source]
        source: rusqlite::Error,
    },

    #[error("schema version {found} is newer than supported version {supported}")]
    SchemaTooNew { found: i64, supported: i64 },

    #[error("invalid theme id: {0}")]
    InvalidThemeId(String),

    #[error("theme not found: {0}")]
    ThemeNotFound(String),

    #[error("invalid setting {key}: {message}")]
    InvalidSetting { key: String, message: String },

    #[error("invalid window label: {0}")]
    InvalidWindowLabel(String),

    #[error("invalid saved window state: {0}")]
    InvalidWindowState(String),

    #[error("database writer is unavailable: {0}")]
    WriterUnavailable(String),

    #[error("database writer queue is full")]
    WriterBusy,

    #[error("invalid wellbeing record: {0}")]
    InvalidWellbeing(String),

    #[error("backup is invalid: {0}")]
    InvalidBackup(String),
}
