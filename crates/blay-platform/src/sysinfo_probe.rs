//! Shared `sysinfo`-backed probe used by every OS adapter for CPU, memory,
//! network, storage, processes, and system information (ADR-0004).
//!
//! Anything the backend cannot measure is returned as
//! `SensorValue::Unavailable(reason)`; this module never invents values.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use blay_core::model::capability::{Capability, CapabilityId};
use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::telemetry::{
    BatteryReading, CpuReading, GpuReading, MemoryReading, NetworkInterfaceReading, NetworkReading,
    ProcessInfo, StorageReading, SystemInfo, ThermalReading, VolumeUsage,
};
use blay_core::ports::SystemProvider;
use sysinfo::{
    Components, CpuRefreshKind, Disks, MemoryRefreshKind, Networks, ProcessRefreshKind,
    ProcessesToUpdate, RefreshKind, System,
};

const MIN_CPU_SAMPLE: Duration = Duration::from_millis(100);
const MIN_NETWORK_SAMPLE: Duration = Duration::from_millis(100);
const MIN_PROCESS_SAMPLE: Duration = Duration::from_millis(50);

struct NetworkState {
    networks: Networks,
    last_refresh: Instant,
}

/// Thread-safe wrapper around the `sysinfo` collectors. All methods block
/// briefly and are intended to be called from monitoring worker threads.
pub struct SysinfoProbe {
    system: Mutex<System>,
    network: Mutex<NetworkState>,
    disks: Mutex<Disks>,
    components: Mutex<Components>,
    cpu_primed: Mutex<bool>,
    processes_primed: Mutex<bool>,
}

impl SysinfoProbe {
    pub fn new() -> Self {
        let system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::nothing().with_cpu_usage().with_frequency())
                .with_memory(MemoryRefreshKind::nothing().with_ram().with_swap()),
        );
        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();
        // Keep components lazy so first refresh happens on the monitoring worker
        // thread instead of Tauri's main GUI thread (avoids Windows STA COM clashes).
        let components = Components::new();
        Self {
            system: Mutex::new(system),
            network: Mutex::new(NetworkState {
                networks,
                last_refresh: Instant::now(),
            }),
            disks: Mutex::new(disks),
            components: Mutex::new(components),
            cpu_primed: Mutex::new(false),
            processes_primed: Mutex::new(false),
        }
    }

    fn system(&self) -> std::sync::MutexGuard<'_, System> {
        self.system
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn read_cpu(&self) -> CpuReading {
        let mut system = self.system();
        let mut primed = self
            .cpu_primed
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !*primed {
            // `sysinfo` computes usage from the delta between two refreshes.
            // Take a real short delta instead of reporting the creation-time
            // baseline as 0 %.
            system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
            std::thread::sleep(MIN_CPU_SAMPLE);
            *primed = true;
        }
        system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage().with_frequency());
        let cpus = system.cpus();
        let cpu_count = cpus.len();
        if cpu_count == 0 {
            return CpuReading::all_unavailable(UnavailabilityReason::NotSupported);
        }
        let usage = f64::from(system.global_cpu_usage()).clamp(0.0, 100.0);
        let frequencies: Vec<u64> = cpus
            .iter()
            .map(|cpu| cpu.frequency())
            .filter(|frequency| *frequency > 0)
            .collect();
        let frequency = if frequencies.is_empty() {
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        } else {
            let sum: u64 = frequencies.iter().sum();
            let average = sum as f64 / frequencies.len() as f64;
            if average.is_finite() && average > 0.0 {
                SensorValue::Available(average)
            } else {
                SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
            }
        };
        CpuReading {
            usage_pct: SensorValue::Available(usage),
            frequency_mhz: frequency,
        }
    }

    fn read_memory(&self) -> MemoryReading {
        let mut system = self.system();
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram().with_swap());
        let total = system.total_memory();
        let used = system.used_memory().min(total);
        let (ram_used, ram_total) = if total == 0 {
            (
                SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            )
        } else {
            (SensorValue::Available(used), SensorValue::Available(total))
        };
        let swap_total = system.total_swap();
        let swap_used = system.used_swap();
        // A machine with zero swap configured is a genuine measured 0/0 on
        // Linux/macOS. Windows reports swap via the page file and can also
        // legitimately be zero. If swap exceeds total (a driver race), mark
        // the pair unavailable rather than showing impossible numbers.
        let (swap_used_value, swap_total_value) = if swap_total == 0 && swap_used > 0 {
            (
                SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
                SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
            )
        } else {
            (
                SensorValue::Available(swap_used.min(swap_total)),
                SensorValue::Available(swap_total),
            )
        };
        MemoryReading {
            used_bytes: ram_used,
            total_bytes: ram_total,
            swap_used_bytes: swap_used_value,
            swap_total_bytes: swap_total_value,
        }
    }

    fn read_network(&self) -> NetworkReading {
        let mut state = self
            .network
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let elapsed = state.last_refresh.elapsed();
        if elapsed < MIN_NETWORK_SAMPLE {
            std::thread::sleep(MIN_NETWORK_SAMPLE - elapsed);
        }
        let now = Instant::now();
        let seconds = now
            .duration_since(state.last_refresh)
            .as_secs_f64()
            .max(0.001);
        state.last_refresh = now;
        state.networks.refresh(true);

        let mut rx_delta: u64 = 0;
        let mut tx_delta: u64 = 0;
        let mut rx_total: u64 = 0;
        let mut tx_total: u64 = 0;
        let mut interfaces = Vec::new();
        for (name, data) in state.networks.iter() {
            let received = data.received();
            let transmitted = data.transmitted();
            rx_delta = rx_delta.saturating_add(received);
            tx_delta = tx_delta.saturating_add(transmitted);
            rx_total = rx_total.saturating_add(data.total_received());
            tx_total = tx_total.saturating_add(data.total_transmitted());
            let rx_bps = received as f64 / seconds;
            let tx_bps = transmitted as f64 / seconds;
            interfaces.push(NetworkInterfaceReading {
                name: name.clone(),
                rx_bps: if rx_bps.is_finite() {
                    SensorValue::Available(rx_bps)
                } else {
                    SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
                },
                tx_bps: if tx_bps.is_finite() {
                    SensorValue::Available(tx_bps)
                } else {
                    SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
                },
                up: interface_link_state(name),
            });
        }
        if interfaces.is_empty() {
            return NetworkReading::all_unavailable(UnavailabilityReason::NoHardware);
        }
        interfaces.sort_by(|left, right| left.name.cmp(&right.name));
        NetworkReading {
            rx_bps: SensorValue::Available(rx_delta as f64 / seconds),
            tx_bps: SensorValue::Available(tx_delta as f64 / seconds),
            rx_total_bytes: SensorValue::Available(rx_total),
            tx_total_bytes: SensorValue::Available(tx_total),
            interfaces: SensorValue::Available(interfaces),
        }
    }

    fn read_storage(&self) -> StorageReading {
        let mut disks = self
            .disks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        disks.refresh(true);
        let mut volumes = Vec::new();
        for disk in disks.list() {
            let total = disk.total_space();
            if total == 0 {
                continue;
            }
            let mount = disk.mount_point().to_string_lossy().into_owned();
            let file_system = {
                let text = disk.file_system().to_string_lossy().trim().to_owned();
                (!text.is_empty()).then_some(text)
            };
            if is_virtual_volume(&mount, file_system.as_deref(), disk.is_removable()) {
                continue;
            }
            let name = {
                let text = disk.name().to_string_lossy().trim().to_owned();
                if text.is_empty() {
                    mount.clone()
                } else {
                    text
                }
            };
            let available = disk.available_space().min(total);
            volumes.push(VolumeUsage {
                name,
                mount_point: mount,
                file_system,
                total_bytes: total,
                used_bytes: total.saturating_sub(available),
                available_bytes: available,
                removable: disk.is_removable(),
            });
        }
        if volumes.is_empty() {
            return StorageReading::all_unavailable(UnavailabilityReason::NoHardware);
        }
        volumes.sort_by(|left, right| left.mount_point.cmp(&right.mount_point));
        let total: u64 = volumes.iter().map(|volume| volume.total_bytes).sum();
        let used: u64 = volumes.iter().map(|volume| volume.used_bytes).sum();
        let available: u64 = volumes.iter().map(|volume| volume.available_bytes).sum();
        StorageReading {
            used_bytes: SensorValue::Available(used),
            total_bytes: SensorValue::Available(total),
            available_bytes: SensorValue::Available(available),
            volumes: SensorValue::Available(volumes),
        }
    }

    fn read_processes(&self, limit: usize) -> SensorValue<Vec<ProcessInfo>> {
        let limit = limit.min(64);
        let mut system = self.system();
        let mut primed = self
            .processes_primed
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
        if !*primed {
            system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
            std::thread::sleep(MIN_PROCESS_SAMPLE);
            *primed = true;
        }
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        let cores = system.cpus().len().max(1) as f64;
        let mut processes: Vec<ProcessInfo> = system
            .processes()
            .values()
            .map(|process| {
                let cpu = (f64::from(process.cpu_usage()) / cores).clamp(0.0, 100.0);
                ProcessInfo {
                    pid: process.pid().as_u32(),
                    name: process.name().to_string_lossy().into_owned(),
                    cpu_pct: if cpu.is_finite() { cpu } else { 0.0 },
                    memory_bytes: process.memory(),
                }
            })
            .collect();
        if processes.is_empty() {
            return SensorValue::Unavailable(UnavailabilityReason::ReadFailed);
        }
        processes.sort_by(|left, right| {
            right
                .cpu_pct
                .total_cmp(&left.cpu_pct)
                .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
                .then_with(|| left.pid.cmp(&right.pid))
        });
        processes.truncate(limit);
        SensorValue::Available(processes)
    }

    fn read_sysinfo_thermal(&self) -> Option<(String, f64, u32)> {
        let mut components = self
            .components
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        components.refresh(true);
        let mut hottest: Option<(String, f64)> = None;
        let mut sensor_count: u32 = 0;

        for component in components.list() {
            let Some(temp) = component.temperature() else {
                continue;
            };
            let celsius = f64::from(temp);
            if !valid_celsius(celsius) {
                continue;
            }
            sensor_count = sensor_count.saturating_add(1);
            let label = component.label().trim().to_owned();
            let replace = hottest
                .as_ref()
                .is_none_or(|(_, current)| celsius > *current);
            if replace {
                hottest = Some((label, celsius));
            }
        }

        hottest.map(|(label, celsius)| (label, celsius, sensor_count))
    }

    fn read_thermal(&self) -> ThermalReading {
        #[cfg(target_os = "windows")]
        {
            // Layer 1 & 2: WebView2-safe WMI thermal zones (non-admin CIMV2
            // PerfFormattedData first, then ROOT\WMI MSAcpi_ThermalZoneTemperature).
            if let Some((label, celsius, sensor_count)) = windows_thermal::read_wmi_thermal() {
                return ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: (!label.is_empty()).then_some(label),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count,
                };
            }
            if let Some((label, celsius, sensor_count)) = self.read_sysinfo_thermal() {
                return ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: (!label.is_empty()).then_some(label),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count,
                };
            }
            // Layer 3: non-admin laptop battery temperature via IOCTL_BATTERY_QUERY_INFORMATION.
            if let Some(celsius) = read_battery_temperature_c() {
                return ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: Some("Battery".to_owned()),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count: 1,
                };
            }
            ThermalReading::all_unavailable(UnavailabilityReason::NotSupported)
        }

        #[cfg(target_os = "macos")]
        {
            if let Some((label, celsius, sensor_count)) = self.read_sysinfo_thermal() {
                return ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: (!label.is_empty()).then_some(label),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count,
                };
            }
            // Fallback for sandboxed/VM MacBooks: IOKit IOPMPowerSource battery temperature.
            if let Some(celsius) = read_battery_temperature_c() {
                return ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: Some("Battery".to_owned()),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count: 1,
                };
            }
            ThermalReading::all_unavailable(UnavailabilityReason::NotSupported)
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            match self.read_sysinfo_thermal() {
                Some((label, celsius, sensor_count)) => ThermalReading {
                    hottest_c: SensorValue::Available(celsius),
                    hottest_label: (!label.is_empty()).then_some(label),
                    fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    sensor_count,
                },
                None => ThermalReading::all_unavailable(UnavailabilityReason::NotSupported),
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn read_battery(&self) -> BatteryReading {
        use blay_core::model::telemetry::BatteryState;
        use starship_battery::units::{power, ratio};
        use starship_battery::{Manager, State};

        let Ok(manager) = Manager::new() else {
            return BatteryReading::all_unavailable(UnavailabilityReason::ReadFailed);
        };
        let Ok(batteries) = manager.batteries() else {
            return BatteryReading::all_unavailable(UnavailabilityReason::ReadFailed);
        };

        let mut saw_any = false;
        let mut chosen = None;
        for entry in batteries {
            saw_any = true;
            if let Ok(battery) = entry {
                chosen = Some(battery);
                break;
            }
        }
        let Some(battery) = chosen else {
            let reason = if saw_any {
                UnavailabilityReason::ReadFailed
            } else {
                UnavailabilityReason::NoHardware
            };
            return BatteryReading::all_unavailable(reason);
        };

        let soc = f64::from(battery.state_of_charge().get::<ratio::percent>());
        let percent = if soc.is_finite() {
            SensorValue::Available(soc.clamp(0.0, 100.0))
        } else {
            SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
        };

        let state = SensorValue::Available(match battery.state() {
            State::Charging => BatteryState::Charging,
            State::Discharging | State::Empty => BatteryState::Discharging,
            State::Full => BatteryState::Full,
            State::Paused => BatteryState::NotCharging,
            State::Unknown => BatteryState::Unknown,
        });

        let soh = f64::from(battery.state_of_health().get::<ratio::percent>());
        let health_pct = if soh.is_finite() && soh > 0.0 {
            SensorValue::Available(soh.clamp(0.0, 100.0))
        } else {
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        };

        let watts = f64::from(battery.energy_rate().get::<power::watt>());
        let power_w = if watts.is_finite() && watts >= 0.0 {
            SensorValue::Available(watts.abs())
        } else {
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        };

        let cycle_count = match battery.cycle_count() {
            Some(count) => SensorValue::Available(count),
            None => SensorValue::Unavailable(UnavailabilityReason::NotSupported),
        };

        BatteryReading {
            percent,
            state,
            health_pct,
            power_w,
            cycle_count,
        }
    }

    #[cfg(target_os = "linux")]
    fn read_battery(&self) -> BatteryReading {
        BatteryReading::all_unavailable(UnavailabilityReason::NotImplementedOnOs)
    }

    fn read_system_info(&self) -> SystemInfo {
        let system = self.system();
        let cpus = system.cpus();
        let logical_cores = u32::try_from(cpus.len()).unwrap_or(u32::MAX);
        let cpu_brand = cpus
            .first()
            .map(|cpu| cpu.brand().trim().to_owned())
            .filter(|brand| !brand.is_empty())
            .unwrap_or_else(|| "Unknown".to_owned());
        let uptime = System::uptime();
        SystemInfo {
            os_name: System::name().unwrap_or_else(|| "Unknown".to_owned()),
            os_version: System::os_version().unwrap_or_else(|| "Unknown".to_owned()),
            kernel_version: System::kernel_version().unwrap_or_else(|| "Unknown".to_owned()),
            cpu_brand,
            logical_cores,
            uptime_seconds: if uptime > 0 {
                SensorValue::Available(uptime)
            } else {
                SensorValue::Unavailable(UnavailabilityReason::NotSupported)
            },
        }
    }
}

impl Default for SysinfoProbe {
    fn default() -> Self {
        Self::new()
    }
}

fn valid_celsius(celsius: f64) -> bool {
    celsius.is_finite() && (-40.0..=200.0).contains(&celsius)
}

#[cfg(any(target_os = "windows", test))]
fn tenths_kelvin_to_celsius(raw: f64) -> Option<f64> {
    if !raw.is_finite() || raw <= 0.0 {
        return None;
    }
    let celsius = raw / 10.0 - 273.15;
    (1.0..=150.0).contains(&celsius).then_some(celsius)
}

#[cfg(any(target_os = "windows", test))]
fn kelvin_to_celsius(raw: f64) -> Option<f64> {
    if !raw.is_finite() || raw <= 0.0 {
        return None;
    }
    let celsius = raw - 273.15;
    (1.0..=150.0).contains(&celsius).then_some(celsius)
}

#[cfg(not(target_os = "linux"))]
fn read_battery_temperature_c() -> Option<f64> {
    use starship_battery::units::thermodynamic_temperature::degree_celsius;
    use starship_battery::Manager;

    let manager = Manager::new().ok()?;
    let batteries = manager.batteries().ok()?;
    for battery in batteries.flatten() {
        if let Some(temp) = battery.temperature() {
            let celsius = f64::from(temp.get::<degree_celsius>());
            if valid_celsius(celsius) && celsius > 0.0 {
                return Some(celsius);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
mod windows_thermal {
    use std::collections::HashMap;
    use wmi::{Variant, WMIConnection};

    use super::{kelvin_to_celsius, tenths_kelvin_to_celsius};

    fn get_ci<'a>(row: &'a HashMap<String, Variant>, key: &str) -> Option<&'a Variant> {
        row.get(key).or_else(|| {
            row.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v)
        })
    }

    fn variant_to_f64(value: &Variant) -> Option<f64> {
        match value {
            Variant::UI1(v) => Some(f64::from(*v)),
            Variant::UI2(v) => Some(f64::from(*v)),
            Variant::UI4(v) => Some(f64::from(*v)),
            Variant::UI8(v) => Some(*v as f64),
            Variant::I1(v) => Some(f64::from(*v)),
            Variant::I2(v) => Some(f64::from(*v)),
            Variant::I4(v) => Some(f64::from(*v)),
            Variant::I8(v) => Some(*v as f64),
            Variant::R4(v) => Some(f64::from(*v)),
            Variant::R8(v) => Some(*v),
            Variant::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    fn variant_to_label(value: Option<&Variant>, fallback: &str) -> String {
        match value {
            Some(Variant::String(s)) if !s.trim().is_empty() => s.trim().to_owned(),
            _ => fallback.to_owned(),
        }
    }

    /// Reads Windows ACPI thermal zones inside an isolated worker thread so
    /// COM MTA initialization never collides with WebView2's STA main thread.
    pub fn read_wmi_thermal() -> Option<(String, f64, u32)> {
        std::thread::spawn(read_wmi_thermal_inner)
            .join()
            .ok()
            .flatten()
    }

    fn read_wmi_thermal_inner() -> Option<(String, f64, u32)> {
        if let Some(found) = query_perf_thermal_zones() {
            return Some(found);
        }
        query_acpi_thermal_zones()
    }

    fn query_perf_thermal_zones() -> Option<(String, f64, u32)> {
        let con = WMIConnection::new().ok()?;
        let rows: Vec<HashMap<String, Variant>> = con
            .raw_query(
                "SELECT Name, HighPrecisionTemperature, Temperature FROM Win32_PerfFormattedData_Counters_ThermalZoneInformation",
            )
            .ok()?;

        let mut hottest: Option<(String, f64)> = None;
        let mut count: u32 = 0;

        for row in rows {
            let celsius = get_ci(&row, "HighPrecisionTemperature")
                .and_then(variant_to_f64)
                .and_then(tenths_kelvin_to_celsius)
                .or_else(|| {
                    get_ci(&row, "Temperature")
                        .and_then(variant_to_f64)
                        .and_then(kelvin_to_celsius)
                });
            let Some(celsius) = celsius else {
                continue;
            };
            count = count.saturating_add(1);
            let label = variant_to_label(get_ci(&row, "Name"), "Thermal Zone");
            if hottest
                .as_ref()
                .is_none_or(|(_, current)| celsius > *current)
            {
                hottest = Some((label, celsius));
            }
        }

        hottest.map(|(label, celsius)| (label, celsius, count))
    }

    fn query_acpi_thermal_zones() -> Option<(String, f64, u32)> {
        let con = WMIConnection::with_namespace_path("ROOT\\WMI").ok()?;
        let rows: Vec<HashMap<String, Variant>> = con
            .raw_query("SELECT InstanceName, CurrentTemperature FROM MSAcpi_ThermalZoneTemperature")
            .ok()?;

        let mut hottest: Option<(String, f64)> = None;
        let mut count: u32 = 0;

        for row in rows {
            let Some(celsius) = get_ci(&row, "CurrentTemperature")
                .and_then(variant_to_f64)
                .and_then(tenths_kelvin_to_celsius)
            else {
                continue;
            };
            count = count.saturating_add(1);
            let label = variant_to_label(get_ci(&row, "InstanceName"), "ACPI Thermal");
            if hottest
                .as_ref()
                .is_none_or(|(_, current)| celsius > *current)
            {
                hottest = Some((label, celsius));
            }
        }

        hottest.map(|(label, celsius)| (label, celsius, count))
    }
}

fn is_virtual_volume(mount: &str, file_system: Option<&str>, removable: bool) -> bool {
    if file_system.is_some_and(|fs| {
        matches!(
            fs,
            "tmpfs"
                | "devtmpfs"
                | "devfs"
                | "proc"
                | "sysfs"
                | "squashfs"
                | "overlay"
                | "autofs"
                | "cgroup"
                | "cgroup2"
                | "ramfs"
                | "pstore"
                | "efivarfs"
                | "debugfs"
                | "tracefs"
                | "securityfs"
                | "configfs"
                | "fusectl"
                | "mqueue"
                | "hugetlbfs"
                | "binfmt_misc"
                | "nsfs"
        )
    }) {
        return true;
    }
    if !removable
        && (mount.starts_with("/snap/")
            || mount.starts_with("/proc")
            || mount.starts_with("/sys")
            || mount.starts_with("/dev")
            || mount.starts_with("/run"))
    {
        return true;
    }
    false
}

#[cfg(target_os = "linux")]
fn interface_link_state(name: &str) -> SensorValue<bool> {
    // Interface names come from the OS; reject anything path-like.
    if name.is_empty()
        || !name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.:@".contains(character))
    {
        return SensorValue::Unavailable(UnavailabilityReason::Unknown);
    }
    let path = format!("/sys/class/net/{name}/operstate");
    match std::fs::read_to_string(path) {
        Ok(text) => match text.trim() {
            "up" => SensorValue::Available(true),
            "down" | "lowerlayerdown" | "notpresent" | "dormant" | "testing" => {
                SensorValue::Available(false)
            }
            _ => SensorValue::Unavailable(UnavailabilityReason::Unknown),
        },
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            SensorValue::Unavailable(UnavailabilityReason::PermissionDenied)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        }
        Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
    }
}

#[cfg(not(target_os = "linux"))]
fn interface_link_state(_name: &str) -> SensorValue<bool> {
    SensorValue::Unavailable(UnavailabilityReason::NotImplementedOnOs)
}

fn capability_for<T>(id: CapabilityId, value: &SensorValue<T>) -> Capability {
    match value {
        SensorValue::Available(_) => Capability::available(id),
        SensorValue::Unavailable(reason) => Capability::unavailable(id, *reason),
    }
}

impl SystemProvider for SysinfoProbe {
    fn probe_capabilities(&self) -> Vec<Capability> {
        let cpu = self.read_cpu();
        let memory = self.read_memory();
        let storage = self.read_storage();
        let system = self.read_system_info();
        let mut capabilities = vec![
            capability_for(CapabilityId::CpuUsage, &cpu.usage_pct),
            capability_for(CapabilityId::CpuFrequency, &cpu.frequency_mhz),
            capability_for(CapabilityId::Memory, &memory.total_bytes),
            capability_for(CapabilityId::Swap, &memory.swap_total_bytes),
            capability_for(CapabilityId::Storage, &storage.total_bytes),
            capability_for(CapabilityId::Uptime, &system.uptime_seconds),
        ];
        capabilities.push(Capability::available(CapabilityId::Network));
        capabilities.push(Capability::available(CapabilityId::Processes));
        #[cfg(not(target_os = "linux"))]
        {
            let battery = self.read_battery();
            let thermal = self.read_thermal();
            capabilities.push(capability_for(CapabilityId::Battery, &battery.percent));
            capabilities.push(capability_for(
                CapabilityId::BatteryHealth,
                &battery.health_pct,
            ));
            capabilities.push(capability_for(CapabilityId::Thermal, &thermal.hottest_c));
            capabilities.push(capability_for(CapabilityId::Fan, &thermal.fan_rpm));
            capabilities.push(Capability::unavailable(
                CapabilityId::Gpu,
                UnavailabilityReason::NotImplementedOnOs,
            ));
        }
        capabilities
    }

    fn cpu(&self) -> CpuReading {
        self.read_cpu()
    }

    fn memory(&self) -> MemoryReading {
        self.read_memory()
    }

    fn network(&self) -> NetworkReading {
        self.read_network()
    }

    fn storage(&self) -> StorageReading {
        self.read_storage()
    }

    fn battery(&self) -> BatteryReading {
        self.read_battery()
    }

    fn thermal(&self) -> ThermalReading {
        self.read_thermal()
    }

    fn gpu(&self) -> GpuReading {
        GpuReading::all_unavailable(UnavailabilityReason::NotImplementedOnOs)
    }

    fn processes(&self, limit: usize) -> SensorValue<Vec<ProcessInfo>> {
        self.read_processes(limit)
    }

    fn system_info(&self) -> SystemInfo {
        self.read_system_info()
    }
}

/// Expose `sysinfo`-independent parsing helpers to tests.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_and_pseudo_volumes_are_filtered() {
        assert!(is_virtual_volume("/proc", Some("proc"), false));
        assert!(is_virtual_volume("/run/user/1000", Some("tmpfs"), false));
        assert!(is_virtual_volume("/snap/core/1", Some("squashfs"), false));
        assert!(is_virtual_volume("/snap/core/1", None, false));
        assert!(is_virtual_volume("/", Some("overlay"), false));
        assert!(!is_virtual_volume("/", Some("ext4"), false));
        assert!(!is_virtual_volume("/media/usb", Some("vfat"), true));
        assert!(!is_virtual_volume("/home", Some("btrfs"), false));
    }

    #[test]
    fn sysinfo_probe_reports_real_or_explicitly_unavailable_values() {
        let probe = SysinfoProbe::new();
        let cpu = probe.cpu();
        match cpu.usage_pct {
            SensorValue::Available(value) => assert!((0.0..=100.0).contains(&value)),
            SensorValue::Unavailable(reason) => assert!(!reason.code().is_empty()),
        }
        let memory = probe.memory();
        if let (SensorValue::Available(used), SensorValue::Available(total)) =
            (&memory.used_bytes, &memory.total_bytes)
        {
            assert!(*total > 0);
            assert!(*used <= *total);
        }
        let processes = probe.processes(3);
        assert!(matches!(processes, SensorValue::Available(_)));
    }

    #[test]
    fn kelvin_thermal_conversions_filter_placeholders_and_convert_accurately() {
        assert_eq!(tenths_kelvin_to_celsius(0.0), None);
        assert_eq!(tenths_kelvin_to_celsius(2732.0), None);
        let temp = tenths_kelvin_to_celsius(3252.0).unwrap();
        assert!((temp - 52.05).abs() < 0.01);

        assert_eq!(kelvin_to_celsius(0.0), None);
        assert_eq!(kelvin_to_celsius(273.0), None);
        let k_temp = kelvin_to_celsius(321.0).unwrap();
        assert!((k_temp - 47.85).abs() < 0.01);
    }
}
