//! Minigame input handling for all 11 challenge types.

use super::InputResult;
use crate::challenges::chess::logic::{
    apply_game_result as apply_chess_result, process_input as process_chess_input, ChessInput,
};
use crate::challenges::flappy::logic::{
    apply_game_result as apply_flappy_result, process_input as process_flappy_input,
    FlappyBirdInput,
};
use crate::challenges::go::{apply_go_result, process_input as process_go_input, GoInput};
use crate::challenges::gomoku::logic::{
    apply_game_result as apply_gomoku_result, process_input as process_gomoku_input, GomokuInput,
};
use crate::challenges::jezzball::logic::{
    apply_game_result as apply_jezzball_result, process_input as process_jezzball_input,
    JezzballInput,
};
use crate::challenges::minesweeper::logic::{
    apply_game_result as apply_minesweeper_result, process_input as process_minesweeper_input,
    MinesweeperInput,
};
use crate::challenges::morris::logic::{
    apply_game_result as apply_morris_result, process_input as process_morris_input, MorrisInput,
};
use crate::challenges::rune::logic::{
    apply_game_result as apply_rune_result, process_input as process_rune_input, RuneInput,
};
use crate::challenges::runic_lights::{
    apply_runic_lights_result, process_input as process_runic_lights_input, RunicLightsInput,
};
use crate::challenges::runic_shift::logic::{
    apply_game_result as apply_runic_shift_result, process_input as process_runic_shift_input,
    RunicShiftInput,
};
use crate::challenges::shard_fusion::{
    apply_shard_fusion_result, process_input as process_shard_fusion_input, ShardFusionInput,
};
use crate::challenges::snake::logic::{
    apply_game_result as apply_snake_result, process_input as process_snake_input, SnakeInput,
};
use crate::challenges::sudoku::{
    apply_game_result as apply_sudoku_result, process_sudoku_input, SudokuInput,
};
use crate::challenges::vault_warden::{
    apply_vault_warden_result, process_input as process_vault_warden_input, VaultWardenInput,
};
use crate::challenges::{ActiveMinigame, MinigameWinInfo};
use crate::core::game_state::GameState;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// Duration to ignore input after game-over screen appears.
pub(super) const GAME_OVER_COOLDOWN: std::time::Duration = std::time::Duration::from_secs(2);

/// Convert a minigame win into a save-with-event result, or Continue for losses.
fn result_for_challenge(win_info: &Option<MinigameWinInfo>) -> InputResult {
    match win_info {
        Some(info) => InputResult::NeedsSaveWithEvent(crate::history::SaveEvent::ChallengeWon(
            format!("{:?}", info.game_type),
            format!("{:?}", info.difficulty),
        )),
        None => InputResult::Continue,
    }
}

pub(super) fn handle_minigame(
    key: KeyEvent,
    state: &mut GameState,
    max_fishing_rank: u32,
) -> InputResult {
    if let Some(ref minigame) = state.active_minigame {
        if minigame.has_game_result() {
            let now = crate::ui::clock::now_instant();
            match state.game_over_shown_at {
                None => {
                    // First keypress after game-over: start cooldown, swallow input
                    state.game_over_shown_at = Some(now);
                    return InputResult::Continue;
                }
                Some(shown_at) if now.duration_since(shown_at) < GAME_OVER_COOLDOWN => {
                    // Still in cooldown: swallow input
                    return InputResult::Continue;
                }
                _ => {
                    // Cooldown expired: dismiss game-over
                    state.game_over_shown_at = None;
                }
            }
        }
    }

    if let Some(ref mut minigame) = state.active_minigame {
        match minigame {
            ActiveMinigame::Rune(rune_game) => {
                if rune_game.game_result.is_some() {
                    state.last_minigame_win = apply_rune_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Left => RuneInput::Left,
                    KeyCode::Right => RuneInput::Right,
                    KeyCode::Up => RuneInput::Up,
                    KeyCode::Down => RuneInput::Down,
                    KeyCode::Enter => RuneInput::Submit,
                    KeyCode::Char('f') | KeyCode::Char('F') => RuneInput::ClearGuess,
                    KeyCode::Esc => RuneInput::Forfeit,
                    _ => RuneInput::Other,
                };
                let mut rng = rand::rng();
                process_rune_input(rune_game, input, &mut rng);
            }
            ActiveMinigame::Minesweeper(minesweeper_game) => {
                if minesweeper_game.game_result.is_some() {
                    state.last_minigame_win = apply_minesweeper_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => MinesweeperInput::Up,
                    KeyCode::Down => MinesweeperInput::Down,
                    KeyCode::Left => MinesweeperInput::Left,
                    KeyCode::Right => MinesweeperInput::Right,
                    KeyCode::Enter => MinesweeperInput::Reveal,
                    KeyCode::Char('f') | KeyCode::Char('F') => MinesweeperInput::ToggleFlag,
                    KeyCode::Esc => MinesweeperInput::Forfeit,
                    _ => MinesweeperInput::Other,
                };
                let mut rng = rand::rng();
                process_minesweeper_input(minesweeper_game, input, &mut rng);
            }
            ActiveMinigame::Gomoku(gomoku_game) => {
                if gomoku_game.game_result.is_some() {
                    state.last_minigame_win = apply_gomoku_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => GomokuInput::Up,
                    KeyCode::Down => GomokuInput::Down,
                    KeyCode::Left => GomokuInput::Left,
                    KeyCode::Right => GomokuInput::Right,
                    KeyCode::Enter => GomokuInput::PlaceStone,
                    KeyCode::Esc => GomokuInput::Forfeit,
                    _ => GomokuInput::Other,
                };
                process_gomoku_input(gomoku_game, input);
            }
            ActiveMinigame::Chess(chess_game) => {
                if chess_game.game_result.is_some() {
                    state.last_minigame_win = apply_chess_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => ChessInput::Up,
                    KeyCode::Down => ChessInput::Down,
                    KeyCode::Left => ChessInput::Left,
                    KeyCode::Right => ChessInput::Right,
                    KeyCode::Enter => ChessInput::Select,
                    KeyCode::Esc => ChessInput::Forfeit,
                    _ => ChessInput::Other,
                };
                process_chess_input(chess_game, input);
            }
            ActiveMinigame::Morris(morris_game) => {
                if morris_game.game_result.is_some() {
                    state.last_minigame_win = apply_morris_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => MorrisInput::Up,
                    KeyCode::Down => MorrisInput::Down,
                    KeyCode::Left => MorrisInput::Left,
                    KeyCode::Right => MorrisInput::Right,
                    KeyCode::Enter => MorrisInput::Select,
                    KeyCode::Esc => MorrisInput::Forfeit,
                    _ => MorrisInput::Other,
                };
                process_morris_input(morris_game, input);
            }
            ActiveMinigame::Go(go_game) => {
                if go_game.game_result.is_some() {
                    state.last_minigame_win = apply_go_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => GoInput::Up,
                    KeyCode::Down => GoInput::Down,
                    KeyCode::Left => GoInput::Left,
                    KeyCode::Right => GoInput::Right,
                    KeyCode::Enter => GoInput::PlaceStone,
                    KeyCode::Char('p') | KeyCode::Char('P') => GoInput::Pass,
                    KeyCode::Esc => GoInput::Forfeit,
                    _ => GoInput::Other,
                };
                process_go_input(go_game, input);
            }
            ActiveMinigame::FlappyBird(flappy_game) => {
                if flappy_game.game_result.is_some() {
                    state.last_minigame_win = apply_flappy_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Char(' ') | KeyCode::Up => FlappyBirdInput::Flap,
                    KeyCode::Esc => FlappyBirdInput::Forfeit,
                    _ => FlappyBirdInput::Other,
                };
                process_flappy_input(flappy_game, input);
            }
            ActiveMinigame::Jezzball(jezzball_game) => {
                if jezzball_game.game_result.is_some() {
                    state.last_minigame_win = apply_jezzball_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => JezzballInput::Up,
                    KeyCode::Down => JezzballInput::Down,
                    KeyCode::Left => JezzballInput::Left,
                    KeyCode::Right => JezzballInput::Right,
                    KeyCode::Enter | KeyCode::Char(' ') => JezzballInput::Select,
                    KeyCode::Char('x') | KeyCode::Char('X') => JezzballInput::ToggleOrientation,
                    KeyCode::Esc => JezzballInput::Forfeit,
                    _ => JezzballInput::Other,
                };
                process_jezzball_input(jezzball_game, input);
            }
            ActiveMinigame::Snake(snake_game) => {
                if snake_game.game_result.is_some() {
                    state.last_minigame_win = apply_snake_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => SnakeInput::Up,
                    KeyCode::Down => SnakeInput::Down,
                    KeyCode::Left => SnakeInput::Left,
                    KeyCode::Right => SnakeInput::Right,
                    KeyCode::Char(' ') => SnakeInput::Select,
                    KeyCode::Esc => SnakeInput::Forfeit,
                    _ => SnakeInput::Other,
                };
                process_snake_input(snake_game, input);
            }
            ActiveMinigame::RunicShift(runic_shift_game) => {
                if runic_shift_game.game_result.is_some() {
                    state.last_minigame_win = apply_runic_shift_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => RunicShiftInput::Up,
                    KeyCode::Down => RunicShiftInput::Down,
                    KeyCode::Left => RunicShiftInput::Left,
                    KeyCode::Right => RunicShiftInput::Right,
                    KeyCode::Char(' ') => RunicShiftInput::Swap,
                    KeyCode::Char('r') | KeyCode::Char('R') => RunicShiftInput::ManualRise,
                    KeyCode::Esc => RunicShiftInput::Forfeit,
                    _ => RunicShiftInput::Other,
                };
                process_runic_shift_input(runic_shift_game, input);
            }
            ActiveMinigame::Sudoku(sudoku_game) => {
                if sudoku_game.game_result.is_some() {
                    state.last_minigame_win = apply_sudoku_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => SudokuInput::Up,
                    KeyCode::Down => SudokuInput::Down,
                    KeyCode::Left => SudokuInput::Left,
                    KeyCode::Right => SudokuInput::Right,
                    KeyCode::Char(c @ '1'..='9') => SudokuInput::Place(c as u8 - b'0'),
                    KeyCode::Backspace | KeyCode::Delete => SudokuInput::Clear,
                    KeyCode::Esc => SudokuInput::Forfeit,
                    _ => SudokuInput::Other,
                };
                process_sudoku_input(sudoku_game, input);
            }
            ActiveMinigame::ShardFusion(shard_fusion_game) => {
                if shard_fusion_game.game_result.is_some() {
                    state.last_minigame_win = apply_shard_fusion_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Left => ShardFusionInput::Left,
                    KeyCode::Right => ShardFusionInput::Right,
                    KeyCode::Up => ShardFusionInput::Up,
                    KeyCode::Down => ShardFusionInput::Down,
                    KeyCode::Esc => ShardFusionInput::Forfeit,
                    _ => ShardFusionInput::Other,
                };
                let mut rng = rand::rng();
                process_shard_fusion_input(shard_fusion_game, input, &mut rng);
            }
            ActiveMinigame::RunicLights(game) => {
                if game.game_result.is_some() {
                    state.last_minigame_win = apply_runic_lights_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => RunicLightsInput::Up,
                    KeyCode::Down => RunicLightsInput::Down,
                    KeyCode::Left => RunicLightsInput::Left,
                    KeyCode::Right => RunicLightsInput::Right,
                    KeyCode::Char(' ') => RunicLightsInput::Toggle,
                    KeyCode::Esc => RunicLightsInput::Forfeit,
                    _ => RunicLightsInput::Other,
                };
                process_runic_lights_input(game, input);
            }
            ActiveMinigame::VaultWarden(game) => {
                if game.game_result.is_some() {
                    state.last_minigame_win = apply_vault_warden_result(state, max_fishing_rank);
                    return result_for_challenge(&state.last_minigame_win);
                }
                let input = match key.code {
                    KeyCode::Up => VaultWardenInput::Up,
                    KeyCode::Down => VaultWardenInput::Down,
                    KeyCode::Left => VaultWardenInput::Left,
                    KeyCode::Right => VaultWardenInput::Right,
                    KeyCode::Char('r') | KeyCode::Char('R') => VaultWardenInput::Restart,
                    KeyCode::Esc => VaultWardenInput::Forfeit,
                    _ => VaultWardenInput::Other,
                };
                process_vault_warden_input(game, input);
            }
        }
    }
    InputResult::Continue
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::challenges::*;
    use crate::fixtures;
    use crate::history::SaveEvent;
    use crate::input::harness::InputHarness;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;
    use std::time::Instant;

    /// Every minigame at Journeyman, each installed in its own harness.
    fn all_games() -> Vec<(&'static str, InputHarness)> {
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        fixtures::all_challenges(&mut rng)
            .into_iter()
            .map(|(name, game)| {
                let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
                h.state.active_minigame = Some(game);
                (name, h)
            })
            .collect()
    }

    fn harness(name: &str) -> InputHarness {
        let found = all_games().into_iter().find(|(n, _)| *n == name);
        found.unwrap().1
    }

    /// The named game as its concrete type.
    macro_rules! game {
        ($h:expr, $variant:ident) => {
            match $h.state.active_minigame.as_mut() {
                Some(ActiveMinigame::$variant(g)) => g,
                other => panic!("expected {}, got {other:?}", stringify!($variant)),
            }
        };
    }

    fn finish(h: &mut InputHarness, won: bool) {
        macro_rules! set {
            ($g:expr, $result:ident) => {
                $g.game_result = Some(if won { $result::Win } else { $result::Loss })
            };
        }
        match h.state.active_minigame.as_mut().unwrap() {
            ActiveMinigame::Chess(g) => set!(g, ChessResult),
            ActiveMinigame::FlappyBird(g) => set!(g, FlappyBirdResult),
            ActiveMinigame::Morris(g) => set!(g, MorrisResult),
            ActiveMinigame::Gomoku(g) => set!(g, GomokuResult),
            ActiveMinigame::Minesweeper(g) => set!(g, MinesweeperResult),
            ActiveMinigame::Rune(g) => set!(g, RuneResult),
            ActiveMinigame::RunicLights(g) => set!(g, RunicLightsResult),
            ActiveMinigame::RunicShift(g) => set!(g, RunicShiftResult),
            ActiveMinigame::ShardFusion(g) => set!(g, ShardFusionResult),
            ActiveMinigame::Go(g) => set!(g, GoResult),
            ActiveMinigame::Jezzball(g) => set!(g, JezzballResult),
            ActiveMinigame::Snake(g) => set!(g, SnakeResult),
            ActiveMinigame::Sudoku(g) => set!(g, SudokuResult),
            ActiveMinigame::VaultWarden(g) => set!(g, VaultWardenResult),
        }
    }

    fn expire_cooldown(h: &mut InputHarness) {
        h.state.game_over_shown_at = Instant::now().checked_sub(GAME_OVER_COOLDOWN);
        assert!(h.state.game_over_shown_at.is_some());
    }

    fn event_name(game: &str) -> &'static str {
        match game {
            "chess" => "Chess",
            "flappy" => "FlappyBird",
            "morris" => "Morris",
            "gomoku" => "Gomoku",
            "minesweeper" => "Minesweeper",
            "rune" => "Rune",
            "runic_lights" => "RunicLights",
            "runic_shift" => "RunicShift",
            "shard_fusion" => "ShardFusion",
            "go" => "Go",
            "jezzball" => "Jezzball",
            "snake" => "Snake",
            // The Sudoku challenge kept its original achievement name.
            "sudoku" => "SigilMatrix",
            "vault_warden" => "VaultWarden",
            other => panic!("add {other} to event_name"),
        }
    }

    // ── Game over ───────────────────────────────────────────────────

    #[test]
    fn every_win_is_paid_out_and_signals_a_named_save() {
        let games = all_games();
        assert_eq!(games.len(), 14);
        for (name, mut h) in games {
            finish(&mut h, true);
            expire_cooldown(&mut h);
            assert_eq!(
                h.replay("Enter"),
                InputResult::NeedsSaveWithEvent(SaveEvent::ChallengeWon(
                    event_name(name).into(),
                    "Journeyman".into()
                )),
                "{name}"
            );
            assert!(h.state.active_minigame.is_none(), "{name}");
            assert!(h.state.last_minigame_win.is_some(), "{name}");
            assert!(h.state.game_over_shown_at.is_none(), "{name}");
        }
    }

    #[test]
    fn every_loss_is_dismissed_without_a_win_or_a_save() {
        for (name, mut h) in all_games() {
            finish(&mut h, false);
            expire_cooldown(&mut h);
            assert_eq!(h.replay("Enter"), InputResult::Continue, "{name}");
            assert!(h.state.active_minigame.is_none(), "{name}");
            assert!(h.state.last_minigame_win.is_none(), "{name}");
        }
    }

    #[test]
    fn the_last_hint_on_a_result_screen_follows_the_ui_clock() {
        use crate::ui::clock;
        for (name, mut h) in all_games() {
            finish(&mut h, true);
            let _start = clock::freeze_at_millis(1_000_000);
            h.replay("Enter");
            for (later, shown) in [(1_999, false), (2_000, true)] {
                let _now = clock::freeze_at_millis(1_000_000 + later);
                let frame = h.render(160, 45);
                assert_eq!(
                    frame.contains("[Press any key]"),
                    shown,
                    "{name}, {later} ms"
                );
            }
        }
    }

    #[test]
    fn game_over_swallows_keys_until_the_cooldown_expires() {
        let mut h = harness("rune");
        finish(&mut h, true);

        // The first key only starts the cooldown.
        assert_eq!(h.replay("Enter"), InputResult::Continue);
        assert!(h.state.game_over_shown_at.is_some());
        assert!(h.state.active_minigame.is_some());

        // A start time in the future reads as zero elapsed, which keeps this
        // independent of how long the test takes to run.
        let shown = Instant::now() + GAME_OVER_COOLDOWN * 100;
        h.state.game_over_shown_at = Some(shown);
        assert_eq!(h.replay("Enter Esc"), InputResult::Continue);
        assert_eq!(h.state.game_over_shown_at, Some(shown));
        assert!(h.state.active_minigame.is_some());
        assert!(h.state.last_minigame_win.is_none());
    }

    #[test]
    fn a_win_raises_the_fishing_rank_only_to_the_heros_maximum() {
        use crate::haven::HavenRoomId;

        // Rune Deciphering at Master pays 2 Fishing Ranks.
        for (dock_tier, rank, expected) in [
            (0, 10, 12),
            (3, 29, 30),
            (3, 30, 30),
            // Ranks from before the limit held are kept.
            (3, 35, 35),
            (4, 30, 32),
            (4, 35, 37),
            (4, 39, 40),
        ] {
            let mut h = harness("rune");
            h.haven.rooms.insert(HavenRoomId::FishingDock, dock_tier);
            h.state.fishing.rank = rank;
            game!(h, Rune).difficulty = RuneDifficulty::Master;
            finish(&mut h, true);
            expire_cooldown(&mut h);
            h.replay("Enter");
            assert_eq!(
                h.state.fishing.rank, expected,
                "dock {dock_tier}, rank {rank}"
            );
        }
    }

    #[test]
    fn a_minesweeper_win_names_what_it_pays() {
        for (difficulty, discovered, reward) in [
            (MinesweeperDifficulty::Novice, true, "+500 Stormglass"),
            (MinesweeperDifficulty::Novice, false, "Win: +50% level XP"),
            (MinesweeperDifficulty::Master, true, "+6,000 Stormglass"),
            (
                MinesweeperDifficulty::Master,
                true,
                "Win: +1 Prestige Rank,",
            ),
        ] {
            let mut h = harness("minesweeper");
            h.state.stormglass_discovered = discovered;
            game!(h, Minesweeper).difficulty = difficulty;
            finish(&mut h, true);
            let screen = h.render(160, 45);
            assert!(screen.contains(reward), "{difficulty:?}: {reward}");
            assert!(!screen.contains("Prestige Ranks"), "{difficulty:?}");
        }
    }

    #[test]
    fn a_chess_draw_names_no_reward() {
        let mut h = harness("chess");
        game!(h, Chess).game_result = Some(ChessResult::Draw);
        let screen = h.render(160, 45);
        assert!(screen.contains("DRAW"));
        assert!(!screen.contains("5000 XP"));
    }

    // ── Forfeit ─────────────────────────────────────────────────────

    fn forfeit_pending(h: &InputHarness) -> bool {
        match h.state.active_minigame.as_ref().unwrap() {
            ActiveMinigame::Chess(g) => g.forfeit_pending,
            ActiveMinigame::FlappyBird(g) => g.forfeit_pending,
            ActiveMinigame::Morris(g) => g.forfeit_pending,
            ActiveMinigame::Gomoku(g) => g.forfeit_pending,
            ActiveMinigame::Minesweeper(g) => g.forfeit_pending,
            ActiveMinigame::Rune(g) => g.forfeit_pending,
            ActiveMinigame::RunicLights(g) => g.forfeit_pending,
            ActiveMinigame::RunicShift(g) => g.forfeit_pending,
            ActiveMinigame::ShardFusion(g) => g.forfeit_pending,
            ActiveMinigame::Go(g) => g.forfeit_pending,
            ActiveMinigame::Jezzball(g) => g.forfeit_pending,
            ActiveMinigame::Snake(g) => g.forfeit_pending,
            ActiveMinigame::Sudoku(g) => g.forfeit_pending,
            ActiveMinigame::VaultWarden(g) => g.forfeit_pending,
        }
    }

    fn over(h: &InputHarness) -> bool {
        let game = h.state.active_minigame.as_ref();
        game.unwrap().has_game_result()
    }

    #[test]
    fn esc_arms_an_unmapped_key_cancels_and_a_second_esc_forfeits() {
        for (name, mut h) in all_games() {
            h.replay("Esc");
            assert!(forfeit_pending(&h), "{name}: Esc did not arm");
            assert!(h.render(160, 45).contains("Forfeit game?"), "{name}");
            h.replay("z");
            assert!(!forfeit_pending(&h), "{name}: z did not cancel");

            h.replay("Esc");
            assert!(!over(&h), "{name}: one Esc forfeited");
            assert_eq!(h.replay("Esc"), InputResult::Continue);
            assert!(over(&h), "{name}: second Esc did not forfeit");
        }
    }

    #[test]
    fn the_key_that_cancels_a_forfeit_does_nothing_else() {
        for key in ["Up", "Down", "Left", "Right", "Enter", "Space", "f", "z"] {
            for (name, mut h) in all_games() {
                let before = format!("{:?}", h.state.active_minigame);
                h.replay("Esc");
                assert!(forfeit_pending(&h), "{name}: Esc did not arm");
                h.replay(key);
                let after = format!("{:?}", h.state.active_minigame);
                assert_eq!(after, before, "{name}: {key}");
            }
        }
    }

    #[test]
    fn esc_puts_down_a_chess_piece_before_it_asks_about_giving_up() {
        let mut h = harness("chess");
        h.replay("Esc Enter");
        assert!(!forfeit_pending(&h));
        assert_eq!(game!(h, Chess).selected_square, None);
        h.replay("Enter Esc Esc");
        assert!(forfeit_pending(&h));
        assert!(!over(&h));
    }

    // ── Key maps ────────────────────────────────────────────────────
    //
    // Each asserts the effect of every mapped key, so a swapped or dropped
    // mapping fails. Cursors that start at an edge step inwards first.

    #[test]
    fn rune_keys() {
        let mut h = harness("rune");
        h.replay("Right Right Left Up Up");
        assert_eq!(game!(h, Rune).cursor_slot, 1);
        assert_eq!(game!(h, Rune).current_guess[1], Some(1));
        h.replay("Down");
        assert_eq!(game!(h, Rune).current_guess[1], Some(0));
        for key in ["f", "F"] {
            h.replay("Up");
            h.replay(key);
            assert!(game!(h, Rune).current_guess.iter().all(Option::is_none));
        }

        let secret = game!(h, Rune).secret_code.clone();
        game!(h, Rune).current_guess = secret.into_iter().map(Some).collect();
        h.replay("Enter");
        assert_eq!(game!(h, Rune).game_result, Some(RuneResult::Win));
    }

    #[test]
    fn minesweeper_keys() {
        let mut h = harness("minesweeper");
        let (row, col) = game!(h, Minesweeper).cursor;
        for (key, expected) in [
            ("Up", (row - 1, col)),
            ("Left", (row - 1, col - 1)),
            ("Down", (row, col - 1)),
            ("Right", (row, col)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, Minesweeper).cursor, expected, "{key}");
        }
        h.replay("f");
        assert!(game!(h, Minesweeper).grid[row][col].flagged);
        h.replay("F");
        assert!(!game!(h, Minesweeper).grid[row][col].flagged);
        h.replay("Enter");
        assert!(game!(h, Minesweeper).grid[row][col].revealed);
    }

    #[test]
    fn gomoku_keys() {
        let mut h = harness("gomoku");
        let (row, col) = game!(h, Gomoku).cursor;
        for (key, expected) in [
            ("Up", (row - 1, col)),
            ("Left", (row - 1, col - 1)),
            ("Down", (row, col - 1)),
            ("Right", (row, col)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, Gomoku).cursor, expected, "{key}");
        }
        h.replay("Enter");
        assert_eq!(
            game!(h, Gomoku).board[row][col],
            Some(crate::challenges::GomokuPlayer::Human)
        );
    }

    #[test]
    fn chess_keys() {
        let mut h = harness("chess");
        assert_eq!(game!(h, Chess).cursor, (4, 1));
        for (key, expected) in [
            ("Up", (4, 2)),
            ("Left", (3, 2)),
            ("Down", (3, 1)),
            ("Right", (4, 1)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, Chess).cursor, expected, "{key}");
        }
        h.replay("Enter");
        assert_eq!(game!(h, Chess).selected_square, Some((4, 1)));
        // With a piece selected, Esc drops the selection instead of arming.
        h.replay("Esc");
        assert_eq!(game!(h, Chess).selected_square, None);
        assert!(!forfeit_pending(&h));
    }

    #[test]
    fn morris_keys() {
        let mut h = harness("morris");
        // Outer ring: 0 top-left, 1 top-middle, 9 middle-left.
        game!(h, Morris).cursor = 0;
        for (key, expected) in [("Right", 1), ("Left", 0), ("Down", 9), ("Up", 0)] {
            h.replay(key);
            assert_eq!(game!(h, Morris).cursor, expected, "{key}");
        }
        h.replay("Enter");
        assert_eq!(game!(h, Morris).board[0], Some(MorrisPlayer::Human));
    }

    #[test]
    fn go_keys() {
        let mut h = harness("go");
        assert_eq!(game!(h, Go).cursor, (4, 4));
        for (key, expected) in [
            ("Up", (3, 4)),
            ("Left", (3, 3)),
            ("Down", (4, 3)),
            ("Right", (4, 4)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, Go).cursor, expected, "{key}");
        }
        h.replay("Enter");
        assert_eq!(game!(h, Go).board[4][4], Some(Stone::Black));
        for key in ["p", "P"] {
            let mut h = harness("go");
            h.replay(key);
            assert_eq!(game!(h, Go).last_move, Some(GoMove::Pass));
        }
    }

    #[test]
    fn flappy_keys() {
        for key in ["Space", "Up"] {
            let mut h = harness("flappy");
            h.replay("Enter");
            assert!(game!(h, FlappyBird).waiting_to_start);
            h.replay(key);
            assert!(!game!(h, FlappyBird).waiting_to_start);
            game!(h, FlappyBird).flap_queued = false;
            h.replay(key);
            assert!(game!(h, FlappyBird).flap_queued, "{key}");
        }
    }

    #[test]
    fn jezzball_keys() {
        for key in ["Space", "Enter"] {
            let mut h = harness("jezzball");
            h.replay(key);
            assert!(!game!(h, Jezzball).waiting_to_start, "{key}");
        }
        let mut h = harness("jezzball");
        h.replay("Space");
        let start = game!(h, Jezzball).cursor;
        for (key, dx, dy) in [
            ("Up", 0, -1),
            ("Left", -1, -1),
            ("Down", -1, 0),
            ("Right", 0, 0),
        ] {
            h.replay(key);
            let c = game!(h, Jezzball).cursor;
            assert_eq!((c.x - start.x, c.y - start.y), (dx, dy), "{key}");
        }
        let orientation = game!(h, Jezzball).orientation;
        h.replay("x");
        assert_eq!(game!(h, Jezzball).orientation, orientation.toggle());
        h.replay("X");
        assert_eq!(game!(h, Jezzball).orientation, orientation);
    }

    #[test]
    fn snake_keys() {
        use crate::challenges::snake::types::Direction;
        for (facing, key, expected) in [
            (Direction::Right, "Up", Direction::Up),
            (Direction::Right, "Down", Direction::Down),
            (Direction::Up, "Left", Direction::Left),
            (Direction::Up, "Right", Direction::Right),
        ] {
            let mut h = harness("snake");
            h.replay("Space");
            assert!(!game!(h, Snake).waiting_to_start);
            game!(h, Snake).direction = facing;
            game!(h, Snake).next_direction = facing;
            h.replay(key);
            assert_eq!(game!(h, Snake).next_direction, expected, "{key}");
        }
    }

    #[test]
    fn runic_shift_keys() {
        let mut h = harness("runic_shift");
        h.replay("Space");
        assert!(!game!(h, RunicShift).waiting_to_start);
        let (row, col) = (
            game!(h, RunicShift).cursor_row,
            game!(h, RunicShift).cursor_col,
        );
        for (key, expected) in [
            ("Up", (row - 1, col)),
            ("Left", (row - 1, col - 1)),
            ("Down", (row, col - 1)),
            ("Right", (row, col)),
        ] {
            h.replay(key);
            let g = game!(h, RunicShift);
            assert_eq!((g.cursor_row, g.cursor_col), expected, "{key}");
        }
        for key in ["r", "R"] {
            let mut h = harness("runic_shift");
            h.replay("Space");
            game!(h, RunicShift).rise_accumulated_ms = 100;
            h.replay(key);
            assert_eq!(game!(h, RunicShift).rise_accumulated_ms, 0, "{key}");
        }
    }

    #[test]
    fn sudoku_keys() {
        let mut h = harness("sudoku");
        let g = game!(h, Sudoku);
        g.cursor_row = 4;
        g.cursor_col = 4;
        g.given = [[false; 9]; 9];
        for (key, expected) in [
            ("Up", (3, 4)),
            ("Left", (3, 3)),
            ("Down", (4, 3)),
            ("Right", (4, 4)),
        ] {
            h.replay(key);
            let g = game!(h, Sudoku);
            assert_eq!((g.cursor_row, g.cursor_col), expected, "{key}");
        }
        for (digit, clear) in [("1", "Backspace"), ("9", "Delete")] {
            h.replay(digit);
            assert_eq!(game!(h, Sudoku).board[4][4], digit.parse::<u8>().unwrap());
            h.replay("0");
            assert_ne!(game!(h, Sudoku).board[4][4], 0, "0 is not a digit key");
            h.replay(clear);
            assert_eq!(game!(h, Sudoku).board[4][4], 0, "{clear}");
        }
    }

    #[test]
    fn shard_fusion_keys() {
        for (key, row, col) in [
            ("Left", 1, 0),
            ("Right", 1, 3),
            ("Up", 0, 1),
            ("Down", 3, 1),
        ] {
            let mut h = harness("shard_fusion");
            let g = game!(h, ShardFusion);
            g.board = [[0; 4]; 4];
            g.board[1][1] = 2;
            h.replay(key);
            assert_eq!(game!(h, ShardFusion).board[row][col], 2, "{key}");
        }
    }

    #[test]
    fn runic_lights_keys() {
        let mut h = harness("runic_lights");
        game!(h, RunicLights).cursor = (1, 1);
        for (key, expected) in [
            ("Up", (0, 1)),
            ("Left", (0, 0)),
            ("Down", (1, 0)),
            ("Right", (1, 1)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, RunicLights).cursor, expected, "{key}");
        }
        let lit = game!(h, RunicLights).board[1][1];
        h.replay("Space");
        assert_eq!(game!(h, RunicLights).board[1][1], !lit);
        assert_eq!(game!(h, RunicLights).moves, 1);
    }

    #[test]
    fn vault_warden_keys() {
        use crate::challenges::vault_warden::types::Cell;
        let mut h = harness("vault_warden");
        // An empty 5x5 room so no wall or crate can block a step.
        let g = game!(h, VaultWarden);
        g.grid = vec![vec![Cell::Floor; 5]; 5];
        (g.width, g.height) = (5, 5);
        g.crate_positions = vec![(0, 0)];
        g.initial_crate_positions = vec![(0, 0)];
        g.goal_positions = vec![(4, 4)];
        g.player_pos = (2, 2);
        g.initial_player_pos = (2, 2);
        let attempts = g.attempts_remaining;
        for (key, expected) in [
            ("Up", (1, 2)),
            ("Left", (1, 1)),
            ("Down", (2, 1)),
            ("Right", (2, 2)),
        ] {
            h.replay(key);
            assert_eq!(game!(h, VaultWarden).player_pos, expected, "{key}");
        }
        for (used, key) in [(1, "r"), (2, "R")] {
            h.replay("Up");
            h.replay(key);
            let g = game!(h, VaultWarden);
            assert_eq!((g.player_pos, g.moves), ((2, 2), 0), "{key}");
            assert_eq!(g.attempts_remaining, attempts - used, "{key}");
        }
    }
}
