//! Full-frame TUI snapshot tests.
//!
//! Renders `draw_ui_with_update()` into a ratatui `TestBackend` for every
//! size tier and a spread of fixture scenarios, then snapshots the buffer's
//! debug view (characters + style runs, so color regressions fail too) with
//! `insta`. The UI clock is frozen and item generation is seeded, so frames
//! are byte-identical across runs.
//!
//! When a test fails after an intentional UI change, review the diff and
//! re-bless with `INSTA_UPDATE=always cargo test -- snapshot` (or
//! `cargo insta review`), then eyeball the new frame with the `drive-game`
//! skill if the change is visual.

use super::{clock, draw_ui_with_update};
use crate::achievements::{AchievementId, Achievements};
use crate::core::clock::UtcTime;
use crate::core::constants::MAX_FISHING_RANK;
use crate::core::GameState;
use crate::deep::DeepState;
use crate::fixtures;
use crate::utils::build_info::BUILD_COMMIT;
use crate::utils::updater::UpdateInfo;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use ratatui::{backend::TestBackend, buffer::Buffer, Terminal};

/// 2025-06-15T15:06:40Z — arbitrary but fixed; every spinner frame, pulse
/// phase, and countdown in a snapshot derives from this instant.
const FROZEN_MILLIS: u64 = 1_750_000_000_123;
/// Character creation time, comfortably before `FROZEN_MILLIS`.
const CREATED_AT: i64 = 1_749_000_000;
/// Fixed seed for generated gear (tiers, affixes, names).
const GEAR_SEED: u64 = 42;

fn gear_rng() -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(GEAR_SEED)
}

/// The frozen instant as a `UtcTime`, for deriving fixture
/// timestamps (mission ETAs, core fill times) that must be time-relative.
fn frozen_utc() -> UtcTime {
    UtcTime::from_millis(FROZEN_MILLIS as i64).unwrap()
}

/// Everything `draw_ui_with_update()` reads besides the character state.
/// `Scene::new()` gives the bare setup (nothing discovered); tests flip
/// fields to exercise discovered-system rendering.
struct Scene<'a> {
    state: &'a GameState,
    deep: DeepState,
    achievements: Achievements,
    enhancement_levels: [u8; 7],
    haven_discovered: bool,
    max_fishing_rank: u32,
    soulforge_discovered: bool,
    loom_discovered: bool,
    update: Option<UpdateInfo>,
}

impl<'a> Scene<'a> {
    fn new(state: &'a GameState) -> Self {
        Self {
            state,
            deep: DeepState::new(),
            achievements: Achievements::default(),
            enhancement_levels: [0; 7],
            haven_discovered: false,
            max_fishing_rank: MAX_FISHING_RANK,
            soulforge_discovered: false,
            loom_discovered: false,
            update: None,
        }
    }

    /// Everything the main view has a key hint for, and a waiting update.
    fn everything_discovered(state: &'a GameState) -> Self {
        Self {
            deep: fixtures::deep_state_active(frozen_utc()),
            haven_discovered: true,
            soulforge_discovered: true,
            loom_discovered: true,
            update: Some(waiting_update()),
            ..Self::new(state)
        }
    }
}

fn waiting_update() -> UpdateInfo {
    UpdateInfo {
        current_version: "2025-06-14".into(),
        current_commit: "aaaaaaa".into(),
        new_version: "2025-06-15".into(),
        new_commit: "bbbbbbb".into(),
        changelog: Vec::new(),
        changelog_times: Vec::new(),
        changelog_total: 0,
        current_and_previous: Vec::new(),
        current_and_previous_times: Vec::new(),
    }
}

/// Renders one frame of the main game UI at the given terminal size and
/// returns the buffer's debug view.
fn render_scene(scene: &Scene, width: u16, height: u16) -> String {
    format!("{:?}", render_buffer(scene, width, height))
}

/// The text of one rendered frame, one string per terminal row.
fn render_rows(scene: &Scene, width: u16, height: u16) -> Vec<String> {
    render_buffer(scene, width, height)
        .content()
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

fn render_buffer(scene: &Scene, width: u16, height: u16) -> Buffer {
    let _clock = clock::freeze_at_millis(FROZEN_MILLIS);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            draw_ui_with_update(
                frame,
                scene.state,
                scene.update.as_ref(),
                false, // update_check_completed
                false, // update_check_failed
                scene.haven_discovered,
                scene.max_fishing_rank,
                scene.soulforge_discovered,
                scene.state.stormglass_discovered,
                &scene.deep,
                scene.loom_discovered,
                &scene.achievements,
                &scene.enhancement_levels,
                &scene.deep,
            );
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn render_main(state: &GameState, width: u16, height: u16) -> String {
    render_scene(&Scene::new(state), width, height)
}

fn assert_frame_snapshot(name: &str, state: &GameState, width: u16, height: u16) {
    assert_scene_snapshot(name, &Scene::new(state), width, height);
}

fn assert_scene_snapshot(name: &str, scene: &Scene, width: u16, height: u16) {
    let frame = render_scene(scene, width, height);
    let mut settings = insta::Settings::clone_current();
    // Same snapshot files are asserted from both the lib and bin test
    // targets; a bare name keeps them shared and the directory readable.
    settings.set_prepend_module_to_snapshot(false);
    // The key hints show BUILD_COMMIT (7 hex chars, or "unknown" in clean
    // checkouts). Mask it so snapshots don't churn on every commit; both
    // forms are 7 chars, so alignment is unaffected.
    settings.add_filter(&format!(r"\b{BUILD_COMMIT}\b"), "0000000");
    settings.bind(|| insta::assert_snapshot!(name, frame));
}

// ── Scenario × size-tier matrix ────────────────────────────────────────────
// Sizes pick one representative per tier (responsive.rs):
// XL 160x45, L 80x30, M 60x24, S 40x16, TooSmall 30x10.

#[test]
fn snapshot_fresh_all_tiers() {
    let state = fixtures::fresh("Fresh", CREATED_AT);
    assert_frame_snapshot("fresh_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("fresh_l_80x30", &state, 80, 30);
    assert_frame_snapshot("fresh_m_60x24", &state, 60, 24);
    assert_frame_snapshot("fresh_s_40x16", &state, 40, 16);
    assert_frame_snapshot("fresh_too_small_30x10", &state, 30, 10);
}

#[test]
fn snapshot_midgame_all_tiers() {
    let state = fixtures::midgame("Midgame", CREATED_AT, &mut gear_rng());
    assert_frame_snapshot("midgame_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("midgame_l_80x30", &state, 80, 30);
    assert_frame_snapshot("midgame_m_60x24", &state, 60, 24);
    assert_frame_snapshot("midgame_s_40x16", &state, 40, 16);
}

#[test]
fn snapshot_endgame() {
    let state = fixtures::endgame("Endgame", CREATED_AT, &mut gear_rng());
    assert_frame_snapshot("endgame_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("endgame_l_80x30", &state, 80, 30);
}

#[test]
fn snapshot_boss_ready() {
    let state = fixtures::boss("Boss", CREATED_AT, &mut gear_rng());
    assert_frame_snapshot("boss_ready_xl_160x45", &state, 160, 45);
}

/// Mid-fight combat: enemy sprite and both HP bars partially filled —
/// the state the combat panel spends most of its life in.
#[test]
fn snapshot_combat_active() {
    let mut state = fixtures::midgame("Combat", CREATED_AT, &mut gear_rng());
    fixtures::engage_enemy(&mut state);
    assert_frame_snapshot("combat_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("combat_m_60x24", &state, 60, 24);
    assert_frame_snapshot("combat_s_40x16", &state, 40, 16);
}

#[test]
fn six_digit_hits_and_dps_fit_both_rows_at_eighty_columns() {
    let mut state = fixtures::fresh("Hero", CREATED_AT);
    state.cached_derived_stats.physical_damage = 925_926;
    state.cached_derived_stats.magic_damage = 0;
    state.cached_derived_stats.crit_chance_percent = 0;
    state.cached_derived_stats.defense = 0;
    state.combat_state.current_enemy =
        Some(crate::combat::Enemy::new("Rat".into(), 700, 1_234_568));
    state
        .combat_state
        .enemy_damage_floats
        .push(crate::combat::DamageFlash {
            text: "★617284★".into(),
            remaining: 0.5,
            color: ratatui::style::Color::Yellow,
            bold: true,
        });
    for (width, height) in [(80, 30), (95, 32), (120, 40), (160, 45)] {
        let rows = render_rows(&Scene::new(&state), width, height).join("\n");
        assert_eq!(
            rows.matches("DPS:617K").count(),
            2,
            "{width}×{height}\n{rows}"
        );
        assert!(rows.contains("★617K★"), "{width}×{height}\n{rows}");
    }
}

/// All account-level systems visible at once: discovered Deep with a
/// running expedition, two Power Cores (one ready, one filling), Haven /
/// Soulforge / Loom discovery indicators, and enhanced gear.
#[test]
fn snapshot_systems_discovered() {
    let state = fixtures::endgame("Systems", CREATED_AT, &mut gear_rng());
    let mut scene = Scene::new(&state);
    scene.deep = fixtures::deep_state_active(frozen_utc());
    fixtures::unlock_power_cores(&mut scene.achievements, 2, frozen_utc().as_secs());
    scene.enhancement_levels = [7, 5, 4, 3, 3, 2, 1];
    scene.haven_discovered = true;
    scene.soulforge_discovered = true;
    scene.loom_discovered = true;
    assert_scene_snapshot("systems_discovered_xl_160x45", &scene, 160, 45);
    assert_scene_snapshot("systems_discovered_l_80x30", &scene, 80, 30);
}

/// The best equipment and Storm Sigils, whose motes are the largest and leave
/// trails.
#[test]
fn snapshot_strongest_equipment_motes() {
    use crate::stormglass::sigils::SigilGrade;

    let mut state = fixtures::endgame("Motes", CREATED_AT, &mut gear_rng());
    fixtures::unlock_storm_sigils(&mut state);
    let sigils = &mut state.storm_sigils;
    let mut best = sigils.sigils[0].clone();
    best.as_mut().unwrap().grade = SigilGrade::SPlus;
    sigils.slots_unlocked = sigils.sigils.len() as _;
    sigils.sigils.fill(best);
    // Motes only show where there is no text.
    *sigils.sigils.last_mut().unwrap() = None;
    let mut scene = Scene::new(&state);
    scene.soulforge_discovered = true;
    scene.enhancement_levels = [10, 10, 10, 9, 9, 9, 9];
    assert_scene_snapshot("strongest_equipment_xl_160x45", &scene, 160, 45);
}

/// The key hints of the medium layout with more to show than fits.
#[test]
fn snapshot_key_hints_medium() {
    let state = fixtures::endgame("Hints", CREATED_AT, &mut gear_rng());
    let scene = Scene::everything_discovered(&state);
    assert_scene_snapshot("key_hints_m_60x24", &scene, 60, 24);
}

/// Minigame overlays: one freshly started instance of every challenge
/// replaces the combat panel. Games with random setup draw from a seeded
/// RNG, so boards are reproducible.
#[test]
fn snapshot_all_minigames() {
    let mut state = fixtures::midgame("Chess", CREATED_AT, &mut gear_rng());
    for (key, game) in fixtures::all_challenges(&mut ChaCha8Rng::seed_from_u64(GEAR_SEED)) {
        state.active_minigame = Some(game);
        assert_frame_snapshot(&format!("minigame_{key}_xl_160x45"), &state, 160, 45);
    }
}

/// An in-progress dungeon run with Storm Sigils etched and a god item
/// equipped — three Act 1 endgame systems with no other snapshot coverage.
#[test]
fn snapshot_dungeon_with_sigils_and_god_item() {
    let mut state = fixtures::endgame("Dungeon", CREATED_AT, &mut gear_rng());
    state.active_dungeon = Some(fixtures::dungeon_in_progress(11));
    fixtures::unlock_storm_sigils(&mut state);
    fixtures::equip_god_item(&mut state, crate::god_items::GodItemId::Megingjord);
    assert_frame_snapshot("dungeon_active_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("dungeon_active_l_80x30", &state, 80, 30);
}

/// A boss that is due waits outside the dungeon, so its countdown must not
/// show next to the dungeon's own enemies.
#[test]
fn dungeon_fight_hides_the_countdown_of_a_waiting_boss() {
    let mut state = fixtures::endgame("Dungeon", CREATED_AT, &mut gear_rng());
    state.zone_progression.fighting_boss = true;
    state.combat_state.current_enemy = Some(crate::combat::Enemy::new("Rat".into(), 50, 5));
    assert!(render_main(&state, 160, 45).contains("Enrage:"));

    state.active_dungeon = Some(fixtures::dungeon_in_progress(11));
    let frame = render_main(&state, 160, 45);
    assert!(frame.contains("Rat"));
    assert!(!frame.contains("Enrage:"));
}

/// The dungeon of the small and medium layouts: the map, and below it the
/// health of both sides.
#[test]
fn snapshot_dungeon_fight_in_small_layouts() {
    let mut state = fixtures::midgame("Dungeon", CREATED_AT, &mut gear_rng());
    state.active_dungeon = Some(fixtures::dungeon_in_progress(8));
    fixtures::engage_enemy(&mut state);
    assert_frame_snapshot("dungeon_active_m_60x24", &state, 60, 24);
    assert_frame_snapshot("dungeon_active_s_40x16", &state, 40, 16);
}

/// Every layout has the name and the health of both sides in numbers, in a
/// fight and in a dungeon.
#[test]
fn health_is_in_sight_in_every_layout() {
    let mut state = fixtures::midgame("Health", CREATED_AT, &mut gear_rng());
    state.combat_state.player_max_hp = 500;
    state.combat_state.player_current_hp = 321;
    let mut enemy = crate::combat::Enemy::new("Rat".into(), 700, 5);
    enemy.current_hp = 456;
    state.combat_state.current_enemy = Some(enemy);
    for in_dungeon in [false, true] {
        state.active_dungeon = in_dungeon.then(|| fixtures::dungeon_in_progress(8));
        for (width, height) in [(40, 16), (60, 20), (60, 24), (79, 29), (80, 30), (120, 40)] {
            let frame = render_rows(&Scene::new(&state), width, height).join("\n");
            for text in ["321/500", "Rat", "456/700", "You:", "Foe:"] {
                assert!(
                    frame.contains(text),
                    "{text} at {width}x{height}, dungeon {in_dungeon}"
                );
            }
        }
    }
}

/// At the bottom of the main view, a key hint is whole or missing, and a
/// waiting update is in sight in every window.
#[test]
fn key_hints_are_whole_and_a_waiting_update_is_in_sight() {
    let mut state = fixtures::endgame("Hints", CREATED_AT, &mut gear_rng());
    state.character_level = 400; // enough for the next prestige
    state.vessel_signal_discovered = true;
    let mut scene = Scene::everything_discovered(&state);
    scene.achievements.pending_notifications = vec![AchievementId::SlayerI; 12];
    for height in [16, 24, 30, 31, 32, 33, 40] {
        for width in 40..=200 {
            let rows = render_rows(&scene, width, height);
            let hints = rows[rows.len() - 2..].join("\n");
            assert!(!hints.contains("[T]"), "{width}x{height}\n{hints}");
            assert!(hints.contains("Update"), "{width}x{height}\n{hints}");
            if width >= 80 && height >= 30 {
                for key in "PHSGDLVUAW!".chars() {
                    assert!(
                        hints.contains(&format!("[{key}]")),
                        "{key} {width}x{height}"
                    );
                }
            }
        }
    }
}

/// The two lines of hints must not cost a minigame its last row: Chess needs
/// 22 of the rows between the bars at the top and the bottom.
#[test]
fn medium_layout_keeps_its_rows_for_a_minigame() {
    let mut state = fixtures::midgame("Chess", CREATED_AT, &mut gear_rng());
    let games = fixtures::all_challenges(&mut ChaCha8Rng::seed_from_u64(GEAR_SEED));
    let (_, chess) = games.into_iter().find(|(key, _)| *key == "chess").unwrap();
    state.active_minigame = Some(chess);
    let frame = render_rows(&Scene::new(&state), 60, 27).join("\n");
    assert!(!frame.contains("Need"), "{frame}");
}

/// The whole board and what decides the winner, in every window that Go fits.
#[test]
fn go_shows_its_board_and_scoring_at_every_size() {
    let mut state = fixtures::midgame("Go", CREATED_AT, &mut gear_rng());
    let games = fixtures::all_challenges(&mut ChaCha8Rng::seed_from_u64(GEAR_SEED));
    let (_, go) = games.into_iter().find(|(key, _)| *key == "go").unwrap();
    state.active_minigame = Some(go);
    for (width, height) in [(160, 45), (100, 30), (80, 30), (80, 24), (60, 24), (40, 20)] {
        let screen = render_rows(&Scene::new(&state), width, height).join("\n");
        let head_start = ["Foe's head start: 6", "Foe starts with 6."];
        assert!(
            head_start.iter().any(|text| screen.contains(text)),
            "{width}x{height}\n{screen}"
        );
        for text in ["┌──┬──┬──┬──┬──┬──┬──┬──┐", "end the game"]
        {
            assert!(screen.contains(text), "{width}x{height}\n{screen}");
        }
    }
}

/// The player aims before starting, so the prompt must hide nothing on the
/// field: neither the cursor nor an orb.
#[test]
fn containment_breach_shows_the_whole_field_before_the_start() {
    use crate::challenges::ActiveMinigame;

    let state = fixtures::midgame("Breach", CREATED_AT, &mut gear_rng());
    let games = fixtures::all_challenges(&mut ChaCha8Rng::seed_from_u64(GEAR_SEED));
    let (_, breach) = games
        .into_iter()
        .find(|(_, game)| matches!(game, ActiveMinigame::Jezzball(_)))
        .unwrap();
    let field = |waiting: bool| {
        let mut breach = breach.clone();
        if let ActiveMinigame::Jezzball(game) = &mut breach {
            game.waiting_to_start = waiting;
        }
        let mut state = state.clone();
        state.active_minigame = Some(breach);
        let rows = render_rows(&Scene::new(&state), 160, 45);
        let prompt = rows
            .iter()
            .any(|row| row.contains("[ Press Space to Start ]"));
        assert_eq!(prompt, waiting, "{}", rows.join("\n"));
        // The rows between the borders of the field.
        rows.iter()
            .filter(|row| row.contains("│·"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(field(false).len(), 22);
    assert_eq!(field(true), field(false));
}

/// An in-progress fishing session — one fish already landed, mid-reel on
/// the next.
#[test]
fn snapshot_fishing_active() {
    let mut state = fixtures::endgame("Fishing", CREATED_AT, &mut gear_rng());
    fixtures::active_fishing_session(&mut state);
    assert_frame_snapshot("fishing_active_xl_160x45", &state, 160, 45);
    assert_frame_snapshot("fishing_active_l_80x30", &state, 80, 30);
}

#[test]
fn leviathan_hunt_shows_the_whole_lure_bonus_and_catch_chance() {
    let mut state = fixtures::fresh("Fishing", CREATED_AT);
    fixtures::active_fishing_session(&mut state);
    state.fishing.rank = 40;
    state.fishing.storm_lure_active = true;
    for (encounters, tracking, ramp, expected) in [
        (4, 0.06, 0.005, "+6.5%"),
        (9, 0.135, 0.10, "+23.5%"),
        (10, 0.15, 0.10, "50.0%"),
    ] {
        state.fishing.leviathan_encounters = encounters;
        state.fishing.lure_tracking_bonus = tracking;
        state.fishing.lure_miss_ramp = ramp;
        for (width, height) in [(80, 30), (40, 16), (60, 24), (160, 45)] {
            let rows = render_rows(&Scene::new(&state), width, height);
            let hunt = rows
                .iter()
                .position(|row| row.contains("Storm Leviathan Hunt"))
                .unwrap();
            let tracker = &rows[hunt + 1];
            assert_eq!(tracker.matches('●').count(), encounters as usize);
            assert_eq!(tracker.matches('○').count(), 10 - encounters as usize);
            assert!(tracker.contains(expected), "{width}x{height}: {tracker}");
            assert_eq!(
                rows.iter().any(|row| row.contains("Caught: 1/6")),
                width >= 80 && height >= 30
            );
        }
    }
}

#[test]
fn leviathan_trophy_fits_below_the_rank_of_a_second_hero() {
    let mut state = fixtures::fresh("Fishing", CREATED_AT);
    fixtures::active_fishing_session(&mut state);
    state.fishing.rank = 40;
    state.fishing.leviathan_encounters = 2;
    let mut scene = Scene::new(&state);
    scene
        .achievements
        .unlock(AchievementId::StormLeviathan, Some("Other".into()));
    for (width, height) in [(80, 30), (40, 16), (60, 24), (160, 45)] {
        let rows = render_rows(&scene, width, height);
        let rank = rows
            .iter()
            .position(|row| row.contains("The Unchained (40)"))
            .unwrap();
        let trophy = &rows[rank + 1];
        assert_eq!(trophy.matches('●').count(), 10);
        assert!(
            trophy.contains("Storm Leviathan ✓"),
            "{width}x{height}: {trophy}"
        );
    }
}

/// At the rank limit the bar says what raises it. Below it, it counts fish.
#[test]
fn the_fishing_bar_says_what_raises_the_rank_limit() {
    let mut state = fixtures::midgame("Fishing", CREATED_AT, &mut gear_rng());
    fixtures::active_fishing_session(&mut state);
    for (rank, max_fishing_rank, at_limit) in [(29, 30, false), (30, 30, true), (30, 40, false)] {
        state.fishing.rank = rank;
        let mut scene = Scene::new(&state);
        scene.max_fishing_rank = max_fishing_rank;
        for (width, height) in [(160, 45), (80, 30), (60, 24), (40, 16)] {
            let screen = render_rows(&scene, width, height).join("\n");
            assert_eq!(
                screen.contains("raises the limit to 40"),
                at_limit,
                "rank {rank} of {max_fishing_rank} at {width}x{height}\n{screen}"
            );
        }
    }
}

/// Ranks spent since the last prestige count for the locked zone that is named,
/// also when every zone up to the last open one was unlocked before.
#[test]
fn the_locked_zone_is_the_one_that_stops_the_hero_now() {
    let mut state = fixtures::midgame("Spender", CREATED_AT, &mut gear_rng());
    state.zone_progression.reset_for_prestige(60);
    state.zone_progression.current_zone_id = 12;
    state.prestige_rank = 25;
    for fracture_zone_cap in [14, 17] {
        state.cached_fracture_zone_cap = fracture_zone_cap;
        let screen = render_rows(&Scene::new(&state), 160, 45).join("\n");
        assert!(screen.contains("Z13 locked \u{2014} need P50"), "{screen}");
    }
}

/// After 10 seconds of play the XP rate and the time to the next level show, in
/// the hero panel and in the XP bar of the smaller layouts.
#[test]
fn xp_rate_is_shown_with_the_time_to_the_next_level() {
    let mut state = fixtures::fresh("Fresh", CREATED_AT);
    let shown = |state: &GameState| {
        [(160, 45), (60, 24)].map(|(width, height)| {
            let rows = render_rows(&Scene::new(state), width, height);
            let start = rows
                .iter()
                .find_map(|row| row.find("/hr").map(|at| (row, at)));
            start.map(|(row, at)| {
                let from = row[..at].rfind('|').unwrap();
                let end = row[at..].find(')').map_or(at + 3, |end| at + end + 1);
                row[from..end].to_string()
            })
        })
    };
    assert_eq!(shown(&state), [None, None]);

    state.xp_rate_samples = std::iter::repeat_n(1, 10).collect();
    let rate = Some("| 3600/hr (~1m)".to_string());
    assert_eq!(shown(&state), [rate.clone(), rate]);

    state.xp_rate_samples = std::iter::repeat_n(0, 10).collect();
    let rate = Some("| 0/hr".to_string());
    assert_eq!(shown(&state), [rate.clone(), rate]);
}

/// Two renders of the same state must be byte-identical. If this fails, a
/// nondeterministic input (wall clock, thread RNG, iteration order) leaked
/// into the render path — fix that before touching any snapshot.
#[test]
fn snapshot_rendering_is_deterministic() {
    let a = {
        let state = fixtures::midgame("Midgame", CREATED_AT, &mut gear_rng());
        render_main(&state, 160, 45)
    };
    let b = {
        let state = fixtures::midgame("Midgame", CREATED_AT, &mut gear_rng());
        render_main(&state, 160, 45)
    };
    assert_eq!(a, b);
}

#[test]
fn challenges_get_the_whole_board_at_eighty_columns() {
    let mut state = fixtures::midgame("Hero", CREATED_AT, &mut gear_rng());
    for (name, game) in fixtures::all_challenges(&mut gear_rng()) {
        state.active_minigame = Some(game);
        for height in [30, 40] {
            let screen = render_rows(&Scene::new(&state), 80, height).join("\n");
            assert!(!screen.contains("Terminal too small"), "{name}\n{screen}");
            match name {
                "rune" => assert!(screen.contains("[Esc] Quit"), "{name}\n{screen}"),
                "sudoku" | "jezzball" | "go" => {
                    assert!(screen.contains("[Esc] Forfeit"), "{name}\n{screen}")
                }
                _ => {}
            }
            assert!(!screen.contains("[P] Prestige"), "{name}\n{screen}");
        }
    }
}

#[test]
fn containment_keeps_all_rows_and_forfeit_confirmation_in_short_windows() {
    let mut state = fixtures::midgame("Hero", CREATED_AT, &mut gear_rng());
    let (_, mut game) = fixtures::all_challenges(&mut gear_rng())
        .into_iter()
        .find(|(name, _)| *name == "jezzball")
        .unwrap();
    let crate::challenges::ActiveMinigame::Jezzball(g) = &mut game else {
        unreachable!()
    };
    g.forfeit_pending = true;
    state.active_minigame = Some(game);
    for height in [20, 24, 30] {
        let rows = render_rows(&Scene::new(&state), 80, height);
        let screen = rows.join("\n");
        assert!(
            screen.contains("Forfeit game?") && screen.contains("Confirm"),
            "{screen}"
        );
        if height >= 24 {
            assert_eq!(
                rows.iter().filter(|row| row.contains("│·")).count(),
                22,
                "{screen}"
            );
        }
    }
}
