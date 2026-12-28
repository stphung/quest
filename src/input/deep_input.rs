//! The Deep overlay input handling.
//!
//! Handles keyboard input for all sub-views of The Deep overlay:
//! Hub (warband operations), NewMission (with squad staging), Roster,
//! Layers (infrastructure), EventResponse, and Recruit.

use super::types::InputResult;
use crate::core::clock::UtcTime;
use crate::core::game_state::GameState;
use crate::deep::types::{DeepState, DeepUiState, DeepView, MercStatus, MissionStatus};
use crate::deep::SquadAssignmentError;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// Top-level dispatcher for The Deep overlay input.
///
/// Routes input to the appropriate sub-view handler based on `deep_ui.view`.
/// Tab/BackTab cycle between navigable tabs from any view (except during squad staging).
pub(super) fn handle_deep(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
    game_state: &mut GameState,
    achievements: &mut crate::achievements::Achievements,
) -> InputResult {
    // Mission-complete modal: capture Enter and block background input.
    if !deep_state.session.pending_results.is_empty() {
        if matches!(key.code, KeyCode::Enter)
            && collect_pending_result(deep_state, deep_ui, game_state, 0)
        {
            return InputResult::NeedsSave;
        }
        return InputResult::Continue;
    }

    // Event modal: intercept input before tab cycling and view dispatch.
    if deep_ui.event_modal_open {
        return handle_event_response(key, deep_state, deep_ui);
    }

    // Clear any transient error message on the next key press.
    deep_ui.flash_message = None;

    // Every key belongs to the confirmation, including help and navigation.
    if deep_ui.promotion_pending {
        return handle_roster(key, deep_state, deep_ui, game_state, achievements);
    }

    // [?] toggles help panel from any view.
    if key.code == KeyCode::Char('?') {
        deep_ui.show_help = !deep_ui.show_help;
        return InputResult::Continue;
    }

    // Left/Right arrow cycling works from any view except during squad staging.
    if deep_ui.staging_mission_index.is_none() {
        match key.code {
            KeyCode::Right => {
                let new_view = deep_ui.view.next_tab();
                switch_view_with_deep(deep_ui, new_view, deep_state);
                return InputResult::Continue;
            }
            KeyCode::Left => {
                let new_view = deep_ui.view.prev_tab();
                switch_view_with_deep(deep_ui, new_view, deep_state);
                return InputResult::Continue;
            }
            _ => {}
        }
    }

    match deep_ui.view {
        DeepView::Active => handle_active_missions(key, deep_state, deep_ui, game_state),
        DeepView::NewMission => handle_deploy(key, deep_state, deep_ui),
        DeepView::Roster => handle_roster(key, deep_state, deep_ui, game_state, achievements),
        DeepView::Recruit => handle_recruit(key, deep_state, deep_ui),
        DeepView::Infrastructure => handle_infrastructure(key, deep_state, deep_ui),
        DeepView::EventResponse => {
            // Events are rendered as a modal; this arm is unreachable.
            InputResult::Continue
        }
    }
}

// ── Hub View ────────────────────────────────────────────────────────────────────

enum HubSelection {
    Completed(usize),
    Active(usize),
}

/// Active mission order used by the Hub UI: pending events first, then earliest completion.
fn hub_active_display_order(deep_state: &DeepState) -> Vec<usize> {
    let now = UtcTime::now();
    let mut order: Vec<(usize, bool, u64)> = deep_state
        .session
        .active_missions
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let has_event = m.has_pending_event();
            let remaining = (m.ends_at - now).as_secs().max(0) as u64;
            (i, has_event, remaining)
        })
        .collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    order.into_iter().map(|(idx, _, _)| idx).collect()
}

/// Map hub cursor index to the UI-visible mission ordering.
/// Hub render order is: completed results first, then sorted active missions.
fn map_hub_selection(deep_state: &DeepState, selected_index: usize) -> Option<HubSelection> {
    let pending_count = deep_state.session.pending_results.len();
    if selected_index < pending_count {
        return Some(HubSelection::Completed(selected_index));
    }

    let active_display_idx = selected_index - pending_count;
    let active_order = hub_active_display_order(deep_state);
    active_order
        .get(active_display_idx)
        .copied()
        .map(HubSelection::Active)
}

fn handle_roster(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
    game_state: &GameState,
    achievements: &mut crate::achievements::Achievements,
) -> InputResult {
    // ── Promotion confirmation mode ──
    if deep_ui.promotion_pending {
        match key.code {
            KeyCode::Enter => {
                let guild_rank = deep_state.persistent.guild_rank;
                let merc_id = deep_state
                    .session
                    .roster
                    .values()
                    .filter(|m| !matches!(m.status, MercStatus::Lost))
                    .nth(deep_ui.selected_index)
                    .map(|m| m.id);
                deep_ui.promotion_pending = false;
                if let Some(id) = merc_id {
                    match crate::deep::promote_merc_by_id(id, &mut deep_state.session, guild_rank) {
                        Ok((name, quality_name, cost)) => {
                            deep_ui.flash_message = Some(format!(
                                "{} promoted to {}! (-{} Marks)",
                                name, quality_name, cost,
                            ));
                            return InputResult::NeedsSave;
                        }
                        Err(e) => {
                            let msg = match e {
                                crate::deep::PromotionError::AlreadyElite => {
                                    "Already at Elite quality.".to_string()
                                }
                                crate::deep::PromotionError::InsufficientMissions {
                                    need, ..
                                } => format!("Need {} missions completed.", need),
                                crate::deep::PromotionError::InsufficientRank { need, .. } => {
                                    format!("Need Guild Rank {}.", need)
                                }
                                crate::deep::PromotionError::InsufficientMarks { need, have } => {
                                    format!("Need {} Marks (have {}).", need, have)
                                }
                            };
                            deep_ui.flash_message = Some(msg);
                            return InputResult::Continue;
                        }
                    }
                }
                return InputResult::Continue;
            }
            _ => {
                deep_ui.promotion_pending = false;
                return InputResult::Continue;
            }
        }
    }

    match key.code {
        KeyCode::Char('p') | KeyCode::Char('P') => {
            if let Some(merc) = deep_state
                .session
                .roster
                .values()
                .filter(|m| !matches!(m.status, MercStatus::Lost))
                .nth(deep_ui.selected_index)
            {
                match crate::deep::can_promote(
                    merc,
                    deep_state.persistent.guild_rank,
                    deep_state.session.warband_marks,
                ) {
                    Ok(_) => {
                        deep_ui.promotion_pending = true;
                    }
                    Err(e) => {
                        let msg = match e {
                            crate::deep::PromotionError::AlreadyElite => {
                                "Already at Elite quality.".to_string()
                            }
                            crate::deep::PromotionError::InsufficientMissions { need, have } => {
                                format!("Need {} missions (have {}).", need, have)
                            }
                            crate::deep::PromotionError::InsufficientRank { need, .. } => {
                                format!("Need Guild Rank {}.", need)
                            }
                            crate::deep::PromotionError::InsufficientMarks { need, have } => {
                                format!("Need {} Marks (have {}).", need, have)
                            }
                        };
                        deep_ui.flash_message = Some(msg);
                    }
                }
            }
            InputResult::Continue
        }
        KeyCode::Char('g') | KeyCode::Char('G') => {
            match crate::deep::try_upgrade_guild_rank(
                &mut deep_state.persistent,
                &mut deep_state.session,
            ) {
                Ok(new_rank) => {
                    achievements
                        .on_deep_guild_rank_up(new_rank.0 as u32, Some(&game_state.character_name));
                    deep_ui.flash_message = Some(format!(
                        "Guild promoted to Rank {} — {}!",
                        new_rank.0,
                        new_rank.display_name(),
                    ));
                    InputResult::NeedsSave
                }
                Err(e) => {
                    let msg = match e {
                        crate::deep::GuildUpgradeError::AlreadyMaxRank => {
                            "Already at maximum guild rank.".to_string()
                        }
                        crate::deep::GuildUpgradeError::LayerRequirementNotMet {
                            required_layer,
                        } => {
                            format!("Need Layer {} breakthrough first.", required_layer)
                        }
                        crate::deep::GuildUpgradeError::InsufficientMarks {
                            required,
                            available,
                        } => {
                            format!("Need {} Marks (have {}).", required, available)
                        }
                    };
                    deep_ui.flash_message = Some(msg);
                    InputResult::Continue
                }
            }
        }
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            deep_ui.promotion_pending = false;
            InputResult::Continue
        }
        KeyCode::Down => {
            let count = deep_state
                .session
                .roster
                .values()
                .filter(|m| !matches!(m.status, MercStatus::Lost))
                .count();
            if count > 0 && deep_ui.selected_index + 1 < count {
                deep_ui.selected_index += 1;
            }
            deep_ui.promotion_pending = false;
            InputResult::Continue
        }
        KeyCode::Esc | KeyCode::Char('d') | KeyCode::Char('D') => {
            deep_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_recruit(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            InputResult::Continue
        }
        KeyCode::Down => {
            let count = deep_state.session.recruit_pool.candidates.len();
            if count > 0 && deep_ui.selected_index + 1 < count {
                deep_ui.selected_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            let idx = deep_ui.selected_index;
            let pool = &deep_state.session.recruit_pool;
            if idx < pool.candidates.len() {
                let max_roster = deep_state.persistent.guild_rank.max_roster() as usize;
                let occupied_slots = deep_state
                    .session
                    .roster
                    .values()
                    .filter(|m| !matches!(m.status, MercStatus::Lost))
                    .count();
                if occupied_slots >= max_roster {
                    return InputResult::Continue;
                }
                let cost = pool.recruit_costs.get(idx).copied().unwrap_or(0);
                if cost > 0 && !deep_state.session.spend_marks(cost) {
                    return InputResult::Continue;
                }
                let mut merc = deep_state.session.recruit_pool.candidates.remove(idx);
                deep_state.session.recruit_pool.recruit_costs.remove(idx);
                merc.id = deep_state.persistent.next_merc_id();
                let merc_id = merc.id;
                deep_state.session.roster.insert(merc_id, merc);

                let now = UtcTime::now();
                let mut rng = rand::rng();
                let _ = crate::deep::missions::maybe_refresh_mission_pool(
                    &mut deep_state.session,
                    &deep_state.persistent,
                    now,
                    &mut rng,
                );

                let remaining = deep_state.session.recruit_pool.candidates.len();
                if deep_ui.selected_index >= remaining && remaining > 0 {
                    deep_ui.selected_index = remaining - 1;
                }
                InputResult::NeedsSave
            } else {
                InputResult::Continue
            }
        }
        KeyCode::Esc | KeyCode::Char('d') | KeyCode::Char('D') => {
            deep_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn collect_pending_result(
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
    game_state: &mut GameState,
    pending_idx: usize,
) -> bool {
    if pending_idx >= deep_state.session.pending_results.len() {
        return false;
    }

    // Apply character rewards before removing the result.
    let mission = &deep_state.session.pending_results[pending_idx];
    if let Some(ref result) = mission.result {
        if result.xp_earned > 0 {
            game_state.character_xp += result.xp_earned as u64;
        }
    }

    deep_state.session.pending_results.remove(pending_idx);

    // Lost mercs remain visible until all result modals are acknowledged.
    if deep_state.session.pending_results.is_empty() {
        let _ = crate::deep::purge_lost_mercs(&mut deep_state.session.roster);
    }

    // Clamp selection on the Active tab.
    if matches!(deep_ui.view, DeepView::Active) {
        let total =
            deep_state.session.active_missions.len() + deep_state.session.pending_results.len();
        if total == 0 {
            deep_ui.selected_index = 0;
        } else if deep_ui.selected_index >= total {
            deep_ui.selected_index = total - 1;
        }
    }

    true
}

// ── New Mission View ────────────────────────────────────────────────────────────

fn handle_deploy(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    // If we're in squad staging mode, delegate to squad assignment handler.
    if deep_ui.staging_mission_index.is_some() {
        return handle_squad_assignment(key, deep_state, deep_ui);
    }

    handle_mission_pool(key, deep_state, deep_ui)
}

fn handle_active_missions(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
    game_state: &mut GameState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            InputResult::Continue
        }
        KeyCode::Down => {
            let mission_count =
                deep_state.session.active_missions.len() + deep_state.session.pending_results.len();
            if mission_count > 0 && deep_ui.selected_index + 1 < mission_count {
                deep_ui.selected_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            match map_hub_selection(deep_state, deep_ui.selected_index) {
                Some(HubSelection::Completed(pending_idx)) => {
                    if collect_pending_result(deep_state, deep_ui, game_state, pending_idx) {
                        return InputResult::NeedsSave;
                    }
                }
                Some(HubSelection::Active(active_idx)) => {
                    if let Some(mission) = deep_state.session.active_missions.get(active_idx) {
                        if mission.has_pending_event() {
                            deep_ui.event_mission_id = Some(mission.id);
                            deep_ui.event_choice_index = 0;
                            deep_ui.event_modal_open = true;
                            deep_ui.event_visit_count = deep_ui.event_visit_count.saturating_add(1);
                        } else {
                            deep_ui.flash_message =
                                Some("No action yet. Wait for the mission to end.".to_string());
                        }
                    }
                }
                None => {}
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            deep_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_mission_pool(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            InputResult::Continue
        }
        KeyCode::Down => {
            let count = deep_state.session.available_missions.len();
            if count > 0 && deep_ui.selected_index + 1 < count {
                deep_ui.selected_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            let count = deep_state.session.available_missions.len();
            if deep_ui.selected_index < count {
                // Check concurrent mission limit.
                let active = deep_state.session.active_mission_count() as u32;
                let max = crate::deep::effective_concurrent_missions(
                    deep_state.persistent.guild_rank,
                    deep_state.persistent.deepest_layer_reached,
                );
                if active < max {
                    deep_ui.staging_mission_index = Some(deep_ui.selected_index);
                    deep_ui.staged_offer =
                        Some(deep_state.session.available_missions[deep_ui.selected_index].clone());
                    deep_ui.staged_squad.clear();
                    deep_ui.selected_index = 0; // Reset cursor for roster browsing.
                } else {
                    deep_ui.flash_message = Some(crate::deep::texts::mission_slots_full_text(
                        active,
                        &deep_state.persistent,
                    ));
                }
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            deep_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

// ── Squad Assignment (sub-mode of New Mission) ──────────────────────────────────

fn handle_squad_assignment(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    let available_mercs: Vec<u64> = deep_state
        .session
        .roster
        .values()
        .filter(|m| m.is_available())
        .map(|m| m.id)
        .collect();

    match key.code {
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            InputResult::Continue
        }
        KeyCode::Down => {
            if !available_mercs.is_empty() && deep_ui.selected_index + 1 < available_mercs.len() {
                deep_ui.selected_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Char(' ') => {
            // Toggle merc selection.
            if let Some(&merc_id) = available_mercs.get(deep_ui.selected_index) {
                if let Some(pos) = deep_ui.staged_squad.iter().position(|&id| id == merc_id) {
                    deep_ui.staged_squad.remove(pos);
                } else {
                    // Cap squad size at 5.
                    if deep_ui.staged_squad.len() < 5 {
                        deep_ui.staged_squad.push(merc_id);
                    } else {
                        deep_ui.flash_message = Some("Squad full (5/5)".into());
                    }
                }
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            // Confirm and launch the mission if squad is non-empty.
            if deep_ui.staged_squad.is_empty() {
                deep_ui.flash_message = Some("Select at least one merc with [Space]".to_string());
                return InputResult::Continue;
            }

            if let Some(mission_idx) = deep_ui.staging_mission_index {
                if deep_ui.staged_offer.as_ref().is_some_and(|offer| {
                    deep_state.session.available_missions.get(mission_idx) == Some(offer)
                }) {
                    let now = UtcTime::now();
                    if let Err(SquadAssignmentError::InsufficientMarks {
                        required,
                        available,
                    }) = crate::deep::launch_mission(
                        &mut deep_state.session,
                        &mut deep_state.persistent,
                        mission_idx,
                        &deep_ui.staged_squad,
                        now,
                    ) {
                        deep_ui.flash_message = Some(format!(
                            "Not enough Marks! Need {required} but have {available}"
                        ));
                        return InputResult::Continue;
                    }

                    // Rolling refill: keep mission roles balanced after each launch.
                    let mut refill_rng = rand::rng();
                    let _ = crate::deep::missions::maybe_refresh_mission_pool(
                        &mut deep_state.session,
                        &deep_state.persistent,
                        now,
                        &mut refill_rng,
                    );

                    // Clean up staging state and switch to Active tab.
                    deep_ui.staging_mission_index = None;
                    deep_ui.staged_offer = None;
                    deep_ui.staged_squad.clear();
                    deep_ui.view = DeepView::Active;
                    deep_ui.selected_index = 0;

                    return InputResult::NeedsSave;
                }
            }

            // Another squad can clear a layer and replace the offer while we pick.
            deep_ui.flash_message = Some("Offers changed. Choose a mission again.".into());
            deep_ui.selected_index = 0;
            deep_ui.staging_mission_index = None;
            deep_ui.staged_offer = None;
            deep_ui.staged_squad.clear();
            InputResult::Continue
        }
        KeyCode::Esc => {
            // Cancel squad assignment, return to mission list.
            deep_ui.staging_mission_index = None;
            deep_ui.staged_offer = None;
            deep_ui.staged_squad.clear();
            deep_ui.selected_index = 0;
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

// ── Event Response View ─────────────────────────────────────────────────────────

fn handle_event_response(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    // Handle Esc before early returns so it works even when no event is active.
    if matches!(key.code, KeyCode::Esc) {
        deep_ui.event_mission_id = None;
        deep_ui.event_modal_open = false;
        return InputResult::Continue;
    }

    let mission_id = match deep_ui.event_mission_id {
        Some(id) => id,
        None => {
            deep_ui.event_modal_open = false;
            return InputResult::Continue;
        }
    };

    // Find the mission and its pending event.
    let mission = match deep_state.session.find_mission_mut(mission_id) {
        Some(m) => m,
        None => {
            deep_ui.event_modal_open = false;
            deep_ui.event_mission_id = None;
            return InputResult::Continue;
        }
    };

    // Find the first unresolved event.
    let event_idx = mission.events.iter().position(|e| !e.is_resolved());

    let event_idx = match event_idx {
        Some(idx) => idx,
        None => {
            // No pending events — close modal.
            mission.status = MissionStatus::Active;
            deep_ui.event_modal_open = false;
            deep_ui.event_mission_id = None;
            return InputResult::Continue;
        }
    };

    let choice_count = mission.events[event_idx].choices.len();

    match key.code {
        KeyCode::Char('1') if choice_count > 0 => {
            mission.events[event_idx].resolved_choice = Some(0);
            transition_after_event_resolve(mission, deep_ui);
            InputResult::NeedsSave
        }
        KeyCode::Char('2') if choice_count > 1 => {
            mission.events[event_idx].resolved_choice = Some(1);
            transition_after_event_resolve(mission, deep_ui);
            InputResult::NeedsSave
        }
        KeyCode::Char('3') if choice_count > 2 => {
            mission.events[event_idx].resolved_choice = Some(2);
            transition_after_event_resolve(mission, deep_ui);
            InputResult::NeedsSave
        }
        KeyCode::Up => {
            if deep_ui.event_choice_index > 0 {
                deep_ui.event_choice_index -= 1;
            }
            InputResult::Continue
        }
        KeyCode::Down => {
            if choice_count > 0 && deep_ui.event_choice_index + 1 < choice_count {
                deep_ui.event_choice_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            // Confirm currently highlighted choice.
            if deep_ui.event_choice_index < choice_count {
                mission.events[event_idx].resolved_choice = Some(deep_ui.event_choice_index);
                transition_after_event_resolve(mission, deep_ui);
                return InputResult::NeedsSave;
            }
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

/// After resolving an event, transition the mission back to Active and close the modal.
fn transition_after_event_resolve(mission: &mut crate::deep::Mission, deep_ui: &mut DeepUiState) {
    // If no more unresolved events, set mission back to Active.
    if mission.unresolved_event_count() == 0 {
        mission.status = MissionStatus::Active;
    }
    deep_ui.event_modal_open = false;
    deep_ui.event_mission_id = None;
    deep_ui.event_choice_index = 0;
}

// ── Infrastructure (Layers) View ────────────────────────────────────────────────

fn handle_infrastructure(
    key: KeyEvent,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
) -> InputResult {
    match key.code {
        KeyCode::Up => {
            deep_ui.selected_index = deep_ui.selected_index.saturating_sub(1);
            InputResult::Continue
        }
        KeyCode::Down => {
            let count = deep_state.persistent.layers.len();
            if count > 0 && deep_ui.selected_index + 1 < count {
                deep_ui.selected_index += 1;
            }
            InputResult::Continue
        }
        KeyCode::Esc | KeyCode::Char('d') | KeyCode::Char('D') => {
            deep_ui.close();
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

// ── View switching with visit counter ──────────────────────────────────────────

/// Switch to a new view, resetting selection and incrementing the visit counter.
fn switch_view_with_deep(ui: &mut DeepUiState, target: DeepView, deep: &DeepState) {
    ui.view = target;
    if target == DeepView::Infrastructure {
        let frontier = deep.persistent.frontier_layer() as usize;
        ui.selected_index = frontier
            .saturating_sub(1)
            .min(deep.persistent.layers.len().saturating_sub(1));
    } else {
        ui.selected_index = 0;
    }
    ui.staged_squad.clear();
    ui.show_help = false;
    ui.promotion_pending = false;
    match target {
        DeepView::Active => ui.hub_visit_count = ui.hub_visit_count.saturating_add(1),
        DeepView::NewMission => ui.mission_visit_count = ui.mission_visit_count.saturating_add(1),
        DeepView::Roster => ui.roster_visit_count = ui.roster_visit_count.saturating_add(1),
        DeepView::Infrastructure => ui.layer_visit_count = ui.layer_visit_count.saturating_add(1),
        DeepView::EventResponse => ui.event_visit_count = ui.event_visit_count.saturating_add(1),
        DeepView::Recruit => ui.recruit_visit_count = ui.recruit_visit_count.saturating_add(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{AchievementId, Achievements};
    use crate::core::clock::SignedDuration;
    use crate::deep::{
        MercArchetype, MercStatus, Mercenary, Mission, MissionOutcome, MissionResult, MissionType,
    };
    use ratatui::crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn mission_with_result(xp_earned: u32) -> Mission {
        let now = UtcTime::now();
        Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: Vec::new(),
            started_at: now - SignedDuration::from_hours(1),
            ends_at: now,
            events: Vec::new(),
            pending_event_index: 0,
            status: MissionStatus::Completed,
            result: Some(MissionResult {
                outcome: MissionOutcome::Success,
                marks_earned: 0,
                xp_earned,
                item_ilvl: None,
                injured_mercs: Vec::new(),
                lost_mercs: Vec::new(),
                merc_level_ups: Vec::new(),
                danger_bonus_xp: false,
            }),
            is_first_orders: false,
            recommended_archetype: None,
        }
    }

    fn make_lost_merc(id: u64) -> Mercenary {
        Mercenary {
            id,
            name: format!("Lost {}", id),
            archetype: MercArchetype::Vanguard,
            quality: crate::deep::MercQuality::Common,
            power: 10,
            resilience: 10,
            expertise: 10,
            level: 1,
            missions_completed: 0,
            status: MercStatus::Lost,
        }
    }

    #[test]
    fn mission_result_modal_enter_collects_from_any_view() {
        let mut deep_state = DeepState::new();
        deep_state
            .session
            .pending_results
            .push(mission_with_result(125));

        let mut deep_ui = DeepUiState::new();
        deep_ui.view = DeepView::NewMission;

        let mut game_state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();

        let result = handle_deep(
            key(KeyCode::Enter),
            &mut deep_state,
            &mut deep_ui,
            &mut game_state,
            &mut achievements,
        );

        assert!(matches!(result, InputResult::NeedsSave));
        assert!(deep_state.session.pending_results.is_empty());
        assert_eq!(game_state.character_xp, 125);
        assert_eq!(deep_ui.view, DeepView::NewMission);
    }

    #[test]
    fn mission_result_modal_blocks_background_navigation() {
        let mut deep_state = DeepState::new();
        deep_state
            .session
            .pending_results
            .push(mission_with_result(0));

        let mut deep_ui = DeepUiState::new();
        deep_ui.view = DeepView::NewMission;

        let mut game_state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();

        let result = handle_deep(
            key(KeyCode::Tab),
            &mut deep_state,
            &mut deep_ui,
            &mut game_state,
            &mut achievements,
        );

        assert!(matches!(result, InputResult::Continue));
        assert_eq!(deep_state.session.pending_results.len(), 1);
        assert_eq!(deep_ui.view, DeepView::NewMission);
    }

    /// Enter on an offer with all slots in use, and then a launch with the keys.
    #[test]
    fn deploy_names_the_next_slot_and_launches_with_the_forecast_time() {
        let mut deep = DeepState::new();
        crate::deep::complete_discovery(&mut deep, &mut rand::rng());
        deep.session.warband_marks = 10_000;
        let mut deep_ui = DeepUiState::new();
        deep_ui.view = DeepView::NewMission;
        let mut game_state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut press = |deep: &mut DeepState, deep_ui: &mut DeepUiState, code| {
            handle_deep(key(code), deep, deep_ui, &mut game_state, &mut achievements)
        };

        press(&mut deep, &mut deep_ui, KeyCode::Enter);
        for _ in 0..3 {
            press(&mut deep, &mut deep_ui, KeyCode::Char(' '));
            press(&mut deep, &mut deep_ui, KeyCode::Down);
        }
        let offer = deep.session.available_missions[0].clone();
        let squad = deep_ui.staged_squad.clone();
        assert_eq!(squad.len(), 3);
        let shown = crate::deep::squad_forecast(&offer, &squad, &deep.session, &deep.persistent);
        assert!(
            shown.duration_secs < offer.duration_secs,
            "a Scout is along"
        );
        let result = press(&mut deep, &mut deep_ui, KeyCode::Enter);
        assert!(matches!(result, InputResult::NeedsSave));
        let mission = &deep.session.active_missions[0];
        let secs = (mission.ends_at - mission.started_at).as_secs();
        assert_eq!(secs as u64, shown.duration_secs);

        deep_ui.view = DeepView::NewMission;
        press(&mut deep, &mut deep_ui, KeyCode::Enter);
        assert_eq!(deep_ui.staging_mission_index, None);
        let message = deep_ui.flash_message.take().unwrap();
        assert!(message.contains("(1/1). Clear Layer 3"), "{message}");
    }

    #[test]
    fn guild_rank_achievements_carry_the_heros_name() {
        let mut deep_state = DeepState::new();
        deep_state.session.warband_marks = 10_000;
        for layer in 1..=19 {
            crate::deep::mark_layer_cleared(&mut deep_state.persistent, layer);
        }
        let mut deep_ui = DeepUiState::new();
        deep_ui.view = DeepView::Roster;
        let mut game_state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();

        for id in [
            AchievementId::GuildRank2,
            AchievementId::GuildRank3,
            AchievementId::GuildRank4,
            AchievementId::GuildRank5,
        ] {
            handle_deep(
                key(KeyCode::Char('g')),
                &mut deep_state,
                &mut deep_ui,
                &mut game_state,
                &mut achievements,
            );
            let record = &achievements.unlocked[&id];
            assert_eq!(record.character_name.as_deref(), Some("Hero"));
        }
    }

    #[test]
    fn hub_letter_navigation_shortcuts_are_disabled() {
        let mut deep_state = DeepState::new();
        let mut deep_ui = DeepUiState::new();
        deep_ui.view = DeepView::Active;
        let mut game_state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();

        for key_code in [KeyCode::Char('n'), KeyCode::Char('r'), KeyCode::Char('l')] {
            let result = handle_deep(
                key(key_code),
                &mut deep_state,
                &mut deep_ui,
                &mut game_state,
                &mut achievements,
            );
            assert!(matches!(result, InputResult::Continue));
            assert_eq!(deep_ui.view, DeepView::Active);
        }
    }

    #[test]
    fn collect_pending_result_purges_lost_after_last_result() {
        let mut deep_state = DeepState::new();
        let lost_merc = make_lost_merc(7);
        deep_state.session.roster.insert(7, lost_merc);
        deep_state
            .session
            .pending_results
            .push(mission_with_result(0));
        let mut deep_ui = DeepUiState::new();
        let mut game_state = GameState::new("Hero".to_string(), 0);

        let collected = collect_pending_result(&mut deep_state, &mut deep_ui, &mut game_state, 0);
        assert!(collected);
        assert!(deep_state.session.pending_results.is_empty());
        assert!(
            deep_state.session.roster.is_empty(),
            "Lost merc should be purged once all results are collected"
        );
    }

    #[test]
    fn collect_pending_result_keeps_lost_while_other_results_remain() {
        let mut deep_state = DeepState::new();
        let lost_merc = make_lost_merc(7);
        deep_state.session.roster.insert(7, lost_merc);
        deep_state
            .session
            .pending_results
            .push(mission_with_result(0));
        deep_state
            .session
            .pending_results
            .push(mission_with_result(0));
        let mut deep_ui = DeepUiState::new();
        let mut game_state = GameState::new("Hero".to_string(), 0);

        let collected = collect_pending_result(&mut deep_state, &mut deep_ui, &mut game_state, 0);
        assert!(collected);
        assert_eq!(deep_state.session.pending_results.len(), 1);
        assert_eq!(
            deep_state.session.roster.len(),
            1,
            "Lost merc should stay visible until all results are acknowledged"
        );
        assert!(matches!(
            deep_state.session.roster[&7].status,
            MercStatus::Lost
        ));
    }
}
