# Zone System

Zone and subzone progression with prestige-gated tiers, boss encounters, the Stormbreaker weapon gate, Deep-unlocked fracture zones 12-30, and Loom-unlocked zones 31-50.

## Module Structure

```
src/zones/
├── mod.rs          # Public re-exports (Zone, Subzone, ZoneProgression, BossDefeatResult, FractureRegion)
├── data.rs         # Zone/subzone definitions (50 zones), boss data, lookup functions
├── progression.rs  # Progression state, kill tracking, frontier backoff
├── advancement.rs  # advance_to_next_subzone(), advance_to_next_zone(), reset_for_prestige(); travel_to() is only used by tests
├── boss_defeat.rs  # BossDefeatResult enum, on_boss_defeated_with_cap(); on_boss_defeated() is only used by tests
├── gates.rs        # boss_weapon_blocked(), zone unlock queries; can_enter_subzone() is only used by tests
├── fracture.rs     # FractureRegion enum (RedFault, MirrorScar, BlackMouth, HollowThrone, WailingReach, OriginWound) with chapter metadata
└── access.rs       # sync_account_zone_unlocks() — account-level zone access synchronization
```

## Key Types

### `Zone` (`data.rs`)
```rust
pub struct Zone {
    pub id: u32,                        // 1-50
    pub name: &'static str,
    pub description: &'static str,      // Short flavor text (not shown in the game)
    pub subzones: Vec<Subzone>,
    pub prestige_requirement: u64,      // Minimum prestige rank to unlock
    pub min_level: u32,                 // Not used by the game
    pub max_level: u32,                 // Not used by the game
    pub requires_weapon: bool,          // Zone 10 only
    pub weapon_name: Option<&'static str>,
}
```

### `Subzone` (`data.rs`)
```rust
pub struct Subzone {
    pub id: u32,                    // 1-based within zone
    pub name: &'static str,
    pub description: &'static str,  // Short flavor text, shown in the zone panel
    pub depth: u32,                 // Same as id, used for scaling
    pub boss: SubzoneBoss,
}
```

### `SubzoneBoss` (`data.rs`)
Each subzone has a named boss. The final subzone's boss has `is_zone_boss: true`.

### `ZoneProgression` (`progression.rs`)
Serializable state tracking the player's position and progress:
- `current_zone_id` / `current_subzone_id` -- current location
- `defeated_bosses: BTreeSet<(u32, u32)>` -- (zone_id, subzone_id) pairs
- `unlocked_zones: BTreeSet<u32>` -- unlocked zones. The player still walks from zone to zone; when a boss falls, the game reads this set only for the steps 11 -> 12 and 30 -> 31, after bringing it up to date with `sync_account_zone_unlocks()`, and checks the prestige rank and Ascension level for the other steps
- `kills_in_subzone: u32` -- kill counter toward boss spawn (resets on boss defeat, boss enrage, retreat, and prestige; a single death to an ordinary enemy or a dungeon death does not reset it)
- `fighting_boss: bool` -- whether a boss fight is active
- `has_stormbreaker: bool` -- legacy flag that the game no longer reads (the achievement decides)
- `death_retreat_zone: Option<u32>` / `death_retreat_count: u32` / `frontier_cooldown_cycles: u32` -- transient (`serde(skip)`) frontier backoff state; set by `record_death_retreat()` when a death-triggered combat retreat fires (stalemate/timeout retreats don't record), cleared by any boss defeat in the recorded zone or prestige reset

### `BossDefeatResult` (`boss_defeat.rs`)
Enum returned by `on_boss_defeated_with_cap()` (and by the test-only `on_boss_defeated()`):
- **SubzoneComplete** -- advanced to next subzone
- **ZoneComplete** -- completed zone, advanced to next
- **ZoneCompleteButGated** -- zone done but next requires higher prestige (Zones 1-9 only; the player stays in the last subzone)
- **WeaponRequired** -- Zone 10 boss was killed by damage reflection without Stormbreaker; no defeat is recorded
- **StormsEnd** -- completed Zone 10, unlocks Zone 11
- **ExpanseCycle** -- completed Zone 11 cycle, loops back to subzone 1
- **FractureCycle { zone_id }** -- completed a fracture zone that is the cap zone, or whose next zone needs a higher prestige rank; loops back to subzone 1
- **LoomZoneCycle { zone_id }** -- completed a Loom zone that is the cap zone, or whose next zone needs a higher prestige rank or Ascension level; loops back to subzone 1
- **FrontierBackoff { zone_id, blocked_zone_id }** -- zone completed, but the next zone recently caused a death-loop retreat; cycles the current zone until the frontier cooldown is consumed (max `FRONTIER_BACKOFF_MAX_CYCLES` cycles, growing with repeated retreats).

### `FractureRegion` (`fracture.rs`)
Named fracture chapters, each containing 3-4 zones:
- `RedFault` (Zones 12-14, unlocked by P50 + Deep Layer 3)
- `MirrorScar` (Zones 15-17, unlocked by P75 + Deep Layer 7)
- `BlackMouth` (Zones 18-20, unlocked by P100 + Deep Layer 12)
- `HollowThrone` (Zones 21-23, unlocked by P150 + Deep Layer 18)
- `WailingReach` (Zones 24-26, unlocked by P200 + Deep Layer 25)
- `OriginWound` (Zones 27-30, unlocked by P300 + Deep Layer 30)

Methods: `start_zone_id()`, `end_zone_id()`, `unlock_layer()`, `from_layer()`, `unlock_headline()`, `unlock_atmospheric()`, `power_core_narrative()`, `unlock_log_line()`, `unlock_ticker_text()`, `ascension_narrative()` -- narrative bridge text tying the fracture to Ascension, `ascension_level_unlocked()` -- the Ascension level (I-VI) that becomes newly available at this region's unlock

## Zone Tiers and Prestige Requirements

The tier names and level ranges are design notes; the game does not use them. Loom zones (31-50) have 5 subzones each and are listed in their own section below.

| Tier | Prestige | Zones | Subzones | Level Range |
|------|----------|-------|----------|-------------|
| 1: Nature's Edge | P0 | Meadow, Dark Forest | 3 each | 1-25 |
| 2: Civilization's Remnants | P5 | Mountain Pass, Ancient Ruins | 3 each | 25-55 |
| 3: Elemental Forces | P10 | Volcanic Wastes, Frozen Tundra | 4 each | 55-85 |
| 4: Hidden Depths | P15 | Crystal Caverns, Sunken Kingdom | 4 each | 85-115 |
| 5: Ascending | P20 | Floating Isles, Storm Citadel | 4 each | 115-150 |
| Endgame | Defeat the Zone 10 boss (P25 is listed but not checked on that step) | The Expanse (Zone 11) | 4 | 150+ |
| Ch.1: The Red Fault | P50 + Deep Layer 3 | Splintered Rim, Ember Ravine, Heart of the Fault (Z12-14) | 5 each | 165-210 |
| Ch.2: The Mirror Scar | P75 + Deep Layer 7 | Shard Fields, Refraction Steps, Hall of Second Suns (Z15-17) | 5 each | 210-255 |
| Ch.3: The Black Mouth | P100 + Deep Layer 12 | Ashen Verge, Throat of the World, The Black Mouth (Z18-20) | 5 each | 255-300 |
| Ch.4: The Hollow Throne | P150 + Deep Layer 18 | Sunken Processional, The Pale Archive, The Hollow Throne (Z21-23) | 5 each | 300-345 |
| Ch.5: The Wailing Reach | P200 + Deep Layer 25 | The Stillborn Sea, Resonance Fault, The Wailing Reach (Z24-26) | 5 each | 345-390 |
| Ch.6: The Origin Wound | P300 + Deep Layer 30 | The Scar Root, Echoing Abyss, Threshold of Silence, The Origin Wound (Z27-30) | 5 each | 390+ |

## Kill Tracking and Boss Spawn

1. Each overworld mob kill calls `record_kill()`, incrementing `kills_in_subzone` (dungeon kills do not)
2. At `KILLS_FOR_BOSS` (10) kills, `fighting_boss` is set to `true`
3. The combat system spawns the subzone's named boss
4. On boss defeat, `on_boss_defeated_with_cap()` handles advancement:
   - Subzone boss: advance to next subzone
   - Zone boss (final subzone): advance to next zone (if its gates are met)
5. On a combat retreat (death to a boss, third death in a row to an ordinary enemy, or stalemate): the player moves to subzone 1 of the highest zone with a defeated boss, and `kills_in_subzone` resets to 0
6. On a boss enrage (60s): the player moves to subzone 1 of the current zone, and `kills_in_subzone` resets to 0

Helper methods:
- `should_spawn_boss()` -- check without mutating state (only used by tests)
- `kills_until_boss()` -- remaining kills needed

## Zone Advancement Flow

```
Kill 10 mobs -> Boss spawns -> Defeat boss
  |                               |
  |                     Is final subzone?
  |                     /              \
  |                   No               Yes
  |                   |                 |
  |            Next subzone     Has prestige for next zone?
  |                             /                    \
  |                           Yes                    No
  |                            |                      |
  |                      Next zone          ZoneCompleteButGated
  |                                        (stay in last subzone)
  v
Boss death, 3rd mob death in a row, or stalemate -> subzone 1 of the highest zone with a defeated boss
Boss enrage -> subzone 1 of the current zone
(both reset kills_in_subzone and fighting_boss)
```

The diagram shows Zones 1-9. Zone 10 leads to Zone 11 at any prestige rank, unless the frontier backoff holds the hero back. From Zone 11 on, a zone whose next zone is not open yet cycles back to its subzone 1 instead of returning `ZoneCompleteButGated`.

## Weapon Gate (Stormbreaker)

Zone 10 (Storm Citadel) final boss requires Stormbreaker:
- `boss_weapon_blocked(achievements)` checks `AchievementId::TheStormbreaker`
- Without the achievement, every player attack is blocked in `combat/player_attack.rs`. If damage reflection still kills the boss, `on_boss_defeated_with_cap()` returns `WeaponRequired`: the defeat is not recorded, and the player stays in the subzone with 0 kills
- The Stormbreaker path: max fishing rank -> catch Storm Leviathan (10 encounters) -> build Storm Forge in Haven -> forge Stormbreaker

## Zone 11: The Expanse

Infinite endgame zone unlocked by completing Zone 10:
- `on_boss_defeated_with_cap()` unlocks zone 11 and moves the player there, at any prestige rank. `process_zone_achievements()` in `core/tick_stages.rs` then unlocks `AchievementId::StormsEnd`, with the hero's name
- Has 4 subzones that cycle infinitely (`ExpanseCycle` result loops to subzone 1)
- `prestige_requirement: 25` -- only used by `sync_account_zone_unlocks()` (together with StormsEnd) and `reset_for_prestige()`; it does not hold back a player who completes Zone 10
- Enemy stats are static like in every other zone; they do not grow from cycle to cycle
- When fracture zones are unlocked (`fracture_zone_cap > 11`) and Zone 12 is in `unlocked_zones`, Expanse stops cycling and advances to Zone 12

## Fracture Zones 12-30

Nineteen zones across six chapters, unlocked by Deep layer breakthroughs. Enemy stats scale at 1.6x per zone from Zone 11.

**Unlock cadence:**
1. Deep Layer 3 breakthrough -> Zones 12-14 (The Red Fault), cap = 14
2. Deep Layer 7 breakthrough -> Zones 15-17 (The Mirror Scar), cap = 17
3. Deep Layer 12 breakthrough -> Zones 18-20 (The Black Mouth), cap = 20
4. Deep Layer 18 breakthrough -> Zones 21-23 (The Hollow Throne), cap = 23
5. Deep Layer 25 breakthrough -> Zones 24-26 (The Wailing Reach), cap = 26
6. Deep Layer 30 breakthrough -> Zones 27-30 (The Origin Wound), cap = 30

**Progression semantics:**
- The current cap zone cycles (returns `FractureCycle`)
- All other fracture zones advance forward when their boss is defeated, if the prestige rank is high enough for the next zone; otherwise they cycle too
- Zone 30 cycles until Zone 31 is unlocked
- Fracture zones have prestige requirements: P50 (Z12-14), P75 (Z15-17), P100 (Z18-20), P150 (Z21-23), P200 (Z24-26), P300 (Z27-30). They are enforced alongside Deep layer gates by `sync_account_zone_unlocks()`, and again by `advance_to_next_zone()` when the player walks from one fracture zone to the next

**Boss defeat with cap awareness:** `on_boss_defeated_with_cap(prestige_rank, achievements, fracture_zone_cap, loom_zone_cap, ascension_level)` is the function the game calls, from `combat/damage.rs`. `on_boss_defeated()` is the older version without caps and frontier backoff; only tests call it.

## Loom Zones 31-50

Twenty zones across five chapters, triple-gated by pattern completion, ascension level, and prestige rank. Enemy stats scale at 1.25x per zone from Zone 30 base (LOOM_ZONE_STAT_MULTIPLIER).

**Zone gating (all three must be met):**

| Chapter | Zones | Patterns | Ascension | Prestige |
|---------|-------|----------|-----------|----------|
| Ch.7: Thread Wilds | Z31-34 | 4 | — | P2,000 |
| Ch.8: Woven Frontier | Z35-38 | 8 | VII | P5,000 |
| Ch.9: The Unraveling | Z39-42 | 16 | VIII | P15,000 |
| Ch.10: Grand Design | Z43-46 | 22 | IX | P30,000 |
| Ch.11: Final Weave | Z47-50 | 28 | X | P50,000 |

**Progression semantics:**
- `LoomZoneCycle` boss defeat result: cap zone bosses cycle back to subzone 1 (same pattern as `FractureCycle`)
- Unlock function: `loom_zone_cap_for_patterns(completed_patterns: usize) -> u32`
- `required_ascension(zone_id)` (`access.rs`) is the only copy of the Ascension gates. `sync_account_zone_unlocks()`, `on_boss_defeated_with_cap()`, and the gate hint in the zone panel use it. A hero already past a gate it doesn't meet (older versions let heroes walk on) stays in its zone and cycles there until it has the Ascension level

## Zone Access Sync (`access.rs`)

`sync_account_zone_unlocks(prog, storms_end_unlocked, fracture_zone_cap, prestige_rank, loom_zone_cap, ascension_level)`:
- Called at: prestige reset (`input/prestige_input.rs`), Ascension (`input/mod.rs`), fracture region unlock (`core/tick.rs`), pattern completion (`core/tick.rs`, `core/tick_stages.rs`, and `main.rs` for patterns completed offline), when the boss of Zone 11 or 30 falls (`boss_defeat.rs`), and by debug menu actions. Not called at character load, and not when the prestige rank rises through a challenge, a Power Core, or the Loom: the call at the zone boss covers those
- If `storms_end_unlocked` and prestige rank >= P25, unlocks Zone 11
- Unlocks every zone in `12..=fracture_zone_cap` if prestige requirement met
- Unlocks every Loom zone in `31..=loom_zone_cap` if prestige and Ascension requirements met
- Never unlocks above cap, never removes earlier unlocks

## Prestige Reset

`reset_for_prestige(new_prestige_rank)`:
- Resets position to Zone 1, Subzone 1
- Clears all defeated bosses, kill tracking, and frontier backoff
- Recalculates `unlocked_zones` based on new prestige rank (zones up to 30 whose `prestige_requirement <= rank`; the caller then runs `sync_account_zone_unlocks()` for Loom zones)
- The player walks through every zone again from Zone 1. Nothing in the game calls `travel_to()`, so an unlocked zone cannot be entered directly

## Lookup Functions (`data.rs`)

- `get_all_zones()` -- returns all 50 zones (static slice, no allocation)
- `get_zone(zone_id)` -- find by ID
- `get_subzone(zone_id, subzone_id)` -- returns `(Zone, Subzone)` pair

## Integration Points

- **Combat** (`combat/damage.rs`): Calls `record_kill()` and `on_boss_defeated_with_cap()` when an enemy dies
- **Core** (`core/tick.rs`): Runs `sync_account_zone_unlocks()` after a fracture region unlock or a pattern milestone
- **Core** (`core/enemy_spawning.rs`): Enemy spawning uses the current zone/subzone and the boss flag
- **Core** (`core/game_state.rs`): `GameState` owns a `ZoneProgression` instance
- **Combat** (`combat/enemy_generation.rs`, `combat/orchestration.rs`): Enemy generation reads zone/subzone data for stat scaling and boss names; retreats and enrages move the player
- **Items** (`items/drops.rs`): Item level = `zone_id * 10` (Zone 1 = ilvl 10, Zone 10 = ilvl 100)
- **Character** (`character/prestige_actions.rs`): Prestige reset triggers `reset_for_prestige()`
- **Achievements** (`achievements/types.rs`): `TheStormbreaker` gates Zone 10 boss, `StormsEnd` unlocked on Zone 10 completion
- **Fishing** (`fishing/logic.rs`): Storm Leviathan path feeds into Stormbreaker forging
- **Haven** (`haven/types.rs`): Storm Forge room enables Stormbreaker creation
- **Ascension** (`ascension/`): Ascension multiplier provides the combat power to progress through fracture zones
- **Deep** (`deep/types.rs`): `DeepPersistent.fracture_zone_cap` and `pending_fracture_region_unlock` control zone access
- **Loom** (`loom/logic.rs`): `loom_zone_cap_for_patterns()` controls Loom Zone 31-50 access based on completed pattern count
- **UI** (`ui/stats_panel.rs`): Displays current zone/subzone names, kill progress via a `Zone {current} / {max}` gauge (colored by era: Green=Expanse, Cyan=fracture Z12-30, Magenta=Loom Z31-50), and a gate-hint row (`next_closed_gate()` and `ClosedGate::hint()` in `gates.rs`) with the first zone ahead that the rank and Ascension level held now don't open. Don't go by `unlocked_zones` for this: spending ranks closes a zone without taking it out of the set. Only Zones 12 and 31 stay open
