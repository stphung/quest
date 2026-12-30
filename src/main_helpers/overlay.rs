//! Game overlay rendering.

use crate::achievements;
use crate::core::clock::UtcTime;
use crate::core::game_state::GameState;
use crate::deep::{DeepState, DeepUiState};
use crate::enhancement;
use crate::haven;
use crate::input::{GameOverlay, HavenUiState, SoulforgeUiState};
use crate::main_helpers::game_context::{GameContext, OverlayExtras};
use crate::stormglass::types::{ChronoSurgeState, ChronoSurgeSummary, ExchangeUiState};
use crate::ui;
use crate::ui::responsive::LayoutContext;
use crate::utils;
use std::time::{Duration, Instant};

/// Draws the quit confirmation dialog when pending challenges exist.
fn draw_quit_confirm(
    frame: &mut ratatui::Frame,
    pending_count: usize,
    _layout_ctx: &LayoutContext,
) {
    use ratatui::{
        layout::{Alignment, Rect},
        style::{Color, Modifier, Style},
        text::{Line, Span},
        widgets::{Block, Borders, Clear, Paragraph},
    };

    let size = frame.area();
    let w = 42.min(size.width.saturating_sub(4));
    let h = 8.min(size.height.saturating_sub(4));
    let x = (size.width.saturating_sub(w)) / 2;
    let y = (size.height.saturating_sub(h)) / 2;
    let area = Rect::new(x, y, w, h);

    frame.render_widget(Clear, area);

    let challenge_word = if pending_count == 1 {
        "challenge"
    } else {
        "challenges"
    };

    let lines = vec![
        Line::from(""),
        Line::from(format!(
            "  {} pending {} will be lost.",
            pending_count, challenge_word
        )),
        Line::from(""),
        Line::from(""),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(
                "[Enter] Leave",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw("    "),
            Span::styled(
                "[Esc] Stay",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(
                Line::from(Span::styled(
                    " Unsaved Challenges ",
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ))
                .alignment(Alignment::Center),
            )
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Yellow)),
    );

    frame.render_widget(paragraph, area);
}

/// Draw all game overlays on top of the main game UI.
pub fn draw_game_overlays(
    frame: &mut ratatui::Frame,
    ctx: &mut GameContext<'_>,
    extras: &OverlayExtras<'_>,
) {
    let state: &GameState = ctx.state;
    let overlay: &mut GameOverlay = ctx.overlay;
    let haven: &haven::Haven = ctx.haven;
    let haven_ui: &HavenUiState = ctx.haven_ui;
    let soulforge_ui: &SoulforgeUiState = ctx.soulforge_ui;
    let exchange_ui: &ExchangeUiState = ctx.exchange_ui;
    let deep_state: &DeepState = ctx.deep_state;
    let deep_ui: &DeepUiState = ctx.deep_ui;
    let enhancement: &enhancement::EnhancementProgress = ctx.enhancement;
    let global_achievements: &achievements::Achievements = ctx.achievements;
    let debug_mode: bool = ctx.debug_mode;
    let debug_menu: &utils::debug_menu::DebugMenu = ctx.debug_menu;
    let last_save_instant: Option<Instant> = extras.last_save_instant;
    let last_save_time: Option<UtcTime> = extras.last_save_time;
    let chrono_surge: Option<&ChronoSurgeState> = extras.chrono_surge;
    let chrono_summary: Option<&ChronoSurgeSummary> = extras.chrono_summary;
    let layout_ctx: &ui::responsive::LayoutContext = extras.layout_ctx;

    let area = frame.area();

    // Full-screen GameOverlay variants (render before other overlays).
    match overlay {
        GameOverlay::VaultSelection {
            selected_index,
            ref selected_slots,
            confirm_pending,
        } => {
            ui::haven_scene::render_vault_selection(
                frame,
                area,
                state,
                haven.get_bonus(haven::HavenBonusType::VaultSlots) as u8,
                *selected_index,
                selected_slots,
                &enhancement.levels,
                *confirm_pending,
                layout_ctx,
            );
        }
        GameOverlay::Achievements {
            browser,
            title_browser,
        } => {
            if title_browser.showing {
                ui::title_browser_scene::render_title_browser(
                    frame,
                    area,
                    global_achievements,
                    title_browser,
                    &state.character_name,
                    layout_ctx,
                );
            } else {
                ui::achievement_browser_scene::render_achievement_browser(
                    frame,
                    area,
                    global_achievements,
                    browser,
                    enhancement,
                    layout_ctx,
                );
            }
        }
        GameOverlay::BugReport {
            ref summary,
            clipboard_ready,
            ref error,
        } => {
            ui::bug_report_scene::draw_bug_report_overlay(
                frame,
                summary,
                *clipboard_ready,
                error,
                layout_ctx,
            );
        }
        GameOverlay::Vessel => {
            ui::vessel_scene::render_vessel_overlay(frame, area, state, ctx.loom_state, layout_ctx);
        }
        GameOverlay::VesselDeparture(departure) => {
            ui::vessel_scene::render_departure(frame, area, departure);
        }
        _ => {} // Small modals render after all overlays below.
    }

    // Haven screen overlay
    if haven_ui.showing {
        ui::haven_scene::render_haven_tree(
            frame,
            area,
            haven,
            haven_ui.selected_room,
            haven_ui.open_elapsed_ms(),
            state.prestige_rank,
            global_achievements,
            layout_ctx,
        );
        match haven_ui.confirmation {
            crate::input::HavenConfirmation::Build => {
                let room = haven::HavenRoomId::ALL[haven_ui.selected_room];
                ui::haven_scene::render_build_confirmation(
                    frame,
                    area,
                    room,
                    haven,
                    state.prestige_rank,
                    layout_ctx,
                );
            }
            crate::input::HavenConfirmation::Forge => {
                ui::haven_scene::render_forge_confirmation(
                    frame,
                    area,
                    global_achievements,
                    state.prestige_rank,
                    layout_ctx,
                );
            }
            crate::input::HavenConfirmation::None => {}
        }
    }

    // Soulforge overlay
    if soulforge_ui.open {
        ui::soulforge_scene::render_soulforge(
            frame,
            area,
            soulforge_ui,
            enhancement,
            state.prestige_rank,
            layout_ctx,
        );
    }

    // Stormglass Exchange overlay
    if exchange_ui.open {
        ui::stormglass_scene::render_stormglass_exchange(
            frame,
            area,
            exchange_ui,
            state,
            layout_ctx,
        );
    }

    // The Deep overlay
    if deep_ui.open {
        ui::deep_scene::render_deep_overlay(frame, area, deep_state, deep_ui, None, layout_ctx);
    }

    // Loom of Worlds overlay
    if ctx.loom_ui.open {
        ui::loom_scene::render_loom_overlay(
            frame,
            area,
            ctx.loom_state,
            ctx.loom_ui,
            ctx.state.prestige_rank,
        );
    }

    // Small modals render on top of all overlays (Haven, Deep, Loom, etc.)
    match overlay {
        GameOverlay::OfflineWelcome { report } => {
            ui::game_common::render_offline_welcome(frame, area, report, layout_ctx);
        }
        GameOverlay::PrestigeConfirm => {
            ui::prestige_confirm::draw_prestige_confirm(
                frame,
                state,
                haven.get_bonus(crate::haven::HavenBonusType::VaultSlots) as usize,
                layout_ctx,
            );
        }
        GameOverlay::HavenDiscovery => {
            ui::haven_scene::render_haven_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::SoulforgeDiscovery => {
            ui::soulforge_scene::render_soulforge_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::StormglassDiscovery => {
            ui::stormglass_scene::render_stormglass_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::AchievementUnlocked { ref achievements } => {
            ui::achievement_browser_scene::render_achievement_unlocked_modal(
                frame,
                area,
                achievements,
                layout_ctx,
            );
        }
        GameOverlay::LeviathanEncounter {
            encounter_number,
            lure_consumed,
        } => {
            ui::fishing_scene::render_leviathan_encounter_modal(
                frame,
                area,
                *encounter_number,
                *lure_consumed,
                layout_ctx,
            );
        }
        GameOverlay::LeviathanCatchMiss { lure_consumed } => {
            ui::fishing_scene::render_leviathan_catch_miss_modal(
                frame,
                area,
                *lure_consumed,
                layout_ctx,
            );
        }
        GameOverlay::QuitConfirm => {
            draw_quit_confirm(frame, state.challenge_menu.challenges.len(), layout_ctx);
        }
        GameOverlay::BrowserLink { ref url } => {
            ui::bug_report_scene::draw_browser_link_modal(frame, url, layout_ctx);
        }
        GameOverlay::DeepDiscovery => {
            ui::deep_scene::render_deep_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::FractureRegionUnlock { region } => {
            ui::combat_scene::render_fracture_region_unlock_modal(
                frame,
                area,
                *region,
                state.ascension_level,
                layout_ctx,
            );
        }
        GameOverlay::AscensionConfirm => {
            ui::ascension_scene::render_ascension_confirm(
                frame,
                area,
                state,
                deep_state,
                ctx.loom_state,
                layout_ctx,
            );
        }
        GameOverlay::LoomDiscovery => {
            ui::loom_scene::render_loom_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::VesselDiscovery => {
            ui::vessel_scene::render_vessel_discovery_modal(frame, area, layout_ctx);
        }
        GameOverlay::PatternMilestoneUnlock { milestone } => {
            ui::combat_scene::render_pattern_milestone_modal(
                frame,
                area,
                *milestone,
                state.ascension_level,
                layout_ctx,
            );
        }
        _ => {} // Full-screen overlays and None already handled above.
    }

    // Chrono Surge active: status banner at bottom
    if let Some(surge) = chrono_surge {
        ui::stormglass_scene::render_chrono_surge_time_warp(frame, area, surge, layout_ctx);
        ui::stormglass_scene::render_chrono_surge_banner(frame, area, surge, layout_ctx);
    }

    // Chrono Surge summary modal
    if let Some(summary) = chrono_summary {
        ui::stormglass_scene::render_chrono_surge_summary(frame, area, summary, layout_ctx);
    }

    // Debug indicator / save indicator
    if debug_mode {
        ui::debug_menu_scene::render_debug_indicator(frame, area, layout_ctx);
        if debug_menu.is_open {
            ui::debug_menu_scene::render_debug_menu(
                frame,
                area,
                debug_menu,
                global_achievements.ui_border_style,
                layout_ctx,
            );
        }
    } else {
        let is_saving = last_save_instant
            .map(|t| ui::clock::elapsed(t) < Duration::from_secs(1))
            .unwrap_or(false);
        ui::debug_menu_scene::render_save_indicator(
            frame,
            area,
            is_saving,
            last_save_time,
            layout_ctx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures;
    use crate::input::harness::InputHarness;
    use crate::ui::clock;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn save_status_is_busy_for_one_second() {
        const SAVED_AT: u64 = 1_750_000_000_000;
        let (saved_at, saved_time) = {
            let _clock = clock::freeze_at_millis(SAVED_AT);
            (clock::now_instant(), clock::now_utc())
        };
        let corner = |age_ms| {
            let _clock = clock::freeze_at_millis(SAVED_AT + age_ms);
            let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal
                .draw(|frame| {
                    let layout_ctx = LayoutContext::from_frame(frame);
                    let extras = OverlayExtras {
                        last_save_instant: Some(saved_at),
                        last_save_time: Some(saved_time),
                        chrono_surge: None,
                        chrono_summary: None,
                        layout_ctx: &layout_ctx,
                    };
                    draw_game_overlays(frame, &mut h.ctx(), &extras);
                })
                .unwrap();
            terminal.backend().to_string()
        };
        let time = saved_time.format_local("%l:%M %p");
        let time = time.trim();

        assert!(!corner(999).contains(time), "{}", corner(999));
        assert_eq!(corner(1000).matches(time).count(), 1, "{}", corner(1000));
        assert_eq!(corner(400), corner(400));
    }

    /// The save status is drawn over every screen, the departure included.
    /// Both must stay readable on its top row, at the smallest size too.
    #[test]
    fn the_departure_leaves_the_save_status_its_corner() {
        use crate::vessel::departure::{beat, Departure, BEAT_COUNT};
        const SAVED_AT: u64 = 1_750_000_000_000;
        let _clock = clock::freeze_at_millis(SAVED_AT + 5_000);
        let saved_time = clock::now_utc();
        let time = saved_time.format_local("%l:%M %p");
        for (width, height) in [(40, 16), (120, 40)] {
            for n in 1..=BEAT_COUNT {
                let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
                h.overlay = GameOverlay::VesselDeparture(Departure {
                    beat: n,
                    beat_started_ms: u128::from(SAVED_AT),
                });
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        let layout_ctx = LayoutContext::from_frame(frame);
                        let extras = OverlayExtras {
                            last_save_instant: None,
                            last_save_time: Some(saved_time),
                            chrono_surge: None,
                            chrono_summary: None,
                            layout_ctx: &layout_ctx,
                        };
                        draw_game_overlays(frame, &mut h.ctx(), &extras);
                    })
                    .unwrap();
                let screen = terminal.backend().to_string();
                let top = screen.lines().next().unwrap();
                let marker = format!("{n} / {BEAT_COUNT} \u{2014} {}", beat(n).heading);
                assert!(top.contains(&marker), "{width}x{height}: {top:?}");
                assert!(top.contains(time.trim()), "{width}x{height}: {top:?}");
            }
        }
    }
}
