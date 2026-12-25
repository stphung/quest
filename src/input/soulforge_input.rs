//! Soulforge overlay input handling.

use super::types::InputResult;
use crate::enhancement::{
    self, enhancement_cost, roll_enhancement, soul_tithe_cost, EnhancementResult, SoulforgePhase,
    SoulforgeUiState, MAX_ENHANCEMENT_LEVEL,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_soulforge(
    key: KeyEvent,
    soulforge_ui: &mut SoulforgeUiState,
    enhancement: &enhancement::EnhancementProgress,
    prestige_rank: u64,
) -> InputResult {
    match soulforge_ui.phase {
        SoulforgePhase::Menu => match key.code {
            KeyCode::Up => {
                soulforge_ui.selected_slot = soulforge_ui.selected_slot.saturating_sub(1);
                InputResult::Continue
            }
            KeyCode::Down => {
                if soulforge_ui.selected_slot < 6 {
                    soulforge_ui.selected_slot += 1;
                }
                InputResult::Continue
            }
            KeyCode::Enter => {
                let slot_index = soulforge_ui.selected_slot;
                let current_level = enhancement.level(slot_index);

                // Check: level < max, can afford (slot enhancement is independent of equipped item)
                if current_level < MAX_ENHANCEMENT_LEVEL {
                    let target_level = current_level + 1;
                    let cost = enhancement_cost(target_level);
                    if prestige_rank >= cost {
                        soulforge_ui.phase = SoulforgePhase::Confirming;
                    }
                }
                InputResult::Continue
            }
            KeyCode::Esc => {
                soulforge_ui.close();
                InputResult::Continue
            }
            _ => InputResult::Continue,
        },
        SoulforgePhase::Confirming => match key.code {
            KeyCode::Left | KeyCode::Right => {
                let slot_index = soulforge_ui.selected_slot;
                let current_level = enhancement.level(slot_index);
                let target_level = current_level + 1;
                // Only toggle if soul tithe is available for this level
                if soul_tithe_cost(target_level).is_some() {
                    soulforge_ui.soul_tithe = !soulforge_ui.soul_tithe;
                    // If switching to soul tithe, verify affordability; revert if not
                    if soulforge_ui.soul_tithe {
                        if let Some(oc_cost) = soul_tithe_cost(target_level) {
                            if prestige_rank < oc_cost {
                                soulforge_ui.soul_tithe = false;
                            }
                        }
                    }
                }
                InputResult::Continue
            }
            KeyCode::Enter => {
                let slot_index = soulforge_ui.selected_slot;
                let current_level = enhancement.level(slot_index);
                let target_level = current_level + 1;

                // A cloud pull can change the level or the ranks while this screen
                // is open. If the shown attempt is no longer possible, go back to
                // the menu, which shows what is.
                let cost = if soulforge_ui.soul_tithe {
                    soul_tithe_cost(target_level)
                } else {
                    (current_level < MAX_ENHANCEMENT_LEVEL).then(|| enhancement_cost(target_level))
                };
                let Some(cost) = cost.filter(|&cost| prestige_rank >= cost) else {
                    soulforge_ui.phase = SoulforgePhase::Menu;
                    soulforge_ui.soul_tithe = false;
                    return InputResult::Continue;
                };

                let (success, new_level) = if soulforge_ui.soul_tithe {
                    // Soul Tithe: guaranteed success, higher cost
                    (true, target_level)
                } else {
                    // Standard: roll the outcome
                    roll_enhancement(current_level, &mut rand::rng())
                };

                soulforge_ui.last_result = Some(EnhancementResult {
                    slot_index,
                    success,
                    old_level: current_level,
                    new_level,
                    cost,
                });
                soulforge_ui.phase = SoulforgePhase::Hammering;
                soulforge_ui.animation_tick = 0;

                InputResult::Continue
            }
            KeyCode::Esc => {
                soulforge_ui.phase = SoulforgePhase::Menu;
                soulforge_ui.soul_tithe = false;
                InputResult::Continue
            }
            _ => InputResult::Continue,
        },
        SoulforgePhase::Hammering => {
            // No input accepted during hammering animation
            InputResult::Continue
        }
        SoulforgePhase::ResultSuccess
        | SoulforgePhase::ResultFailure
        | SoulforgePhase::Cancelled(_) => {
            // Any key returns to menu
            soulforge_ui.phase = SoulforgePhase::Menu;
            soulforge_ui.soul_tithe = false;
            InputResult::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::enhancement::{enhancement_cost, soul_tithe_cost, AttemptCancelled, SoulforgePhase};
    use crate::fixtures;
    use crate::input::harness::InputHarness;
    use crate::input::InputResult;

    /// Soulforge open on the first slot at `level`, with `prestige` to spend.
    fn soulforge(level: u8, prestige: u64) -> InputHarness {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.enhancement.discovered = true;
        h.enhancement.set_level(0, level);
        h.state.prestige_rank = prestige;
        h.char('s');
        assert!(h.soulforge_ui.open);
        h
    }

    #[test]
    fn menu_selection_clamps_to_the_seven_slots() {
        let mut h = soulforge(0, 0);
        h.replay("Up");
        assert_eq!(h.soulforge_ui.selected_slot, 0);
        h.replay("Down Down Up");
        assert_eq!(h.soulforge_ui.selected_slot, 1);
        h.replay("Down Down Down Down Down Down Down Down");
        assert_eq!(h.soulforge_ui.selected_slot, 6);
        h.replay("x");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu);
        h.replay("Esc");
        assert!(!h.soulforge_ui.open);
    }

    #[test]
    fn enter_only_confirms_an_affordable_unmaxed_slot() {
        let cost = enhancement_cost(5);
        for (level, prestige, expected) in [
            (4, cost - 1, SoulforgePhase::Menu),
            (4, cost, SoulforgePhase::Confirming),
            (10, 10_000, SoulforgePhase::Menu),
        ] {
            let mut h = soulforge(level, prestige);
            h.replay("Enter");
            assert_eq!(h.soulforge_ui.phase, expected, "+{level} at P{prestige}");
        }
    }

    #[test]
    fn soul_tithe_toggle_needs_an_eligible_level_and_enough_prestige() {
        let tithe = soul_tithe_cost(5).unwrap();

        let mut h = soulforge(4, tithe);
        h.replay("Enter Right");
        assert!(h.soulforge_ui.soul_tithe);
        h.replay("Left");
        assert!(!h.soulforge_ui.soul_tithe);

        // One rank short: the toggle reverts to a standard attempt.
        let mut h = soulforge(4, tithe - 1);
        h.replay("Enter Right");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Confirming);
        assert!(!h.soulforge_ui.soul_tithe);

        // +1 is already guaranteed, so no tithe is offered.
        let mut h = soulforge(0, 10_000);
        h.replay("Enter Right");
        assert!(!h.soulforge_ui.soul_tithe);
    }

    #[test]
    fn cancelling_clears_the_tithe_and_spends_nothing() {
        let mut h = soulforge(4, 100);
        h.replay("Enter Right x");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Confirming);
        assert_eq!(h.replay("Esc"), InputResult::Continue);
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu);
        assert!(!h.soulforge_ui.soul_tithe);
        assert!(h.soulforge_ui.last_result.is_none());
        assert_eq!(h.state.prestige_rank, 100);
    }

    /// The handler only stages the outcome. `main_helpers::soulforge` charges the
    /// cost and applies the level once the hammering animation ends, and `main.rs`
    /// then saves, so doing either here would do it twice.
    #[test]
    fn standard_attempt_stages_a_result_without_applying_it() {
        // +1 has a 100% success rate, so the thread RNG cannot change this.
        let mut h = soulforge(0, 10);
        assert_eq!(h.replay("Enter Enter"), InputResult::Continue);

        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Hammering);
        assert_eq!(h.soulforge_ui.animation_tick, 0);
        let result = h.soulforge_ui.last_result.as_ref().unwrap();
        assert!(result.success);
        assert_eq!((result.slot_index, result.old_level), (0, 0));
        assert_eq!((result.new_level, result.cost), (1, enhancement_cost(1)));
        assert_eq!(h.state.prestige_rank, 10);
        assert_eq!(h.enhancement.level(0), 0);
    }

    #[test]
    fn soul_tithe_attempt_always_succeeds_at_the_tithe_price() {
        // +10 is a 10% roll without the tithe, so 20 straight wins would be
        // vanishingly unlikely if the tithe were ignored.
        for _ in 0..20 {
            let mut h = soulforge(9, 750);
            h.replay("Enter Right Enter");
            let result = h.soulforge_ui.last_result.as_ref().unwrap();
            assert!(result.success);
            assert_eq!((result.old_level, result.new_level), (9, 10));
            assert_eq!(result.cost, soul_tithe_cost(10).unwrap());
        }
    }

    /// A cloud pull can replace the hero and the account while the confirmation is
    /// open. Each case confirms an attempt that was possible when it opened.
    #[test]
    fn confirming_checks_the_attempt_again() {
        // (keys to confirm, level and ranks after the pull, attempt starts)
        for (keys, level, prestige, starts) in [
            ("Enter", 4, enhancement_cost(5), true),
            ("Enter", 4, enhancement_cost(5) - 1, false),
            ("Enter", 10, 100, false),
            ("Enter Right", 4, soul_tithe_cost(5).unwrap(), true),
            ("Enter Right", 4, soul_tithe_cost(5).unwrap() - 1, false),
            // No tithe is sold at these levels. It used to be free.
            ("Enter Right", 2, 100, false),
            ("Enter Right", 10, 100, false),
        ] {
            let case = format!("{keys}, then +{level} at P{prestige}");
            let mut h = soulforge(4, 100);
            h.replay(keys);
            assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Confirming, "{case}");
            h.enhancement.levels[0] = level;
            h.state.prestige_rank = prestige;
            h.replay("Enter");
            if starts {
                assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Hammering, "{case}");
            } else {
                assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu, "{case}");
                assert!(!h.soulforge_ui.soul_tithe, "{case}");
                assert!(h.soulforge_ui.last_result.is_none(), "{case}");
            }
        }
    }

    #[test]
    fn hammering_swallows_every_key() {
        let mut h = soulforge(0, 10);
        h.replay("Enter Enter");
        assert_eq!(h.replay("Esc Enter Down s"), InputResult::Continue);
        assert!(h.soulforge_ui.open);
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Hammering);
        assert_eq!(h.soulforge_ui.selected_slot, 0);
    }

    #[test]
    fn any_key_returns_from_a_result_to_the_menu() {
        for phase in [
            SoulforgePhase::ResultSuccess,
            SoulforgePhase::ResultFailure,
            SoulforgePhase::Cancelled(AttemptCancelled::NotDiscovered),
        ] {
            let mut h = soulforge(4, 100);
            h.soulforge_ui.phase = phase;
            h.soulforge_ui.soul_tithe = true;
            h.replay("x");
            assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu);
            assert!(!h.soulforge_ui.soul_tithe);
            assert!(h.soulforge_ui.open);
        }
    }
}
