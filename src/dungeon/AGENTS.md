# Dungeons

Follow [dungeon rules](../../openspec/specs/dungeon/spec.md) through [generation](generation.rs), [find_next_room](pathfinding.rs) and [room resolution](logic.rs).

- Carving starts at the center. `place_special_rooms` chooses the actual entrance afterward. Preserve reachable paths to the key and boss. Discovery state steers exploration separately from what the map reveals.
- Use the dungeon's original zone for enemy generation. Resolve [treasure](rewards.rs) once on first entry. Check revisits and resuming a saved dungeon.
- For a new room, update [RoomType and narration](types.rs), placement, movement, clearing and the [map](../ui/dungeon_map.rs). Check enemy spawning, damage and [tick events](../core/tick_stages.rs).

**Verify** with `cargo test --test misc_tests dungeon`. Exercise victory, death and a save mid-run. Review snapshots for map changes.
