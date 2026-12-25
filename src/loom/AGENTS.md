# Loom of Worlds

A mid-to-late game resource production and crafting system. Players manage 6 fixed Extractor nodes and buildable Shuttle nodes, connecting them via direct-pull sources to create Factorio-style production chains. Resources flow through the network, combining via recipes to produce higher-tier materials needed to sustain Woven Patterns.

## Module Structure

```
src/loom/
├── mod.rs          — Public API re-exports
├── types.rs        — All data structures: NodeId, LoomNodeRef, Resource, Shuttle, LoomState, etc.
├── logic.rs        — Extractor production, upgrades and neighbor unlocking; shuttle building/demolishing and direct-pull tick; stall flags; WR→PR formula; zone cap by pattern count
├── recipes.rs      — Recipe registry: all_recipes(), find_recipe(a, b, nature). The game uses only these two; the other lookups are for tests and the simulator
├── clock.rs        — The Loom's own clock: brings the Loom up to now, for ticks and time away alike
├── patterns.rs     — Woven Pattern sustain timer and completion tracking
├── discovery.rs    — 28 completable + 1 eternal pattern (29 total) defined in create_pattern_sequence()
├── milestones.rs   — Pattern milestone types and helpers for key pattern completion modals
├── graph.rs        — petgraph DAG construction, rebuild logic, rate updates
├── layout.rs       — Sugiyama layout engine: layer assignment, crossing minimization, coordinate assignment
└── persistence.rs  — Save/load from ~/.quest/loom.json
```

## Key Types

| Type | Purpose |
|------|---------|
| `NodeId` | Enum of 6 fixed extractor identities (EmberSpindle, VoidCondenser, etc.) |
| `LoomNodeRef` | Unified addressing: `Extractor(NodeId)` or `Shuttle(usize)` — used in shuttle source fields |
| `LoomNode` | Extractor state: level, base rate, one buffer and its capacity, stall flag, unlocked status and unlock progress, upgrade timer |
| `Shuttle` | Recipe-locked processing node: input_a/b, nature, output, amount, tier, buffer, sources_a/sources_b, construction state; `output_rate_tracker: RateTracker` (transient, not serialized) |
| `Resource` | Enum of all resources: 6 base + confluence + reaction products |
| `WovenPattern` | Pattern with resource requirements (sustained rate thresholds and durations), completion state |
| `RateTracker` | Production rate over the last 20 seconds, at most 200 samples (transient, not serialized). Every sample has its own duration |
| `LoomState` | Top-level state: `persistent` (saved) + transient fields (rate trackers, debug time warp, scratch buffers). UI state is separate, in `LoomUiState` |
| `LoomPersistent` | Saved state: nodes, shuttles, patterns, active pattern, the time up to which the Loom has been simulated, time of the last WR→PR grant. `codex`, `archetype`, `second_node_unlock_elapsed` and `_stockpiles_legacy` are left over from older versions; the game does not use them |
| `LoomGraphNode` | Graph node enum: `Extractor(NodeId)`, `Shuttle(usize)`, `PatternSink(usize)` |
| `LoomEdge` | Edge weight: resource type, current_rate, max_rate |
| `LoomGraph` | `StableDiGraph` wrapper with reverse lookup maps |
| `LoomLayout` | Computed node positions (x, y) and dummy node paths for long edges |

## Node Addressing with LoomNodeRef

All shuttle source references use `LoomNodeRef` instead of raw `NodeId`:

```rust
pub enum LoomNodeRef {
    Extractor(NodeId),  // Fixed nodes, identified by NodeId enum
    Shuttle(usize),    // Dynamic nodes, identified by index in shuttles vec
}
```

Shuttle structs carry `sources_a: Vec<LoomNodeRef>` and `sources_b: Vec<LoomNodeRef>` — the set of nodes from which each input slot pulls each tick.

## Direct-Pull System

Instead of discrete pipe objects, shuttles pull directly from their declared sources each tick. Key properties:

**Contention model**: If multiple shuttles share a source, the source's current production *rate* is split equally among consumers. Each consumer gets `share = source_rate / num_consumers`. Shuttles under construction are not counted. Source buffers are not read or drained: buffers only pay for extractor upgrades and shuttle builds.

**No intake cap**: There is no per-tier intake cap on shuttle throughput. Shuttle throughput is limited only by the source node's output rate and contention splitting among consumers. `tier_intake_cap()` and `shuttle_effective_intake_cap()` are left over in `logic.rs`; the running game uses neither, not even for display.

**Source restrictions** (`valid_source_for_tier()` in `logic.rs`):
- Extractors are always valid sources for any tier.
- Shuttles are valid sources only if their tier is strictly less than the consuming shuttle's tier.
  - T1 shuttles: pull only from Extractors
  - T2 shuttles: pull from Extractors or T1 shuttles
  - T3 shuttles: pull from Extractors, T1, or T2 shuttles

**Processing order**: Shuttles are processed T1 first, then T2, then T3, so lower-tier output is available for higher-tier consumption within the same tick.

**Output rate**: `output_rate = min(total_pull_a, total_pull_b) * recipe_amount`

## Shuttle System

Shuttles are recipe-locked processing nodes that create multi-step production chains.

**Building**: `build_shuttle(loom, input_a: Resource, input_b: Resource, nature: NodeNature, sources_a, sources_b)` validates the recipe, tier unlock, shuttle limit, source restrictions, and resource cost (in that order), then pushes a new `Shuttle` to `loom.persistent.shuttles`. One buffer must hold the whole cost: the matching extractor, or else a finished shuttle that makes the resource.

**Tiers and gating**:
| Tier | Pattern gate | Resource cost |
|------|-------------|---------------|
| T1 | 1 pattern complete | 250 of input_a resource |
| T2 | 8 patterns complete | 150 of input_a resource |
| T3 | 15 patterns complete | 100 of input_a resource |

**Shuttle limit**: Governed by a milestone curve (`MAX_SHUTTLES = 5`). Capacity unlocks at specific pattern completion milestones:
| Patterns completed | Shuttle slots |
|--------------------|---------------|
| 1 | 1 |
| 4 | 2 |
| 8 | 3 |
| 12 | 4 |
| 15+ | 5 |

**Construction**: Shuttles have a tier-based construction period. `tick_shuttle_construction()` decrements timers and marks them ready:
| Tier | Construction time |
|------|-------------------|
| T1 | 2h (7,200 seconds) |
| T2 | 4h (14,400 seconds) |
| T3 | 6h (21,600 seconds) |

**Processing**: `tick_shuttle_pull(loom, delta_seconds)` runs the direct-pull simulation each tick, returning a map of `Resource → amount produced` for pattern tracking.

**Demolishing**: `demolish_shuttle(loom, idx)` removes the shuttle and re-indexes any `Shuttle(usize)` references in remaining shuttles' source lists.

**Stall detection**: `tick_shuttle_stall_detection()` marks shuttles as stalled only when their output buffer is full; `tick_stall_detection()` does the same for extractors. The flag never stops production: a node with a full buffer keeps producing, the excess is lost, and all of it still counts for rates. The UI reads only the extractor flag, to turn the buffer gauge red.

## Pattern System

Woven Patterns use sustained production rates rather than accumulated totals:

- `PatternRequirement::required_rate` — minimum production rate (units/hr) that must be sustained
- `PatternRequirement::sustain_duration_secs` — total seconds the rate must be sustained
- `PatternRequirement::sustained_secs` — seconds sustained so far (advances when rate >= threshold, pauses when below)
- `PatternRequirement::completed` — whether this individual requirement is complete (locks independently)
- Pattern completes when all requirements have `completed = true`
- Requirements must be met **simultaneously**: ALL resource rates must be at or above their thresholds at the same time for any timers to advance. If even one resource drops below its threshold, no requirement timers advance — the entire pattern is paused until all rates recover.
- Rate measurement uses a 20-second rolling window (`RateTracker`, transient, not serialized). `rate_is_met()` compares it with the threshold and allows for rounding, because First Thread asks for exactly what a level-1 extractor makes. Use it in the UI too
- Simple pause model: progress never decays, only pauses when any rate drops below threshold

**Eternal Pattern**: `create_pattern_sequence()` defines a 29th pattern (index 28, `eternal_pattern()`) flagged `eternal: true`. It never completes and is excluded from `completed_pattern_count()` — an intentional endgame sink that keeps sustained production meaningful after all 28 standard patterns are done.

## Production Chain Flow

```
Extractor (base production) → [direct pull] → Shuttle (recipe processing) → [direct pull] → Higher-tier Shuttle / Pattern
```

1. Extractors produce base resources automatically based on level
2. Shuttles pull from declared sources each tick (direct-pull, no pipe objects)
3. Shuttles turn their share of the source rates into output, which goes into their own buffer; source buffers are not drained
4. `tick_pattern_sustain()` compares the measured production rates with the active pattern's requirements; patterns consume nothing

## Base Production Rate

Extractors produce at a base rate of **25/hr** (at level 1). Higher levels multiply this base rate via `node_level_multiplier(level)` = `1 + (level - 1) * 0.5`, up to 262.5/hr at the maximum level of 20.

## Recipes

The Loom has **7 exclusive recipes** split across tiers with no overlap — each output resource belongs to exactly one tier:

| Tier | Recipes (every `amount` is 1.0) |
|------|---------------------------------|
| T1 | Ember + Void Essence → Forged Light; Memory + Silence → Echo Glass; Silence + Resonance → Stillborn Song |
| T2 | Stillborn Song + Ember → Condensed Ember; Forged Light + Memory → Ember Echo; Echo Glass + Void Essence → Purified Void |
| T3 | Purified Void + Ember Echo → Woven Reality |

The first resource is `input_a`, which pays the build cost. Reflection is in no recipe; only patterns ask for it. The build flow lists every recipe of an unlocked tier from `all_recipes()`. `build_shuttle()` finds the recipe with `find_recipe(input_a, input_b, nature)`; `nature` is part of the key but is never shown to the player.

## UI (in `src/ui/loom_scene.rs` and `src/ui/loom_graph.rs`)

Single graph view (the Codex was removed; FlowView was replaced by GraphView):
- **GraphView**: Canvas-based DAG visualization using petgraph. Nodes arranged in layers — unlocked extractors (layer 0), T1/T2/T3 shuttles (layers 1–3), the active pattern (layer 4). Animated edges with particles reflecting live flow rates. Bottom panel shows node detail, build flow, or pattern info depending on selection. Layout computed by `layout.rs` (Sugiyama algorithm).

Shuttle nodes show the output resource, a gauge with the buffer level (or the construction progress), and the current output rate. The bottom panel adds the tier and the recipe.

`build_graph()` adds only unlocked extractors, so the "[Locked] x/2.0h unlocking" panel in `loom_scene.rs` can never be reached: the player does not see how far a locked extractor is.

## Input (in `src/input/loom_input.rs`)

GraphView navigation: arrow keys follow graph topology — moving to adjacent nodes along edges rather than a fixed 2D grid. `L` opens the Loom once it is discovered. Key bindings:
- `U` — upgrade the selected extractor (does nothing on a shuttle)
- `B` — build shuttle (opens recipe selection; `Enter` moves to the next step, `Space` toggles a source)
- `D` — demolish selected shuttle; a second `D` confirms, any other key cancels
- `Esc` — cancel the build, or close the Loom
- `Enter` — does nothing in the graph view

## Debug Menu Actions

Debug actions in `utils/debug_menu.rs` (`LOOM_ACTIONS`):
- `TriggerLoomDiscovery`: discover the Loom and open it
- `LoomTimeWarp`: switch the 10,000x time warp on or off
- `LoomSelectArchetype`: set the legacy archetype field; nothing reads it
- `LoomUnlockAllNodes`, `LoomGrantResources`: unlock every extractor, add 100 to every extractor buffer
- `LoomCompletePattern`, `LoomAdvanceToPattern(n)`: complete the active pattern, or every pattern before `n`
- `LoomBuildTestShuttleT1` — instantly build a T1 test shuttle
- `LoomBuildTestShuttleT2` — meant to build a T2 test shuttle, but asks for a recipe that no longer exists (Forged Light + Reflection), so it only reports "No T2 recipe found."
- `LoomClearShuttles` — remove all shuttles

## Shuttle Upgrades

**Not currently reachable from the live UI.** `src/input/loom_input.rs`'s `U` handler no-ops for `LoomGraphNode::Shuttle(_)` (comment: "Shuttle upgrading removed — shuttles stay at level 1."), so in the shipped game shuttles stay at level 1 regardless of Ascension tier; only Extractors can be upgraded via `U`. Player upgrades were removed on purpose in #587. The code below is left over and only the balance simulator (`src/bin/simulator/strategy.rs`) calls it.

A shuttle's level changes only the size of its buffer. It does not change output: `tick_shuttle_pull()` never reads the level, so the simulator's upgraded shuttles produce exactly what the game's level-1 shuttles do.

- `upgrade_shuttle(loom, idx, ascension_level)` — takes `100 * level^1.2` from the shuttle's own buffer, raises the level, and sets the buffer capacity to `500 * node_level_multiplier(level)`

**Max shuttle level** in the simulator follows Ascension tier via `max_shuttle_level(ascension_level)`:

| Ascension Level | Max Shuttle Level |
|-----------------|-------------------|
| 0–VI | 1 |
| VII | 3 |
| VIII | 5 |
| IX | 7 |
| X | 10 |

## Extractor Upgrade Lockout

When an Extractor is upgraded, it enters a lockout period:

- **Buffer drain**: 50% of the extractor's buffer *capacity* is consumed on upgrade start; the upgrade is blocked unless the current buffer holds at least that amount.
- **Lockout duration**: `level * 2h` with the level before the upgrade (upgrading to level 2 = 2h lockout, level 3 = 4h, up to 38h for level 20)
- **Zero production**: The extractor produces nothing during the lockout period, so shuttles that depend on it stop too.
- **Rate tracker cleared**: The `RateTracker` for that resource is reset when the upgrade begins, so the measured rate drops to 0 at once instead of over 20 seconds.
- **Advances offline**: time away runs through the same steps as play.

## Wall-Clock Time Model

The Loom uses **wall-clock time** rather than tick-based time, and has a clock of its own: `LoomPersistent::advanced_to_ms` says up to which moment the Loom has been simulated. `clock.rs` is the only code that moves it.

- `advance_to(loom, now_ms)` credits everything since then, at most 7 days, in steps of at most 10 seconds, and moves the clock. A tick, a night asleep, a closed game, and a switch to another hero all go through it, so nothing is credited twice and nothing is left out. Add a new stage of the Loom in `step()` there, never next to it.
- `catch_up()` wraps it for the hero in play: achievements, milestones, zone unlocks and the combat log. `tick_loom()` calls it on every tick, and `main.rs` when a hero is loaded.
- The clock is saved with the Loom, so whatever is on disk is a Loom and the moment it belongs to. After a crash or a restore on the start screen, the time since then is credited to that older Loom. `restart_at()` skips it when save files are replaced during play.
- A computer clock that was set backwards credits nothing, and the Loom goes on from the new time. Setting it forward again credits the difference once more, as offline XP does.
- Files from before the clock have no `advanced_to_ms`. `load_loom()` then takes the latest save of any hero that was played, because those versions saved both together. Older versions ignore the field and drop it.
- Chrono Surge (the game's tick-acceleration mechanic) does **not** accelerate Loom timers: the Loom is skipped during a surge, and the tick after it credits the real seconds that passed.
- The debug `time_warp` tool does advance Loom wall-clock timers and can be used to fast-forward construction and lockout periods during development.

## WR→PR Generation

When all 28 Woven Patterns are complete, the Loom converts Weave Rate (WR) into Prestige Ranks (PR) per hour using a self-multiplying formula:

`PR/hr = round(WR × (1 + WR/100))`

Starts ~1:1 at low rates, scales superlinearly as WR increases:
- 10 WR/hr → 11 PR/hr (×1.1)
- 50 WR/hr → 75 PR/hr (×1.5) — typical at pattern 28 completion
- 131.25 WR/hr → 304 PR/hr (×2.3) — the maximum: every extractor at L20 (262.5/hr), Void Essence and Memory each shared by two shuttles

- `wr_to_pr_per_hour(wr_per_hour) -> u32` — calculates PR/hr from current weave rate
- `wr_pr_multiplier(wr_per_hour) -> f64` — returns the multiplier (1 + WR/100) for UI display
- Activation condition: `all_patterns_complete()`, meaning all 28 patterns except the eternal one
- `tick_loom()` grants 1 PR every `3600 / PR/hr` seconds, rounded down (minimum 1 second), at the rate measured at that moment, to the hero in play. `wr_pr_last_granted_at` holds the time of the last grant; what lies more than 7 days back is dropped when it pays

## Key Functions (Power Integration)

- `completed_pattern_count() -> usize` — count of fully completed Woven Patterns
- `loom_zone_cap_for_patterns(completed_patterns) -> u32` — returns max zone ID unlocked by pattern count (Z31-50)
- `wr_to_pr_per_hour(wr_per_hour) -> u32` — self-multiplying WR to PR/hr conversion

## Integration Points

- **Ticked by**: `src/core/tick_stages.rs` `tick_loom()` — calls `catch_up()`, then does the WR→PR grant
- **Input from**: `src/input/loom_input.rs` dispatches keyboard events
- **Rendered by**: `src/ui/loom_scene.rs` + `src/ui/loom_graph.rs` render GraphView
- **Persisted to**: `~/.quest/loom.json` via `persistence.rs`. Give a new saved `f64` the attribute `deserialize_with = "null_as_nan"` and a default in `repair_numbers()`: JSON turns a number that is not finite into `null`, and one `null` would otherwise wipe the whole Loom. A test checks every saved number
- **Discovery**: Triggered by Deep Gateway Expedition completion at Layer 30 (`core/tick_stages.rs::tick_loom()`, gated on `deep.persistent.gateway_opened`)
- **Ascension** (`ascension/types.rs`): `ascension_pattern_gate()` checks pattern count for VII-X eligibility; `max_shuttle_level()` is used only by the simulator (see "Shuttle Upgrades")
- **Zones** (`zones/`): `loom_zone_cap_for_patterns()` unlocks Loom Zones 31-50 based on completed pattern count
- **petgraph 0.8**: DAG construction and traversal in `graph.rs`; layout computed in `layout.rs`
