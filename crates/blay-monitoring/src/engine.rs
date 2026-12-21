//! Telemetry engine: receives samples, maintains the latest coalesced
//! snapshot, fixed-size real-time series, and minute aggregation, and hands
//! finalized minutes to a non-blocking `SnapshotSink`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use blay_core::model::telemetry::{MinuteSnapshot, TelemetrySnapshot};
use blay_core::time::unix_now;
use tokio::sync::{mpsc, watch};
use tokio_util::sync::CancellationToken;

use crate::aggregator::Aggregator;
use crate::ring::SeriesBuffers;
use crate::sample::GroupSample;

/// Persistence boundary implemented by the desktop shell. The engine calls
/// this synchronously and the implementation must queue without blocking so a
/// full database writer never stalls monitoring.
pub trait SnapshotSink: Send + Sync {
    fn persist_minute(&self, snapshot: MinuteSnapshot);
}

#[derive(Debug, Clone)]
pub struct SampleEvent {
    /// Unix seconds when the read completed.
    pub at: i64,
    pub sample: GroupSample,
}

fn apply_event(
    snapshot: &mut TelemetrySnapshot,
    aggregator: &mut Aggregator,
    series: &Arc<Mutex<SeriesBuffers>>,
    sink: &Arc<dyn SnapshotSink>,
    event: &SampleEvent,
) {
    snapshot.updated_at = event.at;
    match &event.sample {
        GroupSample::CpuRam { cpu, memory } => {
            snapshot.cpu = Some(cpu.clone());
            snapshot.memory = Some(memory.clone());
        }
        GroupSample::Network(reading) => snapshot.network = Some(reading.clone()),
        GroupSample::Thermal(reading) => snapshot.thermal = Some(reading.clone()),
        GroupSample::Gpu(reading) => snapshot.gpu = Some(reading.clone()),
        GroupSample::Battery(reading) => snapshot.battery = Some(reading.clone()),
        GroupSample::Storage(reading) => snapshot.storage = Some(reading.clone()),
        GroupSample::System(reading) => snapshot.system = Some(reading.clone()),
        GroupSample::Processes(reading) => snapshot.processes = Some(reading.clone()),
    }

    {
        let mut buffers = series
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        buffers.observe(&event.sample);
    }

    if let Some(minute) = aggregator.observe(event.sample.group(), &event.sample, event.at) {
        sink.persist_minute(minute);
    }
}

pub async fn run_engine(
    mut sample_rx: mpsc::Receiver<SampleEvent>,
    snapshot_tx: watch::Sender<TelemetrySnapshot>,
    series: Arc<Mutex<SeriesBuffers>>,
    sink: Arc<dyn SnapshotSink>,
    cancel: CancellationToken,
) {
    let mut snapshot = TelemetrySnapshot::empty();
    let mut aggregator = Aggregator::new();
    let mut ticker = tokio::time::interval(Duration::from_secs(1));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            biased;
            _ = cancel.cancelled() => {
                // Include samples that were already queued before shutdown.
                while let Ok(event) = sample_rx.try_recv() {
                    apply_event(&mut snapshot, &mut aggregator, &series, &sink, &event);
                }
                if let Some(minute) = aggregator.take_current() {
                    sink.persist_minute(minute);
                }
                let _ = snapshot_tx.send_replace(snapshot);
                break;
            }
            maybe = sample_rx.recv() => {
                match maybe {
                    Some(event) => {
                        apply_event(&mut snapshot, &mut aggregator, &series, &sink, &event);
                        let _ = snapshot_tx.send_replace(snapshot.clone());
                    }
                    None => {
                        if let Some(minute) = aggregator.take_current() {
                            sink.persist_minute(minute);
                        }
                        let _ = snapshot_tx.send_replace(snapshot);
                        break;
                    }
                }
            }
            _ = ticker.tick() => {
                if let Some(minute) = aggregator.flush_if_due(unix_now()) {
                    sink.persist_minute(minute);
                }
            }
        }
    }
}
