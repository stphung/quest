//! Settles a Soulforge attempt when its hammering animation ends.

use crate::achievements::Achievements;
use crate::core::game_state::GameState;
use crate::enhancement::{settle_attempt, EnhancementProgress, SoulforgePhase, SoulforgeUiState};

pub const HAMMER_TICKS: u8 = 50;
pub const SUCCESS_TICKS: u8 = 20;
pub const FAILURE_TICKS: u8 = 15;

/// Advance the animation one tick. Only a settled attempt needs saving.
pub fn advance(
    ui: &mut SoulforgeUiState,
    state: &mut GameState,
    enhancement: &mut EnhancementProgress,
    achievements: &mut Achievements,
) -> bool {
    if !ui.open {
        return false;
    }
    match ui.phase {
        SoulforgePhase::Hammering => {
            ui.animation_tick = ui.animation_tick.saturating_add(1);
            if ui.animation_tick >= HAMMER_TICKS {
                return finish_hammering(ui, state, enhancement, achievements);
            }
        }
        SoulforgePhase::ResultSuccess if ui.animation_tick < SUCCESS_TICKS => {
            ui.animation_tick += 1
        }
        SoulforgePhase::ResultFailure if ui.animation_tick < FAILURE_TICKS => {
            ui.animation_tick += 1
        }
        _ => {}
    }
    false
}

/// Charge and apply the attempt that was being hammered, and show its result.
///
/// Returns whether the changes need saving. An
/// attempt that no longer fits the hero or the account is cancelled, and the
/// overlay says why (see [`settle_attempt`]).
fn finish_hammering(
    soulforge_ui: &mut SoulforgeUiState,
    state: &mut GameState,
    enhancement: &mut EnhancementProgress,
    achievements: &mut Achievements,
) -> bool {
    let Some(attempt) = soulforge_ui.last_result.as_ref() else {
        return false;
    };
    soulforge_ui.animation_tick = 0;
    soulforge_ui.stormglass_awarded = 0;

    if let Err(reason) = settle_attempt(enhancement, &mut state.prestige_rank, attempt) {
        soulforge_ui.phase = SoulforgePhase::Cancelled(reason);
        return false;
    }

    achievements.on_enhancement_upgraded(
        attempt.new_level,
        &enhancement.levels,
        enhancement.total_attempts,
        Some(&state.character_name),
    );

    // Recalculate cached derived stats after enhancement change
    state.recalculate_derived_stats(&enhancement.levels);
    state.recalculate_prestige_bonuses();

    if attempt.success {
        soulforge_ui.phase = SoulforgePhase::ResultSuccess;
        return true;
    }

    soulforge_ui.phase = SoulforgePhase::ResultFailure;

    // Stormglass consolation for failed enhancements (target +5 and above)
    if state.stormglass_discovered {
        let consolation = crate::stormglass::earning::soulforge_consolation(attempt.old_level + 1);
        if consolation > 0 {
            state.stormglass += consolation;
            soulforge_ui.stormglass_awarded = consolation;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enhancement::{AttemptCancelled, EnhancementResult};
    use crate::fixtures;
    use crate::input::harness::InputHarness;

    /// Starts hammering with real key presses: the first slot at `level`, and 20
    /// Prestige Ranks to spend.
    fn hammering(level: u8) -> InputHarness {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.enhancement.discovered = true;
        h.enhancement.set_level(0, level);
        h.state.prestige_rank = 20;
        h.replay("s Enter Enter");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Hammering);
        h.soulforge_ui.animation_tick = 50;
        h
    }

    fn finish(h: &mut InputHarness) -> bool {
        finish_hammering(
            &mut h.soulforge_ui,
            &mut h.state,
            &mut h.enhancement,
            &mut h.achievements,
        )
    }

    #[test]
    fn only_the_last_hammer_tick_requests_a_save() {
        let mut h = hammering(3);
        h.soulforge_ui.animation_tick = 0;
        for tick in 1..=75 {
            let save = advance(
                &mut h.soulforge_ui,
                &mut h.state,
                &mut h.enhancement,
                &mut h.achievements,
            );
            assert_eq!(save, tick == 50);
            assert_eq!(h.state.prestige_rank, if tick < 50 { 20 } else { 19 });
        }
        assert_eq!(h.soulforge_ui.animation_tick, 20);
    }

    fn result_screen(h: &InputHarness, width: u16, height: u16) -> String {
        use ratatui::{backend::TestBackend, Terminal};

        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                crate::ui::soulforge_scene::render_soulforge(
                    frame,
                    frame.area(),
                    &h.soulforge_ui,
                    &h.enhancement,
                    h.state.prestige_rank,
                    &crate::ui::responsive::LayoutContext::from_size(width, height),
                );
            })
            .unwrap();
        terminal.backend().to_string()
    }

    /// Regression for #839. The hero has only 1 rank left while a 4-rank
    /// attempt is hammering. The rank used to wrap to 4,294,967,293.
    #[test]
    fn an_attempt_the_hero_can_no_longer_pay_for_is_cancelled() {
        let mut h = hammering(7);
        h.state.prestige_rank = 1;
        h.state.stormglass_discovered = true;

        assert!(!finish(&mut h), "nothing to save");

        assert_eq!(h.state.prestige_rank, 1);
        assert_eq!(h.enhancement.level(0), 7);
        assert_eq!(h.enhancement.total_attempts, 0);
        assert!(h.achievements.unlocked.is_empty());
        let reason = AttemptCancelled::CannotAfford { cost: 4, have: 1 };
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Cancelled(reason));
        assert_eq!(h.state.stormglass, 0);
        assert!(!result_screen(&h, 60, 24).contains("Stormglass"));
        h.replay("Enter");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu);
    }

    /// A stale attempt must never overwrite an upgraded slot.
    #[test]
    fn an_attempt_on_a_slot_that_changed_level_is_cancelled() {
        let mut h = hammering(3);
        h.enhancement.set_level(0, 9);

        assert!(!finish(&mut h));

        assert_eq!(h.state.prestige_rank, 20);
        assert_eq!(h.enhancement.level(0), 9);
    }

    #[test]
    fn a_success_is_charged_applied_and_recorded() {
        let mut h = hammering(3); // +4 always succeeds
        h.state.stormglass_discovered = true;
        assert!(finish(&mut h));
        assert_eq!(h.state.prestige_rank, 19);
        assert_eq!(h.enhancement.level(0), 4);
        assert_eq!(h.enhancement.total_successes, 1);
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::ResultSuccess);
        assert_eq!(h.state.stormglass, 0);
        let screen = result_screen(&h, 40, 16);
        assert!(screen.contains("SUCCESS!"));
        assert!(!screen.contains("Stormglass"));
        assert_eq!(h.soulforge_ui.animation_tick, 0);
        assert!(!h.achievements.unlocked.is_empty());
    }

    #[test]
    fn a_failure_is_charged_and_pays_stormglass_once_discovered() {
        for (discovered, stormglass) in [(false, 0), (true, 25)] {
            let mut h = hammering(7);
            h.state.stormglass_discovered = discovered;
            h.state.stormglass = 100;
            h.soulforge_ui.stormglass_awarded = 5; // Previous attempt.
            h.soulforge_ui.last_result = Some(EnhancementResult {
                slot_index: 0,
                success: false,
                old_level: 7,
                new_level: 6,
                cost: 4,
            });

            assert!(finish(&mut h));
            assert_eq!(h.state.prestige_rank, 16);
            assert_eq!(h.enhancement.level(0), 6);
            assert_eq!(h.enhancement.total_failures, 1);
            assert_eq!(h.state.stormglass, 100 + stormglass);
            assert_eq!(h.soulforge_ui.phase, SoulforgePhase::ResultFailure);
            for (width, height) in [(40, 16), (80, 30)] {
                let screen = result_screen(&h, width, height);
                assert!(screen.contains("Enhancement failed! +7 → +6"));
                assert_eq!(screen.contains("Stormglass"), discovered, "{screen}");
                assert_eq!(screen.contains("+25 Stormglass"), discovered, "{screen}");
                assert!(screen.contains("Press any key to continue"));
            }
        }
    }
}
