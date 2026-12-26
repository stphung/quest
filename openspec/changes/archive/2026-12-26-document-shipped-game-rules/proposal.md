## Why

Recent fixes changed how Quest handles very large ranks and how it reports fights and challenge results. Several examples also promise outcomes that depend on conditions they omit.

## What changes

- Record the rules for large values, timestamps, damage estimates and challenge results.
- Check the current specs against the game and its regression tests. Correct stale examples and cross-references in the capabilities that own them.
- Keep intended rules where the game still falls short. Describe each observed discrepancy next to its rule.
- Link related capabilities and bring the specs within the length limit used by strict validation.

## Non-goals

Leave the game, save files, balance and pacing unchanged. Keep Act 2 disabled by default and preserve the history of earlier designs.

## Capabilities

### New capabilities

None.

### Modified capabilities

- `character-progression` specifies the range of ranks, levels and attributes.
- `persistence` specifies how saves preserve the same instant across time zones.
- `terminal-interface` explains the damage estimate shown in a fight.
- `challenges` distinguishes a forfeit from an ordinary loss and describes the reward shown on a win.

### Review of existing rules

The review also covers the other 21 capabilities. Corrections to existing rules, tables and examples go directly into the current specs.

- `game-loop`, `combat`, `zones` and `character-roster` cover the order of play, timing, progression gates and hero selection.
- `items`, `enhancement`, `god-items`, `dungeon`, `fishing` and `achievements` cover loot, permanent upgrades, activities and rewards.
- `haven`, `stormglass`, `deep`, `power-cores`, `ascension`, `loom` and `vessel-act2` cover spending, shared unlocks, timers and crossings.
- `time-vault`, `self-update`, `diagnostics` and `balance-verification` cover history, cloud sync, release handling, debug tools and simulations.

## Impact

The additions document existing behavior. Corrections to the descriptions of other systems stay with the original requirements. No player needs to migrate a save or change how they play.
