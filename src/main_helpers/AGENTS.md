# Main Helpers Module

Thin orchestration wrappers extracted from `main.rs` to keep the game loop readable. Each file encapsulates one concern.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Module declarations and public re-exports |
| `achievements.rs` | `log_synced_achievements()` -- logs newly synced achievements to combat log; `track_input_achievements()` -- tracks manual prestige, fishing rank, and minigame win achievements triggered directly by player input |
| `chrono_surge.rs` | Chrono Surge batched tick execution for accelerated gameplay |
| `cloud_sync.rs` | Cloud sync state and operations (polling results, dispatching cloud input actions) |
| `game_context.rs` | Shared game context structs to reduce argument counts on hot-path functions |
| `character_screens.rs` | `ScreenTransition` enum and frame handlers for character creation, deletion, and rename screens; each draws UI, polls input, returns transition |
| `cloud_ops.rs` | `reload_account_state()` -- reloads Haven, Enhancement, Achievements, Deep, and Loom from disk after a Time Vault restore/fork/switch or a cloud pull/resolve (every account file `save_files()` writes must be reloaded here, or the next save overwrites it); `finish_in_game_reload()` -- follow-up when a character is in play: refreshes derived stats and restarts the WR→PR and Power Core clocks; `apply_cloud_action()` -- does both for a finished cloud pull or conflict resolution; `finish_pull()` -- applies a download and shows the result, or the conflict dialog; `resolve_conflict()` -- carries out the player's choice for one timeline, then calls `finish_pull()` (snapshot the current progress first, and again when a "Keep local" upload ends, because the game went on); `status_after_upload()` -- "linked", or "out of sync" if a conflict is left; `open_vault()` -- builds the Time Vault for the game and the start screen, with the conflict dialog if a conflict is open; `ask_about_waiting_conflict()` -- opens that dialog once another one has closed; `refresh_after_sync()` -- updates the vault's lists without moving the selection; `spawn_cloud_push()` / `spawn_cloud_pull()` -- background threads that push all branches, or download them without touching the save files |
| `input_routing.rs` | `InputAction` enum and `route_game_input()` -- maps `InputResult` variants to side effects (save, quit, etc.); bridges input handling and persistence. Its tests replay real key presses and check the resulting save files and git history |
| `offline.rs` | `resolve_deep_offline()` -- resolves Deep missions completed while game was closed; `apply_offline_xp()` -- processes offline XP progression with combat log entries; `resolve_loom_offline()` -- simulates Loom production while game was closed |
| `overlay.rs` | `draw_game_overlays()` -- renders all active game overlays on top of the main UI (modals, Haven, Soulforge, Stormglass, Deep, Loom, Vessel, Chrono Surge, debug menu, save indicator) |
| `persistence.rs` | `save_files()` -- JSON-only save of character, achievements, Haven, enhancement, Deep, and Loom state; `commit_save()` -- creates a git history commit; `save_all()` -- wraps `save_files()` + optional `commit_save()`; `spawn_background_save()` -- spawns a background thread running `save_files()` (JSON-only, no git commit) so autosave doesn't block the game loop; `finish_background_save()` -- waits for that thread; call it before anything that replaces the save files; `snapshot_current()` -- saves and makes sure a snapshot holds the result; `snapshot_files()` -- the same for the start screen, where no hero is in play |
| `scene.rs` | `is_realtime_minigame()`, `SceneKind` enum, `current_scene_kind()`, `is_wide_scene()` -- scene classification helpers for terminal redraw management |
| `soulforge.rs` | `finish_hammering()` -- settles a Soulforge attempt when its animation ends: charges and applies it, or cancels it with a reason if a cloud pull made it stale. Returns the event to save, or `None` if nothing changed |
| `start_sync.rs` | `StartSync` -- which cloud operation the start screen runs next, and what the player is waiting for; `unsent_note()` -- what to say when the game closes and the cloud lacks something |
| `update.rs` | Update check helpers, jittered interval, startup splash screen with character select, cloud sync polling, and the full character select loop |

## Pattern

Each file wraps a single concern that would otherwise clutter `main.rs`:

- **achievements.rs**: Prestige achievement progress is tracked via three paths: `track_input_achievements()` reports manual prestige (Enter on the prestige dialog) and minigame wins driven directly by player input; `core::tick_stages::track_passive_prestige_gain()` (called from `game_tick_with_context()`, stage 12b) reports passive PR gains from Power Cores and WR->PR conversion; and `main_helpers/update.rs::load_character_for_game()` reports `on_prestige()` after offline Power Core catchup. This keeps input-driven tracking out of `TickResult` while still catching prestige gains that happen autonomously inside the tick or during offline resolution.
- **character_screens.rs**: Each `handle_*_frame()` function is called once per frame iteration in the main loop. Returns `ScreenTransition` (Stay/GoToSelect/Quit) to control flow.
- **input_routing.rs**: Acts as a bridge between `handle_game_input()` (which returns `InputResult`) and the main loop. Translates results into save calls and loop control actions. Some `InputResult` variants (StartChronoSurge, Time Vault actions, cloud actions) are handled directly in `main.rs` before reaching `route_game_input()`.
- **persistence.rs**: `save_all()` saves all JSON files then optionally creates a git commit, but it isn't the only entry point -- `main.rs` also calls `save_files()`/`commit_save()` directly at roughly a dozen call sites, and the periodic 30s autosave goes through `spawn_background_save()` so it doesn't block the game loop.
- **overlay.rs**: `draw_game_overlays()` is a large match over `GameOverlay` variants plus checks for open UI states (haven_ui.showing, soulforge_ui.open, etc.). Draws in layered order so modals appear on top of overlays.

## Integration Points

- **Bridges**: `main.rs` <-> domain modules (`character/`, `achievements/`, `haven/`, `enhancement/`, `deep/`, `history/`, `stormglass/`, `loom/`)
- **Input flow**: `main.rs` -> `input/mod.rs` (handle_game_input) -> `InputResult` -> `input_routing.rs` (route_game_input) -> `persistence.rs` (save_all)
- **Rendering flow**: `main.rs` -> `overlay.rs` (draw_game_overlays) -> `ui/` scene modules
- **Offline flow**: `main.rs` -> `offline.rs` (resolve_deep_offline, apply_offline_xp, resolve_loom_offline) -> domain modules
- **Cloud flow**: `cloud_ops.rs` (spawn_cloud_pull, background) -> `cloud_sync.rs` (poll_cloud_result: finish the autosave, apply the pull, reload the hero) -> `cloud_ops.rs` (apply_cloud_action: reload everything else). The last two run back to back at the top of the game loop, before the voyage branch, so no save can land in between
- **Cloud restore flow** (start screen, no heroes): `update.rs` (the restore prompt spawns `history::cloud::link_and_pull()`, and blocks all other input until it finishes) -> `CloudOpResult::Linked` -> `finish_pull()`, like any other pull. `cloud_ops.rs` tests cover it with `restore_from_cloud()`
- **Every pull goes through `finish_pull()`** (`cloud_ops.rs`). Pass it a way to snapshot the current progress: `snapshot_current()` in the game, `snapshot_files()` on the start screen. It takes that snapshot only if the pull would replace the save files, so progress in no snapshot becomes a conflict the player is asked about (#861). While a hero is in play that is always the case, because every save has a new timestamp
- **Start screen sync** (`start_sync.rs`): download, then upload what the cloud lacks, once per visit. Leaving the start screen goes through `StartSync::choose()`, and the main loop carries it out when `take_ready()` returns it: anything that uses the saves waits for the download, and closing the game waits for the upload. A download older than a minute is repeated first. If a timeline conflicts, the player is asked once before going on (`Ready::SettleConflict`), because whatever is played next lands on one side. The key that skips a wait must not be one that starts it, or a double press skips it. Nothing is downloaded before the start screen is drawn, so a dead connection can't stop the game from starting (#862)
- **Quitting**: the main loop makes a snapshot after `finish_background_save()`, for every way out of the game loop. The start screen then uploads it (#867). Closing the game from there makes another one, for a hero created or deleted on the start screen, and `unsent_note()` says what didn't reach the cloud
