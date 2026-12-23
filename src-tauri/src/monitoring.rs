//! Monitoring integration: database snapshot sink, retention maintenance, and
//! throttled telemetry publisher for visible windows only.
//!
//! The single monitoring engine runs on its own thread (see
//! `blay-monitoring`). This module only wires it to the single SQLite writer,
//! to window visibility, and to Tauri events.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use blay_core::model::settings::{AppSettings, RetentionConfig};
use blay_core::model::telemetry::MinuteSnapshot;
use blay_core::time::unix_now;
use blay_monitoring::{Monitor, MonitorHandle, MonitorVisibility, SnapshotSink};
use blay_storage::repo::metrics::{persist_minute as write_minute_snapshot, run_retention};
use blay_storage::{DbClient, StorageError};
use tauri::{AppHandle, Emitter, Manager};
use tokio_util::sync::CancellationToken;

use crate::app_state::AppState;
use crate::ipc::dto::{SeriesDto, TelemetryUpdateDto};
use crate::ipc::error::AppError;
use crate::window_manager::{WindowLabel, WindowManager};

const TELEMETRY_PUBLISH_INTERVAL: Duration = Duration::from_secs(2);
const RETENTION_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60); // 6 hours

/// Database-backed snapshot sink that forwards to the single-writer writer
/// thread without ever blocking the monitoring engine.
pub struct DbSnapshotSink {
    client: DbClient,
}

impl DbSnapshotSink {
    pub fn new(client: DbClient) -> Self {
        Self { client }
    }
}

impl SnapshotSink for DbSnapshotSink {
    fn persist_minute(&self, snapshot: MinuteSnapshot) {
        let client = self.client.clone();
        let now = unix_now();
        if let Err(error) = client.submit(move |conn| write_minute_snapshot(conn, &snapshot, now)) {
            tracing::warn!(error = %error, "minute snapshot could not be queued");
        }
    }
}

/// Derives monitoring visibility from the window manager visibility map.
pub fn visibility_from_windows(map: &HashMap<WindowLabel, bool>) -> MonitorVisibility {
    visibility_from_windows_with_tray(map, false)
}

/// Derives monitoring visibility, keeping lightweight CPU + thermal polling
/// active while all windows are hidden if a live system-bar tray host is active.
pub fn visibility_from_windows_with_tray(
    map: &HashMap<WindowLabel, bool>,
    tray_bar_active: bool,
) -> MonitorVisibility {
    let main = map.get(&WindowLabel::Main).copied().unwrap_or(false);
    let widget = map.get(&WindowLabel::Widget).copied().unwrap_or(false);
    let relax = map.get(&WindowLabel::Relax).copied().unwrap_or(false);
    let pet = map.get(&WindowLabel::Pet).copied().unwrap_or(false);
    let any_visible = main || widget || relax || pet;
    MonitorVisibility {
        any_visible,
        dashboard_visible: main,
        tray_bar_active: !any_visible && tray_bar_active,
    }
}

/// Starts the monitoring engine with the validated initial polling config.
/// Background tasks are attached separately after managed state exists.
pub fn start_monitoring(
    settings: &AppSettings,
    db_client: DbClient,
    window_manager: &WindowManager,
) -> Result<(Monitor, MonitorHandle), AppError> {
    let provider = blay_platform::platform_provider();
    let sink = Arc::new(DbSnapshotSink::new(db_client));
    let visibility = visibility_from_windows_with_tray(
        &window_manager.visibility_map(),
        blay_platform::tray_host_available(),
    );
    let monitor =
        Monitor::start(provider, sink, settings.polling.clone(), visibility).map_err(|error| {
            tracing::error!(error = %error, "monitoring engine failed to start");
            AppError::internal("The monitoring engine could not be started.")
        })?;
    let handle = monitor.handle();
    Ok((monitor, handle))
}

/// Spawns the retention task, the visibility bridge, and the throttled
/// telemetry publisher. Must be called after `AppState` is managed.
pub fn spawn_monitoring_tasks(
    app: AppHandle,
    db_client: DbClient,
    handle: MonitorHandle,
    window_manager: WindowManager,
    cancel: CancellationToken,
) {
    spawn_visibility_bridge(handle.clone(), window_manager.clone(), cancel.child_token());
    spawn_telemetry_publisher(
        app.clone(),
        handle.clone(),
        window_manager,
        cancel.child_token(),
    );
    spawn_retention_task(app, db_client, cancel);
}

fn spawn_visibility_bridge(
    handle: MonitorHandle,
    window_manager: WindowManager,
    cancel: CancellationToken,
) {
    let mut visibility_rx = window_manager.subscribe_visibility();
    handle.update_visibility(visibility_from_windows_with_tray(
        &visibility_rx.borrow(),
        blay_platform::tray_host_available(),
    ));
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => break,
                changed = visibility_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let map = visibility_rx.borrow().clone();
                    let tray_active = tokio::task::spawn_blocking(blay_platform::tray_host_available)
                        .await
                        .unwrap_or(false);
                    handle.update_visibility(visibility_from_windows_with_tray(&map, tray_active));
                }
            }
        }
    });
}

fn spawn_telemetry_publisher(
    app: AppHandle,
    handle: MonitorHandle,
    window_manager: WindowManager,
    cancel: CancellationToken,
) {
    tauri::async_runtime::spawn(async move {
        let mut snapshot_rx = handle.subscribe();
        let mut visibility_rx = window_manager.subscribe_visibility();
        let mut dirty = true;
        let mut tray_dirty = true;
        let mut interval = tokio::time::interval(TELEMETRY_PUBLISH_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => break,
                changed = snapshot_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    // `changed()` marks the newest snapshot as seen even while
                    // windows are hidden; the latest value is read on publish.
                    dirty = true;
                    tray_dirty = true;
                }
                changed = visibility_rx.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    // A newly visible main/widget must receive the latest
                    // snapshot even if telemetry itself did not change.
                    dirty = true;
                }
                _ = interval.tick() => {
                    if tray_dirty {
                        let snapshot = snapshot_rx.borrow().clone();
                        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
                            tray.update_telemetry(&snapshot);
                        }
                        tray_dirty = false;
                    }
                    if !dirty {
                        continue;
                    }
                    let visibility = handle.visibility();
                    if !visibility.any_visible {
                        // Keep dirty so the latest snapshot is published when a
                        // window becomes visible again.
                        continue;
                    }
                    let visible = window_manager.visibility_map();
                    let main_visible = visible.get(&WindowLabel::Main).copied().unwrap_or(false);
                    let widget_visible = visible.get(&WindowLabel::Widget).copied().unwrap_or(false);
                    let pet_visible = visible.get(&WindowLabel::Pet).copied().unwrap_or(false);
                    if !main_visible && !widget_visible && !pet_visible {
                        // Relax-only is visible: no telemetry subscriber, keep dirty.
                        continue;
                    }

                    let payload = TelemetryUpdateDto {
                        snapshot: snapshot_rx.borrow().clone(),
                        series: SeriesDto::from(handle.series()),
                    };
                    if main_visible {
                        if let Err(error) = app.emit_to("main", "telemetry:update", &payload) {
                            tracing::debug!(error = %error, "telemetry emit to main failed");
                        }
                    }
                    if widget_visible {
                        if let Err(error) = app.emit_to("widget", "telemetry:update", &payload) {
                            tracing::debug!(error = %error, "telemetry emit to widget failed");
                        }
                    }
                    if pet_visible {
                        if let Err(error) = app.emit_to("pet", "telemetry:update", &payload) {
                            tracing::debug!(error = %error, "telemetry emit to pet failed");
                        }
                    }
                    dirty = false;
                }
            }
        }
    });
}

fn spawn_retention_task(app: AppHandle, db_client: DbClient, cancel: CancellationToken) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(RETENTION_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => break,
                // The first tick fires immediately, running maintenance at
                // startup and then every six hours.
                _ = interval.tick() => {}
            }
            let retention = app.state::<AppState>().settings().retention;
            let client = db_client.clone();
            let outcome = client.call(move |conn| run_retention(conn, unix_now(), &retention));
            match outcome {
                Ok(outcome) => tracing::info!(
                    snapshots_deleted = outcome.snapshots_deleted,
                    hourly_deleted = outcome.hourly_deleted,
                    daily_deleted = outcome.daily_deleted,
                    "retention maintenance completed"
                ),
                Err(error) => tracing::error!(error = %error, "retention maintenance failed"),
            }
        }
    });
}

/// Runs retention immediately through the single writer. Exposed for tests and
/// diagnostics.
pub fn run_retention_now(
    db_client: &DbClient,
    retention: &RetentionConfig,
) -> Result<(), StorageError> {
    let retention = *retention;
    let now = unix_now();
    db_client
        .call(move |conn| run_retention(conn, now, &retention))
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_requires_at_least_one_window_and_marks_dashboard_separately() {
        let mut map = HashMap::new();
        assert!(!visibility_from_windows(&map).any_visible);
        assert!(!visibility_from_windows(&map).dashboard_visible);

        map.insert(WindowLabel::Widget, false);
        map.insert(WindowLabel::Main, false);
        map.insert(WindowLabel::Relax, false);
        let hidden = visibility_from_windows(&map);
        assert!(!hidden.any_visible);
        assert!(!hidden.dashboard_visible);

        map.insert(WindowLabel::Widget, true);
        let widget_only = visibility_from_windows(&map);
        assert!(widget_only.any_visible);
        assert!(!widget_only.dashboard_visible);

        map.insert(WindowLabel::Widget, false);
        map.insert(WindowLabel::Relax, true);
        let relax_only = visibility_from_windows(&map);
        assert!(relax_only.any_visible);
        assert!(!relax_only.dashboard_visible);

        map.insert(WindowLabel::Main, true);
        let dashboard = visibility_from_windows(&map);
        assert!(dashboard.any_visible);
        assert!(dashboard.dashboard_visible);

        map.insert(WindowLabel::Main, false);
        map.insert(WindowLabel::Relax, false);
        map.insert(WindowLabel::Pet, true);
        let pet_only = visibility_from_windows(&map);
        assert!(pet_only.any_visible);
        assert!(!pet_only.dashboard_visible);
    }
}
