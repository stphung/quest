# Ascension System

Per-character combat power multiplier purchased with prestige ranks, gated by Deep layer milestones (I-VI) or Loom Woven Pattern counts (VII-X). Each Ascension level doubles all combat stats (damage, defense, HP) for levels I-VI, with diminishing returns at VII+. MAX_ASCENSION_LEVEL is 10.

## Module Structure

```
src/ascension/
├── mod.rs      # Public re-exports (can_ascend, ascend, AscendResult, helper functions)
├── types.rs    # Constants (cost table, gate table, multiplier formula), helper functions
└── logic.rs    # Eligibility checks (can_ascend), execution (ascend), AscendResult enum
```

## Key Types

### `AscendResult` (`logic.rs`)

Returned by `ascend()`:
- `Success { new_level, multiplier }` -- PR deducted, level incremented
- `InsufficientPR { needed, have }` -- not enough prestige ranks
- `DeepGateNotMet { needed_layer, current_layer }` -- Deep layer requirement not reached (levels I-VI)
- `PatternGateNotMet { needed_patterns, current_patterns }` -- Woven Pattern requirement not reached (levels VII-X)
- `MaxLevelReached` -- already at `MAX_ASCENSION_LEVEL` (10)

## Key Functions

### `types.rs`

- `ascension_cost(level) -> u32` -- PR cost to reach the given level
- `ascension_deep_gate(level) -> Option<u32>` -- Deep layer requirement (None for levels 7+)
- `ascension_pattern_gate(level) -> Option<usize>` -- Woven Pattern requirement for levels 7-10 (None for levels 1-6)
- `ascension_combat_multiplier(level) -> f64` -- Combat stat multiplier at given level
- `max_shuttle_level(ascension_level) -> u32` -- Max Loom Shuttle level in the simulator (1 for 0-VI, 3/5/7/10 for VII-X). The game never calls it: Shuttles cannot be upgraded there

### `logic.rs`

- `can_ascend(ascension_level, prestige_rank, deepest_layer, completed_patterns) -> bool` -- Check eligibility for next level
- `ascend(state, deepest_layer, completed_patterns) -> AscendResult` -- Execute Ascension: validate, deduct PR, increment level

## Ascension Table

| Level | Deep Gate | PR Cost | Cumulative Mult |
|-------|-----------|---------|-----------------|
| I | Layer 3 (Shallows) | 35 PR | 2x |
| II | Layer 7 (Warrens) | 65 PR | 4x |
| III | Layer 12 (Hollows) | 120 PR | 8x |
| IV | Layer 18 (Sunken Reach) | 200 PR | 16x |
| V | Layer 25 (Abyss) | 325 PR | 32x |
| VI | Layer 30 (Gateway) | 500 PR | 64x |
| VII | 8 Patterns | 1,500 PR | 96x |
| VIII | 16 Patterns | 4,000 PR | 144x |
| IX | 22 Patterns | 8,000 PR | 216x |
| X | 28 Patterns | 15,000 PR | 324x |

Total PR for I-VI: 1,245 PR. Total for all ten: 29,745 PR. The Deep layer and the pattern count are account-wide; the level and the PR are per hero.

## Formulas

- **Cost**: Levels 1-6 from lookup table `[35, 65, 120, 200, 325, 500]`; levels 7-10 from `[1500, 4000, 8000, 15000]`
- **Deep gate**: Levels 1-6 from lookup table `[3, 7, 12, 18, 25, 30]`; levels 7+ = no Deep gate
- **Pattern gate**: Levels 7-10 require `[8, 16, 22, 28]` completed Woven Patterns; levels 1-6 = no pattern gate
- **Multiplier**: Levels 1-6 = `2^level`; levels 7+ = `64 * 1.5^(level - 6)`
- **Shuttle level cap** (simulator only): Asc 0-VI = 1, VII = 3, VIII = 5, IX = 7, X = 10

## Persistence

- `ascension_level: u32` stored on `GameState` (per-character save) with `#[serde(default)]`
- New characters start at level 0 (1.0x multiplier)
- Ascension level survives prestige (PR spent is gone but level remains)

## Integration Points

- **Input** (`input/mod.rs`): `U` opens the dialog once the Deep is discovered and the hero has ascended before or the account has reached Layer 3. `Y` calls `ascend()`; on success it writes the log line and ticker entry, unlocks the achievement, re-syncs Loom zone unlocks, closes the dialog, and asks for a save with a Time Vault snapshot. Any other `AscendResult` does nothing: the dialog already shows which requirement is missing
- **Combat** (`combat/events.rs`): `CombatBonuses::ascension_multiplier` field applied to player damage (`combat/player_attack.rs`) and defense (`combat/enemy_attack.rs`)
- **Core** (`core/tick.rs`): Computes the multiplier once per tick from `ascension_combat_multiplier(state.ascension_level)`
- **Core** (`core/tick_stages.rs`): `run_combat()` puts it into `CombatBonuses`; `sync_derived_stats()` applies it to player max HP, after the flat prestige HP and before the sigil HP bonus
- **Core** (`core/tick_types.rs`): `TickEvent::Ascended { level: u32 }` variant; handled in `tick_events.rs` but never emitted
- **Core** (`core/game_state.rs`): `ascension_level` field on `GameState`
- **Deep** (`deep/types.rs`): Deep layer milestones gate Ascension availability (account-level check)
- **Achievements** (`achievements/handlers.rs`): `on_ascended(level)` unlocks `AscensionI` through `AscensionX` (one achievement per level, I-X)
- **UI** (`ui/ascension_scene.rs`): The Ascension dialog: current and next tier, cost, and gate, each marked met or not met
- **UI** (`ui/stats_panel.rs`): Shows "✦ Ascension {roman} — ×{mult} power" alongside prestige info when level > 0 (`stats_prestige.rs` only supplies the `to_roman()` helper used in the format string)
- **Loom** (`loom/`): `completed_pattern_count()` provides pattern gate checks for VII-X. Shuttles stay at level 1 in the game at every tier (see `src/loom/AGENTS.md`'s "Shuttle Upgrades" section)
- **Zones** (`zones/access.rs`): VII, VIII, IX, and X are one of the gates of Loom Zones 35-38, 39-42, 43-46, and 47-50
- **Vessel** (`vessel/mod.rs`): Ascension X is one of the launch conditions
