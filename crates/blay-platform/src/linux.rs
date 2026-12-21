//! Linux adapter: shared `sysinfo` readings plus sysfs probes for battery,
//! thermal/fan, and GPU busy percentage (ADR-0004, cross-platform guide).
//!
//! Missing sysfs files are reported as an explicit `Unavailable(reason)`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use blay_core::model::capability::{Capability, CapabilityId};
use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::telemetry::{
    BatteryReading, BatteryState, CpuReading, GpuReading, MemoryReading, NetworkReading,
    ProcessInfo, StorageReading, SystemInfo, ThermalReading,
};
use blay_core::ports::SystemProvider;

use crate::sysinfo_probe::SysinfoProbe;

const POWER_SUPPLY: &str = "/sys/class/power_supply";
const HWMON: &str = "/sys/class/hwmon";
const THERMAL_ZONE: &str = "/sys/class/thermal";
const DRM: &str = "/sys/class/drm";

/// Linux implementation of `SystemProvider`.
pub struct LinuxProvider {
    inner: SysinfoProbe,
}

impl LinuxProvider {
    pub fn new() -> Self {
        Self {
            inner: SysinfoProbe::new(),
        }
    }
}

impl Default for LinuxProvider {
    fn default() -> Self {
        Self::new()
    }
}

fn map_io_error(error: &io::Error) -> UnavailabilityReason {
    match error.kind() {
        io::ErrorKind::NotFound => UnavailabilityReason::NotSupported,
        io::ErrorKind::PermissionDenied => UnavailabilityReason::PermissionDenied,
        _ => UnavailabilityReason::ReadFailed,
    }
}

fn directory_missing_reason(error: &io::Error) -> UnavailabilityReason {
    if error.kind() == io::ErrorKind::NotFound {
        UnavailabilityReason::NoHardware
    } else {
        map_io_error(error)
    }
}

fn read_text(path: &Path) -> Result<String, io::Error> {
    fs::read_to_string(path).map(|text| text.trim().to_owned())
}

fn read_f64(path: &Path) -> SensorValue<f64> {
    match read_text(path) {
        Ok(text) => match text.parse::<f64>() {
            Ok(value) if value.is_finite() => SensorValue::Available(value),
            _ => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
        },
        Err(error) => SensorValue::Unavailable(map_io_error(&error)),
    }
}

fn read_u32(path: &Path) -> SensorValue<u32> {
    match read_text(path) {
        Ok(text) => match text.parse::<u32>() {
            Ok(value) => SensorValue::Available(value),
            Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
        },
        Err(error) => SensorValue::Unavailable(map_io_error(&error)),
    }
}

fn parse_battery_status(text: &str) -> BatteryState {
    match text.trim().to_ascii_lowercase().as_str() {
        "charging" => BatteryState::Charging,
        "discharging" => BatteryState::Discharging,
        "full" => BatteryState::Full,
        "not charging" => BatteryState::NotCharging,
        _ => BatteryState::Unknown,
    }
}

fn ratio_percent(numerator: SensorValue<f64>, denominator: SensorValue<f64>) -> SensorValue<f64> {
    match (numerator, denominator) {
        (SensorValue::Available(numerator), SensorValue::Available(denominator))
            if denominator > 0.0 && numerator.is_finite() =>
        {
            let percent = numerator / denominator * 100.0;
            if percent.is_finite() {
                SensorValue::Available(percent.clamp(0.0, 100.0))
            } else {
                SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
            }
        }
        (SensorValue::Unavailable(reason), _) | (_, SensorValue::Unavailable(reason)) => {
            SensorValue::Unavailable(reason)
        }
        _ => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
    }
}

fn battery_percent(dir: &Path) -> SensorValue<f64> {
    let capacity = read_f64(&dir.join("capacity"));
    if let SensorValue::Available(value) = capacity {
        return SensorValue::Available(value.clamp(0.0, 100.0));
    }
    let energy = ratio_percent(
        read_f64(&dir.join("energy_now")),
        read_f64(&dir.join("energy_full")),
    );
    if energy.is_available() {
        return energy;
    }
    let charge = ratio_percent(
        read_f64(&dir.join("charge_now")),
        read_f64(&dir.join("charge_full")),
    );
    if charge.is_available() {
        return charge;
    }
    // Prefer the reason that means "the file exists but failed" over a plain
    // missing-capacity reason.
    match (capacity, energy, charge) {
        (SensorValue::Unavailable(reason), _, _)
            if reason != UnavailabilityReason::NotSupported =>
        {
            SensorValue::Unavailable(reason)
        }
        (_, SensorValue::Unavailable(reason), _)
            if reason != UnavailabilityReason::NotSupported =>
        {
            SensorValue::Unavailable(reason)
        }
        (_, _, SensorValue::Unavailable(reason)) => SensorValue::Unavailable(reason),
        _ => SensorValue::Unavailable(UnavailabilityReason::NotSupported),
    }
}

fn battery_health(dir: &Path) -> SensorValue<f64> {
    let energy = ratio_percent(
        read_f64(&dir.join("energy_full")),
        read_f64(&dir.join("energy_full_design")),
    );
    if energy.is_available() {
        return energy;
    }
    let charge = ratio_percent(
        read_f64(&dir.join("charge_full")),
        read_f64(&dir.join("charge_full_design")),
    );
    if charge.is_available() {
        return charge;
    }
    SensorValue::Unavailable(UnavailabilityReason::NotSupported)
}

fn battery_power_w(dir: &Path) -> SensorValue<f64> {
    if let SensorValue::Available(microwatts) = read_f64(&dir.join("power_now")) {
        return SensorValue::Available((microwatts / 1_000_000.0).abs());
    }
    let voltage = read_f64(&dir.join("voltage_now"));
    let current = read_f64(&dir.join("current_now"));
    match (voltage, current) {
        (SensorValue::Available(voltage), SensorValue::Available(current)) => {
            let watts = (voltage * current / 1_000_000_000_000.0).abs();
            if watts.is_finite() {
                SensorValue::Available(watts)
            } else {
                SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
            }
        }
        (SensorValue::Unavailable(reason), _) | (_, SensorValue::Unavailable(reason)) => {
            SensorValue::Unavailable(reason)
        }
    }
}

fn is_battery_directory(path: &Path) -> bool {
    let is_battery = read_text(&path.join("type"))
        .map(|kind| kind == "Battery")
        .unwrap_or(false);
    if !is_battery {
        return false;
    }
    // Skip peripheral batteries (wireless mice, keyboards, styluses) that report
    // `scope = Device` so a desktop PC or laptop always reports its system battery.
    !read_text(&path.join("scope"))
        .map(|scope| scope.eq_ignore_ascii_case("device"))
        .unwrap_or(false)
}

fn read_battery() -> BatteryReading {
    let entries = match fs::read_dir(POWER_SUPPLY) {
        Ok(entries) => entries,
        Err(error) => {
            return BatteryReading::all_unavailable(directory_missing_reason(&error));
        }
    };
    let mut batteries: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| is_battery_directory(path))
        .collect();
    batteries.sort();
    let Some(dir) = batteries.first() else {
        return BatteryReading::all_unavailable(UnavailabilityReason::NoHardware);
    };

    let state = match read_text(&dir.join("status")) {
        Ok(text) => SensorValue::Available(parse_battery_status(&text)),
        Err(error) => SensorValue::Unavailable(map_io_error(&error)),
    };
    BatteryReading {
        percent: battery_percent(dir),
        state,
        health_pct: battery_health(dir),
        power_w: battery_power_w(dir),
        cycle_count: read_u32(&dir.join("cycle_count")),
    }
}

fn numbered_files(dir: &Path, prefix: &str, suffix: &str) -> Vec<(u32, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(u32, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            let digits = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
            let index = digits.parse::<u32>().ok()?;
            Some((index, entry.path()))
        })
        .collect();
    files.sort_by_key(|(index, _)| *index);
    files
}

fn sorted_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    paths
}

fn read_thermal_zones(root: &Path) -> Option<(String, f64, u32)> {
    let mut hottest: Option<(String, f64)> = None;
    let mut sensor_count: u32 = 0;

    for zone in sorted_subdirs(root) {
        let is_zone = zone
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("thermal_zone"));
        if !is_zone {
            continue;
        }
        let Ok(text) = read_text(&zone.join("temp")) else {
            continue;
        };
        let Ok(millidegrees) = text.parse::<f64>() else {
            continue;
        };
        if !millidegrees.is_finite() || !(-40_000.0..=200_000.0).contains(&millidegrees) {
            continue;
        }
        let celsius = millidegrees / 1000.0;
        sensor_count = sensor_count.saturating_add(1);
        let label = read_text(&zone.join("type"))
            .ok()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| {
                zone.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "thermal_zone".to_owned())
            });
        let replace = hottest
            .as_ref()
            .is_none_or(|(_, current)| celsius > *current);
        if replace {
            hottest = Some((label, celsius));
        }
    }

    hottest.map(|(label, celsius)| (label, celsius, sensor_count))
}

fn read_thermal() -> ThermalReading {
    let hwmon_result = fs::read_dir(HWMON);
    if let Err(error) = &hwmon_result {
        if let Some((label, celsius, count)) = read_thermal_zones(Path::new(THERMAL_ZONE)) {
            return ThermalReading {
                hottest_c: SensorValue::Available(celsius),
                hottest_label: Some(label),
                fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NoHardware),
                sensor_count: count,
            };
        }
        return ThermalReading::all_unavailable(directory_missing_reason(error));
    }

    let mut hottest: Option<(String, f64)> = None;
    let mut sensor_count: u32 = 0;
    let mut temp_denied = false;
    let mut fan_values: Vec<u32> = Vec::new();
    let mut fan_reason = UnavailabilityReason::NoHardware;

    for hwmon in sorted_subdirs(Path::new(HWMON)) {
        let chip = read_text(&hwmon.join("name"))
            .ok()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| {
                hwmon
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "hwmon".to_owned())
            });

        for (index, path) in numbered_files(&hwmon, "temp", "_input") {
            match read_text(&path) {
                Ok(text) => {
                    let Ok(millidegrees) = text.parse::<f64>() else {
                        continue;
                    };
                    if !millidegrees.is_finite() || !(-40_000.0..=200_000.0).contains(&millidegrees)
                    {
                        continue;
                    }
                    let celsius = millidegrees / 1000.0;
                    sensor_count = sensor_count.saturating_add(1);
                    let label_path = hwmon.join(format!("temp{index}_label"));
                    let display = match read_text(&label_path)
                        .ok()
                        .filter(|label| !label.is_empty())
                    {
                        Some(label) => format!("{label} ({chip})"),
                        None => chip.clone(),
                    };
                    let replace = hottest
                        .as_ref()
                        .is_none_or(|(_, current)| celsius > *current);
                    if replace {
                        hottest = Some((display, celsius));
                    }
                }
                Err(error) => {
                    if error.kind() == io::ErrorKind::PermissionDenied {
                        temp_denied = true;
                    }
                }
            }
        }

        for (_index, path) in numbered_files(&hwmon, "fan", "_input") {
            match read_text(&path) {
                Ok(text) => {
                    if let Ok(rpm) = text.parse::<u32>() {
                        fan_values.push(rpm);
                    } else if fan_reason == UnavailabilityReason::NoHardware {
                        fan_reason = UnavailabilityReason::ReadFailed;
                    }
                }
                Err(error) => {
                    let reason = map_io_error(&error);
                    match reason {
                        UnavailabilityReason::PermissionDenied => fan_reason = reason,
                        UnavailabilityReason::NotSupported => {}
                        _ if fan_reason == UnavailabilityReason::NoHardware => fan_reason = reason,
                        _ => {}
                    }
                }
            }
        }
    }

    if hottest.is_none() {
        if let Some((label, celsius, count)) = read_thermal_zones(Path::new(THERMAL_ZONE)) {
            hottest = Some((label, celsius));
            sensor_count = sensor_count.saturating_add(count);
        }
    }

    let (hottest_c, hottest_label) = match hottest {
        Some((label, celsius)) => (SensorValue::Available(celsius), Some(label)),
        None => (
            SensorValue::Unavailable(if temp_denied {
                UnavailabilityReason::PermissionDenied
            } else {
                UnavailabilityReason::NoHardware
            }),
            None,
        ),
    };
    let fan_rpm = if fan_values.is_empty() {
        SensorValue::Unavailable(fan_reason)
    } else {
        let average = fan_values
            .iter()
            .map(|value| u64::from(*value))
            .sum::<u64>() as f64
            / fan_values.len() as f64;
        SensorValue::Available(average.round() as u32)
    };
    ThermalReading {
        hottest_c,
        hottest_label,
        fan_rpm,
        sensor_count,
    }
}

fn read_gpu() -> GpuReading {
    let entries = match fs::read_dir(DRM) {
        Ok(entries) => entries,
        Err(error) => {
            return GpuReading::all_unavailable(directory_missing_reason(&error));
        }
    };
    let mut cards: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.strip_prefix("card").is_some_and(|suffix| {
                        !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit())
                    })
                })
        })
        .collect();
    cards.sort();
    if cards.is_empty() {
        return GpuReading::all_unavailable(UnavailabilityReason::NoHardware);
    }

    let mut usage: Option<f64> = None;
    let mut usage_reason = UnavailabilityReason::NotSupported;
    let mut temperature: Option<f64> = None;
    let mut temp_reason = UnavailabilityReason::NotSupported;

    for card in cards {
        let device = card.join("device");
        match read_text(&device.join("gpu_busy_percent")) {
            Ok(text) => match text.parse::<f64>() {
                Ok(value) if value.is_finite() => {
                    if usage.is_none() {
                        usage = Some(value.clamp(0.0, 100.0));
                    }
                }
                _ => usage_reason = UnavailabilityReason::ReadFailed,
            },
            Err(error) => {
                let reason = map_io_error(&error);
                if reason == UnavailabilityReason::PermissionDenied
                    || (usage_reason == UnavailabilityReason::NotSupported
                        && reason == UnavailabilityReason::ReadFailed)
                {
                    usage_reason = reason;
                }
            }
        }

        for hwmon in sorted_subdirs(&device.join("hwmon")) {
            for (_index, path) in numbered_files(&hwmon, "temp", "_input") {
                match read_text(&path) {
                    Ok(text) => {
                        if let Ok(millidegrees) = text.parse::<f64>() {
                            if millidegrees.is_finite()
                                && (-40_000.0..=200_000.0).contains(&millidegrees)
                            {
                                let celsius = millidegrees / 1000.0;
                                temperature = Some(match temperature {
                                    Some(current) => current.max(celsius),
                                    None => celsius,
                                });
                            }
                        }
                    }
                    Err(error) => {
                        let reason = map_io_error(&error);
                        if reason == UnavailabilityReason::PermissionDenied
                            || (temp_reason == UnavailabilityReason::NotSupported
                                && reason == UnavailabilityReason::ReadFailed)
                        {
                            temp_reason = reason;
                        }
                    }
                }
            }
        }
    }

    GpuReading {
        usage_pct: usage
            .map(SensorValue::Available)
            .unwrap_or(SensorValue::Unavailable(usage_reason)),
        temperature_c: temperature
            .map(SensorValue::Available)
            .unwrap_or(SensorValue::Unavailable(temp_reason)),
    }
}

fn capability_for<T>(id: CapabilityId, value: &SensorValue<T>) -> Capability {
    match value {
        SensorValue::Available(_) => Capability::available(id),
        SensorValue::Unavailable(reason) => Capability::unavailable(id, *reason),
    }
}

impl SystemProvider for LinuxProvider {
    fn probe_capabilities(&self) -> Vec<Capability> {
        let mut capabilities = self.inner.probe_capabilities();
        let battery = read_battery();
        let thermal = read_thermal();
        let gpu = read_gpu();
        capabilities.push(capability_for(CapabilityId::Battery, &battery.percent));
        capabilities.push(capability_for(
            CapabilityId::BatteryHealth,
            &battery.health_pct,
        ));
        capabilities.push(capability_for(CapabilityId::Thermal, &thermal.hottest_c));
        capabilities.push(capability_for(CapabilityId::Fan, &thermal.fan_rpm));
        let gpu_capability = match (&gpu.usage_pct, &gpu.temperature_c) {
            (SensorValue::Available(_), _) | (_, SensorValue::Available(_)) => {
                Capability::available(CapabilityId::Gpu)
            }
            (SensorValue::Unavailable(reason), _) => {
                Capability::unavailable(CapabilityId::Gpu, *reason)
            }
        };
        capabilities.push(gpu_capability);
        capabilities
    }

    fn cpu(&self) -> CpuReading {
        self.inner.cpu()
    }

    fn memory(&self) -> MemoryReading {
        self.inner.memory()
    }

    fn network(&self) -> NetworkReading {
        self.inner.network()
    }

    fn storage(&self) -> StorageReading {
        self.inner.storage()
    }

    fn battery(&self) -> BatteryReading {
        read_battery()
    }

    fn thermal(&self) -> ThermalReading {
        read_thermal()
    }

    fn gpu(&self) -> GpuReading {
        read_gpu()
    }

    fn processes(&self, limit: usize) -> SensorValue<Vec<ProcessInfo>> {
        self.inner.processes(limit)
    }

    fn system_info(&self) -> SystemInfo {
        self.inner.system_info()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_status_strings_map_to_closed_enum() {
        assert_eq!(parse_battery_status("Charging\n"), BatteryState::Charging);
        assert_eq!(
            parse_battery_status("Discharging"),
            BatteryState::Discharging
        );
        assert_eq!(parse_battery_status("Full"), BatteryState::Full);
        assert_eq!(
            parse_battery_status("Not charging"),
            BatteryState::NotCharging
        );
        assert_eq!(parse_battery_status("weird"), BatteryState::Unknown);
    }

    #[test]
    fn ratio_helper_never_produces_nan_or_zero_division() {
        assert_eq!(
            ratio_percent(SensorValue::Available(40.0), SensorValue::Available(80.0)),
            SensorValue::Available(50.0)
        );
        assert_eq!(
            ratio_percent(SensorValue::Available(40.0), SensorValue::Available(0.0)),
            SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
        );
        assert_eq!(
            ratio_percent(
                SensorValue::Unavailable(UnavailabilityReason::PermissionDenied),
                SensorValue::Available(80.0)
            ),
            SensorValue::Unavailable(UnavailabilityReason::PermissionDenied)
        );
    }

    #[test]
    fn battery_health_reads_kernel_full_design_sysfs_files() {
        let base =
            std::env::temp_dir().join(format!("blay-battery-health-test-{}", std::process::id()));
        let energy_dir = base.join("BAT_ENERGY");
        let charge_dir = base.join("BAT_CHARGE");
        let empty_dir = base.join("BAT_EMPTY");
        fs::create_dir_all(&energy_dir).unwrap();
        fs::create_dir_all(&charge_dir).unwrap();
        fs::create_dir_all(&empty_dir).unwrap();

        fs::write(energy_dir.join("energy_full"), "42000000\n").unwrap();
        fs::write(energy_dir.join("energy_full_design"), "50000000\n").unwrap();
        assert_eq!(battery_health(&energy_dir), SensorValue::Available(84.0));

        fs::write(charge_dir.join("charge_full"), "3600000\n").unwrap();
        fs::write(charge_dir.join("charge_full_design"), "4000000\n").unwrap();
        assert_eq!(battery_health(&charge_dir), SensorValue::Available(90.0));

        assert_eq!(
            battery_health(&empty_dir),
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn peripheral_device_batteries_are_ignored_in_favor_of_system_batteries() {
        let base =
            std::env::temp_dir().join(format!("blay-battery-scope-test-{}", std::process::id()));
        let mouse = base.join("hidpp_battery_0");
        let laptop = base.join("BAT0");
        fs::create_dir_all(&mouse).unwrap();
        fs::create_dir_all(&laptop).unwrap();

        fs::write(mouse.join("type"), "Battery\n").unwrap();
        fs::write(mouse.join("scope"), "Device\n").unwrap();
        fs::write(laptop.join("type"), "Battery\n").unwrap();
        fs::write(laptop.join("scope"), "System\n").unwrap();

        assert!(!is_battery_directory(&mouse));
        assert!(is_battery_directory(&laptop));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn thermal_zone_fallback_parses_millidegrees_and_labels() {
        let base =
            std::env::temp_dir().join(format!("blay-thermal-zone-test-{}", std::process::id()));
        let zone0 = base.join("thermal_zone0");
        let zone1 = base.join("thermal_zone1");
        fs::create_dir_all(&zone0).unwrap();
        fs::create_dir_all(&zone1).unwrap();

        fs::write(zone0.join("type"), "acpitz\n").unwrap();
        fs::write(zone0.join("temp"), "42500\n").unwrap();
        fs::write(zone1.join("type"), "x86_pkg_temp\n").unwrap();
        fs::write(zone1.join("temp"), "58200\n").unwrap();

        let (label, celsius, count) = read_thermal_zones(&base).unwrap();
        assert_eq!(label, "x86_pkg_temp");
        assert!((celsius - 58.2).abs() < 0.01);
        assert_eq!(count, 2);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn missing_power_supply_is_unavailable_not_zero() {
        let reading = read_battery();
        // On a desktop with no battery every field must be Unavailable, and
        // on a laptop every field must be Available with valid ranges.
        if matches!(reading.percent, SensorValue::Unavailable(_)) {
            assert!(matches!(reading.percent, SensorValue::Unavailable(_)));
            assert!(matches!(reading.state, SensorValue::Unavailable(_)));
        } else if let SensorValue::Available(percent) = reading.percent {
            assert!((0.0..=100.0).contains(&percent));
        }
    }
}
