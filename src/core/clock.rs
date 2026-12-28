//! The real-world clock, and the only file that uses the date library (`jiff`).
//!
//! - [`now_secs`] and [`now_millis`] give the current time as a number.
//! - [`UtcTime`] is a moment that is stored in saves or compared with another
//!   one. Its JSON form is fixed: older versions of the game have to read it.
//! - Days start at midnight UTC, wherever the player is. Local time is only
//!   for showing a time and for naming backups.
//!
//! Code that draws the screen reads `ui::clock` instead, which is built on
//! this and which tests can stop.

use jiff::tz::TimeZone;
use jiff::{civil, Timestamp};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::str::FromStr;
use std::time::SystemTime;

pub use jiff::SignedDuration;

const SECS_PER_DAY: i64 = 86_400;

/// 1970-01-01 as a day number, when 0001-01-01 is day 1.
const UNIX_EPOCH_DAY: i64 = 719_163;

/// Seconds since the UNIX epoch.
pub fn now_secs() -> i64 {
    UtcTime::now().as_secs()
}

/// Milliseconds since the UNIX epoch.
pub fn now_millis() -> u64 {
    UtcTime::now().as_millis().max(0) as u64
}

/// A moment in time, to the nanosecond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcTime(Timestamp);

impl UtcTime {
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// `None` if the time is outside the years -9999 to 9999.
    pub fn from_secs(secs: i64) -> Option<Self> {
        Timestamp::from_second(secs).ok().map(Self)
    }

    /// `None` if the time is outside the years -9999 to 9999.
    #[allow(dead_code)] // only tests need it
    pub fn from_millis(millis: i64) -> Option<Self> {
        Timestamp::from_millisecond(millis).ok().map(Self)
    }

    /// The moment a file was written, for example. `None` if the time is
    /// outside the years -9999 to 9999.
    pub fn from_system(time: SystemTime) -> Option<Self> {
        Timestamp::try_from(time).ok().map(Self)
    }

    /// Midnight UTC at the start of a day written as `YYYY-MM-DD`.
    pub fn from_date(date: &str) -> Option<Self> {
        let midnight = civil::Date::strptime("%Y-%m-%d", date).ok()?.at(0, 0, 0, 0);
        let zoned = midnight.to_zoned_datetime(TimeZone::UTC).ok()?;
        Some(Self(zoned.timestamp()))
    }

    /// Whole seconds since the UNIX epoch, rounded down.
    pub fn as_secs(self) -> i64 {
        self.0.as_nanosecond().div_euclid(1_000_000_000) as i64
    }

    /// Whole milliseconds since the UNIX epoch, rounded down.
    pub fn as_millis(self) -> i64 {
        self.0.as_nanosecond().div_euclid(1_000_000) as i64
    }

    /// The UTC day, counted from 0001-01-01 as day 1. The daily sigils are
    /// drawn with this number, so changing it changes what players are offered.
    pub fn day_number(self) -> i32 {
        (self.as_secs().div_euclid(SECS_PER_DAY) + UNIX_EPOCH_DAY) as i32
    }

    /// The midnight UTC that ends this day. At midnight, that is a day later.
    pub fn next_midnight(self) -> Self {
        let today = self.as_secs().div_euclid(SECS_PER_DAY);
        Self::from_secs((today + 1) * SECS_PER_DAY)
            .unwrap_or_else(|| self + SignedDuration::from_hours(24))
    }

    /// Formats the time in UTC, with `strftime` codes such as `%Y-%m-%d`.
    #[allow(dead_code)]
    pub fn format_utc(self, format: &str) -> String {
        self.format_in(TimeZone::UTC, format)
    }

    /// Formats the time in the player's own time zone.
    pub fn format_local(self, format: &str) -> String {
        self.format_in(TimeZone::system(), format)
    }

    fn format_in(self, zone: TimeZone, format: &str) -> String {
        self.0.to_zoned_datetime(zone).strftime(format).to_string()
    }
}

/// The form saves use: `2024-03-10T08:00:00Z`, with a fraction of 3, 6 or 9
/// digits if there is one.
impl fmt::Display for UtcTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nanos = self.0.as_nanosecond().rem_euclid(1_000_000_000);
        let digits = match nanos {
            0 => return write!(f, "{:.0}", self.0),
            n if n % 1_000_000 == 0 => 3,
            n if n % 1_000 == 0 => 6,
            _ => 9,
        };
        write!(f, "{:.digits$}", self.0)
    }
}

impl FromStr for UtcTime {
    type Err = jiff::Error;

    /// Reads a time with an offset from UTC (RFC 3339).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

impl Serialize for UtcTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for UtcTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Owned, because a reader can't always lend the text (serde_json::Value).
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl Add<SignedDuration> for UtcTime {
    type Output = Self;
    fn add(self, duration: SignedDuration) -> Self {
        Self(self.0 + duration)
    }
}

impl AddAssign<SignedDuration> for UtcTime {
    fn add_assign(&mut self, duration: SignedDuration) {
        *self = *self + duration;
    }
}

impl Sub<SignedDuration> for UtcTime {
    type Output = Self;
    fn sub(self, duration: SignedDuration) -> Self {
        Self(self.0 - duration)
    }
}

impl SubAssign<SignedDuration> for UtcTime {
    fn sub_assign(&mut self, duration: SignedDuration) {
        *self = *self - duration;
    }
}

impl Sub for UtcTime {
    type Output = SignedDuration;
    fn sub(self, earlier: Self) -> SignedDuration {
        self.0.duration_since(earlier.0)
    }
}

/// The expected values were recorded from `chrono`, which the game used until
/// December 2026. Saves, backups and the daily rotation depend on them.
#[cfg(test)]
mod tests {
    use super::*;

    fn time(text: &str) -> UtcTime {
        text.parse().unwrap()
    }

    fn at(secs: i64, nanos: i64) -> UtcTime {
        UtcTime::from_secs(secs).unwrap() + SignedDuration::from_nanos(nanos)
    }

    #[test]
    fn written_like_chrono_wrote_it() {
        for (secs, nanos, text) in [
            (1_710_057_600, 0, "2024-03-10T08:00:00Z"),
            (1_710_057_600, 1, "2024-03-10T08:00:00.000000001Z"),
            (1_710_057_600, 120_000_000, "2024-03-10T08:00:00.120Z"),
            (1_710_057_600, 123_000_000, "2024-03-10T08:00:00.123Z"),
            (1_710_057_600, 123_450_000, "2024-03-10T08:00:00.123450Z"),
            (1_710_057_600, 123_456_000, "2024-03-10T08:00:00.123456Z"),
            (1_710_057_600, 123_456_700, "2024-03-10T08:00:00.123456700Z"),
            (1_710_057_600, 123_456_789, "2024-03-10T08:00:00.123456789Z"),
            (0, 0, "1970-01-01T00:00:00Z"),
            (-1, 500_000_000, "1969-12-31T23:59:59.500Z"),
        ] {
            let json = format!("\"{text}\"");
            let moment = at(secs, nanos);
            assert_eq!(serde_json::to_string(&moment).unwrap(), json);
            assert_eq!(serde_json::from_str::<UtcTime>(&json).unwrap(), moment);
            assert_eq!(moment.as_secs(), secs, "{text}");
            assert_eq!(moment.as_millis(), secs * 1000 + nanos / 1_000_000);
        }
    }

    #[test]
    fn reads_the_time_of_a_file() {
        use std::time::{Duration, UNIX_EPOCH};
        let after = UNIX_EPOCH + Duration::from_nanos(1_710_057_600_123_456_789);
        let before = UNIX_EPOCH - Duration::from_micros(1_500);
        for (file, text, millis) in [
            (after, "2024-03-10T08:00:00.123456789Z", 1_710_057_600_123),
            (before, "1969-12-31T23:59:59.998500Z", -2),
        ] {
            let moment = UtcTime::from_system(file).unwrap();
            assert_eq!((moment, moment.as_millis()), (time(text), millis));
        }
    }

    #[test]
    fn reads_other_spellings_of_a_time() {
        for text in [
            "2024-03-10T08:00:00z",
            "2024-03-10 08:00:00Z",
            "2024-03-10T08:00:00+00:00",
            "2024-03-10T10:30:00+02:30",
        ] {
            assert_eq!(time(text), time("2024-03-10T08:00:00Z"), "{text}");
        }
        for text in ["", "garbage", "2024-03-10", "2024-03-10T08:00:00"] {
            assert!(text.parse::<UtcTime>().is_err(), "{text}");
        }
    }

    #[test]
    fn days_start_at_midnight_utc() {
        // The US changed its clocks on 2024-03-10 and 2024-11-03.
        for (text, day, next_midnight) in [
            ("1969-12-31T23:59:59Z", 719_162, 0),
            ("2024-02-28T12:00:00Z", 738_944, 1_709_164_800),
            ("2024-03-10T06:59:59.999Z", 738_955, 1_710_115_200),
            ("2024-03-10T07:00:00Z", 738_955, 1_710_115_200),
            ("2024-03-10T23:59:59.999999999Z", 738_955, 1_710_115_200),
            ("2024-03-11T00:00:00Z", 738_956, 1_710_201_600),
            ("2024-11-03T05:59:59Z", 739_193, 1_730_678_400),
            ("2024-11-03T06:00:00Z", 739_193, 1_730_678_400),
            ("2024-11-03T23:59:59Z", 739_193, 1_730_678_400),
            ("2024-11-04T00:00:00Z", 739_194, 1_730_764_800),
            ("2024-12-31T23:59:59Z", 739_251, 1_735_689_600),
        ] {
            assert_eq!(time(text).day_number(), day, "{text}");
            assert_eq!(time(text).next_midnight(), at(next_midnight, 0), "{text}");
        }
    }

    #[test]
    fn shown_like_chrono_showed_it() {
        // New York's rules, spelled out so no time zone files are needed.
        let new_york = TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
        for (secs, utc, vault, saved, update_backup, cloud_backup) in [
            (
                1_710_053_999, // the last second before the clocks go forward
                "2024-03-10 06:59",
                "Mar 10, 2024   1:59 AM",
                "1:59 AM",
                "2024-03-10_015959",
                "20240310-0159",
            ),
            (
                1_710_054_000,
                "2024-03-10 07:00",
                "Mar 10, 2024   3:00 AM",
                "3:00 AM",
                "2024-03-10_030000",
                "20240310-0300",
            ),
            (
                1_730_613_599, // the last second before the clocks go back
                "2024-11-03 05:59",
                "Nov 03, 2024   1:59 AM",
                "1:59 AM",
                "2024-11-03_015959",
                "20241103-0159",
            ),
            (
                1_730_613_600,
                "2024-11-03 06:00",
                "Nov 03, 2024   1:00 AM",
                "1:00 AM",
                "2024-11-03_010000",
                "20241103-0100",
            ),
            (
                1_751_000_000,
                "2025-06-27 04:53",
                "Jun 27, 2025  12:53 AM",
                "12:53 AM",
                "2025-06-27_005320",
                "20250627-0053",
            ),
        ] {
            let moment = at(secs, 0);
            let local = |format| moment.format_in(new_york.clone(), format);
            assert_eq!(moment.format_utc("%Y-%m-%d %H:%M"), utc);
            assert_eq!(local("%b %d, %Y  %l:%M %p"), vault);
            assert_eq!(local("%-I:%M %p"), saved);
            assert_eq!(local("%Y-%m-%d_%H%M%S"), update_backup);
            assert_eq!(local("%Y%m%d-%H%M"), cloud_backup);
        }
    }

    #[test]
    fn reads_a_date_as_midnight_utc() {
        let midnight = time("2026-12-24T00:00:00Z");
        assert_eq!(UtcTime::from_date("2026-12-24"), Some(midnight));
        assert_eq!(UtcTime::from_date("2026-13-01"), None);
        assert_eq!(UtcTime::from_date("dev"), None);
    }

    #[test]
    fn time_between_moments_is_cut_to_whole_units() {
        let start = time("2024-03-10T08:00:00Z");
        let gap = SignedDuration::from_millis(3_599_900);
        assert_eq!((start + gap - start).as_secs(), 3599);
        assert_eq!((start - gap - start).as_secs(), -3599);
        assert_eq!((start + gap - start).as_mins(), 59);
        assert_eq!((start + gap - start).as_hours(), 0);
    }
}
