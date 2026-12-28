//! Input handling for the Game screen: a priority chain of overlays, then
//! minigames, then the base game's hotkeys.

mod deep_input;
mod haven_input;
mod loom_input;
mod minigame_input;
mod prestige_input;
mod soulforge_input;
mod stormglass_input;
pub mod time_vault_input;
pub mod types;
pub mod voyage_input;

// Headless input-replay harness and its tests — the programmable counterpart
// to the manual `drive-game` skill. Compiled only for `cargo test`.
#[cfg(test)]
mod fuzz_tests;
#[cfg(test)]
pub(crate) mod harness;
#[cfg(test)]
mod replay_tests;

pub use types::*;

// Re-export soulforge UI types from enhancement module
pub use crate::enhancement::{SoulforgePhase, SoulforgeUiState};

use crate::achievements::{get_achievements_by_category, AchievementCategory};
use crate::challenges::menu::{process_input as process_menu_input, MenuInput};
use crate::character::prestige::can_prestige;
use crate::core::game_state::GameState;
use crate::deep::types::{DeepState, DeepUiState};
use crate::enhancement;
use crate::fishing::rank::get_max_fishing_rank;
use crate::haven::Haven;
use crate::main_helpers::game_context::GameContext;
use crate::stormglass::types::ExchangeUiState;
use crate::utils::debug_menu::DebugMenu;
use deep_input::handle_deep;
use haven_input::handle_haven;
use minigame_input::handle_minigame;
use prestige_input::{handle_prestige_confirm, handle_vault_selection};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use soulforge_input::handle_soulforge;
pub use stormglass_input::check_sigil_animation_timeout;
use stormglass_input::handle_stormglass_exchange;

/// Main dispatcher for Game screen input. Handles the priority chain.
pub fn handle_game_input(key: KeyEvent, ctx: &mut GameContext<'_>) -> InputResult {
    let state = &mut *ctx.state;
    let haven = &mut *ctx.haven;
    let haven_ui = &mut *ctx.haven_ui;
    let soulforge_ui = &mut *ctx.soulforge_ui;
    let exchange_ui = &mut *ctx.exchange_ui;
    let deep_state = &mut *ctx.deep_state;
    let deep_ui = &mut *ctx.deep_ui;
    let enhancement = &mut *ctx.enhancement;
    let overlay = &mut *ctx.overlay;
    let debug_menu = &mut *ctx.debug_menu;
    let debug_mode = ctx.debug_mode;
    let achievements = &mut *ctx.achievements;
    let loom_state = &mut *ctx.loom_state;
    let loom_ui = &mut *ctx.loom_ui;

    // 0. Offline welcome overlay (any key dismisses)
    if matches!(overlay, GameOverlay::OfflineWelcome { .. }) {
        *overlay = GameOverlay::None;
        return InputResult::Continue;
    }

    // 0.25. Storm Leviathan encounter modal (Enter dismisses)
    if matches!(overlay, GameOverlay::LeviathanEncounter { .. }) {
        if matches!(key.code, KeyCode::Enter) {
            *overlay = GameOverlay::None;
        }
        return InputResult::Continue;
    }

    // 0.26. Storm Leviathan catch-miss modal (Enter dismisses)
    if matches!(overlay, GameOverlay::LeviathanCatchMiss { .. }) {
        if matches!(key.code, KeyCode::Enter) {
            *overlay = GameOverlay::None;
        }
        return InputResult::Continue;
    }

    // 0.5. Achievement browser overlay
    if let GameOverlay::Achievements {
        ref mut browser,
        ref mut title_browser,
    } = overlay
    {
        // Title browser takes priority when open
        if title_browser.showing {
            let unlocked = crate::achievements::titles::get_unlocked_titles(achievements);
            match key.code {
                KeyCode::Esc => title_browser.close(),
                KeyCode::Up => title_browser.move_up(),
                KeyCode::Down => title_browser.move_down(unlocked.len()),
                KeyCode::Enter => {
                    if let Some(title_def) = unlocked.get(title_browser.selected_index) {
                        achievements.selected_title = Some(title_def.achievement_id);
                        title_browser.close();
                        return InputResult::NeedsSave;
                    }
                }
                KeyCode::Backspace => {
                    achievements.selected_title = None;
                    title_browser.close();
                    return InputResult::NeedsSave;
                }
                _ => {}
            }
            return InputResult::Continue;
        }

        match key.code {
            KeyCode::Esc | KeyCode::Char('a') | KeyCode::Char('A') => {
                achievements.clear_recently_unlocked();
                *overlay = GameOverlay::None;
            }
            KeyCode::Left | KeyCode::Char('<') => browser.prev_category(),
            KeyCode::Right | KeyCode::Char('>') => browser.next_category(),
            KeyCode::Tab => browser.toggle_act(),
            KeyCode::Up => browser.move_up(),
            KeyCode::Down => {
                let count = if browser.selected_category == AchievementCategory::Stats {
                    // Stats view uses selected_index as scroll offset;
                    // allow generous scrolling (content height is ~50 lines).
                    100
                } else {
                    get_achievements_by_category(browser.selected_category).len()
                };
                browser.move_down(count);
            }
            KeyCode::Char('t') | KeyCode::Char('T') => {
                title_browser.open();
            }
            _ => {}
        }
        return InputResult::Continue;
    }

    // 0.8. Bug report overlay
    if matches!(overlay, GameOverlay::BugReport { .. }) {
        return handle_bug_report_overlay(key, overlay);
    }

    // 0.8b. Browser link fallback modal
    if matches!(overlay, GameOverlay::BrowserLink { .. }) {
        if matches!(key.code, KeyCode::Esc) {
            *overlay = GameOverlay::None;
        }
        return InputResult::Continue;
    }

    // 0.85. Time Vault overlay
    if let GameOverlay::TimeVault { ref mut browser } = overlay {
        use time_vault_input::{handle_time_vault_input, TimeVaultAction};
        match handle_time_vault_input(key, browser) {
            TimeVaultAction::Close => {
                *overlay = GameOverlay::None;
            }
            TimeVaultAction::Continue => {}
            TimeVaultAction::Restore { commit_id } => {
                // Overlay stays open — main loop refreshes browser state.
                return InputResult::RestoreSave { commit_id };
            }
            TimeVaultAction::RefreshCommits { branch_name } => {
                return InputResult::RefreshSaveHistoryCommits { branch_name };
            }
            TimeVaultAction::Fork {
                commit_id,
                branch_name,
            } => {
                // Overlay stays open — main loop refreshes browser state.
                return InputResult::ForkSave {
                    commit_id,
                    branch_name,
                };
            }
            TimeVaultAction::SwitchBranch { branch_name } => {
                // Overlay stays open — main loop refreshes browser state.
                return InputResult::SwitchSaveBranch { branch_name };
            }
            TimeVaultAction::DeleteBranch { branch_name } => {
                // Overlay stays open for delete — just refresh.
                return InputResult::DeleteSaveBranch { branch_name };
            }
            TimeVaultAction::ValidateToken { token } => {
                return InputResult::ValidateToken { token };
            }
            TimeVaultAction::ChangeRepo => {
                return InputResult::ChangeRepo;
            }
            TimeVaultAction::LinkCloud {
                token,
                repo_name,
                private,
            } => {
                return InputResult::LinkCloud {
                    token,
                    repo_name,
                    private,
                };
            }
            TimeVaultAction::PushCloud => {
                return InputResult::PushCloud;
            }
            TimeVaultAction::PullCloud => {
                return InputResult::PullCloud;
            }
            TimeVaultAction::UnlinkCloud => {
                return InputResult::UnlinkCloud;
            }
            TimeVaultAction::ResolveConflict {
                choice,
                branch_name,
            } => {
                return InputResult::ResolveConflict {
                    choice,
                    branch_name,
                };
            }
            TimeVaultAction::UpdateToken { token } => {
                return InputResult::UpdateToken { token };
            }
        }
        return InputResult::Continue;
    }

    // 0.9. The Vessel signal says to press [V], so [V] leads on from here too.
    if matches!(overlay, GameOverlay::VesselDiscovery)
        && matches!(key.code, KeyCode::Char('v') | KeyCode::Char('V'))
    {
        open_vessel(state, overlay);
        return InputResult::Continue;
    }

    // Follow only the shortcut advertised by the current message, with
    // the same discovery checks as the main screen.
    if let KeyCode::Char(c) = key.code {
        match (&*overlay, c.to_ascii_lowercase()) {
            (GameOverlay::LoomDiscovery, 'l') if loom_state.persistent.discovered => {
                *overlay = GameOverlay::None;
                loom_ui.open = true;
                return InputResult::Continue;
            }
            (GameOverlay::HavenDiscovery, 'h')
            | (GameOverlay::SoulforgeDiscovery, 's')
            | (GameOverlay::StormglassDiscovery, 'g')
            | (GameOverlay::DeepDiscovery, 'd')
            | (GameOverlay::AchievementUnlocked { .. }, 'a')
            | (
                GameOverlay::FractureRegionUnlock { .. }
                | GameOverlay::PatternMilestoneUnlock { .. },
                'u',
            ) => {
                *overlay = GameOverlay::None;
                return handle_base_game(
                    key,
                    state,
                    haven,
                    haven_ui,
                    soulforge_ui,
                    exchange_ui,
                    deep_state,
                    deep_ui,
                    enhancement,
                    overlay,
                    achievements,
                );
            }
            _ => {}
        }
    }

    // 1. Discovery/unlock modals (Enter or Esc dismisses; blocks all other input)
    if matches!(
        overlay,
        GameOverlay::HavenDiscovery
            | GameOverlay::SoulforgeDiscovery
            | GameOverlay::StormglassDiscovery
            | GameOverlay::DeepDiscovery
            | GameOverlay::LoomDiscovery
            | GameOverlay::VesselDiscovery
            | GameOverlay::FractureRegionUnlock { .. }
            | GameOverlay::PatternMilestoneUnlock { .. }
    ) {
        return handle_dismiss_overlay(key, overlay);
    }

    // 1c. Achievement unlocked modal (blocks all other input)
    if matches!(overlay, GameOverlay::AchievementUnlocked { .. }) {
        return handle_achievement_unlocked(key, overlay);
    }

    // 1f. Ascension confirmation modal (blocks all other input)
    if matches!(overlay, GameOverlay::AscensionConfirm) {
        return handle_ascension_confirm(key, state, deep_state, loom_state, achievements, overlay);
    }

    // 2. Haven screen (blocks other input when open)
    if haven_ui.showing {
        return handle_haven(key, state, haven, haven_ui, achievements);
    }

    // 2.5. Soulforge overlay
    if soulforge_ui.open {
        return handle_soulforge(key, soulforge_ui, enhancement, state.prestige_rank);
    }

    // 2.7. Stormglass Exchange overlay
    if exchange_ui.open {
        return handle_stormglass_exchange(key, exchange_ui, state);
    }

    // 2.8. The Deep overlay
    if deep_ui.open {
        return handle_deep(key, deep_state, deep_ui, state, achievements);
    }

    // 2.9. The Loom of Worlds overlay
    if loom_ui.open {
        return loom_input::handle_loom(key, loom_state, loom_ui);
    }

    // 2.95. The Vessel overlay
    if matches!(overlay, GameOverlay::Vessel { .. }) {
        return handle_vessel_overlay(key, state, loom_state, achievements, overlay);
    }

    // 3. Vault item selection
    if matches!(overlay, GameOverlay::VaultSelection { .. }) {
        return handle_vault_selection(key, state, haven, deep_state, overlay, achievements);
    }

    // 4. Prestige confirmation
    if matches!(overlay, GameOverlay::PrestigeConfirm) {
        return handle_prestige_confirm(key, state, haven, deep_state, overlay, achievements);
    }

    // 4.5. Quit confirmation (pending challenges warning)
    if matches!(overlay, GameOverlay::QuitConfirm) {
        match key.code {
            KeyCode::Enter => return InputResult::QuitToSelect,
            _ => {
                *overlay = GameOverlay::None;
                return InputResult::Continue;
            }
        }
    }

    // 5. Debug menu
    if debug_mode {
        if key.code == KeyCode::Char('`') {
            debug_menu.toggle();
            return InputResult::Continue;
        }
        if debug_menu.is_open {
            return handle_debug_menu(
                key,
                state,
                haven,
                enhancement,
                deep_state,
                achievements,
                overlay,
                debug_menu,
                loom_state,
                loom_ui,
            );
        }
    }

    // 6. Active minigame
    if state.active_minigame.is_some() {
        let max_fishing_rank = get_max_fishing_rank(haven.fishing_rank_bonus());
        return handle_minigame(key, state, max_fishing_rank);
    }

    // 7. Challenge menu
    if state.challenge_menu.is_open {
        return handle_challenge_menu(key, state);
    }

    // 8. Tab to open challenge menu
    if key.code == KeyCode::Tab && !state.challenge_menu.challenges.is_empty() {
        state.challenge_menu.open();
        return InputResult::Continue;
    }

    // 8.5. Loom of Worlds toggle (L key)
    if matches!(key.code, KeyCode::Char('l') | KeyCode::Char('L'))
        && loom_state.persistent.discovered
    {
        loom_ui.open = true;
        return InputResult::Continue;
    }

    // 9. Base game input
    handle_base_game(
        key,
        state,
        haven,
        haven_ui,
        soulforge_ui,
        exchange_ui,
        deep_state,
        deep_ui,
        enhancement,
        overlay,
        achievements,
    )
}

fn handle_dismiss_overlay(key: KeyEvent, overlay: &mut GameOverlay) -> InputResult {
    if matches!(key.code, KeyCode::Enter | KeyCode::Esc) {
        *overlay = GameOverlay::None;
    }
    InputResult::Continue
}

/// Open the Vessel screen, if this hero has found the signal and Act 2 is on.
fn open_vessel(state: &GameState, overlay: &mut GameOverlay) {
    if state.vessel_signal_discovered && crate::vessel::act2_enabled() {
        *overlay = GameOverlay::Vessel {
            confirm_pending: false,
        };
    }
}

/// The Vessel construction overlay: Enter opens/answers the all-or-nothing
/// launch confirmation; Esc backs out (of the confirm first, then the overlay).
fn handle_vessel_overlay(
    key: KeyEvent,
    state: &mut GameState,
    loom_state: &crate::loom::LoomState,
    achievements: &mut crate::achievements::Achievements,
    overlay: &mut GameOverlay,
) -> InputResult {
    let GameOverlay::Vessel { confirm_pending } = overlay else {
        return InputResult::Continue;
    };
    match key.code {
        KeyCode::Esc => {
            if *confirm_pending {
                *confirm_pending = false;
            } else {
                *overlay = GameOverlay::None;
            }
            InputResult::Continue
        }
        KeyCode::Enter => {
            if state.vessel_launched {
                *overlay = GameOverlay::None;
                return InputResult::Continue;
            }
            let completed_patterns = loom_state.persistent.completed_pattern_count();
            if *confirm_pending {
                *confirm_pending = false;
                if crate::vessel::perform_launch(state, completed_patterns) {
                    achievements.on_vessel_launched(Some(&state.character_name));
                    return InputResult::NeedsSaveWithEvent(
                        crate::history::SaveEvent::VesselLaunched,
                    );
                }
            } else if crate::vessel::can_launch(state, completed_patterns) {
                *confirm_pending = true;
            }
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_ascension_confirm(
    key: KeyEvent,
    state: &mut GameState,
    deep_state: &mut crate::deep::DeepState,
    loom_state: &crate::loom::LoomState,
    achievements: &mut crate::achievements::Achievements,
    overlay: &mut GameOverlay,
) -> InputResult {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            let deepest = deep_state.persistent.deepest_layer_reached;
            let patterns = loom_state.persistent.completed_pattern_count();
            match crate::ascension::ascend(state, deepest, patterns) {
                crate::ascension::AscendResult::Success { new_level, .. } => {
                    achievements.on_ascended(new_level, Some(&state.character_name));
                    let roman = crate::ui::stats_prestige::to_roman(new_level);
                    state.ticker.push(crate::core::game_state::TickerEntry {
                        icon: "\u{2728}",
                        text: format!("Ascension {}!", roman),
                        color: ratatui::style::Color::Rgb(255, 215, 0),
                        bold: true,
                        segments: None,
                    });

                    // Sync zone unlocks (loom zones may have new access)
                    let storms_end = state
                        .zone_progression
                        .is_zone_unlocked(crate::core::constants::EXPANSE_ZONE_ID);
                    let fracture_cap = deep_state.persistent.fracture_zone_cap;
                    let loom_cap = crate::loom::loom_zone_cap_for_patterns(
                        loom_state.persistent.completed_pattern_count(),
                    );
                    state.cached_loom_zone_cap = loom_cap;
                    crate::zones::sync_account_zone_unlocks(
                        &mut state.zone_progression,
                        storms_end,
                        fracture_cap,
                        state.prestige_rank,
                        loom_cap,
                        state.ascension_level,
                    );
                    *overlay = GameOverlay::None;
                    InputResult::NeedsSaveWithEvent(crate::history::SaveEvent::AchievementUnlocked(
                        format!("Ascension {roman}"),
                    ))
                }
                _ => InputResult::Continue,
            }
        }
        KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
            *overlay = GameOverlay::None;
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

fn handle_achievement_unlocked(key: KeyEvent, overlay: &mut GameOverlay) -> InputResult {
    if matches!(key.code, KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ')) {
        *overlay = GameOverlay::None;
    }
    InputResult::Continue
}

fn handle_bug_report_overlay(key: KeyEvent, overlay: &mut GameOverlay) -> InputResult {
    match key.code {
        KeyCode::Enter => {
            if let GameOverlay::BugReport { ref summary, .. } = overlay {
                let url = crate::utils::bug_report::build_issue_url(summary);
                if crate::utils::bug_report::open_browser(&url).is_err() {
                    *overlay = GameOverlay::BrowserLink {
                        url: "https://github.com/stphung/quest/issues/new".to_string(),
                    };
                } else {
                    *overlay = GameOverlay::None;
                }
            }
            InputResult::Continue
        }
        KeyCode::Esc => {
            *overlay = GameOverlay::None;
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_debug_menu(
    key: KeyEvent,
    state: &mut GameState,
    haven: &mut Haven,
    enhancement: &mut enhancement::EnhancementProgress,
    deep: &mut crate::deep::DeepState,
    achievements: &mut crate::achievements::Achievements,
    overlay: &mut GameOverlay,
    debug_menu: &mut DebugMenu,
    loom_state: &mut crate::loom::LoomState,
    loom_ui: &mut crate::loom::LoomUiState,
) -> InputResult {
    match key.code {
        KeyCode::Tab | KeyCode::Right => debug_menu.navigate_next_category(),
        KeyCode::BackTab | KeyCode::Left => debug_menu.navigate_prev_category(),
        KeyCode::Up => debug_menu.navigate_up(),
        KeyCode::Down => debug_menu.navigate_down(),
        KeyCode::Enter => {
            let msg = debug_menu.trigger_selected(
                state,
                haven,
                enhancement,
                deep,
                achievements,
                loom_state,
                loom_ui,
            );
            // Show discovery modals (no save in debug mode)
            if msg == "Haven discovered!" {
                *overlay = GameOverlay::HavenDiscovery;
            } else if msg == "Soulforge discovered!" {
                *overlay = GameOverlay::SoulforgeDiscovery;
            } else if msg == "Stormglass discovered!" {
                *overlay = GameOverlay::StormglassDiscovery;
            } else if msg == "The Deep discovered!" {
                *overlay = GameOverlay::DeepDiscovery;
            } else if msg == "Loom discovered." {
                *overlay = GameOverlay::LoomDiscovery;
            } else if msg.contains("Red Fault unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::RedFault,
                };
            } else if msg.contains("Mirror Scar unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::MirrorScar,
                };
            } else if msg.contains("Black Mouth unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::BlackMouth,
                };
            } else if msg.contains("Hollow Throne unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::HollowThrone,
                };
            } else if msg.contains("Wailing Reach unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::WailingReach,
                };
            } else if msg.contains("Origin Wound unlocked") {
                *overlay = GameOverlay::FractureRegionUnlock {
                    region: crate::zones::FractureRegion::OriginWound,
                };
            } else if msg.contains("Pattern milestone: Thread Wilds") {
                *overlay = GameOverlay::PatternMilestoneUnlock {
                    milestone: crate::loom::PatternMilestone::ThreadWilds,
                };
            } else if msg.contains("Pattern milestone: Woven Frontier") {
                *overlay = GameOverlay::PatternMilestoneUnlock {
                    milestone: crate::loom::PatternMilestone::WovenFrontier,
                };
            } else if msg.contains("Pattern milestone: Unraveling") {
                *overlay = GameOverlay::PatternMilestoneUnlock {
                    milestone: crate::loom::PatternMilestone::TheUnraveling,
                };
            } else if msg.contains("Pattern milestone: Grand Design") {
                *overlay = GameOverlay::PatternMilestoneUnlock {
                    milestone: crate::loom::PatternMilestone::GrandDesign,
                };
            } else if msg.contains("Pattern milestone: Final Weave") {
                *overlay = GameOverlay::PatternMilestoneUnlock {
                    milestone: crate::loom::PatternMilestone::FinalWeave,
                };
            }
        }
        KeyCode::Esc => debug_menu.close(),
        _ => {}
    }
    InputResult::Continue
}

fn handle_challenge_menu(key: KeyEvent, state: &mut GameState) -> InputResult {
    let input = match key.code {
        KeyCode::Up => MenuInput::Up,
        KeyCode::Down => MenuInput::Down,
        KeyCode::Enter => MenuInput::Select,
        KeyCode::Char('d') | KeyCode::Char('D') => MenuInput::Decline,
        KeyCode::Esc | KeyCode::Tab => MenuInput::Cancel,
        _ => MenuInput::Other,
    };
    process_menu_input(state, input);
    InputResult::Continue
}

#[allow(clippy::too_many_arguments)]
fn handle_base_game(
    key: KeyEvent,
    state: &mut GameState,
    haven: &Haven,
    haven_ui: &mut HavenUiState,
    soulforge_ui: &mut SoulforgeUiState,
    exchange_ui: &mut ExchangeUiState,
    deep_state: &mut DeepState,
    deep_ui: &mut DeepUiState,
    enhancement: &enhancement::EnhancementProgress,
    overlay: &mut GameOverlay,
    achievements: &mut crate::achievements::Achievements,
) -> InputResult {
    match key.code {
        KeyCode::Esc => {
            if state.challenge_menu.challenges.is_empty() {
                InputResult::QuitToSelect
            } else {
                *overlay = GameOverlay::QuitConfirm;
                InputResult::Continue
            }
        }
        KeyCode::Char('p') | KeyCode::Char('P') => {
            if can_prestige(state) {
                *overlay = GameOverlay::PrestigeConfirm;
            }
            InputResult::Continue
        }
        KeyCode::Char('h') | KeyCode::Char('H') => {
            if haven.discovered {
                haven_ui.open();
            }
            InputResult::Continue
        }
        KeyCode::Char('s') | KeyCode::Char('S') => {
            if enhancement.discovered {
                soulforge_ui.open();
            }
            InputResult::Continue
        }
        KeyCode::Char('g') | KeyCode::Char('G') => {
            if state.stormglass_discovered {
                exchange_ui.open();
            }
            InputResult::Continue
        }
        KeyCode::Char('d') | KeyCode::Char('D') => {
            if deep_state.persistent.discovered {
                deep_ui.open_at_frontier(&deep_state.persistent);
            }
            InputResult::Continue
        }
        KeyCode::Char('a') | KeyCode::Char('A') => {
            // Clear pending notifications when opening achievements
            achievements.clear_pending_notifications();
            *overlay = GameOverlay::Achievements {
                browser: crate::ui::achievement_browser_scene::AchievementBrowserState::new(),
                title_browser: crate::ui::title_browser_scene::TitleBrowserState::new(),
            };
            InputResult::Continue
        }
        KeyCode::Char('t') | KeyCode::Char('T') => {
            // Time Vault — main.rs populates state from HistoryRepo
            InputResult::OpenTimeVault
        }
        KeyCode::Char('u') | KeyCode::Char('U') => {
            if deep_state.persistent.discovered
                && (state.ascension_level > 0
                    || crate::ascension::types::ascension_deep_gate(state.ascension_level + 1)
                        .is_none_or(|gate| deep_state.persistent.deepest_layer_reached >= gate))
            {
                *overlay = GameOverlay::AscensionConfirm;
            }
            InputResult::Continue
        }
        KeyCode::Char('v') | KeyCode::Char('V') => {
            open_vessel(state, overlay);
            InputResult::Continue
        }
        KeyCode::Char('w') | KeyCode::Char('W') => {
            let url = crate::core::constants::wiki_url_for_browser();
            if crate::utils::bug_report::open_browser(&url).is_err() {
                *overlay = GameOverlay::BrowserLink { url };
            }
            InputResult::Continue
        }
        KeyCode::Char('!') => {
            let report = crate::utils::bug_report::generate_bug_report(
                state,
                haven,
                enhancement,
                achievements,
            );
            let clipboard_err =
                crate::utils::bug_report::copy_to_clipboard(&report.clipboard_content).err();
            *overlay = GameOverlay::BugReport {
                summary: report.summary,
                clipboard_ready: clipboard_err.is_none(),
                error: clipboard_err,
            };
            InputResult::Continue
        }
        _ => InputResult::Continue,
    }
}
