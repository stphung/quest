# Main Helpers Module

Orchestration between `main.rs` and the domain modules, which keeps the game loop readable. Each file encapsulates one concern.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Module declarations |
| `achievements.rs` | `clear_synced_achievements()` -- clears the list of new unlocks after a hero is loaded, so achievements found by the sync appear only in the pop-up and not in the ticker; `track_input_achievements()` -- tracks manual prestige, fishing rank, and minigame win achievements triggered directly by player input; `show_achievements_at_sea()` -- turns new achievements into Voyage messages and saves both files, the voyage first |
| `chrono_surge.rs` | Chrono Surge batched tick execution for accelerated gameplay. `finish_chrono_surge()` runs the rest of the same batches when Esc skips the show. |
| `game_context.rs` | Shared game context structs to reduce argument counts on hot-path functions |
| `game_screen.rs` | `GameScreen` -- takes over the terminal, and gives it back when it is dropped or the game thread crashes. The message of a crash on another thread is not printed while the game is on the screen, so the code that waits for the thread must report the failure |
| `character_screens.rs` | `ScreenTransition` enum and frame handlers for character creation, deletion, and rename screens; each draws UI, polls input, returns transition |
| `input_routing.rs` | `InputAction` enum and `route_game_input()` -- maps `InputResult` variants to side effects (save, quit, etc.); bridges input handling and persistence. Its tests replay real key presses and check the resulting save files |
| `messages.rs` | `open_next_message()` -- opens the next waiting message (discoveries, achievements, milestones) once no message, screen, or real-time minigame is open; joins achievement messages |
| `offline.rs` | `resolve_deep_offline()` -- resolves Deep missions completed while game was closed, then refills the mission pool; `apply_offline_xp()` -- processes offline XP progression and announces it on the ticker, for time away and for time the computer slept; `TimeAsleep` -- notices that time and keeps it while the welcome-back message is open |
| `overlay.rs` | `draw_game_overlays()` -- renders all active game overlays on top of the main UI (modals, Haven, Soulforge, Stormglass, Deep, Loom, Vessel, Chrono Surge, debug menu, save indicator) |
| `persistence.rs` | `save_files()` writes the hero and discovered account systems as one recoverable group. `TickResult::needs_save()` identifies ticks that warrant an immediate save. |
| `scene.rs` | `is_realtime_minigame()`, `SceneKind` enum, `current_scene_kind()`, `is_wide_scene()` -- scene classification helpers for terminal redraw management |
| `soulforge.rs` | `advance()` steps the animation and reports whether a settled attempt needs saving. |
| `splash_text.rs` | `build_startup_splash_text()` -- the text of the start screen: update notes, hero list, and key hints |
| `update.rs` | Jittered update check interval, startup splash screen with character select, the full character select loop, and `load_character_for_game()` -- loads a hero for play and credits offline XP and Power Core catchup |

## Pattern

Each file wraps a single concern that would otherwise clutter `main.rs`:

- **achievements.rs**: Prestige achievement progress is tracked via three paths: `track_input_achievements()` reports manual prestige, fishing ranks from challenge rewards, and minigame wins driven directly by player input; `core::tick_stages::track_passive_prestige_gain()` (called from `game_tick_with_context()`, stage 12b) reports passive PR gains from Power Cores and WR->PR conversion; and `main_helpers/update.rs::load_character_for_game()` reports `on_prestige()` after offline Power Core catchup. This keeps input-driven tracking out of `TickResult` while still catching prestige gains that happen autonomously inside the tick or during offline resolution.
- **character_screens.rs**: Each `handle_*_frame()` function is called once per frame iteration in the main loop. Returns `ScreenTransition` (Stay/GoToSelect) to control flow.
- **input_routing.rs** translates input into foreground saves and quit decisions. The game loop handles Chrono Surge first.
- **persistence.rs**: `main.rs` calls `save_files()` directly, and the periodic 30s autosave goes through `spawn_background_save()` so it doesn't block the game loop.
- **overlay.rs**: `draw_game_overlays()` is a large match over `GameOverlay` variants plus checks for open UI states (haven_ui.showing, soulforge_ui.open, etc.). Draws in layered order so modals appear on top of overlays.

## Integration Points

- **Bridges**: `main.rs` <-> domain modules (`character/`, `achievements/`, `haven/`, `enhancement/`, `deep/`, `stormglass/`, `loom/`)
- **Input flow**: `main.rs` -> `input/mod.rs` (handle_game_input) -> `InputResult` -> `input_routing.rs` (route_game_input) -> `persistence.rs` (save_files)
- **Rendering flow**: `main.rs` -> `overlay.rs` (draw_game_overlays) -> `ui/` scene modules
- **Offline flow** (opening a hero): `update.rs` (load_character_for_game) -> `offline.rs` (apply_offline_xp, only after more than 60 seconds away) and `power_cores` (apply_offline_power_cores), then `main.rs` -> `offline.rs` (resolve_deep_offline) and `loom::catch_up()`, which goes by the Loom's own clock and not by the hero's. A hero on the Voyage (`vessel::on_voyage()`) gets none of it. After the computer slept with a hero in play, `main.rs` calls only `apply_offline_xp`; the Loom catches up on the next tick
- **First launch** opens creation once for an empty roster. Esc returns to the roster.
- **Quitting** finishes any autosave before saving the current state. If the write fails, the player stays in the game and can retry.
