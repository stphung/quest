# Achievement System

Account-level achievement tracking that persists across all characters. Tracks milestone progress for combat, leveling, prestige, zones, challenges, fishing, dungeons, Haven building, the Soulforge, the Deep, Power Cores, Ascension, the Loom, and the Act 2 voyage.

## Module Structure

```
src/achievements/
├── mod.rs            # Public re-exports
├── types.rs          # Data structures, AchievementId enum, Achievements state struct
├── data.rs           # Static achievement definitions (ALL_ACHIEVEMENTS constant)
├── handlers.rs       # Event handlers (on_enemy_killed, on_level_up, on_prestige, on_loom_discovered, etc.), sync_* methods
├── milestones.rs     # MinigameType, MinigameDifficulty enums, milestone threshold arrays (SLAYER, BOSS_HUNTER, etc.)
├── modal.rs          # Modal notification queue, 500ms accumulation window management
├── notifications.rs  # Pending notification state, category-based notification counts
├── stats.rs          # Achievement statistics, unlock percentages, progress queries, category breakdowns, score computation
├── titles.rs         # Title definitions — maps curated achievements to display text, title selection/validation
├── unlock.rs         # Core unlock machinery (is_unlocked, unlock, unlock_with_name, check_milestones)
└── persistence.rs    # Save/load from ~/.quest/achievements.json
```

## Key Types

### `AchievementId` (`types.rs`)

Enum with 254 variants covering all trackable milestones. Organized by domain:

- **Combat**: `SlayerI`..`SlayerXV` (100 to 1B kills), `BossHunterI`..`BossHunterXV` (1 to 10M bosses)
- **Level**: `Level10`..`Level100000` (18 milestones)
- **Prestige**: `FirstPrestige`..`Prestige10000` (P1, P5, P10, P15, P20, P25, P30, P40, P50, P70, P90, P100 (`Eternal`), P150, P200, P300, P500, P700, P1000, P10000 — 19 milestones)
- **Zones**: `Zone1Complete`..`Zone10Complete`, `TheStormbreaker`, `StormsEnd`, `BeyondInfinity`, `FractureZone12`..`FractureZone30` (19 fracture zone completions)
- **Ascension**: `AscensionI`..`AscensionX` (10 milestone achievements, one per level I-X)
- **Power Cores**: `PowerCoreI`..`PowerCoreVI` (6 milestone achievements, unlocked at Deep Layers 3/7/12/18/25/30)
- **Challenges**: 4 difficulties per game type (Chess, Morris, Gomoku, Minesweeper, Rune, Go, FlappyBird, Snake, ContainmentBreach, SigilSurge, SigilMatrix, ShardFusion, RunicLights, VaultWarden) + `GrandChampion` (100 wins)
- **Enhancement**: `SoulforgeDiscovered`, `ApprenticeSmith` (+1), `FullyTempered` (+4 all), `JourneymanSmith` (+5), `SoulforgeAdept` (+6), `SoulforgeSavant` (+7), `SoulforgeMaster` (+8), `SoulforgeGrandmaster` (+9), `SoulforgeAscendant` (+10), `SoulConvergence` (+7 all), `PersistentHammering` (100 attempts)
- **Fishing**: `GoneFishing`, `FishermanI`..`FishermanIV` (rank milestones), `FishCatcherI`..`FishCatcherX` (100 to 100M fish catches), `StormLeviathan`
- **Dungeons**: `DungeonDiver`, `DungeonMasterI`..`DungeonMasterX` (10 to 1M dungeons)
- **Haven**: `HavenDiscovered`, `HavenBuilderI`..`HavenBuilderII`, `HavenArchitect`
- **Deep**: Discovery, first mission, mission count milestones (10/25/50/100), first breakthrough, layer milestones (Layers 5/10/15/20/25), VoidExplorer (Layer 26), guild rank milestones, first merc lost, gateway opened
- **Loom**: `LoomDiscovered`, `LoomPattern1`..`LoomPattern28` (7 milestones: discovery + pattern completion at 1/4/8/16/22/28 patterns)
- **Vessel (Act 2)**: `TheBurn` (launch), `TheRootsOfLight` (first arrival), `FerrymanI`..`FerrymanIII` (1k/10k/50k lifetime souls delivered via `total_souls_delivered`), `TheLastCrossing` (era complete), `TheCovenantKept` (era complete with `souls_lost_lifetime == 0`) — in Act II's subsections (Voyage/Ferry/Era), wired from the launch confirm and the voyage delivery/era-end block. **Visible while dark, by ruling (2026-07-13)**: the Act 2 kill-switch gates entry into the act, not the existence of its milestones — the locked rows remain in the browser as a teaser and are unearnable while dark (every unlock path is act2-gated). Pinned by `vessel_visibility_tests`
- **Vessel collections (Act 2)**: `EveryStarAHarbor` (all 38 waypoints, lifetime union in `waypoints_docked_mask`, grants Wayfarer), `CompanyOnTheRoad` (all 5 pilgrim ships, `pilgrims_hailed_mask`), `EarToTheWater` (all 8 rumors in one crossing), `ThreeDoorsOpened` (all 3 refit doors in one crossing), `TheFullTable` (landfall with 7 berths filled), `HeavyLading` (`HEAVY_LADING_SOULS` = 2,500+ in one crossing), `TheSwiftPassage` (`SWIFT_PASSAGE_DAYS` = 8 sea-days or fewer). Unlocked by observation, not engine hooks: the voyage loop calls `on_voyage_observed` (per-frame, idempotent bit math over the live crossing's `visited`/`hailed`/`rumors`/`refits`) and `on_landfall` (per-delivery records). Completion targets derive from the authored-content constants (`route::WAYPOINTS`, `pilgrims::PILGRIMS`, `route::RUMORS`, `refits::REFIT_PAIRS`, `souls::CREW`); threshold reachability inside the balance envelope is pinned in `tests/ferryman_tests.rs` (`the_collection_thresholds_stay_inside_the_envelope`). All verified achievable — the tempting variants ("all six refits", "all eight arcs") are structurally impossible and deliberately not shipped (see `openspec/changes/archive/` for the feasibility analysis)

### `AchievementCategory` (`types.rs`)

Twelve categories for browsing, grouped under two acts (`Act` enum, same file): **Act I · The Ascent** — `Combat`, `Level`, `Prestige`, `Progression`, `Challenges`, `Exploration`, `Deep`, `Loom`, `Stats`; **Act II · The Crossing** — `Voyage` ("The Voyage"), `Ferry` ("The Ferry"), `Era` ("The Era"). `Act::categories()` / `AchievementCategory::act()` define the partition (test-pinned). The browser shows an act selector row above the act's own subsection tabs: `[Tab]` toggles act and Left/Right cycle within the act (`<`, `>`, `,`, and `.` do too, but only in the browser on the start screen). Act II's label dims while the kill-switch is off and Act I is selected (rows stay browsable — the teaser ruling).

### `AchievementDef` (`data.rs`)

Static definition with `id`, `name`, `description`, `category`, `icon`, and `points`. All definitions live in the `ALL_ACHIEVEMENTS` const slice. Points use a 7-tier system: Trivial (5), Easy (10), Medium (25), Hard (50), Very Hard (100), Elite (250), Pinnacle (500). 254 achievements total. Note: `VaultWardenJourneyman` is currently set to 15 points (`data.rs`), which doesn't match any tier — the other three Vault Warden achievements follow Trivial/Easy/Medium (5/10/25), so this looks like a data entry slip rather than an intentional off-tier value; left as-is pending a balance decision.

Achievement score is computed at runtime by summing the point values of all unlocked achievements. The aggregate score is displayed in three locations: the achievement browser title bar (`achievement_browser_scene.rs`), the stats view (`achievement_details.rs`), and the character-select splash screen badge (`main_helpers/update.rs`). The achievement detail panel shows only the selected achievement's own points (`def.points`), and the unlock modal the points of the achievements it lists (their sum when there are several). Neither shows the running total.

### `Achievements` (`types.rs`)

Main state struct (serialized to disk). Contains:

- `unlocked: HashMap<AchievementId, UnlockedAchievement>` -- which achievements are unlocked and when
- `progress: HashMap<AchievementId, AchievementProgress>` -- current/target for multi-stage achievements
- Aggregate counters: `total_kills`, `total_bosses_defeated`, `total_fish_caught`, `total_dungeons_completed`, `total_minigame_wins`, `highest_prestige_rank`, `highest_level`, `highest_fishing_rank`, `zones_fully_cleared`, `expanse_cycles_completed`, `total_deep_missions_completed`, `highest_deep_layer`, `highest_guild_rank`, `total_souls_delivered`, `souls_lost_lifetime`, `waypoints_docked_mask`, `pilgrims_hailed_mask`
- `ui_border_style: UiBorderStyle` -- global border style for panel UI
- `selected_title: Option<AchievementId>` -- currently selected character title (account-wide)
- Transient fields (`#[serde(skip)]`): `pending_notifications`, `newly_unlocked`, `modal_queue`, `recently_unlocked`, `accumulation_start`

## How Achievements Are Unlocked

### Event Handler Pattern (`handlers.rs`)

`Achievements` exposes `on_*` methods (implemented in `handlers.rs`) that game systems call to report events. Each handler increments counters and checks milestone thresholds against arrays defined in `milestones.rs`:

```rust
// Called from combat/damage.rs when an enemy dies
achievements.on_enemy_killed(is_boss, Some(&state.character_name));

// Called from core/tick_stages.rs on level up
achievements.on_level_up(new_level, Some(&state.character_name));
```

Event handlers: `on_enemy_killed`, `on_level_up`, `on_prestige`, `on_zone_fully_cleared`, `on_storms_end`, `on_dungeon_completed`, `on_minigame_won`, `on_fish_caught`, `on_fishing_rank_up`, `on_storm_leviathan_caught`, `on_haven_discovered`, `on_haven_all_t1`, `on_haven_all_t2`, `on_haven_architect`, `on_soulforge_discovered`, `on_enhancement_upgraded`, `on_deep_discovered`, `on_deep_breakthrough`, `on_deep_guild_rank_up`, `on_deep_mission_complete`, `on_deep_merc_lost`, `on_deep_gateway_opened`, `on_ascended`, `on_loom_discovered`, `on_loom_pattern_completed`, and the Vessel set: `on_vessel_launched`, `on_vessel_arrived`, `on_crossing_delivered`, `on_last_crossing`, `on_voyage_observed`, `on_landfall`.

### Unlock Flow

1. Event handler calls `unlock()` with the achievement ID and character name
2. `unlock()` checks for duplicates, inserts into `unlocked` map with timestamp
3. ID is pushed to three transient lists: `pending_notifications`, `newly_unlocked`, `modal_queue`
4. `accumulation_start` timer begins on first unlock in a batch

### Retroactive Sync

When loading a character, `sync_from_game_state()` retroactively unlocks achievements for milestones already passed (e.g., loading a level 120 character unlocks Level10 through Level100, and re-checks prestige and zone completion). Four companion syncs cover the systems `sync_from_game_state()` doesn't reach:

- `sync_from_ascension()` -- unlocks `AscensionI`..`AscensionX` for every level up to the character's current ascension level
- `sync_from_deep()` -- unlocks Deep discovery, guild rank, first breakthrough, layer, and Power Core milestones based on discovery flag, guild rank, and deepest layer reached
- `sync_from_haven()` -- syncs Haven discovery and per-room tier achievements
- `sync_from_loom()` -- unlocks Loom discovery and pattern-completion milestones based on discovery flag and completed pattern count

The Soulforge has no sync method: `main_helpers/update.rs` calls `on_soulforge_discovered()` and `on_enhancement_upgraded()` itself when it loads a character.

Note: kill, boss, dungeon, minigame-win, and Deep-mission counters cannot be synced retroactively since they are stored in the achievements file, not character saves.

## Modal Notification System

Achievements use a 500ms accumulation window to batch notifications:

1. First unlock in a batch sets `accumulation_start = Some(Instant::now())`
2. Subsequent unlocks within 500ms are added to `modal_queue`
3. `is_modal_ready()` returns true after 500ms has elapsed
4. `take_modal_queue()` drains the queue and resets the timer
5. `tick.rs` checks `is_modal_ready()` and passes IDs to `TickResult::achievement_modal_ready`
6. `main.rs` sets `GameOverlay::AchievementUnlocked` to display the modal

Additionally, `newly_unlocked` is drained each tick by `collect_achievement_events()` in `core/tick_stages.rs`, which emits `TickEvent::AchievementUnlocked` events. `src/tick_events.rs` adds these to the combat log and the ticker.

`pending_notifications` tracks unviewed achievements for the UI indicator badge. Cleared when the user opens the achievement browser.

## Persistence

- **File**: `~/.quest/achievements.json` (pretty-printed JSON via serde)
- **Load**: `load_achievements()` returns `Achievements::default()` if file is missing or corrupted
- **Save**: `save_achievements()` creates the `~/.quest/` directory if needed
- **Trigger**: `main.rs` saves whenever `TickResult::achievements_changed` is true (set by `collect_achievement_events()` in `core/tick_stages.rs`)
- **Also saved**: on prestige, minigame win, quit, and character switch

## Integration Points

- **tick loop** (`core/tick_stages.rs`, `core/tick.rs`): `tick_stages.rs` calls `on_*` handlers during combat, fishing, dungeon, discovery, and prestige (passive PR gains) processing, and collects `TickEvent::AchievementUnlocked` events. `tick.rs` checks modal readiness.
- **main.rs**: Loads/saves achievements. Syncs the Deep and the Loom on character load. Displays modal overlay from `achievement_modal_ready`.
- **main_helpers**: `update.rs` runs the other syncs on character load. `achievements.rs` handles prestige, fishing-rank, and minigame-win achievements that come from player input.
- **tick_events.rs** (`src/tick_events.rs`): Routes `TickEvent::AchievementUnlocked` to the combat log and the ticker.
- **combat** (`combat/orchestration.rs`, `combat/damage.rs`): `update_combat()` (in `orchestration.rs`) takes `&mut Achievements`; `on_enemy_killed` is called from `combat/damage.rs` on kills.
- **haven** (`achievements/handlers.rs`): `on_haven_all_t1/t2/architect` aren't called directly from `haven/logic.rs` -- they're checked inside `sync_from_haven()`, which `src/input/haven_input.rs` calls live immediately after a successful `haven::try_build_room()`, and which is also called retroactively on character load (see "Retroactive Sync" above).
- **zones** (`achievements/handlers.rs` consuming `zones/data.rs`): `sync_zone_completions()` (private fn in `handlers.rs`) calls `zones::get_all_zones()` (defined in `zones/data.rs`) to check which zones are fully cleared.
- **deep** (`deep/`): Deep milestones trigger `on_deep_discovered`, `on_deep_breakthrough`, `on_deep_guild_rank_up`, `on_deep_mission_complete`, `on_deep_merc_lost`, `on_deep_gateway_opened`.
- **UI** (`ui/achievement_browser_scene.rs`): Achievement browser overlay and unlock modal rendering.

## Title System (`titles.rs`)

Titles are display names earned by unlocking specific achievements. Players can select one title to display after their character name (e.g., "Hero, Godslayer"). Titles are account-wide and persist in `selected_title` on the `Achievements` struct.

- `ALL_TITLES`: const slice of `TitleDef { achievement_id, title_text }` — 65 curated titles across level & prestige, ascension, combat, challenges, exploration (including enhancement/Soulforge titles), fracture zones, the Deep, and the Vessel (Wayfarer)
- `save_selected_title(title)` (`persistence.rs`): saves the choice made on the start screen and nothing else, because a debug run may have unlocked achievements in memory
- `get_title_text(id)`: returns the title text for an achievement, if it grants a title
- `get_unlocked_titles(achievements)`: returns all titles the player has earned, in display order
- `validate_selected_title(achievements)`: clears `selected_title` if the achievement isn't unlocked or doesn't grant a title (called on load)

Title browser UI: `ui/title_browser_scene.rs` — overlay opened with [T] from the achievement browser. Shows unlocked titles, preview of name + title, select with Enter, clear with Backspace.

Titles are shown in: stats panel header, character select screen, and achievement browser (✦ indicator on achievements that grant titles).

## Adding a New Achievement

1. Add variant to `AchievementId` enum in `types.rs`
2. Add `AchievementDef` entry to `ALL_ACHIEVEMENTS` in `data.rs` (with name, description, category, icon, points)
3. Add unlock logic: either add a threshold to a milestone array in `milestones.rs`, or create a new `on_*` handler in `handlers.rs`
4. Call the handler from `core/tick_stages.rs`, or from the input code if a key press triggers it (see `main_helpers/achievements.rs`)
5. Tests: add milestone test following the existing pattern
