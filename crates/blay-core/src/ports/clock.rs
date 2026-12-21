/// Wall-clock time as Unix seconds. Engines take this port so tests can use a
/// deterministic fake clock.
pub trait Clock: Send + Sync {
    fn unix_now(&self) -> i64;
}

/// Monotonic milliseconds (since an arbitrary fixed origin) used for duration
/// accounting so wall-clock jumps (NTP/DST/timezone) never distort totals.
pub trait MonotonicClock: Send + Sync {
    fn monotonic_ms(&self) -> u64;
}

/// Process-local monotonic clock backed by `std::time::Instant`.
#[derive(Debug)]
pub struct StdMonotonicClock {
    origin: std::time::Instant,
}

impl StdMonotonicClock {
    pub fn new() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}

impl Default for StdMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for StdMonotonicClock {
    fn monotonic_ms(&self) -> u64 {
        let millis = self.origin.elapsed().as_millis();
        u64::try_from(millis).unwrap_or(u64::MAX)
    }
}
