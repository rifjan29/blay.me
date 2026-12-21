//! The six MVP recommendation rules (ADR-0011, REC-06).

use crate::input::{DimensionId, EvalInput};
use crate::output::{Category, Recommendation, Severity};
use crate::scoring::wellbeing_band;
use crate::thresholds::Thresholds;

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn severity_from_category(category: Category) -> Option<Severity> {
    match category {
        Category::Warning => Some(Severity::Warning),
        Category::Critical => Some(Severity::Critical),
        _ => None,
    }
}

/// Generates recommendations in a stable rule order. Rules for unavailable
/// dimensions never fire, and no rule mutates system state.
pub fn recommendations(
    input: &EvalInput,
    thresholds: &Thresholds,
    dimensions: &[crate::output::DimensionEvaluation],
) -> Vec<Recommendation> {
    let mut output = Vec::new();
    let category_of = |id: DimensionId| {
        dimensions
            .iter()
            .find(|dimension| dimension.dimension == id)
            .map(|dimension| dimension.category)
    };

    // (a) Sustained high CPU (5-minute average > 85%).
    if let Some(cpu) = input.cpu_pct() {
        if cpu > thresholds.cpu_sustained_rule_pct {
            let severity = if cpu > thresholds.cpu.warning_max {
                Severity::Critical
            } else {
                Severity::Warning
            };
            output.push(Recommendation {
                id: "cpu_sustained_high".to_owned(),
                severity,
                dimension: DimensionId::Cpu,
                title: "Sustained high CPU usage".to_owned(),
                facts: vec![format!(
                    "The 5-minute average CPU usage is {:.1}% (above {:.0}%).",
                    round1(cpu),
                    thresholds.cpu_sustained_rule_pct
                )],
                suggestion:
                    "Review which applications are using the CPU and close any you do not need."
                        .to_owned(),
            });
        }
    }

    // (b) High RAM + dominant top process (>= 25% of used RAM).
    if let (Some(ram), Some(process), Some(used)) = (
        input.ram_pct(),
        input.top_process.as_ref(),
        input.ram_used_bytes,
    ) {
        if ram > thresholds.ram_dominant_rule_pct && used > 0 && !process.name.trim().is_empty() {
            let share = 100.0 * process.memory_bytes as f64 / used as f64;
            if share >= thresholds.top_process_share_pct {
                let severity = if category_of(DimensionId::Ram) == Some(Category::Critical) {
                    Severity::Critical
                } else {
                    Severity::Warning
                };
                output.push(Recommendation {
                    id: "ram_dominant_process".to_owned(),
                    severity,
                    dimension: DimensionId::Ram,
                    title: "High memory usage".to_owned(),
                    facts: vec![
                        format!(
                            "Memory usage is {:.1}% (above {:.0}%).",
                            round1(ram),
                            thresholds.ram_dominant_rule_pct
                        ),
                        format!(
                            "Process \"{}\" uses {:.1}% of used memory (at least {:.0}%).",
                            process.name,
                            round1(share),
                            thresholds.top_process_share_pct
                        ),
                    ],
                    suggestion:
                        "Consider closing applications you are not using to free up memory."
                            .to_owned(),
                });
            }
        }
    }

    // (c) Thermal Warning/Critical: rest and ventilation only.
    if let (Some(temp), Some(category)) = (input.thermal_c(), category_of(DimensionId::Thermal)) {
        if let Some(severity) = severity_from_category(category) {
            output.push(Recommendation {
                id: "thermal_high".to_owned(),
                severity,
                dimension: DimensionId::Thermal,
                title: "Device is running hot".to_owned(),
                facts: vec![format!(
                    "The hottest readable sensor is {:.1} °C ({} range).",
                    round1(temp),
                    if category == Category::Critical {
                        "critical"
                    } else {
                        "warning"
                    }
                )],
                suggestion: "Take a short break and make sure the device vents are not blocked."
                    .to_owned(),
            });
        }
    }

    // (d) Storage near full (> 90%): manual cleanup only.
    if let Some(storage) = input.storage_pct() {
        if storage > thresholds.storage_rule_pct {
            let severity = if category_of(DimensionId::Storage) == Some(Category::Critical) {
                Severity::Critical
            } else {
                Severity::Warning
            };
            output.push(Recommendation {
                id: "storage_near_full".to_owned(),
                severity,
                dimension: DimensionId::Storage,
                title: "Storage is almost full".to_owned(),
                facts: vec![format!(
                    "Primary storage usage is {:.1}% (above {:.0}%).",
                    round1(storage),
                    thresholds.storage_rule_pct
                )],
                suggestion:
                    "Review large files and remove what you no longer need manually. Nothing is deleted automatically."
                        .to_owned(),
            });
        }
    }

    // (e) Battery information: low health/level or charging pattern. Info only.
    let health = input.battery_health();
    let charging = input.battery_charging == Some(true);
    let level = input.battery_level();
    let health_low = health
        .map(|value| value < thresholds.battery_health_rule_pct)
        .unwrap_or(false);
    let level_low = !charging
        && level
            .map(|value| value < thresholds.battery_level_rule_pct)
            .unwrap_or(false);
    let charging_pattern = charging
        && level
            .map(|value| value >= thresholds.battery_charging_high_pct)
            .unwrap_or(false);
    if health_low || level_low || charging_pattern {
        let mut facts = Vec::new();
        if let Some(value) = health.filter(|value| *value < thresholds.battery_health_rule_pct) {
            facts.push(format!(
                "Battery health is {:.1}% (below {:.0}%).",
                round1(value),
                thresholds.battery_health_rule_pct
            ));
        }
        if let Some(value) = level.filter(|_| level_low) {
            facts.push(format!(
                "Battery level is {:.1}% while not charging (below {:.0}%).",
                round1(value),
                thresholds.battery_level_rule_pct
            ));
        }
        if let Some(value) = level.filter(|_| charging_pattern) {
            facts.push(format!(
                "The battery is charging at {:.1}% (at or above {:.0}%).",
                round1(value),
                thresholds.battery_charging_high_pct
            ));
        }
        if !facts.is_empty() {
            output.push(Recommendation {
                id: "battery_info".to_owned(),
                severity: Severity::Info,
                dimension: DimensionId::Battery,
                title: "Battery status notice".to_owned(),
                facts,
                suggestion:
                    "Use the device as you prefer; no charging policy is changed automatically."
                        .to_owned(),
            });
        }
    }

    // (f) Active time >= 130% of the break interval without a break.
    if let (Some(active_pct), Some(category)) =
        (input.wellbeing_pct(), category_of(DimensionId::Wellbeing))
    {
        let (_, _) = wellbeing_band(active_pct, thresholds);
        if active_pct >= thresholds.wellbeing_rule_pct {
            let interval = input.wellbeing_break_interval_secs.unwrap_or(0);
            let active = input.wellbeing_active_since_break_secs.unwrap_or(0);
            let severity = if category == Category::Critical {
                Severity::Critical
            } else {
                Severity::Warning
            };
            output.push(Recommendation {
                id: "wellbeing_break_due".to_owned(),
                severity,
                dimension: DimensionId::Wellbeing,
                title: "Time for a break".to_owned(),
                facts: vec![format!(
                    "Active time is {:.1}% of the {}-minute break interval ({}m active without a break).",
                    round1(active_pct),
                    interval / 60,
                    active / 60
                )],
                suggestion: "Take a break or open Relax Mode to reset.".to_owned(),
            });
        }
    }

    output
}
