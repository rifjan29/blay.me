use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone};

use crate::ports::Clock;

/// Production clock backed by the operating system wall clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn unix_now(&self) -> i64 {
        unix_now()
    }
}

/// Seconds since the Unix epoch, saturating instead of panicking if the host
/// clock is set before 1970.
pub fn unix_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
        Err(_) => 0,
    }
}

fn local_midnight(date: NaiveDate) -> Option<i64> {
    let naive = date.and_hms_opt(0, 0, 0)?;
    // `earliest` handles zones where midnight is skipped by DST; `latest`
    // handles repeated midnights.
    Local
        .from_local_datetime(&naive)
        .earliest()
        .or_else(|| Local.from_local_datetime(&naive).latest())
        .map(|date_time| date_time.timestamp())
}

/// Local calendar date (`YYYY-MM-DD`) and the UTC-second bounds `[start, end)`
/// of that local day. Uses the OS timezone so DST transitions yield 23- or
/// 25-hour days rather than invented 24-hour buckets.
pub fn local_day_bounds(ts: i64) -> (String, i64, i64) {
    let Some(utc) = DateTime::from_timestamp(ts, 0) else {
        return ("1970-01-01".to_owned(), 0, 86_400);
    };
    let date = utc.with_timezone(&Local).date_naive();
    let day_key = format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day());
    let start = local_midnight(date).unwrap_or(ts);
    let end = date
        .succ_opt()
        .and_then(local_midnight)
        .unwrap_or(start.saturating_add(86_400));
    (day_key, start, end.max(start.saturating_add(1)))
}

/// Local `YYYY-MM-DD` key for a timestamp.
pub fn local_day_key(ts: i64) -> String {
    local_day_bounds(ts).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_now_is_after_2020() {
        assert!(unix_now() > 1_577_836_800);
    }

    #[test]
    fn local_day_bounds_are_well_formed_and_contain_the_timestamp() {
        for ts in [0_i64, 1_700_000_000, 1_767_225_600, 4_102_444_800] {
            let (key, start, end) = local_day_bounds(ts);
            assert_eq!(key.len(), 10);
            assert_eq!(&key[4..5], "-");
            assert_eq!(&key[7..8], "-");
            assert!(start <= ts || ts == 0, "start {start} must be <= {ts}");
            assert!(ts < end, "end {end} must be after {ts}");
            // Local days are 23, 24, or 25 hours long around DST changes.
            let length = end - start;
            assert!(
                (82_800..=90_000).contains(&length),
                "unexpected local day length {length} for {key}"
            );
        }
    }

    #[test]
    fn day_bounds_midnight_is_stable_for_the_same_day() {
        let (key, start, end) = local_day_bounds(1_767_225_600);
        let (other_key, other_start, other_end) = local_day_bounds(start);
        assert_eq!(key, other_key);
        assert_eq!((start, end), (other_start, other_end));
        assert_eq!(local_day_bounds(end - 1).0, key);
        assert_ne!(local_day_bounds(end).0, key);
    }

    #[test]
    fn local_day_key_matches_bounds_key() {
        let ts = 1_767_000_123;
        assert_eq!(local_day_key(ts), local_day_bounds(ts).0);
    }
}
