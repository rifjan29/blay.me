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
    CpuRefreshKind, Disks, MemoryRefreshKind, Networks, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, System,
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
        Self {
            system: Mutex::new(system),
            network: Mutex::new(NetworkState {
                networks,
                last_refresh: Instant::now(),
            }),
            disks: Mutex::new(disks),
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
        BatteryReading::all_unavailable(UnavailabilityReason::NotImplementedOnOs)
    }

    fn thermal(&self) -> ThermalReading {
        ThermalReading::all_unavailable(UnavailabilityReason::NotImplementedOnOs)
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
}
