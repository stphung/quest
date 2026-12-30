# Fishing

Follow [fishing behavior](../../openspec/specs/fishing/spec.md) from [discovery](discovery.rs) through [tick_fishing_with_haven_result](logic.rs) to [process_fishing_tick](../core/tick_stages.rs). The string-only wrappers are test paths.

- Use `FishingMessageKind` and result flags. Never infer rewards from words. Follow a drop through equip or salvage. Active fishing skips combat.
- For a rarity, check [FishRarity](types.rs), [names and rolls](generation.rs), XP and chance tables, [drop rules](drops.rs), catch text and the item-rarity mapping. For a phase, update timing and every transition.
- Thread Haven bonuses through the tick. Check [rank limits](rank.rs), challenge overflow, first-cast timers and Leviathan encounters. Use [storm_lure_block](../stormglass/spending.rs) for purchase eligibility and consume the lure on encounter.

**Verify** with `cargo test --test fishing_tests`. Check seeded catches, full rank, active lures and save compatibility for persistent changes.
