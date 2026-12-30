# The Loom

Trace [production rules](../../openspec/specs/loom/spec.md) from [catch_up](clock.rs) through [production and shuttle pulls](logic.rs) to [patterns](patterns.rs). The account clock advances independently of hero time. Check Gateway discovery and prestige grants in [tick_loom](../core/tick_stages.rs).

- Use `LoomNodeRef` for sources. Allow extractors and strictly lower-tier shuttles. Split source rate between consumers. Preserve contention, buffer and stall behavior. Keep recipe validation and graph rendering aligned.
- Player shuttle upgrades were removed intentionally. Preserve the saved level and ignore upgrade input on shuttles.
- Advance requirement timers together only while all rates qualify. Pause without decay. Exclude the eternal pattern from completion counts used by Ascension and zone gates.
- For new saved floats, use `deserialize_with = "null_as_nan"` and supply a default in `repair_numbers`. [Persistence](persistence.rs) must recover non-finite values serialized as null.

**Verify** with `cargo test --test loom_tests`, `cargo test overlay_snapshot` and the progression check. Compare contention, offline catch-up and a reload.
