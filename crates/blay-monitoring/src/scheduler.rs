//! Polling supervisor and per-group reader tasks (ADR-0005).
//!
//! - One task per group, each with its own cancellation token and interval.
//! - Reconfiguration cancels changed groups, waits (bounded) for old tasks to
//!   exit, then starts replacements, so duplicate timers cannot accumulate.
//! - A per-group gate guarantees at most one blocking provider read in flight
//!   per group even across task restarts or aborted awaits.
//! - Reads run in `spawn_blocking`; samples are sent without blocking and are
//!   dropped when the bounded engine queue is full.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use blay_core::model::sensor::UnavailabilityReason;
use blay_core::model::settings::{PollingConfig, PROCESS_LIMIT_DEFAULT};
use blay_core::ports::SystemProvider;
use blay_core::time::unix_now;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::engine::SampleEvent;
use crate::plan::{plan_for, GroupSchedule, MonitorVisibility, SensorGroup};
use crate::sample::GroupSample;

/// How long the supervisor waits for a cancelled group task before aborting
/// its async handle. A blocking read already in flight is detached and keeps
/// holding the group gate until it returns.
const CHILD_JOIN_TIMEOUT: Duration = Duration::from_millis(750);
const MIN_TICK: Duration = Duration::from_millis(1);
const PROCESS_LIMIT: usize = PROCESS_LIMIT_DEFAULT as usize;

#[derive(Clone, Default)]
struct GroupGate {
    in_flight: Arc<AtomicBool>,
}

struct InFlightGuard {
    flag: Arc<AtomicBool>,
}

impl GroupGate {
    fn try_acquire(&self) -> Option<InFlightGuard> {
        self.in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| InFlightGuard {
                flag: Arc::clone(&self.in_flight),
            })
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::Release);
    }
}

struct ActiveGroup {
    interval: Duration,
    cancel: CancellationToken,
    handle: JoinHandle<()>,
}

/// Reads one group from the provider. Runs on a blocking worker thread.
fn read_group(provider: &dyn SystemProvider, group: SensorGroup) -> GroupSample {
    match group {
        SensorGroup::CpuRam => GroupSample::CpuRam {
            cpu: provider.cpu(),
            memory: provider.memory(),
        },
        SensorGroup::Network => GroupSample::Network(provider.network()),
        SensorGroup::Thermal => GroupSample::Thermal(provider.thermal()),
        SensorGroup::Gpu => GroupSample::Gpu(provider.gpu()),
        SensorGroup::Battery => GroupSample::Battery(provider.battery()),
        SensorGroup::Storage => GroupSample::Storage(provider.storage()),
        SensorGroup::System => GroupSample::System(provider.system_info()),
        SensorGroup::Processes => GroupSample::Processes(provider.processes(PROCESS_LIMIT)),
    }
}

async fn finish_group(group: ActiveGroup) {
    let ActiveGroup { mut handle, .. } = group;
    if tokio::time::timeout(CHILD_JOIN_TIMEOUT, &mut handle)
        .await
        .is_err()
    {
        handle.abort();
        let _ = handle.await;
    }
}

async fn stop_groups(groups: Vec<ActiveGroup>) {
    for group in &groups {
        group.cancel.cancel();
    }
    for group in groups {
        finish_group(group).await;
    }
}

async fn run_group(
    group: SensorGroup,
    interval: Duration,
    provider: Arc<dyn SystemProvider>,
    sample_tx: mpsc::Sender<SampleEvent>,
    cancel: CancellationToken,
    gate: GroupGate,
) {
    let mut ticker = tokio::time::interval(interval.max(MIN_TICK));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            biased;
            _ = cancel.cancelled() => break,
            _ = ticker.tick() => {}
        }

        let Some(guard) = gate.try_acquire() else {
            // A previous blocked read (possibly from a cancelled task) is
            // still in flight; skip this tick instead of overlapping it.
            continue;
        };
        let provider_for_read = Arc::clone(&provider);
        let mut join = tokio::task::spawn_blocking(move || {
            let _guard = guard;
            read_group(provider_for_read.as_ref(), group)
        });

        let sample = tokio::select! {
            biased;
            _ = cancel.cancelled() => break,
            result = &mut join => match result {
                Ok(sample) => sample,
                Err(error) => {
                    tracing::warn!(group = group.key(), error = %error, "sensor read failed");
                    GroupSample::unavailable(group, UnavailabilityReason::ReadFailed)
                }
            },
        };

        let event = SampleEvent {
            at: unix_now(),
            sample,
        };
        if sample_tx.try_send(event).is_err() {
            tracing::debug!(group = group.key(), "telemetry queue full; dropping sample");
        }
    }
}

async fn reconcile(
    active: &mut HashMap<SensorGroup, ActiveGroup>,
    desired: &[GroupSchedule],
    force_restart: bool,
    provider: &Arc<dyn SystemProvider>,
    sample_tx: &mpsc::Sender<SampleEvent>,
    gates: &mut HashMap<SensorGroup, GroupGate>,
    cancel: &CancellationToken,
) {
    let desired_map: HashMap<SensorGroup, Duration> = desired
        .iter()
        .map(|schedule| (schedule.group, schedule.interval))
        .collect();

    let to_stop: Vec<SensorGroup> = if force_restart {
        active.keys().copied().collect()
    } else {
        active
            .iter()
            .filter(|(group, running)| {
                desired_map
                    .get(group)
                    .is_none_or(|interval| *interval != running.interval)
            })
            .map(|(group, _)| *group)
            .collect()
    };

    let stopped: Vec<ActiveGroup> = to_stop
        .into_iter()
        .filter_map(|group| active.remove(&group))
        .collect();
    stop_groups(stopped).await;

    for schedule in desired {
        if active.contains_key(&schedule.group) {
            continue;
        }
        let group_cancel = cancel.child_token();
        let gate = gates.entry(schedule.group).or_default().clone();
        let handle = tokio::spawn(run_group(
            schedule.group,
            schedule.interval,
            Arc::clone(provider),
            sample_tx.clone(),
            group_cancel.clone(),
            gate,
        ));
        active.insert(
            schedule.group,
            ActiveGroup {
                interval: schedule.interval,
                cancel: group_cancel,
                handle,
            },
        );
    }
}

pub async fn run_supervisor(
    provider: Arc<dyn SystemProvider>,
    mut config_rx: watch::Receiver<PollingConfig>,
    mut visibility_rx: watch::Receiver<MonitorVisibility>,
    sample_tx: mpsc::Sender<SampleEvent>,
    cancel: CancellationToken,
) {
    let mut active: HashMap<SensorGroup, ActiveGroup> = HashMap::new();
    let mut gates: HashMap<SensorGroup, GroupGate> = HashMap::new();
    let mut was_background: Option<bool> = None;

    loop {
        let config = config_rx.borrow_and_update().clone();
        let visibility = *visibility_rx.borrow_and_update();
        let desired = plan_for(&config, visibility);
        let background = visibility.is_background();
        let force_restart = was_background.is_some_and(|previous| previous != background);
        was_background = Some(background);
        reconcile(
            &mut active,
            &desired,
            force_restart,
            &provider,
            &sample_tx,
            &mut gates,
            &cancel,
        )
        .await;

        tokio::select! {
            biased;
            _ = cancel.cancelled() => break,
            changed = config_rx.changed() => {
                if changed.is_err() { break; }
            }
            changed = visibility_rx.changed() => {
                if changed.is_err() { break; }
            }
        }
    }

    let groups: Vec<ActiveGroup> = active.into_values().collect();
    stop_groups(groups).await;
}
