# Ascension

Use [Ascension rules](../../openspec/specs/ascension/spec.md) and [can_ascend and ascend](logic.rs) for eligibility and spending. Read the next level’s requirements and multiplier from [types](types.rs).

- Keep the level on the hero. Derive gates from account Deep progress or completed Loom patterns. Check the dialog and actual purchase with a missing gate and insufficient ranks.
- Trace the multiplier through [run_combat and sync_derived_stats](../core/tick_stages.rs). Apply it to maximum HP after flat prestige HP and before the sigil bonus.
- Check purchase achievements directly. The existence of an `Ascended` event does not mean it fires. Recheck [zone access](../zones/access.rs) and the Vessel gate when changing tiers.

**Verify** with `cargo test --test misc_tests ascension` and the progression check. Exercise the switch between Deep and Loom gates.
