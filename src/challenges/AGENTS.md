# Challenge Minigames

This module contains player-controlled challenge minigames. Challenges are discovered randomly during gameplay (requires P1+) and appear in the challenge menu for the player to accept or decline.

## Adding a New Challenge

Follow the [`add-challenge` skill](../../.agents/skills/add-challenge/SKILL.md). It lists every file to create or change, here and in `core`, `input`, `ui`, `achievements`, `stormglass`, and `utils`, with an example for each, and says which existing game to copy.

## Module Structure

```
src/challenges/
├── mod.rs      # ActiveMinigame, the shared macros, rewards, and forfeit helpers
├── menu.rs     # ChallengeType, the menu, DifficultyInfo, discovery and CHALLENGE_TABLE
└── <game>/
    ├── mod.rs      # Public exports
    ├── types.rs    # Game, Difficulty, and Result
    └── logic.rs    # Start function, input processing, rules
```

Some games have more files:
- `ai.rs` - Minimax AI (Morris, Gomoku)
- `mcts.rs` - Monte Carlo Tree Search (Go)
- `rules.rs` - Legal moves (Chess)
- `generation.rs` - Puzzle generation (Sudoku)
- `levels.rs` - Fixed levels (Vault Warden)

## Shared Parts (`mod.rs`)

- `difficulty_enum_impl!(NewGameDifficulty)` generates `ALL`, `from_index()`, and `name()` for the four tiers.
- `impl_apply_game_result!` generates the function that ends a game: it pays the reward through `apply_challenge_rewards()`, clears `state.active_minigame`, and returns `Some(MinigameWinInfo)` for a win. All 14 games use it:

```rust
impl_apply_game_result! {
    fn apply_newgame_result; // leave this line out to get `apply_game_result`
    variant: NewGame;
    // `true` when the player won. Use a block for extra effects, as Chess does.
    result_body: |result, _state, _reward| { matches!(result, NewGameResult::Win) }
    game_type: crate::achievements::MinigameType::NewGame;
}
```

- `handle_forfeit()` and `cancel_forfeit_if_pending()` are the two halves of the forfeit flow below.

`src/input/minigame_input.rs` calls the generated function when the player closes the result screen, stores what it returns in `state.last_minigame_win`, and returns `result_for_challenge(..)`. That is what unlocks the achievement and saves the win, so a game that skips it loses both.

## Ticking

Most games change only when the player presses a key. The others are ticked from outside this module:

- **Computer opponents and animations** (Chess, Morris, Gomoku, Go, Shard Fusion): every 100ms, from `tick_challenge_ai()` in `src/core/tick_stages.rs`.
- **Real-time games** (Snake, Flappy Bird, JezzBall, Sigil Surge): every ~16ms, from the real-time block in `src/main.rs`, which runs while `is_realtime_minigame()` in `src/main_helpers/scene.rs` is true. Their tick functions take the elapsed milliseconds and limit how much time one call can make up.

## Conventions

### Colors
- Player pieces: `Color::White`
- AI pieces: `Color::LightRed`
- Cursor highlight: `Color::Yellow`
- Last move highlight: `Color::Green`
- Grid/board: `Color::DarkGray`

### AI Thinking
- Set `ai_thinking = true` when the AI turn begins
- Increment `ai_think_ticks` each tick
- Execute the AI move after a delay (Go 5-15 ticks by difficulty, Gomoku 9-15, Morris a random 10-30, Chess a random 15-39 plus 1 per 5 legal moves)
- Go starts a background search on the first tick with a seed from the tick RNG. Only the tick applies the reply, after both the search and the delay finish. Dropping the turn cancels the search.
- Ignore all input meanwhile, and show it with `render_thinking_status_bar`
- Name the function `process_ai_thinking()`, not after the game

### Forfeit Flow
1. First Esc: `handle_forfeit()` sets `forfeit_pending = true`
2. Second Esc: `handle_forfeit()` sets the result to `Loss` (there is no separate Forfeit variant)
3. Any other key: `cancel_forfeit_if_pending()`, and nothing else happens. Check this before the opening page of a real-time game and before the game's own keys. In JezzBall and Sigil Surge the aim keys work on that page, so the order matters
4. Show the question with `render_forfeit_status_bar`
5. `forfeit_pending` stays `true` after a confirmed forfeit, so the result screen can tell a forfeit from a defeat

### Quit Confirmation
When the player quits the game while challenges are pending, a confirmation dialog appears warning that pending challenges will be lost. [Enter] leaves, any other key stays.

### Rewards (`ChallengeReward`)
```rust
ChallengeReward {
    prestige_ranks: 1,     // Direct prestige gain
    stormglass: 4_000,     // Stormglass currency (XP fallback if not yet discovered)
    fishing_ranks: 0,      // Fishing rank gain; 1,000 Stormglass for each one over the hero's limit
}
```

All challenges award Stormglass currency, and higher difficulties give more. If the player has not yet discovered Stormglass, the reward falls back to XP. `ChallengeReward::within_fishing_limit()` turns fishing ranks over the hero's limit into Stormglass (`STORMGLASS_PER_LOST_FISHING_RANK`). The payment uses it, and so does `RewardTerms::describe()`, which gives the menu and every result screen their text. Don't show `description()` directly: it doesn't know the hero. Each game's `DifficultyInfo` implementation holds its rewards; [the challenges spec](../../openspec/specs/challenges/spec.md) lists them all.

## Discovery Weights

Challenges are discovered randomly (~2hr average). The `CHALLENGE_TABLE` in `menu.rs` controls relative probability:

| Challenge | Weight | ~Probability | Rationale |
|-----------|--------|--------------|-----------|
| Rune | 30 | ~12% | Fastest (~2 min) |
| Minesweeper | 28 | ~11% | Fast puzzle |
| Snake | 22 | ~9% | Quick action |
| Flappy Bird | 20 | ~8% | Moderate action |
| Sigil Surge | 20 | ~8% | Moderate action-puzzle |
| Shard Fusion | 20 | ~8% | Moderate puzzle (2048-style) |
| Runic Lights | 20 | ~8% | Moderate puzzle |
| JezzBall | 18 | ~7% | Moderate action |
| Sudoku | 18 | ~7% | Moderate puzzle |
| Vault Warden | 18 | ~7% | Moderate puzzle |
| Gomoku | 15 | ~6% | Medium-length strategy |
| Morris | 12 | ~5% | Longer strategy |
| Chess | 8 | ~3% | Long commitment |
| Go | 7 | ~3% | Longest game |

When adding a new challenge, add it to `CHALLENGE_TABLE` with an appropriate weight.

Haven's Library raises the discovery chance.

## Existing Challenges

| Challenge | Board | AI Type | Special Features |
|-----------|-------|---------|------------------|
| Chess | 8x8 | chess-engine crate | Move history, piece selection. Take legal moves from `chess/rules.rs`: the crate's own list has holes, and its `play_move()`, `is_checkmate()`, and `is_stalemate()` share them |
| Morris | 24 points | Minimax (`ai.rs`) | Mill detection, 3 phases |
| Gomoku | 15x15 | Minimax depth 2-5 (`ai.rs`) | Win line detection |
| Minesweeper | Variable | N/A (puzzle) | Flood fill reveal, flags |
| Rune | 3-5 slots | N/A (puzzle) | Mastermind-style feedback |
| Go | 9x9 | MCTS | Captures, ko rule, territory scoring, `WHITE_HEAD_START` (6 points). `scoring_rules()`, `short_scoring_rules()` (narrow windows) and `score_line()` are the texts on screen |
| Snake (Serpent's Path) | 26×26 grid | N/A (action) | Real-time ~60 FPS, direction-based movement, Novice 10 food/200ms, Master 25 food/90ms |
| Flappy Bird (Skyward Gauntlet) | 50×18 area | N/A (action) | Real-time ~60 FPS, gravity/flap physics, pipe obstacles with `pipe_gap` 7→4 (drawn and shown as 8/6/6/4 rows, see `drawn_gap()`), 3 lives |
| JezzBall (Containment Breach) | 34×22 grid | N/A (action) | Real-time ~60 FPS, ball physics, wall-building to capture area, 3 lives, 2-5 balls (Novice→Master), target 60-84% |
| Sigil Surge (Runic Shift) | 6×12 grid | N/A (action-puzzle) | Real-time ~60 FPS, panel-matching with 5 rune colors, 3 lives, rising blocks (7000-3000ms interval), chain combos |
| Sudoku (Sigil Matrix) | 9×9 grid | N/A (puzzle) | Classic Sudoku, cursor navigation |
| Shard Fusion | 4×4 grid | N/A (puzzle) | 2048-style tile merging, target values (256-2048 by difficulty), slide animations |
| Runic Lights | 3×3 to 6×6 grid | N/A (puzzle) | Lights Out puzzle (a toggle flips a rune and its neighbors), move limit 15-48 |
| Vault Warden | Variable | N/A (puzzle) | Sokoban puzzle, 155 fixed vaults (38/38/38/41 by difficulty), 5 restarts |
