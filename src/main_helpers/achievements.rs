//! Achievement tracking helpers for input-driven events.

use crate::achievements;
use crate::core::game_state::GameState;

/// Drop the "newly unlocked" list after a hero is loaded, so that achievements
/// found by the sync don't each add a ticker entry. The pop-up still shows them.
pub fn clear_synced_achievements(global_achievements: &mut achievements::Achievements) {
    if global_achievements.pending_count() > 0 {
        global_achievements.newly_unlocked.clear();
    }
}

/// Track achievements that may have changed from input handling (prestige, fishing rank, minigame wins).
/// The caller saves.
///
/// These come from key presses, not from `game_tick()`, so the caller compares
/// the ranks before and after input handling. Prestige ranks earned inside the
/// tick (Power Cores, WR→PR conversion) are tracked by
/// `tick_stages::track_passive_prestige_gain` instead.
pub fn track_input_achievements(
    state: &mut GameState,
    global_achievements: &mut achievements::Achievements,
    prestige_before: u64,
    fishing_rank_before: u32,
) {
    if state.prestige_rank > prestige_before {
        global_achievements.on_prestige(state.prestige_rank, Some(&state.character_name));
    }

    // Challenge rewards can grant fishing ranks directly without going through
    // the normal fishing tick path, so check for rank changes here.
    if state.fishing.rank > fishing_rank_before {
        global_achievements.on_fishing_rank_up(state.fishing.rank, Some(&state.character_name));
    }

    if let Some(ref win_info) = state.last_minigame_win {
        global_achievements.on_minigame_won(
            win_info.game_type,
            win_info.difficulty,
            Some(&state.character_name),
        );

        state.last_minigame_win = None;
    }
}
