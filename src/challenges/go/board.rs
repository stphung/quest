//! A Go board built for speed. The search plays about a hundred moves in every
//! random game, so each one has to take nanoseconds.
//!
//! `logic.rs` decides the real game. A test plays random games on both boards and
//! checks that they always agree.

use super::logic::WHITE_HEAD_START;
use super::types::{GoGame, GoMove, Stone, BOARD_SIZE};

/// One row or column of edge on every side saves all the bounds checks.
const WIDTH: usize = BOARD_SIZE + 2;
const POINTS: usize = WIDTH * WIDTH;
const NEIGHBORS: [isize; 4] = [-(WIDTH as isize), -1, 1, WIDTH as isize];

/// A place on the padded board. Point 0 is a corner of the edge, so it can stand for a pass.
pub(super) type Point = u8;
pub(super) const PASS: Point = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spot {
    Empty,
    Taken(Stone),
    Edge,
}

/// The empty points beside a chain, counted once for every stone they touch.
/// Adding up the points and their squares as well tells in one step whether all
/// of them are the same point, without a list.
#[derive(Clone, Copy, Default)]
struct Liberties {
    count: u16,
    sum: u16,
    squares: u32,
}

impl Liberties {
    fn add(&mut self, point: usize) {
        self.count += 1;
        self.sum += point as u16;
        self.squares += (point * point) as u32;
    }

    fn remove(&mut self, point: usize) {
        self.count -= 1;
        self.sum -= point as u16;
        self.squares -= (point * point) as u32;
    }

    fn join(&mut self, other: Liberties) {
        self.count += other.count;
        self.sum += other.sum;
        self.squares += other.squares;
    }

    /// The last free point of the chain, if it has only one.
    fn only_one(&self) -> Option<usize> {
        let (count, sum) = (u32::from(self.count), u32::from(self.sum));
        (count > 0 && count * self.squares == sum * sum).then(|| (sum / count) as usize)
    }
}

#[derive(Clone)]
pub(super) struct Board {
    spots: [Spot; POINTS],
    /// The stone that stands for the whole chain, and holds its liberties and size.
    chain: [Point; POINTS],
    /// The next stone of the same chain, going around in a circle.
    next: [Point; POINTS],
    liberties: [Liberties; POINTS],
    size: [u8; POINTS],
    empty: u8,
    ko: Point,
    passes: u8,
    to_play: Stone,
}

pub(super) fn point(row: usize, col: usize) -> Point {
    ((row + 1) * WIDTH + col + 1) as Point
}

pub(super) fn to_move(point: Point) -> GoMove {
    if point == PASS {
        GoMove::Pass
    } else {
        let point = point as usize;
        GoMove::Place(point / WIDTH - 1, point % WIDTH - 1)
    }
}

fn beside(point: usize) -> [usize; 4] {
    NEIGHBORS.map(|step| point.wrapping_add_signed(step))
}

impl Board {
    pub(super) fn new(game: &GoGame) -> Self {
        let mut board = Self {
            spots: [Spot::Edge; POINTS],
            chain: [0; POINTS],
            next: [0; POINTS],
            liberties: [Liberties::default(); POINTS],
            size: [0; POINTS],
            empty: (BOARD_SIZE * BOARD_SIZE) as u8,
            ko: PASS,
            passes: 0,
            to_play: game.current_player,
        };
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                board.spots[point(row, col) as usize] = Spot::Empty;
            }
        }
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                if let Some(stone) = game.board[row][col] {
                    board.to_play = stone;
                    board.play(point(row, col));
                }
            }
        }
        board.to_play = game.current_player;
        board.ko = game.ko_point.map_or(PASS, |(row, col)| point(row, col));
        board.passes = game.consecutive_passes;
        board
    }

    pub(super) fn to_play(&self) -> Stone {
        self.to_play
    }

    pub(super) fn is_over(&self) -> bool {
        self.passes >= 2
    }

    pub(super) fn empty_points(&self) -> usize {
        self.empty as usize
    }

    pub(super) fn is_legal(&self, point: Point) -> bool {
        if self.spots[point as usize] != Spot::Empty || point == self.ko {
            return false;
        }
        // Legal next to an empty point, beside a friendly chain that has another
        // liberty, or beside an enemy chain that has none.
        beside(point as usize)
            .into_iter()
            .any(|near| match self.spots[near] {
                Spot::Empty => true,
                Spot::Edge => false,
                Spot::Taken(stone) => {
                    let last_liberty = self.liberties[self.chain[near] as usize]
                        .only_one()
                        .is_some();
                    (stone == self.to_play) != last_liberty
                }
            })
    }

    /// Every legal move, row by row, and then the pass.
    pub(super) fn legal_moves(&self) -> Vec<Point> {
        let mut moves = Vec::with_capacity(self.empty as usize + 1);
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                if self.is_legal(point(row, col)) {
                    moves.push(point(row, col));
                }
            }
        }
        moves.push(PASS);
        moves
    }

    /// Play a legal move or a pass.
    pub(super) fn play(&mut self, point: Point) {
        self.ko = PASS;
        if point == PASS {
            self.passes += 1;
            self.to_play = self.to_play.opponent();
            return;
        }
        self.passes = 0;

        let at = point as usize;
        let us = self.to_play;
        self.spots[at] = Spot::Taken(us);
        self.empty -= 1;
        self.chain[at] = point;
        self.next[at] = point;
        self.size[at] = 1;
        self.liberties[at] = Liberties::default();
        for near in beside(at) {
            match self.spots[near] {
                Spot::Empty => self.liberties[at].add(near),
                Spot::Edge => {}
                Spot::Taken(_) => self.liberties[self.chain[near] as usize].remove(at),
            }
        }

        let mut taken = 0;
        let mut taken_at = PASS;
        for near in beside(at) {
            if self.spots[near] == Spot::Taken(us) {
                self.join(self.chain[at], self.chain[near]);
            } else if self.spots[near] == Spot::Taken(us.opponent())
                && self.liberties[self.chain[near] as usize].count == 0
            {
                taken += self.remove_chain(near);
                taken_at = near as Point;
            }
        }

        // A lone stone that took one stone and has no other liberty can't be
        // taken straight back.
        let chain = self.chain[at] as usize;
        if taken == 1
            && self.size[chain] == 1
            && self.liberties[chain].only_one() == Some(taken_at as usize)
        {
            self.ko = taken_at;
        }
        self.to_play = us.opponent();
    }

    fn join(&mut self, one: Point, other: Point) {
        if one == other {
            return;
        }
        let (big, small) = if self.size[one as usize] >= self.size[other as usize] {
            (one as usize, other as usize)
        } else {
            (other as usize, one as usize)
        };
        let added = self.liberties[small];
        self.liberties[big].join(added);
        self.size[big] += self.size[small];
        let mut stone = small;
        loop {
            self.chain[stone] = big as Point;
            stone = self.next[stone] as usize;
            if stone == small {
                break;
            }
        }
        self.next.swap(big, small);
    }

    fn remove_chain(&mut self, start: usize) -> u32 {
        let mut taken = 0;
        let mut stone = start;
        loop {
            self.spots[stone] = Spot::Empty;
            self.empty += 1;
            taken += 1;
            stone = self.next[stone] as usize;
            if stone == start {
                break;
            }
        }
        // Only the taker's stones can stand beside a chain without liberties.
        loop {
            for near in beside(stone) {
                if matches!(self.spots[near], Spot::Taken(_)) {
                    self.liberties[self.chain[near] as usize].add(stone);
                }
            }
            stone = self.next[stone] as usize;
            if stone == start {
                break;
            }
        }
        taken
    }

    /// Who is ahead by the scoring rules, with White's head start. `None` is a draw.
    pub(super) fn leader(&self) -> Option<Stone> {
        let mut black_lead = -WHITE_HEAD_START;
        let mut counted = [false; POINTS];
        let mut stack = [0 as Point; BOARD_SIZE * BOARD_SIZE];
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                let start = point(row, col) as usize;
                match self.spots[start] {
                    Spot::Taken(Stone::Black) => black_lead += 1,
                    Spot::Taken(Stone::White) => black_lead -= 1,
                    Spot::Empty if !counted[start] => {
                        let (mut area, mut left) = (0, 1);
                        let (mut black, mut white) = (false, false);
                        stack[0] = start as Point;
                        counted[start] = true;
                        while left > 0 {
                            left -= 1;
                            area += 1;
                            for near in beside(stack[left] as usize) {
                                match self.spots[near] {
                                    Spot::Taken(Stone::Black) => black = true,
                                    Spot::Taken(Stone::White) => white = true,
                                    Spot::Empty if !counted[near] => {
                                        counted[near] = true;
                                        stack[left] = near as Point;
                                        left += 1;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        black_lead += area * (i32::from(black) - i32::from(white));
                    }
                    _ => {}
                }
            }
        }
        match black_lead.signum() {
            1 => Some(Stone::Black),
            -1 => Some(Stone::White),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::logic;
    use super::super::types::GoDifficulty;
    use super::*;
    use rand::{RngExt, SeedableRng};
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn agrees_with_the_rules() {
        let mut rng = ChaCha8Rng::seed_from_u64(9);
        let (mut kos, mut captures) = (0, 0);
        for _ in 0..40 {
            let mut game = GoGame::new(GoDifficulty::Novice);
            let mut board = Board::new(&game);
            for _ in 0..150 {
                let expected = logic::get_legal_moves(&game);
                let fresh = Board::new(&game);
                for board in [&board, &fresh] {
                    let moves: Vec<_> = board.legal_moves().into_iter().map(to_move).collect();
                    assert_eq!(moves, expected);
                }
                let (black, white) = logic::calculate_score(&game.board);
                let leader = match (black - white).signum() {
                    1 => Some(Stone::Black),
                    -1 => Some(Stone::White),
                    _ => None,
                };
                assert_eq!(board.leader(), leader);

                // Leave out the pass, which comes last, so that games go on.
                if expected.len() == 1 {
                    break;
                }
                let picked = rng.random_range(0..expected.len() - 1);
                let point = board.legal_moves()[picked];
                logic::make_move(&mut game, expected[picked]);
                board.play(point);
                kos += u32::from(game.ko_point.is_some());
            }
            captures += game.captured_by_black + game.captured_by_white;
        }
        assert!(kos > 10 && captures > 500, "{kos} kos, {captures} captures");
    }
}
