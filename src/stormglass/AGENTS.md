# Stormglass System

Character-level currency earned through gameplay and spent at the Stormglass Exchange overlay. Stormglass persists across prestiges but is per-character (not account-level).

## Module Structure

```
src/stormglass/
├── mod.rs       # Module declarations
├── types.rs     # Constants, ExchangePhase, ExchangeUiState, ChronoSurgeState
├── sigils.rs    # SigilEffectType (12 types), Sigil, SigilGrade, StormSigils, daily rotation
├── earning.rs   # Salvage rates by rarity, dungeon cache sizes, soulforge consolation
└── spending.rs  # Invoke Challenge generation, chrono surge costs, Storm Lure
```

## Key Concepts

### Stormglass Currency
Earned passively through gameplay:
- **Item salvage**: Item drops that are not equipped are auto-salvaged (Common/Magic 1, Rare 3, Epic 8, Legendary 25). The item a better drop replaces is lost, not salvaged
- **Dungeon treasure caches**: Found in dungeon treasure rooms (Small 5, Medium 15, Large 30, Epic 50, Legendary 75)
- **Soulforge consolation**: Failed enhancements at +5 and above award Stormglass (5-75 depending on target level)
- **Challenge rewards**: Winning any challenge awards Stormglass scaled by difficulty

A Chrono Surge earns none: any Stormglass gained during one is taken back.

### Stormglass Exchange
Overlay with four spending options:
1. **Invoke Challenge** (3,000 SG): Presents 3 random challenge types to choose from, bypassing normal discovery. Offers every type in `CHALLENGE_TABLE` that is not already pending. The pick joins the pending challenges and the challenge menu opens
2. **Chrono Surge** (500-16,000 SG): Fast-forwards game ticks with animated summary (15 min to 8 hours of gameplay)
3. **Storm Sigils**: Unlock slots, etch sigils, and reroll for persistent bonuses
4. **Storm Lure** (50,000 SG): Consumable that raises the odds of a Storm Leviathan encounter on legendary fish catches at rank 40. Requires fishing rank 40, no active lure, fewer than 10 encounters, and that the hero has not caught the Leviathan. The menu says why when it is unavailable

A purchase saves as soon as it is paid for, before any roll is shown, so closing the game can't refund it or undo a bad roll (#837). Return `InputResult::NeedsSave` from any new spending option. Chrono Surge is the exception: the main loop saves its cost with the progress it buys.

A purchase belongs to the hero that paid for it. When a cloud pull or the Time Vault replaces the hero, `cloud_ops::finish_in_game_reload()` closes the Exchange, stops a running Chrono Surge, and closes the summary of one that just ended. Otherwise the Stormglass comes back and what it paid for is free (#864). `main.rs` also closes the Exchange when a hero is loaded; the surge and its summary end with the game loop. `ExchangeUiState::close()` must clear anything a purchase puts on screen, and a new option that goes on after the Exchange closes must be stopped in `finish_in_game_reload()` too.

### Storm Sigils
Up to 5 sigil slots that provide permanent percentage-based bonuses. Character-level, persists through prestige.

**Slot unlock costs**: 25k, 50k, 100k, 200k, 400k Stormglass (exponential 2x curve)

**Etch/Reroll cost**: 25,000 Stormglass per attempt

**Daily rotation**: Each day, 5 of 12 effect types are available (deterministic via seeded RNG from the UTC day, so everyone gets the same 5). Etches and rerolls draw only from these.

**Pick-1-of-3**: Each etch/reroll generates 3 random sigils from the daily pool, and the same effect can come up more than once. The player picks one.

### Sigil Effect Types (12 total)
| Effect | Range | Sigil Name |
|--------|-------|------------|
| XpPercent | 5-25% | Sigil of Wisdom |
| DamagePercent | 3-15% | Sigil of Fury |
| DamageReductionPercent | 1-5% | Sigil of the Bulwark |
| CritChancePercent | 2-8% | Sigil of Precision |
| DropRatePercent | 2-10% | Sigil of Fortune |
| MaxHpPercent | 3-15% | Sigil of Vitality |
| FishingSpeedPercent | 5-25% | Sigil of the Tide |
| OfflineXpPercent | 5-20% | Sigil of Echoes |
| AttackSpeedPercent | 2-10% | Sigil of Swiftness |
| DoubleStrikePercent | 1-5% | Sigil of the Twin Strike |
| RegenDelayPercent | 2-10% | Sigil of Renewal |
| ChronoOverchargePercent | 5-20% | Sigil of Overcharge |

`format_value()` gives the short label with the value, `format_amount()` only the value with its sign (minus for Tide and Renewal, which shorten a time, and none for Overcharge, which is a chance). `explanation()` is a full sentence for an effect whose label needs one: only Overcharge, a chance that a Chrono Surge runs `OVERCHARGE_BONUS_PERCENT` longer.

The table shows `sigil_name()`. Any row that also shows the value uses `short_name()` ("Wisdom", "Twin Strike"), because the full name doesn't fit beside it (#852).

### Sigil Grades
Values are rolled on an exponential curve (`e^(3p) - 1`) that compresses low rolls and stretches high rolls. Grades are assigned by percentile (F- through S+), with 21 total grades across 7 letter tiers (F, E, D, C, B, A, S).

### SigilBonuses Aggregation
`SigilBonuses::compute(&StormSigils)` sums all etched sigil values by effect type into a single struct. These bonuses are injected into `CombatBonuses` (for combat effects) and other systems (fishing speed, offline XP, drop rate) via explicit parameter passing.

## Key Types

### `ExchangePhase` (`types.rs`)
UI state machine for the Exchange overlay: `Menu`, `InvokeTrialConfirm`, `InvokeTrialRolling`, `InvokeTrial`, `InvokeTrialForfeitConfirm`, `ChronoSurge`, `SigilsList`, `SigilUnlockConfirm`, `SigilEtchConfirm`, `SigilRerollConfirm`, `SigilRolling`, `SigilPick`, `SigilForfeitConfirm`, `SigilResult`, `StormLureConfirm`.

### `ExchangeUiState` (`types.rs`)
Overlay state with `open`, `selected_item`, `phase`, trial options, surge selection, and sigil UI state (selected slot, choices, pick selection, result, animation).

### `ChronoSurgeState` (`types.rs`)
Tracks an active surge: `ticks_remaining`, `ticks_total`, `batch_size` (baseline ticks per frame for a 10-second animation, which `speed_multiplier()` shortens to about 7 seconds), `kills`, `levels_gained`, `items_equipped`, `missions_completed`, `overcharged` (whether boosted by a Sigil of Overcharge), `created_at_ms` (creation timestamp for flash timing).

### `StormSigils` (`sigils.rs`)
Character-level storage: `slots_unlocked` (0-5) and `sigils: Vec<Option<Sigil>>` (5 slots). Serialized via serde for persistence.

### `Sigil` (`sigils.rs`)
A single etched sigil: `effect: SigilEffectType`, `value: f64`, `grade: SigilGrade`.

## Constants

| Constant | Value | Notes |
|----------|-------|-------|
| `MAX_SIGIL_SLOTS` | 5 | Maximum sigil slots |
| `ETCH_COST` | 25,000 | SG cost to etch or reroll |
| `DAILY_POOL_SIZE` | 5 | Effect types available per day |
| `SLOT_UNLOCK_COSTS` | [25k, 50k, 100k, 200k, 400k] | Exponential 2x curve |
| `INVOKE_TRIAL_COST` | 3,000 | SG cost to invoke a challenge |
| `CHRONO_SURGE_OPTIONS` | 4 tiers | 500-16,000 SG for 15min-8hr |
| `SALVAGE_COMMON/MAGIC` | 1 | Lowest salvage value |
| `SALVAGE_LEGENDARY` | 25 | Highest salvage value |
| `STORM_LURE_COST` | 50,000 | SG cost for Storm Lure consumable |

## Integration Points

- **core/tick_stages.rs**: Emits `StormglassDiscovered`, `StormglassSalvaged`, `StormglassDungeonCache` tick events during salvage and dungeon processing
- **core/tick_stages.rs**: `SigilBonuses::compute()` results are cached on `GameState` with the Haven bonuses, and go into the unified `CombatBonuses` struct each tick. Call `state.invalidate_bonuses()` after changing a sigil
- **combat/events.rs**: `CombatBonuses` includes sigil damage%, crit%, attack speed%, DR%, double strike%, and regen fields
- **challenges/menu.rs**: `ChallengeReward` struct includes `stormglass` field; every challenge awards Stormglass when won
- **stormglass/earning.rs**: `soulforge_consolation()` is defined here and called from `main_helpers/soulforge.rs` when a failed enhancement occurs — `enhancement/logic.rs` has no Stormglass references
- **ui/stormglass_scene.rs**: Exchange overlay rendering (menu, trial selection, surge animation, sigils list, pick-1-of-3)
- **input/stormglass_input.rs**: Exchange overlay input handling
- **fishing/types.rs**: `FishingState.storm_lure_active` flag, consumed on Leviathan encounter
- **spending.rs**: `storm_lure_block()` returns why a Storm Lure cannot be bought (`StormLureBlock`), or `None`. The only gate: the menu, the confirmation screen and the rendering all use it
