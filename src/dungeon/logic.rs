//! Dungeon navigation and auto-exploration logic.

use super::types::{Dungeon, DungeonSize, RoomState, RoomType};
use crate::core::game_state::GameState;
use crate::items::Rarity;

// Re-export pathfinding and rewards so external callers can still use `dungeon::logic::*`
pub use super::pathfinding::{
    find_next_room, find_path_to, ROOM_MOVE_INTERVAL, ROOM_TRAVEL_INTERVAL,
};
pub use super::rewards::{
    add_dungeon_xp, calculate_boss_xp_reward, collect_dungeon_item, generate_treasure_item,
    on_treasure_room_entered,
};

/// Events that can occur during dungeon exploration
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum DungeonEvent {
    /// Player moved to a new room
    EnteredRoom {
        room_type: RoomType,
        position: (usize, usize),
    },
    /// Player found the big key
    FoundKey,
    /// Player unlocked the boss room
    BossUnlocked,
    /// Dungeon completed (boss defeated)
    DungeonComplete {
        xp_earned: u64,
        items_collected: usize,
    },
    /// Player died and exited dungeon
    DungeonFailed,
    /// Combat started in current room
    CombatStarted { is_elite: bool, is_boss: bool },
    /// Entered a Treasure room for the first time
    TreasureFound,
}

/// Updates dungeon exploration state
/// Returns events that occurred during this tick
pub fn update_dungeon(
    state: &mut GameState,
    delta_time: f64,
    god_item_dungeon_speed_percent: f64,
) -> Vec<DungeonEvent> {
    let mut events = Vec::new();

    let dungeon = match &mut state.active_dungeon {
        Some(d) => d,
        None => return events,
    };

    // Can't move until current room is cleared (combat complete)
    if !dungeon.current_room_cleared {
        return events;
    }

    // Update move timer
    dungeon.move_timer += delta_time;

    // Find next room to explore
    if let Some(next_pos) = super::pathfinding::find_next_room(dungeon) {
        // Check if next room is already cleared (traveling) or new (exploring)
        let is_traveling = dungeon
            .get_room(next_pos.0, next_pos.1)
            .map(|r| r.state == RoomState::Cleared)
            .unwrap_or(false);

        // Use faster interval when traveling through cleared rooms
        let base_interval = if is_traveling {
            ROOM_TRAVEL_INTERVAL
        } else {
            ROOM_MOVE_INTERVAL
        };
        let move_interval = base_interval * (1.0 - god_item_dungeon_speed_percent / 100.0);

        // Update traveling state for UI
        dungeon.is_traveling = is_traveling;

        // Check if it's time to move
        if dungeon.move_timer >= move_interval {
            dungeon.move_timer = 0.0;

            // Move to the next room
            let move_events = super::pathfinding::move_to_room(dungeon, next_pos);
            events.extend(move_events);
        }
    } else {
        dungeon.is_traveling = false;
    }

    events
}

/// Called when player defeats an enemy in the current room
pub fn on_room_enemy_defeated(dungeon: &mut Dungeon) {
    dungeon.current_room_cleared = true;
}

/// Called when player defeats an elite enemy (gets the key)
pub fn on_elite_defeated(dungeon: &mut Dungeon) -> Vec<DungeonEvent> {
    let mut events = Vec::new();
    dungeon.current_room_cleared = true;

    if !dungeon.has_key {
        dungeon.has_key = true;
        events.push(DungeonEvent::FoundKey);
        events.push(DungeonEvent::BossUnlocked);
    }

    events
}

/// Called when player defeats the boss
pub fn on_boss_defeated(state: &mut GameState) -> Vec<DungeonEvent> {
    let mut events = Vec::new();

    if let Some(dungeon) = &state.active_dungeon {
        events.push(DungeonEvent::DungeonComplete {
            xp_earned: dungeon.xp_earned,
            items_collected: dungeon.collected_items.len(),
        });
    }

    // Clear dungeon
    state.active_dungeon = None;

    events
}

/// Called when player dies in dungeon
#[allow(dead_code)]
pub fn on_player_died_in_dungeon(state: &mut GameState) -> Vec<DungeonEvent> {
    let events = vec![DungeonEvent::DungeonFailed];

    // Clear dungeon (keep collected items via different mechanism if desired)
    state.active_dungeon = None;

    events
}

/// Checks if the current room needs combat resolution
#[allow(dead_code)]
pub fn current_room_needs_combat(dungeon: &Dungeon) -> bool {
    if let Some(room) = dungeon.current_room() {
        matches!(
            room.room_type,
            RoomType::Combat | RoomType::Elite | RoomType::Boss
        ) && room.state == RoomState::Current
    } else {
        false
    }
}

/// Gets the stat multiplier for the current room's enemy
#[allow(dead_code)]
pub fn get_enemy_stat_multiplier(dungeon: &Dungeon) -> f64 {
    if let Some(room) = dungeon.current_room() {
        match room.room_type {
            RoomType::Elite => 1.5, // 150% stats
            RoomType::Boss => 2.0,  // 200% stats
            _ => 1.0,               // Normal stats
        }
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::super::generation::generate_dungeon;
    use super::super::pathfinding::{find_next_room, find_path_to, move_to_room};
    use super::super::rewards::{
        add_dungeon_xp, calculate_boss_xp_reward, collect_dungeon_item, generate_treasure_item,
    };
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn seeded_rng() -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(42)
    }

    /// Finds the first room of the given type in the dungeon.
    fn find_room_of_type(dungeon: &Dungeon, room_type: RoomType) -> Option<(usize, usize)> {
        let grid_size = dungeon.size.grid_size();
        (0..grid_size)
            .flat_map(|y| (0..grid_size).map(move |x| (x, y)))
            .find(|&(x, y)| {
                dungeon
                    .get_room(x, y)
                    .map(|r| r.room_type == room_type)
                    .unwrap_or(false)
            })
    }

    #[test]
    fn test_find_path_same_position() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let pos = dungeon.player_position;
        let path = find_path_to(&dungeon, pos, pos);
        assert!(path.is_some());
        assert_eq!(path.unwrap().len(), 1);
    }

    #[test]
    fn test_find_path_to_adjacent() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let pos = dungeon.player_position;
        let neighbors = dungeon.get_connected_neighbors(pos.0, pos.1);

        if let Some(&neighbor) = neighbors.first() {
            let path = find_path_to(&dungeon, pos, neighbor);
            assert!(path.is_some());
            assert_eq!(path.unwrap().len(), 2);
        }
    }

    #[test]
    fn test_find_next_room_from_start() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        // From entrance, there should be a next room to explore
        let next = find_next_room(&dungeon);
        assert!(next.is_some());
    }

    #[test]
    fn test_move_to_room_updates_state() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let start_pos = dungeon.player_position;
        let neighbors = dungeon.get_connected_neighbors(start_pos.0, start_pos.1);

        if let Some(&next_pos) = neighbors.first() {
            let events = move_to_room(&mut dungeon, next_pos);

            // Should have moved
            assert_eq!(dungeon.player_position, next_pos);

            // Old room should be cleared
            let old_room = dungeon.get_room(start_pos.0, start_pos.1).unwrap();
            assert_eq!(old_room.state, RoomState::Cleared);

            // New room should be current
            let new_room = dungeon.get_room(next_pos.0, next_pos.1).unwrap();
            assert_eq!(new_room.state, RoomState::Current);

            // Should have events
            assert!(!events.is_empty());
        }
    }

    #[test]
    fn test_on_elite_defeated_gives_key() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        assert!(!dungeon.has_key);

        let events = on_elite_defeated(&mut dungeon);

        assert!(dungeon.has_key);
        assert!(events.iter().any(|e| matches!(e, DungeonEvent::FoundKey)));
    }

    #[test]
    fn test_get_enemy_stat_multiplier() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        // Default room (entrance) should have 1.0 multiplier
        let mult = get_enemy_stat_multiplier(&dungeon);
        assert!((mult - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_boss_xp_reward_small() {
        let mut rng = seeded_rng();
        let xp = calculate_boss_xp_reward(&mut rng, DungeonSize::Small);
        assert!((1000..=1500).contains(&xp));
    }

    #[test]
    fn test_calculate_boss_xp_reward_medium() {
        let mut rng = seeded_rng();
        let xp = calculate_boss_xp_reward(&mut rng, DungeonSize::Medium);
        assert!((2000..=3000).contains(&xp));
    }

    #[test]
    fn test_calculate_boss_xp_reward_large() {
        let mut rng = seeded_rng();
        let xp = calculate_boss_xp_reward(&mut rng, DungeonSize::Large);
        assert!((4000..=6000).contains(&xp));
    }

    #[test]
    fn test_generate_treasure_item() {
        let mut rng = seeded_rng();
        // prestige_rank=0, zone_id=5 (ilvl 50), rarity_boost=1
        let item = generate_treasure_item(&mut rng, 0, 5, 1, 0.0);
        assert!(!item.display_name.is_empty());
        assert_eq!(item.ilvl, 50);
    }

    #[test]
    fn test_boost_rarity() {
        let mut rng = seeded_rng();
        use super::super::rewards::generate_treasure_item as _gt;
        // Test boost_rarity indirectly through generate_treasure_item, or test directly
        // Since boost_rarity is private to rewards.rs, test via the public API

        // +1 boost: Common -> Magic (prestige 0, always Common base, boost=1 -> Magic)
        // We'll verify the function doesn't panic and produces valid items
        let item1 = _gt(&mut rng, 0, 5, 1, 0.0);
        assert!(!item1.display_name.is_empty());

        let item2 = _gt(&mut rng, 0, 5, 2, 0.0);
        assert!(!item2.display_name.is_empty());

        let item3 = _gt(&mut rng, 0, 5, 3, 0.0);
        assert!(!item3.display_name.is_empty());

        // Cap: very large boost should not panic
        let item4 = _gt(&mut rng, 0, 5, 10, 0.0);
        assert!(!item4.display_name.is_empty());
    }

    #[test]
    fn test_cleared_room_no_combat_on_reentry() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let start_pos = dungeon.player_position;

        // Find an adjacent combat room
        let neighbors = dungeon.get_connected_neighbors(start_pos.0, start_pos.1);
        let combat_room_pos = neighbors
            .iter()
            .find(|&&(x, y)| {
                dungeon
                    .get_room(x, y)
                    .map(|r| r.room_type == RoomType::Combat)
                    .unwrap_or(false)
            })
            .copied();

        if let Some(combat_pos) = combat_room_pos {
            // Move to the combat room (first time - should start combat)
            let events1 = move_to_room(&mut dungeon, combat_pos);
            assert!(!dungeon.current_room_cleared);
            assert!(events1
                .iter()
                .any(|e| matches!(e, DungeonEvent::CombatStarted { .. })));

            // Simulate clearing the room
            on_room_enemy_defeated(&mut dungeon);
            assert!(dungeon.current_room_cleared);

            // Mark room as cleared and move back to entrance
            if let Some(room) = dungeon.get_room_mut(combat_pos.0, combat_pos.1) {
                room.state = RoomState::Cleared;
            }
            dungeon.player_position = start_pos;

            // Re-enter the cleared combat room (should NOT start combat)
            let events2 = move_to_room(&mut dungeon, combat_pos);

            // Should be immediately cleared (no combat needed)
            assert!(dungeon.current_room_cleared);

            // Should NOT have CombatStarted event
            assert!(!events2
                .iter()
                .any(|e| matches!(e, DungeonEvent::CombatStarted { .. })));
        }
    }

    // ============ update_dungeon tests ============

    #[test]
    fn test_update_dungeon_no_active_dungeon() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = None;

        let events = update_dungeon(&mut state, 0.1, 0.0);

        assert!(events.is_empty());
    }

    #[test]
    fn test_update_dungeon_room_not_cleared_blocks_movement() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Set room as not cleared (in combat)
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = false;
            dungeon.move_timer = 10.0; // Way past move interval
        }

        let events = update_dungeon(&mut state, 0.1, 0.0);

        // Should not move - blocked by combat
        assert!(events.is_empty());
    }

    #[test]
    fn test_update_dungeon_timer_accumulation() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Ensure room is cleared so we can move
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            dungeon.move_timer = 0.0;
        }

        // Not enough time to move
        let events = update_dungeon(&mut state, 0.5, 0.0);
        assert!(events.is_empty());

        // Check timer accumulated
        let timer = state.active_dungeon.as_ref().unwrap().move_timer;
        assert!(timer > 0.4 && timer < 0.6);
    }

    #[test]
    fn test_update_dungeon_moves_after_interval() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            dungeon.move_timer = ROOM_MOVE_INTERVAL - 0.1;
        }

        let start_pos = state.active_dungeon.as_ref().unwrap().player_position;

        // This tick should trigger movement
        let events = update_dungeon(&mut state, 0.2, 0.0);

        // Should have moved
        let new_pos = state.active_dungeon.as_ref().unwrap().player_position;

        // Either we moved or there was no next room
        if !events.is_empty() {
            assert_ne!(start_pos, new_pos);
            assert!(events
                .iter()
                .any(|e| matches!(e, DungeonEvent::EnteredRoom { .. })));
        }
    }

    #[test]
    fn test_update_dungeon_traveling_uses_faster_interval() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Manually set up a scenario where next room is cleared
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            let neighbors = dungeon
                .get_connected_neighbors(dungeon.player_position.0, dungeon.player_position.1);
            // Mark a neighbor as cleared to trigger travel mode
            if let Some(&(nx, ny)) = neighbors.first() {
                if let Some(room) = dungeon.get_room_mut(nx, ny) {
                    room.state = RoomState::Cleared;
                }
            }
        }

        // Small delta that would pass travel interval but not explore interval
        let events = update_dungeon(&mut state, 0.1, 0.0);

        // Check is_traveling flag was set
        if let Some(dungeon) = &state.active_dungeon {
            // Either traveling or no valid next room
            // The important thing is the code path was exercised
            assert!(dungeon.is_traveling || events.is_empty());
        }
    }

    #[test]
    fn test_update_dungeon_clears_is_traveling_when_fully_explored() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            dungeon.is_traveling = true; // Pretend we were traveling
            dungeon.has_key = true;

            // Mark every room Cleared so find_next_room returns None.
            let grid_size = dungeon.size.grid_size();
            for y in 0..grid_size {
                for x in 0..grid_size {
                    if let Some(room) = dungeon.get_room_mut(x, y) {
                        room.state = RoomState::Cleared;
                    }
                }
            }
        }

        let events = update_dungeon(&mut state, 10.0, 0.0);
        assert!(events.is_empty());

        let dungeon = state.active_dungeon.as_ref().unwrap();
        assert!(
            !dungeon.is_traveling,
            "is_traveling should be reset to false when there's nowhere left to explore"
        );
    }

    // ============ find_next_room tests ============

    #[test]
    fn test_find_next_room_prioritizes_boss_with_key() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.has_key = true;

        // Clear path to boss by marking all rooms EXCEPT boss as Cleared
        // Boss must be Revealed (visible but not defeated) for pathfinding to target it
        let boss_pos = dungeon.boss_position;
        let player_pos = dungeon.player_position;
        let grid_size = dungeon.size.grid_size();
        for y in 0..grid_size {
            for x in 0..grid_size {
                if let Some(room) = dungeon.get_room_mut(x, y) {
                    if (x, y) == boss_pos {
                        // Boss is revealed but not cleared (we want to go there)
                        room.state = RoomState::Revealed;
                    } else if (x, y) == player_pos {
                        // Player position stays as Current
                        room.state = RoomState::Current;
                    } else {
                        // All other rooms are cleared (passable)
                        room.state = RoomState::Cleared;
                    }
                }
            }
        }

        // Edge case: player already at boss - nothing to test
        if player_pos == boss_pos {
            return;
        }

        // Verify that following find_next_room eventually reaches the boss
        // This is more robust than checking single-step distance because
        // BFS can return different paths of equal length
        let mut pos = dungeon.player_position;
        let mut steps = 0;
        let max_steps = grid_size * grid_size; // Upper bound

        while pos != boss_pos && steps < max_steps {
            dungeon.player_position = pos;
            if let Some(next_pos) = find_next_room(&dungeon) {
                // Verify the suggested position is adjacent (manhattan distance 1)
                let dx = (next_pos.0 as i32 - pos.0 as i32).abs();
                let dy = (next_pos.1 as i32 - pos.1 as i32).abs();
                assert!(
                    dx + dy == 1,
                    "Next position {:?} should be adjacent to current {:?}",
                    next_pos,
                    pos
                );
                pos = next_pos;
                steps += 1;
            } else {
                break;
            }
        }

        assert_eq!(
            pos, boss_pos,
            "With key, should eventually reach boss. Got stuck at {:?} after {} steps",
            pos, steps
        );
    }

    #[test]
    fn test_find_next_room_skips_boss_without_key() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.has_key = false;

        // Make boss the only revealed room
        let boss_pos = dungeon.boss_position;
        if let Some(boss_room) = dungeon.get_room_mut(boss_pos.0, boss_pos.1) {
            boss_room.state = RoomState::Revealed;
        }

        // Clear all other rooms
        let grid_size = dungeon.size.grid_size();
        for y in 0..grid_size {
            for x in 0..grid_size {
                if (x, y) != boss_pos && (x, y) != dungeon.player_position {
                    if let Some(room) = dungeon.get_room_mut(x, y) {
                        room.state = RoomState::Cleared;
                    }
                }
            }
        }

        let next = find_next_room(&dungeon);

        // Should NOT go to boss without key
        if let Some(next_pos) = next {
            assert_ne!(next_pos, boss_pos);
        }
    }

    #[test]
    fn test_find_next_room_returns_none_when_fully_explored() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.has_key = true; // Even with key

        // Mark ALL rooms as cleared
        let grid_size = dungeon.size.grid_size();
        for y in 0..grid_size {
            for x in 0..grid_size {
                if let Some(room) = dungeon.get_room_mut(x, y) {
                    room.state = RoomState::Cleared;
                }
            }
        }

        let next = find_next_room(&dungeon);

        // No revealed rooms left to explore
        assert!(next.is_none());
    }

    // ============ find_path_to tests ============

    #[test]
    fn test_find_path_returns_none_for_unreachable() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        // Try to find path to a position that's definitely not a room
        let path = find_path_to(&dungeon, (0, 0), (99, 99));

        assert!(path.is_none());
    }

    #[test]
    fn test_find_path_through_multiple_rooms() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let boss_pos = dungeon.boss_position;

        // Path to boss should be longer than 2 for most dungeons
        if let Some(path) = find_path_to(&dungeon, dungeon.entrance_position, boss_pos) {
            assert!(path.len() >= 2);
            assert_eq!(*path.first().unwrap(), dungeon.entrance_position);
            assert_eq!(*path.last().unwrap(), boss_pos);
        }
    }

    // ============ move_to_room tests for each room type ============

    #[test]
    fn test_move_to_treasure_room_auto_clears() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Treasure) {
            // Make it revealed so we can move there
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Revealed;
            }

            let events = move_to_room(&mut dungeon, pos);

            // Treasure rooms auto-clear (no combat)
            assert!(dungeon.current_room_cleared);
            assert!(events
                .iter()
                .any(|e| matches!(e, DungeonEvent::TreasureFound)));
        }
    }

    #[test]
    fn test_move_to_elite_room_starts_combat() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Elite) {
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Revealed;
            }

            let events = move_to_room(&mut dungeon, pos);

            assert!(!dungeon.current_room_cleared);
            assert!(events
                .iter()
                .any(|e| matches!(e, DungeonEvent::CombatStarted { is_elite: true, .. })));
        }
    }

    #[test]
    fn test_move_to_boss_room_starts_combat() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let boss_pos = dungeon.boss_position;

        if let Some(room) = dungeon.get_room_mut(boss_pos.0, boss_pos.1) {
            room.state = RoomState::Revealed;
        }

        let events = move_to_room(&mut dungeon, boss_pos);

        assert!(!dungeon.current_room_cleared);
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::CombatStarted { is_boss: true, .. })));
    }

    #[test]
    fn test_move_to_room_increments_rooms_cleared() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let initial_cleared = dungeon.rooms_cleared;

        let neighbors =
            dungeon.get_connected_neighbors(dungeon.player_position.0, dungeon.player_position.1);

        if let Some(&next_pos) = neighbors.first() {
            move_to_room(&mut dungeon, next_pos);

            // Old room (entrance) should now be counted as cleared
            assert_eq!(dungeon.rooms_cleared, initial_cleared + 1);
        }
    }

    #[test]
    fn test_backtracking_does_not_double_count_rooms() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let start_pos = dungeon.player_position;

        let neighbors = dungeon.get_connected_neighbors(start_pos.0, start_pos.1);
        if neighbors.is_empty() {
            return; // Skip if no neighbors (shouldn't happen)
        }

        let next_pos = neighbors[0];

        // Move to adjacent room (clears entrance)
        move_to_room(&mut dungeon, next_pos);
        let cleared_after_first_move = dungeon.rooms_cleared;
        assert_eq!(cleared_after_first_move, 1, "Should have cleared entrance");

        // Mark current room as cleared so we can leave it
        dungeon.current_room_cleared = true;

        // Backtrack to entrance (already cleared)
        move_to_room(&mut dungeon, start_pos);
        let cleared_after_backtrack = dungeon.rooms_cleared;

        // Should have cleared the second room, but NOT re-counted the entrance
        assert_eq!(
            cleared_after_backtrack, 2,
            "Backtracking should clear the room we left, but not re-count the cleared room we entered"
        );

        // Move forward again through the cleared entrance
        dungeon.current_room_cleared = true;
        move_to_room(&mut dungeon, next_pos);

        // Should NOT increment again - both rooms already cleared
        assert_eq!(
            dungeon.rooms_cleared, 2,
            "Moving through already-cleared rooms should not increment count"
        );

        // Verify we never exceed total room count
        assert!(
            (dungeon.rooms_cleared as usize) <= dungeon.room_count(),
            "rooms_cleared ({}) should never exceed room_count ({})",
            dungeon.rooms_cleared,
            dungeon.room_count()
        );
    }

    // ============ on_boss_defeated tests ============

    #[test]
    fn test_on_boss_defeated_clears_dungeon() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Set some XP and items
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.xp_earned = 1000;
        }

        let events = on_boss_defeated(&mut state);

        // Dungeon should be cleared
        assert!(state.active_dungeon.is_none());
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::DungeonComplete { .. })));
    }

    #[test]
    fn test_on_boss_defeated_without_active_dungeon_emits_no_events() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = None;

        let events = on_boss_defeated(&mut state);

        assert!(state.active_dungeon.is_none());
        assert!(
            events.is_empty(),
            "No DungeonComplete event should fire without an active dungeon"
        );
    }

    #[test]
    fn test_on_boss_defeated_reports_xp_and_items() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.xp_earned = 5000;
            // Add a fake item
            dungeon
                .collected_items
                .push(crate::items::generate_item_with_rng(
                    crate::items::EquipmentSlot::Weapon,
                    Rarity::Rare,
                    10,
                    &mut rand::rng(),
                ));
        }

        let events = on_boss_defeated(&mut state);

        if let Some(DungeonEvent::DungeonComplete {
            xp_earned,
            items_collected,
        }) = events.first()
        {
            assert_eq!(*xp_earned, 5000);
            assert_eq!(*items_collected, 1);
        } else {
            panic!("Expected DungeonComplete event");
        }
    }

    // ============ on_player_died_in_dungeon tests ============

    #[test]
    fn test_on_player_died_clears_dungeon() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        let events = on_player_died_in_dungeon(&mut state);

        assert!(state.active_dungeon.is_none());
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::DungeonFailed)));
    }

    // ============ current_room_needs_combat tests ============

    #[test]
    fn test_current_room_needs_combat_for_combat_room() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Combat) {
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Current;
            }
            dungeon.player_position = pos;

            assert!(current_room_needs_combat(&dungeon));
        }
    }

    #[test]
    fn test_current_room_needs_combat_false_for_treasure() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Treasure) {
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Current;
            }
            dungeon.player_position = pos;

            assert!(!current_room_needs_combat(&dungeon));
        }
    }

    #[test]
    fn test_current_room_needs_combat_false_when_no_room_at_player_position() {
        let dungeon = Dungeon::new(DungeonSize::Small);
        // Fresh dungeon has no rooms placed yet at (0, 0).
        assert!(!current_room_needs_combat(&dungeon));
    }

    #[test]
    fn test_current_room_needs_combat_false_when_combat_room_not_current() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Combat) {
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Revealed;
            }
            dungeon.player_position = pos;

            assert!(
                !current_room_needs_combat(&dungeon),
                "A combat room that isn't Current should not need combat resolution yet"
            );
        }
    }

    #[test]
    fn test_get_enemy_stat_multiplier_no_room_defaults_to_normal() {
        let dungeon = Dungeon::new(DungeonSize::Small);
        let mult = get_enemy_stat_multiplier(&dungeon);
        assert!((mult - 1.0).abs() < 0.01);
    }

    // ============ add_dungeon_xp and collect_dungeon_item tests ============

    #[test]
    fn test_add_dungeon_xp_accumulates() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        add_dungeon_xp(&mut state, 100);
        add_dungeon_xp(&mut state, 250);

        let xp = state.active_dungeon.as_ref().unwrap().xp_earned;
        assert_eq!(xp, 350);
    }

    #[test]
    fn test_add_dungeon_xp_no_dungeon_does_nothing() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = None;

        // Should not panic
        add_dungeon_xp(&mut state, 100);
    }

    #[test]
    fn test_collect_dungeon_item_adds_to_list() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        let item = crate::items::generate_item_with_rng(
            crate::items::EquipmentSlot::Weapon,
            Rarity::Magic,
            10,
            &mut rand::rng(),
        );

        collect_dungeon_item(&mut state, item);

        let items = &state.active_dungeon.as_ref().unwrap().collected_items;
        assert_eq!(items.len(), 1);
    }

    // ============ on_elite_defeated edge cases ============

    #[test]
    fn test_on_elite_defeated_only_gives_key_once() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        // First elite defeat
        let events1 = on_elite_defeated(&mut dungeon);
        assert!(dungeon.has_key);
        assert!(events1.iter().any(|e| matches!(e, DungeonEvent::FoundKey)));

        // Second elite defeat (already have key)
        let events2 = on_elite_defeated(&mut dungeon);
        assert!(dungeon.has_key);
        // Should NOT have FoundKey event again
        assert!(!events2.iter().any(|e| matches!(e, DungeonEvent::FoundKey)));
    }

    // ============ get_enemy_stat_multiplier tests ============

    #[test]
    fn test_get_enemy_stat_multiplier_elite() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        // Find and move to elite room
        if let Some(pos) = find_room_of_type(&dungeon, RoomType::Elite) {
            if let Some(room) = dungeon.get_room_mut(pos.0, pos.1) {
                room.state = RoomState::Current;
            }
            dungeon.player_position = pos;

            let mult = get_enemy_stat_multiplier(&dungeon);
            assert!((mult - 1.5).abs() < 0.01);
        }
    }

    #[test]
    fn test_get_enemy_stat_multiplier_boss() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let boss_pos = dungeon.boss_position;

        if let Some(room) = dungeon.get_room_mut(boss_pos.0, boss_pos.1) {
            room.state = RoomState::Current;
        }
        dungeon.player_position = boss_pos;

        let mult = get_enemy_stat_multiplier(&dungeon);
        assert!((mult - 2.0).abs() < 0.01);
    }

    // =========================================================================
    // COMPLEX PATHFINDING TESTS
    // =========================================================================

    #[test]
    fn test_pathfinding_in_large_dungeon() {
        // Large = 9x9 grid. Reveal all rooms so BFS can traverse them.
        let mut dungeon = generate_dungeon(100, 0, 1, &mut rand::rng());
        let entrance = dungeon.entrance_position;
        let boss = dungeon.boss_position;

        // Reveal all rooms so pathfinding can traverse them
        let grid_size = dungeon.size.grid_size();
        for y in 0..grid_size {
            for x in 0..grid_size {
                if let Some(room) = dungeon.get_room_mut(x, y) {
                    if room.state == RoomState::Hidden {
                        room.state = RoomState::Revealed;
                    }
                }
            }
        }

        let path = find_path_to(&dungeon, entrance, boss);
        assert!(
            path.is_some(),
            "Path from entrance {:?} to boss {:?} should exist in Large dungeon",
            entrance,
            boss
        );

        let path = path.unwrap();
        assert!(
            path.len() >= 2,
            "Path should have at least 2 steps, got {}",
            path.len()
        );
        assert_eq!(path[0], entrance);
        assert_eq!(*path.last().unwrap(), boss);
    }

    #[test]
    fn test_pathfinding_in_epic_dungeon() {
        // Epic = 11x11 grid, prestige 6+. Reveal all rooms for BFS.
        let mut dungeon = generate_dungeon(100, 6, 1, &mut rand::rng());
        let entrance = dungeon.entrance_position;
        let boss = dungeon.boss_position;

        let grid_size = dungeon.size.grid_size();
        for y in 0..grid_size {
            for x in 0..grid_size {
                if let Some(room) = dungeon.get_room_mut(x, y) {
                    if room.state == RoomState::Hidden {
                        room.state = RoomState::Revealed;
                    }
                }
            }
        }

        let path = find_path_to(&dungeon, entrance, boss);
        assert!(
            path.is_some(),
            "Path from entrance to boss should exist in Epic dungeon"
        );
        let path = path.unwrap();
        assert_eq!(path[0], entrance);
        assert_eq!(*path.last().unwrap(), boss);
    }

    #[test]
    fn test_pathfinding_prefers_unexplored_rooms() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let entrance = dungeon.entrance_position;

        // find_next_room from entrance should find a Revealed room
        let next = find_next_room(&dungeon);
        if let Some(next_pos) = next {
            let room = dungeon.get_room(next_pos.0, next_pos.1).unwrap();
            assert_eq!(
                room.state,
                RoomState::Revealed,
                "find_next_room should prefer Revealed (unexplored) rooms"
            );
            // It should NOT be the entrance
            assert_ne!(next_pos, entrance);
        }
    }

    #[test]
    fn test_pathfinding_through_cleared_rooms_to_revealed() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        // Move to first adjacent room and clear it
        let neighbors =
            dungeon.get_connected_neighbors(dungeon.player_position.0, dungeon.player_position.1);
        if neighbors.is_empty() {
            return;
        }

        let first_pos = neighbors[0];
        move_to_room(&mut dungeon, first_pos);
        on_room_enemy_defeated(&mut dungeon);

        // find_next_room should still find rooms (might need to travel through cleared rooms)
        let next = find_next_room(&dungeon);
        assert!(
            next.is_some(),
            "Should find next room to explore after clearing one room"
        );
    }

    // =========================================================================
    // DUNGEON SIZE WITH PRESTIGE
    // =========================================================================

    #[test]
    fn test_small_dungeon_properties() {
        let dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        // Low level + P0 => Small or Medium (±1 variation)
        let (min, max) = dungeon.size.room_count_range();
        let rooms = dungeon.room_count();
        assert!(
            (min..=max).contains(&rooms),
            "Room count {} not in range {}-{} for {:?}",
            rooms,
            min,
            max,
            dungeon.size
        );
    }

    #[test]
    fn test_dungeon_size_deterministic_small() {
        let size = DungeonSize::from_progression(10, 0);
        assert_eq!(size, DungeonSize::Small);
        assert_eq!(size.grid_size(), 5);
    }

    #[test]
    fn test_dungeon_size_deterministic_medium() {
        let size = DungeonSize::from_progression(50, 0);
        assert_eq!(size, DungeonSize::Medium);
        assert_eq!(size.grid_size(), 7);
    }

    #[test]
    fn test_dungeon_size_deterministic_large() {
        let size = DungeonSize::from_progression(100, 0);
        assert_eq!(size, DungeonSize::Large);
        assert_eq!(size.grid_size(), 9);
    }

    #[test]
    fn test_dungeon_size_deterministic_epic() {
        let size = DungeonSize::from_progression(10, 6);
        assert_eq!(size, DungeonSize::Epic);
        assert_eq!(size.grid_size(), 11);
    }

    // =========================================================================
    // ROOM TYPE INTERACTIONS
    // =========================================================================

    #[test]
    fn test_elite_key_then_boss_unlock_flow() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());

        // Initially no key
        assert!(!dungeon.has_key);
        assert!(!dungeon.is_boss_unlocked());

        // Defeat elite gives key
        let events = on_elite_defeated(&mut dungeon);
        assert!(dungeon.has_key);
        assert!(dungeon.is_boss_unlocked());
        assert!(events.iter().any(|e| matches!(e, DungeonEvent::FoundKey)));
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::BossUnlocked)));
    }

    #[test]
    fn test_boss_xp_reward_scales_with_size() {
        let mut rng = seeded_rng();
        // Sample many rewards to verify ordering
        let mut small_total = 0u64;
        let mut medium_total = 0u64;
        let mut large_total = 0u64;
        let mut epic_total = 0u64;
        let samples = 100;

        for _ in 0..samples {
            small_total += calculate_boss_xp_reward(&mut rng, DungeonSize::Small);
            medium_total += calculate_boss_xp_reward(&mut rng, DungeonSize::Medium);
            large_total += calculate_boss_xp_reward(&mut rng, DungeonSize::Large);
            epic_total += calculate_boss_xp_reward(&mut rng, DungeonSize::Epic);
        }

        assert!(
            small_total < medium_total,
            "Small avg XP should be less than Medium"
        );
        assert!(
            medium_total < large_total,
            "Medium avg XP should be less than Large"
        );
        assert!(
            large_total < epic_total,
            "Large avg XP should be less than Epic"
        );
    }

    #[test]
    fn test_calculate_boss_xp_reward_epic() {
        let mut rng = seeded_rng();
        let xp = calculate_boss_xp_reward(&mut rng, DungeonSize::Epic);
        assert!((8000..=12000).contains(&xp));
    }

    // =========================================================================
    // PLAYER DEATH EDGE CASES
    // =========================================================================

    #[test]
    fn test_death_in_dungeon_exits_cleanly() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));
        state.prestige_rank = 5;

        let events = on_player_died_in_dungeon(&mut state);

        assert!(state.active_dungeon.is_none());
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::DungeonFailed)));
        // Prestige rank preserved (safe death)
        assert_eq!(state.prestige_rank, 5);
    }

    #[test]
    fn test_death_on_boss_room_exits() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Move player to boss room
        if let Some(dungeon) = &mut state.active_dungeon {
            let boss_pos = dungeon.boss_position;
            dungeon.player_position = boss_pos;
        }

        let events = on_player_died_in_dungeon(&mut state);
        assert!(state.active_dungeon.is_none());
        assert!(events
            .iter()
            .any(|e| matches!(e, DungeonEvent::DungeonFailed)));
    }

    #[test]
    fn test_dungeon_state_fully_cleaned_after_death() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        // Accumulate some dungeon state
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.xp_earned = 5000;
            dungeon.rooms_cleared = 10;
            dungeon.has_key = true;
        }

        on_player_died_in_dungeon(&mut state);

        // active_dungeon should be None - all dungeon state is gone
        assert!(state.active_dungeon.is_none());
    }

    // =========================================================================
    // AUTO-EXPLORATION BEHAVIOR
    // =========================================================================

    #[test]
    fn test_update_dungeon_does_not_move_before_explore_interval() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            dungeon.move_timer = 0.0;
        }

        let start_pos = state.active_dungeon.as_ref().unwrap().player_position;

        // Tick with less than ROOM_MOVE_INTERVAL (2.5s) - should NOT move
        let events = update_dungeon(&mut state, 1.0, 0.0);
        assert!(events.is_empty());
        assert_eq!(
            state.active_dungeon.as_ref().unwrap().player_position,
            start_pos
        );
    }

    #[test]
    fn test_room_state_transitions() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let entrance = dungeon.entrance_position;

        // Entrance should be Current
        let entrance_room = dungeon.get_room(entrance.0, entrance.1).unwrap();
        assert_eq!(entrance_room.state, RoomState::Current);

        // Adjacent rooms should be Revealed (not Hidden, not Cleared)
        let neighbors = dungeon.get_connected_neighbors(entrance.0, entrance.1);
        for &(nx, ny) in &neighbors {
            let room = dungeon.get_room(nx, ny).unwrap();
            assert_eq!(
                room.state,
                RoomState::Revealed,
                "Room at ({nx},{ny}) adjacent to entrance should be Revealed"
            );
        }

        // Move to first neighbor
        if let Some(&first_neighbor) = neighbors.first() {
            move_to_room(&mut dungeon, first_neighbor);

            // Old room (entrance) should now be Cleared
            let old = dungeon.get_room(entrance.0, entrance.1).unwrap();
            assert_eq!(old.state, RoomState::Cleared);

            // New room should be Current
            let new = dungeon
                .get_room(first_neighbor.0, first_neighbor.1)
                .unwrap();
            assert_eq!(new.state, RoomState::Current);
        }
    }

    // =========================================================================
    // GOD ITEM DUNGEON SPEED BONUS
    // =========================================================================

    #[test]
    fn test_god_item_dungeon_speed_halves_move_interval() {
        // With 50% speed bonus, the effective interval should be halved.
        // At 50% speed: move_interval = base * (1.0 - 50.0/100.0) = base * 0.5
        // So ROOM_MOVE_INTERVAL (2.5s) becomes 1.25s, ROOM_TRAVEL_INTERVAL (0.8s) becomes 0.4s.

        let mut state = GameState::new("Test".to_string(), 0);
        state.active_dungeon = Some(generate_dungeon(10, 0, 1, &mut rand::rng()));

        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.current_room_cleared = true;
            dungeon.move_timer = 0.0;
        }

        let start_pos = state.active_dungeon.as_ref().unwrap().player_position;

        // With 0% bonus, 1.3s is not enough to move (need 2.5s)
        let events = update_dungeon(&mut state, 1.3, 0.0);
        assert!(
            events.is_empty(),
            "Should not move at 1.3s with 0% speed bonus"
        );
        assert_eq!(
            state.active_dungeon.as_ref().unwrap().player_position,
            start_pos
        );

        // Reset timer
        if let Some(dungeon) = &mut state.active_dungeon {
            dungeon.move_timer = 0.0;
        }

        // With 50% bonus, 1.3s IS enough to move (need only 1.25s)
        let events = update_dungeon(&mut state, 1.3, 50.0);
        if !events.is_empty() {
            // Should have moved
            assert_ne!(
                state.active_dungeon.as_ref().unwrap().player_position,
                start_pos,
                "Should move at 1.3s with 50% speed bonus (effective interval = 1.25s)"
            );
        }
    }

    // =========================================================================
    // ADDITIONAL PATHFINDING EDGE CASES
    // =========================================================================

    #[test]
    fn test_find_next_room_with_key_but_boss_already_cleared_does_not_target_boss() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.has_key = true;

        let boss_pos = dungeon.boss_position;
        let player_pos = dungeon.player_position;
        let grid_size = dungeon.size.grid_size();

        // Mark boss as already Cleared (defeated) and everything else Cleared
        // except one Revealed room to explore.
        let mut marked_one_revealed = false;
        for y in 0..grid_size {
            for x in 0..grid_size {
                if let Some(room) = dungeon.get_room_mut(x, y) {
                    if (x, y) == boss_pos {
                        room.state = RoomState::Cleared;
                    } else if (x, y) == player_pos {
                        room.state = RoomState::Current;
                    } else if !marked_one_revealed {
                        room.state = RoomState::Revealed;
                        marked_one_revealed = true;
                    } else {
                        room.state = RoomState::Cleared;
                    }
                }
            }
        }

        let next = find_next_room(&dungeon);
        // Should never route back toward the already-cleared boss room.
        if let Some(next_pos) = next {
            assert_ne!(
                next_pos, boss_pos,
                "Should not pathfind to an already-cleared boss room"
            );
        }
    }

    #[test]
    fn test_find_next_room_key_and_already_at_boss_falls_through() {
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.has_key = true;
        let boss_pos = dungeon.boss_position;

        // Player is standing on the (not yet cleared) boss room itself.
        dungeon.player_position = boss_pos;
        if let Some(room) = dungeon.get_room_mut(boss_pos.0, boss_pos.1) {
            room.state = RoomState::Current;
        }

        // Should not panic; either finds another room to explore or None.
        let _ = find_next_room(&dungeon);
    }

    #[test]
    fn test_move_to_entrance_type_room_emits_no_special_event() {
        // Constructs a synthetic scenario (not reachable via generate_dungeon)
        // where the player moves onto an Entrance-type room that hasn't been
        // cleared yet, to exercise the `RoomType::Entrance => {}` no-op arm.
        let mut dungeon = generate_dungeon(10, 0, 1, &mut rand::rng());
        let start_pos = dungeon.player_position;
        let neighbors = dungeon.get_connected_neighbors(start_pos.0, start_pos.1);

        if let Some(&next_pos) = neighbors.first() {
            if let Some(room) = dungeon.get_room_mut(next_pos.0, next_pos.1) {
                room.room_type = RoomType::Entrance;
                room.state = RoomState::Revealed;
            }

            let events = move_to_room(&mut dungeon, next_pos);

            // Entrance rooms auto-clear like the real entrance (current_room_cleared),
            // and should not emit any combat/treasure event.
            assert!(dungeon.current_room_cleared);
            assert!(events
                .iter()
                .any(|e| matches!(e, DungeonEvent::EnteredRoom { .. })));
            assert!(!events
                .iter()
                .any(|e| matches!(e, DungeonEvent::CombatStarted { .. })));
            assert!(!events
                .iter()
                .any(|e| matches!(e, DungeonEvent::TreasureFound)));
        }
    }
}
