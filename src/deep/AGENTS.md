# The Deep

Use [expedition rules](../../openspec/specs/deep/spec.md) and [launch_mission and tick_all_missions](missions.rs). Follow the live caller and Deep simulator. The older `start_mission`, single-mission tick, check-in events and offline resolver are test paths. Live launches start with empty event lists.

- Keep Deep progress [account-wide](persistence.rs). Prestige advances the generation without clearing progress. Session totals are cumulative. Preserve the saved `UtcTime` format. Exercise elapsed wall time both while playing and when loading.
- Use `GuildRank::MIN`. Layers are one-based and zero has no record. Once all layers clear, the frontier advances beyond the deepest layer.
- Check [layer thresholds](layers.rs), [mission economy](economy.rs), squad eligibility, narratives and the simulator together when extending a tier. The Gateway replaces the last breakthrough. Preserve repair of older open-Gateway saves.
- Follow results through [tick stages](../core/tick_stages.rs) into achievements, Power Cores, Fracture caps and Loom discovery. Avoid awarding a second benefit during catch-up.

**Verify** with `cargo test --test deep_tests` and `cargo run --bin deep_simulator -- --hours 24 --seed 1 --strategy balanced`. Run overlay snapshots for UI changes and compatibility tests for saved fields.
