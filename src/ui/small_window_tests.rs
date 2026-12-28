//! Lists and panels in windows of many sizes: the highlighted entry of a list
//! is in sight wherever the cursor is, and no text runs into a frame.

use super::game_common::RewardTerms;
use super::responsive::LayoutContext;
use super::time_vault_scene::TimeVaultState;
use super::{challenge_menu_scene, clock, deep_scene, haven_scene, time_vault_scene};
use crate::achievements::Achievements;
use crate::challenges::menu::{create_challenge, ChallengeMenu, ChallengeType};
use crate::core::clock::{SignedDuration, UtcTime};
use crate::core::game_state::GameState;
use crate::deep::types::LayerRecord;
use crate::deep::{
    AvailableMission, DeepState, DeepUiState, DeepView, Infrastructure, MercArchetype, MercQuality,
    MercStatus, Mission, MissionStatus, MissionType,
};
use crate::fixtures;
use crate::haven::{Haven, HavenRoomId};
use crate::history::types::TimelineInfo;
use rand::SeedableRng;
use ratatui::{backend::TestBackend, buffer::Buffer, layout::Rect, Frame, Terminal};

const FROZEN_MILLIS: u64 = 1_750_000_000_123;
const HEIGHTS: [u16; 6] = [16, 18, 21, 24, 31, 45];

fn draw(width: u16, height: u16, draw: impl FnOnce(&mut Frame, Rect, &LayoutContext)) -> Buffer {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| {
            let ctx = LayoutContext::from_frame(f);
            draw(f, f.area(), &ctx);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

/// The text of each row. Every cell gives one symbol.
fn rows(screen: &Buffer) -> Vec<String> {
    let Rect { width, height, .. } = screen.area;
    (0..height)
        .map(|y| (0..width).map(|x| screen[(x, y)].symbol()).collect())
        .collect()
}

/// Asserts that one row has all of `parts`.
fn assert_row(screen: &Buffer, parts: &[&str], what: &str) {
    let rows = rows(screen);
    assert!(
        rows.iter().any(|row| parts.iter().all(|p| row.contains(p))),
        "{what}: no row with {parts:?} in {}x{}\n{}",
        screen.area.width,
        screen.area.height,
        rows.join("\n"),
    );
}

/// Asserts that the frame in column `x` is whole from row `top` up to `bottom`.
fn assert_frame(screen: &Buffer, x: u16, top: u16, bottom: u16) {
    for y in top..bottom {
        assert_eq!(
            screen[(x, y)].symbol(),
            "\u{2502}",
            "the frame in column {x} is broken in row {y} at {}x{}\n{}",
            screen.area.width,
            screen.area.height,
            rows(screen).join("\n"),
        );
    }
}

#[test]
fn achievement_unlocks_keep_both_keys_and_the_total_visible() {
    use crate::achievements::milestones::SLAYER_MILESTONES;

    let ids: Vec<_> = SLAYER_MILESTONES.iter().map(|&(_, id)| id).collect();
    for (width, height, count, points, hidden) in [
        (40, 16, 1, 5, 0),
        (40, 16, 2, 10, 0),
        (40, 16, 6, 80, 0),
        (40, 16, 7, 130, 2),
        (80, 30, 1, 5, 0),
        (80, 30, 12, 880, 0),
        (80, 30, 13, 1380, 1),
        (80, 30, 15, 2380, 3),
    ] {
        let screen = draw(width, height, |f, area, ctx| {
            super::achievement_browser_scene::render_achievement_unlocked_modal(
                f,
                area,
                &ids[..count],
                ctx,
            );
        });
        assert_row(
            &screen,
            &["[Enter]", "Continue", "[A]", "Achievements"],
            "keys",
        );
        assert_row(&screen, &[&format!("+{points} pts")], "total points");
        let names = rows(&screen)
            .iter()
            .filter(|line| line.contains("Slayer "))
            .count();
        assert_eq!(names, count - hidden);
        if hidden > 0 {
            assert_row(
                &screen,
                &[&format!("...and {hidden} more")],
                "remaining names",
            );
        } else {
            assert!(!rows(&screen).iter().any(|line| line.contains("...and")));
        }
    }
}

#[test]
fn offline_welcome_distinguishes_time_away_from_capped_xp() {
    use crate::core::constants::MAX_OFFLINE_SECONDS;
    use crate::core::offline::OfflineReport;

    for (elapsed_seconds, away, capped) in [
        (MAX_OFFLINE_SECONDS - 1, "167h 59m", false),
        (MAX_OFFLINE_SECONDS, "168h 0m", false),
        (MAX_OFFLINE_SECONDS + 1, "168h 0m", true),
        (10 * 86_400, "240h 0m", true),
    ] {
        let report = OfflineReport {
            elapsed_seconds,
            xp_gained: 1234,
            haven_bonus_percent: 20.0,
            level_before: 1,
            level_after: 3,
            power_core_pr: 2,
            ..Default::default()
        };
        let screen = draw(40, 16, |f, area, ctx| {
            super::game_common::render_offline_welcome(f, area, &report, ctx);
        });
        assert_row(&screen, &["Away for:", away], "elapsed time");
        assert_eq!(
            rows(&screen)
                .join("\n")
                .contains("Offline XP capped at 7 days"),
            capped
        );
        assert_row(&screen, &["XP Gained:", "1234"], "XP");
        assert_row(&screen, &["Offline XP bonus: +20%"], "bonus");
        assert_row(&screen, &["Levels:", "+2 (1 → 3)"], "levels");
        assert_row(&screen, &["Power Cores:", "+2 PR"], "core ranks");
        assert_row(&screen, &["Press any key to continue"], "dismissal");
    }
}

fn haven_screen(width: u16, height: u16, haven: &Haven, selected: usize) -> Buffer {
    draw(width, height, |f, area, ctx| {
        let achievements = Achievements::default();
        haven_scene::render_haven_tree(f, area, haven, selected, None, 5, &achievements, ctx);
    })
}

#[test]
fn haven_counts_built_rooms_even_when_their_bonuses_are_not_highlighted() {
    let mut haven = Haven::new();
    haven.discovered = true;
    haven.build_room(HavenRoomId::Hearthstone);
    haven.build_room(HavenRoomId::Bedroom);
    let bedroom = HavenRoomId::ALL
        .iter()
        .position(|&room| room == HavenRoomId::Bedroom)
        .unwrap();
    for (width, height) in [(40, 16), (160, 45)] {
        for selected in [0, bedroom] {
            let screen = haven_screen(width, height, &haven, selected);
            assert_row(&screen, &["2/14 rooms built"], "Haven");
            assert_row(&screen, &["Bonus highlights", "+25% Offline XP"], "Haven");
        }
    }
    let screen = haven_screen(80, 30, &haven, bedroom);
    assert_row(&screen, &["T1:", "-15% Regen Delay"], "Bedroom");
}

#[test]
fn haven_highlights_show_only_whole_bonuses() {
    let mut haven = Haven::new();
    haven.discovered = true;
    let empty = haven_screen(40, 16, &haven, 0);
    assert_row(&empty, &["0/14 rooms built"], "Haven");
    assert_row(&empty, &["Bonus highlights: None yet"], "Haven");

    haven.build_room(HavenRoomId::Hearthstone);
    haven.build_room(HavenRoomId::Armory);
    let narrow = haven_screen(40, 16, &haven, 0);
    let highlights = &rows(&narrow)[2];
    assert!(highlights.contains("+5% DMG"));
    assert!(!highlights.contains("+25"), "{highlights}");
    let wide = haven_screen(80, 30, &haven, 0);
    assert_row(&wide, &["+5% DMG", "+25% Offline XP"], "Haven");
}

#[test]
fn haven_shows_the_selected_room() {
    let haven = fixtures::haven_built();
    for height in HEIGHTS {
        for (i, room) in HavenRoomId::ALL.iter().enumerate() {
            let screen = haven_screen(80, height, &haven, i);
            assert_row(&screen, &["\u{25b6} ", room.name()], "Haven");
        }
    }
}

#[test]
fn haven_text_stays_inside_its_panels() {
    let mut everything = Haven::new();
    everything.discovered = true;
    for room in HavenRoomId::ALL {
        everything.rooms.insert(room, room.max_tier());
    }
    for haven in [Haven::new(), fixtures::haven_built(), everything] {
        for width in 40..=130 {
            for height in [16, 30] {
                for selected in [0, 5, 13] {
                    let screen = haven_screen(width, height, &haven, selected);
                    let list_width = haven_scene::tree_panel_width(width as usize - 2) as u16;
                    let (top, bottom) = (4, height - 3);
                    for column in [1, list_width, list_width + 1, width - 2] {
                        assert_frame(&screen, column, top, bottom);
                    }
                }
            }
        }
    }
}

/// What the Fishing Dock gives is the longest bonus text.
#[test]
fn haven_shows_every_bonus_in_full_at_80_columns() {
    for (i, room) in HavenRoomId::ALL.iter().enumerate() {
        let screen = haven_screen(80, 30, &fixtures::haven_built(), i);
        for tier in 1..=room.max_tier() {
            assert_row(&screen, &[&room.format_bonus(tier)], "Haven");
        }
        let screen = draw(80, 24, |f, area, ctx| {
            haven_scene::render_build_confirmation(f, area, *room, &Haven::new(), 5, ctx);
        });
        assert_row(&screen, &[&room.format_bonus(1)], "build question");
    }
}

/// Room names stay whole down to 50 columns.
#[test]
fn haven_gives_up_the_indent_before_the_names() {
    let haven = Haven::new();
    for width in 50..=80 {
        let screen = haven_screen(width, 24, &haven, 0);
        for room in HavenRoomId::ALL {
            assert_row(&screen, &[room.name()], "Haven");
        }
    }
}

#[test]
fn challenge_menu_shows_the_selected_challenge() {
    let types = [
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
        ChallengeType::RunicLights,
        ChallengeType::VaultWarden,
    ];
    let mut menu = ChallengeMenu::new();
    menu.challenges = types.iter().map(create_challenge).collect();
    let terms = RewardTerms::for_hero(&GameState::new("Hero".to_string(), 0), 30);
    for height in [5, 8, 12, 16, 17, 24] {
        for (i, challenge) in menu.challenges.clone().iter().enumerate() {
            menu.selected_index = i;
            let screen = draw(40, height, |f, area, ctx| {
                challenge_menu_scene::render_challenge_menu(f, area, &menu, ctx, terms);
            });
            assert_row(&screen, &["> ", &challenge.title], "challenges");
        }
    }
}

#[test]
fn time_vault_shows_the_selected_timeline() {
    let branches: Vec<_> = (0..30)
        .map(|i| TimelineInfo {
            name: format!("timeline-{i:02}"),
            is_active: i == 0,
            head_commit: None,
        })
        .collect();
    let mut vault = TimeVaultState::new(branches, Vec::new());
    for height in HEIGHTS {
        for i in 0..30 {
            vault.selected_branch = i;
            let screen = draw(80, height, |f, area, ctx| {
                time_vault_scene::draw_time_vault(f, area, &vault, ctx);
            });
            // The title of the snapshots names the timeline too.
            let marker = if i == 0 { "\u{25cf}" } else { "\u{25cb}" };
            let name = format!(" timeline-{i:02}");
            assert_row(&screen, &[marker, &name], "timelines");
        }
    }
}

/// A Deep with 15 mercenaries, 18 offers on 5 Layers, and 4 running missions.
fn full_deep() -> DeepState {
    let now = UtcTime::from_millis(FROZEN_MILLIS as i64).unwrap();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    let mut deep = DeepState::new();
    deep.persistent.discovered = true;
    deep.persistent.deepest_layer_reached = 29;
    deep.persistent.layers = (1..=30)
        .map(|index| LayerRecord {
            infrastructure: Infrastructure::ALL.to_vec(),
            cleared: index < 30,
            ..LayerRecord::new(index)
        })
        .collect();
    for id in 1..=15 {
        let (archetype, quality) = (MercArchetype::Medic, MercQuality::Common);
        let mut merc = crate::deep::generate_mercenary(id, archetype, quality, &mut rng);
        merc.name = format!("Merc-{id:02}");
        deep.session.roster.insert(id, merc);
    }
    deep.session.available_missions = (0..18)
        .map(|i| AvailableMission {
            mission_type: MissionType::Expedition,
            layer: 1 + i / 4,
            duration_secs: 7200,
            min_squad_power: 20,
            required_archetype: None,
            recommended_archetype: None,
            marks_cost: 100 + i,
            description: "Into the dark.".to_string(),
        })
        .collect();
    deep.session.active_missions = (1..=4)
        .map(|id| Mission {
            id,
            mission_type: MissionType::Expedition,
            layer: 7,
            squad: Vec::new(),
            started_at: now - SignedDuration::from_hours(1),
            ends_at: now + SignedDuration::from_hours(id as i64),
            events: Vec::new(),
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        })
        .collect();
    deep
}

fn deep_screen(width: u16, height: u16, deep: &DeepState, ui: &DeepUiState) -> Buffer {
    draw(width, height, |f, area, ctx| {
        deep_scene::render_deep_overlay(f, area, deep, ui, None, ctx);
    })
}

/// A Deep screen with the cursor on entry `selected` of `view`.
fn deep_ui(view: DeepView, selected: usize) -> DeepUiState {
    let mut ui = DeepUiState::new();
    ui.open = true;
    ui.view = view;
    ui.selected_index = selected;
    ui
}

#[test]
fn deep_shows_the_selected_mission_offer_and_its_layer() {
    let deep = full_deep();
    for (width, height) in [40, 60, 80, 160]
        .into_iter()
        .flat_map(|w| HEIGHTS.map(|h| (w, h)))
    {
        for (i, offer) in deep.session.available_missions.iter().enumerate() {
            let screen = deep_screen(width, height, &deep, &deep_ui(DeepView::NewMission, i));
            let cost = format!("{} ", offer.marks_cost);
            assert_row(&screen, &[">", &cost], "offers");
            let rows = rows(&screen);
            let selected = |r: &String| r.contains('>') && r.contains(&cost);
            let row = rows.iter().position(selected).unwrap();
            let header = rows[..row].iter().rev().find(|r| r.contains("-- Layer"));
            let layer = format!("-- Layer {} ", offer.layer);
            assert!(
                header.is_some_and(|h| h.contains(&layer)),
                "the offer is not below its Layer at {width}x{height}\n{}",
                rows.join("\n")
            );
        }
    }
}

/// Every offer has its name, its time, and its price, with a gap between the
/// columns, also a mission with the longest time and the highest price.
#[test]
fn deep_offers_show_time_and_price_at_every_width() {
    let mut deep = full_deep();
    let offers = &mut deep.session.available_missions;
    offers.truncate(3);
    offers[1].mission_type = MissionType::Breakthrough;
    offers[1].layer = 8;
    offers[1].marks_cost = 1050;
    offers[2].mission_type = MissionType::Recon;
    offers[2].marks_cost = 0;
    let expected = [
        ("Ex", "2h 15m", "100"),
        ("Br", "12h 54m", "1050"),
        ("Recon", "45m", "Free"),
    ];
    for width in 40..=170 {
        let screen = deep_screen(width, 24, &deep, &deep_ui(DeepView::NewMission, 0));
        for (name, time, cost) in expected {
            assert_row(&screen, &[name, time, cost], "offers");
        }
        // Sparks of the scenery may drift through the gaps, but no text.
        let list = rows(&screen);
        for row in list.iter().filter(|r| r.contains("12h 54m")) {
            let (name, rest) = row.split_once("12h 54m").unwrap();
            assert!(!name.ends_with(char::is_alphanumeric), "{width}: {row}");
            let (risk, _) = rest.split_once("1050").unwrap();
            assert!(!risk.ends_with(char::is_alphanumeric), "{width}: {row}");
            let words: String = risk.chars().filter(|c| c.is_alphabetic()).collect();
            assert!(
                ["", "High", "Medium"].contains(&words.as_str()),
                "{width}: {row}"
            );
        }
    }
}

#[test]
fn deep_shows_the_selected_running_mission() {
    let deep = full_deep();
    for (width, height) in [40, 80, 160]
        .into_iter()
        .flat_map(|w| HEIGHTS.map(|h| (w, h)))
    {
        for i in 0..4 {
            let screen = deep_screen(width, height, &deep, &deep_ui(DeepView::Active, i));
            assert_row(&screen, &[&format!("EXP-L07-{:03}", i + 1)], "running");
            assert_row(&screen, &[&format!("~{}h", i + 1)], "running");
        }
    }
}

#[test]
fn deep_shows_the_selected_mercenary() {
    let mut deep = full_deep();
    // The cursor skips the lost ones.
    deep.session.roster.get_mut(&3).unwrap().status = MercStatus::Lost;
    let names: Vec<_> = (1..=15).filter(|id| *id != 3).collect();
    for (width, height) in [40, 80, 160]
        .into_iter()
        .flat_map(|w| HEIGHTS.map(|h| (w, h)))
    {
        for visits in [1, 5] {
            for (i, id) in names.iter().enumerate() {
                let mut ui = deep_ui(DeepView::Roster, i);
                ui.hub_visit_count = visits;
                let screen = deep_screen(width, height, &deep, &ui);
                assert_row(&screen, &[">", &format!("Merc-{id:02}")], "roster");
            }
        }
    }
}

#[test]
fn deep_shows_the_selected_mercenary_for_a_squad() {
    let mut deep = full_deep();
    for id in [2, 5, 9] {
        deep.session.roster.get_mut(&id).unwrap().status = MercStatus::OnMission(1);
    }
    let names: Vec<_> = (1..=15).filter(|id| ![2, 5, 9].contains(id)).collect();
    for (width, height) in [40, 60, 80, 160]
        .into_iter()
        .flat_map(|w| HEIGHTS.map(|h| (w, h)))
    {
        for (i, id) in names.iter().enumerate() {
            let mut ui = deep_ui(DeepView::NewMission, i);
            ui.staging_mission_index = Some(0);
            let screen = deep_screen(width, height, &deep, &ui);
            assert_row(&screen, &["\u{25b6} [", &format!("Merc-{id:02}")], "squad");
        }
    }
}

#[test]
fn deep_layer_marks_stay_inside_the_list() {
    let deep = full_deep();
    for width in 40..=130 {
        for (height, selected) in [(24, 0), (24, 15), (45, 0), (45, 29)] {
            let ui = deep_ui(DeepView::Infrastructure, selected);
            let screen = deep_screen(width, height, &deep, &ui);
            let icons: Vec<_> = Infrastructure::ALL
                .iter()
                .map(|i| i.icon().to_string())
                .collect();
            assert_row(&screen, &[&icons.join(" ")], "Layers");
            if width >= 62 {
                let list_width = (width - 2) * 42 / 100;
                assert_frame(&screen, 1 + list_width, 7, height - 2);
            }
        }
    }
}

#[test]
fn deep_shows_the_selected_layer() {
    let deep = full_deep();
    for (width, height) in [40, 60, 80, 160]
        .iter()
        .flat_map(|w| HEIGHTS.map(|h| (*w, h)))
    {
        for selected in 0..30 {
            let ui = deep_ui(DeepView::Infrastructure, selected);
            let screen = deep_screen(width, height, &deep, &ui);
            let label = format!("L{:02}  The ", selected + 1);
            assert_row(&screen, &[&label], "Layers");
            // The label at the end of the depth gauge covers no row of the list.
            for row in rows(&screen).iter().filter(|r| r.contains("to Void")) {
                assert!(!row.contains("darkness"), "{row}");
                assert!(!row.contains("DEPTH"), "{row}");
                assert!(!row.contains("The "), "{row}");
            }
        }
    }
}

#[test]
fn deep_lists_stay_beside_their_details() {
    let mut deep = full_deep();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    for (id, merc) in deep.session.roster.iter_mut() {
        merc.name = format!("Gareth the Immovable {id}");
    }
    deep.session.roster.get_mut(&2).unwrap().status = MercStatus::OnMission(1);
    let rank = crate::deep::GuildRank(5);
    deep.session.recruit_pool = crate::deep::generate_recruit_pool(rank, || 99, &mut rng);

    for width in 62..=130 {
        let inner = width - 2;
        let offers = deep_ui(DeepView::NewMission, 3);
        let mut squad = deep_ui(DeepView::NewMission, 3);
        squad.staging_mission_index = Some(0);
        let recruits = deep_ui(DeepView::Recruit, 0);
        for (ui, list_width, bottom) in [
            (offers, (inner * 52 / 100).min(inner - 28), 40),
            (squad, (inner * 52 / 100).min(inner - 28), 40),
            (recruits, inner * 50 / 100, 40),
        ] {
            let screen = deep_screen(width, 45, &deep, &ui);
            assert_frame(&screen, 1 + list_width, 8, bottom);
        }
    }
}

#[test]
fn deep_recruits_keep_their_names_apart_from_their_classes() {
    let mut deep = full_deep();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    let rank = crate::deep::GuildRank(5);
    deep.session.recruit_pool = crate::deep::generate_recruit_pool(rank, || 99, &mut rng);
    for merc in &mut deep.session.recruit_pool.candidates {
        merc.name = "Aldric Nightcrawler".to_string();
    }
    for width in [60, 80, 160] {
        let screen = deep_screen(width, 24, &deep, &deep_ui(DeepView::Recruit, 0));
        let class = deep.session.recruit_pool.candidates[0]
            .archetype
            .display_name();
        assert_row(&screen, &[&format!("Aldric Nightcr {class} ")], "recruits");
    }
}

/// The order of the mercenaries is the one in which they were hired.
#[test]
fn deep_lists_mercenaries_in_the_same_order_every_time() {
    let screen = |deep: &DeepState| {
        let ui = deep_ui(DeepView::Roster, 0);
        rows(&deep_screen(80, 45, deep, &ui)).join("\n")
    };
    let deep = full_deep();
    let first = screen(&deep);
    let places: Vec<_> = (1..=15)
        .map(|id| first.find(&format!("Merc-{id:02}")))
        .collect();
    assert!(places.iter().all(Option::is_some) && places.is_sorted());

    let saved = serde_json::to_string(&deep).unwrap();
    let loaded: DeepState = serde_json::from_str(&saved).unwrap();
    assert_eq!(first, screen(&loaded));
}

#[test]
fn deep_forecast_names_full_success_and_never_requires_power() {
    let mut deep = full_deep();
    let offer = &mut deep.session.available_missions[0];
    offer.mission_type = MissionType::Breakthrough;
    offer.layer = 8;
    let power = crate::deep::layers::mission_power_threshold(8, MissionType::Breakthrough);
    let mut ui = deep_ui(DeepView::NewMission, 0);
    let screen =
        |deep: &DeepState, ui: &DeepUiState| rows(&deep_screen(160, 45, deep, ui)).join("\n");
    let detail = screen(&deep, &ui);
    assert!(detail.contains("Recommended Power"), "{detail}");
    assert!(detail.contains("Full success"), "{detail}");
    ui.staging_mission_index = Some(0);
    ui.staged_squad.push(1);
    for (strength, odds) in [
        (1, "No success"),
        (power, "85% success"),
        (power * 2, "95% success"),
    ] {
        deep.session.roster.get_mut(&1).unwrap().power = strength;
        let detail = screen(&deep, &ui);
        assert!(detail.contains(odds), "{detail}");
        assert!(detail.contains("Full success"), "{detail}");
    }
}

#[test]
fn deep_results_keep_the_collection_key_below_the_rewards() {
    use crate::deep::{MissionOutcome, MissionResult};

    let mut deep = full_deep();
    let ui = deep_ui(DeepView::Active, 0);
    let mut mission = deep.session.active_missions.pop().unwrap();
    mission.status = MissionStatus::Completed;
    mission.mission_type = MissionType::Construction(Infrastructure::Watchtower);
    mission.result = Some(MissionResult {
        outcome: MissionOutcome::Success,
        marks_earned: 0,
        xp_earned: 0,
        item_ilvl: None,
        injured_mercs: vec![],
        lost_mercs: vec![],
        merc_level_ups: vec![],
        danger_bonus_xp: false,
    });
    for count in [1, 5] {
        mission.squad = (1..=count).collect();
        deep.session.pending_results = vec![mission.clone()];
        for (width, height) in [(80, 24), (80, 30), (40, 16), (160, 45)] {
            let screen = deep_screen(width, height, &deep, &ui);
            for text in [
                "Built Watchtower",
                "familiarity:",
                &format!("Merc-{count:02}"),
                "[Enter] Collect and Close",
            ] {
                assert_row(&screen, &[text], "mission results");
            }
        }
    }
}

#[test]
fn deep_failures_show_injuries_and_levels_without_success_text() {
    use crate::deep::{MissionOutcome, MissionResult};

    let mut deep = full_deep();
    let ui = deep_ui(DeepView::Active, 0);
    let merc = deep.session.roster.get_mut(&1).unwrap();
    merc.name = "Calder the Unyielding".into();
    merc.level = 20;
    let mut mission = deep.session.active_missions.pop().unwrap();
    mission.status = MissionStatus::Completed;
    mission.squad = vec![1];
    mission.result = Some(MissionResult {
        outcome: MissionOutcome::Failure,
        marks_earned: 0,
        xp_earned: 0,
        item_ilvl: None,
        injured_mercs: vec![1],
        lost_mercs: vec![],
        merc_level_ups: vec![(1, 1)],
        danger_bonus_xp: false,
    });
    for (layer, kind, claim) in [
        (20, MissionType::Breakthrough, "Layer cleared"),
        (30, MissionType::GatewayExpedition, "Gateway opens"),
    ] {
        mission.layer = layer;
        mission.mission_type = kind;
        deep.session.pending_results = vec![mission.clone()];
        for (width, height) in [(40, 16), (80, 24), (160, 45)] {
            let screen = deep_screen(width, height, &deep, &ui);
            assert_row(&screen, &["FAILURE"], "mission outcome");
            assert_row(
                &screen,
                &["Calder the Unyielding", "L20", "injured"],
                "injured mercenary",
            );
            assert!(!rows(&screen).join("\n").contains(claim));
        }
    }
}
