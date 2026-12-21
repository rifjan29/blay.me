//! Pure polling plan derived from user intervals and window visibility
//! (ADR-0005). This module has no timers and no OS access so it can be tested
//! deterministically.

use std::time::Duration;

use blay_core::model::settings::PollingConfig;

/// Background cadence floors applied when no window is visible.
pub const BACKGROUND_CPU_RAM: Duration = Duration::from_secs(30);
pub const BACKGROUND_BATTERY: Duration = Duration::from_secs(60);
pub const BACKGROUND_STORAGE: Duration = Duration::from_secs(300);
pub const BACKGROUND_SYSTEM: Duration = Duration::from_secs(300);

/// Lightweight cadence floors while minimized to the native system bar / tray
/// so CPU % and temperature stay live with near-zero background overhead.
pub const TRAY_BAR_CPU_RAM: Duration = Duration::from_secs(5);
pub const TRAY_BAR_THERMAL: Duration = Duration::from_secs(10);

/// Independent polling groups. Each group has one task in the scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SensorGroup {
    CpuRam,
    Network,
    Thermal,
    Gpu,
    Battery,
    Storage,
    System,
    Processes,
}

impl SensorGroup {
    pub const ALL: [Self; 8] = [
        Self::CpuRam,
        Self::Network,
        Self::Thermal,
        Self::Gpu,
        Self::Battery,
        Self::Storage,
        Self::System,
        Self::Processes,
    ];

    /// Stable key used in snapshot metadata and sample counts.
    pub const fn key(self) -> &'static str {
        match self {
            Self::CpuRam => "cpu_ram",
            Self::Network => "network",
            Self::Thermal => "thermal",
            Self::Gpu => "gpu",
            Self::Battery => "battery",
            Self::Storage => "storage",
            Self::System => "system",
            Self::Processes => "processes",
        }
    }
}

/// Which desktop windows are currently visible. The frontend never triggers
/// polling; the shell updates this from the single Rust window manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MonitorVisibility {
    /// True when the widget, dashboard, or relax window is visible.
    pub any_visible: bool,
    /// True only while the dashboard window is visible.
    pub dashboard_visible: bool,
    /// True when no window is visible but a live system-bar / tray indicator
    /// displays CPU and temperature summaries.
    pub tray_bar_active: bool,
}

impl MonitorVisibility {
    pub const fn background() -> Self {
        Self {
            any_visible: false,
            dashboard_visible: false,
            tray_bar_active: false,
        }
    }

    pub const fn tray_bar() -> Self {
        Self {
            any_visible: false,
            dashboard_visible: false,
            tray_bar_active: true,
        }
    }

    pub const fn widget_visible() -> Self {
        Self {
            any_visible: true,
            dashboard_visible: false,
            tray_bar_active: false,
        }
    }

    pub const fn dashboard_visible() -> Self {
        Self {
            any_visible: true,
            dashboard_visible: true,
            tray_bar_active: false,
        }
    }

    pub const fn is_background(self) -> bool {
        !self.any_visible
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupSchedule {
    pub group: SensorGroup,
    pub interval: Duration,
}

/// Computes the poll schedule for the current config and visibility.
///
/// In the foreground every group polls at the user-configured interval;
/// `processes` only runs while the dashboard is visible. In the background
/// only `cpu_ram`, `battery`, `storage`, and `system` run, at the larger of
/// the user interval and the background floor so user slowdowns are honored.
pub fn plan_for(config: &PollingConfig, visibility: MonitorVisibility) -> Vec<GroupSchedule> {
    let mut plan = Vec::with_capacity(SensorGroup::ALL.len());
    let background = visibility.is_background();
    for group in SensorGroup::ALL {
        let interval = if background && visibility.tray_bar_active {
            match group {
                SensorGroup::CpuRam => config.cpu_ram.max(TRAY_BAR_CPU_RAM),
                SensorGroup::Thermal => config.thermal.max(TRAY_BAR_THERMAL),
                SensorGroup::Battery => config.battery.max(BACKGROUND_BATTERY),
                SensorGroup::Storage => config.storage.max(BACKGROUND_STORAGE),
                SensorGroup::System => config.system.max(BACKGROUND_SYSTEM),
                SensorGroup::Network | SensorGroup::Gpu | SensorGroup::Processes => continue,
            }
        } else if background {
            match group {
                SensorGroup::CpuRam => config.cpu_ram.max(BACKGROUND_CPU_RAM),
                SensorGroup::Battery => config.battery.max(BACKGROUND_BATTERY),
                SensorGroup::Storage => config.storage.max(BACKGROUND_STORAGE),
                SensorGroup::System => config.system.max(BACKGROUND_SYSTEM),
                SensorGroup::Network
                | SensorGroup::Thermal
                | SensorGroup::Gpu
                | SensorGroup::Processes => continue,
            }
        } else {
            match group {
                SensorGroup::Processes if !visibility.dashboard_visible => continue,
                SensorGroup::CpuRam => config.cpu_ram,
                SensorGroup::Network => config.network,
                SensorGroup::Thermal => config.thermal,
                SensorGroup::Gpu => config.gpu,
                SensorGroup::Battery => config.battery,
                SensorGroup::Storage => config.storage,
                SensorGroup::System => config.system,
                SensorGroup::Processes => config.processes,
            }
        };
        if interval.is_zero() {
            continue;
        }
        plan.push(GroupSchedule { group, interval });
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interval_for(plan: &[GroupSchedule], group: SensorGroup) -> Option<Duration> {
        plan.iter()
            .find(|entry| entry.group == group)
            .map(|entry| entry.interval)
    }

    #[test]
    fn defaults_match_adr_0005_foreground_cadence() {
        let plan = plan_for(
            &PollingConfig::default(),
            MonitorVisibility::dashboard_visible(),
        );
        assert_eq!(plan.len(), SensorGroup::ALL.len());
        assert_eq!(
            interval_for(&plan, SensorGroup::CpuRam),
            Some(Duration::from_secs(2))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Network),
            Some(Duration::from_secs(3))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Thermal),
            Some(Duration::from_secs(5))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Gpu),
            Some(Duration::from_secs(5))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Battery),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Storage),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::System),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Processes),
            Some(Duration::from_secs(5))
        );
    }

    #[test]
    fn widget_only_foreground_skips_processes_but_keeps_other_groups() {
        let plan = plan_for(
            &PollingConfig::default(),
            MonitorVisibility::widget_visible(),
        );
        assert_eq!(plan.len(), SensorGroup::ALL.len() - 1);
        assert_eq!(interval_for(&plan, SensorGroup::Processes), None);
        assert_eq!(
            interval_for(&plan, SensorGroup::CpuRam),
            Some(Duration::from_secs(2))
        );
    }

    #[test]
    fn background_skips_interactive_groups_and_honors_slower_user_intervals() {
        let default_plan = plan_for(&PollingConfig::default(), MonitorVisibility::background());
        assert_eq!(default_plan.len(), 4);
        assert_eq!(
            interval_for(&default_plan, SensorGroup::CpuRam),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            interval_for(&default_plan, SensorGroup::Battery),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            interval_for(&default_plan, SensorGroup::Storage),
            Some(Duration::from_secs(300))
        );
        assert_eq!(
            interval_for(&default_plan, SensorGroup::System),
            Some(Duration::from_secs(300))
        );
        for skipped in [
            SensorGroup::Network,
            SensorGroup::Thermal,
            SensorGroup::Gpu,
            SensorGroup::Processes,
        ] {
            assert_eq!(interval_for(&default_plan, skipped), None);
        }

        let slow = PollingConfig {
            cpu_ram: Duration::from_secs(45),
            battery: Duration::from_secs(600),
            storage: Duration::from_secs(120),
            system: Duration::from_secs(3600),
            ..PollingConfig::default()
        };
        let slow_plan = plan_for(&slow, MonitorVisibility::background());
        assert_eq!(
            interval_for(&slow_plan, SensorGroup::CpuRam),
            Some(Duration::from_secs(45))
        );
        assert_eq!(
            interval_for(&slow_plan, SensorGroup::Battery),
            Some(Duration::from_secs(600))
        );
        assert_eq!(
            interval_for(&slow_plan, SensorGroup::Storage),
            Some(Duration::from_secs(300))
        );
        assert_eq!(
            interval_for(&slow_plan, SensorGroup::System),
            Some(Duration::from_secs(3600))
        );
    }

    #[test]
    fn tray_bar_mode_polls_cpu_ram_and_thermal_lightly_without_heavy_groups() {
        let plan = plan_for(&PollingConfig::default(), MonitorVisibility::tray_bar());
        assert_eq!(plan.len(), 5);
        assert_eq!(
            interval_for(&plan, SensorGroup::CpuRam),
            Some(Duration::from_secs(5))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Thermal),
            Some(Duration::from_secs(10))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Battery),
            Some(Duration::from_secs(60))
        );
        for skipped in [
            SensorGroup::Network,
            SensorGroup::Gpu,
            SensorGroup::Processes,
        ] {
            assert_eq!(interval_for(&plan, skipped), None);
        }
    }

    #[test]
    fn user_intervals_are_used_verbatim_in_foreground() {
        let config = PollingConfig {
            cpu_ram: Duration::from_millis(40),
            processes: Duration::from_millis(25),
            ..PollingConfig::default()
        };
        let plan = plan_for(&config, MonitorVisibility::dashboard_visible());
        assert_eq!(
            interval_for(&plan, SensorGroup::CpuRam),
            Some(Duration::from_millis(40))
        );
        assert_eq!(
            interval_for(&plan, SensorGroup::Processes),
            Some(Duration::from_millis(25))
        );
    }
}
