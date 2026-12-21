//! Per-minute aggregation into `MinuteSnapshot` (ADR-0005, DATA model).
//!
//! Averages are computed only from genuinely available samples. Metrics with
//! no available sample in the bucket stay `None` (SQL NULL) and their
//! unavailability reason is recorded in `snapshot.unavailable`. No field is
//! ever defaulted to zero.

use std::collections::BTreeMap;

use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::telemetry::{BatteryState, MinuteSnapshot, SnapshotPeaks};

use crate::plan::SensorGroup;
use crate::sample::GroupSample;

/// Bucket start (Unix seconds) for a timestamp. Uses floor semantics so
/// negative pre-1970 test timestamps still bucket cleanly.
pub const fn bucket_for(ts: i64) -> i64 {
    ts.div_euclid(60) * 60
}

#[derive(Debug, Clone, Default)]
struct AccF64 {
    sum: f64,
    count: u32,
    reason: Option<UnavailabilityReason>,
}

impl AccF64 {
    fn observe(&mut self, value: &SensorValue<f64>) {
        match value {
            SensorValue::Available(value) if value.is_finite() => {
                self.sum += *value;
                self.count = self.count.saturating_add(1);
            }
            SensorValue::Available(_) => self.note(UnavailabilityReason::ReadFailed),
            SensorValue::Unavailable(reason) => self.note(*reason),
        }
    }

    fn note(&mut self, reason: UnavailabilityReason) {
        if self.reason.is_none() {
            self.reason = Some(reason);
        }
    }

    fn mean(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / f64::from(self.count))
    }

    fn mean_u64(&self) -> Option<u64> {
        let mean = self.mean()?;
        if mean.is_finite() && mean >= 0.0 {
            Some(mean.round() as u64)
        } else {
            None
        }
    }

    fn record_unavailable(
        &self,
        key: &str,
        unavailable: &mut BTreeMap<String, UnavailabilityReason>,
    ) {
        if self.count == 0 {
            if let Some(reason) = self.reason {
                unavailable.insert(key.to_owned(), reason);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct AccU64 {
    sum: u128,
    count: u32,
    reason: Option<UnavailabilityReason>,
}

impl AccU64 {
    fn observe(&mut self, value: &SensorValue<u64>) {
        match value {
            SensorValue::Available(value) => {
                self.sum = self.sum.saturating_add(u128::from(*value));
                self.count = self.count.saturating_add(1);
            }
            SensorValue::Unavailable(reason) => {
                if self.reason.is_none() {
                    self.reason = Some(*reason);
                }
            }
        }
    }

    fn mean(&self) -> Option<u64> {
        if self.count == 0 {
            return None;
        }
        let mean = self.sum as f64 / f64::from(self.count);
        if mean.is_finite() {
            Some(mean.round() as u64)
        } else {
            None
        }
    }

    fn record_unavailable(
        &self,
        key: &str,
        unavailable: &mut BTreeMap<String, UnavailabilityReason>,
    ) {
        if self.count == 0 {
            if let Some(reason) = self.reason {
                unavailable.insert(key.to_owned(), reason);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct AccU32 {
    sum: u64,
    count: u32,
    reason: Option<UnavailabilityReason>,
}

impl AccU32 {
    fn observe(&mut self, value: &SensorValue<u32>) {
        match value {
            SensorValue::Available(value) => {
                self.sum = self.sum.saturating_add(u64::from(*value));
                self.count = self.count.saturating_add(1);
            }
            SensorValue::Unavailable(reason) => {
                if self.reason.is_none() {
                    self.reason = Some(*reason);
                }
            }
        }
    }

    fn mean(&self) -> Option<u32> {
        if self.count == 0 {
            return None;
        }
        let mean = self.sum as f64 / f64::from(self.count);
        if mean.is_finite() {
            Some(mean.round().clamp(0.0, f64::from(u32::MAX)) as u32)
        } else {
            None
        }
    }

    fn record_unavailable(
        &self,
        key: &str,
        unavailable: &mut BTreeMap<String, UnavailabilityReason>,
    ) {
        if self.count == 0 {
            if let Some(reason) = self.reason {
                unavailable.insert(key.to_owned(), reason);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct PeakF64 {
    max: Option<f64>,
}

impl PeakF64 {
    fn observe(&mut self, value: &SensorValue<f64>) {
        if let SensorValue::Available(value) = value {
            if value.is_finite() {
                self.max = Some(match self.max {
                    Some(current) => current.max(*value),
                    None => *value,
                });
            }
        }
    }

    fn value(&self) -> Option<f64> {
        self.max
    }
}

#[derive(Debug, Clone, Default)]
struct PeakU32 {
    max: Option<u32>,
}

impl PeakU32 {
    fn observe(&mut self, value: &SensorValue<u32>) {
        if let SensorValue::Available(value) = value {
            self.max = Some(match self.max {
                Some(current) => current.max(*value),
                None => *value,
            });
        }
    }

    fn value(&self) -> Option<u32> {
        self.max
    }
}

#[derive(Debug, Clone, Default)]
struct BatteryChargingAcc {
    count_true: u32,
    count_false: u32,
    reason: Option<UnavailabilityReason>,
}

impl BatteryChargingAcc {
    fn observe(&mut self, state: &SensorValue<BatteryState>) {
        match state {
            SensorValue::Available(BatteryState::Charging) => {
                self.count_true = self.count_true.saturating_add(1);
            }
            SensorValue::Available(
                BatteryState::Discharging | BatteryState::Full | BatteryState::NotCharging,
            ) => {
                self.count_false = self.count_false.saturating_add(1);
            }
            SensorValue::Available(BatteryState::Unknown) => {
                if self.reason.is_none() {
                    self.reason = Some(UnavailabilityReason::Unknown);
                }
            }
            SensorValue::Unavailable(reason) => {
                if self.reason.is_none() {
                    self.reason = Some(*reason);
                }
            }
        }
    }

    fn value(&self) -> Option<bool> {
        if self.count_true == 0 && self.count_false == 0 {
            return None;
        }
        Some(self.count_true >= self.count_false && self.count_true > 0)
    }

    fn record_unavailable(
        &self,
        key: &str,
        unavailable: &mut BTreeMap<String, UnavailabilityReason>,
    ) {
        if self.value().is_none() {
            if let Some(reason) = self.reason {
                unavailable.insert(key.to_owned(), reason);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct LatestU64 {
    last: Option<u64>,
    reason: Option<UnavailabilityReason>,
}

impl LatestU64 {
    fn observe(&mut self, value: &SensorValue<u64>) {
        match value {
            SensorValue::Available(value) => self.last = Some(*value),
            SensorValue::Unavailable(reason) => {
                if self.reason.is_none() {
                    self.reason = Some(*reason);
                }
            }
        }
    }

    fn record_unavailable(
        &self,
        key: &str,
        unavailable: &mut BTreeMap<String, UnavailabilityReason>,
    ) {
        if self.last.is_none() {
            if let Some(reason) = self.reason {
                unavailable.insert(key.to_owned(), reason);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
struct MinuteAccumulator {
    cpu_pct: AccF64,
    cpu_freq_mhz: AccF64,
    cpu_peak: PeakF64,
    ram_used_bytes: AccU64,
    ram_total_bytes: AccU64,
    swap_used_bytes: AccU64,
    swap_total_bytes: AccU64,
    gpu_pct: AccF64,
    gpu_peak: PeakF64,
    gpu_temp_c: AccF64,
    temp_c: AccF64,
    temp_peak: PeakF64,
    fan_rpm: AccU32,
    fan_peak: PeakU32,
    disk_used_bytes: AccU64,
    disk_total_bytes: AccU64,
    battery_pct: AccF64,
    battery_charging: BatteryChargingAcc,
    battery_health_pct: AccF64,
    battery_power_w: AccF64,
    net_rx_bps: AccF64,
    net_tx_bps: AccF64,
    uptime_s: LatestU64,
    processes_reason: Option<UnavailabilityReason>,
    processes_available: bool,
    sample_counts: BTreeMap<String, u32>,
}

impl MinuteAccumulator {
    fn count_sample(&mut self, group: SensorGroup) {
        let entry = self
            .sample_counts
            .entry(group.key().to_owned())
            .or_insert(0);
        *entry = entry.saturating_add(1);
    }

    fn record(&mut self, group: SensorGroup, sample: &GroupSample) {
        self.count_sample(group);
        match sample {
            GroupSample::CpuRam { cpu, memory } => {
                self.cpu_pct.observe(&cpu.usage_pct);
                self.cpu_peak.observe(&cpu.usage_pct);
                self.cpu_freq_mhz.observe(&cpu.frequency_mhz);
                self.ram_used_bytes.observe(&memory.used_bytes);
                self.ram_total_bytes.observe(&memory.total_bytes);
                self.swap_used_bytes.observe(&memory.swap_used_bytes);
                self.swap_total_bytes.observe(&memory.swap_total_bytes);
            }
            GroupSample::Network(network) => {
                self.net_rx_bps.observe(&network.rx_bps);
                self.net_tx_bps.observe(&network.tx_bps);
            }
            GroupSample::Thermal(thermal) => {
                self.temp_c.observe(&thermal.hottest_c);
                self.temp_peak.observe(&thermal.hottest_c);
                self.fan_rpm.observe(&thermal.fan_rpm);
                self.fan_peak.observe(&thermal.fan_rpm);
            }
            GroupSample::Gpu(gpu) => {
                self.gpu_pct.observe(&gpu.usage_pct);
                self.gpu_peak.observe(&gpu.usage_pct);
                self.gpu_temp_c.observe(&gpu.temperature_c);
            }
            GroupSample::Battery(battery) => {
                self.battery_pct.observe(&battery.percent);
                self.battery_charging.observe(&battery.state);
                self.battery_health_pct.observe(&battery.health_pct);
                self.battery_power_w.observe(&battery.power_w);
            }
            GroupSample::Storage(storage) => {
                self.disk_used_bytes.observe(&storage.used_bytes);
                self.disk_total_bytes.observe(&storage.total_bytes);
            }
            GroupSample::System(system) => {
                self.uptime_s.observe(&system.uptime_seconds);
            }
            GroupSample::Processes(processes) => match processes {
                SensorValue::Available(_) => self.processes_available = true,
                SensorValue::Unavailable(reason) => {
                    if self.processes_reason.is_none() {
                        self.processes_reason = Some(*reason);
                    }
                }
            },
        }
    }

    fn finalize(&self, bucket_ts: i64) -> MinuteSnapshot {
        let mut unavailable = BTreeMap::new();
        self.cpu_pct.record_unavailable("cpu", &mut unavailable);
        self.cpu_freq_mhz
            .record_unavailable("cpu_frequency", &mut unavailable);
        self.ram_used_bytes
            .record_unavailable("memory", &mut unavailable);
        self.ram_total_bytes
            .record_unavailable("memory", &mut unavailable);
        self.swap_used_bytes
            .record_unavailable("swap", &mut unavailable);
        self.swap_total_bytes
            .record_unavailable("swap", &mut unavailable);
        self.gpu_pct.record_unavailable("gpu", &mut unavailable);
        self.gpu_temp_c
            .record_unavailable("gpu_temperature", &mut unavailable);
        self.temp_c.record_unavailable("thermal", &mut unavailable);
        self.fan_rpm.record_unavailable("fan", &mut unavailable);
        self.disk_used_bytes
            .record_unavailable("storage", &mut unavailable);
        self.disk_total_bytes
            .record_unavailable("storage", &mut unavailable);
        self.battery_pct
            .record_unavailable("battery", &mut unavailable);
        self.battery_charging
            .record_unavailable("battery_charging", &mut unavailable);
        self.battery_health_pct
            .record_unavailable("battery_health", &mut unavailable);
        self.battery_power_w
            .record_unavailable("battery_power", &mut unavailable);
        self.net_rx_bps
            .record_unavailable("network_rx", &mut unavailable);
        self.net_tx_bps
            .record_unavailable("network_tx", &mut unavailable);
        self.uptime_s.record_unavailable("uptime", &mut unavailable);
        if !self.processes_available {
            if let Some(reason) = self.processes_reason {
                unavailable.insert("processes".to_owned(), reason);
            }
        }

        MinuteSnapshot {
            bucket_ts,
            cpu_pct: self.cpu_pct.mean(),
            cpu_freq_mhz: self.cpu_freq_mhz.mean(),
            ram_used_bytes: self.ram_used_bytes.mean(),
            ram_total_bytes: self.ram_total_bytes.mean(),
            swap_used_bytes: self.swap_used_bytes.mean(),
            swap_total_bytes: self.swap_total_bytes.mean(),
            gpu_pct: self.gpu_pct.mean(),
            gpu_temp_c: self.gpu_temp_c.mean(),
            temp_c: self.temp_c.mean(),
            fan_rpm: self.fan_rpm.mean(),
            disk_used_bytes: self.disk_used_bytes.mean(),
            disk_total_bytes: self.disk_total_bytes.mean(),
            battery_pct: self.battery_pct.mean(),
            battery_charging: self.battery_charging.value(),
            battery_health_pct: self.battery_health_pct.mean(),
            battery_power_w: self.battery_power_w.mean(),
            net_rx_bps: self.net_rx_bps.mean_u64(),
            net_tx_bps: self.net_tx_bps.mean_u64(),
            uptime_s: self.uptime_s.last,
            health_score: None,
            health_coverage_pct: None,
            peaks: SnapshotPeaks {
                cpu_pct: self.cpu_peak.value(),
                temp_c: self.temp_peak.value(),
                fan_rpm: self.fan_peak.value(),
                gpu_pct: self.gpu_peak.value(),
            },
            unavailable,
            sample_counts: self.sample_counts.clone(),
        }
    }
}

/// Accumulates samples into aligned one-minute buckets.
#[derive(Debug, Clone, Default)]
pub struct Aggregator {
    current_bucket: Option<i64>,
    current: MinuteAccumulator,
}

impl Aggregator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current_bucket(&self) -> Option<i64> {
        self.current_bucket
    }

    /// Observes one sample. Returns the finalized previous minute when the
    /// sample enters a new minute bucket. Samples with a timestamp older than
    /// the current bucket (clock moved backwards) are ignored for aggregation.
    pub fn observe(
        &mut self,
        group: SensorGroup,
        sample: &GroupSample,
        ts: i64,
    ) -> Option<MinuteSnapshot> {
        let bucket = bucket_for(ts);
        match self.current_bucket {
            None => {
                self.current_bucket = Some(bucket);
                self.current = MinuteAccumulator::default();
                self.current.record(group, sample);
                None
            }
            Some(current) if bucket == current => {
                self.current.record(group, sample);
                None
            }
            Some(current) if bucket > current => {
                let finalized = self.current.finalize(current);
                self.current_bucket = Some(bucket);
                self.current = MinuteAccumulator::default();
                self.current.record(group, sample);
                Some(finalized)
            }
            Some(_) => None,
        }
    }

    /// Finalizes the current bucket once the wall clock has moved past it.
    pub fn flush_if_due(&mut self, now_ts: i64) -> Option<MinuteSnapshot> {
        let now_bucket = bucket_for(now_ts);
        match self.current_bucket {
            Some(current) if now_bucket > current => self.take_current(),
            _ => None,
        }
    }

    /// Finalizes and resets the current partial bucket (shutdown or test).
    pub fn take_current(&mut self) -> Option<MinuteSnapshot> {
        let bucket = self.current_bucket.take()?;
        let accumulator = std::mem::take(&mut self.current);
        Some(accumulator.finalize(bucket))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blay_core::model::telemetry::{
        CpuReading, GpuReading, MemoryReading, NetworkReading, ThermalReading,
    };

    const TS: i64 = 1_767_225_612;

    fn cpu_sample(usage: f64, freq: f64) -> GroupSample {
        GroupSample::CpuRam {
            cpu: CpuReading {
                usage_pct: SensorValue::Available(usage),
                frequency_mhz: SensorValue::Available(freq),
            },
            memory: MemoryReading {
                used_bytes: SensorValue::Available(4_000),
                total_bytes: SensorValue::Available(16_000),
                swap_used_bytes: SensorValue::Available(0),
                swap_total_bytes: SensorValue::Available(2_000),
            },
        }
    }

    #[test]
    fn bucket_boundaries_are_one_minute_aligned() {
        assert_eq!(bucket_for(0), 0);
        assert_eq!(bucket_for(59), 0);
        assert_eq!(bucket_for(60), 60);
        assert_eq!(bucket_for(TS), 1_767_225_600);
        assert_eq!(bucket_for(-1), -60);
        assert_eq!(bucket_for(-61), -120);
    }

    #[test]
    fn averages_peaks_and_sample_counts_are_computed_per_bucket() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        assert!(aggregator
            .observe(SensorGroup::CpuRam, &cpu_sample(10.0, 2_000.0), start)
            .is_none());
        assert!(aggregator
            .observe(SensorGroup::CpuRam, &cpu_sample(30.0, 3_000.0), start + 30)
            .is_none());
        let thermal = GroupSample::Thermal(ThermalReading {
            hottest_c: SensorValue::Available(55.0),
            hottest_label: Some("coretemp".to_owned()),
            fan_rpm: SensorValue::Available(2_100),
            sensor_count: 3,
        });
        assert!(aggregator
            .observe(SensorGroup::Thermal, &thermal, start + 35)
            .is_none());

        let minute = aggregator.take_current().unwrap();
        assert_eq!(minute.bucket_ts, start);
        assert_eq!(minute.cpu_pct, Some(20.0));
        assert_eq!(minute.cpu_freq_mhz, Some(2_500.0));
        assert_eq!(minute.ram_used_bytes, Some(4_000));
        assert_eq!(minute.ram_total_bytes, Some(16_000));
        assert_eq!(minute.swap_total_bytes, Some(2_000));
        assert_eq!(minute.temp_c, Some(55.0));
        assert_eq!(minute.fan_rpm, Some(2_100));
        assert_eq!(minute.peaks.cpu_pct, Some(30.0));
        assert_eq!(minute.peaks.temp_c, Some(55.0));
        assert_eq!(minute.peaks.fan_rpm, Some(2_100));
        assert_eq!(minute.sample_counts[&"cpu_ram".to_owned()], 2);
        assert_eq!(minute.sample_counts[&"thermal".to_owned()], 1);
        assert!(minute.unavailable.is_empty());
        assert_eq!(minute.gpu_pct, None);
        assert_eq!(minute.battery_pct, None);
        assert_eq!(minute.health_score, None);
    }

    #[test]
    fn unavailable_metrics_stay_null_with_a_reason_and_no_zero() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        let unavailable_cpu =
            GroupSample::unavailable(SensorGroup::CpuRam, UnavailabilityReason::ReadFailed);
        aggregator.observe(SensorGroup::CpuRam, &unavailable_cpu, start);
        let unavailable_battery =
            GroupSample::unavailable(SensorGroup::Battery, UnavailabilityReason::NoHardware);
        aggregator.observe(SensorGroup::Battery, &unavailable_battery, start);
        aggregator.observe(
            SensorGroup::Gpu,
            &GroupSample::Gpu(GpuReading::all_unavailable(
                UnavailabilityReason::NotSupported,
            )),
            start,
        );
        aggregator.observe(
            SensorGroup::Network,
            &GroupSample::Network(NetworkReading::all_unavailable(
                UnavailabilityReason::PermissionDenied,
            )),
            start,
        );

        let minute = aggregator.take_current().unwrap();
        assert_eq!(minute.cpu_pct, None);
        assert_eq!(minute.cpu_freq_mhz, None);
        assert_eq!(minute.ram_used_bytes, None);
        assert_eq!(minute.battery_pct, None);
        assert_eq!(minute.battery_charging, None);
        assert_eq!(minute.gpu_pct, None);
        assert_eq!(minute.net_rx_bps, None);
        assert_eq!(minute.peaks.cpu_pct, None);
        assert_eq!(minute.peaks.temp_c, None);
        assert_eq!(minute.unavailable["cpu"], UnavailabilityReason::ReadFailed);
        assert_eq!(
            minute.unavailable["memory"],
            UnavailabilityReason::ReadFailed
        );
        assert_eq!(
            minute.unavailable["battery"],
            UnavailabilityReason::NoHardware
        );
        assert_eq!(
            minute.unavailable["battery_health"],
            UnavailabilityReason::NoHardware
        );
        assert_eq!(
            minute.unavailable["gpu"],
            UnavailabilityReason::NotSupported
        );
        assert_eq!(
            minute.unavailable["network_rx"],
            UnavailabilityReason::PermissionDenied
        );
        assert_eq!(minute.sample_counts[&"cpu_ram".to_owned()], 1);

        // Unscheduled groups (never observed) are NULL without an invented
        // unavailability reason.
        assert_eq!(minute.unavailable.get("thermal"), None);
        assert_eq!(minute.temp_c, None);
        assert_eq!(minute.sample_counts.get("thermal"), None);
    }

    #[test]
    fn partial_availability_uses_available_samples_only() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        let mixed = GroupSample::CpuRam {
            cpu: CpuReading {
                usage_pct: SensorValue::Available(40.0),
                frequency_mhz: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            },
            memory: MemoryReading {
                used_bytes: SensorValue::Available(8_000),
                total_bytes: SensorValue::Available(16_000),
                swap_used_bytes: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                swap_total_bytes: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            },
        };
        aggregator.observe(SensorGroup::CpuRam, &mixed, start);
        let minute = aggregator.take_current().unwrap();
        assert_eq!(minute.cpu_pct, Some(40.0));
        assert_eq!(minute.cpu_freq_mhz, None);
        assert_eq!(
            minute.unavailable["cpu_frequency"],
            UnavailabilityReason::NotSupported
        );
        assert_eq!(
            minute.unavailable["swap"],
            UnavailabilityReason::NotSupported
        );
        assert_eq!(minute.unavailable.get("cpu"), None);
        assert_eq!(minute.unavailable.get("memory"), None);
    }

    #[test]
    fn minute_rollover_finalizes_previous_bucket_once() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        aggregator.observe(SensorGroup::CpuRam, &cpu_sample(10.0, 100.0), start + 10);
        assert!(aggregator.flush_if_due(start + 30).is_none());
        assert!(aggregator.flush_if_due(start + 60).is_some());
        assert!(aggregator.flush_if_due(start + 90).is_none());
        assert_eq!(aggregator.current_bucket(), None);

        aggregator.observe(SensorGroup::CpuRam, &cpu_sample(20.0, 200.0), start + 70);
        let finalized = aggregator
            .observe(SensorGroup::CpuRam, &cpu_sample(30.0, 300.0), start + 125)
            .unwrap();
        assert_eq!(finalized.bucket_ts, start + 60);
        assert_eq!(finalized.cpu_pct, Some(20.0));
        assert_eq!(finalized.sample_counts[&"cpu_ram".to_owned()], 1);

        // Clock moved backwards: ignored for aggregation.
        assert!(aggregator
            .observe(SensorGroup::CpuRam, &cpu_sample(99.0, 99.0), start + 60)
            .is_none());
        let current = aggregator.take_current().unwrap();
        assert_eq!(current.bucket_ts, start + 120);
        assert_eq!(current.cpu_pct, Some(30.0));
    }

    #[test]
    fn charging_state_is_aggregated_honestly() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        let battery = |state: SensorValue<BatteryState>| {
            GroupSample::Battery(blay_core::model::telemetry::BatteryReading {
                percent: SensorValue::Available(75.0),
                state,
                health_pct: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                power_w: SensorValue::Available(12.5),
                cycle_count: SensorValue::Available(200),
            })
        };
        aggregator.observe(
            SensorGroup::Battery,
            &battery(SensorValue::Available(BatteryState::Charging)),
            start,
        );
        aggregator.observe(
            SensorGroup::Battery,
            &battery(SensorValue::Available(BatteryState::Discharging)),
            start + 30,
        );
        let minute = aggregator.take_current().unwrap();
        assert_eq!(minute.battery_pct, Some(75.0));
        assert_eq!(minute.battery_charging, Some(true));
        assert_eq!(minute.battery_power_w, Some(12.5));
        assert_eq!(
            minute.unavailable["battery_health"],
            UnavailabilityReason::NotSupported
        );
    }

    #[test]
    fn processes_unavailable_reason_recorded_without_column() {
        let mut aggregator = Aggregator::new();
        let start = bucket_for(TS);
        aggregator.observe(
            SensorGroup::Processes,
            &GroupSample::Processes(SensorValue::Unavailable(
                UnavailabilityReason::PermissionDenied,
            )),
            start,
        );
        let minute = aggregator.take_current().unwrap();
        assert_eq!(
            minute.unavailable["processes"],
            UnavailabilityReason::PermissionDenied
        );
        assert_eq!(minute.sample_counts[&"processes".to_owned()], 1);
    }
}
