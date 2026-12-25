# Vessel — Act 2 Launch Gate & Voyage

The dark-shipped Act 2: after Zone 50 falls, a signal from a living branch of Yggdrasil is discovered; burning 250,000 Prestige Ranks launches the Vessel into a wall-clock crossing (the Voyage) toward that branch, the Tree. Crossing after crossing then carries the people of the dying world over (the ferry era). Fully implemented but switched off by default behind a compile-time kill-switch — see [The Act 2 Kill-Switch](#the-act-2-kill-switch).

What Act 2 does, with every number a player can notice, is in [the spec](../../openspec/specs/vessel-act2/spec.md). Its `Known gap` paragraphs say where the code falls short of the design. Why it was built this way is in the [main design](../../openspec/changes/archive/the-vessel-act2/design.md) and in the dated `*-act2-*` folders next to it.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Kill-switch (`ACT2_ENABLED`, `act2_enabled()`), launch gate (`can_launch`, `perform_launch`), whisper rotation, `on_voyage()`, `VoyageUiState`/`VoyageView` (transient UI state), `Pages`/`ScenePlay`/`SceneModal` (saved in `VoyageState`) |
| `transition.rs` | The 5-beat launch transition (spec 4): authored beat content and `LaunchTransitionState`, played once between the launch burn and the first Voyage frame |
| `route.rs` | The static authored route graph: 38 waypoints, 45 roads, 8 rumors, 4 chapters, 7 junctions — a spine-and-diamond DAG from the Last Harbor to the Roots of Light |
| `voyage.rs` | `VoyageState` — the whole crossing's state machine: lazy wall-clock tick, phases (Traveling/Drifting/HoldingStation/Arrived), trim, the provisions gauge, arcs, mail, refits, night resolution. **Hope was retired** — the Ward yard (`colony.rs`) is Act 2's attrition lever now |
| `souls.rs` | The 8-person authored roster: stations (Helm/Tender/Watch), affinities, arcs (3 beats + resolution), junction counsel lines |
| `scenes.rs` | Arrival scene content: beats + state-conditioned color lines + payout, one `SceneDef` per waypoint; drift-recovery scenes per chapter; the finale |
| `weather.rs` | Void weather (Current/SilenceBank/Squall) — a pure function of `(voyage_seed, game-hour)`, no stored state. `weather_on_road()` is what acts on the ship; `weather_on_chart()` is the picture, limited to 4 |
| `nights.rs` | Night typing and outcomes (Quiet/Cold/Hungry/Singing/Strange), the watch-standing outcome matrix |
| `pilgrims.rs` | 5 authored pilgrim ships on cyclic scripted routes; hailing (each ship once per crossing) |
| `letters.rs` | 12 sequenced "Letters From Home" plus the Last Letter and the Going-Dark event |
| `refits.rs` | 3 A/B refit door pairs (6 refits), offered at the first 3 distinct shipyards of the maiden voyage. A scarred hull can be mended there instead. Ferry runs keep them |
| `junction.rs` | `RoadCard` — computed display data for a junction's roads (final prices, stops, rumor annotations, soul counsel, affordability) |
| `persistence.rs` | `voyage-<id>.json` and `colony-<id>.json` save/load, one of each per hero, plus reading the single `voyage.json`/`colony.json` of older versions |
| `recovery.rs` | `open_crossing()`: what `main.rs` loads a hero's voyage and colony with. Decides the way on when a file is missing or damaged, and writes the one message about it |
| `colony.rs` | `ColonyState` — the ferry loop's persistent spine (`colony-<id>.json`): souls delivered/remaining, the three yard tracks (Drive/Shipwright/Ward levels) and their `Salvage` economy, districts, world milestones, dimming order, records, era end and its one-shot epilogue (`era_end_shown`, `take_era_end_playback()`), and the Dock phase (`DockState`, Riftglass charge — spec 9 addendum). Survives every crossing where the voyage is replaced |

Comments in this module say "spec N" or "sub-project N". They mean these parts of the main design:

| N | Part of the main design |
|---|---|
| 1 | Vessel Launch Gate & Construction Overlay |
| 2 | The Route & the Waypoints |
| 3 | The Souls — Roster, Stations, Arcs, and the Wind |
| 4 | Arrival Scenes — Delivery, Payoffs, Refits, and the Threats (for the launch transition: Vessel Mode Transition & Basic Voyage Shell) |
| 5 | Underway — Weather, Trim, and the Watch |
| 6 | Letters From Home & the Going-Dark |
| 7 | The Arrival |
| 8 | The Price of Passage |
| 9 | The Ferryman — The Reckoning & the Colony |
| 10 | Pace & Rations — the naming pass |

## The Act 2 Kill-Switch

`vessel::ACT2_ENABLED: bool = false` (in `mod.rs`) is the compile-time default. `vessel::act2_enabled()` is the runtime check used everywhere: it OR's the constant with the `QUEST_ACT2=1` environment variable, cached once in a `OnceLock` (so changing the env var mid-process has no effect).

While disabled: no discovery modal, no ticker whispers, no stats-panel row, no `[V]` hotkey, no path to the launch burn — the Vessel itself is invisible. **One deliberate exception (ruling, 2026-07-13): the fourteen Vessel achievements stay visible (locked) in the achievement browser while dark** — the kill-switch gates *entry into the act*, not the existence of its milestones; the locked rows act as a teaser. They are unearnable while dark (every unlock path is behind `act2_enabled()`-gated code). The text of the Loom's endless pattern also names the Vessel, from P75,000 on (`ui/loom_scene.rs`). **Zone 50 detection still sets `GameState::vessel_signal_discovered` in saves even when the kill-switch is off**, so already-qualified players light up the instant Act 2 is enabled later — this is why the flag-set in `tick_stages.rs` is *not* itself gated on `act2_enabled()`, only the events/UI that surface it are.

Enabling Act 2 for real is a one-line flip of `ACT2_ENABLED` to `true` (with a matching update to the release-guard test `act2_kill_switch_is_off_for_release` in `mod.rs`). For local preview/testing without recompiling, set `QUEST_ACT2=1`.

## Key Types

### `GameState` fields (`core/game_state.rs`, documented fully in `src/core/AGENTS.md`)
- `vessel_signal_discovered: bool` — persistent; set the first time the Zone 50 final boss falls
- `vessel_launched: bool` — persistent; set by `perform_launch()`
- `vessel_arrived: bool` — persistent; set by `main.rs` when the first finale opens (`VoyageState::take_finale_playback()`)
- `vessel_transition_played: bool` — persistent; set once the 5-beat launch transition (`transition.rs`) has played through to its end. While `vessel_launched && !vessel_transition_played`, `main.rs`'s `'game_loop` shows the transition instead of the Voyage
- `vessel_last_whisper_at: u64` — transient; play-time seconds when the last ticker whisper fired
- `last_crossing_complete: bool` — persistent; set by the **Last Crossing** (the arrival whose delivery empties the world, `ColonyState::era_over()`): the multi-beat era-end epilogue (`ColonyState::take_era_end_playback()`, one-shot via the colony-persisted `era_end_shown`) plays from `main.rs`'s clear-screen drain, no Dock phase is entered and no further jump is offered; the Dock view shows the quiet harbor and the Record keeps the era's settled account. Act 3's real gate, alongside `vessel_arrived` (specced in `openspec/specs/vessel-act2/spec.md`, "The Last Crossing Ends The Era")

### `LaunchTransitionState` (`transition.rs`)
Transient (not serialized — an interrupted transition just restarts at beat 1 the next time the game runs, since `vessel_transition_played` is the only durable record) progress through the 5 authored beats (Farewell/Unweaving/Construction/Launch/Void). `advance()` steps `beat` and returns `true` once the final beat's Enter press should complete the transition. Beat content (`beat(n) -> &Beat`) is static — the sequence always plays identically regardless of how the player reached launch.

### `VoyageUiState` / `VoyageView` / `Pages` (`mod.rs`)
`VoyageUiState` is transient (not serialized) UI state for the Crossing screen — it lives alongside the voyage like `DeepUiState` does for the Deep. `Pages` holds what the player has yet to read. It is a field of `VoyageState`, so the voyage file keeps it. Only the epilogue is left out of the save, because it counts as played once it opens.
```rust
pub struct VoyageUiState {
    pub view: VoyageView,
}

pub struct Pages {
    pub scene: Option<ScenePlay>,            // multi-beat arrival/finale scene being read
    pub message: Option<SceneModal>,         // one-line moment being read
    pub waiting: VecDeque<SceneModal>,       // queued moments shown one at a time
}

pub enum VoyageView {
    Chart, Junction { selected }, Trim { selected }, Rumors { scroll },
    Souls { selected }, Watch { selected }, Farewell { selected },
    Manifest { scroll }, Keepsake { x, y }, Record { scroll }, // arrived-only, spec 7
    Reckoning { scroll }, Dock { confirm_pending },            // colony numbers + wormhole dock, spec 9
}
```

### `VoyageState` (`voyage.rs`)
The whole crossing. Persisted to `voyage-<id>.json` via `persistence.rs`. Key fields: `phase: VoyagePhase`, `trim: Trim`, `provisions: f64` / `provisions_cap: f64`, `visited: Vec<WaypointId>`, `untaken: Vec<RoadId>`, `souls: Vec<SoulState>`, `refits: Vec<RefitId>`, `log: Vec<LogEntry>`, plus per-system bookkeeping (rumors, night assignments, letters, weather-derived silence tracking). (Legacy `hope`/`long_silence`/`hard_rations` fields on older saves are ignored on load — the hope system is retired.)

```rust
pub enum VoyagePhase {
    Traveling { road, departed_at_min, progress_days },
    Drifting { road, progress_days, since_min },      // hold ran dry mid-road
    HoldingStation { waypoint, arrived_at_min, scene_state, arrived_by },
    Arrived { at_min },                                // reached the Tree
}
```

Key methods: `begin()`, `tick(now)` (lazy wall-clock advance), `play_arrival_scene()`, `depart(road_id)`, `set_trim()`, `set_station()`, `accept_ask()` / `decline_ask()` / `farewell()` / `mark_lost()`, `buy_rumor()`, `hail()`, `take_finale_playback()`. `delivered()` is the one rule for how many people a crossing brings to the Tree, and `letters_held()` for which letters it has; don't work either out again from `passengers` or `visited`.

### `Trim` (`voyage.rs`)
The one posture dial (player-facing **Pace**): `Run`/Grueling (faster, hungrier), `Cruise`/Steady (default), `Quiet`/Easy (slower, thriftier, hears silence-banks), `Mourn`/Restful (slowest, **thriftiest hold** — 0.80× burn, its identity now that hope is retired). Composes into leg time and provisions burn alongside station bonuses — see `time_mult_with()` / `provisions_mult_with()`.

### `SoulState` / `SoulStatus` / `SoulId` (`voyage.rs` state, `souls.rs` content)
`SoulStatus`: `Aboard`, `Declined` (permanent), `Ashore` (farewelled, remembered), `Lost` (only the Thorns outcome in `apply_threat()` calls `mark_lost()`). A soul's `arc_beat` advances through `SoulDef::arc` (3 beats + a resolution) as `rest_minutes` accumulates (`ARC_BEAT_REST_DAYS` days), gated by an `ArcTrigger` (`Aboard`, `ReachChapter`, `VisitFeature`, `VisitWaypoint`).

### `WaypointId` / `RoadId` / `RumorId` / `Chapter` / `Feature` / `Waypoint` / `Road` (`route.rs`)
Ordinal newtypes indexing static tables (`WAYPOINTS`, `ROADS`, `RUMORS`). `Chapter`: Shallows → DriftRoads → StarlessDeep → RootsOfLight, each ending at a single gateway waypoint. `Feature`: `Harbor`, `Shipyard`, `RestStop`, `WayStation`, `LanternSite`, `SoulCandidate`.

### `RoadCard` (`junction.rs`)
Fully-composed display data for one road out of a junction: final integer price at current trim, rounded days label, known + rumor-revealed stops, authored character tags, soul counsel lines, named threat (if any), `affordable`/`selectable`.

### `WeatherObj` / `WeatherKind` (`weather.rs`), `NightKind` / `NightOutcome` (`nights.rs`), `RefitId` / `RefitPair` (`refits.rs`), `PilgrimShip` (`pilgrims.rs`), `LetterDef` (`letters.rs`), `SceneDef` / `ColorKey` (`scenes.rs`)
Content/read-model types for each sub-system; see their file headers for the authoring rules (weather and nights are pure functions of `(voyage_seed, hour/day)` — no stored state, so offline resolution and live play always see identical results).

## How It Works

### The Launch Gate (sub-project 1)
1. **Discovery**: the first time the player defeats the Zone 50 final boss (`BossDefeatResult::LoomZoneCycle { zone_id: 50 }`), `tick_stages.rs::process_combat_events` sets `state.vessel_signal_discovered = true` and emits `TickEvent::VesselSignalDiscovered` — unconditionally, not gated on `act2_enabled()` (see kill-switch note above).
2. **Whispers**: once discovered and until launch, `tick_stages::tick_vessel_whispers()` (tick Stage 12c, gated on `act2_enabled()`) emits an atmospheric `TickEvent::VesselWhisper` roughly every `WHISPER_INTERVAL_SECONDS` (60s) of play time, rotating deterministically through `VESSEL_WHISPERS` by `whisper_message(index)`.
3. **Gate**: `can_launch(state, completed_patterns)` requires all five: signal discovered, not already launched, `ascension_level >= LAUNCH_REQUIRED_ASCENSION` (X), `completed_patterns >= LAUNCH_REQUIRED_PATTERNS` (28), and `prestige_rank >= LAUNCH_PR_COST` (250,000).
4. **Burn**: `perform_launch()` subtracts `LAUNCH_PR_COST` from `prestige_rank` in one all-or-nothing action, recalculates prestige bonuses, and sets `vessel_launched = true`. No partial spend — it's refused entirely if any gate is unmet.
5. **Transition**: before the Voyage takes the screen, the 5-beat launch transition (`transition.rs`) plays once — see below.

### The Launch Transition (sub-project 2, spec 4)
While `vessel_launched && !vessel_transition_played`, `main.rs`'s `'game_loop` renders `ui::vessel_scene::render_launch_transition()` instead of ticking the Voyage: a full-screen, Enter-advanced sequence of 5 authored beats (Farewell → Unweaving → Construction → Launch → Void), animated as "Ignition" by `src/ui/vessel_transition_fx.rs` — pulsing text glow, sonar rings, warp streaks on the last two beats, and an ignition flash dissolving into the Void where the ship art resolves out of the starfield. The animation is deterministic per `(beat, elapsed_ms)`, so it stays snapshot-testable with a frozen UI clock. There is no Esc — launch was already confirmed. `LaunchTransitionState::advance()` steps the local (transient, not serialized) beat counter; once the final beat's Enter press returns `true`, `state.vessel_transition_played` is set (persistent) and the loop falls through to the normal Voyage init on its next iteration. An interrupted transition (game closed mid-sequence) simply restarts at beat 1 the next time the game runs, since the transient beat counter isn't saved — the durable `vessel_transition_played` flag is the only thing that matters for "has this ever been seen."

### The Voyage (sub-project 2+)
Once `vessel_launched && vessel_transition_played` (and `act2_enabled()`), `main.rs`'s game loop hands control to the Voyage: Act 1 does not tick, and the Crossing screen owns rendering and input.

- **Lazy tick, whole game-minutes**: `VoyageState::tick(now)` computes elapsed game minutes since `launched_at` and steps `step_minute()` in a loop until caught up. This makes `tick(t2)` produce bitwise-identical state to `tick(t1); tick(t2)` — the "offline equivalence" property that lets long absences resolve exactly like live play. The clock is `GAME_MINUTES_PER_REAL_MINUTE = 2.64` (a sea-day passes in ~9 real hours), so the maiden voyage's 36 to 44 sea-days are **about two real weeks**. The campaign's ramp is *earned*, not compressed: the clock never changes, only the Drive level shortens each crossing. Fixtures and tests express exact offsets through `real_duration_for_game_minutes()` so they are scale-agnostic.
- **Auto-sail (pacing)**: a mid-crossing port with no decision — exactly one road out, no recruit ask, no refit door — gets a `PORT_CALL_GAME_MINUTES` port call, then the ship sails herself (except at the Thorn Run, when its scene would take a soul); the arrival scene is played by the engine and queued in `unread_scenes` for the ferryman to read on return (drained one at a time by `main.rs`). A port the hero knows from an earlier crossing (`charted`) only adds to the sums in `passed` instead: `take_next_unread_scene()` turns them into one page when the player returns, else `take_finale_playback()` puts them on its first page. Measure what a scene gives or takes before and after it plays, never from its `payout_note`. On the **maiden voyage** (crossing 1) decisions hold the ship: junctions, asks, refit doors, and the pier (`arrived_by: None`). On a **ferry run** (crossing 2+, `crossing_number > 1`) the whole crossing is hands-off: every port, the pier included, gets the port call, and then she sails on, taking the first road at a junction (or the cheapest, when the hold can't pay for the first), so the crossing completes autonomously in Drive-scaled time. The passenger load never changes the burn: `provisions_mult_with()` ignores it on ferry runs, and the maiden voyage carries no passengers.
- **Route**: a spine-and-diamond DAG (`route.rs`) — branches split at 7 junctions and rejoin within the same chapter; each chapter ends at a single gateway waypoint; the Tree (`ROUTE_SINK`, waypoint 37) is the graph's only sink.
- **Gauges**: `provisions` (burn while traveling, composed from trim × tender-station × scars × weather; running dry drifts in place). Speed = Drive × Pace × helm-station × Storm Sail. (Hope, the old "wind" gauge, is **retired** — see the note in the file table.)
- **Affordability invariant**: at every junction, the cheapest outgoing road never costs more than `DRIFT_RECOVERY_PROVISIONS` (25) at Steady with a sound hull — asserted in `route.rs` tests — and `road_selectable()` keeps that road open whatever the hold has. So running the hold dry always means drifting in place (36 game hours), never getting stuck.
- **Souls**: recruit asks block departure until answered; stations (Helm/Tender/Watch) grant multipliers; arcs pay rumors (and fire as log moments) on a rest-day timer; farewelling frees a crew seat; loss comes only from the Thorns scene.
- **Refits**: the first 3 distinct shipyards of the maiden voyage each offer one A/B door (`REFIT_PAIRS`), or to mend a scarred hull instead; picking one closes the other. Ferry runs are offered nothing, but `begin_ferry(&before, ..)` keeps the ship: `refits`, the carved names (`carved_before`; `souls` holds only this crossing's losses, so `main.rs` counts each loss once) and the ports named on the chart (`charted`; `visited` stays this crossing's wake, which stories and achievements read).
- **Weather & nights**: weather is a pure function of `(voyage_seed, hour)` so it never needs saving; nights are typed per day from `(voyage_seed, day)` and price provisions (and soul strain) based on who stands the watch.
- **Letters & the Going-Dark**: one letter at each of the first 12 arrivals of the maiden voyage, delivered at ports (never on timers); the Threshold hands over the Last Letter; the first arrival past the Last Lantern is the night the mail does not come (`gone_dark`).
- **Finale**: `take_finale_playback()` fires once per crossing, when the player first sees the arrival. It is the full ceremony on crossing 1 and one to three pages on a ferry run; `open_finale(.., era_over)` adds the closed door and the lamp on the Last Crossing, for the epilogue to come back to. At the first one `main.rs` sets `state.vessel_arrived = true` — the hook a future Act 3 would key off, the way Act 2 keys off `vessel_launched`.
- **Persistence**: each hero has its own `voyage-<id>.json` and `colony-<id>.json` (via `persistence.rs`), so heroes never share or replace a crossing.

## Integration Points

- **`core/tick.rs`**: Stage 12c calls `tick_stages::tick_vessel_whispers()`, gated on `crate::vessel::act2_enabled()`.
- **`core/tick_stages.rs`**: `process_combat_events()` sets `vessel_signal_discovered` and emits `TickEvent::VesselSignalDiscovered` on the first Zone 50 final-boss kill (unconditional); `tick_vessel_whispers()` emits `TickEvent::VesselWhisper`.
- **`core/tick_types.rs`**: `TickEvent::VesselSignalDiscovered`, `TickEvent::VesselWhisper { message }` variants.
- **`core/game_state.rs`**: `vessel_signal_discovered`, `vessel_launched`, `vessel_arrived`, `vessel_transition_played` (persistent), `vessel_last_whisper_at` (transient) fields. **The real round-trip is `character/manager.rs`'s `CharacterSaveData` + `character/persistence.rs`'s `save_character()`/`load_character()`** — `core/game_state_serde.rs`'s `FlatGameState` mirrors the same fields, but it is only how a `GameState` itself serializes, which the game does for bug reports (`utils/bug_report.rs`) and nowhere else. Update both for a new field; only the `character/` path decides what a save keeps.
- **`tick_events.rs`**: `apply_tick_events()` maps `VesselSignalDiscovered` to a `TickerEntry` push, and `VesselWhisper` to a `TickerEntry` push (all gated on `act2_enabled()`); returns `TickEventFlags::vessel_signal_discovered` for `main.rs` to act on.
- **`input/mod.rs`**: `[V]` opens `GameOverlay::Vessel { confirm_pending: false }`, on the game screen and in the `VesselDiscovery` window, when `state.vessel_signal_discovered && vessel::act2_enabled()`. `handle_vessel_overlay()` (step 2.95 in the dispatch chain, before Vault/Prestige) handles Enter (open confirm / burn via `perform_launch()` / dismiss if already launched) and Esc (back out of confirm, then close). A successful burn unlocks the `TheBurn` achievement and returns `NeedsSaveWithEvent(SaveEvent::VesselLaunched)` (replay tests pin the variant). `main.rs` makes that commit on its next pass, before the launch transition and the Voyage take over the loop.
- **`input/voyage_input.rs`**: `handle_voyage_input()` / `VoyageInputResult` (`Handled`, `HandledNeedsSave`, `Quit`, `Jump`, `BuyDrive`, `BuyCapacity`, `BuyWard`, `Ignored`) — routed directly from `main.rs`'s Act 2 loop branch (not through `handle_game_input()`), since the Voyage replaces the whole screen once launched. The launch transition (below) has its own even simpler inline key handling in `main.rs` — Enter only, no `VoyageInputResult` — since it isn't part of the Voyage yet.
- **`main_helpers/overlay.rs`**: `draw_game_overlays()` renders `GameOverlay::Vessel` via `ui::vessel_scene::render_vessel_overlay()` and `GameOverlay::VesselDiscovery` via `ui::vessel_scene::render_vessel_discovery_modal()`.
- **`main.rs`**: three wiring points inside/around the `'game_loop`: (1) `tick_flags.vessel_signal_discovered` pushes `GameOverlay::VesselDiscovery` onto the pending-overlay queue; (2) `state.vessel_launched && !state.vessel_transition_played` renders `render_launch_transition()`, advances `LaunchTransitionState` on Enter, and on completion sets `vessel_transition_played`, saves, and `continue`s; (3) once `state.vessel_launched && state.vessel_transition_played && vessel::act2_enabled()`, the loop takes the Voyage branch — ticks it, drains soul/letter/recovery/finale events into `v.pages`, renders `ui::voyage_scene::render_voyage()`, and routes keys through `voyage_input` instead of the normal `handle_game_input()` path — then `continue`s, skipping the rest of the Act 1 loop body entirely.
- **`ui/vessel_scene.rs`**: `render_vessel_discovery_modal()` (one-time celebration), `render_vessel_overlay()` (full-screen construction/launch-confirmation overlay), `render_launch_transition()` (the 5-beat sequence, borderless full-screen).
- **`ui/voyage_scene.rs`**: `render_voyage()` — the Crossing main screen, dispatching on `VoyageUiState::view` to per-panel renderers (chart, junction, trim, rumors, souls, watch, farewell, manifest, keepsake chart, record, reckoning, dock); imports `vessel_scene::VESSEL_VIOLET` for consistent theming.
- **`ui/stats_panel.rs`**: adds a "Vessel signal" row to the hero panel height when `vessel_signal_discovered && act2_enabled()`.
- **`input/types.rs`**: `GameOverlay::VesselDiscovery` and `GameOverlay::Vessel { confirm_pending: bool }` variants.
- **`bin/mkstate.rs`**: fixture flags for drive-game / screenshot scenarios: `--vessel-signal`, `--vessel-launched`, `--loom-patterns <n>`, `--voyage <waypoint>` (with `--voyage-day` and `--voyage-provisions`), `--voyage-arrived`, `--colony`.

## Key Constants

### Launch Gate (`mod.rs`)
| Constant | Value | Notes |
|----------|-------|-------|
| `LAUNCH_PR_COST` | 250,000 | Burned in one all-or-nothing action |
| `LAUNCH_REQUIRED_PATTERNS` | 28 | All Woven Patterns (the complete Loom becomes the hull) |
| `LAUNCH_REQUIRED_ASCENSION` | 10 (Ascension X) | |
| `WHISPER_INTERVAL_SECONDS` | 60 | Play-time seconds between ticker whispers |

### Voyage (`voyage.rs`)
| Constant | Value | Notes |
|----------|-------|-------|
| `MINUTES_PER_DAY` | 1440 | Game minutes |
| `GAME_MINUTES_PER_REAL_MINUTE` | 2.64 | A sea-day ≈ 9 real hours; maiden voyage ≈ two real weeks; `QUEST_VOYAGE_TIME_SCALE` env overrides for dev |
| `PORT_CALL_GAME_MINUTES` | 360 | Hold before auto-sail: at a no-decision port on the maiden voyage, at every port on a ferry run |
| `PROVISIONS_CAP` | 100.0 | 150.0 with the Long Hold refit |
| `LAUNCH_PROVISIONS` | 100.0 | Hold is full at launch |
| `DRIFT_RECOVERY_PROVISIONS` | 25 | Also the affordability floor (every junction's cheapest road, at Steady with a sound hull); 40 with the Deep Larder |
| `DRIFT_RECOVERY_HOURS` | 36 | Game hours (about 13.6 real hours) |
| `RUMOR_PRICE` | 6.0 | Per way-station visit |

(The hope constants — `HOPE_MAX`, `HOPE_FLOOR_STEADY`, `LAUNCH_HOPE`, `HOPE_SPEND_FLOOR`, `PRESS_*`, `HARD_RATIONS_BURN_MULT`, `HOLD_STATION_GRACE_DAYS` — and the Press-the-helm / Rations levers were removed when hope was retired.)

### Colony / the ferry loop (`colony.rs`)

The crossing is the *run*; the Colony is what persists above it. Each crossing delivers souls (the headline number only ever rises), pays out **Salvage**, and the dark takes a toll of whoever still waits — **a share every day the crossing is underway** (`dark_toll_for_days(days)`), so a slow crossing bleeds longer and a fast one starves it. Three yards spend Salvage, and the choice between them is the loop's decision (`[D]`/`[C]`/`[W]` in the Reckoning):

- **Drive** (`drive_level`) — each level multiplies every future crossing's sail-time by `DRIVE_DECAY`, compounding down to `DRIVE_FLOOR`. Level 0 is the maiden voyage (the slowest crossing there is); the ramp is entirely earned by buying levels.
- **Shipwright** (`cap_level`) — each level multiplies the hold by `CAP_GROWTH`. `expedition_size()` = `BASE_CAPACITY × CAP_GROWTH^cap_level + district bonuses`.
- **Ward** (`ward_level`) — each level multiplies the dark's per-**day** rate by `WARD_DECAY`, compounding down to `WARD_TOLL_FLOOR` (never zero — a residual bite always remains). `dark_daily_rate()` = `DARK_TAKES_PER_DAY × WARD_DECAY^ward_level`; the toll over a crossing of `days` compounds it (`dark_toll_for_days`). The attrition axis, front-loaded: it spares the most while the world is full and the level is low, so it wants buying early.

The tension is speed-vs-salvation, a **wide** margin, and now *all three* yards bear on it because the toll is per-day: **Drive** (fewer days per crossing) and **Shipwright** (fewer crossings to empty the world) both cut the total days the world spends waiting, and the **Ward** softens the daily bite. A souls-first line (big hold, just enough Drive to stay quick) saves most of the world (**~88% saved**); leaning on the Ward pushes it to **~93%** at the cost of more crossings; both naive extremes are traps — pure Drive never widens the hold so the world stays full and bleeds (**~67%**), and pure Shipwright takes more than twice as long for thirteen points fewer souls (**~74%**). Skill is rewarded, not marginal. The ramp is a **buildup then a fast-fun stretch**: a two-week maiden voyage (the costliest crossing there is — slowest, so the dark feeds longest), ~15 → ~3 real-days over the first handful, then ~3-day turnarounds while the loads climb into the thousands. Measured 2026-12-25 (asserted by `tests/ferryman_tests.rs::strategy_sweep_holds_the_campaign_envelope`): **balanced = 20 crossings, ~3.1 real months, 87.0% saved, C1 ≈ 15 real days**; cap-lean (souls-first) = 18 crossings / ~3.0 months / 87.7%; leaning hard into the Ward is a deliberate slower branch (**~28 crossings, ~4.8 real months, ~92.9% saved**) that trades era length for the highest share saved; both are valid skilled lines, not a miss to retune.

| Constant | Value | Notes |
|----------|-------|-------|
| `INITIAL_SOULS` | 100,000 | The dying world's pool; the era spends it down |
| `DRIVE_DECAY` / `DRIVE_FLOOR` | 0.70 / 0.05 | Sail-time ×0.70 per Drive level, floored at 0.05 (≈20× top speed) |
| `BASE_CAPACITY` / `CAP_GROWTH` | 180 / 1.46 | Hold at Shipwright 0; ×1.46 per level (1.36 → 1.46 in the 2026-07-12 3-month retune) |
| `SALVAGE_AT_LANDFALL` / `SOULS_PER_SALVAGE` | 3 / 60 | Salvage earned = 3 + carried/60 per crossing |
| `STARTING_SALVAGE` | 40 | Founding grant — the ramp takes hold from the second crossing |
| `DRIVE_COST_BASE` / `DRIVE_COST_GROWTH` | 4 / 1.5 | Drive level L costs `4×1.5^L` Salvage |
| `CAP_COST_BASE` / `CAP_COST_GROWTH` | 5 / 1.42 | Shipwright level L costs `5×1.42^L` Salvage |
| `DARK_TAKES_PER_DAY` | 0.0007 | Base fraction of the still-waiting world the dark takes **each day** underway — compounds over a crossing's days; the toll the Ward buys down (0.0006 → 0.0007 in the 3-month retune, keeping the traps traps against the wider holds) |
| `WARD_DECAY` / `WARD_TOLL_FLOOR` | 0.72 / 0.12 | Toll ×0.72 per Ward level (~28% off), floored at 0.12× base (≤88% cut, never zero) |
| `WARD_COST_BASE` / `WARD_COST_GROWTH` | 5 / 1.45 | Ward level L costs `5×1.45^L` Salvage — between Drive and Shipwright |
| districts | Quay 500 … Charthouse 66,000 | Founded by population (= souls delivered); each adds a standing hold bonus. Also: Granary 25 provisions to every ferry run, Hearth full healing at rest stops, Shipyard no scars from an early jump, Beacon one free Drive level per landfall |
| world milestones | 10% / 25% / 50% / 75% / 90% of `INITIAL_SOULS` gone | `WorldMilestone::ALL` — the era's other discovery axis: the *old world's* decline (see below), not the colony's growth |
| `RIFTGLASS_BASE_HOURS_TO_FULL` | 24.0 | Real hours to fully charge Riftglass at Drive level 0; scaled down by `riftglass_rate_mult()` at higher Drive levels. CI-validated against the era's pacing envelope: `ferryman_tests`' `strategy_sweep_holds_the_campaign_envelope` and `dock_time_across_charge_policies` are asserted gates (no longer `#[ignore]`d sweeps) |
| `MAX_PARTIAL_CHARGE_PROVISIONS_DEFICIT` (`voyage.rs`) | 40.0 | At 0% charge, the next crossing starts this many provisions short of full (scaled by `1.0 - charge`) |
| `MAX_PARTIAL_CHARGE_HULL_WEAR` (`voyage.rs`) | 3 | At 0% charge, the next crossing starts with this many hull scars pre-applied (of the `HULL_WEAR_MAX = 6` scale, scaled by `1.0 - charge`) |

The yards refuse Salvage once `era_over()`, and the Reckoning shows them closed. Buying is player-driven (`buy_drive`/`buy_capacity`/`buy_ward`, wired through `VoyageInputResult::BuyDrive`/`BuyCapacity`/`BuyWard` → `main.rs` → the colony); there is no in-game auto-invest (the balanced line lives only in the tests/sim as a policy helper).

**Dock / Wormhole / Riftglass** (spec 9 addendum, added 2026-07-05): every arrival — from the maiden voyage's onward — no longer auto-starts the next crossing. Instead (except after the Last Crossing) the Colony enters a **Dock** phase (`ColonyState.dock: Option<DockState>`, set by `dock(now)`/cleared by `undock()`) during which a new resource, **Riftglass**, charges purely from elapsed real time (`riftglass_charge(now)`, a pure function of `DockState.docked_at` and `now` — no incremental ticking, mirrors `weather.rs`'s pure-function style). The charge rate reuses the Drive yard's own speed factor verbatim (`riftglass_rate_mult() == drive_speed_factor()`) — no new content, "the yard that makes the ship faster also punches the rift faster." Riftglass caps at 100%; there is no overcharge decay.

The player commits a one-way, no-undo **wormhole jump** (`VoyageInputResult::Jump`, the Dock's `[J]`/Enter two-key confirm in `voyage_input.rs`) whenever they choose. A jump at full (100%) charge begins the next crossing exactly as before. A jump at a partial charge `c` pre-applies a deterministic penalty inside `VoyageState::begin_ferry()` (`jump_start()`, `voyage.rs`, which the Dock's preview reads too) — no randomness, per the game's "no dice anywhere" pillar: `provisions -= MAX_PARTIAL_CHARGE_PROVISIONS_DEFICIT × (1.0 - c)` and `hull_wear = round(MAX_PARTIAL_CHARGE_HULL_WEAR × (1.0 - c))`, or no wear once the Shipyard district stands. `render_dock()` (`ui/voyage_scene.rs`) shows the charge bar and, below full charge, previews the exact deficit the player would take by jumping now.

**World milestones** (`WorldMilestone`, added 2026-07-04): districts mark the colony's growth (a rising number, population thresholds); world milestones mark the dying world's end (a falling one — the fraction of `INITIAL_SOULS` gone, delivered or lost to the dark). Both are pure functions of state (`districts()`/`world_milestones()` — nothing is stored as "already fired"; `deliver_crossing()` diffs before/after and returns both in a `CrossingDelivery`), and both fire authored log moments (`main.rs` pushes a `SceneModal` for each). This is the ferry era's one mid-era discovery beat distinct from districts: since a milestone is keyed to how much of the old world is gone rather than how large the colony has grown, it lands on a different, spend-policy-dependent crossing than any district threshold — a Ward-heavy line and a Shipwright-heavy line pass the same milestone at different points in the era.

### Souls (`souls.rs`)
| Constant | Value | Notes |
|----------|-------|-------|
| `CREW` | 7 | 8 souls total (3 launch + 5 found) compete for 7 |
| `ARC_BEAT_REST_DAYS` | 2 | Rest days before a ready beat fires |

### Route (`route.rs`)
38 waypoints, 45 roads, 8 rumors, 4 chapters, 7 junctions (2/2/2/1 by chapter). Every maximal route sees 26 waypoints and passes >=5 soul-candidate scenes, >=2 shipyards, >=2 rest stops (content-parity tests). Road prices range 12-40 provisions (chapter-ramped); base days 1.0-3.0 at Cruise.

### Launch Transition (`transition.rs`)
`BEAT_COUNT = 5` (Farewell/Unweaving/Construction/Launch/Void). No other tuning constants — the sequence is fixed content, not a balanced system.

## Known Invariants and Gotchas

- **`ACT2_ENABLED` is `false` in every committed build.** `mod.rs::act2_kill_switch_is_off_for_release` fails the moment someone flips it without updating the test — treat a failure there as "did we mean to ship Act 2?", not a bug to route around.
- **Zone 50 detection is unconditional.** `vessel_signal_discovered` is set by combat processing regardless of `act2_enabled()`; only the *presentation* (ticker, modal, hotkey) is gated. This is deliberate so flipping the switch later doesn't require replaying Zone 50.
- **`act2_enabled()` caches the env var once** (`OnceLock`) — setting `QUEST_ACT2` after the process starts has no effect.
- **`mark_lost()` is called only for `ThreatOutcome::ThornsTake`** in `apply_threat()` (`voyage.rs`). It is the game's only permanent loss and intentionally never random. `play_arrival_scene()` applies it, and auto-sail plays scenes too, so auto-sail holds at a port whose scene would take a soul: `tick()` never reaches the loss.
- **A threat is settled on arrival, not when its scene opens.** `arrive_at()` stores the result of `settle_threat()` in `threat_outcome`, and the scene pays it. Nothing the player changes in port counts.
- **A crossing's days end at the Tree.** `day_index()` stops at `Arrived { at_min }`, however late the player looks.
- **Offline equivalence / chunking invariance is load-bearing.** `VoyageState::tick()` must produce identical results whether called once after a long gap or many times across small gaps (`tick_is_chunking_invariant` test). Any change to `step_minute()` must preserve this.
- **Voyage and colony files are named after `character_id`**, not the hero's name, so a rename moves nothing. `delete_character()` removes them with the hero. The single `voyage.json`/`colony.json` of older versions belongs to the hero whose ID is stamped inside: `load_*` reads it for that hero only and changes nothing on disk, and the next `save_*` writes the hero's own file and then removes it. Go through these functions; never build a path yourself.
- **A damaged voyage or colony is never overwritten, and never silently replaced (#902).** `save_*` moves a file that it can't read aside first (`….json.damaged`, then `-2`, `-3`; not `.json`, or the hero list shows it as a corrupted hero). `load_*` returns `None` for a missing and a damaged file alike, so the game loads through `recovery::open_crossing()`, which tells them apart. The table of cases is in the spec, "A lost voyage or colony file". A field added to `VoyageState` or `ColonyState` without `serde(default)` now shows up as "damaged" for every player, instead of a silent restart.
- **Without a colony the ship can't leave the Tree**: `Jump` needs one. So a colony lost after a landfall is settled again from the voyage. After the ending it isn't, because a new one would open the era again; `VoyageState::colony_lost` remembers that instead.
- **The launch cost is `vessel::LAUNCH_PR_COST = 250_000`**, matching the doc comment on `GameState::vessel_launched` (`core/game_state.rs`) and root `AGENTS.md` — no drift as of this writing.

- **The Time Vault rewinds the era with the hero.** The vault repo is the whole quest dir (`HistoryRepo` stages `["*"]`, `restore_to` hard-resets), so every hero's voyage and colony files are snapshotted in every vault commit and rewound by every restore — restoring to pre-launch removes the crossing files; restoring forward returns them (pinned by `tests/act2_time_vault_interplay_test.rs`). Files moved aside as damaged are snapshotted too. The keyed-by-`character_id` load check protects the *non-vault* path only (switching characters).
- **Act milestones are vault moments + achievements.** First arrival and the Last Crossing `commit_save` directly from `main.rs`'s voyage branch (`SaveEvent::VesselArrived`/`LastCrossing`); the delivery block reports to achievements (`on_crossing_delivered` → Ferryman tiers + covenant ledger, `on_landfall` → Heavy Lading / Swift Passage / Full Table records, `on_vessel_arrived`, `on_last_crossing`). Achievement unlock modals can't render over the Voyage screen, so `main_helpers::achievements::show_achievements_at_sea()` turns them into scene modals in `v.pages.waiting`, and saves the voyage and then the achievements.
- **Collection achievements observe, they don't hook.** Each voyage frame, right after `v.tick()`, `main.rs` converts the live crossing's `visited`/`hailed` to bitmasks and calls `achievements.on_voyage_observed(...)` with them plus `rumors.len()`/`refits.len()` — idempotent bit math; the persistent unions (`waypoints_docked_mask`, `pilgrims_hailed_mask`) live on `Achievements` because per-crossing state resets at every departure. The engine stays achievement-free; keep it that way when adding voyage features.
- **Chapter gateways close their chapters.** `scenes::chapter_close_beat(chapter)` is appended to gateway arrivals in `play_arrival_scene` (the Tree's plays inside the finale assembly); `route::CHAPTER_GATEWAYS`/`is_chapter_gateway` are live code now. Content-parity: `voyage_tests::chapter_gateways_close_their_chapters`.
- **Small terminals get full-frame panels.** At S/M tiers an open panel view (junction/trim/rumors/souls/watch/farewell) takes the whole frame — `render_strip` ignores the view, so without this dispatch a 60×24 player would chart courses blind. Pinned by the `voyage_*_m_60x24` and `voyage_*_s_40x16` overlay snapshots.
- **Panels and windows go through `render_page` / `render_window`** (`ui/voyage_scene.rs`). They keep the key line on screen and scroll the rest, so a longer text can't push `[Esc]` out of view. They also break a line of key hints only between two hints (`wrap_hints`), so join hints with `HINT_GAP`. 40x16 is the smallest supported terminal: `every_scene_letter_and_refit_fits_the_smallest_terminal` renders every authored text there.

## Flag-ON Test Map

The `OnceLock` cache makes `act2_enabled()` untoggleable within one process, so flag-ON coverage is split by process:

| Surface | Covered by | Runs |
|---------|-----------|------|
| Whisper stage gate in the full tick loop (`core/tick.rs` Stage 12c), launch gate + burn, discovery exactly-once | `tests/act2_flag_on_tests.rs` — its `enable_act2()` helper sets `QUEST_ACT2=1` before the `OnceLock` caches; **every test in that binary runs flag-ON** | ordinary `cargo test` |
| `[V]` hotkey → `GameOverlay::Vessel` → two-step confirm → `perform_launch` (`input/replay_tests.rs`); `VesselSignalDiscovered`/`VesselWhisper` → log/ticker mapping (`tick_events.rs`) | self-skipping `flag_on_*` tests (`if !act2_enabled() { return; }` — green no-ops in dark runs) | the dedicated `QUEST_ACT2=1 cargo test flag_on` step in `ci.yml` (test job) and `scripts/ci-checks.sh` |
| Time away for a hero on the Voyage (`main_helpers/update.rs`) | `flag_on_a_hero_on_the_voyage_gets_no_time_away` checks both sides of the switch | both of the above |
| Stats-panel "Vessel signal" row, `main.rs` transition/Voyage loop branches | **not automatable** — they share a process with dark-asserting lib unit tests, or live inside `fn main` | e2e only, via the `drive-game` skill with `QUEST_ACT2=1` |

Dark-side counterparts (`vessel_hotkey_stays_inert_while_act2_is_dark_shipped`, `vessel_events_map_to_nothing_while_dark_shipped`, `act2_kill_switch_is_off_for_release`) assert the switch itself and run in the ordinary suite.
