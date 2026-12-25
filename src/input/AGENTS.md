# Input Module

Keyboard input routing for the Game screen, dispatching to overlay handlers, minigame input processors, and base game controls.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Top-level dispatcher (`handle_game_input`) with numbered priority chain; modal dismiss handlers; debug menu routing; base game hotkeys |
| `types.rs` | `GameOverlay` enum (22 variants), `InputResult` enum (21 variants), `HavenUiState` struct, `HavenConfirmation` enum |
| `loom_input.rs` | Loom of Worlds overlay input: GraphView navigation (topology-based arrow key movement), shuttle build/demolish |
| `minigame_input.rs` | Dispatches keyboard events to all 14 challenge minigame input handlers; game-over cooldown (2s) logic |
| `haven_input.rs` | Haven overlay input: room selection, build confirmation, Storm Forge confirmation |
| `prestige_input.rs` | Prestige confirmation dialog and Vault item selection (equipment preservation across prestige) |
| `soulforge_input.rs` | Soulforge enhancement overlay: slot selection, confirm (checks level and cost again)/cancel, Soul Tithe toggle, hammering animation phase |
| `deep_input.rs` | The Deep overlay: the Layers, Active, Deploy (mission list and squad staging), Roster, and Recruit tabs, and the event response modal |
| `stormglass_input.rs` | Stormglass Exchange overlay: menu navigation, Invoke Trial (rolling animation + pick), Chrono Surge, Storm Sigils (etch/reroll/pick), Storm Lure |
| `time_vault_input.rs` | Time Vault overlay: branch/commit browsing, restore, fork, delete; GitHub cloud sync (token entry, repo selection, push/pull, divergence resolution) |
| `voyage_input.rs` | Act 2 "Crossing" screen input (`handle_voyage_input()` / `VoyageInputResult`): intro/scene/moment playback, boarding-ask and refit prompts, chart/junction/trim/souls/watch/farewell/rumors/manifest/keepsake/record/reckoning/dock view navigation. `VoyageInputResult` variants: `Handled`, `HandledNeedsSave`, `Quit`, `Jump` (Dock: commits the next crossing), `BuyDrive`/`BuyCapacity`/`BuyWard` (Reckoning: spend Salvage), `Ignored` |
| `harness.rs` | `#[cfg(test)]`-only headless input-replay harness (`InputHarness`) driving `handle_game_input`; see "Testing" below |
| `replay_tests.rs` | `#[cfg(test)]`-only replay test suite exercising key input paths via `InputHarness`; see "Testing" below |
| `fuzz_tests.rs` | `#[cfg(test)]`-only randomized input fuzzing over `InputHarness` — long unscripted key sequences across several discovery states, all 14 minigames, and (via `handle_voyage_input` directly) Act 2's Crossing screen, asserting only that dispatch and rendering never panic; see "Testing" below |

## Key Types

- **`GameOverlay`**: Enum with 22 variants representing the active modal/overlay. At most one is active at a time. Includes discovery modals, achievement browser, Time Vault, bug report, quit confirm, `VesselDiscovery` (signal discovery celebration), `Vessel { confirm_pending }` (construction overlay and launch confirmation), `PatternMilestoneUnlock { milestone }` (Loom pattern milestone celebration), and more.
- **`InputResult`**: Enum with 21 variants describing what happened after processing input. Variants range from `Continue` (no-op) to `NeedsSaveWithEvent` (save + git commit) to cloud sync actions like `PushCloud` and `ResolveConflict`. A new variant that can replace the save files must be added to `replaces_save_files()`.
- **`HavenUiState`**: Tracks Haven overlay visibility, selected room index, confirmation state, and open timestamp for animations.
- **`HavenConfirmation`**: Three-state enum (`None`, `Build`, `Forge`) for Haven build/forge confirmation dialogs.

## Input Dispatch Flow

`handle_game_input()` processes input through a strict numbered priority chain:

1. **Step 0**: Dismiss-on-any-key modals (offline welcome); Enter-dismiss modals (Leviathan encounter at step 0.25, Leviathan catch-miss at step 0.26)
2. **Step 0.5**: Achievement browser overlay (with nested title browser)
3. **Step 0.8**: Bug report overlay and browser link fallback modal
4. **Step 0.85**: Time Vault overlay (delegates to `time_vault_input`)
5. **Step 1**: Discovery/celebration modals (Haven, Soulforge, Stormglass, Deep, Loom, Vessel signal, fracture region, pattern milestone) -- Enter/Esc dismisses. In the Vessel signal, `[V]` opens the Vessel screen (step 0.9)
   - **Step 1c**: Achievement unlock modal -- Enter, Esc, or Space dismisses
   - **Step 1f**: Ascension confirm dialog -- Y confirms, N/Esc cancels
6. **Step 2**: Haven screen (delegates to `haven_input`)
7. **Step 2.5**: Soulforge overlay (delegates to `soulforge_input`)
8. **Step 2.7**: Stormglass Exchange overlay (delegates to `stormglass_input`)
9. **Step 2.8**: The Deep overlay (delegates to `deep_input`)
10. **Step 2.9**: Loom of Worlds overlay (delegates to `loom_input::handle_loom` when `loom_ui.open`)
11. **Step 2.95**: The Vessel overlay -- `if matches!(overlay, GameOverlay::Vessel { .. }) { return handle_vessel_overlay(...) }`
12. **Step 3**: Vault item selection (prestige equipment preservation)
13. **Step 4**: Prestige confirmation dialog
14. **Step 4.5**: Quit confirmation (pending challenges warning)
15. **Step 5**: Debug menu (backtick toggles, Tab/arrows navigate, Enter triggers)
16. **Step 6**: Active minigame (delegates to `minigame_input`)
17. **Step 7**: Challenge menu (open/navigate/select)
18. **Step 8**: Tab opens challenge menu
19. **Step 8.5**: Loom of Worlds toggle (`l`/`L` opens the Loom overlay, gated on `loom_state.persistent.discovered`)
20. **Step 9**: Base game hotkeys (P=prestige, H=haven, S=soulforge, G=stormglass, D=deep, A=achievements, T=time vault, U=ascension, W=wiki, V=vessel, !=bug report)

**Key pattern**: Overlays intercept before game input. Higher-numbered steps only execute if all earlier overlays/modals are inactive. This ensures modals always block background input.

## Minigame Input Pattern

Each of the 14 minigames follows the same structure in `minigame_input.rs`:
1. Check if game result exists -- if so, the first key only starts a 2s cooldown, and the next key after it applies the result and dismisses the screen
2. Map `KeyCode` to minigame-specific input enum (e.g., `ChessInput::Up`)
3. Call the minigame's `process_input()` function

The **forfeit pattern** (first Esc sets `forfeit_pending`, second Esc confirms) is implemented inside each minigame's logic, not in the input module.

## Keys handled elsewhere

- **Chrono Surge**: `main.rs` takes every key before `handle_game_input()` while a surge runs (Esc skips it) and while its summary is open (any key closes it).
- **Start screen**: `main_helpers/update.rs` handles the hero list's own keys, and `main_helpers/character_screens.rs` those of the screens to create, rename, and delete a hero.
- **Act 2 voyage**: after the launch, `main.rs` sends keys to `handle_voyage_input()` instead of `handle_game_input()`.

## Testing: the Input-Replay Harness

`handle_game_input` is exercised by [`harness.rs`](harness.rs) + [`replay_tests.rs`](replay_tests.rs) (both `#[cfg(test)]`, so they compile and run only under `cargo test`, in the binary crate where `input` lives). This is the programmable, assertable counterpart to the manual `drive-game` skill — the input analog of the UI snapshot tests.

`InputHarness` owns every piece of state a [`GameContext`](../main_helpers/game_context.rs) borrows, feeds `KeyEvent`s through the real dispatcher, records each `InputResult`, and can render the base frame for content assertions:

```rust
let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
h.haven.discovered = true;         // [H] is gated on discovery
h.char('h');                       // press a key, get the InputResult back
assert!(h.haven_ui.showing);
h.replay("Esc");                   // compact whitespace key script
assert!(!h.haven_ui.showing);
```

- All state fields are `pub` — arrange a scenario (open an overlay, flip a discovery flag) before pressing keys.
- `press` / `char` / `press_event` drive one key; `type_str` types a word; `replay` runs a whitespace-separated script (`"Tab Down Down Enter Esc"`; named keys `Enter Esc Tab Up Down Left Right Space Backspace Home End Delete`, else single chars).
- `results()` / `last()` expose the recorded `InputResult` history; `render(w, h)` returns the base-screen buffer debug string for `contains`-style assertions (byte-exact frames belong in `ui::snapshot_tests`, which can freeze the clock).

**Add coverage** for any input change by extending `replay_tests.rs` — cover the discovery gate, the modal-interception order (higher-priority overlays must swallow keys first), and Enter-only vs any-key dismissal.

**Assert the `InputResult`, not just the state.** Consequential presses return a variant that `main_helpers/input_routing.rs` turns into a save (`NeedsSave*`) or a save-with-git-commit (`NeedsSave*WithEvent(SaveEvent)`). A wrong variant persists nothing — silent data loss with no other tripwire — so pin the returned variant alongside the state change (e.g. prestige returns `NeedsSaveWithEvent(SaveEvent::PrestigeRank(n))`, title selection returns `NeedsSave`). The `InputResult: PartialEq` derive makes this an `assert_eq!`.

**Key press to save file.** The tests in `main_helpers/input_routing.rs` go one layer further: their `Session` sends keys through `InputHarness`, passes each `InputResult` to `dispatch_time_vault_action()` or `route_game_input()` as `main.rs` does, and reads the save files and git history back from a temp directory. Extend them when an action must persist something new.

**Per-handler tests** for `soulforge_input.rs`, `stormglass_input.rs`, `haven_input.rs`, and `minigame_input.rs` live in each file's own `mod tests` and also drive `InputHarness`. Handlers that read the time use `ui::clock::now_millis()`, so tests pin animation boundaries with `ui::clock::freeze_at_millis`. Any test that reaches disk must hold `core::paths::test_support::QuestDirGuard`, which points `QUEST_DIR` at a temp dir and serializes every test that sets it.

**Links and the clipboard** are never real in unit tests, so any key is safe to press. To check what a key opens or copies, hold a `utils::bug_report::test_support::FakeDesktop`.

**`fuzz_tests.rs`** complements the scripted replay tests: instead of asserting a specific outcome, it feeds `InputHarness` 200 random key presses per seed (weighted toward navigation keys), then renders the final frame. The only assertion is "no panic". This catches index-out-of-bounds and arithmetic-overflow bugs in input paths nobody thought to script, the same value a human mashing keys in `drive-game` provides, but exhaustive and reproducible from a printed seed.

Scenarios cover the key states of Act 1 plus a dedicated Act 2 net (Act 2/Vessel is a separate, dark-shipped system with its own input dispatcher — see `voyage_input.rs`):

| Scenario | What it exercises |
|----------|-------------------|
| `scenario_fresh` | Level 1, Zone 1, nothing discovered — every hotkey should bounce off its discovery gate |
| `scenario_midgame` | Level 45, P5, Zone 8, real gear — the bulk of a normal playthrough |
| `scenario_prestige_ready` | Level 999 so `[P]` reliably opens `PrestigeConfirm` |
| `scenario_boss` | A subzone boss fight in progress |
| `scenario_dungeon` | An active dungeon underneath the base game — dungeon progress is tick-driven, not input-driven, so base hotkeys must keep working over it |
| `scenario_fishing` | An active fishing session underneath the base game, same rationale as dungeon |
| `scenario_discovered` | Endgame state with Haven/Soulforge/Stormglass/Deep/Loom/Achievements all discovered and populated, so hotkeys open live overlays instead of no-ops — most likely to reach deep overlay navigation code |
| `fuzz_active_minigames_never_panic` | All 14 challenge minigames, one fresh instance per seed batch |
| `fuzz_voyage_input_never_panics` | `handle_voyage_input` (not `handle_game_input`) hammered with random keys across mid-leg/junction/arrived voyage scenarios |

## Integration Points

- **Imports from**: `challenges/` (menu processing, all 14 minigame input handlers), `character/prestige` (can_prestige, perform_prestige), `haven/` (try_build_room, can_forge_stormbreaker), `enhancement/` (roll_enhancement, costs), `deep/` (mission management, guild rank), `stormglass/` (sigils, spending), `achievements/` (browser, titles, sync), `ascension/` (ascend), `zones/` (sync_account_zone_unlocks), `loom/` (Loom of Worlds state), `vessel/` (functions: `can_launch`, `perform_launch`; types: `route`, `voyage::*`, `SceneModal`, `VoyageUiState`, `VoyageView`), `utils/debug_menu` (DebugMenu), `utils/bug_report` (open the browser, copy to the clipboard), `core/constants` (the wiki address), `main_helpers/game_context` (GameContext), `history/` (SaveEvent)
- **Consumed by**: `main.rs` calls `handle_game_input()`; `main_helpers/input_routing.rs::route_game_input()` consumes the returned `InputResult`
- **UI coupling**: Uses the state types of `ui::achievement_browser_scene`, `ui::title_browser_scene`, and `ui::time_vault_scene`, the Roman numerals of `ui::stats_prestige::to_roman()`, and the clock `ui::clock::now_millis()` (no rendering)
