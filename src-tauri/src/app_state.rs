//! Process-wide application state managed by Tauri.
//!
//! The database is owned by one dedicated writer thread (`DbWriter`). Every
//! command and background task reaches SQLite through `DbClient`, never via a
//! second connection (ADR-0009 single-writer contract).
//!
//! Settings are cached in memory and replaced only after a successful write so
//! commands and tray handlers observe the same validated values.

use std::sync::RwLock;

use blay_core::model::settings::AppSettings;
use blay_monitoring::MonitorHandle;
use blay_storage::{DbClient, StorageHealth};

/// Managed Tauri state holding the database client, startup storage health,
/// cached settings, and the monitoring control handle.
pub struct AppState {
    db_client: DbClient,
    storage_health: StorageHealth,
    settings: RwLock<AppSettings>,
    monitor: MonitorHandle,
}

impl AppState {
    pub fn new(
        db_client: DbClient,
        storage_health: StorageHealth,
        settings: AppSettings,
        monitor: MonitorHandle,
    ) -> Self {
        Self {
            db_client,
            storage_health,
            settings: RwLock::new(settings),
            monitor,
        }
    }

    /// Startup integrity/recovery state of the local SQLite database.
    pub fn storage_health(&self) -> &StorageHealth {
        &self.storage_health
    }

    /// Cloneable database handle used by commands and background tasks.
    pub fn db_client(&self) -> &DbClient {
        &self.db_client
    }

    /// Current validated settings snapshot from the in-memory cache.
    pub fn settings(&self) -> AppSettings {
        self.settings
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Replaces the cached settings after a successful SQLite write.
    pub fn replace_settings(&self, settings: AppSettings) {
        let mut guard = self
            .settings
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = settings;
    }

    /// Control handle for the single monitoring engine.
    pub fn monitor(&self) -> &MonitorHandle {
        &self.monitor
    }
}
