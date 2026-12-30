# Challenge minigames

Use [challenge rules and discovery weights](../../openspec/specs/challenges/spec.md), [CHALLENGE_TABLE](menu.rs) and [shared helpers](mod.rs). Follow [add-challenge](../../.agents/skills/add-challenge/SKILL.md) for a new game.

- Keep difficulty names Novice, Apprentice, Journeyman and Master. Check rewards before and after Stormglass discovery. Use the shared reward path.
- In [input](../input/minigame_input.rs), first Esc asks, second confirms a loss and leaves `forfeit_pending` set. Any other key cancels and does nothing else. Check before real-time opening pages and aim keys. When quitting with pending challenges, Enter leaves and any other key stays.
- Set `ai_thinking`, advance `ai_think_ticks`, block input and use `process_ai_thinking`. Seed Go’s background search from tick RNG. Only apply the reply on a tick after search and delay finish. Cancel when the turn disappears.
- Tune the computer with `dials()` in [Morris](morris/types.rs) and [Gomoku](gomoku/types.rs), then run [the tier check](../../tests/board_game_tiers.rs). Chess, Morris and Gomoku search inside the tick, so judge a change by its P99 and slowest move. Stop a search by counting positions, never by time.
- Use [shared UI](../ui/game_common.rs) for thinking and forfeit bars. Use white for the player, light red for the opponent, yellow for the cursor, green for the last move and dark gray for the board.

**Verify** the affected game, `cargo test snapshot_all_minigames` and input replay. Append new fixture games to preserve existing seeded rolls.
