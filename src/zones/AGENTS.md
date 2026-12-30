# Zone progression

Trace [zone rules](../../openspec/specs/zones/spec.md) through [gates](gates.rs), [access](access.rs) and [on_boss_defeated_with_cap](boss_defeat.rs). Test-only helpers can bypass real caps.

- Distinguish the current objective from a later unlock. `next_closed_gate` can report a future prestige requirement while the immediate task is to defeat the current boss. Optional challenges are detours.
- Keep `required_ascension` shared by account sync, boss advancement and hints. Compare Deep and Loom caps with prestige and Ascension, including older heroes and prestige resets. Unlocking a zone does not teleport the hero.
- Count overworld kills separately from dungeon kills. Check weapon gating, retreats, enrage and frontier backoff in [progression](progression.rs). Keep transient counters out of saves.
- Use the [enemy stat rows](../core/constants.rs) for scaling. Check [zone definitions](data.rs) and [advancement](advancement.rs) when extending progression.

**Verify** with `cargo test --test zone_tests`, `cargo test` and `cargo run --release --bin simulator -- --check-progression`. Compare queries to actual transitions below, at and above each gate.
