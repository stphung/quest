//! Save local progress and handle the return to the roster.

use crate::core::clock::UtcTime;
use std::time::Instant;

use crate::character::manager::CharacterManager;
use crate::core::game_state::GameState;
use crate::input::{GameOverlay, InputResult};
use crate::main_helpers::game_context::GameContext;
use crate::stormglass::types::ChronoSurgeState;

use super::persistence::{record_save, save_files};

/// What the game loop should do after processing an input result.
pub enum InputAction {
    /// Continue the game loop normally.
    Continue,
    /// Player quit to character select — break the game loop.
    QuitToSelect,
}

/// Process the result of `handle_game_input()` and save if it asks for it.
///
/// Returns an [`InputAction`] telling the caller whether to continue or
/// exit the game loop.
pub fn route_game_input(
    result: InputResult,
    ctx: &mut GameContext<'_>,
    character_manager: &CharacterManager,
    last_save_instant: &mut Option<Instant>,
    last_save_time: &mut Option<UtcTime>,
) -> InputAction {
    let quitting = match result {
        InputResult::Continue | InputResult::StartChronoSurge { .. } => {
            return InputAction::Continue
        }
        InputResult::NeedsSave => false,
        InputResult::QuitToSelect => true,
    };
    if !ctx.debug_mode {
        let saved = save_files(
            character_manager,
            ctx.state,
            ctx.achievements,
            ctx.haven,
            ctx.enhancement,
            ctx.deep_state,
            ctx.loom_state,
        );
        if !record_save(saved, ctx.state, last_save_instant, last_save_time) && quitting {
            // Dismiss the pending-challenge prompt so Esc can retry.
            *ctx.overlay = GameOverlay::None;
            return InputAction::Continue;
        }
    }
    if quitting {
        InputAction::QuitToSelect
    } else {
        InputAction::Continue
    }
}

// ---------------------------------------------------------------------------
// Chrono Surge dispatch
// ---------------------------------------------------------------------------

/// Handle a `StartChronoSurge` input result by computing the overcharge proc
/// and creating a [`ChronoSurgeState`].
///
/// Returns `Some(ChronoSurgeState)` if `result` is `StartChronoSurge`,
/// `None` otherwise.  The caller must set `state.chrono_surge_active = true`
/// and store the returned surge state.
pub fn dispatch_chrono_surge(
    result: &InputResult,
    state: &mut GameState,
) -> Option<ChronoSurgeState> {
    let InputResult::StartChronoSurge { ticks } = *result else {
        return None;
    };

    use crate::stormglass::types::OVERCHARGE_BONUS_PERCENT;

    // Roll for overcharge proc from sigil bonus
    let overcharge_chance = crate::stormglass::sigils::SigilBonuses::compute(&state.storm_sigils)
        .chrono_overcharge_percent;
    let mut rng = rand::rng();
    let overcharged = if state.debug_force_overcharge {
        state.debug_force_overcharge = false;
        true
    } else {
        use rand::RngExt;
        overcharge_chance > 0.0 && rng.random::<f64>() * 100.0 < overcharge_chance
    };
    let actual_ticks = if overcharged {
        ticks + ticks * OVERCHARGE_BONUS_PERCENT / 100
    } else {
        ticks
    };

    Some(ChronoSurgeState::new(actual_ticks, overcharged))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::AchievementId;
    use crate::challenges::{create_challenge, ActiveMinigame, ChallengeType, ChessResult};
    use crate::core::paths::test_support::QuestDirGuard;
    use crate::fixtures;
    use crate::haven::HavenRoomId;
    use crate::input::harness::InputHarness;
    use crate::stormglass::sigils::{Sigil, SigilEffectType, SigilGrade};
    use crate::stormglass::types::CHRONO_SURGE_OPTIONS;
    use crate::ui::clock::freeze_at_millis;
    use rand::SeedableRng;
    use std::time::Duration;

    /// The character's save file, `sanitize_name("My Hero")` plus the extension.
    const HERO: &str = "my_hero.json";

    const ALL_FILES: [&str; 6] = [
        "achievements.json",
        "deep.json",
        "enhancement.json",
        "haven.json",
        "loom.json",
        HERO,
    ];

    /// A game session over a temp quest dir. Keys go through the real input
    /// dispatcher and then the real routing, in the order `main.rs` uses.
    struct Session {
        h: InputHarness,
        manager: CharacterManager,
        last_save_instant: Option<Instant>,
        last_save_time: Option<UtcTime>,
        dir: QuestDirGuard,
    }

    impl Session {
        /// Every account system discovered, so every file is due on a save.
        fn new() -> Self {
            let dir = QuestDirGuard::new();
            let mut h = InputHarness::new(fixtures::fresh("My Hero", 0));
            h.haven.discovered = true;
            h.enhancement.discovered = true;
            h.deep_state.persistent.discovered = true;
            h.loom_state.persistent.discovered = true;
            Self {
                h,
                manager: CharacterManager::with_dir(dir.path().into()).unwrap(),
                last_save_instant: None,
                last_save_time: None,
                dir,
            }
        }

        fn route(&mut self, result: InputResult) -> InputAction {
            route_game_input(
                result,
                &mut self.h.ctx(),
                &self.manager,
                &mut self.last_save_instant,
                &mut self.last_save_time,
            )
        }

        /// Replay a key script, routing every key; returns the last outcome.
        fn press(&mut self, script: &str) -> InputAction {
            let mut last = None;
            for key in script.split_whitespace() {
                let result = self.h.replay(key);
                last = Some(self.route(result));
            }
            last.unwrap()
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<_> = std::fs::read_dir(self.dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| n.ends_with(".json"))
                .collect();
            names.sort();
            names
        }

        fn on_disk(&self) -> GameState {
            self.manager.load_character(HERO).unwrap()
        }

        fn save_is_stamped(&self) -> bool {
            assert_eq!(
                self.last_save_instant.is_some(),
                self.last_save_time.is_some()
            );
            self.last_save_instant.is_some()
        }
    }

    // ── route_game_input ────────────────────────────────────────────

    #[test]
    fn a_save_writes_all_files() {
        let result = InputResult::NeedsSave;
        let mut s = Session::new();
        s.h.state.character_level = 42;
        assert!(matches!(s.route(result.clone()), InputAction::Continue));
        assert_eq!(s.files(), ALL_FILES, "{result:?}");
        assert_eq!(s.on_disk().character_level, 42, "{result:?}");
        assert!(s.save_is_stamped(), "{result:?}");
    }

    #[test]
    fn a_failed_save_does_not_advance_the_clock() {
        for file in ALL_FILES {
            let mut s = Session::new();
            std::fs::create_dir(s.dir.path().join(file)).unwrap();
            s.route(InputResult::NeedsSave);
            assert!(!s.save_is_stamped(), "{file}");
            assert!(!s.h.state.ticker.is_empty());
        }
    }

    #[test]
    fn quitting_saves_before_leaving() {
        let mut s = Session::new();
        s.h.state.character_level = 42;
        assert!(matches!(s.press("Esc"), InputAction::QuitToSelect));
        assert_eq!(s.files(), ALL_FILES);
        assert_eq!(s.on_disk().character_level, 42);
    }

    #[test]
    fn failed_quit_keeps_progress_until_a_complete_retry() {
        for file in ALL_FILES {
            let mut s = Session::new();
            s.h.state.character_level = 42;
            s.h.achievements.total_kills = 123;
            let blocked = s.dir.path().join(file);
            std::fs::create_dir(&blocked).unwrap();

            assert!(matches!(s.press("Esc"), InputAction::Continue), "{file}");
            assert!(!s.save_is_stamped());
            assert_eq!(s.h.state.character_level, 42);
            assert_eq!(s.h.achievements.total_kills, 123);
            s.h.state.ticker.tick();
            assert!(s
                .h
                .state
                .ticker
                .visible_entries(80)
                .iter()
                .any(|(entry, _)| entry.text.contains("Save failed")));

            std::fs::remove_dir(blocked).unwrap();
            s.h.state.character_level += 1;
            assert!(matches!(s.press("Esc"), InputAction::QuitToSelect));
            assert_eq!(s.on_disk().character_level, 43);
            assert_eq!(crate::achievements::load_achievements().total_kills, 123);
            assert_eq!(s.files(), ALL_FILES);
        }
    }

    #[test]
    fn a_failed_quit_keeps_waiting_challenges() {
        let mut s = Session::new();
        s.route(InputResult::NeedsSave);
        let saved_at = s.last_save_time;
        let blocked = s.dir.path().join("achievements.json");
        std::fs::remove_file(&blocked).unwrap();
        std::fs::create_dir(&blocked).unwrap();
        s.h.state
            .challenge_menu
            .add_challenge(create_challenge(&ChallengeType::Chess));
        s.h.achievements.total_kills = 456;
        let result = s.press("Esc Enter");
        assert!(matches!(result, InputAction::Continue));
        assert!(matches!(s.h.overlay, GameOverlay::None));
        assert_eq!(s.h.state.challenge_menu.challenges.len(), 1);
        assert_eq!(s.last_save_time, saved_at);
        assert!(s.last_save_instant.is_none());

        std::fs::remove_dir(blocked).unwrap();
        assert!(matches!(s.press("Esc"), InputAction::Continue));
        assert!(matches!(s.h.overlay, GameOverlay::QuitConfirm));
        assert!(matches!(s.press("Enter"), InputAction::QuitToSelect));
        assert_eq!(crate::achievements::load_achievements().total_kills, 456);
    }

    #[test]
    fn debug_mode_never_writes_a_save() {
        let result = InputResult::NeedsSave;
        let mut s = Session::new();
        s.h.debug_mode = true;
        assert!(
            matches!(s.route(result.clone()), InputAction::Continue),
            "{result:?}"
        );
        assert!(s.files().is_empty(), "{result:?}");
        assert!(!s.save_is_stamped(), "{result:?}");

        assert!(matches!(
            s.route(InputResult::QuitToSelect),
            InputAction::QuitToSelect
        ));
        assert!(s.files().is_empty());
    }

    #[test]
    fn results_owned_by_other_dispatchers_do_not_save() {
        for result in [
            InputResult::Continue,
            InputResult::StartChronoSurge { ticks: 1 },
        ] {
            let mut s = Session::new();
            assert!(
                matches!(s.route(result.clone()), InputAction::Continue),
                "{result:?}"
            );
            assert!(s.files().is_empty(), "{result:?}");
            assert!(!s.save_is_stamped(), "{result:?}");
        }
    }

    // ── Key press to save file ──────────────────────────────────────

    #[test]
    fn prestiging_reaches_the_save_file() {
        let mut s = Session::new();
        s.h.state.character_level = 999;
        s.press("p y");
        let saved = s.on_disk();
        assert_eq!((saved.prestige_rank, saved.character_level), (1, 1));
    }

    #[test]
    fn building_a_haven_room_saves_the_room_and_the_prestige_spent() {
        let mut s = Session::new();
        s.h.state.prestige_rank = 10;
        s.press("h Enter Enter");
        let haven = crate::haven::load_haven();
        assert_eq!(haven.room_tier(HavenRoomId::Hearthstone), 1);
        assert_eq!(s.on_disk().prestige_rank, s.h.state.prestige_rank);
        assert!(s.on_disk().prestige_rank < 10);
    }

    #[test]
    fn forging_stormbreaker_saves_the_unlock_and_the_prestige_spent() {
        let mut s = Session::new();
        s.h.state.prestige_rank = 30;
        s.h.haven.rooms.insert(HavenRoomId::StormForge, 1);
        s.h.achievements.unlock(AchievementId::StormLeviathan, None);
        s.press("h");
        let forge = HavenRoomId::ALL
            .iter()
            .position(|r| *r == HavenRoomId::StormForge);
        s.h.haven_ui.selected_room = forge.unwrap();
        assert!(matches!(s.press("Enter Enter"), InputAction::Continue));
        let achievements = crate::achievements::load_achievements();
        assert!(achievements.is_unlocked(AchievementId::TheStormbreaker));
        assert_eq!(s.on_disk().prestige_rank, 5);
    }

    #[test]
    fn choosing_a_title_saves_it() {
        let mut s = Session::new();
        s.h.achievements.unlock(AchievementId::Level100, None);
        s.press("a t Enter");
        assert_eq!(
            crate::achievements::load_achievements().selected_title,
            Some(AchievementId::Level100)
        );
    }

    #[test]
    fn winning_a_challenge_saves_the_reward() {
        let mut s = Session::new();
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(7);
        let chess =
            fixtures::all_challenges(&mut rng)
                .into_iter()
                .find_map(|(_, game)| match game {
                    ActiveMinigame::Chess(mut g) => {
                        g.game_result = Some(ChessResult::Win);
                        Some(ActiveMinigame::Chess(g))
                    }
                    _ => None,
                });
        s.h.state.active_minigame = chess;
        s.h.state.game_over_shown_at = Instant::now().checked_sub(Duration::from_secs(60));
        s.press("Enter");
        let saved = s.on_disk();
        assert!(saved.prestige_rank > 0, "chess pays out prestige ranks");
        assert_eq!(saved.prestige_rank, s.h.state.prestige_rank);
    }

    #[test]
    fn cancelled_actions_write_nothing() {
        let mut s = Session::new();
        s.h.state.character_level = 999;
        s.h.state.prestige_rank = 10;
        s.h.state
            .challenge_menu
            .add_challenge(create_challenge(&ChallengeType::Chess));
        // Prestige, a Haven build, and quitting, each backed out of.
        s.press("p n h Enter Esc Esc Esc x");
        assert!(s.files().is_empty());
        assert!(!s.save_is_stamped());
    }

    // ── Stormglass purchases ────────────────────────────────────────

    /// Closing the game right after paying must not bring the Stormglass back,
    /// or let a player see a roll and undo it.
    #[test]
    fn a_stormglass_purchase_is_on_disk_as_soon_as_it_is_paid_for() {
        type Kept = fn(&GameState) -> bool;
        let cases: [(&str, u64, Kept); 5] = [
            // Invoke Challenge: only the cost is kept, challenges never are.
            ("g Enter y", 3_000, |_| true),
            ("g Down Down Enter Down Enter y", 50_000, |s| {
                s.storm_sigils.slots_unlocked == 2
            }),
            // Rerolling the etched slot destroys its sigil at once.
            ("g Down Down Enter Enter y", 25_000, |s| {
                s.storm_sigils.sigils[0].is_none()
            }),
            ("g Down Down Down Enter y", 50_000, |s| {
                s.fishing.storm_lure_active
            }),
            // Backing out keeps everything.
            ("g Down Down Enter Enter n", 0, |s| {
                s.storm_sigils.sigils[0].is_some()
            }),
        ];
        for (script, cost, kept) in cases {
            let mut s = Session::new();
            s.h.state.stormglass_discovered = true;
            s.h.state.stormglass = 60_000;
            s.h.state.fishing.rank = 40;
            s.h.state.storm_sigils.slots_unlocked = 1;
            s.h.state.storm_sigils.sigils[0] = Some(Sigil {
                effect: SigilEffectType::DamagePercent,
                value: 5.0,
                grade: SigilGrade::from_percentile(0.5),
            });
            s.route(InputResult::NeedsSave);
            s.press(script);
            let saved = s.on_disk();
            assert_eq!(saved.stormglass, 60_000 - cost, "{script}");
            assert!(kept(&saved), "{script}");
        }
    }

    #[test]
    fn picking_a_sigil_saves_it() {
        const NOW: u64 = 1_700_000_000_000;
        let mut s = Session::new();
        s.h.state.stormglass_discovered = true;
        s.h.state.stormglass = 25_000;
        s.h.state.storm_sigils.slots_unlocked = 1;
        {
            let _clock = freeze_at_millis(NOW);
            s.press("g Down Down Enter Enter y");
        }
        // Paid for, still empty.
        assert_eq!(s.on_disk().stormglass, 0);
        assert!(s.on_disk().storm_sigils.sigils[0].is_none());

        {
            let _clock = freeze_at_millis(NOW + 1_000);
            s.press("Space");
        }
        s.press("Enter");
        let picked = s.h.state.storm_sigils.sigils[0].as_ref().unwrap();
        let saved = s.on_disk();
        let saved = saved.storm_sigils.sigils[0].as_ref().unwrap();
        assert_eq!((saved.effect, saved.grade), (picked.effect, picked.grade));
    }

    // ── dispatch_chrono_surge ───────────────────────────────────────

    #[test]
    fn chrono_surge_runs_for_the_ticks_bought() {
        let (ticks, cost, _) = CHRONO_SURGE_OPTIONS[0];
        let mut s = Session::new();
        s.h.state.stormglass_discovered = true;
        s.h.state.stormglass = cost;
        let result = s.h.replay("g Down Enter Enter");
        let surge = dispatch_chrono_surge(&result, &mut s.h.state).unwrap();
        assert_eq!((surge.ticks_total, surge.ticks_remaining), (ticks, ticks));
        assert!(!surge.overcharged);

        assert!(dispatch_chrono_surge(&InputResult::Continue, &mut s.h.state).is_none());
    }

    #[test]
    fn overcharge_extends_a_chrono_surge_by_half() {
        let result = InputResult::StartChronoSurge { ticks: 1000 };

        let mut state = fixtures::fresh("My Hero", 0);
        state.debug_force_overcharge = true;
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1500, true));
        // The debug flag forces only one surge.
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1000, false));

        // A 100% sigil always procs, whatever the thread RNG rolls.
        state.storm_sigils.slots_unlocked = 1;
        state.storm_sigils.sigils[0] = Some(Sigil {
            effect: SigilEffectType::ChronoOverchargePercent,
            value: 100.0,
            grade: SigilGrade::from_percentile(1.0),
        });
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1500, true));
    }
}
