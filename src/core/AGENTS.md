# Game loop

Trace [game-loop behavior](../../openspec/specs/game-loop/spec.md) through [game_tick_with_context](tick.rs), [tick stages](tick_stages.rs) and [TickResult](tick_types.rs). The game, Chrono Surge and simulator share this path.

- Pass the supplied RNG into each stage. Preserve roll order. Active fishing returns early, skipping combat and later stages. Check both paths when adding work.
- Keep UI imports out of the tick. Store recent drops in state. Emit events and map them in [apply_tick_events](../tick_events.rs) and [main](../main.rs). Check real emitters before relying on an enum variant.
- Mark derived stats dirty when inputs change. Check `sync_derived_stats` before consuming cached equipment bonuses.
- Changed flags request writes from the caller. Debug mode must suppress every write even when a flag is set. Route writes through [write_save_file](save_file.rs).
- For [persistence](../../openspec/specs/persistence/spec.md), check [state serialization](game_state_serde.rs) and offline catch-up. Use [core time](clock.rs) for saved times and the [UI clock](../ui/clock.rs) for drawing.

**Verify** with `cargo test --test game_tick_tests` and the [progression check](../../scripts/README.md#checks-by-change). For state changes also run save compatibility and character tests.
