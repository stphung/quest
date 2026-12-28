//! Input handling for the Stormglass Exchange overlay.

use crate::challenges::menu::create_challenge;
use crate::core::game_state::GameState;
use crate::history::SaveEvent;
use crate::input::InputResult;
use crate::stormglass::sigils::ETCH_COST;
use crate::stormglass::spending::{
    available_trial_types, chrono_surge_cost, generate_trial_options, storm_lure_block,
    TRIAL_OPTION_COUNT,
};
use crate::stormglass::types::{
    ExchangePhase, ExchangeUiState, CHRONO_SURGE_OPTIONS, EXCHANGE_MENU_ITEMS, INVOKE_TRIAL_COST,
    STORM_LURE_COST,
};
use crate::ui::clock::now_millis;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// Handle input while the Stormglass Exchange overlay is open.
///
/// A purchase saves as soon as it is paid for, before any roll is shown.
/// Otherwise closing the game would refund it, or undo a bad roll. Chrono Surge
/// is the exception: the main loop saves its cost together with the progress it
/// buys.
pub fn handle_stormglass_exchange(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match exchange_ui.phase {
        ExchangePhase::Menu => handle_menu(key, exchange_ui, state),
        ExchangePhase::InvokeTrialConfirm => handle_invoke_trial_confirm(key, exchange_ui, state),
        ExchangePhase::InvokeTrialRolling => handle_invoke_trial_rolling(key, exchange_ui),
        ExchangePhase::InvokeTrial => handle_invoke_trial(key, exchange_ui, state),
        ExchangePhase::InvokeTrialForfeitConfirm => {
            handle_invoke_trial_forfeit_confirm(key, exchange_ui)
        }
        ExchangePhase::ChronoSurge => handle_chrono_surge_select(key, exchange_ui, state),
        ExchangePhase::SigilsList => handle_sigils_list(key, exchange_ui, state),
        ExchangePhase::SigilUnlockConfirm => handle_sigil_unlock_confirm(key, exchange_ui, state),
        ExchangePhase::SigilEtchConfirm => handle_sigil_etch_confirm(key, exchange_ui, state),
        ExchangePhase::SigilRerollConfirm => handle_sigil_reroll_confirm(key, exchange_ui, state),
        ExchangePhase::SigilRolling => handle_sigil_rolling(key, exchange_ui),
        ExchangePhase::SigilPick => handle_sigil_pick(key, exchange_ui, state),
        ExchangePhase::SigilForfeitConfirm => handle_sigil_forfeit_confirm(key, exchange_ui),
        ExchangePhase::SigilResult => handle_sigil_result(key, exchange_ui),
        ExchangePhase::StormLureConfirm => handle_storm_lure_confirm(key, exchange_ui, state),
    }
}

fn handle_menu(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            if exchange_ui.selected_item > 0 {
                exchange_ui.selected_item -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if exchange_ui.selected_item + 1 < EXCHANGE_MENU_ITEMS {
                exchange_ui.selected_item += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            match exchange_ui.selected_item {
                0 if state.stormglass >= INVOKE_TRIAL_COST => {
                    // Invoke Challenge — show confirmation first
                    // Guard: need at least 3 available types for meaningful pick-1-of-3
                    let pending: Vec<_> = state
                        .challenge_menu
                        .challenges
                        .iter()
                        .map(|c| c.challenge_type.clone())
                        .collect();
                    if available_trial_types(&pending) < TRIAL_OPTION_COUNT {
                        return InputResult::Continue;
                    }
                    exchange_ui.set_phase(ExchangePhase::InvokeTrialConfirm);
                }
                1 => {
                    // Chrono Surge — enter duration selection
                    exchange_ui.surge_selected = 0;
                    exchange_ui.set_phase(ExchangePhase::ChronoSurge);
                }
                2 => {
                    // Storm Sigils — enter sigils list
                    exchange_ui.sigil_selected_slot = 0;
                    exchange_ui.set_phase(ExchangePhase::SigilsList);
                }
                3 if storm_lure_block(state.stormglass, &state.fishing).is_none() => {
                    // Storm Lure — show confirmation
                    exchange_ui.set_phase(ExchangePhase::StormLureConfirm);
                }
                _ => {}
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            exchange_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_chrono_surge_select(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            if exchange_ui.surge_selected > 0 {
                exchange_ui.surge_selected -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if exchange_ui.surge_selected + 1 < CHRONO_SURGE_OPTIONS.len() {
                exchange_ui.surge_selected += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            if let Some((ticks, cost, _label)) = chrono_surge_cost(exchange_ui.surge_selected) {
                if state.stormglass >= cost {
                    state.stormglass -= cost;
                    exchange_ui.close();
                    return InputResult::StartChronoSurge { ticks };
                }
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::Menu);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_invoke_trial_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            if state.stormglass < INVOKE_TRIAL_COST {
                exchange_ui.set_phase(ExchangePhase::Menu);
                return InputResult::Continue;
            }
            // Discoveries continue while the confirmation is open.
            let mut rng = rand::rng();
            let pending: Vec<_> = state
                .challenge_menu
                .challenges
                .iter()
                .map(|c| c.challenge_type.clone())
                .collect();
            if available_trial_types(&pending) < TRIAL_OPTION_COUNT {
                exchange_ui.set_phase(ExchangePhase::Menu);
                return InputResult::Continue;
            }
            state.stormglass -= INVOKE_TRIAL_COST;
            exchange_ui.trial_options = generate_trial_options(&mut rng, &pending);
            exchange_ui.trial_selected = 0;
            exchange_ui.invoke_animation_start_ms = Some(now_millis());
            exchange_ui.set_phase(ExchangePhase::InvokeTrialRolling);
            InputResult::NeedsSave
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::Menu);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_invoke_trial_forfeit_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
) -> InputResult {
    match key.code {
        KeyCode::Enter => {
            // Confirm forfeit — SG already gone
            exchange_ui.close();
            InputResult::Continue
        }
        _ => {
            // Esc or any other key — return to trial selection
            exchange_ui.set_phase(ExchangePhase::InvokeTrial);
            InputResult::Continue
        }
    }
}

fn handle_invoke_trial(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    let option_count = exchange_ui.trial_options.len();
    match key.code {
        KeyCode::Up => {
            if exchange_ui.trial_selected > 0 {
                exchange_ui.trial_selected -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if exchange_ui.trial_selected + 1 < option_count {
                exchange_ui.trial_selected += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            if let Some(trial) = exchange_ui.trial_options.get(exchange_ui.trial_selected) {
                // A discovery during the roll may have added the chosen challenge.
                if !state.challenge_menu.has_challenge(&trial.challenge_type) {
                    state
                        .challenge_menu
                        .add_challenge(create_challenge(&trial.challenge_type));
                }
                // Start the challenge immediately by opening the menu and selecting it
                state.challenge_menu.open();
            }
            exchange_ui.close();
            InputResult::Continue
        }
        KeyCode::Esc => {
            // Forfeit — show confirmation before closing
            exchange_ui.set_phase(ExchangePhase::InvokeTrialForfeitConfirm);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

/// Minimum display time before invoke animation skip is accepted.
const INVOKE_ANIMATION_SKIP_FLOOR_MS: u128 = 200;

/// Total invoke animation duration before auto-transitioning to trial select.
pub(crate) const INVOKE_ANIMATION_DURATION_MS: u128 = 4200;

fn handle_invoke_trial_rolling(key: KeyEvent, exchange_ui: &mut ExchangeUiState) -> InputResult {
    let _ = key; // any key triggers skip (after floor check)
    let elapsed = exchange_ui
        .invoke_animation_start_ms
        .map(|start| now_millis().saturating_sub(start))
        .unwrap_or(0);

    if elapsed >= INVOKE_ANIMATION_SKIP_FLOOR_MS {
        exchange_ui.invoke_animation_start_ms = None;
        exchange_ui.set_phase(ExchangePhase::InvokeTrial);
    }
    InputResult::Continue
}

fn handle_sigils_list(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    let sigils = &state.storm_sigils;
    // Max selectable index: up to 1 beyond unlocked slots (for unlock action),
    // but capped at MAX_SIGIL_SLOTS - 1
    let max_slot =
        (sigils.slots_unlocked as usize).min(crate::stormglass::sigils::MAX_SIGIL_SLOTS - 1);

    match key.code {
        KeyCode::Up => {
            if exchange_ui.sigil_selected_slot > 0 {
                exchange_ui.sigil_selected_slot -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if exchange_ui.sigil_selected_slot < max_slot {
                exchange_ui.sigil_selected_slot += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            let slot = exchange_ui.sigil_selected_slot;
            if slot >= sigils.slots_unlocked as usize {
                // Locked slot (next unlockable) — go to unlock confirm (requires SG)
                if let Some(cost) = sigils.next_unlock_cost() {
                    if state.stormglass >= cost {
                        exchange_ui.set_phase(ExchangePhase::SigilUnlockConfirm);
                    }
                }
            } else if sigils.sigils[slot].is_some() {
                // Etched slot — reroll (requires SG)
                if state.stormglass >= ETCH_COST {
                    exchange_ui.sigil_target_slot = slot;
                    exchange_ui.set_phase(ExchangePhase::SigilRerollConfirm);
                }
            } else {
                // Empty slot — etch (requires SG)
                if state.stormglass >= ETCH_COST {
                    exchange_ui.sigil_target_slot = slot;
                    exchange_ui.set_phase(ExchangePhase::SigilEtchConfirm);
                }
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::Menu);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_sigil_unlock_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            if let Some(cost) = state.storm_sigils.next_unlock_cost() {
                if state.stormglass >= cost {
                    state.stormglass -= cost;
                    state.storm_sigils.slots_unlocked += 1;
                    return InputResult::NeedsSave;
                }
            }
            InputResult::Continue
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

/// Roll three sigils from today's pool and start the rolling animation.
fn start_sigil_roll(exchange_ui: &mut ExchangeUiState) {
    let mut rng = rand::rng();
    let pool = crate::stormglass::sigils::daily_sigil_pool();
    let choices = crate::stormglass::sigils::generate_sigil_choices(&mut rng, &pool);
    exchange_ui.sigil_choices = choices.map(Some);
    exchange_ui.sigil_pick_selected = 0;
    exchange_ui.sigil_animation_start_ms = Some(now_millis());
    exchange_ui.sigil_animation_skipped = false;
    exchange_ui.set_phase(ExchangePhase::SigilRolling);
}

fn handle_sigil_etch_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            if state.stormglass >= ETCH_COST {
                state.stormglass -= ETCH_COST;
                start_sigil_roll(exchange_ui);
                return InputResult::NeedsSave;
            }
            InputResult::Continue
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_sigil_reroll_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            if state.stormglass >= ETCH_COST {
                state.stormglass -= ETCH_COST;
                // Destroy current sigil
                let slot = exchange_ui.sigil_target_slot;
                state.storm_sigils.sigils[slot] = None;
                state.invalidate_bonuses();
                start_sigil_roll(exchange_ui);
                return InputResult::NeedsSave;
            }
            InputResult::Continue
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_sigil_pick(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            if exchange_ui.sigil_pick_selected > 0 {
                exchange_ui.sigil_pick_selected -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if exchange_ui.sigil_pick_selected < 2 {
                exchange_ui.sigil_pick_selected += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            let idx = exchange_ui.sigil_pick_selected;
            if let Some(sigil) = exchange_ui.sigil_choices[idx].take() {
                let slot = exchange_ui.sigil_target_slot;
                let event = SaveEvent::StormSigilActivated(format!(
                    "{} ({})",
                    sigil.effect.short_name(),
                    sigil.grade.label()
                ));
                exchange_ui.sigil_result = Some(sigil.clone());
                state.storm_sigils.sigils[slot] = Some(sigil);
                state.invalidate_bonuses();
                exchange_ui.set_phase(ExchangePhase::SigilResult);
                return InputResult::NeedsSaveWithEvent(event);
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::SigilForfeitConfirm);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_sigil_forfeit_confirm(key: KeyEvent, exchange_ui: &mut ExchangeUiState) -> InputResult {
    match key.code {
        KeyCode::Enter => {
            // Confirm forfeit — SG already gone, slot stays empty
            exchange_ui.sigil_choices = [None, None, None];
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            InputResult::Continue
        }
        _ => {
            // Esc or any other key — return to pick screen
            exchange_ui.set_phase(ExchangePhase::SigilPick);
            InputResult::Continue
        }
    }
}

fn handle_storm_lure_confirm(
    key: KeyEvent,
    exchange_ui: &mut ExchangeUiState,
    state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            if storm_lure_block(state.stormglass, &state.fishing).is_none() {
                state.stormglass -= STORM_LURE_COST;
                state.fishing.storm_lure_active = true;
                state.fishing.lure_miss_ramp = 0.0;
                exchange_ui.close();
                InputResult::NeedsSave
            } else {
                // Fishing goes on behind this screen, so the lure can become
                // unavailable while it is open. The menu says why.
                exchange_ui.set_phase(ExchangePhase::Menu);
                InputResult::Continue
            }
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            exchange_ui.set_phase(ExchangePhase::Menu);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_sigil_result(key: KeyEvent, exchange_ui: &mut ExchangeUiState) -> InputResult {
    match key.code {
        KeyCode::Enter | KeyCode::Esc => {
            exchange_ui.sigil_result = None;
            exchange_ui.sigil_choices = [None, None, None];
            exchange_ui.set_phase(ExchangePhase::SigilsList);
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

/// Minimum display time before skip is accepted (prevents key-repeat instant-skip).
const SIGIL_ANIMATION_SKIP_FLOOR_MS: u128 = 200;

/// Total animation duration before auto-transitioning to pick.
pub(crate) const SIGIL_ANIMATION_DURATION_MS: u128 = 4000;

fn handle_sigil_rolling(key: KeyEvent, exchange_ui: &mut ExchangeUiState) -> InputResult {
    let _ = key; // any key triggers skip (after floor check)
    let elapsed = exchange_ui
        .sigil_animation_start_ms
        .map(|start| now_millis().saturating_sub(start))
        .unwrap_or(0);

    if elapsed >= SIGIL_ANIMATION_SKIP_FLOOR_MS {
        exchange_ui.sigil_animation_start_ms = None;
        exchange_ui.sigil_animation_skipped = false;
        exchange_ui.set_phase(ExchangePhase::SigilPick);
    }
    InputResult::Continue
}

/// Check if sigil animation has completed and should auto-transition to pick.
/// Called from the main game loop each tick.
pub fn check_sigil_animation_timeout(exchange_ui: &mut ExchangeUiState) {
    if exchange_ui.phase == ExchangePhase::InvokeTrialRolling {
        let elapsed = exchange_ui
            .invoke_animation_start_ms
            .map(|start| now_millis().saturating_sub(start))
            .unwrap_or(0);

        if elapsed >= INVOKE_ANIMATION_DURATION_MS {
            exchange_ui.invoke_animation_start_ms = None;
            exchange_ui.set_phase(ExchangePhase::InvokeTrial);
        }
        return;
    }

    if exchange_ui.phase != ExchangePhase::SigilRolling {
        return;
    }
    let elapsed = exchange_ui
        .sigil_animation_start_ms
        .map(|start| now_millis().saturating_sub(start))
        .unwrap_or(0);

    if elapsed >= SIGIL_ANIMATION_DURATION_MS {
        exchange_ui.sigil_animation_start_ms = None;
        exchange_ui.sigil_animation_skipped = false;
        exchange_ui.set_phase(ExchangePhase::SigilPick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::challenges::menu::ChallengeType;
    use crate::fixtures;
    use crate::input::harness::InputHarness;
    use crate::stormglass::sigils::{roll_sigil, SigilEffectType, MAX_SIGIL_SLOTS};
    use crate::ui::clock::freeze_at_millis;

    const NOW: u64 = 1_750_000_000_000;

    /// Exchange open on its menu with `stormglass` to spend.
    fn exchange(stormglass: u64) -> InputHarness {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.stormglass_discovered = true;
        h.state.stormglass = stormglass;
        h.char('g');
        assert!(h.exchange_ui.open);
        h
    }

    /// Exchange on the sigils list with `unlocked` empty slots.
    fn sigils(stormglass: u64, unlocked: u8) -> InputHarness {
        let mut h = exchange(stormglass);
        h.state.storm_sigils.slots_unlocked = unlocked;
        h.replay("Down Down Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
        h
    }

    /// A sigil etch paid for and waiting on the pick screen.
    fn sigil_pick() -> InputHarness {
        let mut h = sigils(ETCH_COST, 1);
        {
            let _clock = freeze_at_millis(NOW);
            h.replay("Enter y");
        }
        let _clock = freeze_at_millis(NOW + SIGIL_ANIMATION_SKIP_FLOOR_MS as u64);
        h.replay("Space");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilPick);
        h
    }

    /// A trial paid for and waiting on the pick screen.
    fn trial_pick() -> InputHarness {
        let mut h = exchange(INVOKE_TRIAL_COST);
        {
            let _clock = freeze_at_millis(NOW);
            h.replay("Enter y");
        }
        let _clock = freeze_at_millis(NOW + INVOKE_ANIMATION_SKIP_FLOOR_MS as u64);
        h.replay("Space");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::InvokeTrial);
        h
    }

    #[test]
    fn menu_selection_clamps_and_esc_closes() {
        let mut h = exchange(0);
        h.replay("Up");
        assert_eq!(h.exchange_ui.selected_item, 0);
        h.replay("Down Down Down Down Down Down");
        assert_eq!(h.exchange_ui.selected_item, EXCHANGE_MENU_ITEMS - 1);
        h.replay("Up x");
        assert_eq!(h.exchange_ui.selected_item, EXCHANGE_MENU_ITEMS - 2);
        assert_eq!(h.replay("Esc"), InputResult::Continue);
        assert!(!h.exchange_ui.open);
    }

    // ── Chrono Surge ────────────────────────────────────────────────

    #[test]
    fn chrono_surge_charges_the_chosen_duration_and_starts_it() {
        for (i, (ticks, cost, label)) in CHRONO_SURGE_OPTIONS.into_iter().enumerate() {
            let mut h = exchange(cost + 3);
            h.replay("Down Enter");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::ChronoSurge);
            for _ in 0..i {
                h.replay("Down");
            }
            assert_eq!(
                h.replay("Enter"),
                InputResult::StartChronoSurge { ticks },
                "{label}"
            );
            assert_eq!(h.state.stormglass, 3, "{label}");
            assert!(!h.exchange_ui.open);
        }
    }

    #[test]
    fn chrono_surge_is_refused_one_stormglass_short() {
        let (_, cost, _) = CHRONO_SURGE_OPTIONS[0];
        let mut h = exchange(cost - 1);
        assert_eq!(h.replay("Down Enter Enter"), InputResult::Continue);
        assert_eq!(h.state.stormglass, cost - 1);
        assert_eq!(h.exchange_ui.phase, ExchangePhase::ChronoSurge);
    }

    #[test]
    fn chrono_surge_selection_clamps_and_esc_returns_to_the_menu() {
        let mut h = exchange(0);
        h.replay("Down Enter Up");
        assert_eq!(h.exchange_ui.surge_selected, 0);
        h.replay("Down Down Down Down Down Down x");
        assert_eq!(h.exchange_ui.surge_selected, CHRONO_SURGE_OPTIONS.len() - 1);
        h.replay("Up Esc");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);
        assert!(h.exchange_ui.open);
    }

    // ── Invoke Trial ────────────────────────────────────────────────

    #[test]
    fn invoke_trial_needs_the_cost_and_three_available_types() {
        let mut h = exchange(INVOKE_TRIAL_COST - 1);
        h.replay("Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);

        // Of the 14 invokable types, leave only two that are not pending.
        let mut h = exchange(INVOKE_TRIAL_COST);
        for ct in [
            ChallengeType::Chess,
            ChallengeType::Morris,
            ChallengeType::Gomoku,
            ChallengeType::Minesweeper,
            ChallengeType::Rune,
            ChallengeType::Go,
            ChallengeType::FlappyBird,
            ChallengeType::Snake,
            ChallengeType::Jezzball,
            ChallengeType::RunicShift,
            ChallengeType::Sudoku,
            ChallengeType::ShardFusion,
        ] {
            h.state.challenge_menu.add_challenge(create_challenge(&ct));
        }
        h.replay("Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);

        // Freeing one more makes three: allowed.
        let last = h.state.challenge_menu.challenges.pop().unwrap();
        h.replay("Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::InvokeTrialConfirm);
        h.state.challenge_menu.add_challenge(last);
        assert_eq!(h.replay("Y"), InputResult::Continue);
        assert_eq!(h.state.stormglass, INVOKE_TRIAL_COST);
        assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);
    }

    #[test]
    fn invoke_trial_confirm_cancels_free_of_charge() {
        for key in ["n", "N", "Esc"] {
            let mut h = exchange(INVOKE_TRIAL_COST);
            h.replay("Enter x");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::InvokeTrialConfirm);
            assert_eq!(h.replay(key), InputResult::Continue);
            assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);
            assert_eq!(h.state.stormglass, INVOKE_TRIAL_COST);
        }
    }

    #[test]
    fn invoke_trial_charges_once_and_offers_three_types_not_already_pending() {
        let _clock = freeze_at_millis(NOW);
        let mut h = exchange(INVOKE_TRIAL_COST + 5);
        h.state
            .challenge_menu
            .add_challenge(create_challenge(&ChallengeType::Chess));
        assert_eq!(h.replay("Enter Y"), InputResult::NeedsSave);

        assert_eq!(h.state.stormglass, 5);
        assert_eq!(h.exchange_ui.phase, ExchangePhase::InvokeTrialRolling);
        assert_eq!(h.exchange_ui.invoke_animation_start_ms, Some(NOW as u128));
        let types: Vec<_> = h
            .exchange_ui
            .trial_options
            .iter()
            .map(|o| o.challenge_type.clone())
            .collect();
        assert_eq!(types.len(), TRIAL_OPTION_COUNT);
        assert!(!types.contains(&ChallengeType::Chess));
    }

    #[test]
    fn picking_a_trial_adds_it_and_opens_the_challenge_menu() {
        let mut h = trial_pick();
        h.replay("Up");
        assert_eq!(h.exchange_ui.trial_selected, 0);
        h.replay("Down Down Down Down Up x");
        assert_eq!(h.exchange_ui.trial_selected, 1);
        let picked = h.exchange_ui.trial_options[1].challenge_type.clone();

        h.replay("Enter");
        assert!(!h.exchange_ui.open);
        assert!(h.state.challenge_menu.is_open);
        let pending = &h.state.challenge_menu.challenges;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].challenge_type, picked);
    }

    #[test]
    fn discovery_during_a_paid_roll_does_not_duplicate_the_pick() {
        let mut h = trial_pick();
        let picked = &h.exchange_ui.trial_options[0].challenge_type;
        h.state
            .challenge_menu
            .add_challenge(create_challenge(picked));
        h.replay("Enter");
        assert_eq!(h.state.challenge_menu.challenges.len(), 1);
        assert!(h.state.challenge_menu.is_open);
    }

    #[test]
    fn forfeiting_a_trial_needs_a_second_confirmation() {
        let mut h = trial_pick();
        h.replay("Esc");
        assert_eq!(
            h.exchange_ui.phase,
            ExchangePhase::InvokeTrialForfeitConfirm
        );
        // Backing out keeps the options that were paid for.
        h.replay("Esc");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::InvokeTrial);
        assert_eq!(h.exchange_ui.trial_options.len(), TRIAL_OPTION_COUNT);

        h.replay("Esc Enter");
        assert!(!h.exchange_ui.open);
        assert!(h.state.challenge_menu.challenges.is_empty());
        assert_eq!(h.state.stormglass, 0, "a forfeit is not refunded");
    }

    // ── Storm Sigils ────────────────────────────────────────────────

    #[test]
    fn sigil_list_reaches_one_past_the_unlocked_slots() {
        for (unlocked, last) in [(0, 0), (2, 2), (MAX_SIGIL_SLOTS as u8, MAX_SIGIL_SLOTS - 1)] {
            let mut h = sigils(0, unlocked);
            for _ in 0..MAX_SIGIL_SLOTS + 1 {
                h.replay("Down");
            }
            assert_eq!(h.exchange_ui.sigil_selected_slot, last);
        }
        let mut h = sigils(0, 2);
        h.replay("Down Up Up x");
        assert_eq!(h.exchange_ui.sigil_selected_slot, 0);
        h.replay("Esc");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);
    }

    #[test]
    fn unlocking_a_slot_charges_its_cost() {
        let cost = sigils(0, 1).state.storm_sigils.next_unlock_cost().unwrap();

        let mut h = sigils(cost - 1, 1);
        h.replay("Down Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);

        for key in ["n", "N", "Esc"] {
            let mut h = sigils(cost, 1);
            h.replay("Down Enter x");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilUnlockConfirm);
            assert_eq!(h.replay(key), InputResult::Continue);
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
            assert_eq!(h.state.storm_sigils.slots_unlocked, 1);
            assert_eq!(h.state.stormglass, cost);
        }

        let mut h = sigils(cost + 9, 1);
        assert_eq!(h.replay("Down Enter y"), InputResult::NeedsSave);
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
        assert_eq!(h.state.storm_sigils.slots_unlocked, 2);
        assert_eq!(h.state.stormglass, 9);
    }

    #[test]
    fn etching_and_rerolling_are_refused_one_stormglass_short() {
        for etched in [false, true] {
            let mut h = sigils(ETCH_COST - 1, 1);
            if etched {
                h.state.storm_sigils.sigils[0] = Some(roll_sigil(SigilEffectType::ALL[0], 0.5));
            }
            h.replay("Enter");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
        }
    }

    #[test]
    fn etch_charges_once_and_writes_the_picked_sigil() {
        let mut h = sigil_pick();
        assert_eq!(h.state.stormglass, 0);
        assert!(h.exchange_ui.sigil_choices.iter().all(Option::is_some));

        h.replay("Up");
        assert_eq!(h.exchange_ui.sigil_pick_selected, 0);
        h.replay("Down Down Down x");
        assert_eq!(h.exchange_ui.sigil_pick_selected, 2);
        h.replay("Up");
        let picked = h.exchange_ui.sigil_choices[1].clone().unwrap();

        let name = format!("{} ({})", picked.effect.short_name(), picked.grade.label());
        assert_eq!(
            h.replay("Enter"),
            InputResult::NeedsSaveWithEvent(SaveEvent::StormSigilActivated(name))
        );
        let etched = h.state.storm_sigils.sigils[0].as_ref().unwrap();
        assert_eq!((etched.effect, etched.value), (picked.effect, picked.value));
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilResult);
        assert!(h.exchange_ui.sigil_result.is_some());

        h.replay("x");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilResult);
        h.replay("Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
        assert!(h.exchange_ui.sigil_result.is_none());
        assert!(h.exchange_ui.sigil_choices.iter().all(Option::is_none));
    }

    #[test]
    fn forfeiting_an_etch_needs_a_second_confirmation() {
        let mut h = sigil_pick();
        h.replay("Esc");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilForfeitConfirm);
        h.replay("x");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilPick);
        assert!(h.exchange_ui.sigil_choices.iter().all(Option::is_some));

        h.replay("Esc Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
        assert!(h.exchange_ui.sigil_choices.iter().all(Option::is_none));
        assert!(h.state.storm_sigils.sigils[0].is_none());
        assert_eq!(h.state.stormglass, 0, "a forfeit is not refunded");
    }

    #[test]
    fn reroll_destroys_the_old_sigil_only_when_confirmed() {
        let _clock = freeze_at_millis(NOW);
        let mut h = sigils(ETCH_COST, 2);
        h.state.storm_sigils.sigils[1] = Some(roll_sigil(SigilEffectType::ALL[0], 0.5));
        h.replay("Down");

        for key in ["n", "N", "Esc"] {
            h.replay("Enter x");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilRerollConfirm);
            assert_eq!(h.replay(key), InputResult::Continue);
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
            assert!(h.state.storm_sigils.sigils[1].is_some());
            assert_eq!(h.state.stormglass, ETCH_COST);
        }

        assert_eq!(h.replay("Enter y"), InputResult::NeedsSave);
        assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilRolling);
        assert_eq!(h.exchange_ui.sigil_target_slot, 1);
        assert_eq!(h.exchange_ui.sigil_animation_start_ms, Some(NOW as u128));
        assert!(h.state.storm_sigils.sigils[1].is_none());
        assert_eq!(h.state.stormglass, 0);
    }

    /// A cloud pull can swap in a poorer hero while a confirmation is open.
    #[test]
    fn a_purchase_that_became_too_expensive_is_refused_and_not_saved() {
        for (script, cost) in [
            ("Enter", INVOKE_TRIAL_COST),
            ("Down Down Enter Enter", ETCH_COST),   // etch
            ("Down Down Enter Down Enter", 50_000), // second slot
            ("Down Down Down Enter", STORM_LURE_COST),
        ] {
            let mut h = exchange(cost);
            h.state.storm_sigils.slots_unlocked = 1;
            h.state.fishing.rank = 40;
            h.replay(script);
            h.state.stormglass = cost - 1;
            assert_eq!(h.replay("y"), InputResult::Continue, "{script}");
            assert_eq!(h.state.stormglass, cost - 1, "{script}");
            assert_eq!(h.state.storm_sigils.slots_unlocked, 1, "{script}");
            assert!(!h.state.fishing.storm_lure_active, "{script}");
        }
    }

    #[test]
    fn etch_confirm_cancels_free_of_charge() {
        for key in ["n", "N", "Esc"] {
            let mut h = sigils(ETCH_COST, 1);
            h.replay("Enter x");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilEtchConfirm);
            assert_eq!(h.replay(key), InputResult::Continue);
            assert_eq!(h.exchange_ui.phase, ExchangePhase::SigilsList);
            assert_eq!(h.state.stormglass, ETCH_COST);
        }
    }

    // ── Rolling animations (frozen clock) ───────────────────────────

    /// Key skips are ignored below the floor (so key-repeat on the confirm
    /// cannot skip the reveal) and accepted exactly at it.
    #[test]
    fn rolling_animations_accept_a_skip_only_from_the_floor() {
        for (script, floor, rolling, pick) in [
            (
                "Enter y",
                INVOKE_ANIMATION_SKIP_FLOOR_MS,
                ExchangePhase::InvokeTrialRolling,
                ExchangePhase::InvokeTrial,
            ),
            (
                "Down Down Enter Enter y",
                SIGIL_ANIMATION_SKIP_FLOOR_MS,
                ExchangePhase::SigilRolling,
                ExchangePhase::SigilPick,
            ),
        ] {
            let mut h = exchange(ETCH_COST);
            h.state.storm_sigils.slots_unlocked = 1;
            {
                let _clock = freeze_at_millis(NOW);
                h.replay(script);
            }
            {
                let _clock = freeze_at_millis(NOW + floor as u64 - 1);
                h.replay("y");
                assert_eq!(h.exchange_ui.phase, rolling);
            }
            let _clock = freeze_at_millis(NOW + floor as u64);
            h.replay("y");
            assert_eq!(h.exchange_ui.phase, pick);
            assert!(h.exchange_ui.invoke_animation_start_ms.is_none());
            assert!(h.exchange_ui.sigil_animation_start_ms.is_none());
        }
    }

    #[test]
    fn rolling_animations_time_out_exactly_at_their_duration() {
        for (duration, rolling, pick) in [
            (
                INVOKE_ANIMATION_DURATION_MS,
                ExchangePhase::InvokeTrialRolling,
                ExchangePhase::InvokeTrial,
            ),
            (
                SIGIL_ANIMATION_DURATION_MS,
                ExchangePhase::SigilRolling,
                ExchangePhase::SigilPick,
            ),
        ] {
            let mut ui = ExchangeUiState::new();
            ui.set_phase(rolling);
            ui.invoke_animation_start_ms = Some(NOW as u128);
            ui.sigil_animation_start_ms = Some(NOW as u128);
            {
                let _clock = freeze_at_millis(NOW + duration as u64 - 1);
                check_sigil_animation_timeout(&mut ui);
                assert_eq!(ui.phase, rolling);
            }
            let _clock = freeze_at_millis(NOW + duration as u64);
            check_sigil_animation_timeout(&mut ui);
            assert_eq!(ui.phase, pick);
        }

        // Every other phase is left alone, however stale the start time is.
        let mut ui = ExchangeUiState::new();
        ui.sigil_animation_start_ms = Some(0);
        check_sigil_animation_timeout(&mut ui);
        assert_eq!(ui.phase, ExchangePhase::Menu);
    }

    // ── Storm Lure ──────────────────────────────────────────────────

    fn lure_ready() -> InputHarness {
        let mut h = exchange(STORM_LURE_COST);
        h.state.fishing.rank = 40;
        h.replay("Down Down Down");
        h
    }

    #[test]
    fn storm_lure_is_offered_only_when_every_requirement_is_met() {
        type Block = fn(&mut GameState);
        let blocks: [(&str, Block); 5] = [
            ("cost", |s| s.stormglass -= 1),
            ("rank", |s| s.fishing.rank = 39),
            ("active", |s| s.fishing.storm_lure_active = true),
            ("caught", |s| s.fishing.leviathan_caught = true),
            ("encounters", |s| s.fishing.leviathan_encounters = 10),
        ];
        for (name, block) in blocks {
            let mut h = lure_ready();
            block(&mut h.state);
            h.replay("Enter");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu, "{name}");

            // The hunt goes on behind the confirmation, so it checks again.
            let mut h = lure_ready();
            h.replay("Enter");
            block(&mut h.state);
            let (stormglass, active) = (h.state.stormglass, h.state.fishing.storm_lure_active);
            assert_eq!(h.replay("y"), InputResult::Continue, "{name}");
            assert_eq!(h.state.stormglass, stormglass, "{name}");
            assert_eq!(h.state.fishing.storm_lure_active, active, "{name}");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu, "{name}");
        }
        let mut h = lure_ready();
        h.state.fishing.leviathan_encounters = 9;
        h.replay("Enter");
        assert_eq!(h.exchange_ui.phase, ExchangePhase::StormLureConfirm);
        h.replay("y");
        assert!(h.state.fishing.storm_lure_active);
    }

    #[test]
    fn storm_lure_purchase_charges_activates_and_resets_the_ramp() {
        for key in ["n", "N", "Esc"] {
            let mut h = lure_ready();
            h.replay("Enter x");
            assert_eq!(h.exchange_ui.phase, ExchangePhase::StormLureConfirm);
            assert_eq!(h.replay(key), InputResult::Continue);
            assert_eq!(h.exchange_ui.phase, ExchangePhase::Menu);
            assert_eq!(h.state.stormglass, STORM_LURE_COST);
            assert!(!h.state.fishing.storm_lure_active);
        }

        let mut h = lure_ready();
        h.state.fishing.lure_miss_ramp = 0.5;
        assert_eq!(h.replay("Enter y"), InputResult::NeedsSave);
        assert_eq!(h.state.stormglass, 0);
        assert!(h.state.fishing.storm_lure_active);
        assert_eq!(h.state.fishing.lure_miss_ramp, 0.0);
        assert!(!h.exchange_ui.open);
    }
}
