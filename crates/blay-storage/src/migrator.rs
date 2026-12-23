use std::collections::HashSet;

use rusqlite::{params, Connection};

use crate::error::StorageError;

/// One forward-only schema migration embedded in the binary.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    pub version: i64,
    pub description: &'static str,
    pub sql: &'static str,
}

impl Migration {
    pub const fn new(version: i64, description: &'static str, sql: &'static str) -> Self {
        Self {
            version,
            description,
            sql,
        }
    }
}

/// Ordered list of every migration known to this build.
pub const MIGRATIONS: &[Migration] = &[
    Migration::new(
        1,
        "initial schema",
        include_str!("../migrations/0001_init.sql"),
    ),
    Migration::new(
        2,
        "persisted window geometry",
        include_str!("../migrations/0002_window_state.sql"),
    ),
    Migration::new(
        3,
        "companion modules, extra themes, reminders, weather cache, and dev workspaces",
        include_str!("../migrations/0003_companion_modules.sql"),
    ),
    Migration::new(
        4,
        "desktop pet window geometry",
        include_str!("../migrations/0004_pet_window.sql"),
    ),
];

fn validate_definition(migrations: &[Migration]) -> Result<(), StorageError> {
    let mut previous = 0_i64;
    for migration in migrations {
        if migration.version <= previous {
            return Err(StorageError::MigrationDefinition(format!(
                "migration versions must be positive and strictly increasing (got {} after {})",
                migration.version, previous
            )));
        }
        if migration.description.trim().is_empty() || migration.sql.trim().is_empty() {
            return Err(StorageError::MigrationDefinition(format!(
                "migration {} needs a description and SQL",
                migration.version
            )));
        }
        previous = migration.version;
    }
    Ok(())
}

fn applied_versions(conn: &Connection) -> Result<Vec<i64>, StorageError> {
    let mut statement = conn.prepare("SELECT version FROM schema_migrations ORDER BY version")?;
    let rows = statement.query_map([], |row| row.get::<_, i64>(0))?;
    let mut versions = Vec::new();
    for version in rows {
        versions.push(version?);
    }
    Ok(versions)
}

fn ensure_migration_table(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version     INTEGER PRIMARY KEY NOT NULL,
            applied_at  INTEGER NOT NULL,
            description TEXT NOT NULL
        );",
    )?;
    Ok(())
}

/// Applies pending migrations in order. Each migration runs in its own
/// transaction, so a failing statement rolls back the whole migration and the
/// version is not recorded. Already-applied migrations are skipped, making the
/// operation idempotent. Returns the versions applied by this call.
pub fn apply(conn: &mut Connection, migrations: &[Migration]) -> Result<Vec<i64>, StorageError> {
    validate_definition(migrations)?;
    ensure_migration_table(conn)?;

    let applied = applied_versions(conn)?;
    let applied_set: HashSet<i64> = applied.iter().copied().collect();
    let supported_max = migrations.iter().map(|m| m.version).max().unwrap_or(0);
    let found_max = applied.iter().copied().max().unwrap_or(0);
    if found_max > supported_max {
        return Err(StorageError::SchemaTooNew {
            found: found_max,
            supported: supported_max,
        });
    }

    let mut newly_applied = Vec::new();
    for migration in migrations {
        if applied_set.contains(&migration.version) {
            continue;
        }

        let transaction = conn.transaction()?;
        transaction
            .execute_batch(migration.sql)
            .map_err(|source| StorageError::Migration {
                version: migration.version,
                description: migration.description.to_owned(),
                source,
            })?;
        transaction
            .execute(
                "INSERT INTO schema_migrations (version, applied_at, description)
                 VALUES (?1, ?2, ?3)",
                params![
                    migration.version,
                    blay_core::time::unix_now(),
                    migration.description
                ],
            )
            .map_err(|source| StorageError::Migration {
                version: migration.version,
                description: migration.description.to_owned(),
                source,
            })?;
        transaction.commit()?;
        newly_applied.push(migration.version);
    }

    Ok(newly_applied)
}

/// Highest applied migration version, or 0 when nothing has been applied.
pub fn latest_applied(conn: &Connection) -> Result<i64, StorageError> {
    let version = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get::<_, i64>(0),
    )?;
    Ok(version)
}
