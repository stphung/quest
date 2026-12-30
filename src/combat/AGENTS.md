# Combat

Follow [combat rules](../../openspec/specs/combat/spec.md) from [run_combat](../core/tick_stages.rs) into [update_combat](orchestration.rs) and back through `process_combat_events`.

- Build one `CombatBonuses` at the tick boundary. Pass bonuses and RNG explicitly. Check cached god items and sigil merging before adding a modifier.
- Trace [player](player_attack.rs) and [enemy](enemy_attack.rs) attacks separately. Preserve modifier order, damage floors, crit overflow and post-defense reductions. Check [power rating](../core/power_rating.rs) when changing attack cadence.
- Use [zone stats](../core/constants.rs) for generation. Distinguish ordinary deaths, retreat loops, boss enrage and dungeon failure. Check [boss progression](../zones/boss_defeat.rs) with both account caps. Award loot through the existing event path once.

**Verify** with `cargo test --test combat_tests`, `cargo test` and `cargo run --release --bin simulator -- --check-progression`. Test threshold crossings and simultaneous attacks.
