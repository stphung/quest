# Stormglass

Start with [Stormglass rules](../../openspec/specs/stormglass/spec.md). Trace [earning](earning.rs) separately from [spending](spending.rs) and [exchange input](../input/stormglass_input.rs).

- Use `storm_lure_block` for the menu, confirmation and rendering. Check affordability, an active lure and Leviathan progress. Follow consumption through [fishing](../fishing/logic.rs).
- Keep [sigil rotation](sigils.rs) deterministic for the UTC day. Invalidate bonuses after changes. Check actual combat or fishing effects as well as formatted signs and units.
- Verify discovery, salvage, dungeon caches, challenge payouts and failed Soulforge attempts at their callers. [finish_hammering](../main_helpers/soulforge.rs) handles consolation. Keep it out of enhancement settlement.

**Verify** with `cargo test --test stormglass_tests` and `cargo test overlay_snapshot`. Test a rejected purchase and a successful one through the input path.
