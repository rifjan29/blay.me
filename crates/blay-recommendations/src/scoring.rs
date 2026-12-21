//! Pure scoring: band mapping, weights, renormalization, and coverage.

use blay_core::model::sensor::UnavailabilityReason;

use crate::input::{DimensionId, EvalInput};
use crate::output::{Category, DimensionEvaluation, MetricUnit};
use crate::thresholds::{Thresholds, UpperThresholds, MIN_COVERAGE_PCT, TOTAL_WEIGHT};

/// Maps a "lower is better" value to a category and a continuous sub-score.
///
/// Bands map linearly to anchored sub-scores so the result is continuous:
/// Good `[0, good_max] → [100, 80]`, Normal `(good_max, normal_max] → [80, 60]`,
/// Warning `(normal_max, warning_max] → [60, 40]`,
/// Critical `(warning_max, critical_ceiling] → [40, 0]`, above ceiling `0`.
pub fn upper_band(value: f64, thresholds: &UpperThresholds) -> (Category, f64) {
    let value = value.max(0.0);
    let interpolate = |from_val: f64, to_val: f64, from_score: f64, to_score: f64| {
        let span = to_val - from_val;
        if span <= f64::EPSILON {
            return to_score;
        }
        let ratio = ((value - from_val) / span).clamp(0.0, 1.0);
        from_score + (to_score - from_score) * ratio
    };

    if value <= thresholds.good_max {
        let ratio = if thresholds.good_max > f64::EPSILON {
            (value / thresholds.good_max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (Category::Good, 100.0 - 20.0 * ratio)
    } else if value <= thresholds.normal_max {
        (
            Category::Normal,
            interpolate(thresholds.good_max, thresholds.normal_max, 80.0, 60.0),
        )
    } else if value <= thresholds.warning_max {
        (
            Category::Warning,
            interpolate(thresholds.normal_max, thresholds.warning_max, 60.0, 40.0),
        )
    } else if value <= thresholds.critical_ceiling {
        (
            Category::Critical,
            interpolate(
                thresholds.warning_max,
                thresholds.critical_ceiling,
                40.0,
                0.0,
            ),
        )
    } else {
        (Category::Critical, 0.0)
    }
}

/// Maps a "higher is better" value (battery health or level) to a category and
/// continuous sub-score. Bands are anchored to 100/80/60/40/0.
pub fn lower_band(value: f64, good_min: f64, normal_min: f64, warning_min: f64) -> (Category, f64) {
    let value = value.clamp(0.0, 100.0);
    let interpolate = |from_val: f64, to_val: f64, from_score: f64, to_score: f64| {
        let span = to_val - from_val;
        if span.abs() <= f64::EPSILON {
            return to_score;
        }
        let ratio = ((value - from_val) / span).clamp(0.0, 1.0);
        from_score + (to_score - from_score) * ratio
    };

    if value >= good_min {
        let ratio = if (100.0 - good_min).abs() > f64::EPSILON {
            ((value - good_min) / (100.0 - good_min)).clamp(0.0, 1.0)
        } else {
            ratio_zero()
        };
        (Category::Good, 80.0 + 20.0 * ratio)
    } else if value >= normal_min {
        (
            Category::Normal,
            interpolate(normal_min, good_min, 60.0, 80.0),
        )
    } else if value >= warning_min {
        (
            Category::Warning,
            interpolate(warning_min, normal_min, 40.0, 60.0),
        )
    } else if warning_min > f64::EPSILON {
        (
            Category::Critical,
            (40.0 * (value / warning_min).max(0.0)).clamp(0.0, 40.0),
        )
    } else {
        (Category::Critical, 0.0)
    }
}

const fn ratio_zero() -> f64 {
    0.0
}

/// Maps wellbeing active-time percentage to category and sub-score.
/// `<60 Good`, `<100 Normal`, `<130 Warning`, `≥130 Critical`.
pub fn wellbeing_band(pct: f64, thresholds: &Thresholds) -> (Category, f64) {
    let pct = pct.max(0.0);
    let interpolate = |from_val: f64, to_val: f64, from_score: f64, to_score: f64| {
        let span = to_val - from_val;
        if span <= f64::EPSILON {
            return to_score;
        }
        let ratio = ((pct - from_val) / span).clamp(0.0, 1.0);
        from_score + (to_score - from_score) * ratio
    };

    if pct < thresholds.wellbeing_good_below {
        let ratio = if thresholds.wellbeing_good_below > f64::EPSILON {
            (pct / thresholds.wellbeing_good_below).clamp(0.0, 1.0)
        } else {
            ratio_zero()
        };
        (Category::Good, 100.0 - 20.0 * ratio)
    } else if pct < thresholds.wellbeing_normal_below {
        (
            Category::Normal,
            interpolate(
                thresholds.wellbeing_good_below,
                thresholds.wellbeing_normal_below,
                80.0,
                60.0,
            ),
        )
    } else if pct < thresholds.wellbeing_warning_below {
        (
            Category::Warning,
            interpolate(
                thresholds.wellbeing_normal_below,
                thresholds.wellbeing_warning_below,
                60.0,
                40.0,
            ),
        )
    } else if pct < thresholds.wellbeing_ceiling {
        (
            Category::Critical,
            interpolate(
                thresholds.wellbeing_warning_below,
                thresholds.wellbeing_ceiling,
                40.0,
                0.0,
            ),
        )
    } else {
        (Category::Critical, 0.0)
    }
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn unavailable_dimension(
    dimension: DimensionId,
    reason: Option<UnavailabilityReason>,
) -> DimensionEvaluation {
    let cause = reason.unwrap_or(UnavailabilityReason::Unknown);
    DimensionEvaluation {
        dimension,
        category: Category::Unavailable,
        raw_value: None,
        raw_unit: None,
        subscore: None,
        base_weight: dimension.base_weight(),
        effective_weight: 0,
        contribution: 0.0,
        reason: format!("Unavailable: {}", cause.description()),
        unavailability: Some(cause),
    }
}

fn available_dimension(
    dimension: DimensionId,
    category: Category,
    raw_value: f64,
    unit: MetricUnit,
    subscore: f64,
    reason: String,
) -> DimensionEvaluation {
    DimensionEvaluation {
        dimension,
        category,
        raw_value: Some(round2(raw_value)),
        raw_unit: Some(unit),
        subscore: Some(round2(subscore.clamp(0.0, 100.0))),
        base_weight: dimension.base_weight(),
        effective_weight: dimension.base_weight(),
        contribution: 0.0,
        reason,
        unavailability: None,
    }
}

fn describe_upper(
    label: &str,
    value: f64,
    unit: &str,
    category: Category,
    t: &UpperThresholds,
) -> String {
    let band = match category {
        Category::Good => format!("good range (≤ {}%)", round1(t.good_max)),
        Category::Normal => format!("normal range (≤ {}%)", round1(t.normal_max)),
        Category::Warning => format!("warning range (≤ {}%)", round1(t.warning_max)),
        Category::Critical => format!("critical range (> {}%)", round1(t.warning_max)),
        Category::Unavailable | Category::Insufficient => "unavailable".to_owned(),
    };
    let band = if unit == "°C" {
        band.replace('%', "°C")
    } else {
        band
    };
    format!("{label} {:.1}{unit} is in the {band}.", round1(value))
}

fn evaluate_cpu(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    match input.cpu_pct() {
        Some(value) => {
            let (category, subscore) = upper_band(value, &t.cpu);
            let reason = describe_upper("CPU 5-minute average", value, "%", category, &t.cpu);
            available_dimension(
                DimensionId::Cpu,
                category,
                value,
                MetricUnit::Percent,
                subscore,
                reason,
            )
        }
        None => unavailable_dimension(DimensionId::Cpu, input.reasons.cpu),
    }
}

fn evaluate_ram(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    let Some(usage) = input.ram_pct() else {
        return unavailable_dimension(DimensionId::Ram, input.reasons.ram);
    };
    let (mut category, mut subscore) = upper_band(usage, &t.ram);
    let mut reason = describe_upper("Memory usage", usage, "%", category, &t.ram);

    if let Some(swap) = input.swap_pct() {
        let (swap_category, swap_subscore) = upper_band(swap, &t.swap);
        if swap_category.worse(category) == swap_category && swap_category != Category::Good {
            category = swap_category;
            subscore = subscore.min(swap_subscore);
            reason = format!(
                "{reason} Swap usage {:.1}% is in the {} range.",
                round1(swap),
                match swap_category {
                    Category::Normal => "normal",
                    Category::Warning => "warning",
                    Category::Critical => "critical",
                    _ => "good",
                }
            );
        } else if swap_category == Category::Good && usage <= t.ram.good_max {
            reason = format!("{reason} Swap usage {:.1}% is low.", round1(swap));
        }
    }

    available_dimension(
        DimensionId::Ram,
        category,
        usage,
        MetricUnit::Percent,
        subscore,
        reason,
    )
}

fn evaluate_thermal(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    match input.thermal_c() {
        Some(value) => {
            let (category, subscore) = upper_band(value, &t.thermal);
            let reason =
                describe_upper("Hottest thermal sensor", value, "°C", category, &t.thermal);
            available_dimension(
                DimensionId::Thermal,
                category,
                value,
                MetricUnit::Celsius,
                subscore,
                reason,
            )
        }
        None => unavailable_dimension(DimensionId::Thermal, input.reasons.thermal),
    }
}

fn evaluate_storage(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    match input.storage_pct() {
        Some(value) => {
            let (category, subscore) = upper_band(value, &t.storage);
            let reason = describe_upper("Primary storage usage", value, "%", category, &t.storage);
            available_dimension(
                DimensionId::Storage,
                category,
                value,
                MetricUnit::Percent,
                subscore,
                reason,
            )
        }
        None => unavailable_dimension(DimensionId::Storage, input.reasons.storage),
    }
}

fn evaluate_battery(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    let health = input.battery_health();
    let charging = input.battery_charging == Some(true);
    let level = if charging {
        None
    } else {
        input.battery_level()
    };

    let health_part = health.map(|value| {
        let (category, subscore) = lower_band(
            value,
            t.battery_health_good_min,
            t.battery_health_normal_min,
            t.battery_health_warning_min,
        );
        (value, category, subscore)
    });
    let level_part = level.map(|value| {
        let (category, subscore) = lower_band(
            value,
            t.battery_level_good_min,
            t.battery_level_normal_min,
            t.battery_level_warning_min,
        );
        (value, category, subscore)
    });

    match (health_part, level_part) {
        (None, None) => unavailable_dimension(DimensionId::Battery, input.reasons.battery),
        (health_part, level_part) => {
            let (category, subscore) = match (health_part, level_part) {
                (Some((_, hc, hs)), Some((_, lc, ls))) => {
                    let category = hc.worse(lc);
                    (category, hs.min(ls))
                }
                (Some((_, hc, hs)), None) => (hc, hs),
                (None, Some((_, lc, ls))) => (lc, ls),
                _ => (Category::Unavailable, 0.0),
            };
            let raw_value = health_part
                .map(|(value, _, _)| value)
                .or_else(|| level_part.map(|(value, _, _)| value))
                .unwrap_or(0.0);

            let mut reason = String::new();
            if let Some((value, hc, _)) = health_part {
                reason.push_str(&format!(
                    "Battery health {:.1}% is {}{}.",
                    round1(value),
                    match hc {
                        Category::Good => "healthy",
                        Category::Normal => "in the normal range",
                        Category::Warning => "in the warning range",
                        Category::Critical => "in the critical range",
                        _ => "unavailable",
                    },
                    if hc == Category::Good {
                        " (≥ 80%)"
                    } else {
                        ""
                    }
                ));
            }
            if let Some((value, lc, _)) = level_part {
                if !reason.is_empty() {
                    reason.push(' ');
                }
                let state = if charging {
                    "while charging"
                } else {
                    "while not charging"
                };
                reason.push_str(&format!(
                    "Battery level {:.1}% {state} is {}{}.",
                    round1(value),
                    match lc {
                        Category::Good => "good",
                        Category::Normal => "in the normal range",
                        Category::Warning => "in the warning range",
                        Category::Critical => "in the critical range",
                        _ => "unavailable",
                    },
                    if lc == Category::Good {
                        " (≥ 30%)"
                    } else {
                        ""
                    }
                ));
            } else if charging && health_part.is_some() {
                reason.push_str(" Battery level is ignored while charging.");
            }

            available_dimension(
                DimensionId::Battery,
                category,
                raw_value,
                MetricUnit::Percent,
                subscore,
                reason,
            )
        }
    }
}

fn evaluate_wellbeing(input: &EvalInput, t: &Thresholds) -> DimensionEvaluation {
    let Some(pct) = input.wellbeing_pct() else {
        return unavailable_dimension(DimensionId::Wellbeing, input.reasons.wellbeing);
    };
    let (category, subscore) = wellbeing_band(pct, t);
    let reason = format!(
        "Active time is {:.1}% of the break interval ({} range).",
        round1(pct),
        match category {
            Category::Good => "good (< 60%)",
            Category::Normal => "normal (< 100%)",
            Category::Warning => "warning (< 130%)",
            Category::Critical => "critical (≥ 130%)",
            _ => "unavailable",
        }
    );
    available_dimension(
        DimensionId::Wellbeing,
        category,
        pct,
        MetricUnit::Percent,
        subscore,
        reason,
    )
}

/// Evaluates all six dimensions and fills effective weights and contributions.
/// Returns the dimensions, coverage, and whether the overall score is valid.
pub fn evaluate_dimensions(
    input: &EvalInput,
    thresholds: &Thresholds,
) -> (Vec<DimensionEvaluation>, u8, bool, bool) {
    let mut dimensions = vec![
        evaluate_cpu(input, thresholds),
        evaluate_ram(input, thresholds),
        evaluate_thermal(input, thresholds),
        evaluate_storage(input, thresholds),
        evaluate_battery(input, thresholds),
        evaluate_wellbeing(input, thresholds),
    ];

    let effective_sum: u16 = dimensions
        .iter()
        .map(|dimension| u16::from(dimension.effective_weight))
        .sum();
    let all_unavailable = dimensions
        .iter()
        .all(|dimension| dimension.category == Category::Unavailable);
    let has_critical = dimensions
        .iter()
        .any(|dimension| dimension.category == Category::Critical);

    if effective_sum > 0 {
        for dimension in &mut dimensions {
            if let Some(subscore) = dimension.subscore {
                let weighted = f64::from(dimension.effective_weight) * subscore;
                dimension.contribution = round2(weighted / f64::from(effective_sum));
            }
        }
    }

    let coverage_exact = 100.0 * f64::from(effective_sum) / f64::from(TOTAL_WEIGHT);
    let coverage_pct = coverage_exact.round().clamp(0.0, 100.0) as u8;
    let required_available = dimensions
        .iter()
        .filter(|dimension| dimension.dimension.is_required())
        .all(|dimension| dimension.category != Category::Unavailable);
    let sufficient =
        !all_unavailable && coverage_exact >= f64::from(MIN_COVERAGE_PCT) && required_available;

    (dimensions, coverage_pct, sufficient, has_critical)
}
