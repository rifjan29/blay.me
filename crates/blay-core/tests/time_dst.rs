//! Explicit local-time/DST regression tests (AC-WELL-02, WELL-05, DATA-12).
//!
//! Lives in its own integration-test binary so changing the process `TZ`
//! cannot race unit tests in other threads.

#[cfg(unix)]
#[test]
fn dst_days_are_23_and_25_hours_and_timezone_change_preserves_timestamps() {
    use blay_core::time::local_day_bounds;
    use chrono::{DateTime, Local, TimeZone};

    // POSIX TZ rules equivalent to America/New_York in 2026:
    // DST starts 2026-03-08 02:00 and ends 2026-11-01 02:00.
    std::env::set_var("TZ", "EST5EDT,M3.2.0/2,M11.1.0/2");

    let spring_start = Local
        .with_ymd_and_hms(2026, 3, 8, 0, 0, 0)
        .single()
        .expect("spring day local midnight");
    let (spring_key, spring_lo, spring_hi) = local_day_bounds(spring_start.timestamp());
    assert_eq!(spring_key, "2026-03-08");
    assert_eq!(spring_lo, spring_start.timestamp());
    assert_eq!(spring_hi - spring_lo, 82_800, "spring-forward day is 23 h");
    assert_eq!(local_day_bounds(spring_hi - 1).0, "2026-03-08");
    assert_eq!(local_day_bounds(spring_hi).0, "2026-03-09");

    let fall_start = Local
        .with_ymd_and_hms(2026, 11, 1, 0, 0, 0)
        .single()
        .expect("fall day local midnight");
    let (fall_key, fall_lo, fall_hi) = local_day_bounds(fall_start.timestamp());
    assert_eq!(fall_key, "2026-11-01");
    assert_eq!(fall_lo, fall_start.timestamp());
    assert_eq!(fall_hi - fall_lo, 90_000, "fall-back day is 25 h");
    assert_eq!(local_day_bounds(fall_hi - 1).0, "2026-11-01");
    assert_eq!(local_day_bounds(fall_hi).0, "2026-11-02");

    // A mid-day instant is still inside the same local day on both sides of
    // the DST transition.
    let around_fall = DateTime::parse_from_rfc3339("2026-11-01T05:30:00Z")
        .unwrap()
        .timestamp();
    let (key, lo, hi) = local_day_bounds(around_fall);
    assert_eq!(key, "2026-11-01");
    assert!(lo <= around_fall && around_fall < hi);

    // Same UTC instant after the local timezone changes maps to a different
    // local calendar day, but bounds remain valid and never overlap falsely.
    let instant = DateTime::parse_from_rfc3339("2026-11-02T04:30:00Z")
        .unwrap()
        .timestamp();
    let (ny_key, ny_lo, ny_hi) = local_day_bounds(instant);
    assert_eq!(ny_key, "2026-11-01");
    assert!(ny_lo <= instant && instant < ny_hi);

    // chrono caches the process TZ for up to one second; a real timezone
    // change is observed after that window.
    std::thread::sleep(std::time::Duration::from_millis(1_050));
    std::env::set_var("TZ", "CET-1CEST,M3.5.0/2,M10.5.0/3");
    let (berlin_key, berlin_lo, berlin_hi) = local_day_bounds(instant);
    assert_eq!(berlin_key, "2026-11-02");
    assert!(berlin_lo <= instant && instant < berlin_hi);
    assert_ne!(ny_key, berlin_key);
}
