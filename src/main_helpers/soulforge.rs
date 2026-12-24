//! Settles a Soulforge attempt when its hammering animation ends.

use crate::achievements::Achievements;
use crate::core::game_state::GameState;
use crate::enhancement::{settle_attempt, EnhancementProgress, SoulforgePhase, SoulforgeUiState};
use crate::history::SaveEvent;
use crate::items::types::EquipmentSlot;

/// Slot order of `EnhancementProgress::levels`.
const SLOTS: [EquipmentSlot; 7] = [
    EquipmentSlot::Weapon,
    EquipmentSlot::Armor,
    EquipmentSlot::Helmet,
    EquipmentSlot::Gloves,
    EquipmentSlot::Boots,
    EquipmentSlot::Amulet,
    EquipmentSlot::Ring,
];

/// Charge and apply the attempt that was being hammered, and show its result.
///
/// Returns the event to save and commit, or `None` if nothing changed. An
/// attempt that no longer fits the hero or the account is cancelled, and the
/// overlay and combat log say why (see [`settle_attempt`]).
pub fn finish_hammering(
    soulforge_ui: &mut SoulforgeUiState,
    state: &mut GameState,
    enhancement: &mut EnhancementProgress,
    achievements: &mut Achievements,
) -> Option<SaveEvent> {
    let attempt = soulforge_ui.last_result.as_ref()?;
    soulforge_ui.animation_tick = 0;

    if let Err(reason) = settle_attempt(enhancement, &mut state.prestige_rank, attempt) {
        soulforge_ui.phase = SoulforgePhase::Cancelled(reason);
        state.combat_state.add_log_entry(
            format!("\u{2692} Enhancement cancelled. {reason}"),
            false,
            true,
        );
        return None;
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

    let slot_name = SLOTS
        .get(attempt.slot_index)
        .map(|s| s.name())
        .unwrap_or("Unknown");

    if attempt.success {
        soulforge_ui.phase = SoulforgePhase::ResultSuccess;
        state.combat_state.add_log_entry(
            format!("\u{2692} {} enhanced to +{}!", slot_name, attempt.new_level),
            false,
            true,
        );
        return Some(SaveEvent::SoulforgeEnhanced(
            slot_name.to_string(),
            attempt.new_level,
        ));
    }

    soulforge_ui.phase = SoulforgePhase::ResultFailure;
    state.combat_state.add_log_entry(
        format!(
            "\u{2692} Enhancement failed! {} dropped to +{}.",
            slot_name, attempt.new_level
        ),
        false,
        true,
    );

    // Stormglass consolation for failed enhancements (target +5 and above)
    if state.stormglass_discovered {
        let consolation = crate::stormglass::earning::soulforge_consolation(attempt.old_level + 1);
        if consolation > 0 {
            state.stormglass += consolation;
            state.combat_state.add_log_entry(
                format!("\u{1F48E} +{consolation} Stormglass recovered from failed enhancement"),
                false,
                true,
            );
        }
    }

    Some(SaveEvent::SoulforgeFailed(
        slot_name.to_string(),
        attempt.new_level,
    ))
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

    fn finish(h: &mut InputHarness) -> Option<SaveEvent> {
        finish_hammering(
            &mut h.soulforge_ui,
            &mut h.state,
            &mut h.enhancement,
            &mut h.achievements,
        )
    }

    fn log(h: &InputHarness) -> Vec<&str> {
        let log = &h.state.combat_state.combat_log;
        log.iter().map(|entry| entry.message.as_str()).collect()
    }

    /// The bug in #839: a cloud pull leaves the hero 1 rank while a 4-rank
    /// attempt is hammering. The rank used to wrap to 4,294,967,293.
    #[test]
    fn an_attempt_the_hero_can_no_longer_pay_for_is_cancelled() {
        let mut h = hammering(7);
        h.state.prestige_rank = 1;

        assert_eq!(finish(&mut h), None, "nothing to save");

        assert_eq!(h.state.prestige_rank, 1);
        assert_eq!(h.enhancement.level(0), 7);
        assert_eq!(h.enhancement.total_attempts, 0);
        assert!(h.achievements.unlocked.is_empty());
        let reason = AttemptCancelled::CannotAfford { cost: 4, have: 1 };
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Cancelled(reason));
        assert_eq!(
            log(&h),
            ["\u{2692} Enhancement cancelled. Prestige Ranks needed: 4. You have 1."]
        );
        h.replay("Enter");
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::Menu);
    }

    /// The pulled save is further along, and the attempt would knock it back.
    #[test]
    fn an_attempt_on_a_slot_that_changed_level_is_cancelled() {
        let mut h = hammering(3);
        h.enhancement.set_level(0, 9);

        assert_eq!(finish(&mut h), None);

        assert_eq!(h.state.prestige_rank, 20);
        assert_eq!(h.enhancement.level(0), 9);
        assert_eq!(
            log(&h),
            ["\u{2692} Enhancement cancelled. This slot is now +9, not +3."]
        );
    }

    #[test]
    fn a_success_is_charged_applied_and_recorded() {
        let mut h = hammering(3); // +4 always succeeds
        let event = finish(&mut h);

        assert_eq!(
            event,
            Some(SaveEvent::SoulforgeEnhanced("Weapon".into(), 4))
        );
        assert_eq!(h.state.prestige_rank, 19);
        assert_eq!(h.enhancement.level(0), 4);
        assert_eq!(h.enhancement.total_successes, 1);
        assert_eq!(h.soulforge_ui.phase, SoulforgePhase::ResultSuccess);
        assert_eq!(h.soulforge_ui.animation_tick, 0);
        assert!(!h.achievements.unlocked.is_empty());
        assert_eq!(log(&h), ["\u{2692} Weapon enhanced to +4!"]);
    }

    #[test]
    fn a_failure_is_charged_and_pays_stormglass_once_discovered() {
        for (discovered, stormglass) in [(false, 0), (true, 25)] {
            let mut h = hammering(7);
            h.state.stormglass_discovered = discovered;
            h.soulforge_ui.last_result = Some(EnhancementResult {
                slot_index: 0,
                success: false,
                old_level: 7,
                new_level: 6,
                cost: 4,
            });

            let event = finish(&mut h);

            assert_eq!(event, Some(SaveEvent::SoulforgeFailed("Weapon".into(), 6)));
            assert_eq!(h.state.prestige_rank, 16);
            assert_eq!(h.enhancement.level(0), 6);
            assert_eq!(h.enhancement.total_failures, 1);
            assert_eq!(h.state.stormglass, stormglass);
            assert_eq!(h.soulforge_ui.phase, SoulforgePhase::ResultFailure);
        }
    }
}
