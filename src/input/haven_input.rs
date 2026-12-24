//! Haven overlay input handling.

use super::types::{HavenConfirmation, HavenUiState, InputResult};
use crate::core::game_state::GameState;
use crate::haven;
use crate::haven::Haven;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_haven(
    key: KeyEvent,
    state: &mut GameState,
    haven: &mut Haven,
    haven_ui: &mut HavenUiState,
    achievements: &mut crate::achievements::Achievements,
) -> InputResult {
    match haven_ui.confirmation {
        HavenConfirmation::Forge => {
            match key.code {
                KeyCode::Enter => {
                    // Check requirements: Storm Leviathan caught and 25 prestige available
                    let (_has_leviathan, _has_prestige, can_forge) =
                        haven::can_forge_stormbreaker(achievements, state.prestige_rank);

                    if can_forge {
                        // Deduct prestige cost
                        state.prestige_rank -= 25;

                        // Unlock TheStormbreaker achievement
                        achievements.unlock(
                            crate::achievements::AchievementId::TheStormbreaker,
                            Some(state.character_name.clone()),
                        );

                        state.combat_state.add_log_entry(
                            "\u{26a1} You forged the legendary Stormbreaker!".to_string(),
                            false,
                            true,
                        );
                        haven_ui.confirmation = HavenConfirmation::None;
                        return InputResult::NeedsSaveAll;
                    }
                    haven_ui.confirmation = HavenConfirmation::None;
                }
                KeyCode::Esc => {
                    haven_ui.confirmation = HavenConfirmation::None;
                }
                KeyCode::Char('h') | KeyCode::Char('H') => {
                    haven_ui.close();
                }
                _ => {}
            }
            InputResult::Continue
        }
        HavenConfirmation::Build => {
            match key.code {
                KeyCode::Enter => {
                    let room = haven::HavenRoomId::ALL[haven_ui.selected_room];
                    if let Some((tier, p_spent)) =
                        haven::try_build_room(room, haven, &mut state.prestige_rank)
                    {
                        state.invalidate_bonuses();
                        // Check Haven tier achievements after upgrade
                        achievements.sync_from_haven(
                            haven.discovered,
                            &haven.rooms,
                            Some(&state.character_name),
                        );
                        // Haven saved via NeedsSaveAllWithEvent (skipped in debug mode)
                        let room_name = room.name().to_string();
                        state.combat_state.add_log_entry(
                            format!(
                                "\u{1f3e0} Built {} (spent {} Prestige Ranks)",
                                room_name, p_spent
                            ),
                            false,
                            true,
                        );
                        haven_ui.confirmation = HavenConfirmation::None;
                        let event = if tier > 1 {
                            crate::history::SaveEvent::HavenRoomUpgraded(room_name, tier)
                        } else {
                            crate::history::SaveEvent::HavenRoomBuilt(room_name)
                        };
                        return InputResult::NeedsSaveAllWithEvent(event);
                    }
                    haven_ui.confirmation = HavenConfirmation::None;
                }
                KeyCode::Esc => {
                    haven_ui.confirmation = HavenConfirmation::None;
                }
                KeyCode::Char('h') | KeyCode::Char('H') => {
                    haven_ui.close();
                }
                _ => {}
            }
            InputResult::Continue
        }
        HavenConfirmation::None => {
            match key.code {
                KeyCode::Up => {
                    haven_ui.selected_room = haven_ui.selected_room.saturating_sub(1);
                }
                KeyCode::Down if haven_ui.selected_room + 1 < haven::HavenRoomId::ALL.len() => {
                    haven_ui.selected_room += 1;
                }
                KeyCode::Enter => {
                    let room = haven::HavenRoomId::ALL[haven_ui.selected_room];

                    // Special handling for Storm Forge - show forge menu if already built
                    if room == haven::HavenRoomId::StormForge && haven.has_storm_forge() {
                        // Only show forge if not already forged
                        if !achievements
                            .is_unlocked(crate::achievements::AchievementId::TheStormbreaker)
                        {
                            haven_ui.confirmation = HavenConfirmation::Forge;
                        }
                    } else if haven.can_build(room)
                        && haven::can_afford(room, haven, state.prestige_rank)
                    {
                        haven_ui.confirmation = HavenConfirmation::Build;
                    }
                }
                KeyCode::Esc | KeyCode::Char('h') | KeyCode::Char('H') => {
                    haven_ui.close();
                }
                _ => {}
            }
            InputResult::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::achievements::AchievementId;
    use crate::fixtures;
    use crate::haven::{tier_cost, HavenRoomId};
    use crate::history::SaveEvent;
    use crate::input::harness::InputHarness;
    use crate::input::{HavenConfirmation, InputResult};

    /// Haven open with `room` selected and `prestige` to spend.
    fn haven_at(room: HavenRoomId, prestige: u32) -> InputHarness {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.haven.discovered = true;
        h.state.prestige_rank = prestige;
        h.char('h');
        assert!(h.haven_ui.showing);
        h.haven_ui.selected_room = HavenRoomId::ALL.iter().position(|r| *r == room).unwrap();
        h
    }

    /// Storm Forge built and selected; the Leviathan catch is up to the caller.
    fn forge_at(prestige: u32) -> InputHarness {
        let mut h = haven_at(HavenRoomId::StormForge, prestige);
        h.haven.rooms.insert(HavenRoomId::StormForge, 1);
        h
    }

    #[test]
    fn selection_clamps_to_the_room_list() {
        let mut h = haven_at(HavenRoomId::Hearthstone, 0);
        h.replay("Up");
        assert_eq!(h.haven_ui.selected_room, 0);
        h.replay("Down Down Up x");
        assert_eq!(h.haven_ui.selected_room, 1);
        for _ in 0..HavenRoomId::ALL.len() + 2 {
            h.replay("Down");
        }
        assert_eq!(h.haven_ui.selected_room, HavenRoomId::ALL.len() - 1);
    }

    #[test]
    fn enter_does_not_offer_a_build_that_is_locked_or_unaffordable() {
        for (room, prestige) in [(HavenRoomId::Armory, 100), (HavenRoomId::Hearthstone, 0)] {
            let mut h = haven_at(room, prestige);
            assert_eq!(h.replay("Enter"), InputResult::Continue);
            assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None, "{room:?}");
        }
    }

    #[test]
    fn building_then_upgrading_spends_prestige_and_signals_each_save() {
        let room = HavenRoomId::Hearthstone;
        let (t1, t2) = (tier_cost(room, 1), tier_cost(room, 2));
        let mut h = haven_at(room, t1 + t2 + 7);

        assert_eq!(h.replay("Enter"), InputResult::Continue);
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::Build);
        assert_eq!(h.haven.room_tier(room), 0, "built before confirmation");

        assert_eq!(
            h.replay("Enter"),
            InputResult::NeedsSaveAllWithEvent(SaveEvent::HavenRoomBuilt("Hearthstone".into()))
        );
        assert_eq!(h.haven.room_tier(room), 1);
        assert_eq!(h.state.prestige_rank, t2 + 7);
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);

        assert_eq!(
            h.replay("Enter Enter"),
            InputResult::NeedsSaveAllWithEvent(SaveEvent::HavenRoomUpgraded(
                "Hearthstone".into(),
                2
            ))
        );
        assert_eq!(h.haven.room_tier(room), 2);
        assert_eq!(h.state.prestige_rank, 7);
    }

    #[test]
    fn a_build_that_became_unaffordable_changes_nothing_and_does_not_save() {
        let mut h = haven_at(HavenRoomId::Hearthstone, 5);
        h.replay("Enter");
        h.state.prestige_rank = 0;
        assert_eq!(h.replay("Enter"), InputResult::Continue);
        assert_eq!(h.haven.room_tier(HavenRoomId::Hearthstone), 0);
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);
    }

    #[test]
    fn storm_forge_opens_the_forge_prompt_only_until_stormbreaker_is_forged() {
        let mut h = forge_at(100);
        h.replay("Enter");
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::Forge);

        let mut h = forge_at(100);
        h.achievements.unlock(AchievementId::TheStormbreaker, None);
        h.replay("Enter");
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);
    }

    #[test]
    fn forging_stormbreaker_spends_25_prestige_and_signals_a_full_save() {
        let mut h = forge_at(25);
        h.achievements.unlock(AchievementId::StormLeviathan, None);
        assert_eq!(h.replay("Enter Enter"), InputResult::NeedsSaveAll);
        assert!(h.achievements.is_unlocked(AchievementId::TheStormbreaker));
        assert_eq!(h.state.prestige_rank, 0);
        assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);
    }

    #[test]
    fn forging_needs_both_the_leviathan_and_the_prestige() {
        for (leviathan, prestige) in [(false, 100), (true, 24)] {
            let mut h = forge_at(prestige);
            if leviathan {
                h.achievements.unlock(AchievementId::StormLeviathan, None);
            }
            assert_eq!(h.replay("Enter Enter"), InputResult::Continue);
            assert!(!h.achievements.is_unlocked(AchievementId::TheStormbreaker));
            assert_eq!(h.state.prestige_rank, prestige);
            assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);
        }
    }

    #[test]
    fn confirmations_cancel_on_esc_close_on_h_and_ignore_other_keys() {
        for prompt in [HavenConfirmation::Build, HavenConfirmation::Forge] {
            let open = || {
                let mut h = match prompt {
                    HavenConfirmation::Forge => forge_at(100),
                    _ => haven_at(HavenRoomId::Hearthstone, 100),
                };
                h.replay("Enter");
                assert_eq!(h.haven_ui.confirmation, prompt);
                h
            };

            let mut h = open();
            assert_eq!(h.replay("x Down"), InputResult::Continue);
            assert_eq!(h.haven_ui.confirmation, prompt);
            assert_eq!(h.replay("Esc"), InputResult::Continue);
            assert_eq!(h.haven_ui.confirmation, HavenConfirmation::None);
            assert!(h.haven_ui.showing, "Esc should only close the prompt");
            assert_eq!(h.state.prestige_rank, 100);

            for key in ['h', 'H'] {
                let mut h = open();
                assert_eq!(h.char(key), InputResult::Continue);
                assert!(!h.haven_ui.showing);
                assert_eq!(h.state.prestige_rank, 100);
            }
        }
    }
}
