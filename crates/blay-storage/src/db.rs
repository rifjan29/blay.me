use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags};

use crate::error::StorageError;
use crate::migrator;
use crate::seed;

/// Startup health of the local SQLite database (ADR-0002, AC-DATA-03/04).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageHealth {
    /// Opened and verified on disk normally.
    Healthy,
    /// Existing database failed integrity checks, was quarantined with a
    /// timestamped filename (never silently deleted), and replaced with a
    /// fresh database.
    RecoveredFromCorruption { quarantine_file: String },
    /// Disk was read-only, unwritable, or full at startup; the app continues
    /// with an in-memory database so it never crash-loops.
    DegradedInMemory { reason: String },
}

/// Owns one SQLite connection configured with the project's safety pragmas
/// and a fully migrated, seeded schema.
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Opens (creating if needed) a database file and brings it up to date.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path)?;
        verify_quick_check(&connection)?;
        Self::from_connection(connection, blay_core::time::unix_now())
    }

    /// Opens a database file with startup integrity verification, automatic
    /// quarantine on corruption (AC-DATA-03), and read-only/disk-full
    /// in-memory degradation (AC-DATA-04).
    pub fn open_with_recovery(
        path: impl AsRef<Path>,
        now: i64,
    ) -> Result<(Self, StorageHealth), StorageError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(error) = fs::create_dir_all(parent) {
                    let db = Self::open_in_memory()?;
                    return Ok((
                        db,
                        StorageHealth::DegradedInMemory {
                            reason: format!("Could not prepare local storage directory: {error}"),
                        },
                    ));
                }
            }
        }

        match open_and_verify_file(path, now) {
            Ok(db) => Ok((db, StorageHealth::Healthy)),
            Err(OpenFailure::Corrupt(detail)) => {
                tracing::error!(
                    path = %path.display(),
                    detail = %detail,
                    "local database failed integrity check; quarantining file"
                );
                match quarantine_database_files(path, now) {
                    Ok(quarantine_file) => match open_and_verify_file(path, now) {
                        Ok(db) => Ok((
                            db,
                            StorageHealth::RecoveredFromCorruption { quarantine_file },
                        )),
                        Err(OpenFailure::Fatal(error)) => Err(error),
                        Err(OpenFailure::Corrupt(again) | OpenFailure::Unwritable(again)) => {
                            let db = Self::open_in_memory()?;
                            Ok((
                                db,
                                StorageHealth::DegradedInMemory {
                                    reason: format!(
                                        "Fresh database after quarantine could not be opened: {again}"
                                    ),
                                },
                            ))
                        }
                    },
                    Err(error) => {
                        let db = Self::open_in_memory()?;
                        Ok((
                            db,
                            StorageHealth::DegradedInMemory {
                                reason: format!(
                                    "Corrupt database could not be quarantined on disk: {error}"
                                ),
                            },
                        ))
                    }
                }
            }
            Err(OpenFailure::Unwritable(detail)) => {
                tracing::error!(
                    path = %path.display(),
                    detail = %detail,
                    "local database is unwritable; continuing in degraded in-memory mode"
                );
                let db = Self::open_in_memory()?;
                Ok((db, StorageHealth::DegradedInMemory { reason: detail }))
            }
            Err(OpenFailure::Fatal(error)) => Err(error),
        }
    }

    /// In-memory database for tests, previews, and degraded storage fallback.
    pub fn open_in_memory() -> Result<Self, StorageError> {
        Self::from_connection(Connection::open_in_memory()?, blay_core::time::unix_now())
    }

    fn from_connection(mut connection: Connection, now: i64) -> Result<Self, StorageError> {
        configure(&connection)?;
        migrator::apply(&mut connection, migrator::MIGRATIONS)?;
        seed::seed_builtin_data(&connection, now)?;
        Ok(Self { connection })
    }

    pub fn conn(&self) -> &Connection {
        &self.connection
    }

    /// Mutable access is reserved for the single writer thread, which needs a
    /// connection reference to open explicit transactions.
    pub(crate) fn conn_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }

    pub fn schema_version(&self) -> Result<i64, StorageError> {
        migrator::latest_applied(&self.connection)
    }
}

enum OpenFailure {
    Corrupt(String),
    Unwritable(String),
    Fatal(StorageError),
}

fn classify_sqlite_error(error: &rusqlite::Error) -> Option<bool> {
    // Returns Some(true) for corruption, Some(false) for read-only/IO/full.
    if let rusqlite::Error::SqliteFailure(ffi_err, message) = error {
        match ffi_err.code {
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => return Some(true),
            ErrorCode::ReadOnly
            | ErrorCode::CannotOpen
            | ErrorCode::DiskFull
            | ErrorCode::SystemIoFailure
            | ErrorCode::PermissionDenied => return Some(false),
            _ => {}
        }
        if let Some(msg) = message {
            let lower = msg.to_ascii_lowercase();
            if lower.contains("not a database")
                || lower.contains("malformed")
                || lower.contains("corrupt")
            {
                return Some(true);
            }
            if lower.contains("readonly")
                || lower.contains("read-only")
                || lower.contains("disk full")
                || lower.contains("unable to open database file")
            {
                return Some(false);
            }
        }
    }
    None
}

fn classify_storage_error(error: StorageError) -> OpenFailure {
    match &error {
        StorageError::SchemaTooNew { .. } | StorageError::MigrationDefinition(_) => {
            OpenFailure::Fatal(error)
        }
        StorageError::Sqlite(sqlite) => match classify_sqlite_error(sqlite) {
            Some(true) => OpenFailure::Corrupt(error.to_string()),
            Some(false) => OpenFailure::Unwritable(error.to_string()),
            None => OpenFailure::Fatal(error),
        },
        StorageError::Migration { source, .. } => match classify_sqlite_error(source) {
            Some(true) => OpenFailure::Corrupt(error.to_string()),
            Some(false) => OpenFailure::Unwritable(error.to_string()),
            None => OpenFailure::Fatal(error),
        },
        _ => OpenFailure::Fatal(error),
    }
}

fn verify_quick_check(conn: &Connection) -> Result<(), StorageError> {
    let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::Sqlite(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT),
            Some(format!("PRAGMA quick_check failed: {check}")),
        )));
    }
    Ok(())
}

fn open_and_verify_file(path: &Path, now: i64) -> Result<Database, OpenFailure> {
    if path.exists() {
        let len = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        if len > 0 {
            // Inspect an existing file read-only first so SQLite never mutates
            // or unlinks `-wal`/`-shm` sidecars before quarantine can preserve
            // them intact.
            let probe = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| classify_storage_error(e.into()))?;
            verify_quick_check(&probe).map_err(classify_storage_error)?;
        }
    }
    let connection = Connection::open(path).map_err(|e| classify_storage_error(e.into()))?;
    verify_quick_check(&connection).map_err(classify_storage_error)?;
    let db = Database::from_connection(connection, now).map_err(classify_storage_error)?;
    // Verify the database is actually writable (catches read-only files/dirs
    // even when migrations and seeds are already applied).
    db.conn()
        .execute_batch("BEGIN IMMEDIATE; ROLLBACK;")
        .map_err(|e| classify_storage_error(e.into()))?;
    Ok(db)
}

fn quarantine_database_files(path: &Path, now: i64) -> std::io::Result<String> {
    let base_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("blay.db");
    let mut stamp = now;
    let mut quarantine_path = path.with_file_name(format!("{base_name}.corrupt-{stamp}"));
    while quarantine_path.exists() {
        stamp = stamp.saturating_add(1);
        quarantine_path = path.with_file_name(format!("{base_name}.corrupt-{stamp}"));
    }
    let quarantine_name = quarantine_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("blay.db.corrupt")
        .to_owned();

    if path.exists() {
        fs::rename(path, &quarantine_path)?;
    }
    for suffix in ["-wal", "-shm"] {
        let sidecar = append_suffix(path, suffix);
        if sidecar.exists() {
            let target = append_suffix(&quarantine_path, suffix);
            let _ = fs::rename(&sidecar, &target);
        }
    }
    Ok(quarantine_name)
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

fn configure(conn: &Connection) -> Result<(), StorageError> {
    conn.busy_timeout(Duration::from_secs(5))?;

    // `PRAGMA journal_mode` returns a row, so it must be queried instead of
    // executed. In-memory databases report "memory"; files should report "wal".
    let _journal_mode: String =
        conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // Enables bounded `PRAGMA incremental_vacuum` after retention deletes.
    // Must be set before the first table is created; existing databases keep
    // their prior mode until an explicit VACUUM.
    let _: i64 = conn
        .query_row("PRAGMA auto_vacuum = INCREMENTAL", [], |row| row.get(0))
        .unwrap_or(0);
    Ok(())
}
