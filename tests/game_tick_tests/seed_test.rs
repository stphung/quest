//! Two runs from one state and one seed must be equal.

use quest::achievements::Achievements;
use quest::core::tick::game_tick_with_context;
use quest::core::tick_context::TickContext;
use quest::deep::DeepState;
use quest::dungeon::generation::generate_dungeon;
use quest::enhancement::EnhancementProgress;
use quest::haven::Haven;
use quest::loom::LoomState;
use quest::GameState;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// Everything that happens to `state` in `ticks` ticks, one line per event,
/// with every enemy and every dungeon it meets.
fn play(mut state: GameState, seed: u64, ticks: u32) -> Vec<String> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut tick_counter = 0;
    let mut haven = Haven::default();
    let mut enhancement = EnhancementProgress::new();
    let mut deep = DeepState::new();
    let mut achievements = Achievements::default();
    let mut loom = LoomState::new();
    let mut log = Vec::new();

    for tick in 0..ticks {
        let had_enemy = state.combat_state.current_enemy.is_some();
        let had_dungeon = state.active_dungeon.is_some();
        let mut ctx = TickContext {
            state: &mut state,
            tick_counter: &mut tick_counter,
            haven: &mut haven,
            enhancement: &mut enhancement,
            deep: &mut deep,
            achievements: &mut achievements,
            loom: &mut loom,
            debug_mode: false,
        };
        let result = game_tick_with_context(&mut ctx, &mut rng);
        log.extend(result.events.iter().map(|e| format!("{tick} {e:?}")));
        if !had_enemy {
            if let Some(enemy) = &state.combat_state.current_enemy {
                log.push(format!("{tick} {enemy:?}"));
            }
        }
        if !had_dungeon {
            if let Some(dungeon) = &state.active_dungeon {
                log.push(format!("{tick} {dungeon:?}"));
            }
        }
    }
    log.push(format!("{:?}", state.equipment));
    log
}

fn assert_same(first: &[String], second: &[String]) {
    for (a, b) in first.iter().zip(second) {
        assert_eq!(a, b);
    }
    assert_eq!(first.len(), second.len());
}

#[test]
fn two_hours_of_a_new_hero_are_the_same_with_one_seed() {
    let hero = GameState::new("Seed".to_string(), 0);
    let first = play(hero.clone(), 7, 72_000);
    assert_same(&first, &play(hero.clone(), 7, 72_000));
    assert_ne!(first, play(hero, 8, 72_000));
}

#[test]
fn a_dungeon_and_its_treasure_are_the_same_with_one_seed() {
    let layout = |seed| {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        generate_dungeon(100, 0, 3, &mut rng)
    };
    assert_eq!(format!("{:?}", layout(3)), format!("{:?}", layout(3)));
    assert_ne!(format!("{:?}", layout(3)), format!("{:?}", layout(4)));

    let mut hero = GameState::new("Seed".to_string(), 0);
    hero.attributes
        .set(quest::character::attributes::AttributeType::Strength, 60);
    hero.active_dungeon = Some(layout(3));
    let first = play(hero.clone(), 7, 20_000);
    assert!(
        first
            .iter()
            .any(|line| line.contains("DungeonTreasureFound")),
        "the run has to reach a treasure room"
    );
    assert_same(&first, &play(hero, 7, 20_000));
}
