//! Deterministic, rule-based health scoring and recommendations.
//!
//! Pure engine: no IO, no internal clock, no system handles. It only maps the
//! caller-supplied `EvalInput` and `Thresholds` into an `Evaluation` following
//! ADR-0011. The engine never executes system actions.

#![forbid(unsafe_code)]

mod blay_sense;
mod input;
mod output;
mod rules;
mod scoring;
mod thresholds;

pub use blay_sense::{
    evaluate_blay_sense, is_in_quiet_hours, BlaySenseEvaluation, BlaySenseInput,
    BlaySenseSuggestion, DevContainerAlertSignal, DueReminderSignal, GateDecision, MascotMood,
    NotificationGate, PrayerAlertSignal,
};
pub use input::{DimensionId, DimensionReasons, EvalInput, TopProcessSummary};
pub use output::{Category, DimensionEvaluation, Evaluation, MetricUnit, Recommendation, Severity};
pub use thresholds::{
    Thresholds, UpperThresholds, CRITICAL_NOTIFICATION_COOLDOWN_SECS, MIN_COVERAGE_PCT,
    RULESET_VERSION, TOTAL_WEIGHT,
};

/// Fixed disclaimer the UI must show next to the score (REC-04).
pub const DISCLAIMER: &str = "Indicative — not a hardware diagnostic";

/// Evaluates one input snapshot deterministically. Calling it again with the
/// same input and thresholds always returns an identical value.
pub fn evaluate(input: &EvalInput, thresholds: &Thresholds) -> Evaluation {
    let thresholds = if EvalInput::thresholds_are_valid(thresholds) {
        thresholds
    } else {
        &Thresholds::default()
    };

    let (dimensions, coverage_pct, sufficient, has_critical_dimension) =
        scoring::evaluate_dimensions(input, thresholds);

    let score = if sufficient {
        let effective_sum: u16 = dimensions
            .iter()
            .map(|dimension| u16::from(dimension.effective_weight))
            .sum();
        let weighted_sum: f64 = dimensions
            .iter()
            .filter_map(|dimension| {
                dimension
                    .subscore
                    .map(|subscore| f64::from(dimension.effective_weight) * subscore)
            })
            .sum();
        if effective_sum > 0 {
            Some(
                (weighted_sum / f64::from(effective_sum))
                    .round()
                    .clamp(0.0, 100.0) as u8,
            )
        } else {
            None
        }
    } else {
        None
    };

    let all_unavailable = dimensions
        .iter()
        .all(|dimension| dimension.category == Category::Unavailable);
    let status = if all_unavailable {
        Category::Unavailable
    } else if let Some(value) = score {
        if value >= 80 {
            Category::Good
        } else if value >= 60 {
            Category::Normal
        } else if value >= 40 {
            Category::Warning
        } else {
            Category::Critical
        }
    } else {
        Category::Insufficient
    };

    let recommendations = rules::recommendations(input, thresholds, &dimensions);

    Evaluation {
        ruleset_version: RULESET_VERSION,
        status,
        score,
        coverage_pct,
        sufficient,
        has_critical_dimension,
        dimensions,
        recommendations,
        disclaimer: DISCLAIMER.to_owned(),
    }
}

/// Decides whether a Critical rule may be notified given the timestamp (UTC
/// seconds) of the last notification with the same rule id. Pure helper so the
/// rate-limit contract is unit-tested without a database or clock.
pub fn critical_notification_allowed(now_ts: i64, last_notified_ts: Option<i64>) -> bool {
    match last_notified_ts {
        None => true,
        Some(last) => now_ts.saturating_sub(last) >= CRITICAL_NOTIFICATION_COOLDOWN_SECS,
    }
}

/// Returns the subset of recommendations that may trigger an OS notification:
/// only Critical ones, and only when the cooldown has elapsed for that rule id.
pub fn notifiable_criticals(
    evaluation: &Evaluation,
    now_ts: i64,
    last_notified: impl Fn(&str) -> Option<i64>,
) -> Vec<&Recommendation> {
    evaluation
        .recommendations
        .iter()
        .filter(|recommendation| recommendation.severity == Severity::Critical)
        .filter(|recommendation| {
            critical_notification_allowed(now_ts, last_notified(&recommendation.id))
        })
        .collect()
}
