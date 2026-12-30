# Keyboard input

Follow [terminal behavior](../../openspec/specs/terminal-interface/spec.md) from [handle_game_input](mod.rs) through [InputResult](types.rs) to [route_game_input](../main_helpers/input_routing.rs).

- Preserve priority. A modal must consume the key before an overlay or base hotkey sees it. Check discovery gates and Enter on the selected row. Base keys still work during dungeon exploration.
- Check [minigame input](minigame_input.rs) for the [forfeit sequence](../challenges/AGENTS.md), AI turns and the dismissal cooldown. A result key must not apply rewards twice.
- Extend [replay tests](replay_tests.rs) with [InputHarness](harness.rs). Assert state, visible frame and returned result for consequential keys. A missing `NeedsSave` can lose progress despite a correct frame. Follow the routing tests through a real isolated write.
- Use `FakeDesktop` from [bug reports](../utils/bug_report.rs) for links, clipboard and failure fallbacks.

**Verify** with `cargo test input::replay_tests`. Exercise real keys with [drive-game](../../.agents/skills/drive-game/SKILL.md) for visual or end-to-end changes.
