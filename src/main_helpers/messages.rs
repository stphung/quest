//! The queue of messages that open by themselves during play.

use crate::core::game_state::GameState;
use crate::input::GameOverlay;
use crate::main_helpers::scene::is_realtime_minigame;
use std::collections::VecDeque;

/// Open the next waiting message, unless something else is open.
///
/// A minigame in real time holds messages back too: the message would take the
/// keys while the game runs on behind it. The other minigames wait for the
/// player anyway.
pub fn open_next_message(
    overlay: &mut GameOverlay,
    waiting: &mut VecDeque<GameOverlay>,
    screen_open: bool,
    state: &GameState,
) {
    if !matches!(overlay, GameOverlay::None) || screen_open || is_realtime_minigame(state) {
        return;
    }
    let Some(mut next) = waiting.pop_front() else {
        return;
    };
    // Join messages about achievements that wait one after the other.
    if let GameOverlay::AchievementUnlocked { achievements } = &mut next {
        while let Some(GameOverlay::AchievementUnlocked { achievements: more }) =
            waiting.front_mut()
        {
            achievements.append(more);
            waiting.pop_front();
        }
    }
    *overlay = next;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::AchievementId;
    use crate::challenges::ActiveMinigame;
    use crate::fixtures;
    use rand::SeedableRng;

    fn waiting(messages: impl IntoIterator<Item = GameOverlay>) -> VecDeque<GameOverlay> {
        messages.into_iter().collect()
    }

    fn achievements(ids: &[AchievementId]) -> GameOverlay {
        GameOverlay::AchievementUnlocked {
            achievements: ids.to_vec(),
        }
    }

    #[test]
    fn only_a_minigame_in_real_time_holds_a_message_back() {
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
        let mut held_back = 0;
        for (name, game) in fixtures::all_challenges(&mut rng) {
            let realtime = matches!(
                game,
                ActiveMinigame::FlappyBird(_)
                    | ActiveMinigame::Jezzball(_)
                    | ActiveMinigame::Snake(_)
                    | ActiveMinigame::RunicShift(_)
            );
            held_back += usize::from(realtime);
            let mut state = fixtures::fresh("Hero", 0);
            state.active_minigame = Some(game);
            let mut overlay = GameOverlay::None;
            let mut queue = waiting([GameOverlay::HavenDiscovery]);

            open_next_message(&mut overlay, &mut queue, false, &state);
            assert_eq!(matches!(overlay, GameOverlay::None), realtime, "{name}");

            state.active_minigame = None;
            open_next_message(&mut overlay, &mut queue, false, &state);
            assert!(matches!(overlay, GameOverlay::HavenDiscovery), "{name}");
            assert!(queue.is_empty(), "{name}");
        }
        assert_eq!(held_back, 4);
    }

    #[test]
    fn messages_open_one_at_a_time_and_in_order() {
        let state = fixtures::fresh("Hero", 0);
        let mut overlay = GameOverlay::None;
        let mut queue = waiting([GameOverlay::HavenDiscovery, GameOverlay::DeepDiscovery]);

        open_next_message(&mut overlay, &mut queue, true, &state);
        assert!(matches!(overlay, GameOverlay::None), "a screen is open");
        for _ in 0..2 {
            open_next_message(&mut overlay, &mut queue, false, &state);
            assert!(matches!(overlay, GameOverlay::HavenDiscovery));
        }
        overlay = GameOverlay::None;
        open_next_message(&mut overlay, &mut queue, false, &state);
        assert!(matches!(overlay, GameOverlay::DeepDiscovery));
    }

    #[test]
    fn messages_about_achievements_are_joined_up_to_the_next_other_message() {
        let state = fixtures::fresh("Hero", 0);
        let mut overlay = GameOverlay::None;
        let mut queue = waiting([
            achievements(&[AchievementId::SlayerI]),
            achievements(&[AchievementId::SlayerII, AchievementId::SlayerIII]),
            GameOverlay::HavenDiscovery,
            achievements(&[AchievementId::HavenDiscovered]),
        ]);
        open_next_message(&mut overlay, &mut queue, false, &state);
        let GameOverlay::AchievementUnlocked { achievements } = &overlay else {
            panic!("no message about achievements");
        };
        assert_eq!(achievements.len(), 3);
        assert_eq!(queue.len(), 2);
    }
}
