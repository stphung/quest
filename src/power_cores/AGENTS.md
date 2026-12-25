# Power Cores System

Passive prestige rank generation tied to Deep layer milestones. Six Power Cores, each unlocked by clearing a specific Deep layer (the same layers that unlock fracture zones). Once active, a core passively generates prestige ranks over real wall-clock time.

## Module Structure

```
src/power_cores/
├── mod.rs           # Public re-exports
├── types.rs         # PowerCoreDef, ALL_POWER_CORES, helper functions
└── tick.rs          # Per-tick processing (tick_power_cores), offline catchup (apply_offline_power_cores), init_new_core
```

## Key Types

### `PowerCoreDef` (`types.rs`)

Static definition: `achievement_id` (AchievementId), `name` (&str), `pr_per_day` (u64), `required_layer` (u32).

### `ALL_POWER_CORES` (`types.rs`)

Const slice of 6 core definitions:

| Core | Name | Deep Layer | PR/Day | Fill Time |
|------|------|-----------|--------|-----------|
| I | Red Fault | 3 | 2 | 12h |
| II | Mirror Scar | 7 | 3 | 8h |
| III | Black Mouth | 12 | 5 | ~4.8h |
| IV | Hollow Throne | 18 | 8 | 3h |
| V | Wailing Reach | 25 | 12 | 2h |
| VI | Origin Wound | 30 | 18 | ~1.3h |

Total at all 6 cores active: 48 PR/day. This is a sum, not a cap that code enforces.

There is no separate `PowerCoreState` runtime struct. Core-grant timestamps live directly on `DeepPersistent.power_core_last_granted: HashMap<AchievementId, i64>` — a Unix timestamp per core for when it last granted a PR. Missing entries are treated as "never granted" (timestamp = 0). See "Persistence" below for details.

## Key Functions

### `types.rs`

- `get_power_core_def(id) -> Option<&PowerCoreDef>` — Look up core by achievement ID
- `get_unlocked_cores(achievements) -> Vec<&PowerCoreDef>` — All cores whose achievement is unlocked
- `fill_duration_secs(pr_per_day) -> i64` — Seconds per cycle: `86400 / pr_per_day`
- `fill_ratio(elapsed, fill_secs) -> f64` — Current cycle progress as a 0.0-1.0 fraction; used by `ui/stats_prestige.rs` to render the power-core fill progress bar
- `format_core_time_remaining(remaining_secs, ratio) -> String` — Human-readable time-to-next-grant ("Ready!" / "Xh Ym" / "Ym"); not used by the game (`ui/stats_prestige.rs` has its own `format_core_time_short`)

### `tick.rs`

- `tick_power_cores(state, deep, achievements, result)` — Per-tick processing. For each unlocked core, checks if fill timer elapsed (using `deep.persistent.power_core_last_granted`) and grants +1 PR per completed cycle. Sets `result.deep_changed` on a grant and when it starts a new core's clock.
- `apply_offline_power_cores(state, deep, achievements) -> u32` — Offline catchup when a hero is loaded: same math, no limit on time away, no `TickEvent`s. Returns total PR granted.
- `init_new_core(deep, achievement_id)` — Initialise a newly unlocked core's timestamp to now. Currently `#[allow(dead_code)]`: `tick_power_cores()` inlines the same "last==0" initialization itself rather than calling this helper.

## Tick Behavior

Each game tick (100ms) that reaches stage 12a of `game_tick_with_context()`. A tick returns before that while the hero is fishing, and the main loop does not tick while a Storm Leviathan window is open. The clocks keep running, so completed cycles are paid on the next tick that gets there.
1. Get current wall-clock time
2. For each unlocked core:
   - If `last_granted_at == 0`: initialise to now (first cycle starts from unlock moment)
   - If elapsed >= fill duration: grant `completed_cycles` PR, advance timestamp, emit `PowerCoreGranted` events
3. Set `deep_changed = true` if any grant occurred or a clock was started

## Persistence

Power Cores state is persisted as part of the Deep system. `DeepState.persistent.power_core_last_granted: HashMap<AchievementId, i64>` holds the Unix timestamp per core for when it last granted a PR. It is saved and loaded as part of `~/.quest/deep.json` by the Deep module's persistence functions. The file belongs to the account, so all heroes share the clocks: whichever hero is in play or loaded gets the PR.

## Integration Points

- **Core** (`core/tick_types.rs`): `TickEvent::PowerCoreGranted { core_name }` variant; `TickResult::deep_changed` flag
- **Achievements** (`achievements/types.rs`): `PowerCoreI` through `PowerCoreVI` achievement IDs unlock each core
- **Deep** (`deep/`): Deep layer breakthroughs unlock the corresponding Power Core achievements
- **Core** (`core/tick.rs`): Calls `tick_power_cores()` each tick inside `game_tick_with_context()`
- **Main Helpers** (`main_helpers/update.rs`): Calls `apply_offline_power_cores()` on character load, before the Deep's offline missions are resolved. A core unlocked by one of those missions starts its clock on the first tick
- **Main Helpers** (`main_helpers/cloud_ops.rs`): `finish_in_game_reload()` restarts running clocks when save files are replaced during play, so an older snapshot pays nothing
- **Main** (`main.rs`): Saves state on change
- **UI** (`ui/stats_prestige.rs`): Lists all six cores in the Deep panel. Unlocked ones show progress (`fill_ratio()`) and a countdown, locked ones the layer they need
- **UI** (`ui/combat_scene.rs`, `ui/achievement_details.rs`): Name the core and its PR/day in the region-unlock window and in the achievement details
