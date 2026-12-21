//! Adaptive polling scheduler, ring buffers, minute aggregation, and the
//! latest-snapshot publisher (ADR-0005).
//!
//! A single dedicated monitoring thread runs a Tokio runtime with one
//! supervisor task and one engine task. The frontend never polls: it receives
//! throttled `telemetry:update` events from the desktop shell, which subscribes
//! to the latest-snapshot watch channel created here.

#![forbid(unsafe_code)]

pub mod aggregator;
pub mod engine;
pub mod plan;
pub mod ring;
pub mod sample;
pub mod scheduler;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use blay_core::model::settings::PollingConfig;
use blay_core::model::telemetry::TelemetrySnapshot;
use blay_core::ports::SystemProvider;
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

pub use aggregator::Aggregator;
pub use engine::{run_engine, SampleEvent, SnapshotSink};
pub use plan::{plan_for, GroupSchedule, MonitorVisibility, SensorGroup};
pub use ring::{RingBuffer, SeriesBuffers, SeriesSnapshot};
pub use sample::GroupSample;

const SAMPLE_QUEUE: usize = 128;

/// Cloneable control handle for the running monitor. Safe to call from any
/// thread or async task.
#[derive(Clone)]
pub struct MonitorHandle {
    config_tx: watch::Sender<PollingConfig>,
    visibility_tx: watch::Sender<MonitorVisibility>,
    snapshot_rx: watch::Receiver<TelemetrySnapshot>,
    series: Arc<Mutex<SeriesBuffers>>,
    cancel: CancellationToken,
    done_rx: Arc<tokio::sync::Mutex<Option<oneshot::Receiver<()>>>>,
}

impl MonitorHandle {
    /// Replaces the polling configuration. The supervisor restarts only the
    /// groups whose interval changed.
    pub fn update_polling(&self, config: PollingConfig) {
        let _ = self.config_tx.send_replace(config);
    }

    /// Updates which windows are visible; drives foreground/background plans.
    pub fn update_visibility(&self, visibility: MonitorVisibility) {
        let _ = self.visibility_tx.send_replace(visibility);
    }

    pub fn polling(&self) -> PollingConfig {
        self.config_tx.borrow().clone()
    }

    pub fn visibility(&self) -> MonitorVisibility {
        *self.visibility_tx.borrow()
    }

    /// Latest coalesced snapshot (`TelemetrySnapshot::empty()` before the
    /// first sample arrives).
    pub fn latest(&self) -> TelemetrySnapshot {
        self.snapshot_rx.borrow().clone()
    }

    /// Subscribes to snapshot changes (latest-value watch channel).
    pub fn subscribe(&self) -> watch::Receiver<TelemetrySnapshot> {
        self.snapshot_rx.clone()
    }

    /// Copies the fixed-size real-time series for graphs.
    pub fn series(&self) -> SeriesSnapshot {
        self.series
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .snapshot()
    }

    /// Signals the monitor to stop, flush the current minute, and exit.
    pub fn request_shutdown(&self) {
        self.cancel.cancel();
    }

    /// Waits for shutdown completion (including the final flush call) up to
    /// `timeout`. Returns `true` when the monitor thread has finished.
    pub async fn wait_shutdown(&self, timeout: Duration) -> bool {
        let receiver = { self.done_rx.lock().await.take() };
        let Some(receiver) = receiver else {
            return true;
        };
        tokio::time::timeout(timeout, receiver).await.is_ok()
    }
}

/// Owns the dedicated monitoring thread and the control handle.
pub struct Monitor {
    handle: MonitorHandle,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Monitor {
    /// Starts the monitoring thread with the initial polling config and
    /// window visibility. Returns immediately; the first group reads begin
    /// right away on the monitoring thread.
    pub fn start(
        provider: Arc<dyn SystemProvider>,
        sink: Arc<dyn SnapshotSink>,
        config: PollingConfig,
        visibility: MonitorVisibility,
    ) -> std::io::Result<Self> {
        let (config_tx, config_rx) = watch::channel(config);
        let (visibility_tx, visibility_rx) = watch::channel(visibility);
        let (snapshot_tx, snapshot_rx) = watch::channel(TelemetrySnapshot::empty());
        let (sample_tx, sample_rx) = mpsc::channel::<SampleEvent>(SAMPLE_QUEUE);
        let series = Arc::new(Mutex::new(SeriesBuffers::new()));
        let cancel = CancellationToken::new();
        let root_cancel = cancel.clone();
        let series_for_thread = Arc::clone(&series);
        let (done_tx, done_rx) = oneshot::channel();

        let thread = std::thread::Builder::new()
            .name("blay-monitoring".to_owned())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_time()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        tracing::error!(error = %error, "failed to build monitoring runtime");
                        let _ = done_tx.send(());
                        return;
                    }
                };
                runtime.block_on(async move {
                    let supervisor_cancel = root_cancel.child_token();
                    let engine_cancel = root_cancel.child_token();
                    let supervisor = tokio::spawn(scheduler::run_supervisor(
                        provider,
                        config_rx,
                        visibility_rx,
                        sample_tx,
                        supervisor_cancel,
                    ));
                    let engine = tokio::spawn(run_engine(
                        sample_rx,
                        snapshot_tx,
                        series_for_thread,
                        sink,
                        engine_cancel,
                    ));
                    let (supervisor_result, engine_result) = tokio::join!(supervisor, engine);
                    if let Err(error) = supervisor_result {
                        tracing::error!(error = %error, "monitoring supervisor stopped unexpectedly");
                    }
                    if let Err(error) = engine_result {
                        tracing::error!(error = %error, "monitoring engine stopped unexpectedly");
                    }
                });
                drop(runtime);
                let _ = done_tx.send(());
            })?;

        let handle = MonitorHandle {
            config_tx,
            visibility_tx,
            snapshot_rx,
            series,
            cancel,
            done_rx: Arc::new(tokio::sync::Mutex::new(Some(done_rx))),
        };
        Ok(Self {
            handle,
            thread: Some(thread),
        })
    }

    pub fn handle(&self) -> MonitorHandle {
        self.handle.clone()
    }

    /// Stops the monitor, waits up to `timeout` for the final minute flush,
    /// and joins the monitoring thread when it finishes in time.
    pub async fn shutdown(mut self, timeout: Duration) -> bool {
        self.handle.request_shutdown();
        let finished = self.handle.wait_shutdown(timeout).await;
        if finished {
            if let Some(thread) = self.thread.take() {
                let _ = tokio::task::spawn_blocking(move || {
                    let _ = thread.join();
                })
                .await;
            }
        }
        finished
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        // Never leave the monitoring thread running if the owner is dropped
        // without calling `shutdown`.
        self.handle.request_shutdown();
    }
}
