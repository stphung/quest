# Item System

Diablo-style procedural item system with 7 equipment slots, 6 rarity tiers (including God/Mythic for god items), attribute bonuses, affixes, and smart auto-equip.

## Module Structure

```
src/items/
├── mod.rs         # Public re-exports
├── types.rs       # Core data structures (Item, EquipmentSlot, Rarity, AffixType, Affix)
├── equipment.rs   # Equipment container with slot management and iteration
├── generation.rs  # Rarity-based item generation (attributes + affixes)
├── drops.rs       # Drop rate calculation and item rolling
├── names.rs       # Procedural name generation with prefixes/suffixes
└── scoring.rs     # Item power formula and auto-equip
```

## Key Types

### `Item` (`types.rs`)
```rust
pub struct Item {
    pub slot: EquipmentSlot,
    pub rarity: Rarity,
    pub ilvl: u32,                     // Item level (zone_id × 10)
    pub tier: u8,                      // Quality tier (T0-T9), rolled on exponential curve
    pub base_name: String,
    pub display_name: String,
    pub attributes: AttributeBonuses,  // STR, DEX, CON, INT, WIS, CHA
    pub affixes: Vec<Affix>,
    pub god_item_id: Option<GodItemId>, // Set for god items (Asprika, Sleipnir, Megingjord)
}
```

### Enums
- **`EquipmentSlot`**: Weapon, Armor, Helmet, Gloves, Boots, Amulet, Ring
- **`Rarity`**: Common(0), Magic(1), Rare(2), Epic(3), Legendary(4), Mythic(5) — ordered for comparison. Mythic displays as "God" and is used exclusively for god items
- **`AffixType`**: DamagePercent, CritChance, CritMultiplier, AttackSpeed, HPBonus, DamageReduction, HPRegen, DamageReflection, XPGain, Unknown (`#[serde(other)]` fallback for removed variants like DropRate/PrestigeBonus/OfflineRate — ignored at runtime)

## Item Generation Pipeline

Items come from four places. Kills use the two functions below. Dungeon Treasure rooms (`dungeon/rewards.rs`) and fish catches (`fishing/drops.rs`) pick the rarity themselves and call the generator directly.

### Mob Drops (`try_drop_from_mob`)
Also used for dungeon Combat rooms. Dungeon Elites and dungeon bosses drop nothing.

1. **Drop roll**: 15% base + 1% per prestige rank (capped at 25%). Trophy Hall and Drop Rate sigil bonuses are added together and applied multiplicatively on top of that, without a cap of their own: 28.75% with the Trophy Hall, 31.25% with a full sigil too (`mob_drop_chance`)
2. **Rarity roll** (`roll_rarity_for_mob`): 60% Common, 28% Magic, 10% Rare, 2% Epic. **No Legendaries from mobs.** Prestige (+0.5%/rank, max 10%, cap at P20) shifts Common downward. Workshop bonus is multiplicative on non-Common rates (max +25%).
3. **Item generation**: `generate_item_with_rng(slot, rarity, ilvl, rng)` with ilvl = zone_id × 10
4. **Name generation** and **auto-equip** as below

### Boss Drops (`try_drop_from_boss`)
1. **Always drops** — guaranteed item on boss kill
2. **No Haven/sigil/prestige bonuses** — fixed rarity tables
3. **Normal boss** (including Zones 11 to 50): 40% Magic, 35% Rare, 23% Epic, 2% Legendary
4. **Any boss in Zone 10**: 20% Magic, 40% Rare, 35% Epic, 5% Legendary
5. **No Common drops** from bosses

### Shared Steps
- **Item generation** (`generation.rs`): `generate_item_with_rng()` creates Item with ilvl-scaled and tier-scaled attributes and affixes. Tier is rolled via `roll_tier()` on an exponential drop curve (T0 38% to T9 0.1%).
- **Name generation** (`names.rs`): Procedural name from the slot, the rarity, and the first affix
- **Auto-equip** (`scoring.rs`): `auto_equip_if_better()` compares intrinsic `power()` against current equipment, and refuses an upgrade that weakens the hero

## Item Level (ilvl) and Tier Scaling

Items scale with two independent multipliers:

**ilvl multiplier** (zone-based): `1.0 + (ilvl - 10) / 30.0`
- ilvl 10 (Zone 1): 1.0x, ilvl 50 (Zone 5): 2.33x, ilvl 100 (Zone 10): 4.0x, ilvl 500 (Zone 50): 17.33x

**Tier multiplier** (quality roll): T0 = 0.40x through T9 = 1.00x

**Effective multiplier**: `ilvl_multiplier × tier_multiplier`

| Tier | Drop Rate | Multiplier |
|------|-----------|-----------|
| T0 | 38.0% | 0.40x |
| T1 | 24.0% | 0.47x |
| T2 | 15.0% | 0.54x |
| T3 | 10.0% | 0.61x |
| T4 | 6.0% | 0.68x |
| T5 | 3.5% | 0.74x |
| T6 | 2.0% | 0.80x |
| T7 | 1.0% | 0.86x |
| T8 | 0.4% | 0.93x |
| T9 | 0.1% | 1.00x |

Both attribute values and affix values are multiplied by the combined multiplier. Attributes round to whole numbers, at least 1. Affixes round to whole numbers (crit multiplier to two decimals) with no minimum, so a weak one can be 0. God items always receive T9. Legacy saves default to T1.

## Generation Rules by Rarity

Base attribute ranges at ilvl 10 (scaled by `ilvl_multiplier × tier_multiplier`):

| Rarity    | Base Attr Range | Affixes | At ilvl 10 T9 | At ilvl 100 T9 (4.0x) | At ilvl 100 T0 (1.6x) |
|-----------|----------------|---------|--------------|----------------------|----------------------|
| Common    | 1              | 0       | 1-3 total    | 4-12 total           | 2-6 total            |
| Magic     | 1-2            | 1       | 1-6 total    | 4-24 total           | 2-9 total            |
| Rare      | 2-3            | 2-3     | 2-9 total    | 8-36 total           | 3-15 total           |
| Epic      | 3-4            | 3-4     | 3-12 total   | 12-48 total          | 5-18 total           |
| Legendary | 4-6            | 4-5     | 4-18 total   | 16-72 total          | 6-30 total           |

## What Affixes Do

`character/calculation.rs` turns affixes into `DerivedStats`. "Apply the stats of equipped items" in `openspec/specs/items/spec.md` has the full table. Three of them don't do what their names suggest:

- **`XPGain`**, and WIS and CHA on items, raise the XP from kills and from time away, through `DerivedStats::xp_multiplier` and `charisma_modifier`. The XP Gain of all items adds up. None of the three raises fish, dungeon-boss-bonus, or challenge XP
- **`CritMultiplier`** is not a percentage: a roll of 1.40 makes 2.0x into 3.40x. Saves from before items had levels hold it in percent, and `Equipment::upgrade_old_items()` converts those on load
- **`DamageReduction`** raises the defense from DEX. It doesn't reduce the damage taken by a percentage

## Intrinsic Power Score (`types.rs` + `scoring.rs`)

Every item has a `power()` method that returns an intrinsic power score (displayed as ⚡ in cyan). This score is **character-independent** — the same item always produces the same power number regardless of who equips it.

```
power = rarity_base × ilvl_multiplier × tier_multiplier × (1 + 0.25 × roll_quality)
```

- **`rarity_base`**: Common 10, Magic 20, Rare 35, Epic 55, Legendary 80, Mythic 120 (`ITEM_POWER_*` in `core/constants.rs`)
- **`roll_quality`** (0–1): the attribute total and each affix, each divided by the best roll the generator could have made at that rarity, ilvl and tier, averaged over every roll the rarity can have. A missing affix counts as 0, so gaining an affix never lowers power

All affix types count equally: a 98% HP roll is worth as much as a 98% damage roll. Luck moves power by at most 1.25x, so the worst T9 still matches the best T6 of the same rarity and ilvl. Raising `ITEM_POWER_ROLL_BONUS` above 0.25 breaks that.

**Roll ranges are shared.** `generation.rs` holds the only copy (`attribute_base_range`, `affix_count_range`, `affix_base_range`, plus the scaling helpers). The generator rolls within them and `max_*` functions derive the best roll for scoring, so changing a range updates both.

**God items are pinned to the top** (`power_scale()`): their base uses the last zone's ilvl (500) and T9, whatever the item carries, and the passive counts as an extra oversized affix. Asprika scores 2304, Megingjord 2564, Sleipnir 2600; the best possible drop scores 1733.

**Odd items stay in range**: each ordinary roll is clamped to 0–1, unknown affixes add nothing, and ilvl above 500 scores as 500.

Power score is shown in the equipment panel, the Vault screen and the scrolling loot ticker. No screen shows an item's attributes or affixes: `stat_summary()` only fills fields that nothing displays.

## Auto-Equip (`scoring.rs`)

Auto-equip uses the intrinsic `power()` score to decide whether a new item replaces the current one. If the new item has strictly higher power and doesn't make the hero weaker, it replaces the equipped item and marks the hero's derived stats for a refresh on the next tick. Equal power keeps the incumbent.

"Weaker" is `fight_strength()` (`core/power_rating.rs`): average damage over time × max HP, with the hero's bonuses and Soulforge levels. Power counts every roll alike, so without this check an upgrade could cost most of the damage and leave a hero stuck. Empty slots and God items skip it. An affix that should count here must be read in `fight_strength()` too.

**God item protection**: God (Mythic) items are never auto-replaced by lower rarity items.

## Mob Drop Rate Formula

```
base_chance = ITEM_DROP_BASE_CHANCE + (prestige_rank * ITEM_DROP_PRESTIGE_BONUS)
drop_chance = min(base_chance * (1.0 + (trophy_hall + drop_rate_sigils)/100), ITEM_DROP_MAX_CHANCE)
```

Constants from `core/constants.rs`: 15% base, +1% per prestige rank, capped at 25% before bonuses.

## Haven Integration

Two Haven rooms affect mob drops (boss drops are not affected):
- **Trophy Hall**: Increases drop rate percentage (applied multiplicatively to base chance)
- **Workshop**: Multiplicative bonus on non-Common rarity rates (e.g. T3 = ×1.25 on Magic/Rare/Epic). Max 25% bonus. Also applies to dungeon Treasure rooms

Both bonuses are passed as parameters to `try_drop_from_mob()`. `compute_merged_bonuses()` in `core/tick_stages.rs` adds the Drop Rate sigils to the Trophy Hall bonus before that.

## Fishing Item Drops

Fish catches can also drop items based on fish rarity:
- Common/Uncommon: 5% drop chance
- Rare: 15% drop chance
- Epic: 35% drop chance
- Legendary: 75% drop chance

Item rarity matches the fish rarity. Item ilvl is based on the current zone. `process_fishing_tick()` equips or salvages the find like any other drop, and announces it by name only.

## Adding a New Affix Type

1. Add variant to `AffixType` enum in `types.rs`
2. Add its ranges to `affix_base_range()` in `generation.rs`; the power score picks them up from there. Add it to the pool in `generate_affixes()`, or it never rolls
3. Add its prefix and suffix in `names.rs`
4. Apply the affix effect in `character/calculation.rs`. If it needs a new `DerivedStats` field, read that field where it acts (for example in `combat/player_attack.rs`), or the affix does nothing

## Adding a New Equipment Slot

1. Add variant to `EquipmentSlot` enum in `types.rs`
2. Add slot field (with `#[serde(default)]`) and accessor in `equipment.rs` `Equipment` struct
3. Update `equipment.rs` iteration to include the new slot
4. Add name generation tables for the slot in `names.rs`
5. Add it to `roll_random_slot()` and `NUM_EQUIPMENT_SLOTS`, so it can drop
6. Update every fixed list of seven slots: `character/calculation.rs`, `main_helpers/soulforge.rs`, `input/prestige_input.rs`, `ui/stats_equipment.rs`, `ui/soulforge_slots.rs`, `ui/haven_scene.rs`
7. Grow `EnhancementProgress::levels` with a migration. An `enhancement.json` with seven levels doesn't fit a longer array, and `load_enhancement()` then starts over without a warning
