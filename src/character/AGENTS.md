# Character System

Character attributes, derived stats, prestige progression, and multi-character persistence.

## Module Structure

```
src/character/
├── mod.rs              # Public re-exports
├── attributes.rs       # 6 RPG attributes and their modifiers (caps are enforced in core/xp.rs)
├── derived_stats.rs    # Combat stats calculated from attributes (re-exports from calculation.rs)
├── calculation.rs      # Derived stats calculation engine (extracted from derived_stats.rs)
├── prestige.rs         # Re-exports from combat_bonuses.rs, tiers.rs, prestige_actions.rs
├── combat_bonuses.rs   # PrestigeCombatBonuses struct and from_rank() (extracted from prestige.rs)
├── multipliers.rs      # Prestige multiplier with the CHA bonus, as shown in the stats panel
├── prestige_actions.rs # Prestige eligibility checks and execution (can_prestige, perform_prestige)
├── tiers.rs            # Prestige tier definitions, names, level requirements
├── manager.rs          # CharacterManager struct and save data types
├── persistence.rs      # Create, save, load, list, delete, rename (CharacterManager methods)
├── name_validation.rs  # Character name validation rules and sanitization
├── input.rs            # Re-exports from creation.rs, delete.rs, rename.rs, select.rs
├── creation.rs         # Character creation screen input handling
├── delete.rs           # Character delete confirmation input handling
├── rename.rs           # Character rename screen input handling
└── select.rs           # Enter on the start screen's hero list
```

## Key Types

### `Attributes` (`attributes.rs`)
Six core RPG attributes stored as `u32` values:
- **STR** (Strength): Physical damage (+2 per modifier)
- **DEX** (Dexterity): Defense and crit chance (+1% crit per modifier)
- **CON** (Constitution): Maximum HP (+10 per modifier)
- **INT** (Intelligence): Magic damage (+2 per modifier)
- **WIS** (Wisdom): XP gain (+5% per modifier)
- **CHA** (Charisma): Added to the prestige XP multiplier (+0.1 per modifier)

**Modifier formula**: `(value - 10) / 2` (integer division, can be negative for values below 10)

**Attribute caps**: `20 + (5 × prestige_rank)`. Formula in `core/game_state.rs::get_attribute_cap()`, enforced during level-up distribution in `core/xp.rs::distribute_level_up_points()`.

### `DerivedStats` (`derived_stats.rs`)
Combat stats calculated from attributes, equipment, and enhancement levels. Recalculated whenever one of them changes:
- `calculate_derived_stats(attrs, equipment, enhancement_levels: &[u8; 7])` takes per-slot enhancement levels
- Enhancement multipliers scale equipment attribute bonuses and affix values per slot
- Max HP, damage (physical + magic), defense, crit chance, crit multiplier
- `xp_multiplier` (WIS and XP affixes) is computed but nothing in the game reads it. Kill XP comes from `core::xp::xp_gain_per_tick()`, which uses the hero's own WIS and CHA, so WIS, CHA, and XP affixes on equipment have no effect on XP today

### `PrestigeTier` (`tiers.rs`)
Named tiers from Bronze through Eternal with diminishing-returns XP multipliers.

**Formula**: `multiplier = 1.0 + 0.5 × rank^0.7`
- P0: 1.0x, P1 (Bronze): 1.5x, P5: ~2.5x, P10: ~3.5x, P20: ~5.1x, P100: ~13.6x

## Character Persistence (`manager.rs` + `persistence.rs`)

Characters are saved as individual JSON files in `~/.quest/`:
- File pattern: `~/.quest/{character_name}.json`, in lower case with `_` for spaces (`sanitize_name()`)
- Auto-save every 30 seconds (driven by `main.rs` timer)
- Name validation (`name_validation.rs`): trimmed, then 1-16 characters of any alphabet (up to 32 columns wide on screen, so size name fields by width), alphanumeric + spaces/hyphens/underscores, reserved names blocked (every account file; a test finds them in the source). `create_character()` and `rename_character()` refuse a name whose file another hero already uses

`manager.rs` defines the `CharacterManager` struct, `CharacterSaveData`, `CharacterInfo`, and `CharacterHeader` types. `list_characters()` first reads `CharacterHeader` to tell heroes from account files, then loads the whole save; the header is what it shows when the full load fails. `persistence.rs` implements the file I/O methods on `CharacterManager`.

Write every save file, new ones included, with `core::save_file::write_save_file()`. It puts the whole new version in place or keeps the old one, so a crash or a full disk cannot damage the file.

### Character CRUD Operations
- Character creation flows through `creation.rs::process_creation_input()` → `GameState::new()` → `persistence.rs::create_character()`, which refuses a file name that is taken and then calls `save_character()`
- `load_character(filename)` — Loads from JSON file (`persistence.rs`)
- `save_character(state)` — Serializes GameState to JSON and sets `last_save_time` to now, from which time away counts (`persistence.rs`)
- `delete_character(filename)` — Removes the JSON file, and the hero's Act 2 files unless another hero file has the same `character_id` (`persistence.rs`)
- `rename_character(old_filename, new_name)` — Loads the hero, saves it under the new name with its old `last_save_time` (else its time away would be lost), then removes the old file if the name differs (`persistence.rs`)
- `list_characters()` — Lists all `.json` files in `~/.quest/` (`persistence.rs`), skipping account-level files without a `character_name`; marks entries `is_corrupted: true` when full load fails, and sorts results by `last_save_time` descending

## Leveling System

On level-up (handled in `core/xp.rs`):
1. +3 random attribute points distributed among STR, DEX, CON, INT, WIS, CHA
2. Points respect attribute caps (base 20 + 5 per prestige rank)
3. Derived stats are recalculated

XP curve: `100 * level^1.5` (XP needed for next level)

## Prestige Flow

1. Player must meet level threshold (`can_prestige()` in `prestige_actions.rs`)
2. Confirmation dialog shown (`ui/prestige_confirm.rs`). With a Haven Vault, the player then picks the items to keep (`input/prestige_input.rs`)
3. `perform_prestige()` resets: level → 1, XP → 0, zone → first, attributes → base, **equipment → complete wipe**, and ends any dungeon, fishing session, or minigame
4. Preserves: prestige_rank (incremented), fishing progression, Stormglass, Storm Sigils, Ascension, and everything shared by all heroes (achievements, Haven, Soulforge, Loom). `DeepState::on_prestige()` runs next and keeps the Deep's progress
5. `perform_prestige_with_vault(state, preserved_slots)` is the entry point with a Vault: it keeps the picked equipment slots (the Vault tier limits how many) instead of wiping them
6. New attribute cap = 20 + (5 * new_prestige_rank)

## Input Handling (`input.rs`, `creation.rs`, `delete.rs`, `rename.rs`, `select.rs`)

Each character management screen has its own module with input enum, result enum, and process function. `input.rs` re-exports all types for backward compatibility.

- `select.rs` — `SelectInput`/`SelectResult`. The start screen (`main_helpers/update.rs`) sends only `Select` (Enter) here and handles its other keys itself; the rest is used by tests only
- `creation.rs` — `CreationInput`/`CreationResult`, name input with real-time validation
- `delete.rs` — `DeleteInput`/`DeleteResult`, requires typing exact name to confirm
- `rename.rs` — `RenameInput`/`RenameResult`, name input with real-time validation; whether the name is taken is checked on Enter

These are rendered by corresponding `ui/character_*.rs` files.

## Patterns

### Adding a New Attribute
1. Add field to `Attributes` struct in `attributes.rs`
2. Add `AttributeType` variant and update `AttributeType::all()`
3. Add derived stat calculations in `calculation.rs`
4. Update leveling distribution in `core/xp.rs`
5. Update item attribute bonuses in `items/types.rs` `AttributeBonuses`
6. Check `items/scoring.rs`: item power adds up all attributes with equal weight
7. Update UI display in `ui/stats_panel.rs`

### `PrestigeCombatBonuses` (`combat_bonuses.rs`)

Flat combat bonuses computed from prestige rank, applied during combat each tick:

```rust
#[derive(Debug, Clone, Copy, Default)]
pub struct PrestigeCombatBonuses {
    pub flat_damage: u64,    // Added after Haven % bonus, before enemy defense
    pub flat_defense: u64,   // Added to DEX-based defense
    pub crit_chance: f64,    // Added to DEX-based crit (capped at 15%)
    pub flat_hp: u64,        // Added to combat max HP (not DerivedStats)
}
```

Computed via `PrestigeCombatBonuses::from_rank(rank)` using power-law formulas from `core/constants.rs`:
- `flat_damage = floor(5.0 * rank^0.7)` -- P5: 15, P10: 25, P20: 40
- `flat_defense = floor(3.0 * rank^0.6)` -- P5: 7, P10: 11, P20: 18
- `crit_chance = min(rank * 0.5, 15.0)` -- P10: 5%, P20: 10%, P30: 15%
- `flat_hp = floor(15.0 * rank^0.6)` -- P5: 39, P10: 59, P20: 90

### Adding a New Prestige Benefit
1. Add the benefit logic in `combat_bonuses.rs` or `tiers.rs` (`prestige.rs` only re-exports)
2. Apply it during `perform_prestige()` or in derived stat calculation
3. Display it in `ui/prestige_confirm.rs` dialog
4. Describe the benefit in `openspec/specs/character-progression/spec.md`
