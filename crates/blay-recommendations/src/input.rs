//! Inputs to the deterministic recommendation engine.
//!
//! Every numeric field is optional: `None` means the metric was not available
//! for this evaluation and must never be replaced with a zero or a guess.

use blay_core::model::sensor::UnavailabilityReason;
use serde::{Deserialize, Serialize};

use crate::thresholds::Thresholds;

/// Health score dimensions in stable display and weighting order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionId {
    Cpu,
    Ram,
    Thermal,
    Storage,
    Battery,
    Wellbeing,
}

impl DimensionId {
    pub const ALL: [Self; 6] = [
        Self::Cpu,
        Self::Ram,
        Self::Thermal,
        Self::Storage,
        Self::Battery,
        Self::Wellbeing,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Ram => "ram",
            Self::Thermal => "thermal",
            Self::Storage => "storage",
            Self::Battery => "battery",
            Self::Wellbeing => "wellbeing",
        }
    }

    /// Default weight (ADR-0011). The sum of all weights is 100.
    pub const fn base_weight(self) -> u8 {
        match self {
            Self::Cpu | Self::Ram | Self::Thermal => 20,
            Self::Storage | Self::Battery => 15,
            Self::Wellbeing => 10,
        }
    }

    /// Dimensions that must be available to show a numeric score.
    pub const fn is_required(self) -> bool {
        matches!(self, Self::Cpu | Self::Ram | Self::Storage)
    }
}

/// Optional top process summary. Only the process name and memory use are
/// passed; command lines and arguments are never part of the input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopProcessSummary {
    pub name: String,
    pub memory_bytes: u64,
}

/// Optional unavailability reasons per dimension for transparent N/A reasons.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DimensionReasons {
    pub cpu: Option<UnavailabilityReason>,
    pub ram: Option<UnavailabilityReason>,
    pub thermal: Option<UnavailabilityReason>,
    pub storage: Option<UnavailabilityReason>,
    pub battery: Option<UnavailabilityReason>,
    pub wellbeing: Option<UnavailabilityReason>,
}

impl DimensionReasons {
    pub const fn get(&self, dimension: DimensionId) -> Option<UnavailabilityReason> {
        match dimension {
            DimensionId::Cpu => self.cpu,
            DimensionId::Ram => self.ram,
            DimensionId::Thermal => self.thermal,
            DimensionId::Storage => self.storage,
            DimensionId::Battery => self.battery,
            DimensionId::Wellbeing => self.wellbeing,
        }
    }
}

/// Input snapshot for one evaluation. No clocks, IO, or system handles are
/// present; callers gather the data and pass it in.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EvalInput {
    /// Average CPU usage over the recent 5-minute window (percent, 0–100).
    pub cpu_avg_5m_pct: Option<f64>,
    /// Latest memory readings. Usage percent is derived from used/total.
    pub ram_used_bytes: Option<u64>,
    pub ram_total_bytes: Option<u64>,
    pub swap_used_bytes: Option<u64>,
    pub swap_total_bytes: Option<u64>,
    /// Hottest readable hardware temperature in celsius (package/GPU max).
    pub thermal_hottest_c: Option<f64>,
    /// Primary volume usage. Usage percent is derived from used/total.
    pub storage_used_bytes: Option<u64>,
    pub storage_total_bytes: Option<u64>,
    /// Battery health percentage when exposed by the hardware/firmware.
    pub battery_health_pct: Option<f64>,
    /// Battery charge level percentage.
    pub battery_level_pct: Option<f64>,
    /// `Some(true)` while charging; `None` when the charging state is unknown.
    pub battery_charging: Option<bool>,
    /// Active seconds accumulated since the last break/reset.
    pub wellbeing_active_since_break_secs: Option<u64>,
    /// Current break interval target in seconds.
    pub wellbeing_break_interval_secs: Option<u64>,
    /// Largest memory consumer, when the process list was sampled.
    pub top_process: Option<TopProcessSummary>,
    /// Explicit reasons for unavailable sources.
    pub reasons: DimensionReasons,
}

impl EvalInput {
    pub fn cpu_pct(&self) -> Option<f64> {
        self.cpu_avg_5m_pct
            .filter(|value| value.is_finite() && *value >= 0.0)
    }

    pub fn ram_pct(&self) -> Option<f64> {
        match (self.ram_used_bytes, self.ram_total_bytes) {
            (Some(used), Some(total)) if total > 0 => Some(100.0 * used as f64 / total as f64),
            _ => None,
        }
    }

    pub fn swap_pct(&self) -> Option<f64> {
        match (self.swap_used_bytes, self.swap_total_bytes) {
            (Some(used), Some(total)) if total > 0 => Some(100.0 * used as f64 / total as f64),
            _ => None,
        }
    }

    pub fn storage_pct(&self) -> Option<f64> {
        match (self.storage_used_bytes, self.storage_total_bytes) {
            (Some(used), Some(total)) if total > 0 => Some(100.0 * used as f64 / total as f64),
            _ => None,
        }
    }

    pub fn thermal_c(&self) -> Option<f64> {
        self.thermal_hottest_c.filter(|value| value.is_finite())
    }

    pub fn battery_health(&self) -> Option<f64> {
        self.battery_health_pct.filter(|value| value.is_finite())
    }

    pub fn battery_level(&self) -> Option<f64> {
        self.battery_level_pct.filter(|value| value.is_finite())
    }

    /// Active-time percentage of the break interval.
    pub fn wellbeing_pct(&self) -> Option<f64> {
        let interval = self.wellbeing_break_interval_secs?;
        if interval == 0 {
            return None;
        }
        let active = self.wellbeing_active_since_break_secs?;
        Some(100.0 * active as f64 / interval as f64)
    }

    /// Validates that thresholds are ordered and finite so the pure engine
    /// cannot produce NaN scores from misconfigured callers.
    pub fn thresholds_are_valid(thresholds: &Thresholds) -> bool {
        let upper_ok = |t: &crate::thresholds::UpperThresholds| {
            t.good_max.is_finite()
                && t.normal_max.is_finite()
                && t.warning_max.is_finite()
                && t.critical_ceiling.is_finite()
                && t.good_max <= t.normal_max
                && t.normal_max <= t.warning_max
                && t.warning_max <= t.critical_ceiling
        };
        upper_ok(&thresholds.cpu)
            && upper_ok(&thresholds.ram)
            && upper_ok(&thresholds.swap)
            && upper_ok(&thresholds.thermal)
            && upper_ok(&thresholds.storage)
            && thresholds.battery_health_good_min >= thresholds.battery_health_normal_min
            && thresholds.battery_health_normal_min >= thresholds.battery_health_warning_min
            && thresholds.battery_level_good_min >= thresholds.battery_level_normal_min
            && thresholds.battery_level_normal_min >= thresholds.battery_level_warning_min
            && thresholds.wellbeing_good_below <= thresholds.wellbeing_normal_below
            && thresholds.wellbeing_normal_below <= thresholds.wellbeing_warning_below
            && thresholds.wellbeing_warning_below <= thresholds.wellbeing_ceiling
    }
}
