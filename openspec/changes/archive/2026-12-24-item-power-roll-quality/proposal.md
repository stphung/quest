# Item Power From Base and Roll Quality

GitHub issue #618, which supersedes #272 and #332.

## Why

Item power (⚡) summed raw attribute and affix values with a per-affix weight. Affix values live on very different scales, so the score mostly measured which affix types an item happened to roll: a T6 item could outscore a T9 one, and auto-equip acts on that score. God items, with fixed stats and passives the formula could not see, scored 100 while a perfect Zone 50 Legendary scored about 2,040.

## What Changes

- **Power** becomes `rarity base × ilvl multiplier × tier multiplier × (1 + 0.25 × roll quality)`. Rarity, item level and tier decide most of the score; luck adds at most 25%.
- **Roll quality** judges each roll against the best the generator could have produced for that item. The generator and the score share one set of range functions.
- **God items** are pinned to the top of the scale: base power at item level 500 and T9, with the passive counted as an oversized affix.
- **Affix power weights** are removed.
- **Vault selection screen** sizes its power column to the numbers, which are now longer.

## Non-goals

- No change to item stats, drop rates, the generator's roll sequence, or saves.
- No change to how god items are obtained (#235).
- Percentage affixes still scale without a cap at high item levels.

## Balance/progression impact

Auto-equip now prefers rarity, zone and tier over affix type, and no longer favours damage affixes. Simulated progression is unchanged in the early game and slightly faster in the endgame; see design.md.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `items`: the power score requirement is replaced.
- `god-items`: adds the rule that god items top the power scale.

## Impact

- **Code**: `src/items/generation.rs` (shared range functions), `src/items/scoring.rs` (the formula), `src/items/types.rs`, `src/god_items/types.rs` (passive as an affix), `src/core/constants.rs`, `src/ui/haven_scene.rs`.
- **Tests**: acceptance and robustness tests in `tests/item_tests/item_power_test.rs` and `src/items/scoring.rs`; UI snapshots re-blessed for the new numbers.
