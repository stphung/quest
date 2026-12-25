//! Item drops and dungeon runs, played through the real tick.

use quest::achievements::{AchievementId, Achievements};
use quest::character::DerivedStats;
use quest::core::constants::BOSS_ENRAGE_SECONDS;
use quest::core::tick::{game_tick_with_context, TickEvent, TickResult};
use quest::core::tick_context::TickContext;
use quest::deep::DeepState;
use quest::dungeon::{Dungeon, DungeonSize, Room, RoomState, RoomType};
use quest::dungeon::{DIR_DOWN, DIR_LEFT, DIR_RIGHT, DIR_UP};
use quest::fishing::{FishingPhase, FishingSession};
use quest::god_items::{asprika_definition, megingjord_definition, sleipnir_definition};
use quest::items::{generate_item_with_rng, EquipmentSlot, Rarity};
use quest::loom::LoomState;
use quest::{Enemy, EnhancementProgress, GameState, Haven};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn hero_in(zone_id: u32, subzone_id: u32) -> GameState {
    let mut state = GameState::new("Hero".to_string(), 0);
    state.zone_progression.unlock_zone(zone_id);
    state.zone_progression.current_zone_id = zone_id;
    state.zone_progression.current_subzone_id = subzone_id;
    state
}

fn tick(
    state: &mut GameState,
    achievements: &mut Achievements,
    rng: &mut ChaCha8Rng,
) -> TickResult {
    let mut ctx = TickContext {
        state,
        tick_counter: &mut 0,
        haven: &mut Haven::default(),
        enhancement: &mut EnhancementProgress::new(),
        deep: &mut DeepState::new(),
        achievements,
        loom: &mut LoomState::new(),
        debug_mode: false,
    };
    game_tick_with_context(&mut ctx, rng)
}

/// Puts a harmless enemy in front of the hero and lets the hero hit it once.
fn hit_enemy(
    state: &mut GameState,
    enemy_hp: u64,
    achievements: &mut Achievements,
    rng: &mut ChaCha8Rng,
) -> TickResult {
    state.combat_state.is_regenerating = false;
    state.combat_state.current_enemy = Some(Enemy::new("Target".to_string(), enemy_hp, 0));
    state.combat_state.player_attack_timer = 60.0;
    state.combat_state.enemy_attack_timer = 0.0;
    tick(state, achievements, rng)
}

/// `(from_boss, ilvl)` of every item an enemy dropped in this tick.
fn enemy_drops(result: &TickResult) -> Vec<(bool, u32)> {
    result
        .events
        .iter()
        .filter_map(|event| match event {
            TickEvent::ItemDropped {
                from_boss, ilvl, ..
            } => Some((*from_boss, *ilvl)),
            _ => None,
        })
        .collect()
}

fn add_room(dungeon: &mut Dungeon, x: usize, y: usize, room_type: RoomType, open: &[usize]) {
    let mut room = Room::new(room_type, (x, y));
    for &direction in open {
        room.connections[direction] = true;
    }
    dungeon.grid[y][x] = Some(room);
}

/// A dungeon with the hero in a room of the given type and an enemy to beat.
fn dungeon_with_fight(zone_id: u32, room_type: RoomType) -> Dungeon {
    let mut dungeon = Dungeon::new(DungeonSize::Small);
    add_room(&mut dungeon, 0, 0, room_type, &[]);
    dungeon.get_room_mut(0, 0).unwrap().state = RoomState::Current;
    dungeon.player_position = (0, 0);
    dungeon.current_room_cleared = false;
    dungeon.zone_id = zone_id;
    dungeon
}

/// Entrance - Treasure - Combat, with a second Combat room below the Treasure
/// room, so the hero has to walk back through it to see everything.
fn dungeon_with_treasure_on_the_way() -> Dungeon {
    let mut dungeon = Dungeon::new(DungeonSize::Small);
    add_room(&mut dungeon, 0, 0, RoomType::Entrance, &[DIR_RIGHT]);
    add_room(
        &mut dungeon,
        1,
        0,
        RoomType::Treasure,
        &[DIR_LEFT, DIR_RIGHT, DIR_DOWN],
    );
    add_room(&mut dungeon, 2, 0, RoomType::Combat, &[DIR_LEFT]);
    add_room(&mut dungeon, 1, 1, RoomType::Combat, &[DIR_UP]);
    dungeon.get_room_mut(0, 0).unwrap().state = RoomState::Current;
    dungeon.get_room_mut(1, 0).unwrap().state = RoomState::Revealed;
    dungeon.player_position = (0, 0);
    dungeon.current_room_cleared = true;
    dungeon
}

fn all_slots() -> [EquipmentSlot; 7] {
    [
        EquipmentSlot::Weapon,
        EquipmentSlot::Armor,
        EquipmentSlot::Helmet,
        EquipmentSlot::Gloves,
        EquipmentSlot::Boots,
        EquipmentSlot::Amulet,
        EquipmentSlot::Ring,
    ]
}

/// Checks that the hero's stats are those of the equipment worn right now.
fn assert_stats_match_equipment(state: &GameState) {
    let expected =
        DerivedStats::calculate_derived_stats(&state.attributes, &state.equipment, &[0; 7]);
    assert_eq!(
        format!("{:?}", state.cached_derived_stats),
        format!("{expected:?}")
    );
}

// ── The boss's item ─────────────────────────────────────────────────────────

#[test]
fn tenth_enemy_rolls_an_ordinary_drop_and_the_boss_gives_the_boss_item() {
    let mut kills_without_item = 0;

    for seed in 0..40 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut achievements = Achievements::default();
        let mut state = hero_in(3, 1);
        state.zone_progression.kills_in_subzone = 9;

        let tenth_kill = hit_enemy(&mut state, 1, &mut achievements, &mut rng);
        assert!(state.zone_progression.fighting_boss);
        let drops = enemy_drops(&tenth_kill);
        assert!(drops.iter().all(|(from_boss, _)| !from_boss), "{drops:?}");
        kills_without_item += u32::from(drops.is_empty());

        // The kill can also find a dungeon or a fishing spot.
        state.active_dungeon = None;
        state.active_fishing = None;

        let boss_kill = hit_enemy(&mut state, 1, &mut achievements, &mut rng);
        assert!(!state.zone_progression.fighting_boss);
        assert_eq!(enemy_drops(&boss_kill), [(true, 30)]);
    }

    assert!(kills_without_item > 0, "an ordinary drop is not guaranteed");
}

#[test]
fn boss_item_has_the_level_of_the_boss_zone_when_the_hero_moves_on() {
    for (zone_id, last_subzone, next_zone) in [(1, 3, 2), (10, 4, 11)] {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut achievements = Achievements::default();
        achievements.unlock(AchievementId::TheStormbreaker, None);
        let mut state = hero_in(zone_id, last_subzone);
        state.zone_progression.fighting_boss = true;

        let boss_kill = hit_enemy(&mut state, 1, &mut achievements, &mut rng);

        assert_eq!(state.zone_progression.current_zone_id, next_zone);
        assert_eq!(enemy_drops(&boss_kill), [(true, zone_id * 10)]);
    }
}

// ── A boss that waits outside a dungeon ─────────────────────────────────────

#[test]
fn combat_room_gives_ordinary_drops_while_a_boss_waits_outside() {
    let mut rooms_without_item = 0;

    for seed in 0..40 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut state = hero_in(3, 1);
        state.zone_progression.kills_in_subzone = 10;
        state.zone_progression.fighting_boss = true;
        state.active_dungeon = Some(dungeon_with_fight(3, RoomType::Combat));

        let kill = hit_enemy(&mut state, 1, &mut Achievements::default(), &mut rng);

        let drops = enemy_drops(&kill);
        assert!(drops.iter().all(|(from_boss, _)| !from_boss), "{drops:?}");
        rooms_without_item += u32::from(drops.is_empty());
        assert!(state.zone_progression.fighting_boss, "the boss still waits");
    }

    assert!(rooms_without_item > 0, "an ordinary drop is not guaranteed");
}

#[test]
fn long_dungeon_fight_ends_the_dungeon_while_a_boss_waits_outside() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut achievements = Achievements::default();
    let mut state = hero_in(3, 2);
    state.zone_progression.defeated_bosses.insert((2, 3));
    state.zone_progression.kills_in_subzone = 10;
    state.zone_progression.fighting_boss = true;
    state.active_dungeon = Some(dungeon_with_fight(3, RoomType::Boss));
    state.combat_state.current_enemy = Some(Enemy::new("Wall".to_string(), u64::MAX, 0));

    let mut events = Vec::new();
    for _ in 0..(BOSS_ENRAGE_SECONDS * 10.0) as u32 + 5 {
        // Only the time limit may end this fight.
        state.combat_state.player_current_hp = state.combat_state.player_max_hp;
        events.extend(tick(&mut state, &mut achievements, &mut rng).events);
        if state.active_dungeon.is_none() {
            break;
        }
        assert_eq!(state.combat_state.boss_fight_timer, 0.0);
    }

    assert!(state.active_dungeon.is_none(), "the dungeon must end");
    assert!(events
        .iter()
        .any(|event| matches!(event, TickEvent::DungeonFailed)));
    assert!(!events
        .iter()
        .any(|event| matches!(event, TickEvent::BossEnrage { .. })));
    assert_eq!(state.zone_progression.current_zone_id, 2);
}

#[test]
fn weapon_gate_does_not_reach_into_a_dungeon() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut achievements = Achievements::default();
    let mut state = hero_in(10, 4);
    state.zone_progression.kills_in_subzone = 10;
    state.zone_progression.fighting_boss = true;
    state.active_dungeon = Some(dungeon_with_fight(10, RoomType::Combat));

    let in_dungeon = hit_enemy(&mut state, 1_000, &mut achievements, &mut rng);
    assert!(in_dungeon
        .events
        .iter()
        .any(|event| matches!(event, TickEvent::PlayerAttack { .. })));

    state.active_dungeon = None;
    let outside = hit_enemy(&mut state, 1_000, &mut achievements, &mut rng);
    assert!(outside
        .events
        .iter()
        .any(|event| matches!(event, TickEvent::PlayerAttackBlocked { .. })));
}

// ── Treasure rooms ──────────────────────────────────────────────────────────

#[test]
fn treasure_room_pays_only_on_the_first_visit() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut achievements = Achievements::default();
    let mut state = hero_in(3, 1);
    state.prestige_rank = 15;
    state.active_dungeon = Some(dungeon_with_treasure_on_the_way());

    let (mut visits, mut items, mut caches) = (0, 0, 0);
    for _ in 0..200 {
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true; // no fights in this test
        }
        for event in tick(&mut state, &mut achievements, &mut rng).events {
            match event {
                TickEvent::DungeonRoomEntered {
                    room_type: RoomType::Treasure,
                    ..
                } => visits += 1,
                TickEvent::DungeonTreasureFound { .. } => items += 1,
                TickEvent::StormglassDungeonCache { .. } => caches += 1,
                _ => {}
            }
        }
    }

    assert_eq!(visits, 2, "the hero has to walk back through the room");
    assert_eq!((items, caches), (1, 1));
}

// ── Stats follow the equipment ──────────────────────────────────────────────

#[test]
fn treasure_room_item_counts_from_the_next_tick() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut achievements = Achievements::default();
    let mut state = hero_in(10, 1);
    state.active_dungeon = Some(dungeon_with_treasure_on_the_way());

    let found = (0..30).any(|_| {
        tick(&mut state, &mut achievements, &mut rng)
            .events
            .iter()
            .any(|event| {
                matches!(
                    event,
                    TickEvent::DungeonTreasureFound { equipped: true, .. }
                )
            })
    });
    assert!(found);

    tick(&mut state, &mut achievements, &mut rng);
    assert_stats_match_equipment(&state);
}

#[test]
fn god_item_bonuses_count_right_after_loading() {
    let mut state = hero_in(3, 1);
    for (slot, item) in [
        (EquipmentSlot::Armor, asprika_definition().to_item()),
        (EquipmentSlot::Boots, sleipnir_definition().to_item()),
        (EquipmentSlot::Ring, megingjord_definition().to_item()),
    ] {
        state.equipment.set(slot, Some(item));
    }

    // Every path that loads a hero does this before the first tick.
    state.recalculate_derived_stats(&[0; 7]);
    state.recalculate_prestige_bonuses();
    tick(
        &mut state,
        &mut Achievements::default(),
        &mut ChaCha8Rng::seed_from_u64(1),
    );

    let bonuses = state.cached_god_item_bonuses;
    assert_eq!(bonuses.damage_reduction_percent, 30.0);
    assert_eq!(bonuses.damage_percent, 150.0);
    assert_eq!(bonuses.attack_speed_percent, 100.0);
    assert_eq!(bonuses.regen_reduction_percent, 50.0);
    assert_eq!(bonuses.dungeon_speed_percent, 50.0);
    assert_eq!(bonuses.fishing_reduction_percent, 50.0);
}

// ── Fishing finds ───────────────────────────────────────────────────────────

/// Fishes until an item turns up, and returns the tick that brought it.
fn fish_until_item(state: &mut GameState, rng: &mut ChaCha8Rng) -> TickResult {
    let mut achievements = Achievements::default();
    for _ in 0..2_000 {
        state.active_fishing = Some(FishingSession {
            spot_name: "Test Lake".to_string(),
            total_fish: 8,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: FishingPhase::Reeling,
        });
        let result = tick(state, &mut achievements, rng);
        if result
            .events
            .iter()
            .any(|event| matches!(event, TickEvent::FishingItemFound { .. }))
        {
            return result;
        }
    }
    panic!("no item in 2,000 catches");
}

#[test]
fn fishing_find_is_worn_when_its_slot_is_empty() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut state = hero_in(10, 1);

    let result = fish_until_item(&mut state, &mut rng);

    let worn: Vec<_> = all_slots()
        .into_iter()
        .filter_map(|slot| state.equipment.get(slot).as_ref())
        .collect();
    assert_eq!(worn.len(), 1);
    assert_eq!(worn[0].ilvl, 100);
    let worn_name = worn[0].display_name.clone();
    assert!(result.events.iter().any(|event| matches!(
        event,
        TickEvent::FishingItemFound { item_name, equipped: true, .. } if *item_name == worn_name
    )));

    tick(&mut state, &mut Achievements::default(), &mut rng);
    assert_stats_match_equipment(&state);
}

#[test]
fn weaker_fishing_find_is_salvaged() {
    for (prestige_rank, earns_stormglass) in [(15, true), (0, false)] {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut state = hero_in(1, 1);
        state.prestige_rank = prestige_rank;
        for slot in all_slots() {
            let guard = generate_item_with_rng(slot, Rarity::Mythic, 500, &mut rng);
            state.equipment.set(slot, Some(guard));
        }
        let worn_before = format!("{:?}", state.equipment);

        let result = fish_until_item(&mut state, &mut rng);

        assert_eq!(format!("{:?}", state.equipment), worn_before);
        let salvaged: u64 = result
            .events
            .iter()
            .filter_map(|event| match event {
                TickEvent::StormglassSalvaged { amount, .. } => Some(*amount),
                _ => None,
            })
            .sum();
        assert_eq!(state.stormglass, salvaged);
        assert_eq!(salvaged > 0, earns_stormglass);
        assert_eq!(state.stormglass_discovered, earns_stormglass);
    }
}
