//! The computer opponent in Nine Men's Morris: how long it thinks and how well it plays.

use super::logic::{apply_move, get_legal_moves};
use super::search::best_move;
use super::{MorrisDials, MorrisGame, MorrisMove, Player};
use rand::{Rng, RngExt};

/// Process AI thinking tick.
pub fn process_ai_thinking<R: Rng>(game: &mut MorrisGame, rng: &mut R) {
    if !game.ai_thinking {
        return;
    }

    game.ai_think_ticks += 1;

    // Compute AI move on first tick
    if game.ai_pending_move.is_none() {
        game.ai_pending_move = get_ai_move(game, rng);
        game.ai_think_target = calculate_think_ticks(rng);
    }

    // Apply move after delay
    if game.ai_think_ticks >= game.ai_think_target {
        if let Some(mv) = game.ai_pending_move.take() {
            apply_move(game, mv);
        }

        // If AI formed a mill and must capture, keep thinking for the capture move
        if game.must_capture && game.current_player == Player::Ai {
            game.ai_think_ticks = 0;
            game.ai_pending_move = None; // Will compute capture on next tick
            return;
        }

        game.ai_thinking = false;
        game.ai_think_ticks = 0;
    }
}

/// Calculate variable AI thinking time in ticks (1-3 seconds at 100ms/tick)
pub fn calculate_think_ticks<R: Rng>(rng: &mut R) -> u32 {
    rng.random_range(10..=30)
}

/// Get the computer's move for the game's difficulty
pub fn get_ai_move<R: Rng>(game: &MorrisGame, rng: &mut R) -> Option<MorrisMove> {
    choose_move(game, game.difficulty.dials(), rng)
}

/// Get the computer's move for any settings
pub fn choose_move<R: Rng>(
    game: &MorrisGame,
    dials: MorrisDials,
    rng: &mut R,
) -> Option<MorrisMove> {
    if rng.random::<f64>() < dials.random_move_chance {
        let moves = get_legal_moves(game);
        return (!moves.is_empty()).then(|| moves[rng.random_range(0..moves.len())]);
    }
    best_move(game, dials.positions, rng)
}

#[cfg(test)]
mod tests {
    use super::super::MorrisDifficulty;
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn test_ai_returns_legal_move() {
        let game = MorrisGame::new(MorrisDifficulty::Novice);
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        let legal_moves = get_legal_moves(&game);
        let ai_move = get_ai_move(&game, &mut rng);

        assert!(ai_move.is_some());
        let mv = ai_move.unwrap();
        assert!(legal_moves.contains(&mv));
    }

    #[test]
    fn test_ai_different_difficulties() {
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        for difficulty in MorrisDifficulty::ALL {
            let mut game = MorrisGame::new(difficulty);
            game.current_player = Player::Ai;

            let legal_moves = get_legal_moves(&game);
            let ai_move = get_ai_move(&game, &mut rng);

            assert!(
                ai_move.is_some(),
                "AI at {:?} should return a move",
                difficulty
            );
            assert!(
                legal_moves.contains(&ai_move.unwrap()),
                "AI at {:?} should return a legal move",
                difficulty
            );
        }
    }

    #[test]
    fn test_ai_blocks_obvious_mill() {
        // Set up a position where Human has 2 in a row (positions 0, 1)
        // AI should block at position 2 to prevent mill [0, 1, 2]
        let mut game = MorrisGame::new(MorrisDifficulty::Master);
        game.board[0] = Some(Player::Human);
        game.board[1] = Some(Player::Human);
        game.pieces_on_board = (2, 0);
        game.pieces_to_place = (7, 9);
        game.current_player = Player::Ai;

        // Use a seeded RNG to ensure deterministic behavior (no random moves)
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);

        let ai_move = get_ai_move(&game, &mut rng);

        // AI should block by placing at position 2
        assert_eq!(
            ai_move,
            Some(MorrisMove::Place(2)),
            "AI should block the obvious mill at position 2"
        );
    }

    #[test]
    fn test_ai_completes_own_mill_over_blocking() {
        // Set up a position where AI can complete its own mill (3, 4, 5)
        // AI should prefer completing its mill over blocking Human's
        let mut game = MorrisGame::new(MorrisDifficulty::Master);
        // Human has 2 in row at 0, 1 (threatens 2)
        game.board[0] = Some(Player::Human);
        game.board[1] = Some(Player::Human);
        // AI has 2 in row at 3, 4 (can complete at 5)
        game.board[3] = Some(Player::Ai);
        game.board[4] = Some(Player::Ai);
        game.pieces_on_board = (2, 2);
        game.pieces_to_place = (7, 7);
        game.current_player = Player::Ai;

        let mut rng = rand::rngs::StdRng::seed_from_u64(42);

        let ai_move = get_ai_move(&game, &mut rng);

        // AI should complete its own mill at position 5 (attacking > defending)
        assert_eq!(
            ai_move,
            Some(MorrisMove::Place(5)),
            "AI should complete its own mill rather than just blocking"
        );
    }

    #[test]
    fn test_calculate_think_ticks_range() {
        let mut rng = ChaCha8Rng::seed_from_u64(1000);

        for _ in 0..100 {
            let ticks = calculate_think_ticks(&mut rng);
            assert!(
                (10..=30).contains(&ticks),
                "Think ticks {} should be in range 10-30",
                ticks
            );
        }
    }

    #[test]
    fn test_process_ai_thinking_not_thinking() {
        let mut game = MorrisGame::new(MorrisDifficulty::Novice);
        game.ai_thinking = false;
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        process_ai_thinking(&mut game, &mut rng);

        // Should remain not thinking
        assert!(!game.ai_thinking);
    }

    #[test]
    fn test_process_ai_thinking_computes_move() {
        let mut game = MorrisGame::new(MorrisDifficulty::Novice);
        game.current_player = Player::Ai;
        game.ai_thinking = true;
        game.ai_think_ticks = 0;
        game.ai_pending_move = None;
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        // First tick should compute the move
        process_ai_thinking(&mut game, &mut rng);

        assert!(game.ai_thinking); // Should still be thinking (waiting for delay)
        assert!(game.ai_pending_move.is_some());
        assert!(game.ai_think_target >= 10);
    }
}
