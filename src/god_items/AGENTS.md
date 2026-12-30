# God items

Read [god item rules](../../openspec/specs/god-items/spec.md) and [CachedGodItemBonuses::compute](types.rs). Gameplay consumes cached bonuses. Equipment-scanning helpers used in tests can hide stale caches.

- Recalculate or invalidate derived stats whenever gear changes. Protect Mythic items in [auto_equip_if_better](../items/scoring.rs). Soulforge scales ordinary slot stats independently of unique effects.
- Trace each effect to its consumer. Check sigil merging in [run_combat](../core/tick_stages.rs), damage, defense, attack cadence, regeneration and [power rating](../core/power_rating.rs). Movement and fishing reductions also affect timers. The first cast is special.
- Keep forge actions, Mythic styling and saved item identities consistent.

**Verify** with `cargo test --test misc_tests god_items`. Equip, replace and remove the item. Confirm the next tick sees the new bonuses.
