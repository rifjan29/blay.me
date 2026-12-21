//! Integration tests for startup DB integrity checks, corrupt DB quarantine
//! (AC-DATA-03), and read-only/unwritable storage degradation (AC-DATA-04).

use std::fs;

use blay_storage::repo::settings::load_app_settings;
use blay_storage::{Database, DbWriter, StorageHealth};
use tempfile::tempdir;

#[test]
fn corrupt_database_is_quarantined_and_replaced_with_fresh_db() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("blay.db");
    let wal_path = dir.path().join("blay.db-wal");
    fs::write(&db_path, b"not a valid sqlite database header at all").unwrap();
    fs::write(&wal_path, b"stale wal bytes").unwrap();

    let (writer, health) = DbWriter::open_with_recovery(&db_path, 8, 1_767_225_600).unwrap();
    let quarantine_name = match health {
        StorageHealth::RecoveredFromCorruption { quarantine_file } => quarantine_file,
        other => panic!("expected corruption recovery, got {other:?}"),
    };
    assert_eq!(quarantine_name, "blay.db.corrupt-1767225600");
    assert!(dir.path().join(&quarantine_name).is_file());
    assert!(dir.path().join(format!("{quarantine_name}-wal")).is_file());

    // The newly created database is healthy, migrated, and usable.
    let settings = writer
        .client()
        .call(|conn| load_app_settings(conn))
        .unwrap();
    assert_eq!(
        settings.display_mode,
        blay_core::model::settings::DisplayMode::Floating
    );
    writer.shutdown().unwrap();

    // Re-opening the recovered database reports Healthy.
    let (_db, second_health) = Database::open_with_recovery(&db_path, 1_767_225_700).unwrap();
    assert_eq!(second_health, StorageHealth::Healthy);
}

#[test]
fn corrupt_quarantine_never_overwrites_previous_quarantine_file() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("blay.db");
    fs::write(&db_path, b"corrupt payload 1").unwrap();
    let existing_quarantine = dir.path().join("blay.db.corrupt-1767225600");
    fs::write(&existing_quarantine, b"earlier quarantine").unwrap();

    let (_db, health) = Database::open_with_recovery(&db_path, 1_767_225_600).unwrap();
    assert_eq!(
        health,
        StorageHealth::RecoveredFromCorruption {
            quarantine_file: "blay.db.corrupt-1767225601".to_owned()
        }
    );
    assert_eq!(
        fs::read(&existing_quarantine).unwrap(),
        b"earlier quarantine"
    );
    assert_eq!(
        fs::read(dir.path().join("blay.db.corrupt-1767225601")).unwrap(),
        b"corrupt payload 1"
    );
}

#[cfg(unix)]
#[test]
fn read_only_storage_degrades_to_in_memory_without_crashing() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("blay.db");
    // Create a valid database first, then lock the directory and file read-only.
    let initial = Database::open(&db_path).unwrap();
    drop(initial);
    fs::set_permissions(&db_path, fs::Permissions::from_mode(0o444)).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();

    let result = DbWriter::open_with_recovery(&db_path, 8, 1_767_225_600);

    // Restore permissions before asserting so tempdir cleanup always succeeds.
    let _ = fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755));
    let _ = fs::set_permissions(&db_path, fs::Permissions::from_mode(0o644));

    let (writer, health) = result.unwrap();
    match health {
        StorageHealth::DegradedInMemory { reason } => assert!(!reason.is_empty()),
        other => panic!("expected degraded in-memory storage, got {other:?}"),
    }
    let settings = writer
        .client()
        .call(|conn| load_app_settings(conn))
        .unwrap();
    assert!(settings.wellbeing.tracking_enabled);
    writer.shutdown().unwrap();
}
