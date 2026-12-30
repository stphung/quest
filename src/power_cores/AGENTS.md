# Power Cores

Follow [Power Core rules](../../openspec/specs/power-cores/spec.md) from Deep breakthrough achievements to [get_unlocked_cores](types.rs) and [tick_power_cores](tick.rs).

- Keep the last-grant timestamps on the account’s Deep state, keyed by achievement. The live tick starts a missing clock. Avoid retroactive credit on unlock.
- Compare live and offline claims. Preserve leftover time across whole cycles. Confirm prestige credit, tick events and `deep_changed` so a reload cannot pay twice.
- [Hero loading](../main_helpers/update.rs) processes existing cores before offline Deep missions. A newly unlocked core starts on the next tick. Check the [countdown](../ui/stats_prestige.rs).

**Verify** with `cargo test --test misc_tests power_cores`. Include first unlock, partial cycles, multiple completed cycles and reload.
