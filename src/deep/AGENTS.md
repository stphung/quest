# The Deep — Mercenary Expedition System

An endgame (P15+) system where players recruit and manage a mercenary company, sending squads on long-duration missions (1-72 hours before layer modifiers, real-time wall-clock time) into a vast underground structure.

All heroes share one company. Missions run while the game is closed, and finished ones wait for the player without a time limit.

**Written but not connected.** The game and the Deep simulator launch missions with `launch_mission()`, which gives every mission an empty event list. `start_mission()` and `validate_squad_assignment()` are used only by the tests. In the running game there are therefore no check-in events, no minimum Power, and no required archetype (offers still carry `required_archetype`, but no screen shows it). Whether to finish or remove this is an open question in `docs/open-questions.md`.

## Module Structure

```
src/deep/
├── mod.rs          — Public API re-exports
├── types.rs        — All data structures, enums, constants, and helper methods
├── mercenaries.rs  — Merc generation, recruit pools, promotion, injuries, roster management
├── missions.rs     — Mission offers, ticking, resolution, merc levels, safeguards
├── squad.rs        — What a squad gets out of a mission: Power, chance, time, Marks
├── texts.rs        — What the screens say about these rules, as plain text
├── events.rs       — Check-in event generation and resolution (not connected)
├── economy.rs      — Warband Marks economy, rewards, costs
├── layers.rs       — Layer difficulty, familiarity system, infrastructure, mission durations
├── discovery.rs    — Discovery logic (complete_discovery), starter roster init
├── narratives.rs   — Mission narrative text for the detail panel and the result screen
└── persistence.rs  — Save/load from ~/.quest/deep.json
```

## Persistence Model

One account-level file, `~/.quest/deep.json`, holds the whole `DeepState`; nothing is in the character save. **All of it survives prestige.** `DeepState::on_prestige()` only advances the generation counter and adds a `GenerationRecord`.

| Struct | Holds |
|--------|-------|
| `DeepPersistent` | Discovery, guild rank, layers, Gateway, Fracture cap, Power Core clocks |
| `DeepSession` | Marks, roster, missions, offers, recruits, log, totals |

## State

`DeepState` (`types.rs`) is `persistent: DeepPersistent` plus `session: DeepSession`. `session` is saved under the key `prestige`, its name before it survived prestiges.

- `persistent.layers` grows on demand: `layer_record_mut(index)` creates missing layers, `layer_record(index)` returns `None` for them
- `persistent.fracture_zone_cap` and `pending_fracture_region_unlock` drive the Fracture zones, see below
- `persistent.guild_upgrade_cost` and `first_orders_queued` are left over in the save format and have no effect
- `session.pending_results` holds finished missions until the player collects them; `session.warband_log` the last 10 outcomes
- `session.total_*` never reset, so a `GenerationRecord` holds running totals, not those of one generation. No screen shows the records
- `MissionResult::xp_earned` is always 0 and `item_ilvl` always `None`: missions give the hero nothing directly
- `DeepUiState` is the overlay's runtime state and is not saved

The enums in here are in save files. Keep variants the game no longer sets, such as `MissionStatus::Preparing` and `Failed`.

## Rules

The numbers live in the code and in [openspec/specs/deep/spec.md](../../openspec/specs/deep/spec.md). This is what they don't show at a glance.

### Guild rank
Stats come from `GUILD_RANK_STATS`. Going up a rank needs **both** the layer breakthrough and the Marks; `try_upgrade_guild_rank()` checks both. `GuildRank::concurrent_missions()` is the raw table value: use `effective_concurrent_missions()`, which gives a Rank 1 guild its second slot once Layer 3 is cleared.

### Mercenaries
- Stats are rolled once, when a merc is created: archetype base plus quality bonus, +/-10% per stat. What each class does for a squad, once per squad, is in the constants of `squad.rs`: Scout or Saboteur less time, Vanguard and Medic less harm, and with a Medic a loss becomes an injury. The best `expertise` in the squad adds to the Marks. Resilience counts up to `RESILIENCE_CAP`
- A merc at level N reaches N+1 when its total of completed missions reaches a multiple of 3 + 2N, whatever the mission type and outcome (`apply_squad_progression()` in `missions.rs`). A level adds 3 to effective Power and 2 to effective Resilience. There is no upper limit
- `stats_at_level()`, `xp_to_next_level()`, `apply_merc_xp()` and `archetype_growth_per_level()` are an older leveling design that only the tests use. So are `RecruitQuality`, `xp_reward()` and `merc_xp_*()` in `economy.rs`
- Promotion raises the quality tier. `can_promote()` checks missions completed, guild rank and Marks; `promote_merc_by_id()` applies it. The price is fixed per merc and tier, so asking again does not change it
- Injuries use `InjurySeverity::Moderate`, or `Severe` when a Medic prevented a loss. They recover on wall-clock time, counted from the end of the mission, so that a fully injured roster can't lock the player out. Old saves with `missions_remaining` are converted on load (`MercStatusCompat`)
- Lost mercs stay in the roster until all results are collected, then `purge_lost_mercs()` removes them

### Missions
- Offers cover the frontier and the two layers before it: Supply Run, Recon and Expedition for each layer, every missing infrastructure on a cleared one, and the frontier's Breakthrough. The Gateway Expedition is offered from Layer 30 until one succeeds
- `available_mission_count()` is a minimum. The pool is usually larger
- `squad_forecast()` (`squad.rs`) gives the Power, chance, time and Marks of a squad for an offer. The launch screens show it and `launch_mission()` uses it, so don't work out any of these in the UI. The time is fixed at launch
- An offer's `duration_secs` is its time without a squad. `maybe_refresh_mission_pool()` keeps it equal to `offer_duration_secs()`, so a new Outpost, Bridge or familiarity level counts at once. `min_squad_power` sets the odds but is not enforced
- `recommended_archetype` is drawn at random and adds 10% Power on missions that can fail. A running `Mission` keeps it, because the outcome is rolled at the end
- `effective_duration_secs()` multiplies base, familiarity, Outpost and Bridge factors. The Gateway Expedition always takes exactly 3 days
- Opening the Gateway clears Layer 30, so that Layer never has a Breakthrough. `tick_all_missions()` makes up for it in saves where the Gateway is open but Layer 30 isn't cleared
- Supply Runs and Construction always succeed and never hurt anyone

### Texts
`texts.rs` holds what the screens say about the rules, built from the constants, without colours or places. Change a rule and its text here, not in `src/ui`. Another client of the library gets them as they are:

| Function | Says |
|---|---|
| `class_effect()` | what a class does for its squad |
| `resilience_note()`, `expertise_effect()` | how far Resilience counts, what Expertise is worth |
| `roster_full_advice()`, `mission_slots_full_text()` | what brings more room, if anything does |
| `mission_hint()`, `recommended_class_hint()`, `forecast_text()` | what a mission is for, what the recommended class adds, how it will likely end |
| `familiarity_effect()` | what a familiarity level does |
| `building_effect()`, `building_lasts()`, `bridges_effect()` | what a building does, on which Layer and until when |
| `layer_outlook()` | whether, and how long, a cleared Layer gets missions |

`layer_gets_missions()` and `clearing_mission()` in `layers.rs` give the facts behind the last one.

### Infrastructure
Each type can be built once per layer, and only while the layer is one of the two before the frontier. The Watchtower's auto-resolve bonus needs check-in events, so in the game it only gives its familiarity.

## Key Functions

The game calls these in `missions.rs`:
- `launch_mission()` — Take the price, take the offer off the list and add the running mission. The caller then refills the offers
- `maybe_refresh_mission_pool()` — Every tick, on load, and after a launch: drop offers that no longer fit, add the missing ones, redraw all of them every 6 hours. If the player can afford no offer, one Supply Run becomes free
- `run_softlock_safeguards()` — Refresh recruits (24 hours or empty), remove lost mercs once all results are collected, and give a stuck company a way out
- `tick_all_missions()` — Heal injuries and resolve missions that are due, in the order they ended and as of that time
- `resolve_mission()` — Outcome, Marks, casualties, levels, familiarity, clearing, infrastructure, Gateway
- `accelerate_missions()` — Chrono Surge: move running missions closer to their end, but not past the present, because injuries count from there and heal in real time. Called after every batch of a surge, also when Esc skips the show

Only the tests call `start_mission()`, `validate_squad_assignment()`, `tick_mission()`, `resolve_offline_missions()` and everything in `events.rs`. Only tests call `is_daily_supply_run_available()`: the game has no free daily run.

## Discovery

The Deep is discovered when the player defeats the last boss of Zone 11 (Avatar of Infinity, in the subzone The Endless) for the first time at P15+. This happens on the `BossDefeatResult::ExpanseCycle` event in `tick_stages.rs`. Unlike Haven and Soulforge which use per-tick random rolls, Deep discovery is a deterministic boss-kill trigger.

On discovery, `complete_discovery()` sets `deep.persistent.discovered = true`, creates 3 starter mercs, generates the first mission offers and recruits, and grants 50 Warband Marks. The code has higher amounts and better starters for higher guild ranks, but discovery always happens at Rank 1. There is no tutorial mission: "First Orders" was removed.

## Wall-Clock Time Model

Missions use `UtcTime` from `core/clock.rs`. The game tick does **not** simulate mission progress. Each tick that reaches stage 11c compares `UtcTime::now()` with every mission's `ends_at` and resolves the missions that are due, whether or not the Deep overlay is open. The result then waits in `pending_results` until the player collects it.

On load, `resolve_deep_offline()` runs the same `tick_all_missions()` once with the current time, then refreshes offers and recruits. A mission resolves as of its `ends_at`, so its injuries heal from there, the same as with the game open.

A tick returns before stage 11c while the hero is fishing, and the main loop does not tick while a Storm Leviathan window is open. Missions that came due are resolved on the next tick that gets there.

## Integration Points

- **`core/tick.rs`**: Stage 11c of `game_tick_with_context()` ticks Deep missions. `deep` comes in through `TickContext`
- **`core/tick_stages.rs`**: `process_combat_events()` triggers Deep discovery on `BossDefeatResult::ExpanseCycle` when `!discovered && prestige_rank >= DEEP_MIN_PRESTIGE_RANK`. Emits `TickEvent::DeepDiscovered`, sets `deep_changed` flag.
- **`core/tick_types.rs`**: `TickEvent::DeepDiscovered` variant, `TickResult::deep_changed` flag
- **`tick_events.rs`**: `TickFlags::deep_discovered` field on discovery
- **`input/mod.rs`**: `[D]` keybind opens overlay when `deep.discovered`. Routes to `handle_deep()`.
- **`input/deep_input.rs`**: Deep overlay input handler (navigation, mission selection, collecting results). Launches with `launch_mission()`
- **`input/types.rs`**: `GameOverlay::DeepDiscovery` variant; the Deep overlay itself is tracked via `DeepUiState.open` (set by `open_at_frontier()`), not a `GameOverlay` variant
- **`input/prestige_input.rs`**: Calls `deep.on_prestige()` after `perform_prestige()`
- **`main.rs`**: Loads/saves Deep state alongside Haven and Enhancement. Passes the Deep state to `game_tick_with_context()` (through `TickContext`) and `save_files()`
- **`main_helpers/persistence.rs`**: `save_files()` includes `deep` parameter, calls `save_deep()` when discovered
- **`main_helpers/offline.rs`**: `resolve_deep_offline()` completes missions that finished while game was closed
- **`ui/deep_scene.rs`** and the other `ui/deep_*.rs` files: Deep overlay rendering (Active, NewMission, Roster, Infrastructure, EventResponse, Recruit views)
- **`ui/deep_help.rs`**: The `?` help pages. Tables come from the constants in this module; update the text around them when a rule changes
- **`ui/stats_panel.rs`**: Marks the `[D]` entry while missions run and while results wait. **`ui/stats_prestige.rs`** draws the Deep panel
- **`achievements/`**: Deep-related achievements (discovery, layer milestones, guild ranks)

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

When one of these layers is cleared (Layer 30 by the Gateway Expedition, the others by a Breakthrough), `DeepPersistent.fracture_zone_cap` is raised to the new maximum zone, and `pending_fracture_region_unlock` is set to the corresponding `FractureRegion` variant. The game tick consumes this pending unlock to show a world-event modal to the player.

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
2. Implement `display_name()`, `description()`, `duration_reduction()` match arms in `types.rs`. `duration_reduction()` alone changes nothing in the game: an effect on mission length goes into `effective_duration_secs()` in `missions.rs`. Describe the effect in `texts.rs`
3. Add cost formula to `infrastructure_build_cost()` in `layers.rs`
4. Add special-on-build logic (like Watchtower's familiarity bonus) to `build_infrastructure()` in `layers.rs`
5. Add a `Construction(Infrastructure::YourType)` arm to `mission_description()` in `missions.rs` and to `narratives.rs`. Offers come from `Infrastructure::ALL` by themselves
6. Update UI to display the new infrastructure type

### Adding a New Check-In Event Template
Events are not connected: a new template will not show up in the game until `launch_mission()` generates events.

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
7. Give it an effect in `squad.rs` (or `apply_mission_casualties()` for harm) and a line in `texts::class_effect()` and the help page
8. Add archetype-gated event choices in event templates

## Known Invariants and Gotchas

- **`GuildRank(0)` is invalid** — Methods index into `GUILD_RANK_STATS` with `self.0 - 1`, which panics for rank 0. Always use `GuildRank::MIN` (rank 1) as the minimum.
- **`frontier_layer()` when all layers cleared** — Returns `deepest_layer_reached + 1`, not 1.
- **`layer_record(0)` returns `None`** — Layers are 1-based throughout. Index 0 is explicitly handled.
- **Saved times** — `UtcTime` writes itself in a fixed form that older versions can read. Don't change it.
