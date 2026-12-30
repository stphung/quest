# Haven

Follow [Haven rules](../../openspec/specs/haven/spec.md) through [try_build_room](logic.rs) and [compute_bonuses](bonus.rs). Progress belongs to the account and survives prestige.

- Add a room to [HavenRoomId and ALL](room_defs.rs). Define the name, description, parent and child links, depth, tiers and cost. Keep both directions of the tree consistent.
- Define and format its bonus. Pass computed bonuses explicitly to consumers. Call `state.invalidate_bonuses()` on room changes so cached sigil and Haven values refresh.
- Update the [tree](../ui/haven_tree.rs) and [summary](../ui/haven_scene.rs), then check build achievements. Exercise Vault retention and Stormbreaker forging when touching those paths.

**Verify** with `cargo test --test haven_tests` and `cargo test overlay_snapshot`. Check failed purchases, upgrades and a second hero on the same isolated account.
