use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::sensor::{SensorValue, UnavailabilityReason};

/// Convenience constructor for an unavailable sensor field.
pub const fn unavailable<T>(reason: UnavailabilityReason) -> SensorValue<T> {
    SensorValue::Unavailable(reason)
}

// ---------------------------------------------------------------------------
// Live readings. Each sensor field is a SensorValue so an unavailable metric
// is never represented as zero.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuReading {
    pub usage_pct: SensorValue<f64>,
    pub frequency_mhz: SensorValue<f64>,
}

impl CpuReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            usage_pct: unavailable(reason),
            frequency_mhz: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReading {
    pub used_bytes: SensorValue<u64>,
    pub total_bytes: SensorValue<u64>,
    pub swap_used_bytes: SensorValue<u64>,
    pub swap_total_bytes: SensorValue<u64>,
}

impl MemoryReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            used_bytes: unavailable(reason),
            total_bytes: unavailable(reason),
            swap_used_bytes: unavailable(reason),
            swap_total_bytes: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterfaceReading {
    pub name: String,
    pub rx_bps: SensorValue<f64>,
    pub tx_bps: SensorValue<f64>,
    /// Link state from the OS (`operstate`), or Unavailable when unknown.
    pub up: SensorValue<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkReading {
    pub rx_bps: SensorValue<f64>,
    pub tx_bps: SensorValue<f64>,
    pub rx_total_bytes: SensorValue<u64>,
    pub tx_total_bytes: SensorValue<u64>,
    pub interfaces: SensorValue<Vec<NetworkInterfaceReading>>,
}

impl NetworkReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            rx_bps: unavailable(reason),
            tx_bps: unavailable(reason),
            rx_total_bytes: unavailable(reason),
            tx_total_bytes: unavailable(reason),
            interfaces: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeUsage {
    pub name: String,
    pub mount_point: String,
    pub file_system: Option<String>,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub removable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageReading {
    pub used_bytes: SensorValue<u64>,
    pub total_bytes: SensorValue<u64>,
    pub available_bytes: SensorValue<u64>,
    pub volumes: SensorValue<Vec<VolumeUsage>>,
}

impl StorageReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            used_bytes: unavailable(reason),
            total_bytes: unavailable(reason),
            available_bytes: unavailable(reason),
            volumes: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryReading {
    pub percent: SensorValue<f64>,
    pub state: SensorValue<BatteryState>,
    pub health_pct: SensorValue<f64>,
    pub power_w: SensorValue<f64>,
    pub cycle_count: SensorValue<u32>,
}

impl BatteryReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            percent: unavailable(reason),
            state: unavailable(reason),
            health_pct: unavailable(reason),
            power_w: unavailable(reason),
            cycle_count: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalReading {
    /// Hottest readable hardware sensor (may be a motherboard or Wi-Fi chip
    /// when no CPU-specific sensor is exposed). `hottest_label` says which.
    pub hottest_c: SensorValue<f64>,
    pub hottest_label: Option<String>,
    pub fan_rpm: SensorValue<u32>,
    pub sensor_count: u32,
}

impl ThermalReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            hottest_c: unavailable(reason),
            hottest_label: None,
            fan_rpm: unavailable(reason),
            sensor_count: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuReading {
    pub usage_pct: SensorValue<f64>,
    pub temperature_c: SensorValue<f64>,
}

impl GpuReading {
    pub const fn all_unavailable(reason: UnavailabilityReason) -> Self {
        Self {
            usage_pct: unavailable(reason),
            temperature_c: unavailable(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    /// Process name only. Command line and arguments are never collected.
    pub name: String,
    /// Share of total machine CPU capacity (0..=100).
    pub cpu_pct: f64,
    pub memory_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub cpu_brand: String,
    pub logical_cores: u32,
    pub uptime_seconds: SensorValue<u64>,
}

impl SystemInfo {
    pub fn unknown(reason: UnavailabilityReason) -> Self {
        Self {
            os_name: "Unknown".to_owned(),
            os_version: "Unknown".to_owned(),
            kernel_version: "Unknown".to_owned(),
            cpu_brand: "Unknown".to_owned(),
            logical_cores: 0,
            uptime_seconds: unavailable(reason),
        }
    }
}

/// Latest coalesced telemetry snapshot. `None` for a group means the group has
/// not been sampled yet (render "waiting", not N/A). Explicit sensor absence is
/// carried inside the reading as `SensorValue::Unavailable`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub updated_at: i64,
    pub cpu: Option<CpuReading>,
    pub memory: Option<MemoryReading>,
    pub network: Option<NetworkReading>,
    pub storage: Option<StorageReading>,
    pub battery: Option<BatteryReading>,
    pub thermal: Option<ThermalReading>,
    pub gpu: Option<GpuReading>,
    pub processes: Option<SensorValue<Vec<ProcessInfo>>>,
    pub system: Option<SystemInfo>,
}

impl TelemetrySnapshot {
    pub const fn empty() -> Self {
        Self {
            updated_at: 0,
            cpu: None,
            memory: None,
            network: None,
            storage: None,
            battery: None,
            thermal: None,
            gpu: None,
            processes: None,
            system: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Aggregated minute records handed to persistence.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotPeaks {
    pub cpu_pct: Option<f64>,
    pub temp_c: Option<f64>,
    pub fan_rpm: Option<u32>,
    pub gpu_pct: Option<f64>,
}

/// One aggregated minute (bucket start) ready for `system_snapshots`.
/// `None` means the metric was unavailable for the whole bucket; it is stored
/// as SQL NULL along with the reason in `unavailable`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinuteSnapshot {
    pub bucket_ts: i64,
    pub cpu_pct: Option<f64>,
    pub cpu_freq_mhz: Option<f64>,
    pub ram_used_bytes: Option<u64>,
    pub ram_total_bytes: Option<u64>,
    pub swap_used_bytes: Option<u64>,
    pub swap_total_bytes: Option<u64>,
    pub gpu_pct: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub temp_c: Option<f64>,
    pub fan_rpm: Option<u32>,
    pub disk_used_bytes: Option<u64>,
    pub disk_total_bytes: Option<u64>,
    pub battery_pct: Option<f64>,
    pub battery_charging: Option<bool>,
    pub battery_health_pct: Option<f64>,
    pub battery_power_w: Option<f64>,
    pub net_rx_bps: Option<u64>,
    pub net_tx_bps: Option<u64>,
    pub uptime_s: Option<u64>,
    pub health_score: Option<u8>,
    pub health_coverage_pct: Option<u8>,
    pub peaks: SnapshotPeaks,
    /// Reason per unavailable metric/group key, for example `thermal`.
    pub unavailable: BTreeMap<String, UnavailabilityReason>,
    /// Number of samples aggregated per group, for diagnostics.
    pub sample_counts: BTreeMap<String, u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_serialize_sensors_as_tagged_values() {
        let reading = BatteryReading {
            percent: SensorValue::Available(73.0),
            state: SensorValue::Available(BatteryState::Discharging),
            health_pct: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            power_w: SensorValue::Unavailable(UnavailabilityReason::NoHardware),
            cycle_count: SensorValue::Available(274),
        };
        let json = serde_json::to_value(&reading).unwrap();
        assert_eq!(
            json["percent"],
            serde_json::json!({"status": "available", "value": 73.0})
        );
        assert_eq!(
            json["state"],
            serde_json::json!({"status": "available", "value": "discharging"})
        );
        assert_eq!(
            json["healthPct"],
            serde_json::json!({"status": "unavailable", "value": "not_supported"})
        );
    }

    #[test]
    fn empty_snapshot_groups_are_null_not_zero() {
        let json = serde_json::to_value(TelemetrySnapshot::empty()).unwrap();
        assert_eq!(json["cpu"], serde_json::Value::Null);
        assert_eq!(json["battery"], serde_json::Value::Null);
        assert_eq!(json["processes"], serde_json::Value::Null);
    }

    #[test]
    fn unavailable_readings_never_contain_numeric_values() {
        let readings = [
            serde_json::to_value(CpuReading::all_unavailable(
                UnavailabilityReason::NotImplementedOnOs,
            ))
            .unwrap(),
            serde_json::to_value(MemoryReading::all_unavailable(
                UnavailabilityReason::ReadFailed,
            ))
            .unwrap(),
            serde_json::to_value(NetworkReading::all_unavailable(
                UnavailabilityReason::PermissionDenied,
            ))
            .unwrap(),
            serde_json::to_value(StorageReading::all_unavailable(
                UnavailabilityReason::NoHardware,
            ))
            .unwrap(),
            serde_json::to_value(BatteryReading::all_unavailable(
                UnavailabilityReason::NoHardware,
            ))
            .unwrap(),
            serde_json::to_value(ThermalReading::all_unavailable(
                UnavailabilityReason::NoHardware,
            ))
            .unwrap(),
            serde_json::to_value(GpuReading::all_unavailable(
                UnavailabilityReason::NotSupported,
            ))
            .unwrap(),
        ];
        for reading in readings {
            let object = reading.as_object().unwrap();
            for (field, value) in object {
                if field == "sensorCount" || field == "hottestLabel" {
                    continue;
                }
                assert_eq!(
                    value["status"], "unavailable",
                    "{field} must be explicitly unavailable"
                );
            }
        }
    }
}
