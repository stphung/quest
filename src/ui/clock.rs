//! UI animation clock.
//!
//! Every wall-clock read in the UI layer goes through this module so that
//! snapshot tests can freeze time and render byte-identical frames. Spinners,
//! pulses, blink phases, and countdowns all derive from these functions —
//! never call `SystemTime::now()` / `Utc::now()` directly from rendering
//! code.

use chrono::{DateTime, Utc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(test)]
thread_local! {
    static FROZEN_MILLIS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn frozen() -> Option<u64> {
    FROZEN_MILLIS.with(|c| c.get())
}

/// Milliseconds since the UNIX epoch. Drives spinner frames, pulse phases,
/// and blink cycles.
pub fn now_millis() -> u128 {
    #[cfg(test)]
    if let Some(ms) = frozen() {
        return ms as u128;
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

/// Seconds since the UNIX epoch. Drives countdown displays that compare
/// against stored timestamps.
pub fn now_secs() -> i64 {
    (now_millis() / 1000) as i64
}

/// Current UTC time. Drives daily-rotation countdowns and mission timers.
pub fn now_utc() -> DateTime<Utc> {
    #[cfg(test)]
    if let Some(ms) = frozen() {
        if let Some(dt) = DateTime::from_timestamp_millis(ms as i64) {
            return dt;
        }
    }
    Utc::now()
}

/// Current `Instant`. State that a screen shows for a while records its start
/// as one; compare it with [`elapsed`], not with `Instant::elapsed`.
pub fn now_instant() -> Instant {
    #[cfg(test)]
    if let Some(ms) = frozen() {
        // An `Instant` has no epoch, so frozen ones all count from this one.
        static BASE: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        return *BASE.get_or_init(Instant::now) + Duration::from_millis(ms);
    }
    Instant::now()
}

/// Time since `start`. Drives what a screen shows only for, or only after, a
/// while: the save status and the last hint of a minigame.
pub fn elapsed(start: Instant) -> Duration {
    now_instant().saturating_duration_since(start)
}

/// Freezes the UI clock on the current thread for the lifetime of the
/// returned guard. Rendering the same state twice under a frozen clock
/// produces identical frames — the foundation of the snapshot tests.
#[cfg(test)]
pub fn freeze_at_millis(ms: u64) -> FrozenClockGuard {
    FROZEN_MILLIS.with(|c| c.set(Some(ms)));
    FrozenClockGuard
}

#[cfg(test)]
pub struct FrozenClockGuard;

#[cfg(test)]
impl Drop for FrozenClockGuard {
    fn drop(&mut self) {
        FROZEN_MILLIS.with(|c| c.set(None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_freeze_pins_all_clock_reads() {
        let _guard = freeze_at_millis(1_750_000_000_123);
        assert_eq!(now_millis(), 1_750_000_000_123);
        assert_eq!(now_secs(), 1_750_000_000);
        assert_eq!(now_utc().timestamp_millis(), 1_750_000_000_123);
    }

    #[test]
    fn test_freeze_pins_instants() {
        let start = {
            let _guard = freeze_at_millis(1_750_000_000_000);
            assert_eq!(elapsed(now_instant()), Duration::ZERO);
            now_instant()
        };
        let _guard = freeze_at_millis(1_750_000_000_700);
        assert_eq!(elapsed(start), Duration::from_millis(700));
    }

    #[test]
    fn test_clock_thaws_when_guard_drops() {
        {
            let _guard = freeze_at_millis(1000);
            assert_eq!(now_millis(), 1000);
        }
        // A thawed clock reads real time again, far past the frozen value.
        assert!(now_millis() > 1_000_000);
    }
}
