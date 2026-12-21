//! Transparent output types for the recommendation engine.

use blay_core::model::sensor::UnavailabilityReason;
use serde::{Deserialize, Serialize};

use crate::input::DimensionId;

/// Status category used by dimensions, the overall evaluation, and rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Good,
    Normal,
    Warning,
    Critical,
    Unavailable,
    /// Overall-only category when data is too incomplete for a score.
    Insufficient,
}

impl Category {
    /// Ordering used to pick the worse of two component statuses.
    pub const fn severity_rank(self) -> u8 {
        match self {
            Self::Good => 0,
            Self::Normal => 1,
            Self::Warning => 2,
            Self::Critical => 3,
            Self::Unavailable => 4,
            Self::Insufficient => 5,
        }
    }

    /// Returns the worse of two available statuses.
    pub const fn worse(self, other: Self) -> Self {
        if other.severity_rank() > self.severity_rank() {
            other
        } else {
            self
        }
    }
}

/// Unit of a dimension's raw value for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricUnit {
    Percent,
    Celsius,
}

/// Rule severity. Only `Critical` rules may trigger an OS notification, and
/// they are rate-limited by the caller using `notification_history`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

/// One dimension of the transparent health breakdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DimensionEvaluation {
    pub dimension: DimensionId,
    pub category: Category,
    /// Raw reading (percent or °C), `None` when unavailable.
    pub raw_value: Option<f64>,
    pub raw_unit: Option<MetricUnit>,
    /// Sub-score 0–100 mapped linearly inside the status bands.
    pub subscore: Option<f64>,
    /// Base weight from ADR-0011 (20/20/20/15/15/10).
    pub base_weight: u8,
    /// Weight used in the score; 0 when this dimension is unavailable.
    pub effective_weight: u8,
    /// Points this dimension contributes to the score before rounding.
    pub contribution: f64,
    /// Human-readable explanation, including the threshold band.
    pub reason: String,
    /// Explicit unavailability cause when `category == Unavailable`.
    pub unavailability: Option<UnavailabilityReason>,
}

/// Structured, deterministic recommendation. Never contains an automatic
/// action: only facts and text for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    /// Stable rule identifier, e.g. `cpu_sustained_high`.
    pub id: String,
    pub severity: Severity,
    pub dimension: DimensionId,
    pub title: String,
    pub facts: Vec<String>,
    pub suggestion: String,
}

/// Complete output of one `evaluate` call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evaluation {
    pub ruleset_version: u32,
    /// Overall category. Derived from `score` when sufficient, otherwise
    /// `Insufficient` or `Unavailable` when no dimension has data.
    pub status: Category,
    /// Weighted 0–100 score; `None` whenever data is insufficient.
    pub score: Option<u8>,
    /// Rounded percentage of total weight that was available.
    pub coverage_pct: u8,
    /// True only when a numeric score is shown.
    pub sufficient: bool,
    /// True when any dimension is Critical (surface a warning even if the
    /// overall score stays high, per ADR-0011).
    pub has_critical_dimension: bool,
    pub dimensions: Vec<DimensionEvaluation>,
    pub recommendations: Vec<Recommendation>,
    /// Fixed label the UI must show alongside the score (REC-04).
    pub disclaimer: String,
}
