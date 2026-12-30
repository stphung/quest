# Terminal rendering

Start with [terminal behavior](../../openspec/specs/terminal-interface/spec.md), [responsive layout](responsive.rs) and the affected scene. Check exports in [mod.rs](mod.rs) and stacking in [draw_game_overlays](../main_helpers/overlay.rs).

- Draw the whole frame with Ratatui widgets. Clear overlay areas first. Keep gameplay read-only. Local selection and animation state belong to the UI.
- Get all drawing time from [ui::clock](clock.rs). No system time, random rolls or unstable ordering in render code. Keep fixture timestamps, seeds and masked build identifiers deterministic.
- Reuse [shared game widgets](game_common.rs) for minigames and follow [add-challenge](../../.agents/skills/add-challenge/SKILL.md). Check small windows, long labels and each responsive size.

**Verify** with `cargo test snapshot`, including `cargo test overlay_snapshot` for overlays. Review [main](snapshot_tests.rs) and [overlay](overlay_snapshot_tests.rs) diffs before accepting intended changes with `INSTA_UPDATE=always cargo test snapshot`. Commit reviewed snapshots. Fix nondeterminism before updating any expectations. Run the full suite for clock or fixture edits. Capture visual changes in the real game with [drive-game](../../.agents/skills/drive-game/SKILL.md).
