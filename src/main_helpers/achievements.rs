//! Achievement tracking helpers for input-driven events.

use crate::achievements;
use crate::core::game_state::GameState;
use crate::input::GameOverlay;
use crate::vessel::{self, voyage::VoyageState, SceneModal};
use std::collections::VecDeque;

/// Drop the "newly unlocked" list after a hero is loaded, so that achievements
/// found by the sync don't each add a ticker entry. The pop-up still shows them.
pub fn clear_synced_achievements(global_achievements: &mut achievements::Achievements) {
    if global_achievements.pending_count() > 0 {
        global_achievements.newly_unlocked.clear();
    }
}

/// Track achievements that may have changed from input handling (prestige, fishing rank, minigame wins).
/// Saving is handled by the caller via save_all().
///
/// # Why this lives outside tick.rs (R4 skip rationale)
///
/// A previous refactoring pass (R4) considered moving these two triggers into
/// `tick.rs` or the relevant domain modules so that all achievement tracking is
/// co-located with game logic.  That was deferred for the following reasons:
///
/// **Prestige**: Manual prestige fires from user input (Enter on the prestige
/// dialog), not from `game_tick()`, so it is tracked here by comparing the
/// rank before and after input handling.  Passive PR gains (Power Cores,
/// WR→PR conversion) happen inside the tick and are tracked separately by
/// `tick_stages::track_passive_prestige_gain` at the end of each tick.
///
/// **Minigame wins**: `state.last_minigame_win` is set inside input handlers.
/// `tick.rs` *could* drain it, but that would delay the achievement by one tick
/// (100 ms) and place input-state management inside a pure-logic function.
///
/// The current design is a clean two-phase split: `game_tick()` handles all
/// autonomous game events; `track_input_achievements()` handles the two cases
/// where achievement progress is driven directly by player input.  Revisit if
/// the number of input-driven achievements grows significantly.
pub fn track_input_achievements(
    state: &mut GameState,
    global_achievements: &mut achievements::Achievements,
    prestige_before: u32,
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

/// Turn new achievements into messages of the Voyage, and save both.
///
/// `queued` are the messages of Act 1 that were still waiting at the launch.
/// Nothing opens them any more, so their achievements are shown here.
///
/// The Voyage is saved first. If the game dies before the second file is
/// written, the achievement is unlocked again at the next start, finds its
/// message still waiting, and adds no second one. The other way around, the
/// player would never hear of it.
pub fn show_achievements_at_sea(
    achievements: &mut achievements::Achievements,
    queued: &mut VecDeque<GameOverlay>,
    voyage: &mut VoyageState,
    debug_mode: bool,
) {
    let mut unlocked = Vec::new();
    for message in queued.drain(..) {
        if let GameOverlay::AchievementUnlocked { achievements } = message {
            unlocked.extend(achievements);
        }
    }
    if achievements.is_modal_ready() {
        unlocked.extend(achievements.take_modal_queue());
    }
    if unlocked.is_empty() {
        return;
    }
    announce_at_sea(unlocked, voyage);
    if !debug_mode {
        let _ = vessel::persistence::save_voyage(voyage);
        let _ = achievements::save_achievements(achievements);
    }
}

/// Add a message to the Voyage for each of these achievements, unless it is
/// already waiting. The caller saves.
pub fn announce_at_sea(unlocked: Vec<achievements::AchievementId>, voyage: &mut VoyageState) {
    for def in unlocked
        .into_iter()
        .filter_map(achievements::get_achievement_def)
    {
        let message = SceneModal {
            title: format!("Achievement: {}", def.name),
            body: def.description.to_string(),
        };
        let pages = &mut voyage.pages;
        if pages.message.as_ref() != Some(&message) && !pages.waiting.contains(&message) {
            pages.waiting.push_back(message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{load_achievements, AchievementId, Achievements};
    use crate::core::clock::UtcTime;
    use crate::core::paths::test_support::QuestDirGuard;
    use std::time::{Duration, Instant};

    const ID: &str = "sailor";
    const EARNED: AchievementId = AchievementId::EarToTheWater;

    /// One frame of the voyage loop, for a crossing that has heard every rumor.
    fn frame(achievements: &mut Achievements, voyage: &mut VoyageState) {
        let rumors = vessel::route::RUMORS.len();
        achievements.on_voyage_observed(0, 0, rumors, 0, Some("Hero"));
        if achievements.accumulation_start.is_some() {
            // The pause that collects achievements earned together is over.
            achievements.accumulation_start = Instant::now().checked_sub(Duration::from_secs(1));
        }
        show_achievements_at_sea(achievements, &mut VecDeque::new(), voyage, false);
    }

    fn reopen() -> (Achievements, VoyageState) {
        let voyage = vessel::persistence::load_voyage(ID).expect("a saved voyage");
        (load_achievements(), voyage)
    }

    fn messages(voyage: &VoyageState) -> usize {
        voyage.pages.waiting.len() + usize::from(voyage.pages.message.is_some())
    }

    /// Nothing else saves here, as when the program is killed (#902).
    #[test]
    fn an_achievement_earned_at_sea_is_announced_once_after_a_crash() {
        let _dir = QuestDirGuard::new();
        let mut achievements = Achievements::default();
        let mut voyage = VoyageState::begin(ID.to_string(), 1, UtcTime::now());
        frame(&mut achievements, &mut voyage);
        assert_eq!(messages(&voyage), 1);

        // Killed with the message unread.
        let (mut achievements, mut voyage) = reopen();
        assert!(achievements.is_unlocked(EARNED));
        frame(&mut achievements, &mut voyage);
        assert_eq!(messages(&voyage), 1);

        // Killed after it was read. Closing a page saves the voyage.
        voyage.pages.waiting.clear();
        vessel::persistence::save_voyage(&voyage).unwrap();
        let (mut achievements, mut voyage) = reopen();
        frame(&mut achievements, &mut voyage);
        assert_eq!(messages(&voyage), 0);
    }

    #[test]
    fn dying_between_the_two_files_neither_repeats_nor_loses_the_message() {
        let _dir = QuestDirGuard::new();
        let mut achievements = Achievements::default();
        let mut voyage = VoyageState::begin(ID.to_string(), 1, UtcTime::now());
        // The second file can't be written while a folder is in its place.
        let blocked = achievements::persistence::achievements_save_path().unwrap();
        std::fs::create_dir(&blocked).unwrap();
        frame(&mut achievements, &mut voyage);
        std::fs::remove_dir(&blocked).unwrap();

        for on_screen in [false, true] {
            let (mut achievements, mut voyage) = reopen();
            if on_screen {
                voyage.pages.message = voyage.pages.waiting.pop_front();
            }
            assert!(!achievements.is_unlocked(EARNED));
            assert_eq!(messages(&voyage), 1);
            frame(&mut achievements, &mut voyage);
            assert!(achievements.is_unlocked(EARNED));
            assert_eq!(messages(&voyage), 1);
            std::fs::remove_file(&blocked).unwrap();
        }
    }

    /// The landfall is saved at once, before the pause that collects
    /// achievements is over.
    #[test]
    fn a_crash_right_after_landfall_loses_no_message() {
        let mut achievements = Achievements::default();
        let mut voyage = VoyageState::begin(ID.to_string(), 1, UtcTime::now());
        achievements.on_vessel_arrived(Some("Hero"));
        assert!(!achievements.is_modal_ready());
        announce_at_sea(achievements.take_modal_queue(), &mut voyage);
        let shown = messages(&voyage);
        assert!(shown > 0);
        show_achievements_at_sea(&mut achievements, &mut VecDeque::new(), &mut voyage, true);
        assert_eq!(messages(&voyage), shown);
    }

    #[test]
    fn achievements_still_waiting_at_the_launch_are_shown_at_sea() {
        let mut queued = VecDeque::from([
            GameOverlay::AchievementUnlocked {
                achievements: vec![AchievementId::StormsEnd],
            },
            GameOverlay::HavenDiscovery,
        ]);
        let mut voyage = VoyageState::begin(ID.to_string(), 1, UtcTime::now());
        show_achievements_at_sea(&mut Achievements::default(), &mut queued, &mut voyage, true);
        assert_eq!(messages(&voyage), 1);
        assert!(voyage.pages.waiting[0].title.starts_with("Achievement: "));
        assert!(queued.is_empty());
    }
}
