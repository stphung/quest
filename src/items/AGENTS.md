# Loot and equipment

Start with [item rules](../../openspec/specs/items/spec.md) and [generate_item_with_rng](generation.rs). Preserve one seeded generation path. Share roll ranges between generation and [scoring](scoring.rs).

- Intrinsic power is independent of the hero. `auto_equip_if_better` also guards [fight strength](../core/power_rating.rs) and Mythic equipment. Check empty slots, weaker builds, rejected loot and derived-stat invalidation.
- For an affix, update [types](types.rs), `affix_base_range`, the generation pool and [names](names.rs). Follow [derived stats](../character/calculation.rs) to the actual consumer. A new field alone has no effect.
- For a slot, add a defaulted [equipment](equipment.rs) field, accessor, iteration, names, drop selection and slot count. Audit fixed lists in stat calculation, Soulforge, Vault, prestige and equipment UI. Migrate [enhancement levels](../enhancement/types.rs) before resizing the saved array. An incompatible length can silently reset account progress.

**Verify** with `cargo test --test item_tests` and `cargo test snapshot`. Test old saves and enhancement data for slot changes.
