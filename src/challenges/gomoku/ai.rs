//! The computer opponent in Gomoku.

use super::search::best_move;
use super::{GomokuDials, GomokuGame};
use rand::Rng;

/// Get the computer's move for the game's difficulty
pub fn find_best_move<R: Rng>(game: &GomokuGame, rng: &mut R) -> Option<(usize, usize)> {
    choose_move(game, game.difficulty.dials(), rng)
}

/// Get the move of the side whose turn it is, for any settings
pub fn choose_move<R: Rng>(
    game: &GomokuGame,
    dials: GomokuDials,
    rng: &mut R,
) -> Option<(usize, usize)> {
    best_move(game, dials, rng)
}

#[cfg(test)]
mod tests {
    use super::super::{GomokuDifficulty, Player};
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    /// The computer's reply on each difficulty, with stones in columns 3 to 6 of a row
    fn replies(rows: &[(usize, Player)]) -> Vec<(usize, usize)> {
        GomokuDifficulty::ALL
            .into_iter()
            .map(|difficulty| {
                let mut game = GomokuGame::new(difficulty);
                game.current_player = Player::Ai;
                for &(row, player) in rows {
                    for col in 3..7 {
                        game.board[row][col] = Some(player);
                    }
                }
                find_best_move(&game, &mut ChaCha8Rng::seed_from_u64(42)).unwrap()
            })
            .collect()
    }

    #[test]
    fn test_ai_takes_winning_move() {
        for reply in replies(&[(7, Player::Ai), (3, Player::Human)]) {
            assert!(reply == (7, 2) || reply == (7, 7), "{reply:?}");
        }
    }

    #[test]
    fn test_ai_blocks_human_win() {
        for reply in replies(&[(7, Player::Human)]) {
            assert!(reply == (7, 2) || reply == (7, 7), "{reply:?}");
        }
    }

    #[test]
    fn test_ai_starts_in_the_center() {
        assert!(replies(&[]).iter().all(|&reply| reply == (7, 7)));
    }

    #[test]
    fn one_seed_gives_one_move() {
        for difficulty in GomokuDifficulty::ALL {
            // Every side of a lone stone in the center is as good.
            let mut game = GomokuGame::new(difficulty);
            game.board[7][7] = Some(Player::Human);
            game.current_player = Player::Ai;
            let pick = |seed| find_best_move(&game, &mut ChaCha8Rng::seed_from_u64(seed));
            for seed in 0..8 {
                assert_eq!(pick(seed), pick(seed));
            }
            assert!((1..8).any(|seed| pick(seed) != pick(0)));
        }
    }
}
