# Session orchestration

Follow [game-loop](../../openspec/specs/game-loop/spec.md) and [persistence](../../openspec/specs/persistence/spec.md) decisions from [main](../main.rs). Use [GameContext](game_context.rs) for borrowed session state.

- Trace keys through [input routing](input_routing.rs) to [save_files](persistence.rs). Finish autosaves before the final write. On failure keep the game open for retry. Suppress gameplay saves in debug mode.
- Check [hero loading](update.rs) and [offline processing](offline.rs) separately from waking a running session. Account systems can have their own clocks. Avoid double credit and skip normal catch-up during a Voyage.
- Keep first-launch creation escapable to the roster. Preserve modal order in [overlays](overlay.rs) and terminal recovery in [GameScreen](game_screen.rs), including panic paths.

**Verify** with `cargo test main_helpers` and `cargo test input::replay_tests`. Test reopening an isolated hero for save or catch-up changes.
