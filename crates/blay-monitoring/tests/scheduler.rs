use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use blay_core::model::capability::Capability;
use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::settings::PollingConfig;
use blay_core::model::telemetry::{
    BatteryReading, BatteryState, CpuReading, GpuReading, MemoryReading, MinuteSnapshot,
    NetworkInterfaceReading, NetworkReading, ProcessInfo, StorageReading, SystemInfo,
    TelemetrySnapshot, ThermalReading, VolumeUsage,
};
use blay_core::ports::SystemProvider;
use blay_monitoring::{Monitor, MonitorVisibility, SnapshotSink};

#[derive(Default)]
struct RecordingSink {
    minutes: Mutex<Vec<MinuteSnapshot>>,
}

impl SnapshotSink for RecordingSink {
    fn persist_minute(&self, snapshot: MinuteSnapshot) {
        self.minutes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(snapshot);
    }
}

impl RecordingSink {
    fn minutes(&self) -> Vec<MinuteSnapshot> {
        self.minutes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

struct ConcurrencyGuard<'a> {
    provider: &'a FakeProvider,
    key: &'static str,
}

impl Drop for ConcurrencyGuard<'_> {
    fn drop(&mut self) {
        let mut in_flight = self
            .provider
            .in_flight
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(slot) = in_flight.get_mut(self.key) {
            *slot = slot.saturating_sub(1);
        }
    }
}

struct FakeProvider {
    respond: bool,
    delay: Duration,
    calls: Mutex<HashMap<&'static str, usize>>,
    in_flight: Mutex<HashMap<&'static str, usize>>,
    max_in_flight: Mutex<HashMap<&'static str, usize>>,
    last_process_limit: AtomicUsize,
}

impl FakeProvider {
    fn new(respond: bool, delay: Duration) -> Arc<Self> {
        Arc::new(Self {
            respond,
            delay,
            calls: Mutex::new(HashMap::new()),
            in_flight: Mutex::new(HashMap::new()),
            max_in_flight: Mutex::new(HashMap::new()),
            last_process_limit: AtomicUsize::new(0),
        })
    }

    fn enter(&self, key: &'static str) -> ConcurrencyGuard<'_> {
        {
            let mut calls = self
                .calls
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *calls.entry(key).or_insert(0) += 1;
        }
        {
            let mut in_flight = self
                .in_flight
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let current = in_flight.entry(key).or_insert(0);
            *current += 1;
            let active = *current;
            let mut max = self
                .max_in_flight
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let entry = max.entry(key).or_insert(0);
            if active > *entry {
                *entry = active;
            }
        }
        if !self.delay.is_zero() {
            std::thread::sleep(self.delay);
        }
        ConcurrencyGuard {
            provider: self,
            key,
        }
    }

    fn calls(&self, key: &str) -> usize {
        self.calls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(key)
            .copied()
            .unwrap_or(0)
    }

    fn max_concurrency(&self) -> usize {
        self.max_in_flight
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .values()
            .copied()
            .max()
            .unwrap_or(0)
    }
}

fn reason() -> UnavailabilityReason {
    UnavailabilityReason::ReadFailed
}

impl SystemProvider for FakeProvider {
    fn probe_capabilities(&self) -> Vec<Capability> {
        Vec::new()
    }

    fn cpu(&self) -> CpuReading {
        let _guard = self.enter("cpu");
        if self.respond {
            CpuReading {
                usage_pct: SensorValue::Available(25.0),
                frequency_mhz: SensorValue::Available(2_400.0),
            }
        } else {
            CpuReading::all_unavailable(reason())
        }
    }

    fn memory(&self) -> MemoryReading {
        let _guard = self.enter("memory");
        if self.respond {
            MemoryReading {
                used_bytes: SensorValue::Available(4_096),
                total_bytes: SensorValue::Available(16_384),
                swap_used_bytes: SensorValue::Available(0),
                swap_total_bytes: SensorValue::Available(2_048),
            }
        } else {
            MemoryReading::all_unavailable(reason())
        }
    }

    fn network(&self) -> NetworkReading {
        let _guard = self.enter("network");
        if self.respond {
            NetworkReading {
                rx_bps: SensorValue::Available(1_000.0),
                tx_bps: SensorValue::Available(2_000.0),
                rx_total_bytes: SensorValue::Available(10_000),
                tx_total_bytes: SensorValue::Available(20_000),
                interfaces: SensorValue::Available(vec![NetworkInterfaceReading {
                    name: "eth0".to_owned(),
                    rx_bps: SensorValue::Available(1_000.0),
                    tx_bps: SensorValue::Available(2_000.0),
                    up: SensorValue::Available(true),
                }]),
            }
        } else {
            NetworkReading::all_unavailable(reason())
        }
    }

    fn storage(&self) -> StorageReading {
        let _guard = self.enter("storage");
        if self.respond {
            StorageReading {
                used_bytes: SensorValue::Available(40_000),
                total_bytes: SensorValue::Available(100_000),
                available_bytes: SensorValue::Available(60_000),
                volumes: SensorValue::Available(vec![VolumeUsage {
                    name: "root".to_owned(),
                    mount_point: "/".to_owned(),
                    file_system: Some("ext4".to_owned()),
                    total_bytes: 100_000,
                    used_bytes: 40_000,
                    available_bytes: 60_000,
                    removable: false,
                }]),
            }
        } else {
            StorageReading::all_unavailable(reason())
        }
    }

    fn battery(&self) -> BatteryReading {
        let _guard = self.enter("battery");
        if self.respond {
            BatteryReading {
                percent: SensorValue::Available(80.0),
                state: SensorValue::Available(BatteryState::Discharging),
                health_pct: SensorValue::Available(90.0),
                power_w: SensorValue::Available(5.0),
                cycle_count: SensorValue::Available(100),
            }
        } else {
            BatteryReading::all_unavailable(reason())
        }
    }

    fn thermal(&self) -> ThermalReading {
        let _guard = self.enter("thermal");
        if self.respond {
            ThermalReading {
                hottest_c: SensorValue::Available(50.0),
                hottest_label: Some("fake (hwmon)".to_owned()),
                fan_rpm: SensorValue::Available(1_500),
                sensor_count: 1,
            }
        } else {
            ThermalReading::all_unavailable(reason())
        }
    }

    fn gpu(&self) -> GpuReading {
        let _guard = self.enter("gpu");
        if self.respond {
            GpuReading {
                usage_pct: SensorValue::Available(10.0),
                temperature_c: SensorValue::Available(45.0),
            }
        } else {
            GpuReading::all_unavailable(reason())
        }
    }

    fn processes(&self, limit: usize) -> SensorValue<Vec<ProcessInfo>> {
        let _guard = self.enter("processes");
        self.last_process_limit.store(limit, Ordering::SeqCst);
        if self.respond {
            SensorValue::Available(vec![ProcessInfo {
                pid: 1,
                name: "fake-process".to_owned(),
                cpu_pct: 1.0,
                memory_bytes: 1_024,
            }])
        } else {
            SensorValue::Unavailable(reason())
        }
    }

    fn system_info(&self) -> SystemInfo {
        let _guard = self.enter("system");
        if self.respond {
            SystemInfo {
                os_name: "FakeOS".to_owned(),
                os_version: "1".to_owned(),
                kernel_version: "1".to_owned(),
                cpu_brand: "Fake CPU".to_owned(),
                logical_cores: 4,
                uptime_seconds: SensorValue::Available(1_234),
            }
        } else {
            SystemInfo::unknown(reason())
        }
    }
}

fn fast_config() -> PollingConfig {
    PollingConfig {
        cpu_ram: Duration::from_millis(25),
        network: Duration::from_millis(40),
        thermal: Duration::from_millis(45),
        gpu: Duration::from_millis(45),
        battery: Duration::from_millis(35),
        storage: Duration::from_millis(40),
        system: Duration::from_millis(40),
        processes: Duration::from_millis(25),
    }
}

async fn wait_until(timeout: Duration, mut check: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if check() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

fn all_foreground_fields_present(snapshot: &TelemetrySnapshot) -> bool {
    snapshot.cpu.is_some()
        && snapshot.memory.is_some()
        && snapshot.network.is_some()
        && snapshot.thermal.is_some()
        && snapshot.gpu.is_some()
        && snapshot.battery.is_some()
        && snapshot.storage.is_some()
        && snapshot.system.is_some()
        && snapshot.processes.is_some()
}

#[tokio::test]
async fn scheduler_polls_foreground_groups_and_switches_to_background_without_duplicates() {
    let provider = FakeProvider::new(true, Duration::ZERO);
    let sink = Arc::new(RecordingSink::default());
    let monitor = Monitor::start(
        provider.clone(),
        sink.clone(),
        fast_config(),
        MonitorVisibility::widget_visible(),
    )
    .unwrap();
    let handle = monitor.handle();

    // Widget-only foreground: processes must not be polled.
    assert!(
        wait_until(Duration::from_secs(2), || {
            let snapshot = handle.latest();
            snapshot.cpu.is_some()
                && snapshot.memory.is_some()
                && snapshot.network.is_some()
                && snapshot.thermal.is_some()
                && snapshot.gpu.is_some()
                && snapshot.battery.is_some()
                && snapshot.storage.is_some()
                && snapshot.system.is_some()
        })
        .await,
        "foreground groups did not produce samples"
    );
    assert_eq!(provider.calls("processes"), 0);
    assert!(handle.latest().processes.is_none());
    assert!(provider.calls("cpu") > 0);
    assert!(!handle.series().cpu_pct.is_empty());

    // Opening the dashboard starts processes immediately, while other groups
    // keep running without a restart storm.
    let cpu_before_dashboard = provider.calls("cpu");
    handle.update_visibility(MonitorVisibility::dashboard_visible());
    assert!(
        wait_until(Duration::from_secs(2), || {
            handle.latest().processes.is_some()
        })
        .await,
        "processes did not start when the dashboard became visible"
    );
    assert!(provider.calls("processes") >= 1);
    assert_eq!(provider.last_process_limit.load(Ordering::SeqCst), 5);
    assert!(
        provider.calls("cpu") >= cpu_before_dashboard,
        "cpu count must not reset"
    );

    // Hide every window: background plan keeps only four slow groups and
    // performs one immediate refresh for them, while interactive groups stop.
    handle.update_visibility(MonitorVisibility::background());
    tokio::time::sleep(Duration::from_millis(200)).await;
    let network_after = provider.calls("network");
    let thermal_after = provider.calls("thermal");
    let gpu_after = provider.calls("gpu");
    let processes_after = provider.calls("processes");
    let cpu_at_background = provider.calls("cpu");
    let battery_at_background = provider.calls("battery");
    let storage_at_background = provider.calls("storage");
    let system_at_background = provider.calls("system");
    assert!(cpu_at_background > 0);
    assert!(battery_at_background > 0);
    assert!(storage_at_background > 0);
    assert!(system_at_background > 0);

    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(provider.calls("network"), network_after);
    assert_eq!(provider.calls("thermal"), thermal_after);
    assert_eq!(provider.calls("gpu"), gpu_after);
    assert_eq!(provider.calls("processes"), processes_after);
    // Background intervals are 30 s or longer; with a 250 ms wait the four
    // slow groups must not have polled again.
    assert_eq!(provider.calls("cpu"), cpu_at_background);
    assert_eq!(provider.calls("battery"), battery_at_background);
    assert_eq!(provider.calls("storage"), storage_at_background);
    assert_eq!(provider.calls("system"), system_at_background);

    assert!(provider.max_concurrency() <= 1);
    assert!(monitor.shutdown(Duration::from_secs(2)).await);
    let minutes = sink.minutes();
    assert!(
        !minutes.is_empty(),
        "shutdown must flush the current minute"
    );
}

#[tokio::test]
async fn slow_provider_reconfigurations_never_overlap_reads_and_shutdown_stops_timers() {
    let provider = FakeProvider::new(true, Duration::from_millis(25));
    let sink = Arc::new(RecordingSink::default());
    let mut config = fast_config();
    config.cpu_ram = Duration::from_millis(10);
    config.processes = Duration::from_millis(10);
    let monitor = Monitor::start(
        provider.clone(),
        sink.clone(),
        config,
        MonitorVisibility::dashboard_visible(),
    )
    .unwrap();
    let handle = monitor.handle();

    assert!(
        wait_until(Duration::from_secs(2), || {
            all_foreground_fields_present(&handle.latest())
        })
        .await,
        "slow provider never delivered all groups"
    );

    let intervals = [5_u64, 10, 15, 20, 8, 12, 30];
    for round in 0..24 {
        let mut changed = fast_config();
        let millis = intervals[round % intervals.len()];
        changed.cpu_ram = Duration::from_millis(millis);
        changed.processes = Duration::from_millis(millis + 5);
        changed.network = Duration::from_millis(millis + 10);
        handle.update_polling(changed);
        if round % 6 == 5 {
            handle.update_visibility(if round % 12 == 5 {
                MonitorVisibility::background()
            } else {
                MonitorVisibility::dashboard_visible()
            });
        }
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    handle.update_visibility(MonitorVisibility::dashboard_visible());
    tokio::time::sleep(Duration::from_millis(250)).await;

    assert!(
        provider.max_concurrency() <= 1,
        "a sensor group overlapped with itself: {}",
        provider.max_concurrency()
    );
    assert!(provider.calls("cpu") > 0);
    assert!(provider.calls("memory") > 0);
    assert_eq!(provider.last_process_limit.load(Ordering::SeqCst), 5);

    assert!(monitor.shutdown(Duration::from_secs(2)).await);
    let calls_after_shutdown = provider.calls("cpu");
    let processes_after_shutdown = provider.calls("processes");
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(provider.calls("cpu"), calls_after_shutdown);
    assert_eq!(provider.calls("processes"), processes_after_shutdown);

    let minutes = sink.minutes();
    assert!(!minutes.is_empty());
    let last = minutes.last().unwrap();
    assert_eq!(last.cpu_pct, Some(25.0));
    assert_eq!(last.ram_used_bytes, Some(4_096));
    assert_eq!(last.temp_c, Some(50.0));
    assert_eq!(last.gpu_pct, Some(10.0));
    assert_eq!(last.battery_pct, Some(80.0));
    assert_eq!(last.disk_used_bytes, Some(40_000));
    assert_eq!(last.net_rx_bps, Some(1_000));
    assert_eq!(last.peaks.cpu_pct, Some(25.0));
    assert!(last.sample_counts.values().any(|count| *count > 0));
}

#[tokio::test]
async fn unavailable_provider_never_fabricates_zeroes_in_live_or_persisted_data() {
    let provider = FakeProvider::new(false, Duration::ZERO);
    let sink = Arc::new(RecordingSink::default());
    let monitor = Monitor::start(
        provider.clone(),
        sink.clone(),
        fast_config(),
        MonitorVisibility::dashboard_visible(),
    )
    .unwrap();
    let handle = monitor.handle();

    assert!(
        wait_until(Duration::from_secs(2), || {
            all_foreground_fields_present(&handle.latest())
        })
        .await,
        "unavailable samples should still populate snapshot groups"
    );
    let snapshot = handle.latest();
    assert_eq!(
        snapshot.cpu.as_ref().unwrap().usage_pct,
        SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        snapshot.memory.as_ref().unwrap().total_bytes,
        SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        snapshot.battery.as_ref().unwrap().percent,
        SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        snapshot.processes,
        Some(SensorValue::Unavailable(UnavailabilityReason::ReadFailed))
    );
    assert!(handle.series().cpu_pct.is_empty());
    assert!(handle.series().memory_pct.is_empty());
    assert!(handle.series().temp_c.is_empty());

    assert!(monitor.shutdown(Duration::from_secs(2)).await);
    let minutes = sink.minutes();
    let last = minutes.last().expect("final minute flushed on shutdown");
    assert_eq!(last.cpu_pct, None);
    assert_eq!(last.ram_used_bytes, None);
    assert_eq!(last.temp_c, None);
    assert_eq!(last.gpu_pct, None);
    assert_eq!(last.battery_pct, None);
    assert_eq!(last.net_rx_bps, None);
    assert_eq!(last.peaks.cpu_pct, None);
    assert_eq!(last.peaks.temp_c, None);
    assert_eq!(last.peaks.gpu_pct, None);
    assert_eq!(
        last.unavailable.get("cpu"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        last.unavailable.get("memory"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        last.unavailable.get("thermal"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        last.unavailable.get("gpu"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        last.unavailable.get("battery"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert_eq!(
        last.unavailable.get("processes"),
        Some(&UnavailabilityReason::ReadFailed)
    );
    assert!(last.sample_counts.contains_key("cpu_ram"));
}
