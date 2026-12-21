//! Consistent SQLite backup and validated restore (DATA-07, ADR-0002).
//!
//! Backups are created with `VACUUM INTO` into a temporary file next to the
//! destination and atomically renamed. Restore validates `PRAGMA quick_check`
//! and required tables on the backup before copying it into the live
//! connection using the SQLite online backup API.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::backup::Backup;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};

use crate::error::StorageError;

/// Prefix for managed backup files inside the app's `backups/` directory.
pub const BACKUP_PREFIX: &str = "blay-backup-";
pub const BACKUP_EXTENSION: &str = "db";

/// Creates a consistent backup at `destination` using `VACUUM INTO` and an
/// atomic rename. Returns the final path.
pub fn create_backup(
    conn: &Connection,
    destination: &Path,
    _now: i64,
) -> Result<PathBuf, StorageError> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| StorageError::InvalidBackup(format!("backup directory: {error}")))?;
    }
    let temp = temporary_path(destination);
    if temp.exists() {
        let _ = fs::remove_file(&temp);
    }
    let temp_text = temp
        .to_str()
        .ok_or_else(|| StorageError::InvalidBackup("non-UTF-8 backup path".to_owned()))?
        .to_owned();
    conn.execute("VACUUM INTO ?1", params![temp_text])
        .map_err(|error| StorageError::InvalidBackup(format!("vacuum into failed: {error}")))?;
    fs::rename(&temp, destination)
        .map_err(|error| StorageError::InvalidBackup(format!("backup rename failed: {error}")))?;
    Ok(destination.to_path_buf())
}

fn temporary_path(destination: &Path) -> PathBuf {
    let mut name = destination
        .file_name()
        .map(|value| value.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    destination.with_file_name(name)
}

/// Validates that `path` is a readable SQLite database with a passing
/// `PRAGMA quick_check` and the required core tables.
pub fn validate_backup(path: &Path) -> Result<(), StorageError> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| StorageError::InvalidBackup(format!("cannot open backup: {error}")))?;
    let check: String = connection
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| StorageError::InvalidBackup(format!("quick_check failed: {error}")))?;
    if check != "ok" {
        return Err(StorageError::InvalidBackup(format!(
            "quick_check reported: {check}"
        )));
    }
    let tables: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name IN
                ('schema_migrations', 'settings', 'system_snapshots',
                 'daily_statistics', 'notification_history')",
            [],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(0);
    if tables < 5 {
        return Err(StorageError::InvalidBackup(
            "required application tables are missing".to_owned(),
        ));
    }
    Ok(())
}

/// Replaces the live connection's contents with a validated backup. The
/// caller reloads cached settings after this succeeds. On failure the live
/// database is left unchanged as far as SQLite's online backup allows.
pub fn restore_backup(
    conn: &mut Connection,
    backup_path: &Path,
    now: i64,
) -> Result<(), StorageError> {
    validate_backup(backup_path)?;
    let source = Connection::open_with_flags(backup_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| StorageError::InvalidBackup(format!("cannot open backup: {error}")))?;
    {
        let backup = Backup::new(&source, conn)
            .map_err(|error| StorageError::InvalidBackup(format!("backup init failed: {error}")))?;
        backup
            .run_to_completion(64, Duration::from_millis(10), None)
            .map_err(|error| StorageError::InvalidBackup(format!("restore failed: {error}")))?;
    }
    // Bring an older backup forward to the current schema before use.
    crate::migrator::apply(conn, crate::migrator::MIGRATIONS)?;
    crate::seed::seed_builtin_data(conn, now)?;
    let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::InvalidBackup(format!(
            "restored database failed quick_check: {check}"
        )));
    }
    Ok(())
}

/// Lists managed backup files newest-first.
pub fn list_backups(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.starts_with(BACKUP_PREFIX) && name.ends_with(BACKUP_EXTENSION)
                    })
        })
        .collect();
    files.sort();
    files.reverse();
    files
}

/// Deletes older managed backups, keeping the newest `keep` files.
pub fn prune_backups(directory: &Path, keep: usize) -> Vec<PathBuf> {
    let mut removed = Vec::new();
    for path in list_backups(directory).into_iter().skip(keep) {
        if fs::remove_file(&path).is_ok() {
            removed.push(path);
        }
    }
    removed
}

/// Builds the managed filename for a backup timestamp in UTC.
pub fn backup_file_name(now: i64) -> String {
    format!("{BACKUP_PREFIX}{now}.{BACKUP_EXTENSION}")
}
