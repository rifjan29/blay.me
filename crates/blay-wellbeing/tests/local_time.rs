//! Engine-level local-time tests: credited screen time uses monotonic
//! milliseconds and is neither doubled nor lost across a DST fall-back day or
//! a local timezone change (AC-WELL-02).

#[cfg(unix)]
#[test]
fn credited_active_time_survives_dst_fallback_and_timezone_change() {
    use blay_core::model::wellbeing::WellbeingConfig;
    use blay_core::time::local_day_bounds;
    use blay_wellbeing::{Observation, StepInput, WellbeingEngine};
    use chrono::{Local, TimeZone};

    let active = Observation {
        tracking_enabled: true,
        locked: Some(false),
        idle_seconds: Some(0),
        suspended: false,
    };
    let locked = Observation {
        locked: Some(true),
        ..active
    };

    // POSIX TZ rules equivalent to America/New_York in 2026.
    std::env::set_var("TZ", "EST5EDT,M3.2.0/2,M11.1.0/2");

    // 1) Run continuously for 3 hours across the 25-hour fall-back day
    //    (2026-11-01) covering the 02:00 -> 01:00 repeated hour.
    let day_start = Local
        .with_ymd_and_hms(2026, 11, 1, 0, 0, 0)
        .single()
        .expect("fall-back local midnight")
        .timestamp();
    let (day_key, lo, hi) = local_day_bounds(day_start);
    assert_eq!(day_key, "2026-11-01");
    assert_eq!(hi - lo, 90_000);

    let mut engine = WellbeingEngine::new(WellbeingConfig::default());
    let mut credited_ms = 0_i64;
    let mut last = None;
    let ticks = 3 * 3_600 / 5; // 2160 five-second ticks = 3 h
    for step in 0..=ticks {
        let mono_ms = step * 5_000;
        let wall_secs = day_start + (mono_ms / 1_000) as i64;
        let outcome = engine.step(StepInput::new(mono_ms, wall_secs, active));
        credited_ms += outcome.active_delta_ms;
        last = Some((mono_ms, wall_secs, outcome));
    }
    assert_eq!(credited_ms, 3 * 3_600 * 1_000);
    let (last_mono, last_wall, last_outcome) = last.unwrap();
    assert!(last_outcome.updates.iter().all(|update| {
        update
            .pieces
            .iter()
            .all(|piece| piece.day_key == "2026-11-01")
    }));

    // Locking closes the segment; the final piece accounts for exactly the
    // monotonic duration (3 h + the final 5 s tick) on the same local day.
    let closed = engine.step(StepInput::new(last_mono + 5_000, last_wall + 5, locked));
    let final_update = closed
        .updates
        .iter()
        .find(|update| update.final_closed)
        .expect("final update on lock");
    assert_eq!(final_update.pieces.len(), 1);
    assert_eq!(final_update.pieces[0].day_key, "2026-11-01");
    assert_eq!(final_update.pieces[0].duration_s, 3 * 3_600 + 5);

    // 2) Change the local timezone mid-session (same UTC instant, different
    //    local date). Duration stays monotonic and is flushed once under the
    //    timezone in effect at flush time.
    let instant = chrono::DateTime::parse_from_rfc3339("2026-12-21T04:59:30Z")
        .unwrap()
        .timestamp();
    assert_eq!(local_day_bounds(instant).0, "2026-12-20");

    let mut engine = WellbeingEngine::new(WellbeingConfig::default());
    let first = engine.step(StepInput::new(0, instant, active));
    assert!(first.updates.is_empty());
    let mut total_delta = first.active_delta_ms;
    for step in 1..=5 {
        let outcome = engine.step(StepInput::new(
            step * 5_000,
            instant + step as i64 * 5,
            active,
        ));
        total_delta += outcome.active_delta_ms;
    }
    assert_eq!(total_delta, 25_000);

    // chrono caches the process TZ for up to one second; a real timezone
    // change is observed after that window.
    std::thread::sleep(std::time::Duration::from_millis(1_050));
    std::env::set_var("TZ", "CET-1CEST,M3.5.0/2,M10.5.0/3");
    assert_eq!(local_day_bounds(instant).0, "2026-12-21");
    let closed = engine.step(StepInput::new(30_000, instant + 30, locked));
    total_delta += closed.active_delta_ms;
    assert_eq!(
        total_delta, 30_000,
        "wall-clock timezone jump never credits time"
    );
    let final_update = closed
        .updates
        .iter()
        .find(|update| update.final_closed)
        .expect("final update after timezone change");
    assert_eq!(final_update.pieces.len(), 1);
    assert_eq!(final_update.pieces[0].duration_s, 30);
    assert_eq!(final_update.pieces[0].day_key, "2026-12-21");
    assert_eq!(final_update.pieces[0].started_at, instant);
    assert_eq!(final_update.pieces[0].ended_at, instant + 30);
}
