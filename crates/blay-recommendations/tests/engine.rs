use blay_core::model::sensor::UnavailabilityReason;
use blay_recommendations::{
    critical_notification_allowed, evaluate, notifiable_criticals, Category, DimensionId,
    EvalInput, MetricUnit, Recommendation, Severity, Thresholds,
    CRITICAL_NOTIFICATION_COOLDOWN_SECS, DISCLAIMER, MIN_COVERAGE_PCT, RULESET_VERSION,
    TOTAL_WEIGHT,
};

fn healthy_input() -> EvalInput {
    EvalInput {
        cpu_avg_5m_pct: Some(20.0),
        ram_used_bytes: Some(4_000_000_000),
        ram_total_bytes: Some(16_000_000_000),
        swap_used_bytes: Some(0),
        swap_total_bytes: Some(2_000_000_000),
        thermal_hottest_c: Some(45.0),
        storage_used_bytes: Some(200_000_000_000),
        storage_total_bytes: Some(1_000_000_000_000),
        battery_health_pct: Some(95.0),
        battery_level_pct: Some(70.0),
        battery_charging: Some(false),
        wellbeing_active_since_break_secs: Some(10 * 60),
        wellbeing_break_interval_secs: Some(50 * 60),
        top_process: None,
        reasons: Default::default(),
    }
}

fn dimension(
    evaluation: &blay_recommendations::Evaluation,
    id: DimensionId,
) -> &blay_recommendations::DimensionEvaluation {
    evaluation
        .dimensions
        .iter()
        .find(|dimension| dimension.dimension == id)
        .expect("dimension present")
}

fn rule<'a>(
    evaluation: &'a blay_recommendations::Evaluation,
    id: &str,
) -> Option<&'a Recommendation> {
    evaluation
        .recommendations
        .iter()
        .find(|recommendation| recommendation.id == id)
}

#[test]
fn defaults_match_adr_and_weights_sum_to_100() {
    let thresholds = Thresholds::default();
    assert_eq!(thresholds.total_weight(), TOTAL_WEIGHT);
    assert_eq!(TOTAL_WEIGHT, 100);
    let sum: u16 = DimensionId::ALL
        .iter()
        .map(|dimension| u16::from(dimension.base_weight()))
        .sum();
    assert_eq!(sum, 100);
    assert_eq!(Thresholds::default().cpu.good_max, 50.0);
    assert_eq!(Thresholds::default().cpu.normal_max, 75.0);
    assert_eq!(Thresholds::default().cpu.warning_max, 90.0);
    assert_eq!(Thresholds::default().ram.good_max, 65.0);
    assert_eq!(Thresholds::default().ram.normal_max, 80.0);
    assert_eq!(Thresholds::default().ram.warning_max, 92.0);
    assert_eq!(Thresholds::default().thermal.good_max, 65.0);
    assert_eq!(Thresholds::default().thermal.normal_max, 78.0);
    assert_eq!(Thresholds::default().thermal.warning_max, 88.0);
    assert_eq!(Thresholds::default().storage.good_max, 75.0);
    assert_eq!(Thresholds::default().storage.normal_max, 85.0);
    assert_eq!(Thresholds::default().storage.warning_max, 93.0);
    assert_eq!(RULESET_VERSION, 1);
    assert_eq!(MIN_COVERAGE_PCT, 60);
    assert_eq!(CRITICAL_NOTIFICATION_COOLDOWN_SECS, 900);
}

#[test]
fn cpu_thresholds_inclusive_upper_bounds_and_strict_above() {
    let thresholds = Thresholds::default();
    let cases = [
        (0.0, Category::Good),
        (50.0, Category::Good),
        (50.1, Category::Normal),
        (75.0, Category::Normal),
        (75.1, Category::Warning),
        (90.0, Category::Warning),
        (90.1, Category::Critical),
        (150.0, Category::Critical),
    ];
    for (cpu, expected) in cases {
        let mut input = healthy_input();
        input.cpu_avg_5m_pct = Some(cpu);
        let evaluation = evaluate(&input, &thresholds);
        assert_eq!(
            dimension(&evaluation, DimensionId::Cpu).category,
            expected,
            "cpu {cpu}"
        );
        assert!(dimension(&evaluation, DimensionId::Cpu).subscore.unwrap() <= 100.0);
    }
}

#[test]
fn ram_and_swap_pressure_are_combined() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.ram_used_bytes = Some(65);
    input.ram_total_bytes = Some(100);
    input.swap_used_bytes = Some(0);
    input.swap_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        dimension(&evaluation, DimensionId::Ram).category,
        Category::Good
    );

    input.ram_used_bytes = Some(66);
    input.ram_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        dimension(&evaluation, DimensionId::Ram).category,
        Category::Normal
    );

    input.ram_used_bytes = Some(80);
    input.ram_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        dimension(&evaluation, DimensionId::Ram).category,
        Category::Normal
    );

    input.ram_used_bytes = Some(92);
    input.ram_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        dimension(&evaluation, DimensionId::Ram).category,
        Category::Warning
    );

    input.ram_used_bytes = Some(92);
    input.swap_used_bytes = Some(76);
    input.swap_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    let ram = dimension(&evaluation, DimensionId::Ram);
    assert_eq!(ram.category, Category::Critical);
    assert!(ram.reason.contains("Swap usage"));
}

#[test]
fn thermal_storage_battery_and_wellbeing_bands() {
    let thresholds = Thresholds::default();

    let mut thermal = healthy_input();
    thermal.thermal_hottest_c = Some(65.0);
    assert_eq!(
        dimension(&evaluate(&thermal, &thresholds), DimensionId::Thermal).category,
        Category::Good
    );
    thermal.thermal_hottest_c = Some(78.0);
    assert_eq!(
        dimension(&evaluate(&thermal, &thresholds), DimensionId::Thermal).category,
        Category::Normal
    );
    thermal.thermal_hottest_c = Some(88.0);
    assert_eq!(
        dimension(&evaluate(&thermal, &thresholds), DimensionId::Thermal).category,
        Category::Warning
    );
    thermal.thermal_hottest_c = Some(88.1);
    assert_eq!(
        dimension(&evaluate(&thermal, &thresholds), DimensionId::Thermal).category,
        Category::Critical
    );

    let mut storage = healthy_input();
    for (used, total, expected) in [
        (750, 1000, Category::Good),
        (850, 1000, Category::Normal),
        (930, 1000, Category::Warning),
        (931, 1000, Category::Critical),
    ] {
        storage.storage_used_bytes = Some(used);
        storage.storage_total_bytes = Some(total);
        assert_eq!(
            dimension(&evaluate(&storage, &thresholds), DimensionId::Storage).category,
            expected,
            "storage {used}/{total}"
        );
    }

    // Battery: worst of health and level while not charging.
    let mut battery = healthy_input();
    battery.battery_health_pct = Some(80.0);
    battery.battery_level_pct = Some(30.0);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Good
    );
    battery.battery_health_pct = Some(70.0);
    battery.battery_level_pct = Some(20.0);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Normal
    );
    battery.battery_health_pct = Some(60.0);
    battery.battery_level_pct = Some(15.0);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Warning
    );
    battery.battery_health_pct = Some(59.9);
    battery.battery_level_pct = Some(70.0);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Critical
    );
    battery.battery_health_pct = Some(95.0);
    battery.battery_level_pct = Some(7.9);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Critical
    );
    // While charging the level is ignored.
    battery.battery_health_pct = Some(95.0);
    battery.battery_level_pct = Some(5.0);
    battery.battery_charging = Some(true);
    assert_eq!(
        dimension(&evaluate(&battery, &thresholds), DimensionId::Battery).category,
        Category::Good
    );

    // Wellbeing active % of break interval.
    let mut wellbeing = healthy_input();
    wellbeing.wellbeing_break_interval_secs = Some(1000);
    for (active, expected) in [
        (590, Category::Good),
        (600, Category::Normal),
        (999, Category::Normal),
        (1000, Category::Warning),
        (1290, Category::Warning),
        (1300, Category::Critical),
    ] {
        wellbeing.wellbeing_active_since_break_secs = Some(active);
        assert_eq!(
            dimension(&evaluate(&wellbeing, &thresholds), DimensionId::Wellbeing).category,
            expected,
            "wellbeing active {active}"
        );
    }
}

#[test]
fn weights_renormalize_when_dimension_unavailable() {
    let thresholds = Thresholds::default();
    let input = healthy_input();
    let full = evaluate(&input, &thresholds);
    assert_eq!(full.status, Category::Good);
    assert_eq!(full.coverage_pct, 100);
    assert!(full.sufficient);
    assert!(full.score.is_some());
    let sum_contributions: f64 = full
        .dimensions
        .iter()
        .map(|dimension| dimension.contribution)
        .sum();
    assert!((sum_contributions - f64::from(full.score.unwrap())).abs() <= 0.6);
    for dimension in &full.dimensions {
        assert_eq!(dimension.effective_weight, dimension.base_weight);
    }

    // Remove batteries: its 15 weight is excluded and remaining weights renormalize.
    let mut no_battery = healthy_input();
    no_battery.battery_health_pct = None;
    no_battery.battery_level_pct = None;
    no_battery.reasons.battery = Some(UnavailabilityReason::NoHardware);
    let evaluation = evaluate(&no_battery, &thresholds);
    let battery = dimension(&evaluation, DimensionId::Battery);
    assert_eq!(battery.category, Category::Unavailable);
    assert_eq!(battery.effective_weight, 0);
    assert_eq!(battery.subscore, None);
    assert_eq!(battery.contribution, 0.0);
    assert_eq!(
        battery.unavailability,
        Some(UnavailabilityReason::NoHardware)
    );
    assert_eq!(
        battery.reason,
        "Unavailable: No compatible hardware was detected."
    );
    assert_eq!(evaluation.coverage_pct, 85);
    assert!(evaluation.sufficient);
    let effective: u16 = evaluation
        .dimensions
        .iter()
        .map(|dimension| u16::from(dimension.effective_weight))
        .sum();
    assert_eq!(effective, 85);
    let expected_score = {
        let weighted: f64 = evaluation
            .dimensions
            .iter()
            .filter_map(|d| d.subscore.map(|s| f64::from(d.effective_weight) * s))
            .sum();
        (weighted / f64::from(effective)).round() as u8
    };
    assert_eq!(evaluation.score, Some(expected_score));
    let sum_contributions: f64 = evaluation
        .dimensions
        .iter()
        .map(|dimension| dimension.contribution)
        .sum();
    assert!((sum_contributions - f64::from(expected_score)).abs() <= 0.6);
}

#[test]
fn insufficient_coverage_or_missing_required_dimension_hides_score() {
    let thresholds = Thresholds::default();

    // Only CPU + RAM: coverage 40% (<60) and storage missing.
    let mut partial = healthy_input();
    partial.thermal_hottest_c = None;
    partial.storage_used_bytes = None;
    partial.storage_total_bytes = None;
    partial.battery_health_pct = None;
    partial.battery_level_pct = None;
    partial.wellbeing_active_since_break_secs = None;
    let evaluation = evaluate(&partial, &thresholds);
    assert_eq!(evaluation.coverage_pct, 40);
    assert_eq!(evaluation.status, Category::Insufficient);
    assert_eq!(evaluation.score, None);
    assert!(!evaluation.sufficient);

    // CPU + RAM + Thermal = 60% coverage, but Storage (required) missing.
    let mut missing_storage = healthy_input();
    missing_storage.storage_used_bytes = None;
    missing_storage.storage_total_bytes = None;
    missing_storage.battery_health_pct = None;
    missing_storage.battery_level_pct = None;
    missing_storage.wellbeing_active_since_break_secs = None;
    let evaluation = evaluate(&missing_storage, &thresholds);
    assert_eq!(evaluation.coverage_pct, 60);
    assert_eq!(evaluation.status, Category::Insufficient);
    assert_eq!(evaluation.score, None);
    assert!(!evaluation.sufficient);

    // Required CPU/RAM/Storage plus Wellbeing = 65% -> sufficient.
    let mut enough = healthy_input();
    enough.thermal_hottest_c = None;
    enough.battery_health_pct = None;
    enough.battery_level_pct = None;
    let evaluation = evaluate(&enough, &thresholds);
    assert_eq!(evaluation.coverage_pct, 65);
    assert!(evaluation.sufficient);
    assert!(evaluation.score.is_some());
    assert_ne!(evaluation.status, Category::Insufficient);
}

#[test]
fn all_unavailable_is_not_a_fake_low_score() {
    let thresholds = Thresholds::default();
    let input = EvalInput {
        reasons: blay_recommendations::DimensionReasons {
            cpu: Some(UnavailabilityReason::NotImplementedOnOs),
            ram: Some(UnavailabilityReason::NotImplementedOnOs),
            thermal: Some(UnavailabilityReason::NoHardware),
            storage: Some(UnavailabilityReason::NotSupported),
            battery: Some(UnavailabilityReason::NoHardware),
            wellbeing: Some(UnavailabilityReason::ReadFailed),
        },
        ..EvalInput::default()
    };
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(evaluation.coverage_pct, 0);
    assert_eq!(evaluation.status, Category::Unavailable);
    assert_eq!(evaluation.score, None);
    assert!(!evaluation.sufficient);
    assert!(evaluation.recommendations.is_empty());
    for dimension in &evaluation.dimensions {
        assert_eq!(dimension.category, Category::Unavailable);
        assert_eq!(dimension.raw_value, None);
        assert_eq!(dimension.effective_weight, 0);
        assert_eq!(
            dimension.unavailability,
            Some(match dimension.dimension {
                DimensionId::Thermal | DimensionId::Battery => UnavailabilityReason::NoHardware,
                DimensionId::Storage => UnavailabilityReason::NotSupported,
                DimensionId::Wellbeing => UnavailabilityReason::ReadFailed,
                DimensionId::Cpu | DimensionId::Ram => UnavailabilityReason::NotImplementedOnOs,
            })
        );
    }

    // Absence of a sensor must not be treated as a low value.
    let cpu_missing = EvalInput {
        cpu_avg_5m_pct: None,
        ..healthy_input()
    };
    let evaluation = evaluate(&cpu_missing, &thresholds);
    assert_eq!(dimension(&evaluation, DimensionId::Cpu).raw_value, None);
    assert_eq!(
        dimension(&evaluation, DimensionId::Cpu).category,
        Category::Unavailable
    );
    assert_eq!(evaluation.status, Category::Insufficient);
}

#[test]
fn overall_status_derives_from_score() {
    let thresholds = Thresholds::default();
    let mut inputs = Vec::new();
    inputs.push(healthy_input());
    let mut bad = healthy_input();
    bad.cpu_avg_5m_pct = Some(95.0);
    bad.ram_used_bytes = Some(95);
    bad.ram_total_bytes = Some(100);
    bad.thermal_hottest_c = Some(95.0);
    bad.storage_used_bytes = Some(95);
    bad.storage_total_bytes = Some(100);
    bad.battery_health_pct = Some(50.0);
    bad.battery_level_pct = Some(5.0);
    bad.wellbeing_active_since_break_secs = Some(5000);
    inputs.push(bad);
    for input in inputs {
        let evaluation = evaluate(&input, &thresholds);
        let score = evaluation.score.expect("sufficient");
        let expected = if score >= 80 {
            Category::Good
        } else if score >= 60 {
            Category::Normal
        } else if score >= 40 {
            Category::Warning
        } else {
            Category::Critical
        };
        assert_eq!(evaluation.status, expected, "score {score}");
    }
}

#[test]
fn critical_dimension_is_flagged_even_when_overall_score_is_high() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.cpu_avg_5m_pct = Some(5.0);
    input.ram_used_bytes = Some(5);
    input.ram_total_bytes = Some(100);
    input.thermal_hottest_c = Some(35.0);
    input.storage_used_bytes = Some(5);
    input.storage_total_bytes = Some(100);
    input.battery_health_pct = Some(100.0);
    input.battery_level_pct = Some(90.0);
    input.wellbeing_break_interval_secs = Some(1000);
    input.wellbeing_active_since_break_secs = Some(5000);
    let evaluation = evaluate(&input, &thresholds);
    assert!(evaluation.sufficient);
    assert!(evaluation.has_critical_dimension);
    assert_eq!(
        dimension(&evaluation, DimensionId::Wellbeing).category,
        Category::Critical
    );
    assert!(evaluation.score.unwrap() >= 80);
    assert_eq!(evaluation.status, Category::Good);
    // The Critical dimension still produces its recommendation.
    let rec = rule(&evaluation, "wellbeing_break_due").expect("wellbeing rule");
    assert_eq!(rec.severity, Severity::Critical);
}

#[test]
fn rule_a_cpu_sustained_high_boundaries() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.cpu_avg_5m_pct = Some(85.0);
    assert!(rule(&evaluate(&input, &thresholds), "cpu_sustained_high").is_none());
    input.cpu_avg_5m_pct = Some(85.1);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "cpu_sustained_high").expect("rule a");
    assert_eq!(rec.severity, Severity::Warning);
    assert_eq!(rec.dimension, DimensionId::Cpu);
    assert!(rec.facts[0].contains("85.1%"));
    input.cpu_avg_5m_pct = Some(90.1);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        rule(&evaluation, "cpu_sustained_high").map(|rec| rec.severity),
        Some(Severity::Critical)
    );
    input.cpu_avg_5m_pct = None;
    assert!(rule(&evaluate(&input, &thresholds), "cpu_sustained_high").is_none());
}

#[test]
fn rule_b_ram_with_dominant_process() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.ram_used_bytes = Some(8_510_000_000);
    input.ram_total_bytes = Some(10_000_000_000);
    input.top_process = Some(blay_recommendations::TopProcessSummary {
        name: "<script>alert(1)</script>".to_owned(),
        memory_bytes: 2_127_500_000, // exactly 25% of used
    });
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "ram_dominant_process").expect("rule b");
    assert_eq!(rec.severity, Severity::Warning);
    assert!(rec
        .facts
        .iter()
        .any(|fact| fact.contains("<script>alert(1)</script>")));
    assert!(rec.facts.iter().any(|fact| fact.contains("25.0%")));
    assert!(rec.suggestion.to_lowercase().contains("clos"));

    // Below 25% share does not fire.
    input.top_process.as_mut().unwrap().memory_bytes = 2_127_000_000;
    assert!(rule(&evaluate(&input, &thresholds), "ram_dominant_process").is_none());

    // RAM not above 85% does not fire even with a dominant process.
    input.ram_used_bytes = Some(8_500_000_000);
    input.ram_total_bytes = Some(10_000_000_000);
    input.top_process.as_mut().unwrap().memory_bytes = 4_000_000_000;
    assert!(rule(&evaluate(&input, &thresholds), "ram_dominant_process").is_none());

    // At exactly 85% no rule.
    input.ram_used_bytes = Some(85);
    input.ram_total_bytes = Some(100);
    input.top_process.as_mut().unwrap().memory_bytes = 30;
    assert!(rule(&evaluate(&input, &thresholds), "ram_dominant_process").is_none());

    // Missing top process no rule.
    input.ram_used_bytes = Some(96);
    input.ram_total_bytes = Some(100);
    input.top_process = None;
    assert!(rule(&evaluate(&input, &thresholds), "ram_dominant_process").is_none());
}

#[test]
fn rule_c_thermal_advice_never_mentions_fan_or_governor() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.thermal_hottest_c = Some(78.0);
    assert!(rule(&evaluate(&input, &thresholds), "thermal_high").is_none());
    input.thermal_hottest_c = Some(78.1);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "thermal_high").expect("rule c");
    assert_eq!(rec.severity, Severity::Warning);
    let combined =
        format!("{} {} {}", rec.title, rec.facts.join(" "), rec.suggestion).to_lowercase();
    assert!(!combined.contains("fan"));
    assert!(!combined.contains("governor"));
    assert!(combined.contains("vent"));
    input.thermal_hottest_c = Some(88.1);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        rule(&evaluation, "thermal_high").map(|rec| rec.severity),
        Some(Severity::Critical)
    );
    input.thermal_hottest_c = None;
    assert!(rule(&evaluate(&input, &thresholds), "thermal_high").is_none());
}

#[test]
fn rule_d_storage_near_full_manual_only() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.storage_used_bytes = Some(90);
    input.storage_total_bytes = Some(100);
    assert!(rule(&evaluate(&input, &thresholds), "storage_near_full").is_none());
    input.storage_used_bytes = Some(91);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "storage_near_full").expect("rule d");
    assert_eq!(rec.severity, Severity::Warning);
    assert!(
        rec.suggestion.to_lowercase().contains("manual")
            || rec.suggestion.to_lowercase().contains("manually")
    );
    assert!(rec
        .suggestion
        .to_lowercase()
        .contains("nothing is deleted automatically"));
    input.storage_used_bytes = Some(94);
    let evaluation = evaluate(&input, &thresholds);
    assert_eq!(
        rule(&evaluation, "storage_near_full").map(|rec| rec.severity),
        Some(Severity::Critical)
    );
    input.storage_used_bytes = None;
    input.storage_total_bytes = None;
    assert!(rule(&evaluate(&input, &thresholds), "storage_near_full").is_none());
}

#[test]
fn rule_e_battery_information_only() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();

    // Healthy battery does not fire.
    assert!(rule(&evaluate(&input, &thresholds), "battery_info").is_none());

    // Low health (<70) fires Info, 70 exactly does not.
    input.battery_health_pct = Some(70.0);
    assert!(rule(&evaluate(&input, &thresholds), "battery_info").is_none());
    input.battery_health_pct = Some(69.9);
    let rec = rule(&evaluate(&input, &thresholds), "battery_info")
        .expect("rule e health")
        .clone();
    assert_eq!(rec.severity, Severity::Info);
    assert_eq!(rec.dimension, DimensionId::Battery);

    // Low level while not charging (<15).
    input.battery_health_pct = Some(95.0);
    input.battery_level_pct = Some(15.0);
    assert!(rule(&evaluate(&input, &thresholds), "battery_info").is_none());
    input.battery_level_pct = Some(14.9);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "battery_info").expect("rule e level");
    assert_eq!(rec.severity, Severity::Info);

    // Low level while charging is ignored.
    input.battery_charging = Some(true);
    input.battery_level_pct = Some(5.0);
    assert!(rule(&evaluate(&input, &thresholds), "battery_info").is_none());

    // High charge while charging triggers an informational charging-pattern note.
    input.battery_level_pct = Some(90.0);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "battery_info").expect("rule e charging pattern");
    assert_eq!(rec.severity, Severity::Info);
    assert!(rec.facts[0].contains("charging"));

    // Unavailable battery never fires.
    input.battery_health_pct = None;
    input.battery_level_pct = None;
    input.battery_charging = None;
    assert!(rule(&evaluate(&input, &thresholds), "battery_info").is_none());
}

#[test]
fn rule_f_break_due_and_relax_mode() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.wellbeing_break_interval_secs = Some(50 * 60);
    input.wellbeing_active_since_break_secs = Some(65 * 60 - 1);
    assert!(rule(&evaluate(&input, &thresholds), "wellbeing_break_due").is_none());
    input.wellbeing_active_since_break_secs = Some(65 * 60);
    let evaluation = evaluate(&input, &thresholds);
    let rec = rule(&evaluation, "wellbeing_break_due").expect("rule f");
    assert_eq!(rec.severity, Severity::Critical);
    assert!(rec.suggestion.contains("Relax Mode"));
    assert!(rec.facts[0].contains("130.0%"));

    // Unavailable wellbeing never fires.
    input.wellbeing_active_since_break_secs = None;
    assert!(rule(&evaluate(&input, &thresholds), "wellbeing_break_due").is_none());
    input.wellbeing_active_since_break_secs = Some(9999);
    input.wellbeing_break_interval_secs = None;
    assert!(rule(&evaluate(&input, &thresholds), "wellbeing_break_due").is_none());
}

#[test]
fn no_recommendations_for_unavailable_dimensions() {
    let thresholds = Thresholds::default();
    let input = EvalInput::default();
    let evaluation = evaluate(&input, &thresholds);
    assert!(evaluation.recommendations.is_empty());
}

#[test]
fn deterministic_and_serializable() {
    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.top_process = Some(blay_recommendations::TopProcessSummary {
        name: "browser".to_owned(),
        memory_bytes: 7_000_000_000,
    });
    input.ram_used_bytes = Some(8_000_000_000);
    let first = evaluate(&input, &thresholds);
    let second = evaluate(&input, &thresholds);
    assert_eq!(first, second);
    assert_eq!(first.ruleset_version, 1);
    assert_eq!(first.disclaimer, DISCLAIMER);
    assert_eq!(DISCLAIMER, "Indicative — not a hardware diagnostic");
    assert_eq!(
        dimension(&first, DimensionId::Ram).raw_unit,
        Some(MetricUnit::Percent)
    );

    let json = serde_json::to_value(&first).unwrap();
    assert_eq!(json["rulesetVersion"], 1);
    assert_eq!(json["coveragePct"], 100);
    assert_eq!(json["disclaimer"], DISCLAIMER);
    assert!(json["dimensions"].is_array());
    let first_dim = &json["dimensions"][0];
    assert_eq!(first_dim["dimension"], "cpu");
    assert_eq!(first_dim["effectiveWeight"], 20);
    assert!(first_dim.get("baseWeight").is_some());
    assert!(first_dim.get("reason").is_some());
    assert!(json["recommendations"].is_array());
}

#[test]
fn configurable_thresholds_change_classification() {
    let thresholds = Thresholds::default();
    let input = healthy_input();
    assert_eq!(
        dimension(&evaluate(&input, &thresholds), DimensionId::Thermal).category,
        Category::Good
    );
    let mut stricter = thresholds;
    stricter.thermal.good_max = 40.0;
    let evaluation = evaluate(&input, &stricter);
    assert_ne!(
        dimension(&evaluation, DimensionId::Thermal).category,
        Category::Good
    );
    assert_eq!(evaluation.ruleset_version, RULESET_VERSION);
}

#[test]
fn invalid_thresholds_fall_back_to_documented_defaults() {
    let mut broken = Thresholds::default();
    broken.cpu.good_max = f64::NAN;
    broken.cpu.normal_max = 10.0;
    let evaluation = evaluate(&healthy_input(), &broken);
    assert_eq!(
        evaluation,
        evaluate(&healthy_input(), &Thresholds::default())
    );
}

#[test]
fn critical_notification_rate_limit_is_15_minutes_per_rule() {
    let now = 1_000_000;
    assert!(critical_notification_allowed(now, None));
    assert!(critical_notification_allowed(now, Some(now - 900)));
    assert!(!critical_notification_allowed(now, Some(now - 899)));
    assert!(!critical_notification_allowed(now, Some(now)));

    let thresholds = Thresholds::default();
    let mut input = healthy_input();
    input.thermal_hottest_c = Some(95.0);
    input.storage_used_bytes = Some(98);
    input.storage_total_bytes = Some(100);
    let evaluation = evaluate(&input, &thresholds);
    assert!(
        evaluation
            .recommendations
            .iter()
            .filter(|rec| rec.severity == Severity::Critical)
            .count()
            >= 2
    );

    let none_notified = notifiable_criticals(&evaluation, now, |_| None);
    assert_eq!(none_notified.len(), 2);

    // One rule notified 5 minutes ago, the other 16 minutes ago.
    let filtered = notifiable_criticals(&evaluation, now, |id| match id {
        "thermal_high" => Some(now - 300),
        "storage_near_full" => Some(now - 960),
        _ => None,
    });
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "storage_near_full");

    // Non-critical recommendations are never notifiable.
    let mut warning_input = healthy_input();
    warning_input.thermal_hottest_c = Some(80.0);
    warning_input.cpu_avg_5m_pct = Some(86.0);
    let evaluation = evaluate(&warning_input, &thresholds);
    assert!(!evaluation.recommendations.is_empty());
    assert!(notifiable_criticals(&evaluation, now, |_| None).is_empty());
}
