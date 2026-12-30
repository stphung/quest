//! The departure: five authored scenes that end Act I. The player watches
//! them from the Vessel screen once the Vessel is ready, and can watch them
//! again at any time. Enter moves to the next scene and Esc leaves.
//!
//! Content is authored here, not derived from state: the departure always
//! plays the same five beats regardless of how the player got here.

/// How many beats the departure has. Beats are 1-indexed in [`Departure`].
pub const BEAT_COUNT: u8 = 5;

/// One beat's authored text, keyed by its 1-indexed beat number.
pub struct Beat {
    pub heading: &'static str,
    pub lines: &'static [&'static str],
}

const BEATS: [Beat; BEAT_COUNT as usize] = [
    Beat {
        heading: "Farewell",
        lines: &[
            "The Origin Thread has spoken.",
            "This branch of Yggdrasil is dying.",
            "Everything you built was preparation for this moment.",
        ],
    },
    Beat {
        heading: "Unweaving",
        lines: &[
            "The Loom unweaves itself.",
            "Twenty-eight patterns unspool into something new.",
            "Woven fate becomes woven hull.",
        ],
    },
    Beat {
        heading: "Construction",
        lines: &[
            "Reality folds. The Deep's roots become a keel.",
            "Haven's stones become ballast. The forge becomes an engine.",
            "A vessel takes shape from everything you were.",
        ],
    },
    Beat {
        heading: "Launch",
        lines: &[
            "A signal from 10,000 light-years away.",
            "A living branch. The last hope of a dying tree.",
            "",
            "The Vessel launches into the void.",
        ],
    },
    Beat {
        heading: "Void",
        lines: &[
            "         \u{00b7}  \u{00b7}",
            "   \u{00b7}          \u{00b7}    \u{00b7}",
            "\u{00b7}  \u{00b7}    \u{2571}\u{2550}\u{2550}\u{2550}\u{2572}",
            "       \u{2571} \u{25c6}\u{25c6}\u{25c6} \u{2572}    \u{00b7}",
            "\u{00b7}     \u{2571}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2572}        \u{00b7}",
            "     \u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}    \u{00b7}",
            "\u{00b7}        \u{2551}\u{2551}\u{2551}\u{2551}          \u{00b7}",
            "     \u{00b7}        \u{00b7}  \u{00b7}",
        ],
    },
];

/// One beat's content by 1-indexed beat number (1..=`BEAT_COUNT`). Panics on
/// an out-of-range beat — callers must keep `beat` clamped to the range.
pub fn beat(n: u8) -> &'static Beat {
    &BEATS[(n - 1) as usize]
}

/// A departure being watched (not saved — one that is interrupted simply
/// starts at its first beat the next time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Departure {
    pub beat: u8,
    /// UI-clock millis (`ui::clock::now_millis()`) when the current beat was
    /// entered — the caller stamps this on creation and after every
    /// `advance()`. Rendering derives each beat's animation phase from
    /// `now_millis() - beat_started_ms`, so this struct stays decoupled from
    /// the UI clock module itself.
    pub beat_started_ms: u128,
}

impl Departure {
    /// A departure at its first beat, entered at `now_ms` on the UI clock.
    pub fn starting_at(now_ms: u128) -> Self {
        Self {
            beat: 1,
            beat_started_ms: now_ms,
        }
    }

    /// Move to the next beat, entered at `now_ms`. Returns `true` once the
    /// final beat has already been read: the departure is over, and the
    /// caller records that it was seen.
    pub fn advance(&mut self, now_ms: u128) -> bool {
        if self.beat >= BEAT_COUNT {
            true
        } else {
            self.beat += 1;
            self.beat_started_ms = now_ms;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_beat_has_content() {
        for n in 1..=BEAT_COUNT {
            let b = beat(n);
            assert!(!b.heading.is_empty());
            assert!(!b.lines.is_empty());
        }
    }

    #[test]
    fn advancing_walks_all_five_beats_then_finishes() {
        let mut d = Departure::starting_at(100);
        assert_eq!((d.beat, d.beat_started_ms), (1, 100));
        for expected in 2..=BEAT_COUNT {
            let now = 100 + u128::from(expected);
            assert!(!d.advance(now), "not done until the final beat is read");
            assert_eq!((d.beat, d.beat_started_ms), (expected, now));
        }
        assert!(d.advance(999), "the final Enter finishes the departure");
        assert_eq!(d.beat, BEAT_COUNT, "the beat counter does not overrun");
    }
}
