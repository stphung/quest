//! How hard and how fast the Morris and Gomoku opponents are. Run it after changing
//! a dial, and compare the table before and after:
//!
//! `cargo test --release --test board_game_tiers -- --ignored --nocapture`
//!
//! It plays each tier against the one below, and against a casual player who looks
//! only a little ahead and slips one move in four.

use quest::challenges::{gomoku, morris};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::time::{Duration, Instant};

const GAMES: u64 = 300;
const TIERS: [&str; 4] = ["Novice", "Apprentice", "Journeyman", "Master"];

/// Plays one game and returns the points of the first side: 1, 0.5 or 0. Notes
/// how long each of its moves took.
type Play<D> = fn(first: D, second: D, seed: u64, times: &mut Vec<Duration>) -> f64;

fn play_morris(
    first: morris::MorrisDials,
    second: morris::MorrisDials,
    seed: u64,
    times: &mut Vec<Duration>,
) -> f64 {
    use morris::{logic, Player};
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut game = morris::MorrisGame::new(morris::MorrisDifficulty::Novice);
    let side = [Player::Human, Player::Ai][seed as usize % 2];
    for turn in 0..300 {
        if let Some(result) = game.game_result {
            let won = (result == morris::MorrisResult::Win) == (side == Player::Human);
            return f64::from(u8::from(won));
        }
        let mv = if turn < 2 {
            let moves = logic::get_legal_moves(&game);
            moves[rng.random_range(0..moves.len())]
        } else if game.current_player == side {
            let start = Instant::now();
            let mv = morris::ai::choose_move(&game, first, &mut rng);
            times.push(start.elapsed());
            mv.unwrap()
        } else {
            morris::ai::choose_move(&game, second, &mut rng).unwrap()
        };
        logic::apply_move(&mut game, mv);
    }
    0.5
}

fn play_gomoku(
    first: gomoku::GomokuDials,
    second: gomoku::GomokuDials,
    seed: u64,
    times: &mut Vec<Duration>,
) -> f64 {
    use gomoku::{logic, Player};
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut game = gomoku::GomokuGame::new(gomoku::GomokuDifficulty::Novice);
    let side = [Player::Human, Player::Ai][seed as usize % 2];
    let mut stones = 0;
    while !logic::is_board_full(&game.board) {
        let (row, col) = if stones < 3 {
            (rng.random_range(5..10), rng.random_range(5..10))
        } else if game.current_player == side {
            let start = Instant::now();
            let mv = gomoku::ai::choose_move(&game, first, &mut rng);
            times.push(start.elapsed());
            mv.unwrap()
        } else {
            gomoku::ai::choose_move(&game, second, &mut rng).unwrap()
        };
        if game.place_stone(row, col) {
            stones += 1;
            if logic::check_win(&game.board, row, col, game.current_player) {
                return f64::from(u8::from(game.current_player == side));
            }
            game.switch_player();
        }
    }
    0.5
}

fn check<D: Copy>(name: &str, tiers: [D; 4], casual: D, play: Play<D>) {
    println!("\n{name:11} beats tier below   casual player   P50       P90       P99       max");
    for (i, tier) in TIERS.iter().enumerate() {
        let mut times = Vec::new();
        let mut score = |other| {
            let points: f64 = (0..GAMES)
                .map(|seed| play(tiers[i], other, seed, &mut times))
                .sum();
            points * 100.0 / GAMES as f64
        };
        let below = i.checked_sub(1).map(|below| score(tiers[below]));
        let against_casual = score(casual);
        times.sort_unstable();
        let at = |percent: usize| times[(times.len() * percent / 100).min(times.len() - 1)];
        println!(
            "{tier:11} {:>14}   {:>12.1}%   {:<9.1?} {:<9.1?} {:<9.1?} {:.1?}",
            below.map_or("-".to_string(), |below| format!("{below:.1}%")),
            100.0 - against_casual,
            at(50),
            at(90),
            at(99),
            at(100),
        );
        assert!(
            below.is_none_or(|below| below > 50.0),
            "{tier} is no harder than the tier below"
        );
        assert!(against_casual < 100.0, "nobody can beat {tier}");
    }
}

#[test]
#[ignore = "plays thousands of games; run it with --release after changing a dial"]
fn each_tier_is_harder_than_the_last_and_can_be_beaten() {
    check(
        "Morris",
        morris::MorrisDifficulty::ALL.map(|difficulty| difficulty.dials()),
        morris::MorrisDials {
            positions: 100,
            random_move_chance: 0.25,
        },
        play_morris,
    );
    check(
        "Gomoku",
        gomoku::GomokuDifficulty::ALL.map(|difficulty| difficulty.dials()),
        gomoku::GomokuDials {
            positions: 100,
            fours_ahead: 0,
            random_move_chance: 0.25,
        },
        play_gomoku,
    );
}
