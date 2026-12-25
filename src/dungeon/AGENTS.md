# Dungeon System

Procedural grid-based dungeon exploration with fog of war, room types, key mechanics, and safe death.

## Module Structure

```
src/dungeon/
├── mod.rs         # Public re-exports
├── types.rs       # Room, RoomType, RoomState, Dungeon, DungeonSize
├── generation.rs  # Procedural dungeon generation with connected rooms
├── facade.rs      # tick_dungeon_facade(), a decoupled facade; only tests use it. The game calls update_dungeon() in logic.rs through tick_stages.rs
├── logic.rs       # Room clearing, key system, boss encounters
├── pathfinding.rs # BFS-based dungeon navigation, auto-exploration (ROOM_MOVE_INTERVAL 2.5s, ROOM_TRAVEL_INTERVAL 0.8s)
└── rewards.rs     # Dungeon boss XP rewards, item generation, treasure room handling
```

## Key Types

### `RoomType` (`types.rs`)
- **Entrance**: Starting room, no enemies (exactly 1)
- **Combat**: Standard combat encounter (all remaining rooms)
- **Treasure**: Guaranteed item drop, no combat (1-8 rooms by dungeon size)
- **Elite**: Tough guardian that drops the boss key (exactly 1)
- **Boss**: Final encounter, requires key to unlock (exactly 1)

### `RoomState` (`types.rs`)
- **Hidden**: Not connected to any room entered so far, so the explorer does not head for it
- **Revealed**: Connected to an entered room, but not entered itself
- **Current**: Player is currently in this room
- **Cleared**: Completed (set when the player leaves the room)

Hidden and Revealed only steer the explorer. The map draws both the same way: every room and corridor shows from the start, but a room's type stays a `❓` until the player enters it (the Boss room always shows).

### `Dungeon` (`types.rs`)
```rust
pub struct Dungeon {
    pub size: DungeonSize,
    pub grid: Vec<Vec<Option<Room>>>,   // 2D grid, None = no room
    pub player_position: (usize, usize),
    pub entrance_position: (usize, usize),
    pub boss_position: (usize, usize),
    pub has_key: bool,
    pub move_timer: f64,                // Timer for auto-exploration movement (seconds)
    pub collected_items: Vec<Item>,     // Items from Treasure rooms (enemy drops are not listed)
    pub xp_earned: u64,                 // Total XP earned in this dungeon
    pub rooms_cleared: u32,             // Number of rooms cleared (counted when the player leaves a room)
    #[serde(default)]
    pub current_room_cleared: bool,     // Whether current room's combat is done
    #[serde(skip)]
    pub is_traveling: bool,             // Currently traveling through cleared rooms (UI display)
    #[serde(default = "default_dungeon_zone")]
    pub zone_id: u32,                   // Zone where dungeon was discovered (for enemy scaling)
}
```

### `DungeonSize`
| Size      | Grid  |
|-----------|-------|
| Small     | 5x5   |
| Medium    | 7x7   |
| Large     | 9x9   |
| Epic      | 11x11 |
| Legendary | 13x13 |

Size is determined by `base_tier(level, prestige_rank)` which combines a level component (`level_tier`: 0 for level <25, 1 for 25-74, 2 for 75+) with `prestige_rank / 2`. A variance roll then shifts the result: 20% one tier down, 60% no change, 20% one tier up. Higher level and prestige yield larger dungeons.

Maze carving (`generate_maze()`) starts from the center of the grid, but the `Entrance` room itself is placed afterward by `place_special_rooms()` at the dead end furthest from center, so the entrance ends up far from center, not at it. A maze always has at least two dead ends, so the fallback for having none never runs.

## Generation Algorithm (`generation.rs`)

```rust
pub fn generate_dungeon(level: u32, prestige_rank: u64, zone_id: u32, rng: &mut impl Rng) -> Dungeon
```

1. Roll dungeon size from level and prestige rank
2. Use a randomized depth-first search (recursive backtracker), starting from the grid center, to carve out rooms. Each new room is connected to the one it was carved from (up/right/down/left booleans)
3. Place special rooms deterministically (`place_special_rooms()`): the `Entrance` at the dead end furthest from center, exactly one Boss at the remaining dead end furthest from the entrance, exactly one Elite (see below), then `treasure_room_count()` Treasure rooms by size (Small 1, Medium 2, Large 3, Epic 5, Legendary 8) at random positions
4. Remaining rooms stay Combat (default)
5. Add extra connections (`add_extra_connections()`): each pair of adjacent rooms without a connection has a `DUNGEON_EXTRA_CONNECTION_CHANCE` (15%) chance to gain one, turning the maze's spanning tree into a graph with loops; the boss room is skipped so it stays a dead end
6. The Entrance starts Current and the rooms connected to it Revealed; all others Hidden
7. Store `zone_id` on the Dungeon for enemy scaling

**Elite placement**: the remaining dead end furthest from the entrance, if one is at least 2 squares away. Otherwise the furthest dead end that is not directly beside the entrance, and if there is none, the furthest room of any kind that is not. Small mazes rarely have a dead end left, so there the Elite is mostly in an ordinary room.

## Navigation & Clearing (`logic.rs`, `pathfinding.rs`)

### Movement
- Auto-exploration uses BFS pathfinding (`pathfinding.rs`) to find the next room
- Without the key it heads for the nearest Revealed room and skips the Boss room. With the key it goes straight for the Boss room, so rooms not entered by then are lost
- Player moves between rooms on a timer (2.5s for new rooms, 0.8s for cleared rooms), shortened by Sleipnir's dungeon-speed bonus
- Moving to a room reveals the Hidden rooms connected to it
- Moving to a Combat/Elite/Boss room that is not cleared yet triggers combat

### Room Clearing Flow
Winning a fight sets `current_room_cleared`, which lets the explorer move on.

1. **Combat room**: Defeat enemy → player can move on
2. **Treasure room**: Auto-clear, generate an item and, if the hero can earn Stormglass, a cache of it. This happens on `TreasureFound`, which `move_to_room()` sends only on the first visit. `EnteredRoom` also comes when the explorer walks back through
3. **Elite room**: Defeat guardian → get key (`has_key = true`) → player can move on
4. **Boss room**: Only `find_next_room()` keeps the player out without `has_key`; nothing checks it at the door. Defeat boss → dungeon over (`state.active_dungeon = None`). The tick discards the `DungeonEvent::DungeonComplete` this returns; what the rest of the game sees is `TickEvent::DungeonBossDefeated`

### Death Handling
- Death in dungeon exits the dungeon entirely
- No prestige loss (safe death)
- The rest of the dungeon is lost; XP and items already gained are kept
- Stalemate protection: a dungeon fight that lasts 60s (`DUNGEON_FIGHT_TIMEOUT_SECONDS`) triggers a combat retreat that also abandons the dungeon without prestige loss. Unlike death, it moves the player to subzone 1 of the highest zone with a defeated boss and clears the subzone kill count

## Integration Points

- **Combat**: Dungeon combat uses the same combat system with zone-scaled enemies via `generate_dungeon_enemy(zone_id, rng)`, `generate_dungeon_elite(zone_id, rng)`, `generate_dungeon_boss(zone_id, rng)` (`combat/enemy_generation.rs`), always with the stats of the zone's first subzone
- **Items**: Treasure rooms use `rewards.rs`, which takes its slot and rarity rolls from `items/drops.rs`
- **UI**: `ui/dungeon_map.rs` renders the map and its status line in place of the combat scene (`ui/combat_3d.rs` is not shown in a dungeon)
- **Game State**: Active dungeon stored in `GameState.active_dungeon: Option<Dungeon>`. It is saved with the character, so a run goes on after a restart
- **Spawning**: Dungeon enemies scale based on `dungeon.zone_id` (the zone where the dungeon was discovered)

## Adding a New Room Type

1. Add variant to `RoomType` enum in `types.rs`
2. Add its `icon()` letter (only tests use it) and the `narration()` lines shown on entry
3. Add placement logic to `place_special_rooms()` in `generation.rs` (room types are placed deterministically — dead-end/distance selection plus a shuffled treasure allotment — not rolled per-room)
4. Add entry and clearing logic in `pathfinding.rs` (`move_to_room()`) and `logic.rs`
5. Add rendering in `ui/dungeon_map.rs` (minimap icon + color)
6. Add combat/reward handling if applicable (`core/enemy_spawning.rs`, `combat/damage.rs`, `core/tick_stages.rs`)
