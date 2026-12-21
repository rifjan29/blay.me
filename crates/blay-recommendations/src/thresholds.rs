//! Documented default thresholds for health scoring (ADR-0011, REC-07).
//!
//! Thresholds are plain configuration passed to `evaluate`; the engine never
//! reads them from disk or a global. Changing them does not change
//! `RULESET_VERSION`; callers persist both the score and the ruleset version.

use serde::{Deserialize, Serialize};

/// Version of the scoring + rule set implemented by this crate.
pub const RULESET_VERSION: u32 = 1;

/// Coverage below which no numeric score is shown (percent, inclusive pass).
pub const MIN_COVERAGE_PCT: u8 = 60;

/// Cooldown for a repeated Critical notification (15 minutes).
pub const CRITICAL_NOTIFICATION_COOLDOWN_SECS: i64 = 15 * 60;

/// Total configured weight sum (ADR-0011 weights add up to 100).
pub const TOTAL_WEIGHT: u16 = 20 + 20 + 20 + 15 + 15 + 10;

/// Upper-bound band thresholds for "lower is better" dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UpperThresholds {
    /// Values at or below this are Good.
    pub good_max: f64,
    /// Values at or below this are Normal.
    pub normal_max: f64,
    /// Values at or below this are Warning; above is Critical.
    pub warning_max: f64,
    /// Value at which the linear Critical-band sub-score reaches 0.
    pub critical_ceiling: f64,
}

/// Complete threshold set. All values are documented defaults from ADR-0011.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thresholds {
    /// CPU 5-minute average: ≤50 Good, ≤75 Normal, ≤90 Warning, >90 Critical.
    pub cpu: UpperThresholds,
    /// RAM usage: ≤65 Good, ≤80 Normal, ≤92 Warning, >92 Critical.
    pub ram: UpperThresholds,
    /// Optional swap pressure band (swap usage %), combined with RAM usage.
    pub swap: UpperThresholds,
    /// Hottest thermal sensor (°C): ≤65 Good, ≤78 Normal, ≤88 Warning, >88 Critical.
    pub thermal: UpperThresholds,
    /// Primary storage usage: ≤75 Good, ≤85 Normal, ≤93 Warning, >93 Critical.
    pub storage: UpperThresholds,
    /// Battery health: ≥80 Good, ≥70 Normal, ≥60 Warning, <60 Critical.
    pub battery_health_good_min: f64,
    pub battery_health_normal_min: f64,
    pub battery_health_warning_min: f64,
    /// Battery level while not charging: ≥30 Good, ≥20 Normal, ≥15 Warning, <8 Critical.
    pub battery_level_good_min: f64,
    pub battery_level_normal_min: f64,
    pub battery_level_warning_min: f64,
    /// Wellbeing active time as % of break interval:
    /// <60 Good, <100 Normal, <130 Warning, ≥130 Critical.
    pub wellbeing_good_below: f64,
    pub wellbeing_normal_below: f64,
    pub wellbeing_warning_below: f64,
    pub wellbeing_ceiling: f64,
    /// CPU 5-minute average above which the sustained-high rule fires.
    pub cpu_sustained_rule_pct: f64,
    /// RAM usage above which the dominant-process rule considers firing.
    pub ram_dominant_rule_pct: f64,
    /// Minimum share (%) of used RAM the top process must hold for rule (b).
    pub top_process_share_pct: f64,
    /// Storage usage above which the cleanup rule fires.
    pub storage_rule_pct: f64,
    /// Battery health below which the informational rule fires.
    pub battery_health_rule_pct: f64,
    /// Battery level below which the informational low-battery rule fires.
    pub battery_level_rule_pct: f64,
    /// High charge level at which the charging-pattern informational rule fires.
    pub battery_charging_high_pct: f64,
    /// Wellbeing % of interval at which the break rule fires.
    pub wellbeing_rule_pct: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            cpu: UpperThresholds {
                good_max: 50.0,
                normal_max: 75.0,
                warning_max: 90.0,
                critical_ceiling: 100.0,
            },
            ram: UpperThresholds {
                good_max: 65.0,
                normal_max: 80.0,
                warning_max: 92.0,
                critical_ceiling: 100.0,
            },
            swap: UpperThresholds {
                good_max: 25.0,
                normal_max: 50.0,
                warning_max: 75.0,
                critical_ceiling: 100.0,
            },
            thermal: UpperThresholds {
                good_max: 65.0,
                normal_max: 78.0,
                warning_max: 88.0,
                critical_ceiling: 100.0,
            },
            storage: UpperThresholds {
                good_max: 75.0,
                normal_max: 85.0,
                warning_max: 93.0,
                critical_ceiling: 100.0,
            },
            battery_health_good_min: 80.0,
            battery_health_normal_min: 70.0,
            battery_health_warning_min: 60.0,
            battery_level_good_min: 30.0,
            battery_level_normal_min: 20.0,
            battery_level_warning_min: 15.0,
            wellbeing_good_below: 60.0,
            wellbeing_normal_below: 100.0,
            wellbeing_warning_below: 130.0,
            wellbeing_ceiling: 200.0,
            cpu_sustained_rule_pct: 85.0,
            ram_dominant_rule_pct: 85.0,
            top_process_share_pct: 25.0,
            storage_rule_pct: 90.0,
            battery_health_rule_pct: 70.0,
            battery_level_rule_pct: 15.0,
            battery_charging_high_pct: 90.0,
            wellbeing_rule_pct: 130.0,
        }
    }
}

impl Thresholds {
    /// Total configured weight (always 100, fixed by ADR-0011).
    pub const fn total_weight(&self) -> u16 {
        TOTAL_WEIGHT
    }
}
