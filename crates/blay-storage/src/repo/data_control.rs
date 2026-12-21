//! Explicit user data deletion controls (DATA-11).
//!
//! All deletion functions run inside one transaction through the single DB
//! writer. They never run automatically and preserve settings and themes.

use rusqlite::{params, Connection};

use crate::error::StorageError;

/// Row counts removed by an explicit history deletion. Fields that the chosen
/// deletion scope does not touch stay zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeletionCounts {
    pub snapshots: usize,
    pub hourly: usize,
    pub daily: usize,
    pub activity_sessions: usize,
    pub break_sessions: usize,
    pub focus_sessions: usize,
    pub notifications: usize,
}

/// Deletes all metric history (minute snapshots and hourly rollups) and resets
/// metric and health columns in `daily_statistics`, preserving wellbeing rows.
pub fn delete_metrics_history(conn: &Connection, now: i64) -> Result<DeletionCounts, StorageError> {
    let transaction = conn.unchecked_transaction()?;
    let snapshots = transaction.execute("DELETE FROM system_snapshots", params![])?;
    let hourly = transaction.execute("DELETE FROM hourly_statistics", params![])?;
    transaction.execute(
        "UPDATE daily_statistics
         SET avg_cpu_pct = NULL, avg_ram_pct = NULL, max_temp_c = NULL,
             min_battery_pct = NULL, health_score_avg = NULL,
             health_coverage_pct = NULL, updated_at = ?1",
        params![now],
    )?;
    transaction.commit()?;
    Ok(DeletionCounts {
        snapshots,
        hourly,
        ..DeletionCounts::default()
    })
}

/// Deletes the notification delivery history. It contains only kind,
/// severity, and action — never notification body text.
pub fn delete_notification_history(conn: &Connection) -> Result<usize, StorageError> {
    let deleted = conn.execute("DELETE FROM notification_history", params![])?;
    Ok(deleted)
}

/// Deletes every history table: metrics, wellbeing sessions, daily rows, and
/// notification history. Settings and theme selection are configuration and
/// are kept until the user changes them explicitly.
pub fn delete_all_history(conn: &Connection) -> Result<DeletionCounts, StorageError> {
    let transaction = conn.unchecked_transaction()?;
    let snapshots = transaction.execute("DELETE FROM system_snapshots", params![])?;
    let hourly = transaction.execute("DELETE FROM hourly_statistics", params![])?;
    let daily = transaction.execute("DELETE FROM daily_statistics", params![])?;
    let activity_sessions = transaction.execute("DELETE FROM activity_sessions", params![])?;
    let break_sessions = transaction.execute("DELETE FROM break_sessions", params![])?;
    let focus_sessions = transaction.execute("DELETE FROM focus_sessions", params![])?;
    let notifications = transaction.execute("DELETE FROM notification_history", params![])?;
    let _ = transaction.execute_batch("PRAGMA incremental_vacuum(256);");
    transaction.commit()?;
    Ok(DeletionCounts {
        snapshots,
        hourly,
        daily,
        activity_sessions,
        break_sessions,
        focus_sessions,
        notifications,
    })
}

/// Returns the most recent Critical notification timestamp for one kind
/// (`action = 'shown'`), used to enforce the 15-minute cooldown.
pub fn last_critical_notification_ts(
    conn: &Connection,
    kind: &str,
) -> Result<Option<i64>, StorageError> {
    use rusqlite::OptionalExtension;
    let ts = conn
        .query_row(
            "SELECT MAX(ts) FROM notification_history
             WHERE kind = ?1 AND severity = 'critical' AND action = 'shown'",
            params![kind],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten();
    Ok(ts)
}
