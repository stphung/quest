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

use super::responsive::LayoutContext;
use super::scene_fx::display_width;
use super::{clock, deep_scene, haven_scene, loom_scene, soulforge_scene, stormglass_scene};
use crate::achievements::Achievements;
use crate::challenges::menu::ChallengeType;
use crate::core::clock::UtcTime;
use crate::deep::{DeepUiState, DeepView};
use crate::enhancement::{
    AttemptCancelled, EnhancementProgress, EnhancementResult, SoulforgePhase, SoulforgeUiState,
};
use crate::fixtures;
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

/// A hero on the Vessel screen: `ranks` held, and whether the departure was
/// already watched to its end.
fn vessel_screen(width: u16, height: u16, ranks: u64, seen: bool) -> String {
    let mut state = fixtures::fresh("Launch", CREATED_AT);
    state.vessel_signal_discovered = true;
    state.ascension_level = crate::vessel::LAUNCH_REQUIRED_ASCENSION;
    state.prestige_rank = ranks;
    state.vessel_departure_seen = seen;
    let loom = fixtures::loom_finished(7);
    render_overlay_sized(width, height, |f| {
        let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
        super::vessel_scene::render_vessel_overlay(f, area, &state, &loom, &ctx);
    })
}

/// The signal that reveals the Vessel, and the Vessel screen before it is
/// ready, once it is, and after the departure was watched.
#[test]
fn snapshot_vessel_modals() {
    for (width, height) in [(80, 30), (40, 16)] {
        assert_overlay_snapshot(&format!("vessel_discovery_{width}x{height}"), || {
            render_overlay_sized(width, height, |f| {
                let (area, ctx) = (f.area(), LayoutContext::from_frame(f));
                super::vessel_scene::render_vessel_discovery_modal(f, area, &ctx);
            })
        });
        assert_overlay_snapshot(&format!("vessel_waiting_{width}x{height}"), || {
            vessel_screen(width, height, 120_000, false)
        });
        assert_overlay_snapshot(&format!("vessel_ready_{width}x{height}"), || {
            vessel_screen(width, height, 300_000, false)
        });
        assert_overlay_snapshot(&format!("vessel_seen_{width}x{height}"), || {
            vessel_screen(width, height, 300_000, true)
        });
    }
}

/// The words of a frame as one line of text, without its border, so that a
/// sentence the screen wrapped reads as written.
fn flowed(frame: &str) -> String {
    let rows = frame.lines().filter_map(|line| {
        let row = line.trim().strip_prefix('"')?;
        row.rsplit_once('"').map(|(text, _)| text)
    });
    let text: String = rows.flat_map(|row| [row, " "]).collect();
    let text = text.replace('\u{2502}', " ");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The Vessel screen never says that watching costs anything, and says what
/// the hero keeps, at every size and in every state that offers the departure.
#[test]
fn the_vessel_screen_promises_only_what_happens() {
    for (width, height) in [(160, 45), (80, 30), (60, 24), (40, 16)] {
        let screen = |ranks, seen| flowed(&vessel_screen(width, height, ranks, seen));
        let waiting = screen(120_000, false);
        assert!(!waiting.contains("[Enter]"), "{waiting}");
        assert!(waiting.contains("[Esc]"), "{waiting}");

        for seen in [false, true] {
            let frame = screen(250_000, seen);
            assert!(frame.contains("[Enter] Watch the departure"), "{frame}");
            assert!(
                frame.contains("Nothing is spent. Your hero stays here and plays on."),
                "{frame}"
            );
            assert!(frame.contains("[Esc]"), "{frame}");
        }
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

/// The hero has too few Prestige Ranks for the attempt.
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

/// Renders one overlay frame at an arbitrary size under a frozen clock.
fn render_overlay_sized(width: u16, height: u16, draw: impl FnOnce(&mut Frame)) -> String {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(draw).unwrap();
    format!("{:?}", terminal.backend().buffer())
}

/// The departure at beat `n`, entered at the frozen instant.
fn departure_at(n: u8) -> crate::vessel::departure::Departure {
    crate::vessel::departure::Departure {
        beat: n,
        beat_started_ms: FROZEN_MILLIS as u128,
    }
}

#[test]
fn snapshot_departure_first_beat() {
    assert_overlay_snapshot("departure_beat1_xl_160x45", || {
        render_overlay(|f| {
            super::vessel_scene::render_departure(f, f.area(), &departure_at(1));
        })
    });
}

/// The longest sentence of the departure is 59 columns wide.
#[test]
fn departure_keeps_every_word_and_key_on_the_smallest_terminal() {
    use crate::vessel::departure::{beat, BEAT_COUNT};
    for n in 1..=BEAT_COUNT {
        let frame = render_overlay_sized(40, 16, |f| {
            super::vessel_scene::render_departure(f, f.area(), &departure_at(n));
        });
        // The last beat is a picture.
        let lines = if n == BEAT_COUNT {
            &[][..]
        } else {
            beat(n).lines
        };
        for word in lines.iter().flat_map(|line| line.split(' ')) {
            assert!(frame.contains(word), "beat {n} lost {word:?}:\n{frame}");
        }
        assert!(frame.contains("[Enter]"), "{frame}");
        assert!(frame.contains("[Esc]"), "{frame}");
    }
}

#[test]
fn snapshot_departure_final_beat() {
    assert_overlay_snapshot("departure_beat5_xl_160x45", || {
        render_overlay(|f| {
            super::vessel_scene::render_departure(
                f,
                f.area(),
                &departure_at(crate::vessel::departure::BEAT_COUNT),
            );
        })
    });
}

/// The departure is drawn over the running game, so it must leave nothing of
/// the screen beneath it.
#[test]
fn the_departure_covers_the_whole_screen() {
    use ratatui::widgets::{Block, Borders, Paragraph};
    for n in 1..=crate::vessel::departure::BEAT_COUNT {
        let frame = render_overlay_sized(80, 24, |f| {
            let area = f.area();
            let noise = "#".repeat(usize::from(area.width) * usize::from(area.height));
            let block = Block::default().borders(Borders::ALL);
            f.render_widget(Paragraph::new(noise).block(block), area);
            super::vessel_scene::render_departure(f, area, &departure_at(n));
        });
        for under in ['#', '\u{2502}', '\u{250c}'] {
            assert!(!frame.contains(under), "beat {n} shows {under:?}:\n{frame}");
        }
    }
}
