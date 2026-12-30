---
name: add-challenge
description: Complete checklist for adding a new challenge minigame to Quest. Use this skill whenever someone wants to add a new challenge, minigame, puzzle, or game — even if they don't say "challenge" explicitly. Covers all 17 integration points across the codebase so nothing gets missed. Use PROACTIVELY when implementing any new challenge from a spec or plan.
---

# Add Challenge

Checklist for adding a new challenge minigame to Quest: 17 integration points, then the tests and docs that list every minigame. The compiler catches most missed match arms, but not all of them; step 5 (`CHALLENGE_TABLE`), step 6, step 7 (the return value), step 16, and the tests and docs fail silently or late.

Work through the steps in order. The project compiles again after step 15.

Models to copy, instead of working only from the snippets below:
- **Logic of a puzzle**: `src/challenges/vault_warden/`
- **Computer opponent**: `src/challenges/gomoku/`
- **Real-time game**: `src/challenges/snake/`
- **Scene**: `src/ui/shard_fusion_scene.rs`

`src/challenges/AGENTS.md` has the conventions for colors, computer opponents, and forfeits.

## Before You Start

You need a design spec or clear description covering:
- Game name and mechanic
- Difficulty scaling (grid size, speed, depth, etc.)
- Win/loss conditions
- Rewards per difficulty tier (stormglass, prestige_ranks, fishing_ranks)
- Achievement names and point values
- Unicode icon for the challenge menu, different from every other game's (a test checks this)
- Discovery weight (see `CHALLENGE_TABLE` in `src/challenges/menu.rs`)

If you don't have one, start with the `openspec-propose` skill. The delta specs should cover the specs listed under "Tests and Docs".

## Integration Checklist

### Phase 1: Core Game Logic (3 files to create)

#### 1. Create `src/challenges/<game>/types.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum <Game>Difficulty {
    Novice,
    Apprentice,
    Journeyman,
    Master,
}

// Generates ALL, from_index(), and name()
difficulty_enum_impl!(<Game>Difficulty);
```

Also define:
- `<Game>Result` enum: `Win`, `Loss`, optionally `Draw`. Derive `Clone, Copy`; there is no Forfeit variant
- `<Game>Input` enum: `Up`, `Down`, `Left`, `Right`, `Select`, `Forfeit`, `Other`, or what the game needs
- `<Game>Game` struct, deriving `Debug, Clone`, with at least `difficulty`, `game_result: Option<<Game>Result>`, and `forfeit_pending: bool`

A game with a computer opponent also needs `ai_thinking: bool` and `ai_think_ticks: u32`; a real-time game needs `waiting_to_start: bool` and `accumulated_time_ms: u64`. An open minigame is never saved, so none of these types needs serde.

#### 2. Create `src/challenges/<game>/logic.rs`

- `pub fn start_<game>_game<R: Rng>(difficulty: <Game>Difficulty, rng: &mut R) -> ActiveMinigame`. Leave out `rng` if the start isn't random. Never call `rand::rng()` in here, or the tests can't use a fixed seed
- `pub fn process_input(game: &mut <Game>Game, input: <Game>Input)`, starting like this:

```rust
if game.game_result.is_some() {
    return;
}
if game.forfeit_pending && input != <Game>Input::Forfeit {
    crate::challenges::cancel_forfeit_if_pending(&mut game.forfeit_pending);
    return; // the key that cancels does nothing else
}
```

- In its `Forfeit` arm:

```rust
crate::challenges::handle_forfeit(
    &mut game.game_result,
    &mut game.forfeit_pending,
    <Game>Result::Loss,
);
```

- With a computer opponent: `pub fn process_ai_thinking<R: Rng>(game: &mut <Game>Game, rng: &mut R)` (use this exact name), and `process_input` ignores all input while `ai_thinking`
- Real-time: `pub fn tick_<game>(game: &mut <Game>Game, dt_ms: u64) -> bool`, which does nothing while the result is set, `waiting_to_start`, or `forfeit_pending`, and limits how much time one call can make up

#### 3. Create `src/challenges/<game>/mod.rs`

```rust
//! <Game> challenge — <one line on the mechanic>.

pub mod logic;
pub mod types;

pub use logic::{process_input, start_<game>_game};
pub use types::{<Game>Difficulty, <Game>Game, <Game>Input, <Game>Result};

impl_apply_game_result! {
    fn apply_<game>_result;
    variant: <Game>;
    result_body: |result, _state, _reward| { matches!(result, <Game>Result::Win) }
    game_type: crate::achievements::MinigameType::<Game>;
}
```

### Phase 2: Wire Into Challenge System (2 files to modify, more if the game ticks)

#### 4. `src/challenges/mod.rs`

- Add `pub mod <game>;` to the module declarations
- Add the Difficulty, Game, and Result types to the `pub use self::{...}` block
- Add an `ActiveMinigame::<Game>(<Game>Game)` variant
- Add an arm in `has_game_result()`: `ActiveMinigame::<Game>(g) => g.game_result.is_some()`

#### 5. `src/challenges/menu.rs`

- Add a `ChallengeType::<Game>` variant
- Add arms in `ChallengeType::icon()` and `ChallengeType::discovery_flavor()`
- Implement `DifficultyInfo` for `<Game>Difficulty`: `name()`, `reward()`, and optionally `extra_info()`. It can also go in the game's `logic.rs`
- Add an arm in `accept_selected_challenge()`:

```rust
ChallengeType::<Game> => {
    let d = <Game>Difficulty::from_index(difficulty_index);
    start_<game>_game(d, &mut rand::rng())
}
```

- Add an arm in `create_challenge()` with the title and description
- Add an entry in `CHALLENGE_TABLE` with the discovery weight. The compiler does not notice if you forget it: the game is then never offered

#### 6. Ticking (only if something happens without a key press)

- **Computer opponent or animation**: add an arm in `tick_challenge_ai()` in `src/core/tick_stages.rs`, which runs every 100ms. It ends in `_ => {}`, so the compiler does not notice a missing arm
- **Real-time**: call `tick_<game>()` in the real-time block of `src/main.rs`, next to `tick_snake()`, and add the game to `is_realtime_minigame()` in `src/main_helpers/scene.rs`

A game that only reacts to keys needs neither.

### Phase 3: Input & UI (4 files to create/modify)

#### 7. `src/input/minigame_input.rs`

Import the game's items as the others do (`process_input as process_<game>_input`), then add an arm in `handle_minigame()`:

```rust
ActiveMinigame::<Game>(game) => {
    if game.game_result.is_some() {
        state.last_minigame_win = apply_<game>_result(state, max_fishing_rank);
        return result_for_challenge(&state.last_minigame_win);
    }
    let input = match key.code {
        KeyCode::Up => <Game>Input::Up,
        KeyCode::Down => <Game>Input::Down,
        KeyCode::Left => <Game>Input::Left,
        KeyCode::Right => <Game>Input::Right,
        KeyCode::Enter => <Game>Input::Select,
        KeyCode::Esc => <Game>Input::Forfeit,
        _ => <Game>Input::Other,
    };
    process_<game>_input(game, input);
}
```

Without `last_minigame_win` the win unlocks no achievement, and without `result_for_challenge()` it isn't saved.

The tests in this file have three matches to extend: the one that sets a result, `event_name()`, and the one that reads `forfeit_pending`. Add a `<game>_keys` test like the other games'.

#### 8. Create `src/ui/<game>_scene.rs`

```rust
use super::game_common::{
    create_game_layout, render_forfeit_status_bar, render_game_over_overlay,
    render_info_panel_frame, render_minigame_too_small, render_status_bar, GameResultType,
};

pub fn render_<game>_scene(
    frame: &mut Frame,
    area: Rect,
    game: &<Game>Game,
    ctx: &super::responsive::LayoutContext,
    show_dismiss_hint: bool,
    stormglass_discovered: bool,
) {
```

It does this, in order:
1. If `game.game_result` is set, draw the result with `render_game_over_overlay(frame, area, result_type, title, message, reward, show_dismiss_hint)` and return. The three texts are `&str`
2. If the area is too small for the board, call `render_minigame_too_small()` and return
3. Call `create_game_layout()` with an info panel width of 26, then draw the board in `layout.content`, the status bar in `layout.status_bar`, and the info panel (inside `render_info_panel_frame()`) in `layout.info_panel`

On the result screen:
- A `Loss` with `forfeit_pending` still set is a forfeit: show `GameResultType::Forfeit` and a text that fits
- Get the reward text of a win from `game.difficulty.reward().description(stormglass_discovered)`. Don't write it by hand: a hero who hasn't discovered Stormglass gets XP instead

In the status bar, a computer opponent's turn comes first (`render_thinking_status_bar()`), then `render_forfeit_status_bar()`, which returns `true` when it drew the question, then the normal controls. A real-time game shows `render_start_prompt()` while it waits to start.

Rendering must not read the clock or a random number, or the snapshots change on every run (see `src/ui/AGENTS.md`).

#### 9. `src/ui/mod.rs`

- Add `pub mod <game>_scene;`
- Add an arm in `draw_right_content()` that calls `<game>_scene::render_<game>_scene()`

#### 10. `src/ui/challenge_menu_scene.rs`

Add an arm to the difficulty selector match in `render_detail_view()`:

```rust
ChallengeType::<Game> => {
    render_difficulty_selector(
        frame,
        chunks[2],
        &<Game>Difficulty::ALL,
        menu.selected_difficulty,
        stormglass_discovered,
    );
}
```

### Phase 4: Achievements (4 files to modify)

#### 11. `src/achievements/milestones.rs`

Add a `<Game>` variant to the `MinigameType` enum.

#### 12. `src/achievements/types.rs`

- Add 4 `AchievementId` variants: `<Game>Novice`, `<Game>Apprentice`, `<Game>Journeyman`, `<Game>Master`. Saves hold these names, so they can't be renamed later
- Raise `VARIANT_COUNT` by 4

#### 13. `src/achievements/data.rs`

- Add 4 `AchievementDef` entries (`id`, `name`, `description`, `category`, `icon`, `points`) to `ALL_ACHIEVEMENTS`:
  - Points: 10 (Novice), 25 (Apprentice), 50 (Journeyman), 100 (Master) for most games
  - Category: `AchievementCategory::Challenges`
  - Description: "[What the win is] on [Difficulty] difficulty"
- Add the 4 ids to the `all_ids` list in this file's tests

#### 14. `src/achievements/handlers.rs`

Add 4 arms in `on_minigame_won()`:

```rust
(MinigameType::<Game>, MinigameDifficulty::Novice) => Some(AchievementId::<Game>Novice),
(MinigameType::<Game>, MinigameDifficulty::Apprentice) => Some(AchievementId::<Game>Apprentice),
(MinigameType::<Game>, MinigameDifficulty::Journeyman) => Some(AchievementId::<Game>Journeyman),
(MinigameType::<Game>, MinigameDifficulty::Master) => Some(AchievementId::<Game>Master),
```

### Phase 5: Remaining Integration (3 files to modify)

#### 15. `src/stormglass/spending.rs`

Invoke Challenge offers every type in `CHALLENGE_TABLE`, so it only needs the name. Add an arm in `challenge_type_name()`:

```rust
ChallengeType::<Game> => "<Full Display Name>",
```

Raise the counts in the tests `invoke_challenge_can_offer_all_14_types` (and its name) and `invoke_challenge_leaves_out_pending_types`.

#### 16. `src/ui/achievement_details.rs`

Add an entry to the `challenge_games` array. The compiler does not notice if you forget it:

```rust
(
    "<Display Name>",
    [
        AchievementId::<Game>Novice,
        AchievementId::<Game>Apprentice,
        AchievementId::<Game>Journeyman,
        AchievementId::<Game>Master,
    ],
),
```

The name column is 19 characters wide.

#### 17. `src/utils/debug_menu.rs`

- Add a `DebugAction::Trigger<Game>Challenge` variant and list it in `CHALLENGE_ACTIONS`
- Add its label arm ("Trigger <Game> Challenge") and its dispatch arm
- Add `trigger_<game>_challenge(state)`, which returns a message and refuses when the challenge is already pending, and a test for it. Copy `trigger_vault_warden_challenge()`

## Tests and Docs

Tests that list every minigame:
- `all_challenges()` in `src/fixtures.rs`: add a started Journeyman game at the **end**; anywhere else it changes the random rolls, and so the snapshots, of the games after it. This gives the game a full-screen snapshot and runs the input tests on it
- The `types` list in `challenge_menu_shows_the_selected_challenge` in `src/ui/small_window_tests.rs`

Docs that list or count the minigames:
- `openspec/specs/challenges/spec.md` (the roster, the weight table with its percentages, and a requirement with the game's rules and rewards), and the counts in the `achievements`, `stormglass`, and `diagnostics` specs. If the game needs an unusually large area, also the sizes in `terminal-interface`

Update affected module guides only if integration points, traps or verification change. Keep the roster and counts in the specs.

## Verification

```bash
cargo test --lib challenges
INSTA_UPDATE=always cargo test snapshot_all_minigames  # creates minigame_<name>_xl_160x45.snap
git status src/ui/snapshots                            # only the new file, no changed ones
cargo test snapshot
cargo test --bin quest minigame_input
make check
```

Read the new snapshot before you commit it. Then play the game once with the `drive-game` skill; the debug menu entry from step 17 offers it at once.

Common failures:
- **Count mismatch in the achievement tests**: `VARIANT_COUNT`, `ALL_ACHIEVEMENTS`, and `all_ids` disagree (steps 12 and 13)
- **Every other minigame snapshot changed**: the new game isn't last in `all_challenges()`
- **Panic "add <game> to event_name"**: step 7, the tests
