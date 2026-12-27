//! Snapshot tests for the full-screen overlay scenes.
//!
//! These scenes are dispatched from `main_helpers/overlay.rs`, not
//! `draw_ui_with_update()`, so each test calls the scene's public render
//! entry point directly with deterministic state under a frozen UI clock.
//!
//! Every assertion renders its scene TWICE from independently built state
//! and requires byte-identical frames before snapshotting — this catches
//! hidden mutable animation state (the Loom scene advances
//! `throbber_frame`/`particle_phases` during render, so a shared-state
//! double render would diverge; fresh state per render must not).

use super::character_select::{draw_sync_wait, CharacterSelectScreen};
use super::responsive::LayoutContext;
use super::scene_fx::display_width;
use super::time_vault_scene::TimeVaultState;
use super::{
    clock, deep_scene, haven_scene, loom_scene, soulforge_scene, stormglass_scene, time_vault_scene,
};
use crate::achievements::Achievements;
use crate::challenges::menu::ChallengeType;
use crate::core::clock::UtcTime;
use crate::deep::{DeepUiState, DeepView};
use crate::enhancement::{
    AttemptCancelled, EnhancementProgress, EnhancementResult, SoulforgePhase, SoulforgeUiState,
};
use crate::fixtures;
use crate::history::cloud::{BranchDivergence, HeroSummary};
use crate::history::types::{CommitInfo, TimelineInfo};
use crate::loom::types::LoomUiState;
use crate::stormglass::sigils::{Sigil, SigilEffectType, SigilGrade, StormSigils, MAX_SIGIL_SLOTS};
use crate::stormglass::types::{
    ChronoSurgeState, ChronoSurgeSummary, ExchangePhase, ExchangeUiState, TrialOption,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use ratatui::{backend::TestBackend, Frame, Terminal};

/// Same frozen instant as `snapshot_tests.rs`.
const FROZEN_MILLIS: u64 = 1_750_000_000_123;
const CREATED_AT: i64 = 1_749_000_000;

fn frozen_utc() -> UtcTime {
    UtcTime::from_millis(FROZEN_MILLIS as i64).unwrap()
}

/// Renders one overlay frame at XL (160x45) under a frozen clock.
fn render_overlay(draw: impl FnOnce(&mut Frame)) -> String {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(160, 45)).unwrap();
    terminal.draw(draw).unwrap();
    format!("{:?}", terminal.backend().buffer())
}

/// Like [`render_overlay`], but returns the text of each terminal row.
fn render_overlay_rows(draw: impl FnOnce(&mut Frame)) -> Vec<String> {
    render_overlay_rows_sized(160, 45, draw)
}

fn render_overlay_rows_sized(
    width: u16,
    height: u16,
    draw: impl FnOnce(&mut Frame),
) -> Vec<String> {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(draw).unwrap();
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .map(|y| {
            let mut row = String::new();
            let mut x = 0;
            while x < buffer.area.width {
                let symbol = buffer[(x, y)].symbol();
                row.push_str(symbol);
                // A wide character also owns the cell after it.
                x += display_width(symbol).max(1) as u16;
            }
            row
        })
        .collect()
}

/// Builds the frame twice (fresh state each time via `make_frame`), asserts
/// the renders are byte-identical, then snapshots.
fn assert_overlay_snapshot(name: &str, mut make_frame: impl FnMut() -> String) {
    let frame = make_frame();
    assert_eq!(
        frame,
        make_frame(),
        "overlay '{name}' rendered differently from identical state — \
         nondeterministic input in the render path"
    );
    let mut settings = insta::Settings::clone_current();
    settings.set_prepend_module_to_snapshot(false);
    // Commit timestamps in the Time Vault are formatted in the host's local
    // timezone ("%b %d, %Y  %l:%M %p" — fixed width). Mask them so the same
    // snapshot passes in any timezone. The mask matches itself, so
    // re-filtering is idempotent.
    settings.add_filter(
        r"[A-Z][a-z]{2} \d{2}, \d{4}  [ \d]\d:\d{2} [AP]M",
        "Jan 01, 1970  12:00 AM",
    );
    settings.bind(|| insta::assert_snapshot!(name, frame));
}

#[test]
fn snapshot_haven_overlay() {
    assert_overlay_snapshot("overlay_haven_xl_160x45", || {
        let haven = fixtures::haven_built();
        let achievements = Achievements::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            haven_scene::render_haven_tree(f, area, &haven, 2, None, 25, &achievements, &ctx);
        })
    });
}

#[test]
fn snapshot_deep_overlay_missions() {
    assert_overlay_snapshot("overlay_deep_missions_xl_160x45", || {
        let deep = fixtures::deep_state_active(frozen_utc());
        let mut ui = DeepUiState::new();
        ui.view = DeepView::Active;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
        })
    });
}

#[test]
fn snapshot_deep_overlay_roster() {
    assert_overlay_snapshot("overlay_deep_roster_xl_160x45", || {
        let mut deep = fixtures::deep_state_active(frozen_utc());
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let (rank, mut id) = (crate::deep::GuildRank(1), 0);
        let next_id = || {
            id += 1;
            id
        };
        for merc in crate::deep::generate_starter_roster(rank, next_id, &mut rng) {
            deep.session.roster.insert(merc.id, merc);
        }
        let mut ui = DeepUiState::new();
        ui.open = true;
        ui.view = DeepView::Roster;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
        })
    });
}

/// The panel beside the mission offers, and the one beside the squad for an offer.
#[test]
fn snapshot_deep_mission_details() {
    use crate::deep::{AvailableMission, GuildRank, MercArchetype, MissionType};

    for (width, height) in [(80, 24), (160, 45)] {
        for (name, staging) in [("offer", None), ("squad", Some(0))] {
            let name = format!("overlay_deep_{name}_{width}x{height}");
            assert_overlay_snapshot(&name, || {
                let mut deep = fixtures::deep_state_active(frozen_utc());
                let mut rng = ChaCha8Rng::seed_from_u64(42);
                let mut id = 0;
                let next_id = || {
                    id += 1;
                    id
                };
                for merc in crate::deep::generate_starter_roster(GuildRank(1), next_id, &mut rng) {
                    deep.session.roster.insert(merc.id, merc);
                }
                // Enough for 150% of the recommended Power, thanks to the Scout.
                for id in [1, 2] {
                    deep.session.find_merc_mut(id).unwrap().power = 180;
                }
                deep.session.available_missions = vec![AvailableMission {
                    mission_type: MissionType::Breakthrough,
                    layer: 12,
                    duration_secs: 20 * 3600,
                    min_squad_power: 260,
                    required_archetype: None,
                    recommended_archetype: Some(MercArchetype::Scout),
                    marks_cost: 600,
                    description: "Into the dark.".to_string(),
                }];
                let mut ui = DeepUiState::new();
                ui.open = true;
                ui.view = DeepView::NewMission;
                ui.staging_mission_index = staging;
                if staging.is_some() {
                    ui.staged_squad = vec![1, 2];
                }
                render_overlay_sized(width, height, |f| {
                    let area = f.area();
                    let ctx = LayoutContext::from_frame(f);
                    deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
                })
            });
        }
    }
}

/// The panel beside the list of Layers: a Layer that can still be built on, one
/// that gets no more missions, and Layer 30 with the Gateway closed.
#[test]
fn snapshot_deep_layer_details() {
    use crate::deep::{mark_layer_cleared, Infrastructure};

    for (width, height) in [(50, 24), (80, 24), (160, 45)] {
        for (name, layer) in [("open", 28), ("closed", 5), ("gateway", 30)] {
            let name = format!("overlay_deep_layer_{name}_{width}x{height}");
            assert_overlay_snapshot(&name, || {
                let mut deep = fixtures::deep_state_active(frozen_utc());
                for layer in 1..30 {
                    mark_layer_cleared(&mut deep.persistent, layer);
                }
                for (layer, buildings) in [
                    (5, vec![Infrastructure::Outpost, Infrastructure::Bridge]),
                    (9, vec![Infrastructure::Bridge]),
                    (28, vec![Infrastructure::Bridge]),
                ] {
                    let record = deep.persistent.layer_record_mut(layer);
                    record.familiarity = 60;
                    record.infrastructure = buildings;
                }
                deep.persistent.layer_record_mut(30).familiarity = 30;
                let mut ui = DeepUiState::new();
                ui.open = true;
                ui.view = DeepView::Infrastructure;
                ui.selected_index = layer - 1;
                render_overlay_sized(width, height, |f| {
                    let area = f.area();
                    let ctx = LayoutContext::from_frame(f);
                    deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
                })
            });
        }
    }
}

/// An older guild may be past Layer 30 with the Gateway closed. Its frontier
/// has no Breakthrough on offer, so none may show.
#[test]
fn a_frontier_behind_a_closed_gateway_shows_no_breakthrough() {
    use crate::deep::mark_layer_cleared;

    for (width, height) in [(80, 24), (160, 45)] {
        for gateway_opened in [false, true] {
            let mut deep = fixtures::deep_state_active(frozen_utc());
            for layer in 1..=30 {
                mark_layer_cleared(&mut deep.persistent, layer);
            }
            deep.persistent.layer_record_mut(31).familiarity = 5;
            deep.persistent.gateway_opened = gateway_opened;
            let mut ui = DeepUiState::new();
            ui.open = true;
            ui.view = DeepView::Infrastructure;
            ui.selected_index = 30;
            let screen = render_overlay_rows_sized(width, height, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
            })
            .join("\n");
            assert!(screen.contains("Layer 31"), "{screen}");
            let waits = screen.contains("Open the Gateway on Layer 30 first.");
            assert_eq!(waits, !gateway_opened, "{screen}");
            assert_eq!(screen.contains("Break"), gateway_opened, "{screen}");
        }
    }
}

/// The Recruit tab, with a full roster at the highest Guild Rank.
#[test]
fn snapshot_deep_recruit_details() {
    use crate::deep::{generate_mercenary, GuildRank, MercArchetype, MercQuality};

    for (name, roster, width) in [
        ("first", MercArchetype::Scout, 50),
        ("full", MercArchetype::Medic, 50),
        ("first", MercArchetype::Scout, 80),
        ("full", MercArchetype::Medic, 80),
    ] {
        assert_overlay_snapshot(&format!("overlay_deep_recruit_{name}_{width}x24"), || {
            let mut deep = fixtures::deep_state_active(frozen_utc());
            let mut rng = ChaCha8Rng::seed_from_u64(42);
            let mut merc =
                |id| generate_mercenary(id, MercArchetype::Medic, MercQuality::Rare, &mut rng);
            let candidate = merc(100);
            deep.session.recruit_pool.candidates = vec![candidate];
            deep.session.recruit_pool.recruit_costs = vec![150];
            deep.session.recruit_pool.refreshed_at = frozen_utc();
            for id in 1..=15 {
                let mut merc = merc(id);
                merc.archetype = roster;
                deep.session.roster.insert(id, merc);
            }
            deep.persistent.guild_rank = GuildRank::MAX;
            if name == "first" {
                deep.session.roster.retain(|&id, _| id < 3);
            }
            let mut ui = DeepUiState::new();
            ui.open = true;
            ui.view = DeepView::Recruit;
            render_overlay_sized(width, 24, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
            })
        });
    }
}

/// The screens to rename and to delete a hero, with the cursor inside the text.
#[test]
fn snapshot_rename_and_delete_hero() {
    use super::character_delete::CharacterDeleteScreen;
    use super::character_rename::CharacterRenameScreen;

    let hero = crate::character::manager::CharacterInfo {
        character_id: "id".to_string(),
        character_name: "Aldric".to_string(),
        filename: "aldric.json".to_string(),
        character_level: 42,
        prestige_rank: 7,
        play_time_seconds: 3 * 3600 + 25 * 60,
        last_save_time: CREATED_AT,
        ascension_level: 0,
        is_corrupted: false,
    };
    for (width, height) in [(40, 16), (80, 24), (120, 40)] {
        assert_overlay_snapshot(&format!("hero_rename_{width}x{height}"), || {
            let mut screen = CharacterRenameScreen::new();
            "Bryn".chars().for_each(|c| screen.handle_char_input(c));
            screen.cursor_position = 2;
            render_overlay_sized(width, height, |f| {
                screen.draw(f, f.area(), &hero, &LayoutContext::from_size(width, height));
            })
        });
        assert_overlay_snapshot(&format!("hero_delete_{width}x{height}"), || {
            let mut screen = CharacterDeleteScreen::new();
            "Aldr".chars().for_each(|c| screen.handle_char_input(c));
            screen.cursor_position = 2;
            render_overlay_sized(width, height, |f| {
                screen.draw(f, f.area(), &hero, &LayoutContext::from_size(width, height));
            })
        });
    }
}

#[test]
fn snapshot_deep_overlay_infrastructure() {
    assert_overlay_snapshot("overlay_deep_infrastructure_xl_160x45", || {
        let deep = fixtures::deep_state_active(frozen_utc());
        let mut ui = DeepUiState::new();
        ui.view = DeepView::Infrastructure;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            deep_scene::render_deep_overlay(f, area, &deep, &ui, None, &ctx);
        })
    });
}

#[test]
fn snapshot_loom_overlay() {
    assert_overlay_snapshot("overlay_loom_xl_160x45", || {
        let mut loom = fixtures::loom_state_with_shuttle();
        let mut ui = LoomUiState::new();
        render_overlay(|f| {
            let area = f.area();
            loom_scene::render_loom_overlay(f, area, &mut loom, &mut ui, 2500);
        })
    });
}

/// The steps of building a shuttle that pick the sources of its two inputs.
#[test]
fn snapshot_loom_source_pickers() {
    use crate::loom::types::{BuildState, BuildStep, LoomNodeRef, NodeId};

    let sources = vec![
        LoomNodeRef::Extractor(NodeId::EmberSpindle),
        LoomNodeRef::Extractor(NodeId::VoidCondenser),
    ];
    let toggle = vec![true, false];
    let step_a = BuildStep::SelectSourcesA {
        cursor: 1,
        toggle: toggle.clone(),
    };
    let step_b = BuildStep::SelectSourcesB { cursor: 0, toggle };
    for (name, step, eligible) in [
        ("a", step_a.clone(), sources.clone()),
        ("a_none", step_a, vec![]),
        ("b", step_b.clone(), sources.clone()),
        ("b_none", step_b, vec![]),
    ] {
        assert_overlay_snapshot(&format!("overlay_loom_sources_{name}_100x30"), || {
            let mut loom = fixtures::loom_state_with_shuttle();
            let mut ui = LoomUiState::new();
            ui.build = Some(BuildState {
                step: step.clone(),
                tier: 1,
                recipe_index: 0,
                available_recipes: vec![0],
                eligible_sources_a: eligible.clone(),
                eligible_sources_b: eligible.clone(),
                selected_sources_a: sources.clone(),
                selected_sources_b: vec![],
            });
            render_overlay_sized(100, 30, |f| {
                let area = f.area();
                loom_scene::render_loom_overlay(f, area, &mut loom, &mut ui, 2500);
            })
        });
    }
}

/// The screen to create a hero: a name being typed, a refused one, and none.
#[test]
fn snapshot_hero_creation() {
    use super::character_creation::CharacterCreationScreen;

    for (width, height, name, error) in [
        (40, 16, "Bryn", Some("Name is taken")),
        (60, 24, "", None),
        (120, 40, "Bryn", None),
    ] {
        assert_overlay_snapshot(&format!("hero_creation_{width}x{height}"), || {
            let mut screen = CharacterCreationScreen::new();
            screen.name_input = name.to_string();
            screen.cursor_position = name.len() / 2;
            screen.validation_error = error.map(str::to_string);
            render_overlay_sized(width, height, |f| {
                screen.draw(f, f.area(), &LayoutContext::from_size(width, height));
            })
        });
    }
}

/// The messages about new zones, with and without an Ascension level to buy,
/// and on a screen too small for them.
#[test]
fn snapshot_new_zone_modals() {
    use super::combat_scene::{
        render_fracture_region_unlock_modal, render_pattern_milestone_modal,
    };
    use crate::loom::PatternMilestone;
    use crate::zones::FractureRegion;

    for (name, width, height, ascension) in [
        ("ascend_80x40", 80, 40, 0),
        ("ascended_80x40", 80, 40, 10),
        ("ascend_40x16", 40, 16, 0),
    ] {
        assert_overlay_snapshot(&format!("new_region_{name}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                let region = FractureRegion::OriginWound;
                render_fracture_region_unlock_modal(f, area, region, ascension, &ctx);
            })
        });
        assert_overlay_snapshot(&format!("new_loom_zones_{name}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                let milestone = PatternMilestone::FinalWeave;
                render_pattern_milestone_modal(f, area, milestone, ascension, &ctx);
            })
        });
    }
}

/// The signal that reveals the Vessel, and the question before its launch.
#[test]
fn snapshot_vessel_modals() {
    use super::vessel_scene::{render_vessel_discovery_modal, render_vessel_overlay};

    for (width, height) in [(80, 30), (40, 16)] {
        assert_overlay_snapshot(&format!("vessel_discovery_{width}x{height}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                render_vessel_discovery_modal(f, area, &ctx);
            })
        });
        assert_overlay_snapshot(&format!("vessel_launch_{width}x{height}"), || {
            let mut state = fixtures::fresh("Launch", CREATED_AT);
            state.prestige_rank = 300_000;
            let loom = fixtures::loom_state_with_shuttle();
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                render_vessel_overlay(f, area, &state, &loom, true, &ctx);
            })
        });
    }
}

/// The two messages about the Storm Leviathan getting away.
#[test]
fn snapshot_leviathan_modals() {
    use super::fishing_scene::{
        render_leviathan_catch_miss_modal, render_leviathan_encounter_modal,
    };

    for (width, height) in [(80, 24), (40, 10)] {
        assert_overlay_snapshot(&format!("leviathan_encounter_{width}x{height}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                render_leviathan_encounter_modal(f, area, 3, true, &ctx);
            })
        });
        assert_overlay_snapshot(&format!("leviathan_miss_{width}x{height}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                render_leviathan_catch_miss_modal(f, area, true, &ctx);
            })
        });
    }
}

#[test]
fn snapshot_soulforge_overlay_menu() {
    assert_overlay_snapshot("overlay_soulforge_menu_xl_160x45", || {
        let mut enhancement = EnhancementProgress::new();
        enhancement.discovered = true;
        enhancement.levels = [7, 5, 4, 3, 3, 2, 1];
        enhancement.highest_level_reached = 7;
        let mut ui = SoulforgeUiState::new();
        ui.open = true;
        ui.selected_slot = 2;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            soulforge_scene::render_soulforge(f, area, &ui, &enhancement, 25, &ctx);
        })
    });
}

#[test]
fn snapshot_soulforge_overlay_success() {
    assert_overlay_snapshot("overlay_soulforge_success_xl_160x45", || {
        let mut enhancement = EnhancementProgress::new();
        enhancement.discovered = true;
        enhancement.levels = [8, 5, 4, 3, 3, 2, 1];
        enhancement.highest_level_reached = 8;
        let mut ui = SoulforgeUiState::new();
        ui.open = true;
        ui.selected_slot = 0;
        ui.phase = SoulforgePhase::ResultSuccess;
        ui.animation_tick = 3;
        ui.last_result = Some(EnhancementResult {
            slot_index: 0,
            success: true,
            old_level: 7,
            new_level: 8,
            cost: 3,
        });
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            soulforge_scene::render_soulforge(f, area, &ui, &enhancement, 25, &ctx);
        })
    });
}

/// A cloud pull left the hero too few Prestige Ranks for the attempt.
#[test]
fn snapshot_soulforge_overlay_cancelled() {
    assert_overlay_snapshot("overlay_soulforge_cancelled_xl_160x45", || {
        let mut ui = SoulforgeUiState::new();
        ui.open = true;
        ui.phase = SoulforgePhase::Cancelled(AttemptCancelled::CannotAfford { cost: 4, have: 1 });
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            let enhancement = EnhancementProgress::new();
            soulforge_scene::render_soulforge(f, area, &ui, &enhancement, 1, &ctx);
        })
    });
}

#[test]
fn snapshot_stormglass_overlay_menu() {
    assert_overlay_snapshot("overlay_stormglass_menu_xl_160x45", || {
        let state = fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
        let mut ui = ExchangeUiState::new();
        ui.open = true;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
        })
    });
}

/// The Chrono Surge menu, 100 ms after it opened from the main menu.
#[test]
fn snapshot_stormglass_overlay_transition() {
    assert_overlay_snapshot("overlay_stormglass_transition_xl_160x45", || {
        let state = fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
        let mut ui = ExchangeUiState::new();
        {
            let _clock = clock::freeze_at_millis(FROZEN_MILLIS - 100);
            ui.open();
            ui.set_phase(ExchangePhase::ChronoSurge);
        }
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
        })
    });
}

/// An overcharged Chrono Surge, a quarter done and half a second old.
#[test]
fn snapshot_chrono_surge_overcharged() {
    assert_overlay_snapshot("overlay_chrono_surge_xl_160x45", || {
        let mut surge = {
            let _clock = clock::freeze_at_millis(FROZEN_MILLIS - 500);
            ChronoSurgeState::new(36_000, true)
        };
        surge.ticks_remaining = 27_000;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_chrono_surge_time_warp(f, area, &surge, &ctx);
            stormglass_scene::render_chrono_surge_banner(f, area, &surge, &ctx);
        })
    });
}

/// The sigil at the top of its range, which gives its longest value text.
fn best_sigil(effect: SigilEffectType) -> Sigil {
    Sigil {
        effect,
        value: effect.range().1,
        grade: SigilGrade::SPlus,
    }
}

/// Renders a sigil screen where `sigil` is both etched in the first slot and
/// the first of the rolled choices, `roll_ms` into the rolling animation.
fn sigil_screen_rows(phase: ExchangePhase, sigil: &Sigil, roll_ms: u64) -> Vec<String> {
    let mut state = fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
    state.storm_sigils.slots_unlocked = MAX_SIGIL_SLOTS as u8;
    state.storm_sigils.sigils[0] = Some(sigil.clone());
    let mut ui = ExchangeUiState::new();
    ui.open = true;
    ui.phase = phase;
    ui.sigil_choices[0] = Some(sigil.clone());
    ui.sigil_animation_start_ms = Some((FROZEN_MILLIS - roll_ms) as u128);
    render_overlay_rows(|f| {
        let area = f.area();
        let ctx = LayoutContext::from_frame(f);
        stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
    })
}

/// The part of the sigil's row that starts at its icon.
fn sigil_row_text(rows: &[String], sigil: &Sigil) -> String {
    let icon = sigil.effect.icon();
    let row = rows.iter().find(|row| row.contains(icon));
    let row = row.unwrap_or_else(|| panic!("no row shows {icon}"));
    row[row.find(icon).unwrap()..].to_string()
}

/// The sigil's name as shown on its row, or what is wrong with the row. Accepts
/// the long and the short name: only a cut or crowded one is a problem.
fn shown_sigil_name(rows: &[String], sigil: &Sigil) -> Result<String, String> {
    let text = sigil_row_text(rows, sigil);
    let value = sigil.effect.format_value(sigil.value);
    let Some((name, _)) = text.split_once(&value) else {
        return Err(format!("value is cut off: {text}"));
    };
    let name = &name[sigil.effect.icon().len()..];
    let whole = [sigil.effect.short_name(), sigil.effect.sigil_name()].contains(&name.trim());
    if whole && name.ends_with(' ') {
        Ok(name.trim().to_string())
    } else {
        Err(format!("name and value run together: {text}"))
    }
}

/// Every sigil shows its whole name, then a space, then its whole value, even
/// when the value is as long as it gets (#852).
#[test]
fn stormglass_sigil_names_and_values_never_overlap() {
    let mut problems = Vec::new();
    for phase in [
        ExchangePhase::SigilsList,
        ExchangePhase::SigilPick,
        ExchangePhase::SigilRerollConfirm,
    ] {
        for effect in SigilEffectType::ALL {
            let sigil = best_sigil(effect);
            if let Err(problem) = shown_sigil_name(&sigil_screen_rows(phase, &sigil, 0), &sigil) {
                problems.push(format!("{phase:?}: {problem}"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The rolling animation types, reveals and settles on the text the pick screen
/// then shows, so nothing jumps when it ends.
#[test]
fn stormglass_sigil_rolling_ends_on_the_pick_screen_text() {
    for effect in SigilEffectType::ALL {
        let sigil = best_sigil(effect);
        let pick = sigil_screen_rows(ExchangePhase::SigilPick, &sigil, 0);
        let picked = sigil_row_text(&pick, &sigil);
        let name = shown_sigil_name(&pick, &sigil).unwrap();
        let rolling = |ms| {
            sigil_row_text(
                &sigil_screen_rows(ExchangePhase::SigilRolling, &sigil, ms),
                &sigil,
            )
        };

        // Last frame of each phase: name typed, value revealed, settled.
        let typed = rolling(2_799);
        let typed = typed.trim_end_matches(|c: char| !c.is_alphabetic());
        assert_eq!(typed, format!("{} {name}", effect.icon()));
        assert_eq!(rolling(3_499), picked);
        assert_eq!(rolling(3_999), picked);
    }
}

/// Five etched sigils: the ones whose name and value need the most room.
#[test]
fn snapshot_stormglass_overlay_etched_sigils() {
    assert_overlay_snapshot("overlay_stormglass_sigils_xl_160x45", || {
        let mut state =
            fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
        state.storm_sigils = StormSigils {
            slots_unlocked: MAX_SIGIL_SLOTS as u8,
            sigils: [
                SigilEffectType::DoubleStrikePercent,
                SigilEffectType::AttackSpeedPercent,
                SigilEffectType::ChronoOverchargePercent,
                SigilEffectType::FishingSpeedPercent,
                SigilEffectType::RegenDelayPercent,
            ]
            .map(|effect| Some(best_sigil(effect)))
            .to_vec(),
        };
        let mut ui = ExchangeUiState::new();
        ui.open = true;
        ui.phase = ExchangePhase::SigilsList;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
        })
    });
}

/// Overcharge and crit need a sentence beside their short label: on the list, on
/// the choice of three, and once the sigil is etched.
#[test]
fn a_sigil_is_explained_when_selected() {
    for (effect, sentence) in [
        (
            SigilEffectType::ChronoOverchargePercent,
            "20.0% chance that a Chrono Surge runs 50% longer",
        ),
        (
            SigilEffectType::CritChancePercent,
            "What goes above 100% adds to critical damage",
        ),
    ] {
        assert_sigil_shows_value_and_sentence(best_sigil(effect), sentence);
    }
}

fn assert_sigil_shows_value_and_sentence(sigil: Sigil, sentence: &str) {
    let value = sigil.effect.format_value(sigil.value);
    let mut state = fixtures::fresh("Stormglass", CREATED_AT);
    state.storm_sigils.slots_unlocked = 1;
    state.storm_sigils.sigils[0] = Some(sigil.clone());
    let mut ui = ExchangeUiState::new();
    ui.open = true;
    ui.sigil_choices[0] = Some(sigil.clone());
    ui.sigil_result = Some(sigil);
    for phase in [
        ExchangePhase::SigilsList,
        ExchangePhase::SigilPick,
        ExchangePhase::SigilResult,
    ] {
        ui.phase = phase;
        let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        terminal
            .draw(|f| {
                let ctx = LayoutContext::from_frame(f);
                stormglass_scene::render_stormglass_exchange(f, f.area(), &ui, &state, &ctx);
            })
            .unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(screen.contains(sentence), "{phase:?}: {sentence}");
        assert!(screen.contains(&value), "{phase:?}: {value}");
    }
}

/// Every screen of the Exchange behind its main menu, one snapshot each.
#[test]
fn snapshot_stormglass_exchange_screens() {
    let trial = |challenge_type, name: &str| TrialOption {
        challenge_type,
        display_name: name.to_string(),
    };
    for (name, phase) in [
        ("trial_confirm", ExchangePhase::InvokeTrialConfirm),
        ("trial_rolling", ExchangePhase::InvokeTrialRolling),
        ("trial_pick", ExchangePhase::InvokeTrial),
        ("trial_forfeit", ExchangePhase::InvokeTrialForfeitConfirm),
        ("chrono_surge", ExchangePhase::ChronoSurge),
        ("sigil_unlock", ExchangePhase::SigilUnlockConfirm),
        ("sigil_etch", ExchangePhase::SigilEtchConfirm),
        ("sigil_reroll", ExchangePhase::SigilRerollConfirm),
        ("sigil_rolling", ExchangePhase::SigilRolling),
        ("sigil_pick", ExchangePhase::SigilPick),
        ("sigil_forfeit", ExchangePhase::SigilForfeitConfirm),
        ("sigil_result", ExchangePhase::SigilResult),
        ("lure_confirm", ExchangePhase::StormLureConfirm),
    ] {
        let name = format!("overlay_stormglass_{name}_60x20");
        assert_overlay_snapshot(&name, || {
            let sigil = best_sigil(SigilEffectType::AttackSpeedPercent);
            let mut state =
                fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
            state.stormglass = 123_456;
            state.storm_sigils.slots_unlocked = 1;
            state.storm_sigils.sigils[0] = Some(sigil.clone());
            let mut ui = ExchangeUiState::new();
            ui.open = true;
            ui.phase = phase;
            ui.trial_options = vec![
                trial(ChallengeType::Chess, "Chess"),
                trial(ChallengeType::Go, "Go"),
                trial(ChallengeType::Rune, "Rune Deciphering"),
            ];
            ui.invoke_animation_start_ms = Some((FROZEN_MILLIS - 2_000) as u128);
            ui.sigil_choices = [
                SigilEffectType::AttackSpeedPercent,
                SigilEffectType::DoubleStrikePercent,
                SigilEffectType::RegenDelayPercent,
            ]
            .map(|effect| Some(best_sigil(effect)));
            ui.sigil_animation_start_ms = Some((FROZEN_MILLIS - 2_000) as u128);
            ui.sigil_result = Some(sigil);
            render_overlay_sized(60, 20, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
            })
        });
    }
}

#[test]
fn snapshot_chrono_surge_summary() {
    assert_overlay_snapshot("overlay_chrono_surge_summary_60x20", || {
        let summary = ChronoSurgeSummary {
            kills: 12_345,
            levels_gained: 6,
            items_equipped: 7,
            missions_completed: 2,
            ticks_completed: 36_000,
            ticks_total: 36_000,
            overcharged: true,
        };
        render_overlay_sized(60, 20, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_chrono_surge_summary(f, area, &summary, &ctx);
        })
    });
}

/// The message that announces each new system.
#[test]
fn snapshot_discovery_modals() {
    type Modal = fn(&mut Frame, ratatui::layout::Rect, &LayoutContext);
    let modals: [(&str, Modal); 5] = [
        ("haven", haven_scene::render_haven_discovery_modal),
        (
            "soulforge",
            soulforge_scene::render_soulforge_discovery_modal,
        ),
        (
            "stormglass",
            stormglass_scene::render_stormglass_discovery_modal,
        ),
        ("deep", deep_scene::render_deep_discovery_modal),
        ("loom", loom_scene::render_loom_discovery_modal),
    ];
    for (name, render) in modals {
        assert_overlay_snapshot(&format!("discovery_{name}_60x20"), || {
            render_overlay_sized(60, 20, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                render(f, area, &ctx);
            })
        });
    }
}

/// After 10 Leviathan encounters the Storm Lure is dimmed and says why.
#[test]
fn snapshot_stormglass_overlay_lure_after_encounters() {
    assert_overlay_snapshot("overlay_stormglass_lure_complete_xl_160x45", || {
        let mut state =
            fixtures::midgame("Stormglass", CREATED_AT, &mut ChaCha8Rng::seed_from_u64(42));
        state.stormglass = 60_000;
        state.fishing.rank = 40;
        state.fishing.leviathan_encounters = 10;
        let mut ui = ExchangeUiState::new();
        ui.open = true;
        ui.selected_item = 3;
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            stormglass_scene::render_stormglass_exchange(f, area, &ui, &state, &ctx);
        })
    });
}

#[test]
fn snapshot_time_vault_overlay() {
    fn commit(id: &str, message: &str, age_secs: i64, level: u32, prestige: u64) -> CommitInfo {
        CommitInfo {
            id: id.to_string(),
            message: message.to_string(),
            timestamp: CREATED_AT + age_secs,
            level,
            prestige,
            zone: 8,
            playtime: 60 * 60 * 30,
        }
    }

    assert_overlay_snapshot("overlay_time_vault_xl_160x45", || {
        let commits = vec![
            commit("a1b2c3d", "Reached Zone 8 boss", 500_000, 45, 5),
            commit("e4f5a6b", "Prestige 4 -> 5", 300_000, 1, 5),
            commit("c7d8e9f", "Epic weapon drop", 100_000, 38, 4),
        ];
        let branches = vec![
            TimelineInfo {
                name: "main".to_string(),
                is_active: true,
                head_commit: Some(commits[0].clone()),
            },
            TimelineInfo {
                name: "pre-prestige".to_string(),
                is_active: false,
                head_commit: Some(commits[2].clone()),
            },
        ];
        let vault = TimeVaultState::new(branches, commits);
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            time_vault_scene::draw_time_vault(f, area, &vault, &ctx);
        })
    });
}

/// The dialog names the timeline that conflicts (#856) and every hero in it.
/// Shown at the smallest supported size, with the longest names a player can
/// give, and with as many heroes as fit in one account.
#[test]
fn snapshot_time_vault_conflict_dialog() {
    let hero = |name: &str, level, prestige, hours: u64| HeroSummary {
        character_name: name.to_string(),
        character_level: level,
        prestige_rank: prestige,
        play_time_seconds: hours * 60 * 60,
    };
    let full = |level| {
        vec![
            hero("Ada", level, 5, 31),
            hero("Longest Name 16c", 1234, 98_765, 10_000),
            hero("Zoe", 1, 0, 0),
        ]
    };
    let (small, large) = ((40, 16), (80, 24));
    let (ours, theirs) = (vec![hero("Hero", 45, 5, 30)], vec![hero("Hero", 60, 5, 31)]);
    for (name, (width, height), busy, local, cloud) in [
        (
            "overlay_time_vault_conflict_80x24",
            large,
            false,
            ours.clone(),
            theirs.clone(),
        ),
        (
            "overlay_time_vault_conflict_busy_80x24",
            large,
            true,
            ours.clone(),
            theirs.clone(),
        ),
        (
            "overlay_time_vault_conflict_full_80x24",
            large,
            false,
            full(45),
            full(60),
        ),
        (
            "overlay_time_vault_conflict_empty_80x24",
            large,
            false,
            vec![],
            theirs.clone(),
        ),
        (
            "overlay_time_vault_conflict_full_60x20",
            (60, 20),
            false,
            full(45),
            full(60),
        ),
        (
            "overlay_time_vault_conflict_40x16",
            small,
            false,
            ours,
            theirs,
        ),
        (
            "overlay_time_vault_conflict_full_40x16",
            small,
            true,
            full(45),
            full(60),
        ),
    ] {
        assert_overlay_snapshot(name, || {
            let mut vault = TimeVaultState::new(vec![], vec![]);
            vault.ask_about(BranchDivergence {
                branch_name: "before-ascension".to_string(),
                local: local.clone(),
                cloud: cloud.clone(),
            });
            vault.cloud_busy = busy;
            render_overlay_sized(width, height, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                time_vault_scene::draw_time_vault(f, area, &vault, &ctx);
            })
        });
    }
}

/// The start screen's note while it waits for the cloud (#861, #867).
#[test]
fn snapshot_sync_wait_note() {
    for (name, quitting) in [
        ("overlay_sync_wait_play_80x24", false),
        ("overlay_sync_wait_quit_80x24", true),
    ] {
        assert_overlay_snapshot(name, || {
            render_overlay_sized(80, 24, |f| {
                let area = f.area();
                draw_sync_wait(f, area, quitting);
            })
        });
    }
}

/// A vault with backups made by "Keep both" (#865), linked to the cloud.
/// The first backup is selected.
fn vault_with_backups() -> TimeVaultState {
    let commit = |id: &str, message: &str, age_secs: i64| CommitInfo {
        id: id.to_string(),
        message: message.to_string(),
        timestamp: CREATED_AT + age_secs,
        level: 45,
        prestige: 5,
        zone: 8,
        playtime: 60 * 60 * 30,
    };
    let commits = vec![
        commit("a1b2c3d", "Before conflict resolution", 500_000),
        commit("e4f5a6b", "Prestige 4 -> 5", 300_000),
    ];
    let branch = |name: &str| TimelineInfo {
        name: name.to_string(),
        is_active: name == "main",
        head_commit: Some(commits[0].clone()),
    };
    let branches = vec![
        branch("main"),
        branch("backup-before-ascension-20261224-1430"),
        branch("backup-main-20261224-1430"),
        branch("backup-main-20261225-0900"),
        branch("before-ascension"),
    ];
    let mut vault = TimeVaultState::new(branches, commits);
    vault.selected_branch = 1;
    vault.cloud_status = crate::history::cloud::CloudStatus::Linked;
    vault.cloud_username = Some("player".to_string());
    vault.cloud_current_repo = Some("quest-saves".to_string());
    vault
}

/// Long names stay in the timeline list, next to the snapshots (#865).
#[test]
fn snapshot_time_vault_long_names() {
    for (name, width, height) in [
        ("overlay_time_vault_long_names_80x24", 80, 24),
        ("overlay_time_vault_long_names_xl_160x45", 160, 45),
    ] {
        assert_overlay_snapshot(name, || {
            let vault = vault_with_backups();
            render_overlay_sized(width, height, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                time_vault_scene::draw_time_vault(f, area, &vault, &ctx);
            })
        });
    }
}

/// A message that doesn't fit next to the title is below the panels (#879).
#[test]
fn snapshot_time_vault_cloud_error() {
    for (name, width, height) in [
        ("overlay_time_vault_cloud_error_120x40", 120, 40),
        ("overlay_time_vault_cloud_error_80x24", 80, 24),
    ] {
        assert_overlay_snapshot(name, || {
            let mut vault = vault_with_backups();
            vault.selected_branch = 0;
            let outage = "GitHub API error: status code 503: ".to_string();
            vault.cloud_status = crate::history::cloud::CloudStatus::Error(outage);
            render_overlay_sized(width, height, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                time_vault_scene::draw_time_vault(f, area, &vault, &ctx);
            })
        });
    }
}

/// The dialog grows so that the player can read the name to type (#865).
#[test]
fn snapshot_time_vault_delete_long_name() {
    assert_overlay_snapshot("overlay_time_vault_delete_long_name_80x24", || {
        let mut vault = vault_with_backups();
        vault.mode = time_vault_scene::BrowserMode::ConfirmDelete {
            branch_name: vault.branches[1].name.clone(),
        };
        vault.delete_confirm_input = "backup-before-".to_string();
        render_overlay_sized(80, 24, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            time_vault_scene::draw_time_vault(f, area, &vault, &ctx);
        })
    });
}

/// Most players who see this are new, so how to skip it must be easy to find,
/// also when an error needs more than one row.
#[test]
fn snapshot_cloud_restore_prompt() {
    // What a computer without a network reports.
    let no_network = "GitHub API error: io: failed to lookup address information: \
                      nodename nor servname provided, or not known";
    let bad_token = "GitHub API error: status code 401: Bad credentials";
    for (name, (width, height), error) in [
        ("cloud_restore_prompt_80x24", (80, 24), None),
        (
            "cloud_restore_prompt_error_80x24",
            (80, 24),
            Some(no_network),
        ),
        (
            "cloud_restore_prompt_error_40x16",
            (40, 16),
            Some(bad_token),
        ),
    ] {
        assert_overlay_snapshot(name, || {
            let mut select = CharacterSelectScreen::new();
            select.cloud_restore_error = error.map(str::to_string);
            render_overlay_sized(width, height, |f| {
                let area = f.area();
                select.draw_cloud_restore_prompt(f, area);
            })
        });
    }
}

/// Renders one overlay frame at an arbitrary size under a frozen clock
/// (the Act 2 strip layout needs a small tier).
fn render_overlay_sized(width: u16, height: u16, draw: impl FnOnce(&mut Frame)) -> String {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(draw).unwrap();
    format!("{:?}", terminal.backend().buffer())
}

#[test]
fn snapshot_voyage_junction_cards() {
    assert_overlay_snapshot("voyage_junction_xl_160x45", || {
        let voyage = fixtures::voyage_at_first_junction(frozen_utc());
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Junction { selected: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_chart_mid_leg() {
    assert_overlay_snapshot("voyage_chart_mid_leg_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_chart_dimming_mid_era() {
    // A ferry run well into the era: the old world has gone dark behind the
    // Vessel, ⊘ ports scattered across the chart, a lit path still ahead.
    assert_overlay_snapshot("voyage_chart_dimming_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let colony = fixtures::colony_midera();
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_trim_panel_mid_leg() {
    assert_overlay_snapshot("voyage_trim_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Trim { selected: 2 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_strip_small_tier() {
    assert_overlay_snapshot("voyage_strip_m_60x24", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay_sized(60, 24, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_strip_ferry_run() {
    // A ferry run (crossing 2+) embarks a counted hold, so the gauge strip
    // gains a "Carrying N souls — bound for the Tree" line the maiden voyage
    // does not show.
    assert_overlay_snapshot("voyage_strip_ferry_m_60x24", || {
        let mut voyage = fixtures::voyage_mid_leg(frozen_utc());
        voyage.crossing_number = 2;
        voyage.passengers = 1238;
        let colony = fixtures::colony_midera();
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay_sized(60, 24, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_intro() {
    assert_overlay_snapshot("voyage_intro_xl_160x45", || {
        let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
        voyage.intro_pending = true;
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_souls_panel() {
    assert_overlay_snapshot("voyage_souls_xl_160x45", || {
        let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
        // Torvald at the helm so the panel shows a post, a paused arc, and
        // resting souls side by side.
        voyage.set_station(
            crate::vessel::souls::SoulId(0),
            Some(crate::vessel::souls::Station::Helm),
        );
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Souls { selected: 1 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_boarding_ask() {
    assert_overlay_snapshot("voyage_ask_xl_160x45", || {
        let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
        // Stage Sefa's ask so the modal renders over the chart.
        voyage.pending_ask = Some(crate::vessel::souls::SoulId(4));
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_scene_playback() {
    assert_overlay_snapshot("voyage_scene_playback_xl_160x45", || {
        let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
        // Re-stage the Markets arrival unplayed and read its scene.
        voyage.phase = crate::vessel::voyage::VoyagePhase::HoldingStation {
            waypoint: crate::vessel::route::WaypointId(2),
            arrived_at_min: voyage.processed_minutes,
            scene_state: crate::vessel::voyage::SceneState::Waiting,
            arrived_by: Some(crate::vessel::route::RoadId(1)),
        };
        let playback = voyage.play_arrival_scene().expect("scene plays");
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Chart,
        };
        voyage.pages.scene = Some(crate::vessel::ScenePlay { playback, index: 0 });
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_refit_door() {
    assert_overlay_snapshot("voyage_refit_xl_160x45", || {
        let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
        voyage.pending_refit = Some(0);
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

// ── The harbor ──────────────────────────────────────────────────────────────

fn arrived_voyage() -> crate::vessel::voyage::VoyageState {
    fixtures::voyage_arrived("fixture-voyager".to_string(), frozen_utc())
}

#[test]
fn snapshot_voyage_harbor() {
    assert_overlay_snapshot("voyage_harbor_xl_160x45", || {
        let voyage = arrived_voyage();
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_harbor_strip() {
    assert_overlay_snapshot("voyage_harbor_strip_m_60x24", || {
        let voyage = arrived_voyage();
        let ui = crate::vessel::VoyageUiState::default();
        render_overlay_sized(60, 24, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

/// The fourth crossing, moored: a ferry run that carried 810 people.
fn arrived_ferry_run() -> crate::vessel::voyage::VoyageState {
    let mut voyage = arrived_voyage();
    voyage.crossing_number = 4;
    voyage.passengers = 810;
    voyage.letters_received = 0;
    voyage.gone_dark = false;
    voyage
}

/// The smallest terminal, a common one, and one with the side column.
const VOYAGE_SIZES: [(u16, u16); 3] = [(40, 16), (80, 24), (160, 45)];

fn voyage_frame(
    (cols, rows): (u16, u16),
    voyage: &crate::vessel::voyage::VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
    view: crate::vessel::VoyageView,
) -> String {
    let ui = crate::vessel::VoyageUiState { view };
    render_overlay_sized(cols, rows, |f| {
        let area = f.area();
        let ctx = LayoutContext::from_frame(f);
        super::voyage_scene::render_voyage(f, area, voyage, &ui, &ctx, colony);
    })
}

#[test]
fn the_harbor_says_the_same_in_every_layout() {
    use crate::vessel::VoyageView;
    let ferry = arrived_ferry_run();
    let maiden = arrived_voyage();
    let mut midera = fixtures::colony_midera();
    midera.souls_remaining = 49_253;
    let mut one_left = midera.clone();
    one_left.souls_remaining = 1;
    let over = fixtures::colony_era_complete();
    for (voyage, colony, ashore, waiting) in [
        (&maiden, &midera, "4 souls came", "49,253 still wait in"),
        (&ferry, &midera, "810 souls came", "49,253 still wait in"),
        (
            &ferry,
            &one_left,
            "810 souls came",
            "\u{2502}1 still waits in",
        ),
        (&ferry, &over, "810 souls came", "No one is left in"),
    ] {
        for size in VOYAGE_SIZES {
            let frame = voyage_frame(size, voyage, Some(colony), VoyageView::Chart);
            for text in [ashore, waiting, "Quit"] {
                assert!(frame.contains(text), "{text}: {frame}");
            }
            for gauge in ["Provisions", "Pace", "Carrying", "\u{25bc}"] {
                assert!(!frame.contains(gauge), "{gauge}: {frame}");
            }
        }
    }
    assert_overlay_snapshot("voyage_harbor_ferry_s_40x16", || {
        voyage_frame((40, 16), &ferry, Some(&midera), VoyageView::Chart)
    });
}

#[test]
fn hull_scars_show_in_every_layout() {
    use crate::vessel::VoyageView;
    let mut voyage = fixtures::voyage_mid_leg(frozen_utc());
    voyage.crossing_number = 2;
    voyage.passengers = 1238;
    let colony = fixtures::colony_midera();
    let mut frame = |scars, size| {
        voyage.hull_wear = scars;
        voyage_frame(size, &voyage, Some(&colony), VoyageView::Chart)
    };
    for size in VOYAGE_SIZES {
        assert!(!frame(0, size).contains("scarred"));
        let scarred = frame(6, size);
        assert!(
            scarred.contains("scarred \u{00d7}6 \u{2014} burns 30% more")
                && scarred.contains("Quit")
                && !scarred.contains('\u{25bc}'),
            "{scarred}"
        );
    }
}

#[test]
fn a_ferry_run_shows_no_letters() {
    use crate::vessel::VoyageView;
    for (view, letters) in [
        (VoyageView::Manifest { scroll: 0 }, "Letters kept"),
        (VoyageView::Record { scroll: 0 }, "The letters, kept"),
    ] {
        // Tall enough for the whole page.
        let size = (160, 120);
        assert!(voyage_frame(size, &arrived_voyage(), None, view).contains(letters));
        let ferry = voyage_frame(size, &arrived_ferry_run(), None, view);
        assert!(!ferry.contains(letters), "{ferry}");
    }
}

#[test]
fn snapshot_voyage_reckoning_early() {
    // A few crossings in, all three yards still affordable — the state where
    // the yard comparison is a live decision.
    assert_overlay_snapshot("voyage_reckoning_early_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let colony = fixtures::colony_early();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Reckoning { scroll: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_reckoning() {
    assert_overlay_snapshot("voyage_reckoning_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let colony = fixtures::colony_midera();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Reckoning { scroll: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_dock_just_docked() {
    // A crossing just delivered; Riftglass hasn't charged at all yet.
    assert_overlay_snapshot("voyage_dock_just_docked_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let mut colony = fixtures::colony_midera();
        colony.dock(frozen_utc());
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Dock {
                confirm_pending: false,
            },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_dock_jump_confirmation() {
    // The one-way, no-undo jump commitment's second key press.
    assert_overlay_snapshot("voyage_dock_confirm_xl_160x45", || {
        let voyage = fixtures::voyage_mid_leg(frozen_utc());
        let mut colony = fixtures::colony_midera();
        colony.dock(frozen_utc());
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Dock {
                confirm_pending: true,
            },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_manifest() {
    assert_overlay_snapshot("voyage_manifest_xl_160x45", || {
        let voyage = arrived_voyage();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Manifest { scroll: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_voyage_keepsake_chart() {
    assert_overlay_snapshot("voyage_keepsake_xl_160x45", || {
        let voyage = arrived_voyage();
        let (x, y) = crate::vessel::route::waypoint(crate::vessel::route::ROUTE_SINK).chart_pos;
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Keepsake { x, y },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

/// Every voyage panel at the smallest M terminal (60×24) and at the smallest
/// supported one (40×16): the release-polish small-terminal net. A panel that
/// can't fit must degrade deliberately (compact layout or an explicit notice),
/// never overflow or panic — these snapshots are what pin that.
#[test]
fn snapshot_voyage_panels_small_terminal() {
    use crate::vessel::{VoyageUiState, VoyageView};
    let at_junction = || fixtures::voyage_at_first_junction(frozen_utc());
    let docked = VoyageView::Dock {
        confirm_pending: false,
    };
    let cases = [
        (
            "junction",
            VoyageView::Junction { selected: 0 },
            at_junction(),
        ),
        ("trim", VoyageView::Trim { selected: 1 }, at_junction()),
        (
            "rumors",
            VoyageView::Rumors { scroll: 0 },
            voyage_with_a_full_log(),
        ),
        ("souls", VoyageView::Souls { selected: 0 }, at_junction()),
        ("watch", VoyageView::Watch { selected: 0 }, at_junction()),
        (
            "souls_last",
            VoyageView::Souls { selected: 6 },
            voyage_with_a_full_crew_and_no_ask(),
        ),
        (
            "junction_last",
            VoyageView::Junction { selected: 1 },
            voyage_at_the_last_lantern(),
        ),
        (
            "farewell",
            VoyageView::Farewell { selected: 0 },
            voyage_with_a_full_crew(),
        ),
        (
            "reckoning",
            VoyageView::Reckoning { scroll: 0 },
            arrived_voyage(),
        ),
        ("dock", docked, arrived_voyage()),
        (
            "dock_confirm",
            VoyageView::Dock {
                confirm_pending: true,
            },
            arrived_voyage(),
        ),
        (
            "manifest",
            VoyageView::Manifest { scroll: 0 },
            arrived_voyage(),
        ),
        (
            "keepsake",
            VoyageView::Keepsake { x: 40, y: 40 },
            arrived_voyage(),
        ),
        ("record", VoyageView::Record { scroll: 0 }, arrived_voyage()),
    ];
    for (name, view, voyage) in cases {
        let mut colony = fixtures::colony_midera();
        if name.starts_with("dock") {
            colony.dock(frozen_utc());
        }
        let ui = VoyageUiState { view };
        for (tier, cols, rows) in [("m", 60, 24), ("s", 40, 16)] {
            assert_overlay_snapshot(&format!("voyage_{name}_{tier}_{cols}x{rows}"), || {
                render_overlay_sized(cols, rows, |f| {
                    let area = f.area();
                    let ctx = LayoutContext::from_frame(f);
                    super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
                })
            });
        }
    }
}

/// Seven aboard, which is a full crew, and the last soul asking.
fn voyage_with_a_full_crew() -> crate::vessel::voyage::VoyageState {
    use crate::vessel::souls::SoulId;
    let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
    let strangers = (0..8).map(SoulId).filter(|id| !voyage.met(*id));
    for id in strangers.collect::<Vec<_>>() {
        voyage.pending_ask = Some(id);
        voyage.accept_ask();
    }
    assert!(voyage.pending_ask.is_some());
    voyage
}

fn voyage_with_a_full_crew_and_no_ask() -> crate::vessel::voyage::VoyageState {
    let mut voyage = voyage_with_a_full_crew();
    voyage.pending_ask = None;
    voyage
}

/// The longest card there is, below another one: the whole crew has something to
/// say about the road.
fn voyage_at_the_last_lantern() -> crate::vessel::voyage::VoyageState {
    let mut voyage = voyage_with_a_full_crew_and_no_ask();
    voyage.phase = crate::vessel::voyage::VoyagePhase::HoldingStation {
        waypoint: crate::vessel::route::WaypointId(24),
        arrived_at_min: voyage.processed_minutes,
        scene_state: crate::vessel::voyage::SceneState::Played,
        arrived_by: None,
    };
    voyage
}

/// More in the log than a small terminal can show.
fn voyage_with_a_full_log() -> crate::vessel::voyage::VoyageState {
    use crate::vessel::route::{RumorId, WaypointId};
    let mut voyage = arrived_voyage();
    voyage.rumors = [0, 1]
        .map(|n| crate::vessel::voyage::LearnedRumor {
            rumor: RumorId(n),
            learned_at: WaypointId(4),
        })
        .to_vec();
    voyage
}

/// What covers the chart in the smallest supported terminal: the strip, and
/// the windows that open on it.
#[test]
fn snapshot_voyage_windows_smallest_terminal() {
    use crate::vessel::{SceneModal, ScenePlay};
    let at_junction = || fixtures::voyage_at_first_junction(frozen_utc());
    let under_way = fixtures::voyage_mid_leg(frozen_utc());
    let mut ferry = under_way.clone();
    ferry.crossing_number = 2;
    ferry.passengers = 1238;
    // Everything a port can offer at once: roads, a rumor, and the way on.
    let mut port = at_junction();
    port.phase = crate::vessel::voyage::VoyagePhase::HoldingStation {
        waypoint: crate::vessel::route::WaypointId(12),
        arrived_at_min: port.processed_minutes,
        scene_state: crate::vessel::voyage::SceneState::Played,
        arrived_by: None,
    };
    port.crossing_number = 2;
    port.passengers = 1238;
    let mut intro = at_junction();
    intro.intro_pending = true;
    let mut ask = at_junction();
    ask.pending_ask = Some(crate::vessel::souls::SoulId(4));
    let mut refit = at_junction();
    refit.pending_refit = Some(0);
    let mut mend = refit.clone();
    mend.hull_wear = 2;
    let mut message = at_junction();
    message.pages.message = Some(SceneModal {
        title: "Lio is strained".to_string(),
        body: "Stood three nights running \u{2014} their kind hands falter until they rest."
            .to_string(),
    });
    // The longest letter there is, and the longest page of a scene.
    let last = &crate::vessel::letters::LAST_LETTER;
    let mut letter = at_junction();
    letter.pages.message = Some(SceneModal {
        title: format!("A letter from {}", last.sender),
        body: last.text.to_string(),
    });
    let mut scene = at_junction();
    scene.pages.scene = Some(ScenePlay {
        playback: crate::vessel::voyage::ScenePlayback {
            title: "The Shallows Gate".to_string(),
            paragraphs: vec![crate::vessel::scenes::chapter_close_beat(
                crate::vessel::route::Chapter::Shallows,
            )
            .to_string()],
            payout_note: "the hold gains 15 \u{00b7} a rumor learned".to_string(),
        },
        index: 0,
    });
    for (name, voyage) in [
        ("strip", under_way),
        ("strip_ferry", ferry),
        ("strip_port", port),
        ("harbor_strip", arrived_voyage()),
        ("intro", intro),
        ("ask", ask),
        ("ask_full", voyage_with_a_full_crew()),
        ("refit", refit),
        ("refit_mend", mend),
        ("message", message),
        ("letter", letter),
        ("scene_playback", scene),
    ] {
        assert_overlay_snapshot(&format!("voyage_{name}_s_40x16"), || {
            let ui = crate::vessel::VoyageUiState::default();
            let colony = fixtures::colony_midera();
            render_overlay_sized(40, 16, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
            })
        });
    }
}

/// A window can't be scrolled, so all of its text has to be there, with the title
/// it has in the game. Letters used to lose their end, in a terminal of any size.
#[test]
fn every_scene_letter_and_refit_fits_the_smallest_terminal() {
    use crate::vessel::{
        letters, refits::REFIT_PAIRS, route, scenes, souls::SOULS, SceneModal, ScenePlay,
    };
    let assert_fits = |voyage: &crate::vessel::voyage::VoyageState, texts: &[&str]| {
        let ui = crate::vessel::VoyageUiState::default();
        let rows = render_overlay_rows_sized(40, 16, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, voyage, &ui, &ctx, None);
        });
        let frame = rows.join("\n");
        // As a reader sees it: without the border, and with lines run together.
        let read = frame.replace(
            |c| "\u{250c}\u{2510}\u{2514}\u{2518}\u{2500}\u{2502}".contains(c),
            " ",
        );
        let read = read.split_whitespace().collect::<Vec<_>>().join(" ");
        for text in texts {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(read.contains(&text), "lost {text:?}:\n{frame}");
        }
        assert!(!frame.contains('\u{25bc}'), "{frame}");
    };

    let mut pages: Vec<(&str, String)> = Vec::new();
    for port in &route::WAYPOINTS {
        let scene = scenes::scene_def(port.id);
        let colors = scene.colors.iter().map(|(_, line)| line);
        let lines = scene.beats.iter().chain(colors);
        pages.extend(lines.map(|line| (port.name, line.to_string())));
        if route::is_chapter_gateway(port.id) {
            let close = scenes::chapter_close_beat(port.chapter);
            pages.push((port.name, close.to_string()));
        }
    }
    let tree = route::waypoint(route::ROUTE_SINK).name;
    let rail = SOULS.iter().map(|soul| soul.rail_line);
    let finale = rail.chain([scenes::FINALE_HARBOR, scenes::FINALE_LAMP]);
    pages.extend(finale.map(|text| (tree, text.to_string())));
    let account = scenes::epilogue_account_beat(88_600, 11_400, 22, 300, 6);
    let epilogue = [
        scenes::EPILOGUE_LANDFALL,
        account.as_str(),
        scenes::EPILOGUE_SHIP_AT_REST,
        scenes::EPILOGUE_VERITY,
        scenes::EPILOGUE_DOOR_AJAR,
    ];
    pages.extend(epilogue.map(|text| (scenes::EPILOGUE_TITLE, text.to_string())));

    let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
    let payout_note = "the hold gains 15 \u{00b7} a rumor learned";
    for (title, page) in pages {
        voyage.pages.scene = Some(ScenePlay {
            playback: crate::vessel::voyage::ScenePlayback {
                title: title.to_string(),
                paragraphs: vec![page.clone()],
                payout_note: payout_note.to_string(),
            },
            index: 0,
        });
        assert_fits(&voyage, &[title, &page, payout_note, "[Enter] Close"]);
    }

    voyage.pages.scene = None;
    let mut messages: Vec<SceneModal> = (0..letters::LETTERS.len() as u8)
        .chain([letters::LAST_LETTER_EVENT, letters::MAIL_FAILS_EVENT])
        .map(|event| letters::letter_page(event, |_| true).expect("a page to read"))
        .collect();
    let recoveries = [
        route::Chapter::Shallows,
        route::Chapter::DriftRoads,
        route::Chapter::StarlessDeep,
        route::Chapter::RootsOfLight,
    ]
    .map(scenes::recovery_scene);
    let arcs = SOULS.iter().flat_map(|soul| soul.arc);
    let moments = arcs.map(|beat| (beat.title, beat.text)).chain(recoveries);
    messages.extend(moments.map(|(title, body)| SceneModal {
        title: title.to_string(),
        body: body.to_string(),
    }));
    for message in messages {
        voyage.pages.message = Some(message.clone());
        assert_fits(&voyage, &[&message.title, &message.body, "[Esc] Close"]);
    }

    voyage.pages.message = None;
    voyage.hull_wear = 6;
    for pair in 0..REFIT_PAIRS.len() {
        voyage.pending_refit = Some(pair as u8);
        let title = "The yard makes an offer";
        assert_fits(&voyage, &[title, "[M] Mend her", "choice."]);
    }
}

/// The voyage screen as rows of text, without a colony.
fn voyage_rows(
    voyage: &crate::vessel::voyage::VoyageState,
    view: crate::vessel::VoyageView,
    width: u16,
    height: u16,
) -> Vec<String> {
    let ui = crate::vessel::VoyageUiState { view };
    render_overlay_rows_sized(width, height, |f| {
        let area = f.area();
        let ctx = LayoutContext::from_frame(f);
        super::voyage_scene::render_voyage(f, area, voyage, &ui, &ctx, None);
    })
}

#[test]
fn a_postscript_stands_on_its_own() {
    let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
    voyage.pages.message = crate::vessel::letters::letter_page(4, |_| true);
    for (width, height) in [(80, 24), (40, 16)] {
        let rows = voyage_rows(&voyage, Default::default(), width, height);
        // The window is the widest thing between two borders.
        let text: Vec<&str> = rows
            .iter()
            .filter_map(|row| row.split('\u{2502}').max_by_key(|part| part.len()))
            .map(str::trim)
            .collect();
        let at = text.iter().position(|row| row.starts_with("P.S. Is"));
        let at = at.unwrap_or_else(|| panic!("{}", rows.join("\n")));
        assert!(text[at - 1].is_empty(), "{}", rows.join("\n"));
    }
}

/// No key is parted from its label, on any screen with a line of key hints.
#[test]
fn key_hints_stay_whole_at_any_width() {
    use crate::vessel::VoyageView;
    let at_junction = || fixtures::voyage_at_first_junction(frozen_utc());
    let under_way = || fixtures::voyage_mid_leg(frozen_utc());
    let port = [
        "[Enter] Course",
        "[S] Souls",
        "[W] Watch",
        "[T] Pace",
        "[R] Log",
        "[L] Reckoning",
        "[Q] Quit",
    ];
    let harbor = [
        "[N] Dock",
        "[M] Manifest",
        "[K] Chart",
        "[R] Record",
        "[L] Reckoning",
        "[Q] Quit",
    ];
    let dock = VoyageView::Dock {
        confirm_pending: false,
    };
    let chart = VoyageView::Chart;
    let cases = [
        (at_junction(), chart, port.as_slice()),
        (under_way(), chart, &port[1..]),
        (arrived_voyage(), chart, &harbor),
        (
            at_junction(),
            VoyageView::Junction { selected: 0 },
            &["[Enter] commit", "[Esc] back"],
        ),
        (
            at_junction(),
            VoyageView::Trim { selected: 0 },
            &["[Enter] set", "[Esc] back"],
        ),
        (
            at_junction(),
            VoyageView::Souls { selected: 0 },
            &["[Enter] cycle post", "[Esc] back"],
        ),
        (
            at_junction(),
            VoyageView::Watch { selected: 0 },
            &["[Enter] cycle stander", "[Esc] back"],
        ),
        (
            voyage_with_a_full_crew(),
            VoyageView::Farewell { selected: 0 },
            &["[Enter] farewell", "[Esc] back to the ask"],
        ),
        (
            arrived_voyage(),
            dock,
            &[
                "[J] / [Enter] Jump",
                "[L] Reckoning",
                "[R] Record",
                "[Esc] Chart",
            ],
        ),
    ];
    for (voyage, view, hints) in cases {
        for (width, height) in (40..=80).map(|w| (w, 24)).chain([(120, 40), (160, 45)]) {
            let rows = if view == dock {
                let mut colony = fixtures::colony_midera();
                colony.dock(frozen_utc());
                let ui = crate::vessel::VoyageUiState { view };
                render_overlay_rows_sized(width, height, |f| {
                    let area = f.area();
                    let ctx = LayoutContext::from_frame(f);
                    super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
                })
            } else {
                voyage_rows(&voyage, view, width, height)
            };
            for hint in hints {
                assert!(
                    rows.iter().any(|row| row.contains(hint)),
                    "{hint:?} is broken at {width}x{height}:\n{}",
                    rows.join("\n")
                );
            }
        }
    }
}

#[test]
fn a_rumor_is_offered_only_when_it_can_be_bought() {
    let screen = |voyage: &crate::vessel::voyage::VoyageState| {
        voyage_rows(voyage, Default::default(), 40, 16).join("\n")
    };
    let mut voyage = fixtures::voyage_at_first_junction(frozen_utc());
    assert!(screen(&voyage).contains("[B] Buy a rumor (6 provisions)"));

    voyage.provisions = 5.0;
    let poor = screen(&voyage);
    assert!(!poor.contains("[B]"), "{poor}");
    assert!(
        poor.contains("A rumor costs 6: too few provisions"),
        "{poor}"
    );

    voyage.provisions = 50.0;
    voyage.rumors = crate::vessel::route::RUMORS
        .iter()
        .map(|rumor| crate::vessel::voyage::LearnedRumor {
            rumor: rumor.id,
            learned_at: crate::vessel::route::ROUTE_START,
        })
        .collect();
    assert!(!screen(&voyage).contains("umor"), "{}", screen(&voyage));
}

/// The next key opens a message, so the chart says that instead of its keys.
#[test]
fn the_chart_tells_of_waiting_messages() {
    let note = |n: usize| crate::vessel::SceneModal {
        title: format!("Message {n}"),
        body: "Read me.".to_string(),
    };
    for (width, height) in [(160, 45), (80, 24), (40, 16)] {
        for mut voyage in [
            fixtures::voyage_mid_leg(frozen_utc()),
            fixtures::voyage_at_first_junction(frozen_utc()),
            arrived_voyage(),
        ] {
            let mut screen = |waiting: usize, open: bool| {
                voyage.pages.waiting = (0..waiting).map(note).collect();
                voyage.pages.message = open.then(|| note(9));
                voyage_rows(&voyage, Default::default(), width, height).join("\n")
            };
            let three = screen(3, false);
            assert!(three.contains("3 messages waiting"), "{three}");
            assert!(three.contains("any key reads them"), "{three}");
            assert!(!three.contains("[Q] Quit"), "{three}");
            let one = screen(1, false);
            assert!(one.contains("1 message waiting"), "{one}");
            assert!(one.contains("any key reads it"), "{one}");
            assert!(!screen(3, true).contains("waiting"));
            assert!(screen(0, false).contains("[Q] Quit"));
        }
    }
}

/// The messages about lost save files are the longest: they name the files.
#[test]
fn every_message_about_a_lost_file_fits_the_smallest_terminal() {
    use crate::vessel::persistence::{save_colony_in, save_voyage_in};
    const ID: &str = "00000000-0000-4000-8000-000000000001";
    let mut colony = fixtures::colony_midera();
    colony.character_id = ID.to_string();
    let mut era_over = fixtures::colony_era_complete();
    era_over.character_id = ID.to_string();
    let maiden = crate::vessel::voyage::VoyageState::begin(ID.to_string(), 1, frozen_utc());
    let mut landed = fixtures::voyage_arrived(ID.to_string(), frozen_utc());
    let first_landed = landed.clone();
    landed.crossing_number = 17;
    landed.passengers = 12_460;
    let mut at_sea = maiden.clone();
    at_sea.crossing_number = 17;

    let mut hero = crate::core::game_state::GameState::new("Hero".to_string(), 0);
    hero.character_id = ID.to_string();
    hero.vessel_arrived = true;
    let mut ended = hero.clone();
    ended.last_crossing_complete = true;
    // `None` is a damaged file.
    let cases = [
        ("tree", &hero, None, Some(&colony)),
        ("harbor", &ended, None, Some(&era_over)),
        ("both", &hero, None, None),
        ("maiden", &hero, Some(&maiden), None),
        ("first landfall", &hero, Some(&first_landed), None),
        ("landfall", &hero, Some(&landed), None),
        ("at sea", &hero, Some(&at_sea), None),
        ("ended", &ended, Some(&landed), None),
    ];
    for (name, hero, voyage, colony) in cases {
        for may_save in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let damage = |kind: &str| {
                std::fs::write(dir.path().join(format!("{kind}-{ID}.json")), "{{").unwrap();
            };
            match voyage {
                Some(voyage) => save_voyage_in(dir.path(), voyage).unwrap(),
                None => damage("voyage"),
            }
            match colony {
                Some(colony) => save_colony_in(dir.path(), colony).unwrap(),
                None => damage("colony"),
            }
            let mut open =
                crate::vessel::recovery::open_crossing(dir.path(), hero, 1, frozen_utc(), may_save);
            open.voyage.intro_pending = false;
            let ui = crate::vessel::VoyageUiState::default();
            let frame = render_overlay_sized(40, 16, |f| {
                let area = f.area();
                let ctx = LayoutContext::from_frame(f);
                super::voyage_scene::render_voyage(f, area, &open.voyage, &ui, &ctx, None);
            });
            assert!(
                frame.contains("earlier save.")
                    && frame.contains("[Esc] Close")
                    && !frame.contains('\u{25bc}'),
                "{name}: {frame}"
            );
        }
    }
}

/// After the Last Crossing nothing is for sale: no prices and no keys (#902).
#[test]
fn snapshot_voyage_reckoning_era_over() {
    let mut voyage = arrived_voyage();
    let colony = fixtures::colony_era_complete();
    let ui = crate::vessel::VoyageUiState {
        view: crate::vessel::VoyageView::Reckoning { scroll: 0 },
    };
    let draw = |cols, rows, voyage: &crate::vessel::voyage::VoyageState, colony| {
        render_overlay_sized(cols, rows, |f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, voyage, &ui, &ctx, colony);
        })
    };
    for (tier, cols, rows) in [("xl", 160, 45), ("s", 40, 16)] {
        assert_overlay_snapshot(
            &format!("voyage_reckoning_era_over_{tier}_{cols}x{rows}"),
            || draw(cols, rows, &voyage, Some(&colony)),
        );
    }
    voyage.colony_lost = true;
    assert_overlay_snapshot("voyage_reckoning_lost_s_40x16", || {
        draw(40, 16, &voyage, None)
    });
}

#[test]
fn snapshot_voyage_dock_era_over() {
    // After the Last Crossing: the quiet harbor — no charge bar, no jump
    // affordance, the door in the root-wall ajar.
    assert_overlay_snapshot("voyage_dock_era_over_xl_160x45", || {
        let voyage = arrived_voyage();
        let colony = fixtures::colony_era_complete();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Dock {
                confirm_pending: false,
            },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_dock_era_over_small_terminal() {
    let view = crate::vessel::VoyageView::Dock {
        confirm_pending: false,
    };
    let colony = fixtures::colony_era_complete();
    assert_overlay_snapshot("voyage_dock_era_over_s_40x16", || {
        voyage_frame((40, 16), &arrived_ferry_run(), Some(&colony), view)
    });
    assert_overlay_snapshot("voyage_dock_era_over_m_80x24", || {
        voyage_frame((80, 24), &arrived_ferry_run(), Some(&colony), view)
    });
}

#[test]
fn snapshot_voyage_record_era_closed() {
    // The Record with the era's settled account pinned above the log.
    assert_overlay_snapshot("voyage_record_era_closed_xl_160x45", || {
        let voyage = arrived_voyage();
        let colony = fixtures::colony_era_complete();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Record { scroll: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, Some(&colony));
        })
    });
}

#[test]
fn snapshot_voyage_record() {
    assert_overlay_snapshot("voyage_record_xl_160x45", || {
        let voyage = arrived_voyage();
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Record { scroll: 0 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

/// No Right Path, rule 3, as a test: pan the keepsake chart across the
/// whole canvas and assert no unvisited, un-crossed-out waypoint's name
/// ever reaches the frame. The fog outlives the crossing.
#[test]
fn keepsake_chart_never_reveals_the_fog() {
    use crate::vessel::route;
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let voyage = arrived_voyage();
    let visited: std::collections::HashSet<_> = voyage.visited.iter().copied().collect();
    let untaken_dests: std::collections::HashSet<_> =
        voyage.untaken.iter().map(|r| route::road(*r).to).collect();

    for (cx, cy) in [(0u16, 0u16), (30, 22), (60, 45), (90, 67), (119, 89)] {
        let lines = super::voyage_scene::chart_lines_centered(
            &voyage,
            100,
            44,
            cx,
            cy,
            &std::collections::HashSet::new(),
        );
        let text: String = lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| s.content.clone()))
            .collect();
        for wp in &route::WAYPOINTS {
            if !visited.contains(&wp.id) && !untaken_dests.contains(&wp.id) {
                assert!(
                    !text.contains(wp.name),
                    "the fog broke at ({cx},{cy}): {} was never seen and \
                     must never be named",
                    wp.name
                );
            }
        }
    }
}

/// Every line of the whole chart as one string.
fn whole_chart(voyage: &crate::vessel::voyage::VoyageState) -> String {
    let dark = std::collections::HashSet::new();
    super::voyage_scene::chart_lines_centered(voyage, 160, 90, 60, 45, &dark)
        .iter()
        .flat_map(|l| l.spans.iter().map(|s| s.content.clone()))
        .collect()
}

#[test]
fn the_lantern_mast_names_one_road_further() {
    use crate::vessel::route;
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut voyage = fixtures::voyage_mid_leg(frozen_utc());
    let next = voyage.current_road().unwrap().to;
    let beyond: Vec<_> = route::roads_from(next)
        .map(|r| route::waypoint(r.to))
        .collect();
    let after: Vec<_> = beyond
        .iter()
        .flat_map(|w| route::roads_from(w.id).map(|r| route::waypoint(r.to)))
        .filter(|w| !beyond.iter().any(|b| b.id == w.id))
        .collect();
    let chart = whole_chart(&voyage);
    assert!(beyond.iter().any(|w| !chart.contains(w.name)));
    voyage
        .refits
        .push(crate::vessel::refits::RefitId::LanternMast);
    let chart = whole_chart(&voyage);
    assert!(beyond.iter().all(|w| chart.contains(w.name)));
    assert!(after.iter().all(|w| !chart.contains(w.name)));
}

#[test]
fn the_chart_keeps_the_names_of_earlier_crossings() {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let before = arrived_voyage();
    let colony = crate::vessel::colony::ColonyState::found("chart".to_string());
    let next =
        crate::vessel::voyage::VoyageState::begin_ferry(&before, 5, frozen_utc(), &colony, 1.0);
    let (old, new) = (whole_chart(&before), whole_chart(&next));
    for port in &before.visited {
        let name = crate::vessel::route::waypoint(*port).name;
        assert!(!old.contains(name) || new.contains(name), "{name} is gone");
    }
}

#[test]
fn snapshot_voyage_watch_panel() {
    assert_overlay_snapshot("voyage_watch_xl_160x45", || {
        let mut voyage = fixtures::voyage_mid_leg(frozen_utc());
        voyage.set_station(
            crate::vessel::souls::SoulId(2),
            Some(crate::vessel::souls::Station::Watch),
        );
        let ui = crate::vessel::VoyageUiState {
            view: crate::vessel::VoyageView::Watch { selected: 1 },
        };
        render_overlay(|f| {
            let area = f.area();
            let ctx = LayoutContext::from_frame(f);
            super::voyage_scene::render_voyage(f, area, &voyage, &ui, &ctx, None);
        })
    });
}

#[test]
fn snapshot_launch_transition_first_beat() {
    assert_overlay_snapshot("launch_transition_beat1_xl_160x45", || {
        render_overlay(|f| {
            let area = f.area();
            super::vessel_scene::render_launch_transition(f, area, 1, FROZEN_MILLIS as u128);
        })
    });
}

/// The longest sentence of the launch is 59 columns wide.
#[test]
fn launch_transition_keeps_every_word_on_the_smallest_terminal() {
    use crate::vessel::transition::{beat, BEAT_COUNT};
    for n in 1..BEAT_COUNT {
        let frame = render_overlay_sized(40, 16, |f| {
            super::vessel_scene::render_launch_transition(f, f.area(), n, FROZEN_MILLIS as u128);
        });
        for word in beat(n).lines.iter().flat_map(|line| line.split(' ')) {
            assert!(frame.contains(word), "beat {n} lost {word:?}:\n{frame}");
        }
        assert!(frame.contains("[Enter]"), "{frame}");
    }
}

#[test]
fn snapshot_launch_transition_final_beat() {
    assert_overlay_snapshot("launch_transition_beat5_xl_160x45", || {
        render_overlay(|f| {
            let area = f.area();
            super::vessel_scene::render_launch_transition(
                f,
                area,
                crate::vessel::transition::BEAT_COUNT,
                FROZEN_MILLIS as u128,
            );
        })
    });
}
