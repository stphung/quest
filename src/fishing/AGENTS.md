# Fishing System

Separate progression track where players discover fishing spots, catch fish for XP, find item drops, rank up through 40 ranks across 8 tiers, and hunt the Storm Leviathan.

## Module Structure

```
src/fishing/
├── mod.rs         # Public re-exports
├── types.rs       # FishRarity, FishingPhase, FishingSession, FishingState, rank names/thresholds
├── generation.rs  # Rarity rolling, fish/session generation, Storm Leviathan encounter logic
├── logic.rs       # Tick processing, Haven bonus integration
├── discovery.rs   # Fishing spot discovery (try_discover_fishing)
├── drops.rs       # Item drop chance and generation from fish catches
└── rank.rs        # Rank-up checking, max rank calculation
```

## Key Types

### `FishRarity` (`types.rs`)
Five tiers matching item rarity: Common, Uncommon, Rare, Epic, Legendary. Ordered enum (0-4) used for drop chances and XP scaling.

### `FishingPhase` (`types.rs`)
State machine for one fish catch cycle:
- **Casting** (0.5-1.5s): Line being cast
- **Waiting** (1-8s): Waiting for a bite
- **Reeling** (0.5-3s): Fish on the line, reeling in

### `FishingSession` (`types.rs`)
Active fishing session at a discovered spot:
```rust
pub struct FishingSession {
    pub spot_name: String,           // One of 8 spot names
    pub total_fish: u32,             // 3-8 fish per session
    pub fish_caught: Vec<CaughtFish>,
    pub items_found: Vec<Item>,      // Nothing reads this; the items go away with the session
    pub ticks_remaining: u32,        // Countdown for current phase
    pub phase: FishingPhase,
}
```

### `FishingState` (`types.rs`)
Persistent state saved with character:
```rust
pub struct FishingState {
    pub rank: u32,                   // 1-40
    pub total_fish_caught: u32,
    pub fish_toward_next_rank: u32,  // Excess carries over on rank-up
    pub legendary_catches: u32,
    pub leviathan_encounters: u8,    // 0-10 progressive hunt
    pub storm_lure_active: bool,     // Stormglass consumable that raises Leviathan encounter odds
    pub lure_miss_ramp: f64,         // +0.5% per legendary miss while a lure is on, caps at 10%; resets on a lure's encounter/catch and on buying a lure
    pub lure_tracking_bonus: f64,    // +1.5% per encounter that came while a lure was on, permanent; active when lure is on
    pub leviathan_caught: bool,      // Whether this hero has caught the Storm Leviathan
}
```

### `HavenFishingBonuses` (`logic.rs`)
Haven and Storm Sigil bonuses passed as explicit parameter (not global):
```rust
pub struct HavenFishingBonuses {
    pub timer_reduction_percent: f64,     // Garden plus fishing-speed sigils: reduces cast/wait/reel time
    pub double_fish_chance_percent: f64,  // Fishing Dock: chance to catch 2 fish
    pub max_fishing_rank_bonus: u32,      // Fishing Dock T4: +10 max rank
}
```

### `LeviathanResult` (`generation.rs`)
Result of Storm Leviathan roll: `None`, `Escaped { encounter_number }`, `CatchMiss` (a failed catch roll with a lure bonus; without one, a failed roll is `None`), or `Caught`.

### `FishingTickResult` (`logic.rs`)
Return value from tick processing with `messages` (each a text and a `FishingMessageKind`: the fish, the item, or `Info`; go by the kind, never by the words), `caught_storm_leviathan` flag, optional `leviathan_encounter` number, `leviathan_catch_miss` flag, and `lure_consumed` flag.

## Rank System

40 ranks across 8 tiers with increasing fish-per-rank requirements:

| Tier | Ranks | Fish/Rank | Total Fish | Notes |
|------|-------|-----------|------------|-------|
| Novice | 1-5 | 100 | 500 | |
| Apprentice | 6-10 | 200 | 1,000 | |
| Journeyman | 11-15 | 400 | 2,000 | |
| Expert | 16-20 | 800 | 4,000 | |
| Master | 21-25 | 1,500 | 7,500 | |
| Grandmaster | 26-30 | 2,000 | 10,000 | Base max without Haven |
| Mythic | 31-35 | 4k-25k | 61,000 | Requires Fishing Dock T4 |
| Transcendent | 36-40 | 40k-160k | 365,000 | Rank 40 is the last one and needs no fish; Storm Leviathan at rank 40 |

Cumulative: 23,000 fish to reach rank 30 (25,000 to reach 31); 451,000 fish to reach rank 40. `fish_required_for_rank()` also returns 250,000 for rank 40, which is never needed.

## Rarity System

Base catch chances (adjusted by rank):
- Common: 60%, Uncommon: 25%, Rare: 10%, Epic: 4%, Legendary: 1%
- At ranks 6, 11, 16, 21, 26, 31, and 36: -2% Common, +1% Uncommon, +0.5% Rare, +0.3% Epic, +0.2% Legendary
- Common floor: 10% minimum (no rank gets near it: rank 40 has 46% Common)

XP rewards by rarity:
- Common: 50-100, Uncommon: 150-250, Rare: 400-600, Epic: 1,000-1,500, Legendary: 3,000-5,000

## Item Drops from Fishing

Drop chance by fish rarity (checked per catch):
- Common/Uncommon: 5%, Rare: 15%, Epic: 35%, Legendary: 75%

Fish rarity maps to item rarity: Common->Common, Uncommon->Magic, Rare->Rare, Epic->Epic, Legendary->Legendary. Item level based on current zone (`ilvl_for_zone(zone_id)`).

`tick_fishing_with_haven_result()` returns a found item as a message of the kind `FishingMessageKind::Item`, and `process_fishing_tick()` equips or salvages it like any other drop. `session.items_found` is only a record that nothing in the game reads.

## Fishing Tick Flow

`tick_fishing_with_haven_result()` drives per-tick processing:

1. Take ownership of `state.active_fishing` (early return if None)
2. Decrement `ticks_remaining`
3. On timer reaching 0, process phase transition:
   - **Casting -> Waiting**: Roll waiting ticks (with timer reductions)
   - **Waiting -> Reeling**: Roll reeling ticks (with timer reductions)
   - **Reeling -> Catch**: Check double fish (Haven). Then for each fish: roll rarity, generate fish (with Leviathan check), award XP (with prestige multiplier), check item drop, add to session. If all fish caught, end session. Otherwise, start Casting again (with timer reductions).
4. Put session back into `state.active_fishing`

Timer reductions are Garden plus fishing-speed sigils first, then the god item's, each rounded down to a whole tick (at least 1). The first cast of a session is rolled in `generate_fishing_session()`, so nothing shortens it.

## Storm Leviathan Hunt

Progressive 10-encounter hunt, only available at rank 40 on legendary fish catches:

1. Each legendary catch at rank 40+ rolls against a narrative encounter chance sequence:
   - Encounters 1-10: 5%, 3%, 4%, 5%, 4%, 3%, 2%, 1.5%, 1%, 0.8% (not monotonically decreasing — mirrors narrative arc)
2. On encounter: Leviathan escapes, encounter counter increments, and the hero still lands an ordinary legendary fish
3. After 10 encounters: 25% catch chance per legendary fish (a failed roll lands an ordinary one)
4. Catching awards 10,000-15,000 XP (times the prestige multiplier) and enables Stormbreaker forging at Storm Forge. The counter stays at 10, so the same hero can catch it again

**Storm Lure**: A Stormglass consumable (50,000 SG) that raises the odds of a Leviathan encounter; it does not guarantee one. While `storm_lure_active` is true, `lure_tracking_bonus + lure_miss_ramp` is added to the encounter chance. The lure is consumed when an encounter fires; a legendary catch without one leaves it active and adds to `lure_miss_ramp`. An encounter without a lure adds nothing to `lure_tracking_bonus`, so a hero's first lure starts at +0%. The Stormglass Exchange stops selling it after 10 encounters, because its job is to bring the Leviathan to the hero (#834). A lure bought before that limit existed can still be active in the catch phase, where it adds the same bonus to the catch chance.

**Full path**: Max fishing rank (40) -> catch legendary fish -> 10 Leviathan encounters -> catch Leviathan -> build Storm Forge in Haven -> forge Stormbreaker -> fight Zone 10 final boss.

## Key Functions

### generation.rs
- `roll_fish_rarity(rank, rng) -> FishRarity` -- Rank-adjusted rarity roll
- `generate_fish(rarity, rng) -> CaughtFish` -- Random fish name + XP for rarity
- `generate_fish_with_rank(rarity, rank, leviathan_encounters, lure_encounter_bonus, lure_catch_bonus, rng) -> (CaughtFish, LeviathanResult)` -- Fish generation with Leviathan hunt logic
- `is_storm_leviathan(fish) -> bool` -- Check if catch is the Storm Leviathan
- `generate_fishing_session(rng) -> FishingSession` -- New session (random spot, 3-8 fish, Casting phase)
- `roll_casting_ticks(rng)`, `roll_waiting_ticks(rng)`, `roll_reeling_ticks(rng)` -- Phase duration rolls

### logic.rs
- `tick_fishing_with_haven_result(state, rng, haven, god_item_fishing_reduction_percent) -> FishingTickResult` -- Main tick processor, the only one the game calls
- `tick_fishing_with_haven(state, rng, haven) -> Vec<String>` -- Returns messages only; only tests use it
- `tick_fishing(state, rng) -> Vec<String>` -- Wrapper without Haven bonuses; only tests use it

### discovery.rs
- `try_discover_fishing(state, rng) -> Option<String>` -- 5% chance to discover a spot after an ordinary kill (blocked by active fishing/dungeon; boss kills don't roll)

### rank.rs
- `get_max_fishing_rank(fishing_rank_bonus) -> u32` -- Base 30 + bonus, capped at 40
- `rank_limit_hint(rank, max_rank) -> Option<String>` -- What raises the limit, for a hero who has reached it; the fishing header shows it in place of the progress
- `check_rank_up_with_max(fishing_state, max_rank) -> Option<String>` -- Rank-up check with configurable cap
- `check_rank_up(fishing_state) -> Option<String>` -- Rank-up check with cap 40; only tests use it

### drops.rs
- `try_fishing_item_drop(rarity, zone_id, rng) -> Option<Item>` -- Item drop roll based on fish rarity

## Integration Points

- **Core** (`core/tick_stages.rs`): `process_fishing_tick()` calls `tick_fishing_with_haven_result()` each tick, goes through its messages by kind, and processes rank-ups and Leviathan events; `process_discoveries()` handles discovery via `try_discover_fishing()`
- **Core** (`core/constants.rs`): `FISHING_DISCOVERY_CHANCE` (0.05), `BASE_MAX_FISHING_RANK` (30), `MAX_FISHING_RANK` (40), session size, item drop chances
- **Core** (`core/game_state.rs`): Owns `active_fishing: Option<FishingSession>` and `fishing: FishingState`
- **Character** (`character/tiers.rs`, re-exported via `character/prestige.rs`): Prestige multiplier applied to fish XP rewards
- **Items** (`items/generation.rs`, `items/drops.rs`): Item generation for fishing item drops
- **Haven** (`haven/bonus.rs`, `haven/room_defs.rs`): Garden (timer reduction), Fishing Dock (double fish, max rank bonus), Storm Forge (Stormbreaker)
- **Stormglass** (`stormglass/sigils.rs`, `input/stormglass_input.rs`): Fishing-speed sigils, buying a Storm Lure
- **Challenges** (`challenges/mod.rs`): Some wins add fishing ranks, up to the hero's own maximum, and pay Stormglass for each rank over it. The input handler passes it in from `get_max_fishing_rank()`
- **Achievements**: Tracks fishing rank milestones, fish caught, Leviathan catch
- **UI** (`ui/fishing_scene.rs`): Fishing session display with phase indicator
- **Debug** (`utils/debug_menu.rs`): Can trigger fishing sessions for testing

## Extending the Fishing System

**Adding a new fish rarity**: Update `FishRarity` enum, add name array in `generation.rs`, add XP range to `XP_REWARDS`, add base chance to `BASE_CHANCES` and rank bonus to `RANK_BONUS_PER_5`, add a drop chance constant in `core/constants.rs` and its mapping in `drops.rs`, and add its name to the catch message in `logic.rs` and to `process_fishing_tick()`, which maps it to an item rarity.

**Adding a new Haven bonus**: Add field to `HavenFishingBonuses`, fill it in `process_fishing_tick()`, use it in `tick_fishing_with_haven_result()`, define the room in `haven/room_defs.rs` and its bonus in `haven/bonus.rs`.

**Adding a new fishing phase**: Add variant to `FishingPhase`, add timing constants, handle transitions in `tick_fishing_with_haven_result()` match block.
