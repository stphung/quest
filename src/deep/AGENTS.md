# The Deep — Mercenary Expedition System

An endgame (P15+) system where players recruit and manage a mercenary company, sending squads on long-duration missions (1-72 hours before layer modifiers, real-time wall-clock time) into a vast underground structure.

**Key differentiators from existing systems:**
- **Timescale**: Hours/days vs. seconds/minutes — a fundamentally different engagement rhythm
- **Account-wide**: One company for all heroes. A prestige only advances a generation counter; mercs, missions, and Marks carry on
- **Optional engagement**: Finished missions wait for the player without a time limit
- **Wall-clock time**: Missions progress in real time, including while the game is closed

**Written but not connected.** `input/deep_input.rs` launches missions itself. It does not call `start_mission()` or `validate_squad_assignment()`, and it gives every mission an empty event list. In the running game there are therefore no check-in events, no minimum Power, and no required archetype (offers still carry `required_archetype`, but no screen shows it). The Deep simulator and the tests do use those functions, so what they show is not always what a player gets. Other code the game never reaches is marked as such below.

## Module Structure

```
src/deep/
├── mod.rs          — Public API re-exports
├── types.rs        — All data structures, enums, constants, and helper methods
├── mercenaries.rs  — Merc generation, recruit pools, promotion, injuries, roster management
├── missions.rs     — Mission offers, ticking, resolution, merc levels, safeguards
├── events.rs       — Check-in event generation and resolution (not connected)
├── economy.rs      — Warband Marks economy, rewards, costs
├── layers.rs       — Layer difficulty, familiarity system, infrastructure, mission durations
├── discovery.rs    — Discovery logic (complete_discovery), starter roster init
├── narratives.rs   — Mission narrative text for the detail panel and the result screen
├── facade.rs       — Partial tick facade, not used by the game
└── persistence.rs  — Save/load from ~/.quest/deep.json
```

## Persistence Model

One account-level file, `~/.quest/deep.json`, holds the whole `DeepState`. All heroes share it; nothing is in the character save.

| Struct | Holds | Survives prestige? |
|--------|-------|--------------------|
| `DeepPersistent` | Discovery, guild rank, layers, Gateway, Fracture cap, Power Core clocks | Yes |
| `DeepSession` | Marks, roster, missions, offers, recruits, log, totals | Yes |

**All Deep state persists across prestiges** — mercenaries, missions, marks, and recruit pools are never wiped. `DeepState::on_prestige()` only advances the generation counter and adds a `GenerationRecord`.

## Key Types

### `DeepState` (`types.rs`)
Top-level container, saved as a whole to `deep.json`.

```rust
pub struct DeepState {
    pub persistent: DeepPersistent,
    #[serde(rename = "prestige")] // saved key predates the field name
    pub session: DeepSession,
}
```

Key methods:
- `on_prestige()` — Advances generation counter, records stats; preserves all operational state
- `is_active()` — Returns `persistent.discovered`

### `DeepPersistent` (`types.rs`)
Account-level state. `guild_upgrade_cost` and `first_orders_queued` are left over in the save format and have no effect.

Key fields (fracture-related):
- `fracture_zone_cap: u32` — Highest fracture zone accessible (default 11 = Expanse only). Raised by Deep breakthroughs at layers 3/7/12/18/25/30 to 14/17/20/23/26/30 respectively. `#[serde(default = "default_fracture_zone_cap")]`
- `pending_fracture_region_unlock: Option<FractureRegion>` — Set when a breakthrough unlocks a new chapter; consumed by tick to show world-event modal. `#[serde(default)]`

Key methods:
- `layer_record_mut(index)` — Get or lazily create a `LayerRecord` (vec grows on demand)
- `layer_record(index)` — Read-only lookup; returns `None` for index 0 or unreached layers
- `frontier_layer()` — The first uncleared layer, or `deepest_layer_reached + 1` when all are cleared
- `next_merc_id()` / `next_mission_id()` — Monotonically increasing id assignment

### `DeepSession` (`types.rs`)
Operational state. Persists across prestiges (only `generation_number` advances).

Key fields (beyond roster, active_missions, warband_marks):
- `pending_results: Vec<Mission>` — Completed missions awaiting player review
- `generation_number: u32` — Current generation (advanced on prestige)
- `warband_log: Vec<WarbandLogEntry>` — The last 10 mission outcomes
- `total_marks_earned: u32` — Lifetime marks earned
- `total_missions_completed: u32` — Lifetime missions completed
- `total_mercs_lost: u32` — Lifetime mercs lost
- `available_missions: Vec<AvailableMission>` — Current mission offers

Key methods:
- `find_merc(id)` / `find_merc_mut(id)` — Lookup by `u64` id
- `find_mission_mut(id)` — Lookup active mission by id
- `available_merc_count()` — Count of `MercStatus::Available` mercs
- `active_mission_count()` — Count of `Active | EventPending` missions
- `has_any_pending_event()` — Whether any mission needs player response (always false in the game)
- `spend_marks(amount)` — Deduct Warband Marks; returns false if insufficient

### `GuildRank` (`types.rs`)
Newtype `GuildRank(u8)` with values 1-5. Persists across prestiges.

| Rank | Name | Max Roster | Concurrent Missions | Required Breakthrough | Upgrade Cost |
|------|------|-----------|---------------------|----------------------|-------------|
| 1 | Freelancers | 5 | 1 | Discovery | — |
| 2 | Company | 7 | 2 | Layer 3 | 200 Marks |
| 3 | Battalion | 9 | 2 | Layer 7 | 500 Marks |
| 4 | Legion | 12 | 3 | Layer 13 | 1200 Marks |
| 5 | Vanguard | 15 | 4 | Layer 19 | 3000 Marks |

Stats are driven from the `GUILD_RANK_STATS` constant array (index 0 = Rank 1). Do not call methods with `GuildRank(0)` — valid range is 1-5. Advancing a rank requires **both** gates: the layer breakthrough cleared *and* the Warband Marks cost paid (`economy.rs::guild_upgrade_cost()`); `try_upgrade_guild_rank()` enforces both atomically.

A Rank 1 guild additionally gains +1 concurrent mission slot once Layer 3 is broken through, ahead of the formal Rank 2 requirement (`effective_concurrent_missions()` in `types.rs`, used by `missions.rs`, `input/deep_input.rs`, `ui/deep_scene.rs`, `ui/stats_prestige.rs`, and `bin/deep_simulator.rs`) — the table above shows the raw per-rank value, not this effective adjustment.

### `Mercenary` (`types.rs`)
Individual merc in the roster. Stays until lost, also through prestiges. `expertise` is shown to the player but changes no result. `id` is a `u64` assigned via `DeepPersistent::next_merc_id()` and is unique across all generations.

Key methods:
- `is_available()` — True when `status == MercStatus::Available`
- `effective_power()` — Base power + `(level - 1) * 3`
- `effective_resilience()` — Base resilience + `(level - 1) * 2`
- `missions_to_next_level(level)` — `3 + level * 2`, compared with the merc's total of completed missions

### `MercArchetype` (`types.rs`)
Five archetypes, each with a distinct `base_stats()` tuple `(power, resilience, expertise)`:

| Archetype | Power | Resilience | Expertise | Role |
|-----------|-------|-----------|-----------|------|
| Vanguard | 14 | 12 | 4 | Frontline tank |
| Scout | 8 | 10 | 12 | Recon specialist |
| Arcanist | 10 | 6 | 14 | Elemental specialist |
| Medic | 6 | 14 | 10 | Healer (squad bonus: -20% injury chance for teammates who are not Medics) |
| Saboteur | 10 | 8 | 12 | Trap/obstacle specialist |

Apart from the Medic's bonus, archetypes differ only in their stats. Archetype availability by guild rank: Rank 1 = Vanguard/Scout/Medic, Rank 2 adds Arcanist, Rank 3+ adds Saboteur.

### Mercenary Promotion (`mercenaries.rs`)

Upgrades an existing merc's quality tier (Common -> Uncommon -> Rare -> Elite; Elite cannot promote further). Gated on three independent checks, all enforced atomically by `promote_mercenary()` / `promote_merc_by_id()` (the game calls the second one):

| Target Quality | Missions Completed in Total | Guild Rank Required | Marks Cost |
|-----------------|-----------------------------|----------------------|------------|
| Uncommon | 3 | 2 | 160-260 |
| Rare | 6 | 3 | 260-400 |
| Elite | 12 | 4 | 400-600 |

Key functions:
- `promotion_missions_required(from) -> u32` — Total missions a merc of that tier must have completed to qualify
- `promotion_guild_rank_required(to) -> u8` — Guild rank needed to promote to the target tier
- `promotion_cost(merc_id, to) -> u32` — Deterministic Marks cost within the tier's range (seeded by `merc_id`, rounded to nearest 5)
- `can_promote(merc, guild_rank, available_marks) -> Result<(MercQuality, u32), PromotionError>` — Validates all three gates, returns target quality + cost on success
- `promote_mercenary(merc, session, guild_rank)` / `promote_merc_by_id(merc_id, session, guild_rank)` — Spends Marks and applies the promotion's stat bump

`PromotionError` variants: `AlreadyElite`, `InsufficientMissions { have, need }`, `InsufficientRank { have, need }`, `InsufficientMarks { have, need }`. Reachable from `input/deep_input.rs`.

### `MercStatus` (`types.rs`)
```rust
pub enum MercStatus {
    Available,
    OnMission(u64),          // holds mission id
    Injured { recover_at: DateTime<Utc> },  // wall-clock recovery time
    Lost,
}
```
Lost mercs are kept in roster for death notification display, then removed via `purge_lost_mercs()`.

Injuries recover on wall-clock time (like missions), so a fully-injured roster can never soft-lock the warband. Legacy saves that stored `Injured { missions_remaining }` are migrated on load via a serde shim (`MercStatusCompat`) at 6 hours per mission-equivalent.

### `LayerTier` (`types.rs`)
Computed from 1-based layer index via `LayerTier::from_layer(layer)`:

| Tier | Layers | Name |
|------|--------|------|
| Shallows | 1-3 | The Shallows |
| Warrens | 4-7 | The Warrens |
| Hollows | 8-12 | The Hollows |
| SunkenReach | 13-18 | The Sunken Reach |
| Abyss | 19-25 | The Abyss |
| Void | 26+ | The Void |

### `Layer` / `LayerRecord` (`types.rs`)
`LayerRecord` is the **persistent** per-layer record stored in `DeepPersistent::layers`, and what the game works on. `Layer`, a combined view with fields like `theme_name` and `difficulty`, is only built in tests.

`Layer` key methods:
- `total_duration_reduction()` — Sum of infrastructure duration reductions, capped at 0.75 (75%)
- `has_infrastructure(infra)` — Whether a given `Infrastructure` type is built
- `available_infrastructure_slots()` — How many more can be built (max 4 total)

### `Infrastructure` (`types.rs`)
Four types, each buildable once per layer (persists across prestiges). A layer can only be built on while it is one of the two layers before the frontier:

| Type | Effect | Build Cost |
|------|--------|-----------|
| Outpost | -25% mission duration on this layer | 85 + 6*layer |
| SupplyCache | +75% Marks from Supply Runs on this layer | 110 + 7*layer |
| Watchtower | +40 familiarity on build (its auto-resolve bonus needs check-in events) | 100 + 6*layer |
| Bridge | -2% mission duration on every deeper layer (max -30%) | 140 + 7*layer |

### `MissionType` (`types.rs`)
```rust
pub enum MissionType {
    SupplyRun,               // 1-6h, no risk, any offered layer
    Recon,                   // 1-10h, low risk, any offered layer
    Expedition,              // 3-30h, medium risk, any offered layer
    Breakthrough,            // 4-40h, high risk, frontier, offered until one succeeds
    Construction(Infrastructure), // 2-20h, no risk, cleared offered layers
    GatewayExpedition,       // 72h (3 days), Layer 30 only, offered until one succeeds and opens the Gateway
}
```

Offers cover the frontier layer and the two layers before it. Note: `Construction` carries the infrastructure type being built as a payload.

### `Mission` (`types.rs`)
An active mission in `DeepSession::active_missions`. Uses wall-clock `DateTime<Utc>` for `started_at` / `ends_at`.

Key methods:
- `progress(now)` — Fraction elapsed 0.0-1.0
- `is_time_elapsed(now)` — Whether `now >= ends_at`
- `has_pending_event()` — Whether `status == EventPending`
- `unresolved_event_count()` — Count of unresolved `CheckInEvent`s

### `CheckInEvent` (`types.rs`)
Not connected: the game never creates one. Where they exist (Deep simulator, tests), they fire at scheduled points during missions, and auto-resolve uses `auto_resolve_choice` (always the safe option) when nobody responds within 2 hours.

Key methods:
- `effective_choice()` — Player's choice or auto-resolve fallback
- `is_resolved()` — `resolved_choice.is_some()`

### `MissionResult` (`types.rs`)
Populated when a mission completes. Carries: `outcome`, `marks_earned`, and lists of `injured_mercs` / `lost_mercs` / `merc_level_ups`. `xp_earned` is always 0 and `item_ilvl` always `None`: missions give the hero nothing directly.

### `AvailableMission` (`types.rs`)
A mission available in the pool for the player to start.

```rust
pub struct AvailableMission {
    pub mission_type: MissionType,
    pub layer: u32,
    pub duration_secs: u64,                           // fixed when the offer is created
    pub min_squad_power: u32,                         // recommended; sets the odds, not enforced
    pub required_archetype: Option<MercArchetype>,    // shown, not enforced
    pub recommended_archetype: Option<MercArchetype>, // random advice, no effect
    pub marks_cost: u32,
    pub description: String,
}
```

### `WarbandLogEntry` / `GenerationRecord` (`types.rs`)
`WarbandLogEntry` records individual mission outcomes (name, layer, outcome, marks, timestamp) in the warband log. `GenerationRecord` captures the account's totals at the moment of a prestige (generation, marks earned, missions completed, mercs lost, deepest layer, gateway status), stored in `DeepPersistent::generation_records` (last 10). The totals never reset, so a record is not limited to one generation, and the game does not show records.

### Gateway System (`types.rs`)
The `gateway_opened` field on `DeepPersistent` tracks whether the Gateway beneath the world has been opened. The `GatewayOpened` achievement is triggered via `achievements.on_deep_gateway_opened()`. The `gateway_opened_this_generation` flag on `GenerationRecord` says whether the Gateway was open by then, whichever generation opened it.

### `DeepUiState` (`types.rs`)
Not serialized — pure runtime UI state. Manages which `DeepView` is shown and selection indices.

```rust
pub enum DeepView { Active, NewMission, Roster, Infrastructure, EventResponse, Recruit }
```

## Key Functions

### `discovery.rs`
- `complete_discovery(deep, rng)` — Complete Deep discovery: set discovered flag, create 3 starter mercs, generate the mission and recruit pools, grant 50 Warband Marks. Starts no mission. Called from `tick_stages.rs` when the last boss of Zone 11 falls for the first time at P15+.

### `mercenaries.rs`

**Generation:**
- `generate_mercenary(id, archetype, quality, rng) -> Mercenary` — Create a merc with quality bonuses and +/-10% stat variance
- `generate_recruit_pool(guild_rank, next_id, rng) -> RecruitPool` — Generate 3-5 daily recruit candidates (size scales with rank)
- `generate_starter_roster(guild_rank, next_id, rng) -> Vec<Mercenary>` — 3 Common-quality starter mercs
- `generate_merc_name(archetype, rng) -> String` — Thematic name from 40 first names x 10 archetype-specific epithets
- `roll_recruit_quality(guild_rank, rng) -> MercQuality` — Quality distribution shifts with rank (Rank 1: 100% Common, Rank 5: 0% Common, 30% Elite)
- `roll_recruit_cost(quality, rng) -> u32` — Warband Marks cost, rounded to nearest 5 (tests only; `generate_recruit_pool()` rolls costs itself)

**Leveling** (not used by the game, which levels mercs in `apply_squad_progression()` in `missions.rs`):
- `stats_at_level(archetype, base_p, base_r, base_e, level) -> (u32, u32, u32)` — Level-scaled stats using per-archetype growth rates
- `xp_to_next_level(level) -> u32` — `200 * level^1.3` XP curve
- `apply_merc_xp(merc, levels_gained) -> u32` — Apply level-ups, scale stats proportionally preserving quality variance

**Injuries:**
- `injure_merc(merc, severity, now, rng)` — Set injury status with a wall-clock `recover_at` (Light: 4-8h, Moderate: 8-12h, Severe: 12-16h from `now`). The game only uses Moderate
- `mark_merc_lost(merc)` — Mark as permanently lost
- `check_injury_recovery(roster, now) -> u32` — Heal all injured mercs whose `recover_at` has passed; returns count recovered. Called every tick from `tick_all_missions()` and on load

**Roster:**
- `roster_has_capacity(roster, guild_rank) -> bool` — Whether roster is below max (Deep simulator only; hiring in `input/deep_input.rs` does its own check and does not count lost mercs)
- `available_mercs(roster) -> Vec<&Mercenary>` — Filter to Available status (tests only)
- `purge_lost_mercs(roster) -> u32` — Remove acknowledged lost mercs

### `layers.rs`

**Difficulty:**
- `layer_power_thresholds(layer) -> LayerPowerThresholds` — Power requirements by layer (lookup table L1-25, linear scaling L26+)
- `mission_power_threshold(layer, mission_type) -> u32` — Convenience wrapper selecting the right threshold for a mission type

**Durations:**
- `mission_duration_secs(tier, mission_type) -> u64` — Base duration before modifiers (1h Supply Run to 40h Breakthrough)
- `effective_duration_secs(tier, mission_type, layer, persistent) -> u64` (in `missions.rs`) — Full pipeline: base * Familiarity (-15/-30/-45%) * Outpost (-25%) * Bridge (-2% per bridged layer below, capped at -30%). Gateway Expeditions skip all reductions (fixed 3 days)

**Familiarity:**
- `familiarity_gain(mission_type) -> u8` — Per-mission gain (Supply Run: 2, Recon: 5, Expedition: 15, Breakthrough: 15, Construction: 5)
- `apply_familiarity_gain(record, mission_type)` — Apply gain capped at 100
- `FamiliarityLevel::from_familiarity(pct)` — Unknown (0-24%), Mapped (25-49%), Familiar (50-74%), Mastered (75-100%)

**Infrastructure:**
- `infrastructure_build_cost(infra, layer) -> u32` — Warband Marks cost (scales with depth)
- `build_infrastructure(record, infra) -> Result<(), InfrastructureBuildError>` — Validate cleared + not duplicate, apply. Watchtower grants +40 familiarity on build.
- `mark_layer_cleared(persistent, layer)` — Set cleared flag and update deepest reached
- `is_frontier_layer(persistent, layer) -> bool` / `is_safe_layer(persistent, layer) -> bool` — Layer state queries (tests only)

### `missions.rs`

**Used by the game:**
- `maybe_refresh_mission_pool(session, persistent, now, rng) -> bool` — Every tick, on load, and after a launch: drop offers that no longer fit, add the missing ones, redraw all of them every 6 hours
- `run_softlock_safeguards(session, persistent, now, rng) -> bool` — Refresh recruits (24 hours or empty), remove lost mercs once all results are collected, and give a stuck company a way out
- `tick_all_missions(session, persistent, now, rng) -> MissionTickSummary` — Heal injuries and resolve missions that are due
- `resolve_mission(mission, session, persistent, now, rng)` — Outcome, Marks, casualties, levels, familiarity, clearing, infrastructure, Gateway
- `accelerate_missions(session, acceleration) -> u32` — Chrono Surge: move running missions closer to their end. Called after every batch of a surge, also when Esc skips the show

**Deep simulator and tests only:** `start_mission()`, `validate_squad_assignment()`, `tick_mission()`, `resolve_offline_missions()`, `daily_supply_run_resets_at()`, `is_daily_supply_run_available()`

### `persistence.rs`
- `load_deep() -> DeepState` — Read from `~/.quest/deep.json`, return default on error
- `save_deep(deep) -> io::Result<()>` — Write pretty-printed JSON

## Discovery

The Deep is discovered when the player defeats the last boss of Zone 11 (Avatar of Infinity, in the subzone The Endless) for the first time at P15+. This happens on the `BossDefeatResult::ExpanseCycle` event in `tick_stages.rs`. Unlike Haven and Soulforge which use per-tick random rolls, Deep discovery is a deterministic boss-kill trigger.

On discovery, `complete_discovery()` sets `deep.persistent.discovered = true`, creates 3 starter mercs, generates the first mission offers and recruits, and grants 50 Warband Marks. The code has higher amounts and better starters for higher guild ranks, but discovery always happens at Rank 1. There is no tutorial mission: "First Orders" was removed.

## Wall-Clock Time Model

Missions use `DateTime<Utc>` from chrono. The game tick does **not** simulate mission progress. Each tick that reaches stage 11c compares `Utc::now()` with every mission's `ends_at` and resolves the missions that are due, whether or not the Deep overlay is open. The result then waits in `pending_results` until the player collects it.

On load, `resolve_deep_offline()` runs the same `tick_all_missions()` once with the current time, then refreshes offers and recruits. Injuries from those missions start at load time, not when the mission ended.

A tick returns before stage 11c while the hero is fishing, and the main loop does not tick while a Storm Leviathan window is open. Missions that came due are resolved on the next tick that gets there.

## Integration Points

- **`core/tick.rs`**: `game_tick()` takes `deep: &mut DeepState`. Stage 11c ticks Deep missions. Note: `game_tick()` is `#[deprecated(note = "Use game_tick_with_context instead")]` — it is not the live call path. Production code (`main.rs`, chrono surge) calls `game_tick_with_context()`, which threads `deep` through the `TickContext` struct instead.
- **`core/tick_stages.rs`**: `process_combat_events()` triggers Deep discovery on `BossDefeatResult::ExpanseCycle` when `!discovered && prestige_rank >= DEEP_MIN_PRESTIGE_RANK`. Emits `TickEvent::DeepDiscovered`, sets `deep_changed` flag.
- **`core/tick_types.rs`**: `TickEvent::DeepDiscovered` variant, `TickResult::deep_changed` flag
- **`tick_events.rs`**: `TickFlags::deep_discovered` field, combat log message on discovery
- **`input/mod.rs`**: `[D]` keybind opens overlay when `deep.discovered`. Routes to `handle_deep()`.
- **`input/deep_input.rs`**: Deep overlay input handler (navigation, mission selection, collecting results). Builds and launches missions itself, see "Written but not connected" above
- **`input/types.rs`**: `GameOverlay::DeepDiscovery` variant; the Deep overlay itself is tracked via `DeepUiState.open` (set by `open_at_frontier()`), not a `GameOverlay` variant
- **`input/prestige_input.rs`**: Calls `deep.on_prestige()` after `perform_prestige()`
- **`main.rs`**: Loads/saves Deep state alongside Haven and Enhancement. Passes the Deep state to `game_tick_with_context()` (through `TickContext`) and `save_all()`
- **`main_helpers/persistence.rs`**: `save_all()` includes `deep` parameter, calls `save_deep()` when discovered
- **`main_helpers/offline.rs`**: `resolve_deep_offline()` completes missions that finished while game was closed
- **`ui/deep_scene.rs`** and the other `ui/deep_*.rs` files: Deep overlay rendering (Active, NewMission, Roster, Infrastructure, EventResponse, Recruit views)
- **`ui/deep_help.rs`**: The `?` help pages. Tables come from the constants in this module; update the text around them when a rule changes
- **`ui/stats_panel.rs`**: Marks the `[D]` entry while missions run and while results wait. **`ui/stats_prestige.rs`** draws the Deep panel
- **`achievements/`**: Deep-related achievements (discovery, layer milestones, guild ranks)

## Constants and Balance Reference

### Discovery
| Constant | Value | Notes |
|----------|-------|-------|
| `DEEP_MIN_PRESTIGE_RANK` | 15 | Same gate as Soulforge and Stormglass |

### Layer Ranges
| Tier | Layers |
|------|--------|
| Shallows | 1-3 |
| Warrens | 4-7 |
| Hollows | 8-12 |
| Sunken Reach | 13-18 |
| Abyss | 19-25 |
| Void | 26 and deeper |

### Power Thresholds (Breakthrough)
Layers 1-25 use a lookup table. Void (26+) scales linearly at +60/layer (Breakthrough). Sample values:

| Layer | Breakthrough | Expedition | Recon | Supply Run |
|-------|-------------|-----------|-------|-----------|
| 1 | 25 | 20 | 15 | 10 |
| 7 | 130 | 100 | 75 | 50 |
| 13 | 295 | 220 | 165 | 110 |
| 19 | 410 | 310 | 230 | 155 |
| 25 | 700 | 525 | 395 | 265 |
| 26+ | 700+60n | 525+45n | 395+35n | 265+25n |

### Mission Durations (Base, Before Modifiers)
| Tier | Supply Run | Recon | Expedition | Breakthrough | Construction |
|------|-----------|-------|------------|--------------|-------------|
| Shallows | 1h | 1h | 3h | 4h | 2h |
| Warrens | 2h | 3h | 9h | 12h | 6h |
| Hollows | 3h | 5h | 15h | 20h | 10h |
| Sunken Reach | 4h | 6h | 18h | 24h | 12h |
| Abyss | 5h | 8h | 24h | 32h | 16h |
| Void | 6h | 10h | 30h | 40h | 20h |

### Duration Modifiers (Multiplicative)
| Source | Reduction |
|--------|-----------|
| Outpost (on this layer) | -25% |
| Familiarity: Mapped | -15% |
| Familiarity: Familiar | -30% |
| Familiarity: Mastered | -45% |
| Bridge (per bridged layer below) | -2%, capped at -30% |

Gateway Expeditions are always exactly 3 days — no infrastructure or familiarity reductions apply.

### Mercenary Stats
Stats are rolled once, when a merc is created: archetype base plus quality bonus, +/-10% per stat.

Levels work the same for every archetype. A merc at level N reaches level N+1 when its total of completed missions reaches 3 + 2N (5, 7, 9, ...), whatever the mission type and outcome. Each level adds 3 to effective Power and 2 to effective Resilience. The game sets no upper limit.

The per-archetype growth table (`archetype_growth_per_level()`), the XP curve `200 * level^1.3`, and the level limit of 20 in `apply_merc_xp()` are not used by the game.

### Recruit Quality Distribution by Rank
| Rank | Common | Uncommon | Rare | Elite | Pool Size |
|------|--------|----------|------|-------|-----------|
| 1 | 100% | 0% | 0% | 0% | 3 |
| 2 | 60% | 40% | 0% | 0% | 4 |
| 3 | 30% | 50% | 20% | 0% | 4 |
| 4 | 0% | 40% | 50% | 10% | 5 |
| 5 | 0% | 20% | 50% | 30% | 5 |

### Familiarity Gain Per Mission
| Mission Type | Gain |
|-------------|------|
| Supply Run | +2 |
| Recon | +5 |
| Expedition | +15 |
| Breakthrough | +15 |
| Construction | +5 |

## Fracture Zone Unlocks

Deep layer breakthroughs unlock fracture zones for the main game's zone progression:

| Deep Layer | Fracture Zones | Region Name |
|-----------|---------------|-------------|
| 3 | Zones 12-14 | The Red Fault |
| 7 | Zones 15-17 | The Mirror Scar |
| 12 | Zones 18-20 | The Black Mouth |
| 18 | Zones 21-23 | The Hollow Throne |
| 25 | Zones 24-26 | The Wailing Reach |
| 30 | Zones 27-30 | The Origin Wound |

When a breakthrough clears one of these layers, `DeepPersistent.fracture_zone_cap` is raised to the new maximum zone, and `pending_fracture_region_unlock` is set to the corresponding `FractureRegion` variant. The game tick consumes this pending unlock to show a world-event modal to the player.

## Extension Guide

### Adding a New Layer Tier
1. Add variant to `LayerTier` enum in `types.rs`
2. Add its layers to `LayerTier::from_layer()`
3. Add `display_name()` match arm
4. Add power thresholds to `layer_power_thresholds()` lookup table in `layers.rs`
5. Add base durations to `mission_duration_secs()` match in `layers.rs`
6. Add event templates for the new tier in event generation

### Adding a New Infrastructure Type
1. Add variant to `Infrastructure` enum and its `ALL` slice in `types.rs`
2. Implement `display_name()`, `description()`, `duration_reduction()` match arms in `types.rs`. `duration_reduction()` alone changes nothing in the game: an effect on mission length goes into `effective_duration_secs()` in `missions.rs`
3. Add cost formula to `infrastructure_build_cost()` in `layers.rs`
4. Add special-on-build logic (like Watchtower's familiarity bonus) to `build_infrastructure()` in `layers.rs`
5. Add a `Construction(Infrastructure::YourType)` arm to `mission_description()` in `missions.rs` and to `narratives.rs`. Offers come from `Infrastructure::ALL` by themselves
6. Update UI to display the new infrastructure type

### Adding a New Check-In Event Template
Events are not connected: a new template will not show up in the game until the launch code in `input/deep_input.rs` generates events.

1. Define event with title, description, and 2-3 `EventChoice` entries
2. Set `auto_resolve_choice` to the safest non-gated choice (must not have `is_risky: true`)
3. Set `required_archetype` on archetype-gated choices
4. Mark risky choices with `is_risky: true` and optionally `unlocks_bonus_event: true` for chaining
5. Register the template in the event selection pool for appropriate layer tiers

### Adding a New MercArchetype
1. Add variant to `MercArchetype` enum and `ALL` slice in `types.rs`
2. Add `display_name()` and `base_stats()` match arms in `types.rs`
3. Add archetype primary flags in `archetype_primary_flags()` in `mercenaries.rs`
4. Add growth rates in `archetype_growth_per_level()` in `mercenaries.rs` (the match must be complete, but the game does not use them)
5. Add name epithets table in `mercenaries.rs`
6. Update `available_archetypes()` rank gating in `mercenaries.rs`
7. Add archetype-gated event choices in event templates

## Known Invariants and Gotchas

- **`GuildRank(0)` is invalid** — Methods index into `GUILD_RANK_STATS` with `self.0 - 1`, which panics for rank 0. Always use `GuildRank::MIN` (rank 1) as the minimum.
- **`frontier_layer()` when all layers cleared** — Returns `deepest_layer_reached + 1`, not 1.
- **`layer_record(0)` returns `None`** — Layers are 1-based throughout. Index 0 is explicitly handled.
- **Serde for `DateTime<Utc>`** — Requires the `serde` feature in the `chrono` dependency (`Cargo.toml`).
- **Recruit cost rounding** — All Warband Marks costs for recruits are rounded to the nearest 5 for cleaner display.
- **Injury recovery is wall-clock** — Injuries store a `recover_at: DateTime<Utc>` and heal via `check_injury_recovery()` each tick and on load, even when no missions run. Legacy `missions_remaining` counters migrate on deserialization (6h per mission).
