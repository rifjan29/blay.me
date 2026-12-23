//! Wellbeing persistence: activity segments, daily wellbeing totals, break and
//! focus sessions, notification history, and history deletion (ADR-0008).
//!
//! All functions operate on the single writer connection. Activity snapshots
//! (partial flushes and final closures) are replaced rather than appended so
//! crash recovery never double-counts credited active time.

use std::collections::{BTreeMap, BTreeSet};

use blay_core::model::wellbeing::{
    ActivitySegment, ActivityState, BreakSession, BreakSource, BreakStatus, DailyStatistics,
    FocusSession, FocusStatus, HourlyActivity, NotificationAction, NotificationKind,
    NotificationRecord, NotificationSeverity,
};
use blay_core::time::local_day_bounds;
use chrono::{Datelike, Local, TimeZone, Timelike};
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::StorageError;

/// Adds signed wellbeing deltas to one local day's row, preserving the metric
/// columns and clamping every counter at zero.
#[allow(clippy::too_many_arguments)]
fn add_daily_deltas(
    conn: &Connection,
    day_key: &str,
    active_delta: i64,
    idle_delta: i64,
    locked_delta: i64,
    focus_delta: i64,
    break_delta: i64,
    breaks_delta: i64,
    now: i64,
) -> Result<(), StorageError> {
    conn.execute(
        "INSERT INTO daily_statistics (
            day_key, active_seconds, idle_seconds, locked_seconds,
            focus_seconds, break_seconds, breaks_completed, updated_at
        ) VALUES (?1, MAX(0, ?2), MAX(0, ?3), MAX(0, ?4), MAX(0, ?5), MAX(0, ?6), MAX(0, ?7), ?8)
        ON CONFLICT(day_key) DO UPDATE SET
            active_seconds = MAX(0, daily_statistics.active_seconds + ?2),
            idle_seconds = MAX(0, daily_statistics.idle_seconds + ?3),
            locked_seconds = MAX(0, daily_statistics.locked_seconds + ?4),
            focus_seconds = MAX(0, daily_statistics.focus_seconds + ?5),
            break_seconds = MAX(0, daily_statistics.break_seconds + ?6),
            breaks_completed = MAX(0, daily_statistics.breaks_completed + ?7),
            updated_at = excluded.updated_at",
        params![
            day_key,
            active_delta,
            idle_delta,
            locked_delta,
            focus_delta,
            break_delta,
            breaks_delta,
            now
        ],
    )?;
    Ok(())
}

fn as_seconds(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Persists one activity segment snapshot and updates `daily_statistics` with
/// the difference versus any previous snapshot of the same segment. `pieces`
/// are already split per local day by the engine.
pub fn apply_activity_segment(
    conn: &Connection,
    segment_started_at: i64,
    pieces: &[ActivitySegment],
    now: i64,
) -> Result<(), StorageError> {
    if pieces.is_empty() {
        return Ok(());
    }
    let first_started = pieces
        .iter()
        .map(|piece| piece.started_at)
        .min()
        .unwrap_or(segment_started_at);
    let last_started = pieces
        .iter()
        .map(|piece| piece.started_at)
        .max()
        .unwrap_or(segment_started_at);

    let transaction = conn.unchecked_transaction()?;

    // Snapshot previously persisted pieces for this open segment.
    let mut old_totals: BTreeMap<(String, ActivityState), i64> = BTreeMap::new();
    {
        let mut statement = transaction.prepare(
            "SELECT day_key, state, duration_s FROM activity_sessions
             WHERE started_at >= ?1 AND started_at <= ?2",
        )?;
        let rows = statement.query_map(params![first_started, last_started], |row| {
            let day_key: String = row.get(0)?;
            let state: String = row.get(1)?;
            let duration: i64 = row.get(2)?;
            Ok((day_key, state, duration))
        })?;
        for row in rows {
            let (day_key, state, duration) = row?;
            let Some(state) = ActivityState::parse(&state) else {
                return Err(StorageError::InvalidWellbeing(format!(
                    "unknown activity state {state:?}"
                )));
            };
            old_totals
                .entry((day_key, state))
                .and_modify(|value| *value = value.saturating_add(duration))
                .or_insert(duration);
        }
    }
    transaction.execute(
        "DELETE FROM activity_sessions WHERE started_at >= ?1 AND started_at <= ?2",
        params![first_started, last_started],
    )?;

    let mut new_totals: BTreeMap<(String, ActivityState), i64> = BTreeMap::new();
    {
        let mut insert = transaction.prepare(
            "INSERT INTO activity_sessions (
                day_key, state, started_at, ended_at, duration_s, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for piece in pieces {
            if piece.day_key.len() != 10 {
                return Err(StorageError::InvalidWellbeing(format!(
                    "invalid day_key {:?}",
                    piece.day_key
                )));
            }
            if piece.ended_at < piece.started_at {
                return Err(StorageError::InvalidWellbeing(
                    "activity segment ends before it starts".to_owned(),
                ));
            }
            insert.execute(params![
                piece.day_key,
                piece.state.as_str(),
                piece.started_at,
                piece.ended_at,
                as_seconds(piece.duration_s),
                now
            ])?;
            new_totals
                .entry((piece.day_key.clone(), piece.state))
                .and_modify(|value| *value = value.saturating_add(as_seconds(piece.duration_s)))
                .or_insert(as_seconds(piece.duration_s));
        }
    }

    let mut touched_days: BTreeSet<String> = BTreeSet::new();
    for (day, _) in old_totals.keys() {
        touched_days.insert(day.clone());
    }
    for (day, _) in new_totals.keys() {
        touched_days.insert(day.clone());
    }
    for day in touched_days {
        let delta = |state: ActivityState| -> i64 {
            let new = new_totals.get(&(day.clone(), state)).copied().unwrap_or(0);
            let old = old_totals.get(&(day.clone(), state)).copied().unwrap_or(0);
            new.saturating_sub(old)
        };
        add_daily_deltas(
            &transaction,
            &day,
            delta(ActivityState::Active),
            delta(ActivityState::Idle),
            delta(ActivityState::Locked),
            0,
            0,
            0,
            now,
        )?;
    }

    transaction.commit()?;
    Ok(())
}

/// Persists a new in-progress break session and returns its row id.
pub fn start_break_session(
    conn: &Connection,
    started_at: i64,
    planned_seconds: u64,
    source: BreakSource,
    now: i64,
) -> Result<i64, StorageError> {
    conn.execute(
        "INSERT INTO break_sessions (
            started_at, ended_at, planned_seconds, actual_seconds, status, source, created_at
         ) VALUES (?1, NULL, ?2, NULL, 'in_progress', ?3, ?4)",
        params![
            started_at,
            as_seconds(planned_seconds),
            source.as_str(),
            now
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Splits `total_seconds` across the local days overlapped by `[started_at,
/// ended_at]`, proportionally to wall-clock overlap. Returns `(day_key,
/// seconds)` sorted chronologically. A zero-length interval attributes all
/// seconds to the start day.
fn split_seconds_by_local_day(
    started_at: i64,
    ended_at: i64,
    total_seconds: u64,
) -> Vec<(String, u64)> {
    let end = ended_at.max(started_at);
    let mut days: Vec<(String, i64, i64)> = Vec::new();
    let mut cursor = started_at;
    let mut guard = 0_u32;
    while guard < 400 {
        guard += 1;
        let (day_key, day_start, day_end) = local_day_bounds(cursor);
        let next = day_end.max(cursor.saturating_add(1));
        let segment_start = cursor.max(day_start);
        let segment_end = end.min(next).max(segment_start);
        let overlap = segment_end.saturating_sub(segment_start);
        days.push((day_key, overlap, 0));
        if segment_end >= end || next <= cursor {
            break;
        }
        cursor = next;
    }
    if days.is_empty() {
        return vec![(local_day_bounds(started_at).0, total_seconds)];
    }
    let total_overlap: i128 = days
        .iter()
        .map(|(_, overlap, _)| i128::from(*overlap))
        .sum();
    if total_overlap <= 0 || total_seconds == 0 {
        let mut result: Vec<(String, u64)> = days
            .into_iter()
            .map(|(day_key, _, _)| (day_key, 0))
            .collect();
        if result.is_empty() {
            result.push((local_day_bounds(started_at).0, total_seconds));
        } else {
            result[0].1 = total_seconds;
        }
        return result;
    }
    let total = i128::from(total_seconds);
    let mut allocated: u64 = 0;
    let mut result: Vec<(String, u64)> = Vec::new();
    for (index, (day_key, overlap, _)) in days.iter().enumerate() {
        let seconds = if index + 1 == days.len() {
            total_seconds.saturating_sub(allocated)
        } else {
            let share = (total * i128::from(*overlap)) / total_overlap;
            u64::try_from(share).unwrap_or(0)
        };
        allocated = allocated.saturating_add(seconds);
        result.push((day_key.clone(), seconds));
    }
    result
}

/// Finalizes a break session and adds actual break seconds and completion
/// count to `daily_statistics`. `actual_seconds` may be smaller than wall time
/// when Relax was paused during suspend.
pub fn finish_break_session(
    conn: &Connection,
    id: i64,
    ended_at: i64,
    actual_seconds: u64,
    status: BreakStatus,
    now: i64,
) -> Result<(), StorageError> {
    let transaction = conn.unchecked_transaction()?;
    let started_at: Option<i64> = transaction
        .query_row(
            "SELECT started_at FROM break_sessions WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(started_at) = started_at else {
        return Err(StorageError::InvalidWellbeing(format!(
            "break session {id} does not exist"
        )));
    };
    transaction.execute(
        "UPDATE break_sessions
         SET ended_at = ?2, actual_seconds = ?3, status = ?4
         WHERE id = ?1",
        params![
            id,
            ended_at.max(started_at),
            as_seconds(actual_seconds),
            status.as_str()
        ],
    )?;
    let actual_i64 = as_seconds(actual_seconds);
    if actual_i64 > 0 {
        for (day_key, seconds) in split_seconds_by_local_day(started_at, ended_at, actual_seconds) {
            if seconds == 0 {
                continue;
            }
            add_daily_deltas(
                &transaction,
                &day_key,
                0,
                0,
                0,
                0,
                as_seconds(seconds),
                0,
                now,
            )?;
        }
    }
    if status == BreakStatus::Completed {
        let completion_day = local_day_bounds(ended_at.max(started_at)).0;
        add_daily_deltas(&transaction, &completion_day, 0, 0, 0, 0, 0, 1, now)?;
    }
    transaction.commit()?;
    Ok(())
}

/// Starts a focus session and returns its row id.
pub fn start_focus_session(
    conn: &Connection,
    started_at: i64,
    now: i64,
) -> Result<i64, StorageError> {
    conn.execute(
        "INSERT INTO focus_sessions (started_at, ended_at, active_seconds, status, created_at)
         VALUES (?1, NULL, 0, 'in_progress', ?2)",
        params![started_at, now],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Finalizes a focus session and adds its active seconds to `daily_statistics`
/// split across local days.
pub fn finish_focus_session(
    conn: &Connection,
    id: i64,
    ended_at: i64,
    active_seconds: u64,
    status: FocusStatus,
    now: i64,
) -> Result<(), StorageError> {
    let transaction = conn.unchecked_transaction()?;
    let started_at: Option<i64> = transaction
        .query_row(
            "SELECT started_at FROM focus_sessions WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(started_at) = started_at else {
        return Err(StorageError::InvalidWellbeing(format!(
            "focus session {id} does not exist"
        )));
    };
    transaction.execute(
        "UPDATE focus_sessions
         SET ended_at = ?2, active_seconds = ?3, status = ?4
         WHERE id = ?1",
        params![
            id,
            ended_at.max(started_at),
            as_seconds(active_seconds),
            status.as_str()
        ],
    )?;
    if active_seconds > 0 {
        for (day_key, seconds) in split_seconds_by_local_day(started_at, ended_at, active_seconds) {
            if seconds == 0 {
                continue;
            }
            add_daily_deltas(
                &transaction,
                &day_key,
                0,
                0,
                0,
                as_seconds(seconds),
                0,
                0,
                now,
            )?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Appends one notification history entry.
#[allow(clippy::too_many_arguments)]
pub fn insert_notification_history(
    conn: &Connection,
    ts: i64,
    kind: NotificationKind,
    severity: NotificationSeverity,
    action: NotificationAction,
    snooze_until: Option<i64>,
    now: i64,
) -> Result<i64, StorageError> {
    conn.execute(
        "INSERT INTO notification_history (
            ts, kind, severity, action, snooze_until, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            ts,
            kind.as_str(),
            severity.as_str(),
            action.as_str(),
            snooze_until,
            now
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

fn parse_severity(value: &str) -> Result<NotificationSeverity, StorageError> {
    match value {
        "info" => Ok(NotificationSeverity::Info),
        "warning" => Ok(NotificationSeverity::Warning),
        "critical" => Ok(NotificationSeverity::Critical),
        other => Err(StorageError::InvalidWellbeing(format!(
            "unknown notification severity {other:?}"
        ))),
    }
}

fn parse_kind(value: &str) -> Result<NotificationKind, StorageError> {
    match value {
        "break" => Ok(NotificationKind::Break),
        "thermal" => Ok(NotificationKind::Thermal),
        "storage" => Ok(NotificationKind::Storage),
        "battery" => Ok(NotificationKind::Battery),
        "system" => Ok(NotificationKind::System),
        "weather" => Ok(NotificationKind::Weather),
        "prayer" => Ok(NotificationKind::Prayer),
        "reminder" => Ok(NotificationKind::Reminder),
        "developer" => Ok(NotificationKind::Developer),
        "focus" => Ok(NotificationKind::Focus),
        other => Err(StorageError::InvalidWellbeing(format!(
            "unknown notification kind {other:?}"
        ))),
    }
}

fn parse_action(value: &str) -> Result<NotificationAction, StorageError> {
    match value {
        "shown" => Ok(NotificationAction::Shown),
        "snoozed" => Ok(NotificationAction::Snoozed),
        "opened_relax" => Ok(NotificationAction::OpenedRelax),
        "dismissed" => Ok(NotificationAction::Dismissed),
        other => Err(StorageError::InvalidWellbeing(format!(
            "unknown notification action {other:?}"
        ))),
    }
}

type BreakRow = (i64, i64, Option<i64>, i64, Option<i64>, String, String);

fn map_break_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<BreakRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
    ))
}

/// Lists recent break sessions, newest first.
pub fn list_break_sessions(
    conn: &Connection,
    limit: u32,
) -> Result<Vec<BreakSession>, StorageError> {
    let mut statement = conn.prepare(
        "SELECT id, started_at, ended_at, planned_seconds, actual_seconds, status, source
         FROM break_sessions ORDER BY started_at DESC, id DESC LIMIT ?1",
    )?;
    let rows = statement.query_map(params![i64::from(limit.max(1))], map_break_row)?;
    let mut sessions = Vec::new();
    for row in rows {
        let (id, started_at, ended_at, planned, actual, status, source) = row?;
        let status = BreakStatus::parse(&status).ok_or_else(|| {
            StorageError::InvalidWellbeing(format!("unknown break status {status:?}"))
        })?;
        let source = BreakSource::parse(&source).ok_or_else(|| {
            StorageError::InvalidWellbeing(format!("unknown break source {source:?}"))
        })?;
        sessions.push(BreakSession {
            id,
            started_at,
            ended_at,
            planned_seconds: u64::try_from(planned).unwrap_or(0),
            actual_seconds: actual.and_then(|value| u64::try_from(value).ok()),
            status,
            source,
        });
    }
    Ok(sessions)
}

/// Lists recent focus sessions, newest first.
pub fn list_focus_sessions(
    conn: &Connection,
    limit: u32,
) -> Result<Vec<FocusSession>, StorageError> {
    let mut statement = conn.prepare(
        "SELECT id, started_at, ended_at, active_seconds, status
         FROM focus_sessions ORDER BY started_at DESC, id DESC LIMIT ?1",
    )?;
    let rows = statement.query_map(params![i64::from(limit.max(1))], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, Option<i64>>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, String>(4)?,
        ))
    })?;
    let mut sessions = Vec::new();
    for row in rows {
        let (id, started_at, ended_at, active_seconds, status) = row?;
        let status = FocusStatus::parse(&status).ok_or_else(|| {
            StorageError::InvalidWellbeing(format!("unknown focus status {status:?}"))
        })?;
        sessions.push(FocusSession {
            id,
            started_at,
            ended_at,
            active_seconds: u64::try_from(active_seconds).unwrap_or(0),
            status,
        });
    }
    Ok(sessions)
}

/// Lists recent notification history entries, newest first.
pub fn list_notification_history(
    conn: &Connection,
    limit: u32,
) -> Result<Vec<NotificationRecord>, StorageError> {
    let mut statement = conn.prepare(
        "SELECT id, ts, kind, severity, action, snooze_until
         FROM notification_history ORDER BY ts DESC, id DESC LIMIT ?1",
    )?;
    let rows = statement.query_map(params![i64::from(limit.max(1))], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, Option<i64>>(5)?,
        ))
    })?;
    let mut records = Vec::new();
    for row in rows {
        let (id, ts, kind, severity, action, snooze_until) = row?;
        records.push(NotificationRecord {
            id,
            ts,
            kind: parse_kind(&kind)?,
            severity: parse_severity(&severity)?,
            action: parse_action(&action)?,
            snooze_until,
        });
    }
    Ok(records)
}

type DailyRow = (
    String,
    i64,
    i64,
    i64,
    i64,
    i64,
    i64,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<i64>,
    Option<i64>,
);

fn map_daily_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DailyRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
        row.get(11)?,
        row.get(12)?,
    ))
}

fn into_daily(row: DailyRow) -> DailyStatistics {
    let (
        day_key,
        active,
        idle,
        locked,
        focus,
        break_secs,
        breaks,
        avg_cpu,
        avg_ram,
        max_temp,
        min_battery,
        health_avg,
        coverage,
    ) = row;
    DailyStatistics {
        day_key,
        active_seconds: u64::try_from(active).unwrap_or(0),
        idle_seconds: u64::try_from(idle).unwrap_or(0),
        locked_seconds: u64::try_from(locked).unwrap_or(0),
        focus_seconds: u64::try_from(focus).unwrap_or(0),
        break_seconds: u64::try_from(break_secs).unwrap_or(0),
        breaks_completed: u64::try_from(breaks).unwrap_or(0),
        avg_cpu_pct: avg_cpu,
        avg_ram_pct: avg_ram,
        max_temp_c: max_temp,
        min_battery_pct: min_battery,
        health_score_avg: health_avg,
        health_coverage_pct: coverage,
    }
}

const DAILY_COLUMNS: &str = "day_key, active_seconds, idle_seconds, locked_seconds, focus_seconds, break_seconds, breaks_completed, avg_cpu_pct, avg_ram_pct, max_temp_c, min_battery_pct, health_score_avg, health_coverage_pct";

/// Returns one day's statistics row when it exists.
pub fn get_daily_statistics(
    conn: &Connection,
    day_key: &str,
) -> Result<Option<DailyStatistics>, StorageError> {
    let sql = format!("SELECT {DAILY_COLUMNS} FROM daily_statistics WHERE day_key = ?1");
    let row = conn
        .query_row(&sql, params![day_key], map_daily_row)
        .optional()?;
    Ok(row.map(into_daily))
}

/// Returns daily rows in `[from_day_key, to_day_key]` ordered by date.
pub fn list_daily_statistics(
    conn: &Connection,
    from_day_key: &str,
    to_day_key: &str,
) -> Result<Vec<DailyStatistics>, StorageError> {
    let sql = format!(
        "SELECT {DAILY_COLUMNS} FROM daily_statistics
         WHERE day_key >= ?1 AND day_key <= ?2 ORDER BY day_key ASC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![from_day_key, to_day_key], map_daily_row)?;
    let mut result = Vec::new();
    for row in rows {
        result.push(into_daily(row?));
    }
    Ok(result)
}

fn local_hour(ts: i64) -> u8 {
    match Local.timestamp_opt(ts, 0).single() {
        Some(datetime) => u8::try_from(datetime.hour()).unwrap_or(0),
        None => 0,
    }
}

/// Builds the 24-hour activity timeline for one local day, splitting segments
/// that cross hour boundaries.
pub fn hourly_activity(
    conn: &Connection,
    day_key: &str,
) -> Result<Vec<HourlyActivity>, StorageError> {
    let mut buckets = [HourlyActivity::default(); 24];
    for (hour, bucket) in buckets.iter_mut().enumerate() {
        bucket.hour = u8::try_from(hour).unwrap_or(0);
    }
    let mut statement = conn.prepare(
        "SELECT state, started_at, duration_s FROM activity_sessions
         WHERE day_key = ?1 ORDER BY started_at ASC",
    )?;
    let rows = statement.query_map(params![day_key], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows {
        let (state, started_at, duration) = row?;
        let Some(state) = ActivityState::parse(&state) else {
            continue;
        };
        let mut remaining = u64::try_from(duration).unwrap_or(0);
        let mut cursor = started_at;
        let mut guard = 0_u32;
        while remaining > 0 && guard < 24 * 4 {
            guard += 1;
            let hour = usize::from(local_hour(cursor).min(23));
            let into_hour = match Local.timestamp_opt(cursor, 0).single() {
                Some(datetime) => u64::from(datetime.minute()) * 60 + u64::from(datetime.second()),
                None => 0,
            };
            let until_next_hour = 3_600_u64.saturating_sub(into_hour).max(1);
            let take = remaining.min(until_next_hour);
            let bucket = &mut buckets[hour];
            match state {
                ActivityState::Active => {
                    bucket.active_seconds = bucket.active_seconds.saturating_add(take)
                }
                ActivityState::Idle => {
                    bucket.idle_seconds = bucket.idle_seconds.saturating_add(take)
                }
                ActivityState::Locked => {
                    bucket.locked_seconds = bucket.locked_seconds.saturating_add(take)
                }
                ActivityState::Asleep => {}
            }
            remaining -= take;
            cursor = cursor.saturating_add(i64::try_from(take).unwrap_or(i64::MAX));
        }
    }
    Ok(buckets.to_vec())
}

/// Marks any session left in progress by a crash or forced exit as
/// interrupted. Returns the number of affected break and focus sessions.
pub fn reconcile_incomplete_sessions(
    conn: &Connection,
    now: i64,
) -> Result<(usize, usize), StorageError> {
    let breaks = conn.execute(
        "UPDATE break_sessions
         SET status = 'interrupted',
             ended_at = COALESCE(ended_at, started_at),
             actual_seconds = COALESCE(actual_seconds, 0)
         WHERE status = 'in_progress'",
        params![],
    )?;
    let focus = conn.execute(
        "UPDATE focus_sessions
         SET status = 'interrupted',
             ended_at = COALESCE(ended_at, started_at)
         WHERE status = 'in_progress'",
        params![],
    )?;
    let _ = now;
    Ok((breaks, focus))
}

/// Deletes all activity segments, break/focus sessions, notification history,
/// and resets the wellbeing columns of `daily_statistics` (metric columns are
/// preserved). Runs in one transaction.
pub fn delete_wellbeing_history(conn: &Connection, now: i64) -> Result<(), StorageError> {
    let transaction = conn.unchecked_transaction()?;
    transaction.execute("DELETE FROM activity_sessions", params![])?;
    transaction.execute("DELETE FROM break_sessions", params![])?;
    transaction.execute("DELETE FROM focus_sessions", params![])?;
    transaction.execute("DELETE FROM notification_history", params![])?;
    transaction.execute(
        "UPDATE daily_statistics
         SET active_seconds = 0, idle_seconds = 0, locked_seconds = 0,
             focus_seconds = 0, break_seconds = 0, breaks_completed = 0,
             updated_at = ?1",
        params![now],
    )?;
    transaction.commit()?;
    Ok(())
}

/// Computes the deterministic local date key used by tests and diagnostics.
pub fn local_date_key(ts: i64) -> String {
    let Some(utc) = chrono::DateTime::from_timestamp(ts, 0) else {
        return "1970-01-01".to_owned();
    };
    let date = utc.with_timezone(&Local).date_naive();
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;
    use blay_core::time::local_day_bounds;

    fn segment(day_key: &str, start: i64, end: i64, state: ActivityState) -> ActivitySegment {
        ActivitySegment {
            day_key: day_key.to_owned(),
            state,
            started_at: start,
            ended_at: end,
            duration_s: u64::try_from(end - start).unwrap_or(0),
        }
    }

    #[test]
    fn activity_snapshots_replace_instead_of_double_counting() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        let wall = 1_767_225_600_i64;
        let (day_key, _, _) = local_day_bounds(wall);
        let partial = vec![segment(&day_key, wall, wall + 60, ActivityState::Active)];
        apply_activity_segment(conn, wall, &partial, 1).unwrap();
        let row = get_daily_statistics(conn, &day_key).unwrap().unwrap();
        assert_eq!(row.active_seconds, 60);

        // Final closure extends the same segment to 120s.
        let final_piece = vec![segment(&day_key, wall, wall + 120, ActivityState::Active)];
        apply_activity_segment(conn, wall, &final_piece, 2).unwrap();
        let row = get_daily_statistics(conn, &day_key).unwrap().unwrap();
        assert_eq!(row.active_seconds, 120);
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM activity_sessions", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 1);

        // Idle edge correction shrinks credited active time.
        let corrected = vec![segment(&day_key, wall, wall + 10, ActivityState::Active)];
        apply_activity_segment(conn, wall, &corrected, 3).unwrap();
        let row = get_daily_statistics(conn, &day_key).unwrap().unwrap();
        assert_eq!(row.active_seconds, 10);

        // A following idle segment starts at the corrected edge.
        let idle = vec![segment(&day_key, wall + 10, wall + 70, ActivityState::Idle)];
        apply_activity_segment(conn, wall + 10, &idle, 4).unwrap();
        let row = get_daily_statistics(conn, &day_key).unwrap().unwrap();
        assert_eq!(row.active_seconds, 10);
        assert_eq!(row.idle_seconds, 60);
    }

    #[test]
    fn midnight_segment_replacements_update_both_days() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        let (_, _, day_end) = local_day_bounds(1_767_225_600);
        let wall = day_end - 30;
        let day1 = local_day_bounds(wall).0;
        let day2 = local_day_bounds(day_end).0;
        let pieces = vec![
            segment(&day1, wall, day_end, ActivityState::Active),
            segment(&day2, day_end, day_end + 30, ActivityState::Active),
        ];
        apply_activity_segment(conn, wall, &pieces, 1).unwrap();
        assert_eq!(
            get_daily_statistics(conn, &day1)
                .unwrap()
                .unwrap()
                .active_seconds,
            30
        );
        assert_eq!(
            get_daily_statistics(conn, &day2)
                .unwrap()
                .unwrap()
                .active_seconds,
            30
        );
        // Replacing the same snapshot (partial -> final) must not duplicate.
        apply_activity_segment(conn, wall, &pieces, 2).unwrap();
        assert_eq!(
            get_daily_statistics(conn, &day1)
                .unwrap()
                .unwrap()
                .active_seconds,
            30
        );
        assert_eq!(
            get_daily_statistics(conn, &day2)
                .unwrap()
                .unwrap()
                .active_seconds,
            30
        );
        let total: i64 = conn
            .query_row("SELECT SUM(duration_s) FROM activity_sessions", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(total, 60);
    }

    #[test]
    fn break_and_focus_sessions_update_daily_statistics() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        let wall = 1_767_225_600_i64;
        let day = local_day_bounds(wall).0;

        let break_id = start_break_session(conn, wall, 300, BreakSource::Reminder, wall).unwrap();
        finish_break_session(conn, break_id, wall + 280, 280, BreakStatus::Completed, 10).unwrap();
        let row = get_daily_statistics(conn, &day).unwrap().unwrap();
        assert_eq!(row.break_seconds, 280);
        assert_eq!(row.breaks_completed, 1);

        let interrupted =
            start_break_session(conn, wall + 500, 300, BreakSource::Manual, wall).unwrap();
        finish_break_session(
            conn,
            interrupted,
            wall + 530,
            30,
            BreakStatus::Interrupted,
            20,
        )
        .unwrap();
        let row = get_daily_statistics(conn, &day).unwrap().unwrap();
        assert_eq!(row.break_seconds, 310);
        assert_eq!(row.breaks_completed, 1);

        let focus_id = start_focus_session(conn, wall + 1000, wall).unwrap();
        finish_focus_session(conn, focus_id, wall + 1600, 600, FocusStatus::Completed, 30).unwrap();
        let row = get_daily_statistics(conn, &day).unwrap().unwrap();
        assert_eq!(row.focus_seconds, 600);

        let sessions = list_break_sessions(conn, 10).unwrap();
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].status, BreakStatus::Interrupted);
        assert_eq!(sessions[1].status, BreakStatus::Completed);
        let focuses = list_focus_sessions(conn, 10).unwrap();
        assert_eq!(focuses.len(), 1);
        assert_eq!(focuses[0].active_seconds, 600);
    }

    #[test]
    fn hourly_timeline_splits_segments_across_hour_boundaries() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        let (day_key, day_start, _) = local_day_bounds(1_767_225_600);
        // Segment spanning the 01:00 boundary if day starts at local midnight.
        let segment_start = day_start + 3_500;
        let pieces = vec![segment(
            &day_key,
            segment_start,
            segment_start + 700,
            ActivityState::Active,
        )];
        apply_activity_segment(conn, segment_start, &pieces, 1).unwrap();
        let timeline = hourly_activity(conn, &day_key).unwrap();
        assert_eq!(timeline.len(), 24);
        assert_eq!(timeline[0].active_seconds, 100);
        assert_eq!(timeline[1].active_seconds, 600);
        let total: u64 = timeline.iter().map(|slice| slice.active_seconds).sum();
        assert_eq!(total, 700);
    }

    #[test]
    fn notification_history_logs_and_deletes_with_wellbeing_records() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        let wall = 1_767_225_600_i64;
        insert_notification_history(
            conn,
            wall,
            NotificationKind::Break,
            NotificationSeverity::Info,
            NotificationAction::Shown,
            None,
            wall,
        )
        .unwrap();
        insert_notification_history(
            conn,
            wall + 5,
            NotificationKind::Break,
            NotificationSeverity::Info,
            NotificationAction::Snoozed,
            Some(wall + 605),
            wall + 5,
        )
        .unwrap();
        let history = list_notification_history(conn, 10).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].action, NotificationAction::Snoozed);
        assert_eq!(history[0].snooze_until, Some(wall + 605));
        assert_eq!(history[1].action, NotificationAction::Shown);

        // Preserve metric columns when wellbeing history is deleted.
        let day_key = local_day_bounds(wall).0;
        conn.execute(
            "INSERT INTO daily_statistics (day_key, active_seconds, avg_cpu_pct, updated_at)
             VALUES (?1, 100, 42.0, 1)",
            params![day_key],
        )
        .unwrap();
        delete_wellbeing_history(conn, 99).unwrap();
        let row = get_daily_statistics(conn, &day_key).unwrap().unwrap();
        assert_eq!(row.active_seconds, 0);
        assert_eq!(row.avg_cpu_pct, Some(42.0));
        assert!(list_notification_history(conn, 10).unwrap().is_empty());
    }

    #[test]
    fn reconcile_marks_incomplete_sessions_interrupted() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn();
        start_break_session(conn, 100, 300, BreakSource::Reminder, 100).unwrap();
        start_focus_session(conn, 200, 200).unwrap();
        let (breaks, focus) = reconcile_incomplete_sessions(conn, 300).unwrap();
        assert_eq!((breaks, focus), (1, 1));
        assert_eq!(
            list_break_sessions(conn, 5).unwrap()[0].status,
            BreakStatus::Interrupted
        );
        assert_eq!(
            list_focus_sessions(conn, 5).unwrap()[0].status,
            FocusStatus::Interrupted
        );
    }

    #[test]
    fn split_seconds_by_local_day_preserves_total() {
        let (_, _, day_end) = local_day_bounds(1_767_225_600);
        let wall = day_end - 10;
        let split = split_seconds_by_local_day(wall, day_end + 30, 20);
        assert_eq!(split.len(), 2);
        assert_eq!(split.iter().map(|(_, seconds)| *seconds).sum::<u64>(), 20);
        assert_eq!(split[0].1, 5);
        assert_eq!(split[1].1, 15);
    }
}
