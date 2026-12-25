//! Chess game logic: AI moves, and game resolution.

use super::rules::{best_move, legal_moves};
use super::{ChessDifficulty, ChessGame, ChessResult};
use crate::challenges::ActiveMinigame;
use crate::core::game_state::GameState;
use chess_engine::Evaluate;
use rand::{Rng, RngExt};

/// Input actions for the Chess game (UI-agnostic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChessInput {
    Up,
    Down,
    Left,
    Right,
    Select,  // Enter - select piece or move
    Forfeit, // Esc - clear selection or forfeit
    Other,
}

/// Process a key input during active Chess game.
/// Returns true if the input was handled.
/// Does nothing if AI is thinking.
pub fn process_input(game: &mut ChessGame, input: ChessInput) -> bool {
    // Don't process input while AI is thinking
    if game.ai_thinking {
        return false;
    }

    // Any key but Esc only cancels a pending forfeit
    if game.forfeit_pending && input != ChessInput::Forfeit {
        crate::challenges::cancel_forfeit_if_pending(&mut game.forfeit_pending);
        return true;
    }

    match input {
        ChessInput::Up => game.move_cursor(0, 1),
        ChessInput::Down => game.move_cursor(0, -1),
        ChessInput::Left => game.move_cursor(-1, 0),
        ChessInput::Right => game.move_cursor(1, 0),
        ChessInput::Select => {
            process_select(game);
        }
        ChessInput::Forfeit => {
            process_cancel(game);
        }
        ChessInput::Other => {}
    }
    true
}

/// Process Enter key: select piece or move to destination.
fn process_select(game: &mut ChessGame) {
    if game.selected_square.is_some() {
        // A piece is selected - try to move or reselect
        if game.legal_move_destinations.contains(&game.cursor) {
            game.try_move_to_cursor();
        } else if game.cursor_on_player_piece() {
            // Cursor on another player piece - select it instead
            game.select_piece_at_cursor();
        } else {
            // Invalid destination - clear selection
            game.clear_selection();
        }
    } else {
        // No piece selected - try to select piece at cursor
        game.select_piece_at_cursor();
    }
}

/// Process Esc key: clear selection or initiate/confirm forfeit.
fn process_cancel(game: &mut ChessGame) {
    if game.selected_square.is_some() && !game.forfeit_pending {
        game.clear_selection();
    } else {
        crate::challenges::handle_forfeit(
            &mut game.game_result,
            &mut game.forfeit_pending,
            ChessResult::Loss,
        );
    }
}

/// Start a chess game with the selected difficulty (used in integration tests)
#[allow(dead_code)]
pub fn start_chess_game(state: &mut GameState, difficulty: ChessDifficulty) {
    state.active_minigame = Some(ActiveMinigame::Chess(Box::new(ChessGame::new(difficulty))));
    state.challenge_menu.close();
}

/// Calculate variable AI thinking time in ticks (1.5-6s range at 100ms/tick)
pub fn calculate_think_ticks<R: Rng>(board: &chess_engine::Board, rng: &mut R) -> u32 {
    let base_ticks = rng.random_range(15..40); // 1.5-4s base
    let complexity_bonus = (legal_moves(board).len() / 5) as u32;
    base_ticks + complexity_bonus
}

/// Get AI move with difficulty-based weakening, returns the chosen Move
pub fn get_ai_move<R: Rng>(
    board: &chess_engine::Board,
    difficulty: ChessDifficulty,
    rng: &mut R,
) -> chess_engine::Move {
    let legal_moves = legal_moves(board);
    if legal_moves.is_empty() {
        return chess_engine::Move::Resign;
    }

    // Random move for Novice difficulty
    if rng.random::<f64>() < difficulty.random_move_chance() {
        let idx = rng.random_range(0..legal_moves.len());
        return legal_moves[idx];
    }

    best_move(board, difficulty.search_depth())
}

/// Process AI thinking tick.
pub fn process_ai_thinking<R: Rng>(game: &mut ChessGame, rng: &mut R) {
    if !game.ai_thinking {
        return;
    }

    game.ai_think_ticks += 1;

    // Compute AI move on first tick
    if game.ai_pending_board.is_none() {
        let ai_move = get_ai_move(&game.board, game.difficulty, rng);
        game.ai_pending_board = Some(game.board.apply_eval_move(ai_move));
        game.ai_pending_move = Some(ai_move);
        game.ai_think_target = calculate_think_ticks(&game.board, rng);
    }

    // Apply move after delay
    if game.ai_think_ticks >= game.ai_think_target {
        // Record the AI's move before applying
        if let Some(ref ai_move) = game.ai_pending_move {
            let (from, to) = extract_move_squares(ai_move, game.player_is_white);
            let is_capture = game
                .board
                .get_piece(chess_engine::Position::new(to.1 as i32, to.0 as i32))
                .is_some();
            let notation = ChessGame::move_to_algebraic(&game.board, ai_move, is_capture);
            game.record_move(from, to, notation);
        }

        if let Some(new_board) = game.ai_pending_board.take() {
            game.board = new_board;
        }
        game.ai_pending_move = None;
        game.ai_thinking = false;
        game.ai_think_ticks = 0;
        check_game_over(game);
    }
}

/// Extract from/to squares from a Move
fn extract_move_squares(m: &chess_engine::Move, player_is_white: bool) -> ((u8, u8), (u8, u8)) {
    match m {
        chess_engine::Move::Piece(from, to) => (
            (from.get_col() as u8, from.get_row() as u8),
            (to.get_col() as u8, to.get_row() as u8),
        ),
        chess_engine::Move::KingSideCastle => {
            // AI is opposite color of player
            if player_is_white {
                // AI is black, king moves e8 to g8
                ((4, 7), (6, 7))
            } else {
                // AI is white, king moves e1 to g1
                ((4, 0), (6, 0))
            }
        }
        chess_engine::Move::QueenSideCastle => {
            if player_is_white {
                // AI is black, king moves e8 to c8
                ((4, 7), (2, 7))
            } else {
                // AI is white, king moves e1 to c1
                ((4, 0), (2, 0))
            }
        }
        chess_engine::Move::Resign => ((0, 0), (0, 0)),
    }
}

/// Check if the game is over: checkmate, stalemate, or too few pieces to win
pub fn check_game_over(game: &mut ChessGame) {
    if game.game_result.is_some() {
        return;
    }

    let to_move = game.board.get_turn_color();
    let cannot_move = legal_moves(&game.board).is_empty();

    if cannot_move && game.board.is_in_check(to_move) {
        game.game_result = Some(if to_move == game.player_color() {
            ChessResult::Loss
        } else {
            ChessResult::Win
        });
    } else if cannot_move
        || (game.board.has_insufficient_material(to_move)
            && game.board.has_insufficient_material(!to_move))
    {
        game.game_result = Some(ChessResult::Draw);
    }
}

impl_apply_game_result! {
    variant: Chess;
    result_body: |result, state, reward| {
        state.chess_stats.games_played += 1;
        match result {
            ChessResult::Win => {
                state.chess_stats.games_won += 1;
                state.chess_stats.prestige_earned += reward.prestige_ranks;
                (true, "")
            }
            ChessResult::Loss => {
                state.chess_stats.games_lost += 1;
                (
                    false,
                    "The mysterious figure nods respectfully and vanishes.",
                )
            }
            ChessResult::Draw => {
                state.chess_stats.games_drawn += 1;
                (false, "The figure smiles knowingly and fades away.")
            }
        }
    }
    game_type: crate::achievements::MinigameType::Chess;
    icon: "♟";
    win_message: "Checkmate! You defeated the mysterious figure.";
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::challenges::menu::{ChallengeType, PendingChallenge};
    use crate::core::constants::MAX_FISHING_RANK;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn make_chess_challenge() -> PendingChallenge {
        PendingChallenge {
            challenge_type: ChallengeType::Chess,
            title: "Chess Challenge".to_string(),
            icon: "♟",
            description: "Test".to_string(),
        }
    }

    #[test]
    fn test_start_chess_game() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.challenge_menu.open();
        start_chess_game(&mut state, ChessDifficulty::Journeyman);
        assert!(matches!(
            state.active_minigame,
            Some(ActiveMinigame::Chess(_))
        ));
        assert!(!state.challenge_menu.is_open);
    }

    #[test]
    fn test_apply_win_result() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.prestige_rank = 5;
        let mut game = ChessGame::new(ChessDifficulty::Master);
        game.game_result = Some(ChessResult::Win);
        state.active_minigame = Some(ActiveMinigame::Chess(Box::new(game)));

        let processed = apply_game_result(&mut state, MAX_FISHING_RANK);
        assert!(processed.is_some()); // Win returns Some(MinigameWinInfo)
        assert_eq!(state.prestige_rank, 10); // 5 + 5 (Master reward)
        assert_eq!(state.chess_stats.games_won, 1);
        assert!(state.active_minigame.is_none());
    }

    #[test]
    fn test_apply_loss_result() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.prestige_rank = 5;
        let mut game = ChessGame::new(ChessDifficulty::Novice);
        game.game_result = Some(ChessResult::Loss);
        state.active_minigame = Some(ActiveMinigame::Chess(Box::new(game)));

        let processed = apply_game_result(&mut state, MAX_FISHING_RANK);
        assert!(processed.is_none()); // Loss returns None
        assert_eq!(state.prestige_rank, 5); // Unchanged
        assert_eq!(state.chess_stats.games_lost, 1);
    }

    // ============ AI Move Tests ============

    #[test]
    fn test_ai_makes_legal_move() {
        let board = chess_engine::Board::default();
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        let ai_move = get_ai_move(&board, ChessDifficulty::Novice, &mut rng);

        // Move should be in the legal moves list
        let legal_moves = board.get_legal_moves();
        assert!(
            legal_moves.contains(&ai_move),
            "AI should only make legal moves"
        );
    }

    #[test]
    fn test_ai_move_different_difficulties() {
        let board = chess_engine::Board::default();
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        // All difficulties should return legal moves
        for difficulty in ChessDifficulty::ALL {
            let ai_move = get_ai_move(&board, difficulty, &mut rng);
            let legal_moves = board.get_legal_moves();
            assert!(
                legal_moves.contains(&ai_move),
                "AI at {:?} should make legal moves",
                difficulty
            );
        }
    }

    #[test]
    fn test_extract_move_squares_piece_move() {
        use chess_engine::Position;
        let m = chess_engine::Move::Piece(Position::new(1, 4), Position::new(3, 4)); // e2-e4
        let (from, to) = extract_move_squares(&m, true);
        assert_eq!(from, (4, 1)); // e2
        assert_eq!(to, (4, 3)); // e4
    }

    #[test]
    fn test_extract_move_squares_kingside_castle() {
        // AI is black (player is white)
        let (from, to) = extract_move_squares(&chess_engine::Move::KingSideCastle, true);
        assert_eq!(from, (4, 7)); // e8
        assert_eq!(to, (6, 7)); // g8
    }

    #[test]
    fn test_extract_move_squares_queenside_castle() {
        // AI is black (player is white)
        let (from, to) = extract_move_squares(&chess_engine::Move::QueenSideCastle, true);
        assert_eq!(from, (4, 7)); // e8
        assert_eq!(to, (2, 7)); // c8
    }

    // ============ Challenge Menu Integration Tests ============

    #[test]
    fn test_accepting_challenge_starts_game() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.challenge_menu.add_challenge(make_chess_challenge());
        state.challenge_menu.open();

        assert!(state.challenge_menu.has_challenge(&ChallengeType::Chess));
        assert!(state.active_minigame.is_none());

        // Start game (simulating accept)
        start_chess_game(&mut state, ChessDifficulty::Novice);

        assert!(matches!(
            state.active_minigame,
            Some(ActiveMinigame::Chess(_))
        ));
        assert!(!state.challenge_menu.is_open);
    }

    #[test]
    fn test_accepting_challenge_removes_from_menu() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.challenge_menu.add_challenge(make_chess_challenge());

        assert_eq!(state.challenge_menu.challenges.len(), 1);

        // Take the challenge (simulating accept flow)
        let taken = state.challenge_menu.take_selected();
        assert!(taken.is_some());
        assert_eq!(state.challenge_menu.challenges.len(), 0);
        assert!(!state.challenge_menu.has_challenge(&ChallengeType::Chess));
    }

    #[test]
    fn test_declining_challenge_removes_it() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.challenge_menu.add_challenge(make_chess_challenge());

        assert_eq!(state.challenge_menu.challenges.len(), 1);

        // Decline = take and discard without starting game
        let _declined = state.challenge_menu.take_selected();

        assert_eq!(state.challenge_menu.challenges.len(), 0);
        assert!(state.active_minigame.is_none()); // Game not started
    }

    #[test]
    fn test_multiple_challenges_in_menu() {
        let mut state = GameState::new("Test".to_string(), 0);

        // Add multiple challenges
        state.challenge_menu.add_challenge(make_chess_challenge());
        state.challenge_menu.add_challenge(PendingChallenge {
            challenge_type: ChallengeType::Chess,
            title: "Chess Challenge 2".to_string(),
            icon: "♟",
            description: "Another challenger appears!".to_string(),
        });

        assert_eq!(state.challenge_menu.challenges.len(), 2);

        // Take first challenge
        state.challenge_menu.take_selected();
        assert_eq!(state.challenge_menu.challenges.len(), 1);

        // Take second challenge
        state.challenge_menu.take_selected();
        assert_eq!(state.challenge_menu.challenges.len(), 0);
    }

    #[test]
    fn test_challenge_menu_navigation_with_multiple() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.challenge_menu.add_challenge(make_chess_challenge());
        state.challenge_menu.add_challenge(PendingChallenge {
            challenge_type: ChallengeType::Chess,
            title: "Second Challenge".to_string(),
            icon: "♟",
            description: "Another one".to_string(),
        });
        state.challenge_menu.open();

        assert_eq!(state.challenge_menu.selected_index, 0);

        state.challenge_menu.navigate_down(4);
        assert_eq!(state.challenge_menu.selected_index, 1);

        // Take selected (second challenge)
        let taken = state.challenge_menu.take_selected();
        assert_eq!(taken.unwrap().title, "Second Challenge");

        // Index should adjust
        assert_eq!(state.challenge_menu.selected_index, 0);
    }

    // ============ Forfeit Stats Tests ============

    #[test]
    fn test_forfeit_counts_as_loss_in_stats() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.prestige_rank = 5;

        let mut game = ChessGame::new(ChessDifficulty::Novice);
        game.game_result = Some(ChessResult::Loss);
        state.active_minigame = Some(ActiveMinigame::Chess(Box::new(game)));

        let processed = apply_game_result(&mut state, MAX_FISHING_RANK);
        assert!(processed.is_none()); // Forfeit counts as loss, returns None
        assert_eq!(state.chess_stats.games_lost, 1); // Counts as loss
        assert_eq!(state.chess_stats.games_won, 0);
        assert_eq!(state.prestige_rank, 5); // No penalty
    }

    #[test]
    fn test_draw_gives_no_prestige() {
        let mut state = GameState::new("Test".to_string(), 0);
        state.prestige_rank = 5;

        let mut game = ChessGame::new(ChessDifficulty::Master);
        game.game_result = Some(ChessResult::Draw);
        state.active_minigame = Some(ActiveMinigame::Chess(Box::new(game)));

        let processed = apply_game_result(&mut state, MAX_FISHING_RANK);
        assert!(processed.is_none()); // Draw returns None
        assert_eq!(state.chess_stats.games_drawn, 1);
        assert_eq!(state.prestige_rank, 5); // Unchanged
    }

    // ============ process_input Tests ============

    #[test]
    fn test_process_input_cursor_movement() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // Start at initial cursor position (e2 for white)
        let initial = game.cursor;

        process_input(&mut game, ChessInput::Up);
        assert_eq!(game.cursor, (initial.0, initial.1 + 1));

        process_input(&mut game, ChessInput::Down);
        assert_eq!(game.cursor, initial);

        process_input(&mut game, ChessInput::Right);
        assert_eq!(game.cursor, (initial.0 + 1, initial.1));

        process_input(&mut game, ChessInput::Left);
        assert_eq!(game.cursor, initial);
    }

    #[test]
    fn test_process_input_select_piece() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // Move to e2 (pawn position for white)
        game.cursor = (4, 1);

        // Select the pawn
        process_input(&mut game, ChessInput::Select);

        assert_eq!(game.selected_square, Some((4, 1)));
        assert!(!game.legal_move_destinations.is_empty());
    }

    #[test]
    fn test_process_input_clear_selection_with_cancel() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // Select a piece first
        game.cursor = (4, 1);
        process_input(&mut game, ChessInput::Select);
        assert!(game.selected_square.is_some());

        // Cancel should clear selection
        process_input(&mut game, ChessInput::Forfeit);

        assert!(game.selected_square.is_none());
        assert!(!game.forfeit_pending);
    }

    #[test]
    fn test_process_input_forfeit_single_esc() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // No piece selected, first Esc sets pending
        process_input(&mut game, ChessInput::Forfeit);

        assert!(game.forfeit_pending);
        assert!(game.game_result.is_none());
    }

    #[test]
    fn test_process_input_forfeit_double_esc() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // First Esc sets pending
        process_input(&mut game, ChessInput::Forfeit);
        assert!(game.forfeit_pending);

        // Second Esc confirms forfeit
        process_input(&mut game, ChessInput::Forfeit);

        assert_eq!(game.game_result, Some(ChessResult::Loss));
    }

    #[test]
    fn test_process_input_forfeit_cancelled_by_other_key() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // First Esc sets pending
        process_input(&mut game, ChessInput::Forfeit);
        assert!(game.forfeit_pending);

        // Any other key cancels forfeit
        process_input(&mut game, ChessInput::Other);

        assert!(!game.forfeit_pending);
        assert!(game.game_result.is_none());
    }

    #[test]
    fn test_process_input_blocked_during_ai_thinking() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);
        game.ai_thinking = true;
        let initial_cursor = game.cursor;

        // Input should be blocked
        let handled = process_input(&mut game, ChessInput::Up);

        assert!(!handled);
        assert_eq!(game.cursor, initial_cursor);
    }

    #[test]
    fn test_process_input_reselect_different_piece() {
        let mut game = ChessGame::new(ChessDifficulty::Novice);

        // Select e2 pawn
        game.cursor = (4, 1);
        process_input(&mut game, ChessInput::Select);
        assert_eq!(game.selected_square, Some((4, 1)));

        // Move cursor to d2 pawn and select
        game.cursor = (3, 1);
        process_input(&mut game, ChessInput::Select);

        // Should now have d2 selected
        assert_eq!(game.selected_square, Some((3, 1)));
    }

    // ============ Rules and Endings ============

    use chess_engine::{Board, BoardBuilder, Color as Side, Evaluate as _, Move, Piece, Position};

    fn square(name: &str) -> Position {
        Position::pgn(name).unwrap()
    }

    fn at(name: &str) -> (u8, u8) {
        let pos = square(name);
        (pos.get_col() as u8, pos.get_row() as u8)
    }

    fn game_on(board: Board, difficulty: ChessDifficulty) -> ChessGame {
        let mut game = ChessGame::new(difficulty);
        game.board = board;
        game
    }

    /// Let the computer, as Black, make its move on this board.
    fn computer_moves(board: Board, difficulty: ChessDifficulty) -> ChessGame {
        let mut game = game_on(board.set_turn(Side::Black), difficulty);
        game.ai_thinking = true;
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        for _ in 0..100 {
            process_ai_thinking(&mut game, &mut rng);
        }
        game
    }

    fn destinations(game: &mut ChessGame, from: &str) -> Vec<(u8, u8)> {
        game.clear_selection();
        game.cursor = at(from);
        game.select_piece_at_cursor();
        let mut found = game.legal_move_destinations.clone();
        found.sort_unstable();
        found
    }

    fn sorted(names: &[&str]) -> Vec<(u8, u8)> {
        let mut squares: Vec<_> = names.iter().map(|n| at(n)).collect();
        squares.sort_unstable();
        squares
    }

    #[test]
    fn test_computer_plays_checkmate_and_wins() {
        // Fool's mate: 1. f3 e5 2. g4, and now Qh4#.
        let mut board = Board::default();
        for (from, to) in [("f2", "f3"), ("e7", "e5"), ("g2", "g4")] {
            board = board.apply_eval_move(Move::Piece(square(from), square(to)));
        }

        for difficulty in [
            ChessDifficulty::Apprentice,
            ChessDifficulty::Journeyman,
            ChessDifficulty::Master,
        ] {
            let game = computer_moves(board, difficulty);
            assert_eq!(game.game_result, Some(ChessResult::Loss), "{difficulty:?}");
            assert!(!game.ai_thinking);
            assert_eq!(game.last_move, Some((at("d8"), at("h4"))));
            assert!(game.board.get_piece(square("h4")).unwrap().is_queen());
            assert!(game.board.has_no_piece(square("d8")));
        }
    }

    #[test]
    fn test_computer_move_can_end_in_a_draw() {
        // The computer's only legal move takes the queen and leaves two kings.
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("h1")))
            .piece(Piece::Queen(Side::White, square("b7")))
            .piece(Piece::King(Side::Black, square("a8")))
            .build();

        for difficulty in ChessDifficulty::ALL {
            let game = computer_moves(board, difficulty);
            assert_eq!(game.game_result, Some(ChessResult::Draw), "{difficulty:?}");
            assert!(game.board.get_piece(square("b7")).unwrap().is_king());
        }
    }

    #[test]
    fn test_player_mating_move_is_on_the_final_board() {
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("g6")))
            .piece(Piece::Rook(Side::White, square("a1")))
            .piece(Piece::King(Side::Black, square("g8")))
            .build();
        let mut game = game_on(board, ChessDifficulty::Novice);
        destinations(&mut game, "a1");
        game.cursor = at("a8");

        assert!(game.try_move_to_cursor());
        assert_eq!(game.game_result, Some(ChessResult::Win));
        assert!(!game.ai_thinking);
        assert!(game.board.get_piece(square("a8")).unwrap().is_rook());
    }

    #[test]
    fn test_pawn_is_offered_captures_on_both_sides() {
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("a1")))
            .piece(Piece::Pawn(Side::White, square("e4")))
            .piece(Piece::Pawn(Side::Black, square("d5")))
            .piece(Piece::Pawn(Side::Black, square("f5")))
            .piece(Piece::King(Side::Black, square("a8")))
            .build();
        let mut game = game_on(board, ChessDifficulty::Novice);

        assert_eq!(destinations(&mut game, "e4"), sorted(&["d5", "e5", "f5"]));
        game.cursor = at("f5");
        assert!(game.try_move_to_cursor());
        assert_eq!(game.move_history, ["exf5"]);
    }

    #[test]
    fn test_pinned_pawn_is_not_offered_the_second_capture() {
        // Taking on f5 would open the e-file to the rook.
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("e1")))
            .piece(Piece::Pawn(Side::White, square("e4")))
            .piece(Piece::Pawn(Side::Black, square("d5")))
            .piece(Piece::Pawn(Side::Black, square("f5")))
            .piece(Piece::Rook(Side::Black, square("e8")))
            .piece(Piece::King(Side::Black, square("a8")))
            .build();
        let mut game = game_on(board, ChessDifficulty::Novice);

        assert_eq!(destinations(&mut game, "e4"), sorted(&["e5"]));
    }

    #[test]
    fn test_check_that_a_second_capture_answers_is_not_checkmate() {
        // White is in check from f3 and boxed in. Only exf3 helps, and the
        // same pawn has a capture on d3 too.
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("e1")))
            .piece(Piece::Rook(Side::White, square("d1")))
            .piece(Piece::Bishop(Side::White, square("d2")))
            .piece(Piece::Pawn(Side::White, square("e2")))
            .piece(Piece::Pawn(Side::White, square("f2")))
            .piece(Piece::Rook(Side::White, square("f1")))
            .piece(Piece::Knight(Side::Black, square("f3")))
            .piece(Piece::Pawn(Side::Black, square("d3")))
            .piece(Piece::King(Side::Black, square("e8")))
            .build();
        let mut game = game_on(board, ChessDifficulty::Novice);

        check_game_over(&mut game);
        assert_eq!(game.game_result, None);
        assert_eq!(destinations(&mut game, "e2"), sorted(&["f3"]));
    }

    #[test]
    fn test_computer_finds_the_second_capture() {
        // exd4 wins a pawn, exf4 the queen.
        let board = BoardBuilder::default()
            .piece(Piece::King(Side::White, square("h1")))
            .piece(Piece::Pawn(Side::White, square("d4")))
            .piece(Piece::Queen(Side::White, square("f4")))
            .piece(Piece::Pawn(Side::Black, square("e5")))
            .piece(Piece::King(Side::Black, square("a8")))
            .build();

        let game = computer_moves(board, ChessDifficulty::Apprentice);
        assert_eq!(game.last_move, Some((at("e5"), at("f4"))));
    }

    fn castling_board() -> BoardBuilder {
        BoardBuilder::default()
            .piece(Piece::King(Side::White, square("e1")))
            .piece(Piece::Rook(Side::White, square("a1")))
            .piece(Piece::Rook(Side::White, square("h1")))
            .piece(Piece::King(Side::Black, square("e8")))
            .enable_castling()
    }

    #[test]
    fn test_both_castling_moves_are_offered() {
        let mut game = game_on(castling_board().build(), ChessDifficulty::Novice);
        let offered = destinations(&mut game, "e1");
        assert!(offered.contains(&at("g1")));
        assert!(offered.contains(&at("c1")));

        game.cursor = at("c1");
        assert!(game.try_move_to_cursor());
        assert_eq!(game.move_history, ["O-O-O"]);
        assert!(game.board.get_piece(square("c1")).unwrap().is_king());
        assert!(game.board.get_piece(square("d1")).unwrap().is_rook());
    }

    #[test]
    fn test_king_cannot_castle_into_check() {
        // Each rook attacks the square where one of the castling moves ends.
        for (rook, forbidden, allowed) in [("c8", "c1", "g1"), ("g8", "g1", "c1")] {
            let board = castling_board()
                .piece(Piece::Rook(Side::Black, square(rook)))
                .build();
            let mut game = game_on(board, ChessDifficulty::Novice);
            let offered = destinations(&mut game, "e1");
            assert!(!offered.contains(&at(forbidden)), "{rook}");
            assert!(offered.contains(&at(allowed)), "{rook}");
        }
    }
}
