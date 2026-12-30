//! The Vessel — where Act I ends.
//!
//! The first Zone 50 final-boss kill records a signal from a living branch of
//! Yggdrasil. Once the hero also holds 250,000 Prestige Ranks, the Vessel is
//! ready and its departure can be watched, as often as the player likes.
//! Watching spends nothing and the hero stays docked, so Act I plays on.
//! See `openspec/specs/vessel/spec.md`.

pub mod departure;

use crate::core::game_state::GameState;

/// Prestige Ranks the hero must hold for the Vessel to be ready. Watching the
/// departure spends none of them.
pub const LAUNCH_PR_COST: u64 = 250_000;

/// Woven Patterns the account needs for the Vessel to be ready (the complete
/// Loom becomes the hull).
pub const LAUNCH_REQUIRED_PATTERNS: usize = 28;

/// Ascension level the hero needs for the Vessel to be ready.
pub const LAUNCH_REQUIRED_ASCENSION: u32 = 10;

/// Seconds of play time between atmospheric ticker whispers.
pub const WHISPER_INTERVAL_SECONDS: u64 = 60;

/// Atmospheric ticker messages shown after the signal is discovered.
pub const VESSEL_WHISPERS: [&str; 5] = [
    "The Loom trembles. Something distant answers.",
    "A signal pulses from beyond the branches.",
    "The Origin Thread frays. The roots grow cold.",
    "The weave resonates with something far away.",
    "Yggdrasil shudders. A beacon calls.",
];

/// Returns the whisper for a given rotation index (wraps).
pub fn whisper_message(index: u64) -> &'static str {
    VESSEL_WHISPERS[(index as usize) % VESSEL_WHISPERS.len()]
}

/// True when the Vessel is ready: the signal has been discovered (which
/// implies Zone 50 was cleared), Ascension X is reached, all 28 Woven
/// Patterns are complete, and the hero holds the full 250,000 ranks.
pub fn can_launch(state: &GameState, completed_patterns: usize) -> bool {
    state.vessel_signal_discovered
        && state.ascension_level >= LAUNCH_REQUIRED_ASCENSION
        && completed_patterns >= LAUNCH_REQUIRED_PATTERNS
        && state.prestige_rank >= LAUNCH_PR_COST
}

/// True when this hero may watch the departure: the Vessel is ready, or the
/// hero has already watched it. Once watched it stays available, whatever the
/// hero spends later.
pub fn departure_available(state: &GameState, completed_patterns: usize) -> bool {
    departure_done(state) || can_launch(state, completed_patterns)
}

/// True once this hero has nothing left to wait for: the departure has been
/// watched to its end. The ticker whispers stop here.
pub fn departure_done(state: &GameState) -> bool {
    state.vessel_departure_seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_state() -> GameState {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.vessel_signal_discovered = true;
        state.ascension_level = 10;
        state.prestige_rank = 250_000;
        state
    }

    #[test]
    fn can_launch_requires_all_four_gates() {
        let state = ready_state();
        assert!(can_launch(&state, 28));

        let mut s = ready_state();
        s.vessel_signal_discovered = false;
        assert!(!can_launch(&s, 28));

        let mut s = ready_state();
        s.ascension_level = 9;
        assert!(!can_launch(&s, 28));

        assert!(!can_launch(&ready_state(), 27));

        let mut s = ready_state();
        s.prestige_rank = 249_999;
        assert!(!can_launch(&s, 28));
    }

    #[test]
    fn the_departure_is_done_once_it_has_been_seen() {
        let mut state = ready_state();
        assert!(departure_available(&state, 28));
        assert!(!departure_done(&state));
        state.vessel_departure_seen = true;
        assert!(departure_done(&state));
        // Watching changes nothing about readiness: it can be watched again.
        assert!(can_launch(&state, 28));
    }

    #[test]
    fn nothing_is_available_before_the_vessel_is_ready() {
        let mut state = ready_state();
        state.prestige_rank = 249_999;
        assert!(!departure_available(&state, 28));
    }

    /// Ranks spent after the departure was watched do not take it away.
    #[test]
    fn a_watched_departure_stays_available() {
        let mut state = ready_state();
        state.vessel_departure_seen = true;
        state.prestige_rank = 12;
        assert!(!can_launch(&state, 28));
        assert!(departure_available(&state, 0));
    }

    /// A line continued in the source without a backslash keeps its indent, and
    /// a line break would be drawn as nothing.
    #[test]
    fn authored_text_has_no_gaps_or_line_breaks() {
        let mut texts: Vec<&str> = VESSEL_WHISPERS.to_vec();
        // The last beat of the departure is a picture.
        for n in 1..departure::BEAT_COUNT {
            texts.push(departure::beat(n).heading);
            texts.extend(departure::beat(n).lines);
        }
        for text in texts {
            assert!(!text.contains("  ") && !text.contains('\n'), "{text:?}");
        }
    }

    #[test]
    fn whispers_rotate_and_wrap() {
        assert_eq!(whisper_message(0), VESSEL_WHISPERS[0]);
        assert_eq!(whisper_message(5), VESSEL_WHISPERS[0]);
        assert_eq!(whisper_message(7), VESSEL_WHISPERS[2]);
    }
}
