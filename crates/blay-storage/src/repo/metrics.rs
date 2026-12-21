use blay_core::model::settings::RetentionConfig;
use blay_core::model::telemetry::MinuteSnapshot;
use blay_core::time::local_day_bounds;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;

use crate::error::StorageError;

fn as_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn opt_i64(value: Option<u64>) -> Option<i64> {
    value.map(as_i64)
}

fn opt_u32(value: Option<u32>) -> Option<i64> {
    value.map(i64::from)
}

/// Serialized into `system_snapshots.extra_json`: per-minute peaks, the reason
/// for every unavailable metric, and per-group sample counts.
fn extra_json(snapshot: &MinuteSnapshot) -> Result<String, StorageError> {
    let document = json!({
        "peaks": {
            "cpu_pct": snapshot.peaks.cpu_pct,
            "temp_c": snapshot.peaks.temp_c,
            "fan_rpm": snapshot.peaks.fan_rpm,
            "gpu_pct": snapshot.peaks.gpu_pct,
        },
        "unavailable": snapshot.unavailable,
        "samples": snapshot.sample_counts,
    });
    Ok(serde_json::to_string(&document)?)
}

/// Inserts or replaces the single aggregated row for one minute bucket.
/// Unavailable metrics are stored as SQL NULL, never zero.
pub fn insert_minute_snapshot(
    conn: &Connection,
    snapshot: &MinuteSnapshot,
    created_at: i64,
) -> Result<(), StorageError> {
    let extra = extra_json(snapshot)?;
    conn.execute(
        "INSERT INTO system_snapshots (
            ts, cpu_pct, cpu_freq_mhz, ram_used_bytes, ram_total_bytes,
            swap_used_bytes, swap_total_bytes, gpu_pct, gpu_temp_c, temp_c, fan_rpm,
            disk_used_bytes, disk_total_bytes, battery_pct, battery_charging,
            battery_health_pct, battery_power_w, net_rx_bps, net_tx_bps, uptime_s,
            health_score, health_coverage_pct, extra_json, created_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
            ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24
        )
        ON CONFLICT(ts) DO UPDATE SET
            cpu_pct = excluded.cpu_pct,
            cpu_freq_mhz = excluded.cpu_freq_mhz,
            ram_used_bytes = excluded.ram_used_bytes,
            ram_total_bytes = excluded.ram_total_bytes,
            swap_used_bytes = excluded.swap_used_bytes,
            swap_total_bytes = excluded.swap_total_bytes,
            gpu_pct = excluded.gpu_pct,
            gpu_temp_c = excluded.gpu_temp_c,
            temp_c = excluded.temp_c,
            fan_rpm = excluded.fan_rpm,
            disk_used_bytes = excluded.disk_used_bytes,
            disk_total_bytes = excluded.disk_total_bytes,
            battery_pct = excluded.battery_pct,
            battery_charging = excluded.battery_charging,
            battery_health_pct = excluded.battery_health_pct,
            battery_power_w = excluded.battery_power_w,
            net_rx_bps = excluded.net_rx_bps,
            net_tx_bps = excluded.net_tx_bps,
            uptime_s = excluded.uptime_s,
            health_score = excluded.health_score,
            health_coverage_pct = excluded.health_coverage_pct,
            extra_json = excluded.extra_json,
            created_at = excluded.created_at",
        params![
            snapshot.bucket_ts,
            snapshot.cpu_pct,
            snapshot.cpu_freq_mhz,
            opt_i64(snapshot.ram_used_bytes),
            opt_i64(snapshot.ram_total_bytes),
            opt_i64(snapshot.swap_used_bytes),
            opt_i64(snapshot.swap_total_bytes),
            snapshot.gpu_pct,
            snapshot.gpu_temp_c,
            snapshot.temp_c,
            opt_u32(snapshot.fan_rpm),
            opt_i64(snapshot.disk_used_bytes),
            opt_i64(snapshot.disk_total_bytes),
            snapshot.battery_pct,
            snapshot.battery_charging.map(i64::from),
            snapshot.battery_health_pct,
            snapshot.battery_power_w,
            opt_i64(snapshot.net_rx_bps),
            opt_i64(snapshot.net_tx_bps),
            opt_i64(snapshot.uptime_s),
            snapshot.health_score.map(i64::from),
            snapshot.health_coverage_pct.map(i64::from),
            extra,
            created_at,
        ],
    )?;
    Ok(())
}

type HourAggregate = (
    i64,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
);
type DayAggregate = (
    i64,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
);

/// Recomputes one hourly rollup row from the minute snapshots in
/// `[hour_ts, hour_ts + 3600)`. Returns `false` when there are no rows yet.
pub fn rollup_hour(conn: &Connection, hour_ts: i64, now: i64) -> Result<bool, StorageError> {
    let hour_end = hour_ts.saturating_add(3600);
    let row: Option<HourAggregate> = conn
        .query_row(
            "SELECT COUNT(*),
                    AVG(cpu_pct),
                    AVG(ram_used_bytes),
                    MAX(COALESCE(json_extract(extra_json, '$.peaks.temp_c'), temp_c)),
                    AVG(battery_pct),
                    AVG(net_rx_bps),
                    AVG(net_tx_bps)
             FROM system_snapshots
             WHERE ts >= ?1 AND ts < ?2",
            params![hour_ts, hour_end],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            },
        )
        .optional()?;

    let Some((count, avg_cpu, avg_ram_used, max_temp, avg_battery, avg_rx, avg_tx)) = row else {
        return Ok(false);
    };
    if count == 0 {
        return Ok(false);
    }

    conn.execute(
        "INSERT INTO hourly_statistics (
            ts_hour, avg_cpu_pct, avg_ram_used_bytes, max_temp_c, avg_battery_pct,
            avg_net_rx_bps, avg_net_tx_bps, sample_count, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        ON CONFLICT(ts_hour) DO UPDATE SET
            avg_cpu_pct = excluded.avg_cpu_pct,
            avg_ram_used_bytes = excluded.avg_ram_used_bytes,
            max_temp_c = excluded.max_temp_c,
            avg_battery_pct = excluded.avg_battery_pct,
            avg_net_rx_bps = excluded.avg_net_rx_bps,
            avg_net_tx_bps = excluded.avg_net_tx_bps,
            sample_count = excluded.sample_count,
            created_at = excluded.created_at",
        params![
            hour_ts,
            avg_cpu,
            avg_ram_used.map(|value| value.round() as i64),
            max_temp,
            avg_battery,
            avg_rx,
            avg_tx,
            count,
            now,
        ],
    )?;
    Ok(true)
}

/// Recomputes the metric columns of `daily_statistics` for the local calendar
/// day from all minute snapshots whose buckets fall inside `[day_start, day_end)`.
/// Wellbeing columns (maintained by Phase 3) are preserved on conflict.
pub fn rollup_day(
    conn: &Connection,
    day_key: &str,
    day_start: i64,
    day_end: i64,
    now: i64,
) -> Result<bool, StorageError> {
    let row: Option<DayAggregate> = conn
        .query_row(
            "SELECT COUNT(*),
                    AVG(cpu_pct),
                    AVG(CASE
                        WHEN ram_used_bytes IS NOT NULL AND ram_total_bytes > 0
                        THEN 100.0 * ram_used_bytes / ram_total_bytes
                    END),
                    MAX(COALESCE(json_extract(extra_json, '$.peaks.temp_c'), temp_c)),
                    MIN(battery_pct),
                    AVG(health_score),
                    AVG(health_coverage_pct)
             FROM system_snapshots
             WHERE ts >= ?1 AND ts < ?2",
            params![day_start, day_end],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            },
        )
        .optional()?;
    let Some((count, avg_cpu, avg_ram, max_temp, min_battery, health_avg, health_coverage)) = row
    else {
        return Ok(false);
    };
    let health_score_avg = health_avg.map(|value| value.round().clamp(0.0, 100.0) as i64);
    let health_coverage_pct = health_coverage.map(|value| value.round().clamp(0.0, 100.0) as i64);
    if count == 0 {
        return Ok(false);
    }

    conn.execute(
        "INSERT INTO daily_statistics (
            day_key, avg_cpu_pct, avg_ram_pct, max_temp_c, min_battery_pct,
            health_score_avg, health_coverage_pct, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ON CONFLICT(day_key) DO UPDATE SET
            avg_cpu_pct = excluded.avg_cpu_pct,
            avg_ram_pct = excluded.avg_ram_pct,
            max_temp_c = excluded.max_temp_c,
            min_battery_pct = excluded.min_battery_pct,
            health_score_avg = excluded.health_score_avg,
            health_coverage_pct = excluded.health_coverage_pct,
            updated_at = excluded.updated_at",
        params![
            day_key,
            avg_cpu,
            avg_ram,
            max_temp,
            min_battery,
            health_score_avg,
            health_coverage_pct,
            now,
        ],
    )?;
    Ok(true)
}

/// Persists one finalized minute and refreshes its hourly and daily rollups in
/// a single transaction. Called at most once per minute by the monitoring
/// engine (write budget: ≤ 2 transactions/minute steady-state).
pub fn persist_minute(
    conn: &Connection,
    snapshot: &MinuteSnapshot,
    now: i64,
) -> Result<(), StorageError> {
    let transaction = conn.unchecked_transaction()?;
    insert_minute_snapshot(&transaction, snapshot, now)?;
    let hour_ts = snapshot.bucket_ts.div_euclid(3600) * 3600;
    rollup_hour(&transaction, hour_ts, now)?;
    let (day_key, day_start, day_end) = local_day_bounds(snapshot.bucket_ts);
    rollup_day(&transaction, &day_key, day_start, day_end, now)?;
    transaction.commit()?;
    Ok(())
}

/// Persists the latest health evaluation on the newest finalized minute
/// snapshot and refreshes the local day's health averages. Returns `false`
/// when no snapshot exists yet (nothing to attach the score to).
pub fn persist_health_evaluation(
    conn: &Connection,
    score: Option<u8>,
    coverage_pct: u8,
    now: i64,
) -> Result<bool, StorageError> {
    let transaction = conn.unchecked_transaction()?;
    let latest_ts: Option<i64> = transaction
        .query_row(
            "SELECT MAX(ts) FROM system_snapshots WHERE ts <= ?1",
            params![now],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let Some(latest_ts) = latest_ts else {
        return Ok(false);
    };

    transaction.execute(
        "UPDATE system_snapshots
         SET health_score = ?1, health_coverage_pct = ?2
         WHERE ts = ?3",
        params![score.map(i64::from), i64::from(coverage_pct), latest_ts],
    )?;

    let (day_key, day_start, day_end) = local_day_bounds(latest_ts);
    let averages: (Option<f64>, Option<f64>) = transaction.query_row(
        "SELECT AVG(health_score), AVG(health_coverage_pct)
         FROM system_snapshots
         WHERE ts >= ?1 AND ts < ?2",
        params![day_start, day_end],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let health_score_avg = averages
        .0
        .map(|value| value.round().clamp(0.0, 100.0) as i64);
    let health_coverage_avg = averages
        .1
        .map(|value| value.round().clamp(0.0, 100.0) as i64);
    transaction.execute(
        "INSERT INTO daily_statistics (
            day_key, health_score_avg, health_coverage_pct, updated_at
         ) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(day_key) DO UPDATE SET
            health_score_avg = excluded.health_score_avg,
            health_coverage_pct = excluded.health_coverage_pct,
            updated_at = excluded.updated_at",
        params![day_key, health_score_avg, health_coverage_avg, now],
    )?;
    transaction.commit()?;
    Ok(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetentionOutcome {
    pub snapshots_deleted: usize,
    pub hourly_deleted: usize,
    pub daily_deleted: usize,
    pub notifications_deleted: usize,
    pub activity_sessions_deleted: usize,
    pub break_sessions_deleted: usize,
    pub focus_sessions_deleted: usize,
}

/// Deletes rows older than each configured retention window and reclaims up to
/// 64 free pages via incremental vacuum when the database enables it.
pub fn run_retention(
    conn: &Connection,
    now: i64,
    retention: &RetentionConfig,
) -> Result<RetentionOutcome, StorageError> {
    let day = 86_400_i64;
    let snapshot_cutoff = now.saturating_sub(i64::from(retention.snapshots_days) * day);
    let hourly_cutoff = now.saturating_sub(i64::from(retention.hourly_days) * day);
    let daily_cutoff_ts = now.saturating_sub(i64::from(retention.daily_days) * day);
    let daily_cutoff_key = blay_core::time::local_day_key(daily_cutoff_ts);
    let notification_cutoff = now.saturating_sub(i64::from(retention.notifications_days) * day);
    let activity_cutoff = now.saturating_sub(i64::from(retention.activity_sessions_days) * day);

    let snapshots_deleted = conn.execute(
        "DELETE FROM system_snapshots WHERE ts < ?1",
        params![snapshot_cutoff],
    )?;
    let hourly_deleted = conn.execute(
        "DELETE FROM hourly_statistics WHERE ts_hour < ?1",
        params![hourly_cutoff],
    )?;
    let daily_deleted = conn.execute(
        "DELETE FROM daily_statistics WHERE day_key < ?1",
        params![daily_cutoff_key],
    )?;
    let notifications_deleted = conn.execute(
        "DELETE FROM notification_history WHERE ts < ?1",
        params![notification_cutoff],
    )?;
    let activity_sessions_deleted = conn.execute(
        "DELETE FROM activity_sessions WHERE started_at < ?1",
        params![activity_cutoff],
    )?;
    let break_sessions_deleted = conn.execute(
        "DELETE FROM break_sessions WHERE started_at < ?1",
        params![activity_cutoff],
    )?;
    let focus_sessions_deleted = conn.execute(
        "DELETE FROM focus_sessions WHERE started_at < ?1",
        params![activity_cutoff],
    )?;

    // Reclaim a bounded number of pages; a no-op unless auto_vacuum is set to
    // INCREMENTAL. Errors here must not fail retention.
    let _ = conn.execute_batch("PRAGMA incremental_vacuum(64);");

    Ok(RetentionOutcome {
        snapshots_deleted,
        hourly_deleted,
        daily_deleted,
        notifications_deleted,
        activity_sessions_deleted,
        break_sessions_deleted,
        focus_sessions_deleted,
    })
}
