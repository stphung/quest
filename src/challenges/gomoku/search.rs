//! The computer's Gomoku search.
//!
//! A five is a full run of five squares, and the board has 572 such runs. `Board`
//! keeps count of the stones in each, so what a stone changes is known without
//! looking at the whole board again.
//!
//! The search looks one move further each round until it has seen as many
//! positions as the difficulty allows. Counting positions instead of time gives
//! the same reply on every machine.

use super::{GomokuDials, GomokuGame, Player, BOARD_SIZE};
use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

/// The score of a won game. Each move before the win takes off 1.
const WIN: i32 = 10_000_000;
/// Scores beyond this are a win or loss that the search has seen to the end.
const DECIDED: i32 = WIN - 500;
/// A win by fours takes a few moves. This one is found without counting them.
const WIN_BY_FOURS: i32 = 20;
const MAX_MOVES_AHEAD: i32 = 30;
const MAX_PLY: i32 = 60;
/// How many of the most promising squares it tries for each move, and for its own next one
const SQUARES_TRIED: usize = 12;
const SQUARES_TRIED_FIRST: usize = 18;
/// It may spend one in this many positions on a win by fours before anything else.
const SHARE_FOR_FOURS: u32 = 5;

/// What a run is worth to a side that has this many stones in it, and no rival. The
/// search never gets as far as a five, so that one counts for nothing here and below.
const RUN: [i32; 6] = [0, 1, 9, 45, 160, 0];
const TO_MOVE: i32 = 12;
/// How promising a square is for each run through it: adding to our stones there
const ADD_TO: [i32; 6] = [1, 8, 60, 900, 100_000, 0];
/// and getting in the way of theirs
const BLOCK: [i32; 6] = [0, 6, 45, 500, 30_000, 0];
/// A square scores this much without a stone near it, one for each run.
const NOTHING_NEAR: i32 = 20;

const SQUARES: usize = BOARD_SIZE * BOARD_SIZE;
const RUNS: usize = 572;
const EMPTY: u8 = 2;

struct Runs {
    squares: [[u8; 5]; RUNS],
    /// The runs through each square, and how many there are
    through: [[u16; 20]; SQUARES],
    count: [u8; SQUARES],
}

static ALL_RUNS: Runs = {
    let mut runs = Runs {
        squares: [[0; 5]; RUNS],
        through: [[0; 20]; SQUARES],
        count: [0; SQUARES],
    };
    let size = BOARD_SIZE as i32;
    let directions = [(0, 1), (1, 0), (1, 1), (1, -1)];
    let mut run = 0;
    let mut start = 0;
    while start < size * size {
        let (row, col) = (start / size, start % size);
        let mut d = 0;
        while d < 4 {
            let (down, right) = directions[d];
            let (last_row, last_col) = (row + 4 * down, col + 4 * right);
            if last_row < size && last_col < size && last_col >= 0 {
                let mut i = 0;
                while i < 5 {
                    let square = start + i * (down * size + right);
                    runs.squares[run][i as usize] = square as u8;
                    let count = &mut runs.count[square as usize];
                    runs.through[square as usize][*count as usize] = run as u16;
                    *count += 1;
                    i += 1;
                }
                run += 1;
            }
            d += 1;
        }
        start += 1;
    }
    assert!(run == RUNS);
    runs
};

/// A random number for each stone. All those on the board combined tell positions apart.
static STONE_KEYS: [[u64; 2]; SQUARES] = {
    let mut keys = [[0; 2]; SQUARES];
    let mut x = 0x1234_5678_9ABC_DEF0_u64;
    let mut i = 0;
    while i < 2 * SQUARES {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        keys[i / 2][i % 2] = x;
        i += 1;
    }
    keys
};

fn runs_through(square: usize) -> impl Iterator<Item = usize> {
    ALL_RUNS.through[square][..ALL_RUNS.count[square] as usize]
        .iter()
        .map(|&run| run as usize)
}

/// How promising a square is for one run through it, by the stones in the run
fn promise(ours: u8, theirs: u8) -> i32 {
    match (ours, theirs) {
        (_, 0) => ADD_TO[ours as usize],
        (0, _) => BLOCK[theirs as usize],
        _ => 0,
    }
}

#[derive(Clone, Copy, Default)]
struct RunSet([u64; RUNS.div_ceil(64)]);

impl RunSet {
    fn flip(&mut self, run: usize) {
        self.0[run / 64] ^= 1 << (run % 64);
    }

    fn is_empty(&self) -> bool {
        self.0.iter().all(|&runs| runs == 0)
    }

    fn iter(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(i, mut runs)| {
            std::iter::from_fn(move || {
                (runs != 0).then(|| {
                    let run = i * 64 + runs.trailing_zeros() as usize;
                    runs &= runs - 1;
                    run
                })
            })
        })
    }
}

/// The squares that would complete a five
enum Fives {
    None,
    One(usize),
    /// Two or more, which can't all be blocked
    Many(usize),
}

impl Fives {
    fn first(self) -> Option<usize> {
        match self {
            Self::None => None,
            Self::One(square) | Self::Many(square) => Some(square),
        }
    }
}

/// Side 1 is the computer and side 0 the player.
#[derive(Clone)]
struct Board {
    squares: [u8; SQUARES],
    /// Stones of each side in each run
    stones_in: [[u8; 2]; RUNS],
    /// Runs with three and four stones of one side and none of the other
    threes: [RunSet; 2],
    fours: [RunSet; 2],
    worth: [i32; 2],
    /// How promising each square is for each side. Only `play` keeps it up to date.
    promise: [[i32; SQUARES]; 2],
    key: u64,
    stones: usize,
}

impl Board {
    fn new() -> Self {
        let runs = ALL_RUNS.count.map(i32::from);
        Self {
            squares: [EMPTY; SQUARES],
            stones_in: [[0; 2]; RUNS],
            threes: [RunSet::default(); 2],
            fours: [RunSet::default(); 2],
            worth: [0; 2],
            promise: [runs; 2],
            key: 0,
            stones: 0,
        }
    }

    fn of(board: &[[Option<Player>; BOARD_SIZE]; BOARD_SIZE]) -> Self {
        let mut new = Self::new();
        for (square, stone) in board.iter().flatten().enumerate() {
            if let Some(player) = stone {
                new.play(square, usize::from(*player == Player::Ai));
            }
        }
        new
    }

    fn play(&mut self, square: usize, side: usize) {
        self.change::<true>(square, side, true);
    }

    fn take_back(&mut self, square: usize, side: usize) {
        self.change::<true>(square, side, false);
    }

    /// Play without keeping `promise` up to date, which is quicker. Has to be
    /// taken back with `take_back_quickly` before `promise` is used again.
    fn play_quickly(&mut self, square: usize, side: usize) {
        self.change::<false>(square, side, true);
    }

    fn take_back_quickly(&mut self, square: usize, side: usize) {
        self.change::<false>(square, side, false);
    }

    fn change<const PROMISE: bool>(&mut self, square: usize, side: usize, add: bool) {
        self.squares[square] = if add { side as u8 } else { EMPTY };
        self.stones = if add {
            self.stones + 1
        } else {
            self.stones - 1
        };
        self.key ^= STONE_KEYS[square][side];
        for run in runs_through(square) {
            let before = self.stones_in[run];
            let mut after = before;
            after[side] = if add {
                before[side] + 1
            } else {
                before[side] - 1
            };
            self.stones_in[run] = after;
            self.count_run(run, before, -1);
            self.count_run(run, after, 1);
            if PROMISE {
                for side in 0..2 {
                    let change = promise(after[side], after[1 - side])
                        - promise(before[side], before[1 - side]);
                    if change != 0 {
                        for &square in &ALL_RUNS.squares[run] {
                            self.promise[side][square as usize] += change;
                        }
                    }
                }
            }
        }
    }

    fn count_run(&mut self, run: usize, stones: [u8; 2], sign: i32) {
        let side = match stones {
            [0, 0] => return,
            [_, 0] => 0,
            [0, _] => 1,
            _ => return,
        };
        match stones[side] {
            3 => self.threes[side].flip(run),
            4 => self.fours[side].flip(run),
            _ => {}
        }
        self.worth[side] += sign * RUN[stones[side] as usize];
    }

    fn fives(&self, side: usize) -> Fives {
        let mut found = Fives::None;
        for run in self.fours[side].iter() {
            let gap = ALL_RUNS.squares[run]
                .iter()
                .map(|&square| square as usize)
                .find(|&square| self.squares[square] == EMPTY)
                .expect("a run with four stones has a gap");
            match found {
                Fives::None => found = Fives::One(gap),
                Fives::One(first) if first != gap => return Fives::Many(first),
                _ => {}
            }
        }
        found
    }

    /// The most promising empty squares near a stone, best first. Returns how many.
    fn best_squares(&self, side: usize, first: Option<u8>, best: &mut [(i32, u8)]) -> usize {
        let mut found = 0;
        for (square, (&stone, &promise)) in self.squares.iter().zip(&self.promise[side]).enumerate()
        {
            if stone != EMPTY || promise <= NOTHING_NEAR {
                continue;
            }
            let square = square as u8;
            let promise = if first == Some(square) {
                i32::MAX
            } else {
                promise
            };
            if found == best.len() {
                if promise <= best[found - 1].0 {
                    continue;
                }
            } else {
                found += 1;
            }
            let mut i = found - 1;
            while i > 0 && best[i - 1].0 < promise {
                best[i] = best[i - 1];
                i -= 1;
            }
            best[i] = (promise, square);
        }
        found
    }

    /// The squares to choose from for the next real move, and how promising they are
    fn squares_to_try(&self, side: usize) -> Vec<(i32, usize)> {
        let mut best = [(0, 0); SQUARES_TRIED_FIRST];
        let found = self.best_squares(side, None, &mut best);
        if found == 0 {
            // Nobody can make a five anymore. Any empty square will do.
            return (0..SQUARES)
                .filter(|&square| self.squares[square] == EMPTY)
                .map(|square| (0, square))
                .collect();
        }
        best[..found]
            .iter()
            .map(|&(promise, square)| (promise, square as usize))
            .collect()
    }
}

/// The best square the search finds with these dials, or `None` on a full board.
/// Chance decides between squares that look equally good.
pub(super) fn best_move<R: Rng>(
    game: &GomokuGame,
    dials: GomokuDials,
    rng: &mut R,
) -> Option<(usize, usize)> {
    let mut board = Board::of(&game.board);
    let us = usize::from(game.current_player == Player::Ai);
    let square = if board.stones == 0 {
        SQUARES / 2
    } else if let Some(five) = board.fives(us).first() {
        five
    } else if let Some(block) = board.fives(1 - us).first() {
        block
    } else {
        let mut squares = board.squares_to_try(us);
        squares.shuffle(rng);
        if rng.random::<f64>() < dials.random_move_chance {
            squares.first()?.1
        } else {
            squares.sort_by_key(|&(promise, _)| -promise);
            Search::new(dials).best_square(&mut board, us, squares)?
        }
    };
    Some((square / BOARD_SIZE, square % BOARD_SIZE))
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Bound {
    #[default]
    Unset,
    Exact,
    AtLeast,
    AtMost,
}

/// What the search found out about a position it may meet again
#[derive(Clone, Copy, Default)]
struct Memory {
    key: u64,
    score: i32,
    moves_ahead: i8,
    bound: Bound,
    best: u8,
}

struct Search {
    memory: Vec<Memory>,
    looked_at: u32,
    limit: u32,
    fours_ahead: i32,
    /// The first round always finishes, so that every square has been looked at once.
    first_round: bool,
    out_of_looks: bool,
}

impl Search {
    fn new(dials: GomokuDials) -> Self {
        let slots = (dials.positions as usize)
            .next_power_of_two()
            .clamp(1 << 8, 1 << 17);
        Self {
            memory: vec![Memory::default(); slots],
            looked_at: 0,
            limit: dials.positions,
            fours_ahead: dials.fours_ahead as i32,
            first_round: true,
            out_of_looks: false,
        }
    }

    fn best_square(
        &mut self,
        board: &mut Board,
        us: usize,
        mut choices: Vec<(i32, usize)>,
    ) -> Option<usize> {
        if self.fours_ahead > 0 {
            let limit = self.limit;
            self.limit = limit / SHARE_FOR_FOURS;
            let win = self.win_by_fours(board, us, self.fours_ahead);
            self.limit = limit;
            if win.is_some() {
                return win;
            }
        }
        self.rank(board, us, &mut choices);
        choices.first().map(|&(_, square)| square)
    }

    /// Put the best choice first.
    fn rank(&mut self, board: &mut Board, us: usize, choices: &mut [(i32, usize)]) {
        for moves_ahead in 0..MAX_MOVES_AHEAD {
            self.first_round = moves_ahead == 0;
            let (mut best, mut best_at) = (-WIN * 2, 0);
            let mut scores = Vec::with_capacity(choices.len());
            for (i, &(_, square)) in choices.iter().enumerate() {
                board.play(square, us);
                // First ask only whether it beats the best so far, which is quick.
                let better =
                    i == 0 || -self.search(board, 1 - us, moves_ahead, -best - 1, -best, 1) > best;
                let score = if better {
                    -self.search(board, 1 - us, moves_ahead, -WIN * 2, -best, 1)
                } else {
                    -WIN * 2
                };
                board.take_back(square, us);
                if self.out_of_looks {
                    // Keep a better choice that this round found before it had to stop.
                    choices[..=best_at].rotate_right(1);
                    return;
                }
                if score > best {
                    (best, best_at) = (score, i);
                }
                scores.push(score);
            }
            for (choice, score) in choices.iter_mut().zip(scores) {
                choice.0 = score;
            }
            choices.sort_by_key(|&(score, _)| -score);
            if best.abs() > DECIDED {
                return;
            }
        }
    }

    /// Can `side`, who is to move, win with one four after another? Returns the first.
    fn win_by_fours(&mut self, board: &mut Board, side: usize, fours: i32) -> Option<usize> {
        self.looked_at += 1;
        if self.looked_at > self.limit {
            return None;
        }
        if let Some(five) = board.fives(side).first() {
            return Some(five);
        }
        if fours == 0 || board.threes[side].is_empty() {
            return None;
        }
        // The four also has to block if the other side is about to make a five.
        let block = match board.fives(1 - side) {
            Fives::None => None,
            Fives::One(square) => Some(square),
            Fives::Many(_) => return None,
        };
        let mut tried = [false; SQUARES];
        for run in board.threes[side].iter() {
            for square in ALL_RUNS.squares[run].map(usize::from) {
                if board.squares[square] != EMPTY
                    || block.is_some_and(|block| block != square)
                    || std::mem::replace(&mut tried[square], true)
                {
                    continue;
                }
                board.play_quickly(square, side);
                let wins = match board.fives(side) {
                    Fives::None => false,
                    Fives::Many(_) => true,
                    Fives::One(reply) => {
                        board.play_quickly(reply, 1 - side);
                        let wins = self.win_by_fours(board, side, fours - 1).is_some();
                        board.take_back_quickly(reply, 1 - side);
                        wins
                    }
                };
                board.take_back_quickly(square, side);
                if wins {
                    return Some(square);
                }
            }
        }
        None
    }

    /// The score of a position for `side`, who is to move, `ply` moves after the real one.
    fn search(
        &mut self,
        board: &mut Board,
        side: usize,
        moves_ahead: i32,
        mut alpha: i32,
        beta: i32,
        ply: i32,
    ) -> i32 {
        self.looked_at += 1;
        if self.looked_at > self.limit && !self.first_round {
            self.out_of_looks = true;
            return 0;
        }
        if !board.fours[side].is_empty() {
            return WIN - ply - 1;
        }
        match board.fives(1 - side) {
            Fives::None => {}
            Fives::Many(_) => return ply + 2 - WIN,
            // The only reply doesn't count as looking further ahead.
            Fives::One(block) if ply < MAX_PLY => {
                board.play(block, side);
                let score = -self.search(board, 1 - side, moves_ahead, -beta, -alpha, ply + 1);
                board.take_back(block, side);
                return score;
            }
            Fives::One(_) => return 0,
        }
        if board.stones == SQUARES {
            return 0;
        }

        let slot = (board.key >> (64 - self.memory.len().trailing_zeros())) as usize;
        // The stones on the board also tell whose move it is.
        let memory = self.memory[slot];
        let known = memory.key == board.key && memory.bound != Bound::Unset;
        if moves_ahead > 0 && known && i32::from(memory.moves_ahead) >= moves_ahead {
            let score = match memory.score {
                win if win > DECIDED => win - ply,
                loss if loss < -DECIDED => loss + ply,
                score => score,
            };
            if match memory.bound {
                Bound::Exact => true,
                Bound::AtLeast => score >= beta,
                Bound::AtMost => score <= alpha,
                Bound::Unset => false,
            } {
                return score;
            }
        }

        // One move ahead, trying each square finds the same win: a four there
        // forces the reply, and the check comes right after.
        if moves_ahead != 1
            && self.fours_ahead > 0
            && self.win_by_fours(board, side, self.fours_ahead).is_some()
        {
            return WIN - ply - WIN_BY_FOURS;
        }
        if moves_ahead <= 0 {
            return board.worth[side] - board.worth[1 - side] + TO_MOVE;
        }

        let mut squares = [(0, 0); SQUARES_TRIED];
        let found = board.best_squares(side, known.then_some(memory.best), &mut squares);
        if found == 0 {
            return 0;
        }
        let start = alpha;
        let (mut best, mut best_square) = (-WIN * 2, squares[0].1);
        for (i, &(_, square)) in squares[..found].iter().enumerate() {
            board.play(square as usize, side);
            let mut score = alpha;
            if i > 0 {
                score = -self.search(
                    board,
                    1 - side,
                    moves_ahead - 1,
                    -alpha - 1,
                    -alpha,
                    ply + 1,
                );
            }
            if i == 0 || (score > alpha && score < beta) {
                score = -self.search(board, 1 - side, moves_ahead - 1, -beta, -alpha, ply + 1);
            }
            board.take_back(square as usize, side);
            if self.out_of_looks {
                return 0;
            }
            if score > best {
                (best, best_square) = (score, square);
            }
            alpha = alpha.max(score);
            if alpha >= beta {
                break;
            }
        }
        self.memory[slot] = Memory {
            key: board.key,
            // Count the moves to a win from here, not from the real position.
            score: match best {
                win if win > DECIDED => win + ply,
                loss if loss < -DECIDED => loss - ply,
                score => score,
            },
            moves_ahead: moves_ahead as i8,
            bound: if best >= beta {
                Bound::AtLeast
            } else if best <= start {
                Bound::AtMost
            } else {
                Bound::Exact
            },
            best: best_square,
        };
        best
    }
}

#[cfg(test)]
mod tests {
    use super::super::logic::check_win;
    use super::super::GomokuDifficulty;
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    /// A game with these stones, on rows and columns 0 to 14
    fn game(ours: &[(usize, usize)], theirs: &[(usize, usize)]) -> GomokuGame {
        let mut game = GomokuGame::new(GomokuDifficulty::Master);
        for (stones, player) in [(ours, Player::Ai), (theirs, Player::Human)] {
            for &(row, col) in stones {
                game.board[row][col] = Some(player);
            }
        }
        game.current_player = Player::Ai;
        game
    }

    const DIALS: GomokuDials = GomokuDials {
        positions: 1_000,
        fours_ahead: 4,
        random_move_chance: 0.0,
    };

    fn counts(board: &Board) -> impl PartialEq + std::fmt::Debug + use<> {
        let sets = [board.threes, board.fours].map(|sides| sides.map(|set| set.0));
        (
            board.squares,
            board.stones_in.to_vec(),
            sets,
            board.worth,
            board.promise,
            board.key,
            board.stones,
        )
    }

    #[test]
    fn counts_stay_right_and_find_every_five() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        let mut fives = 0;
        for _ in 0..20 {
            let mut game = game(&[], &[]);
            let mut board = Board::new();
            let mut side = 0;
            for _ in 0..150 {
                // Close together, so that lines form.
                let (row, col) = (rng.random_range(2..13), rng.random_range(2..13));
                if game.board[row][col].is_some() {
                    continue;
                }
                let player = [Player::Human, Player::Ai][side];
                let square = row * BOARD_SIZE + col;
                game.board[row][col] = Some(player);
                if check_win(&game.board, row, col, player) {
                    game.board[row][col] = None;
                    side = 1 - side;
                    continue;
                }

                let before = counts(&board);
                board.play_quickly(square, side);
                board.take_back_quickly(square, side);
                assert_eq!(counts(&board), before);
                board.play(square, side);
                board.take_back(square, side);
                assert_eq!(counts(&board), before);
                board.play(square, side);
                assert_eq!(counts(&board), counts(&Board::of(&game.board)));

                for (side, player) in [Player::Human, Player::Ai].into_iter().enumerate() {
                    let mut winning = Vec::new();
                    for square in 0..SQUARES {
                        let (row, col) = (square / BOARD_SIZE, square % BOARD_SIZE);
                        if game.board[row][col].is_none() {
                            game.board[row][col] = Some(player);
                            if check_win(&game.board, row, col, player) {
                                winning.push(square);
                            }
                            game.board[row][col] = None;
                        }
                    }
                    fives += winning.len();
                    match board.fives(side) {
                        Fives::None => assert!(winning.is_empty()),
                        Fives::One(square) => assert_eq!(winning, [square]),
                        Fives::Many(square) => {
                            assert!(winning.len() > 1 && winning.contains(&square));
                        }
                    }
                }
                side = 1 - side;
            }
        }
        assert!(fives > 100);
    }

    #[test]
    fn fours_ahead_finds_a_win_that_a_short_search_misses() {
        // A four at (7, 3) or (7, 7) makes the reply forced. The one at (7, 7)
        // also builds a second four down column 7, and both can't be blocked.
        let game = game(
            &[(7, 4), (7, 5), (7, 6), (4, 7), (5, 7), (6, 7)],
            &[(7, 2), (3, 7), (0, 0), (0, 14), (14, 0), (14, 14)],
        );
        let mut board = Board::of(&game.board);
        let mut search = Search::new(DIALS);
        assert_eq!(
            search.win_by_fours(&mut board, 1, 4),
            Some(7 * BOARD_SIZE + 7)
        );
        assert_eq!(
            best_move(&game, DIALS, &mut ChaCha8Rng::seed_from_u64(1)),
            Some((7, 7))
        );
    }

    #[test]
    fn never_looks_at_many_more_positions_than_it_may() {
        let mut rng = ChaCha8Rng::seed_from_u64(9);
        for _ in 0..20 {
            let mut game = game(&[], &[]);
            for i in 0..8 {
                let (row, col) = (rng.random_range(3..12), rng.random_range(3..12));
                let player = [Player::Human, Player::Ai][i % 2];
                if game.board[row][col].is_none() {
                    game.board[row][col] = Some(player);
                    if check_win(&game.board, row, col, player) {
                        game.board[row][col] = None;
                    }
                }
            }
            let mut board = Board::of(&game.board);
            let mut search = Search::new(DIALS);
            let squares = board.squares_to_try(1);
            search.best_square(&mut board, 1, squares);
            // The first round is always finished: a look at each square it tries,
            // and the forced replies after it.
            assert!(search.looked_at < 1_200, "{}", search.looked_at);
        }
    }

    #[test]
    fn a_board_where_nobody_can_win_still_gets_a_reply() {
        // Pairs that shift by two on each row leave no room for a five.
        let mut full = game(&[], &[]);
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                let ours = (col + 2 * row) % 4 < 2;
                full.board[row][col] = Some(if ours { Player::Ai } else { Player::Human });
            }
        }
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        assert_eq!(best_move(&full, DIALS, &mut rng), None);
        full.board[0][0] = None;
        assert_eq!(best_move(&full, DIALS, &mut rng), Some((0, 0)));
    }
}
