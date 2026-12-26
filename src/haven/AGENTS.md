# Haven System

Account-level base building that persists across all prestige resets and benefits every character.

## Module Structure

```
src/haven/
├── mod.rs       # Public re-exports
├── types.rs     # Haven struct, upgrade tiers (room defs and bonuses extracted)
├── room_defs.rs # HavenRoomId enum (14 variants), room metadata, skill tree, tier costs
├── bonus.rs     # HavenBonusType, HavenBonus, HavenBonuses, compute_bonuses(), haven_discovery_chance()
└── logic.rs     # Room construction, upgrades, prestige rank cost system
```

## Key Concepts

### Account-Level Persistence
Haven is **not** tied to a single character. It persists across:
- Prestige resets (never lost)
- Character switches (shared across all characters)
- Stored in `~/.quest/haven.json`

### Discovery
Haven is discovered randomly at P10+. Base discovery chance: `0.000014 + (prestige_rank - 10) × 0.000007` per tick. There is no roll in a dungeon, while fishing or in a minigame.

### Room Skill Tree
The Haven consists of 14 rooms organized in a two-branch skill tree: a **combat branch** (Armory side: damage, XP, drops, crit, HP regen speed, double strike) and a **QoL branch** (Bedroom side: HP regen delay, fishing, discovery, rarity, item preservation). The branches converge at 3 capstones: **War Room** (combat cap), **Vault** (QoL cap), and **Storm Forge** (ultimate, requires both). Each room has upgrade tiers (most have 3 tiers, exceptions noted). Rooms require parent rooms at T1+ to unlock. Capstones require both parents.

```
                    Hearthstone (root)
                   /              \
            Armory                 Bedroom
           /      \               /      \
   TrainingYard  TrophyHall   Garden    Library
        |            |          |          |
    Watchtower  AlchemyLab  FishingDock  Workshop
         \         /           \          /
          War Room              Vault
               \               /
              Storm Forge (ultimate)
```

### Room Bonuses

| Room | Bonus Type | T1 | T2 | T3 | T4 | Max Tier |
|------|-----------|-----|-----|-----|-----|----------|
| Hearthstone | Offline XP | +25% | +50% | +100% | — | 3 |
| Armory | Damage | +5% | +10% | +25% | — | 3 |
| Training Yard | XP Gain (kills only, shown as "Kill XP") | +5% | +10% | +30% | — | 3 |
| Trophy Hall | Drop Rate | +5% | +10% | +15% | — | 3 |
| Watchtower | Crit Chance | +5% | +10% | +20% | — | 3 |
| Alchemy Lab | HP Regen Speed | +25% | +50% | +100% | — | 3 |
| War Room | Double Strike | +10% | +20% | +35% | — | 3 |
| Bedroom | Regen Delay Reduction | -15% | -30% | -50% | — | 3 |
| Garden | Fishing Timer Reduction | -10% | -20% | -40% | — | 3 |
| Library | Challenge Discovery | +20% | +30% | +50% | — | 3 |
| Fishing Dock | Double Fish (the second fish counts toward the spot's total) | +25% | +50% | +100% | +100%, and +10 Max Rank | 4 |
| Workshop | Item Rarity | +10% | +15% | +25% | — | 3 |
| Vault | Items Preserved | 1 | 3 | 5 | — | 3 |
| Storm Forge | Stormbreaker forging | enabled | — | — | — | 1 |

### Prestige Rank Costs

Costs scale with tree depth:

| Depth | Rooms | T1 | T2 | T3 |
|-------|-------|-----|-----|-----|
| 0 | Hearthstone | 1 | 2 | 3 |
| 1 | Armory, Bedroom | 1 | 3 | 5 |
| 2-3 | Mid-tree rooms | 2 | 4 | 6 |
| 4 | War Room, Vault | 3 | 5 | 7 |

Special: Fishing Dock T4 costs 10 PR. Storm Forge (single tier) costs 25 PR.

## Storm Forge

The ultimate Haven room, requiring both capstones (War Room + Vault) to unlock:
- Single tier, costs 25 prestige ranks
- Enables forging the Stormbreaker, which is an account achievement (`TheStormbreaker`), not an item, so it is forged once
- Forging (`can_forge_stormbreaker()`) requires both catching the Storm
  Leviathan (tracked via achievements) and Prestige Rank 25+
  (`STORMBREAKER_PRESTIGE_REQUIREMENT`)
- Forging spends 25 more prestige ranks from the hero in play. That cost is a
  literal in `input/haven_input.rs`, separate from the constant
- Stormbreaker is required to defeat Zone 10's final boss

## Integration Points

Haven bonuses are consumed by other systems via parameter passing:

- **Items** (`items/drops.rs`): `try_drop_from_mob(state, zone_id, drop_bonus, rarity_bonus, rng)` — Trophy Hall and Workshop bonuses (mob drops, not boss drops). The Trophy Hall counts on top of the 25% at which the prestige bonus stops
- **Dungeon** (`dungeon/rewards.rs`): `on_treasure_room_entered()` applies the Workshop bonus to treasure room items
- **Challenges** (`challenges/menu.rs`): Library discovery rate boost
- **Combat** (`core/tick_stages.rs`): Builds the unified `CombatBonuses` struct each tick from the Armory, Training Yard, Watchtower, War Room, Bedroom and Alchemy Lab bonuses, adding the matching sigils. `combat/player_attack.rs` applies damage, crit and double strike, and `combat/regen.rs` applies the Bedroom and Alchemy Lab, which shorten the recovery after a kill. `core/power_rating.rs` uses the same bonuses only for the power number shown to the player
- **XP** (`core/xp.rs`): `combat_kill_xp()` applies the Training Yard XP multiplier
- **Fishing** (`fishing/logic.rs`): `HavenFishingBonuses` struct with Garden timer reduction, Fishing Dock double fish chance, max rank bonus
- **Offline** (`core/offline.rs`): `calculate_offline_xp()` applies the Hearthstone offline XP bonus
- **UI** (`ui/haven_scene.rs`, `ui/haven_tree.rs`, `ui/haven_details.rs`): Haven overlay for building/upgrading, its room list and its room details
- **Input** (`input/types.rs`, `input/haven_input.rs`): `HavenUiState` is defined in `input/types.rs` and consumed by the overlay input handler in `input/haven_input.rs`

## Haven UI

Haven is displayed as an overlay (not a separate screen):
- Opened with [H] from the game screen, once discovered. The hero list has no key for it
- Shows room list with current tier, cost, and bonus description
- Build/Upgrade confirmation dialog
- The game keeps running behind it

## Adding a New Haven Room

1. Add `HavenRoomId` variant in `room_defs.rs`
2. Add to `HavenRoomId::ALL` array in `room_defs.rs`
3. Implement `name()`, `description()`, `parents()`, `children()`, `depth()`, `max_tier()` matches in `room_defs.rs`
4. Add tier costs in `tier_cost()` function in `room_defs.rs`
5. Add bonus definition in `bonus()` match in `bonus.rs`
6. Add `HavenBonusType` variant if new bonus type in `bonus.rs`
7. Add bonus display formatting in `format_bonus()` in `bonus.rs`
8. Add bonus application logic in the consuming module
9. Pass the bonus value through the appropriate function parameters
10. Add the room's indent to the match in `ui/haven_tree.rs`, and any new bonus type to the summary bar in `ui/haven_scene.rs`
11. Consider achievement integration for building/upgrading

## Design Pattern

Haven follows a **parameter injection** pattern rather than global state:
- `compute_bonuses()` results are cached on `GameState` with the sigil bonuses. Call `state.invalidate_bonuses()` after changing a room, or the old values stay in use
- Passed as explicit parameters to functions that need them
- This keeps modules decoupled — `items/drops.rs` doesn't import `haven/`
