# Soulforge

Trace [enhancement rules](../../openspec/specs/enhancement/spec.md) from [confirmation](../input/soulforge_input.rs) to [finish_hammering](../main_helpers/soulforge.rs) and [settle_attempt](logic.rs).

- Roll at confirmation. Charge only at settlement. Recheck the original level, slot and funds. Cancel a stale attempt completely. Never clamp the cost, reroll or apply a result to a changed slot. Clear attempts on hero switch.
- [Cost and chance arrays](types.rs) use target level minus one. The cumulative bonus uses current level. Scale slot attributes and affixes, leaving god item passives and bonuses alone.
- Keep progress account-wide. Migrate old level arrays before changing slot count. Check saves, achievements, derived stats and Stormglass consolation after settlement.

**Verify** with `cargo test --test enhancement_tests` and `cargo test overlay_snapshot`. Include success, failure, cancellation and switching heroes during hammering.
