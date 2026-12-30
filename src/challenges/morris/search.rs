//! The computer's Morris search, on a board of bit sets.
//!
//! Filling a line and taking a piece count as one turn here, so the sides always
//! alternate. The search looks one turn further each round until it has seen as
//! many positions as the difficulty allows. Counting positions instead of time
//! gives the same reply on every machine.

use super::{MorrisGame, MorrisMove, Player, ADJACENCIES, MILLS};
use rand::seq::SliceRandom;
use rand::Rng;

/// The score of a won game. Each turn before the win takes off 1.
const WIN: i32 = 100_000;
/// Scores beyond this are a win or loss that the search has seen to the end.
const DECIDED: i32 = WIN - 500;
const MAX_TURNS: i32 = 40;
/// Turns past the end of the search that only follow captures
const CAPTURES_AHEAD: i32 = 3;

/// What a position is worth. A piece sets the scale at 100.
const PIECE: i32 = 100;
const LINE: i32 = 30;
/// A full line that can open now and close again next turn, to take another piece
const LINE_CAN_OPEN: i32 = 12;
const TWO_OF_LINE: i32 = 18;
/// The third piece can get there next turn
const LINE_CAN_CLOSE: i32 = 22;
const OPEN_NEIGHBOR: i32 = 4;
const NO_OPEN_NEIGHBOR: i32 = -6;
/// For each neighbor of the point a piece stands on, open or not
const NEIGHBOR: i32 = 2;
const TO_MOVE: i32 = 8;

/// `from` for a new piece, and `taken` for no capture
const NONE: u8 = 24;
const ALL_POINTS: u32 = (1 << 24) - 1;

const LINES: [u32; 16] = {
    let mut lines = [0; 16];
    let mut i = 0;
    while i < 16 {
        lines[i] = 1 << MILLS[i][0] | 1 << MILLS[i][1] | 1 << MILLS[i][2];
        i += 1;
    }
    lines
};

const NEIGHBORS: [u32; 24] = {
    let mut neighbors = [0; 24];
    let mut i = 0;
    while i < 24 {
        let mut j = 0;
        while j < ADJACENCIES[i].len() {
            neighbors[i] |= 1 << ADJACENCIES[i][j];
            j += 1;
        }
        i += 1;
    }
    neighbors
};

/// The other two points of both lines through each point
const REST_OF_LINES: [[u32; 2]; 24] = {
    let mut rest = [[0; 2]; 24];
    let mut point = 0;
    while point < 24 {
        let mut found = 0;
        let mut i = 0;
        while i < 16 {
            if LINES[i] >> point & 1 == 1 {
                rest[point][found] = LINES[i] & !(1 << point);
                found += 1;
            }
            i += 1;
        }
        point += 1;
    }
    rest
};

/// Every point that is next to some point of each line
const BESIDE_LINE: [u32; 16] = {
    let mut beside = [0; 16];
    let mut i = 0;
    while i < 16 {
        beside[i] = NEIGHBORS[MILLS[i][0]] | NEIGHBORS[MILLS[i][1]] | NEIGHBORS[MILLS[i][2]];
        i += 1;
    }
    beside
};

/// The points in a bit set, lowest first
fn points(mut set: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (set != 0).then(|| {
            let point = set.trailing_zeros() as usize;
            set &= set - 1;
            point
        })
    })
}

fn fills_line(others: u32, point: usize) -> bool {
    REST_OF_LINES[point].iter().any(|&rest| rest & !others == 0)
}

/// The pieces that may be taken: those outside full lines, or all if there are none.
fn takeable(pieces: u32) -> u32 {
    let in_lines = LINES
        .iter()
        .filter(|&&line| pieces & line == line)
        .fold(0, |all, line| all | line);
    if pieces & !in_lines != 0 {
        pieces & !in_lines
    } else {
        pieces
    }
}

/// Place or move one piece, and take one if that fills a line.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Turn {
    from: u8,
    to: u8,
    taken: u8,
}

impl Turn {
    fn first_move(self) -> MorrisMove {
        let to = self.to as usize;
        if self.from == NONE {
            MorrisMove::Place(to)
        } else {
            MorrisMove::Move {
                from: self.from as usize,
                to,
            }
        }
    }
}

/// A position between turns, from the view of the side to move.
#[derive(Clone, Copy)]
struct Position {
    ours: u32,
    theirs: u32,
    our_hand: u8,
    their_hand: u8,
}

impl Position {
    fn of(game: &MorrisGame) -> Self {
        let mut sides = [0, 0];
        for (point, piece) in game.board.iter().enumerate() {
            if let Some(player) = piece {
                sides[usize::from(*player == Player::Ai)] |= 1 << point;
            }
        }
        let hands = [game.pieces_to_place.0, game.pieces_to_place.1];
        let us = usize::from(game.current_player == Player::Ai);
        Self {
            ours: sides[us],
            theirs: sides[1 - us],
            our_hand: hands[us],
            their_hand: hands[1 - us],
        }
    }

    /// A different number for every position
    fn key(&self) -> u64 {
        u64::from(self.ours)
            | u64::from(self.theirs) << 24
            | u64::from(self.our_hand) << 48
            | u64::from(self.their_hand) << 52
    }

    fn placing(&self) -> bool {
        self.our_hand > 0 || self.their_hand > 0
    }

    fn after(&self, turn: Turn) -> Self {
        let mut next = Self {
            ours: self.theirs,
            theirs: self.ours | 1 << turn.to,
            our_hand: self.their_hand,
            their_hand: self.our_hand,
        };
        if turn.from == NONE {
            next.their_hand -= 1;
        } else {
            next.theirs &= !(1 << turn.from);
        }
        if turn.taken != NONE {
            next.ours &= !(1 << turn.taken);
        }
        next
    }

    /// The position after the side to move takes `piece` for a line it just filled
    fn after_taking(&self, piece: usize) -> Self {
        Self {
            ours: self.theirs & !(1 << piece),
            theirs: self.ours,
            our_hand: self.their_hand,
            their_hand: self.our_hand,
        }
    }

    fn turns(&self, turns: &mut Vec<Turn>) {
        turns.clear();
        let empty = ALL_POINTS & !(self.ours | self.theirs);
        let takeable = takeable(self.theirs);
        let mut add = |from: u8, to: usize, others: u32| {
            let to_point = to as u8;
            if takeable != 0 && fills_line(others, to) {
                turns.extend(points(takeable).map(|taken| Turn {
                    from,
                    to: to_point,
                    taken: taken as u8,
                }));
            } else {
                turns.push(Turn {
                    from,
                    to: to_point,
                    taken: NONE,
                });
            }
        };
        if self.our_hand > 0 {
            for to in points(empty) {
                add(NONE, to, self.ours);
            }
            return;
        }
        let flying = self.ours.count_ones() == 3;
        for from in points(self.ours) {
            let reach = if flying {
                empty
            } else {
                empty & NEIGHBORS[from]
            };
            for to in points(reach) {
                add(from as u8, to, self.ours & !(1 << from));
            }
        }
    }

    fn worth(&self) -> i32 {
        let empty = ALL_POINTS & !(self.ours | self.theirs);
        side_worth(self.ours, self.theirs, empty, self.our_hand)
            - side_worth(self.theirs, self.ours, empty, self.their_hand)
            + TO_MOVE
    }
}

fn side_worth(ours: u32, theirs: u32, empty: u32, hand: u8) -> i32 {
    let mut worth = PIECE * (ours.count_ones() as i32 + i32::from(hand));
    for (&line, &beside) in LINES.iter().zip(&BESIDE_LINE) {
        match (ours & line).count_ones() {
            3 => {
                worth += LINE;
                if hand == 0 && beside & empty != 0 {
                    worth += LINE_CAN_OPEN;
                }
            }
            2 if theirs & line == 0 => {
                worth += TWO_OF_LINE;
                let gap = (line & !ours).trailing_zeros() as usize;
                if hand > 0 || ours & !line & NEIGHBORS[gap] != 0 {
                    worth += LINE_CAN_CLOSE;
                }
            }
            _ => {}
        }
    }
    for point in points(ours) {
        let open = (NEIGHBORS[point] & empty).count_ones() as i32;
        worth += NEIGHBOR * NEIGHBORS[point].count_ones() as i32;
        worth += if open == 0 {
            NO_OPEN_NEIGHBOR
        } else {
            OPEN_NEIGHBOR * open
        };
    }
    worth
}

/// Tells positions apart, for `MorrisGame::seen`.
pub(super) fn position_key(game: &MorrisGame) -> u64 {
    Position::of(game).key()
}

/// The best move after looking at up to `limit` positions. Chance decides
/// between moves that look equally good.
pub(super) fn best_move<R: Rng>(game: &MorrisGame, limit: u32, rng: &mut R) -> Option<MorrisMove> {
    let position = Position::of(game);
    let mut choices: Vec<Choice> = if game.must_capture {
        points(takeable(position.theirs))
            .map(|piece| Choice {
                mv: MorrisMove::Capture(piece),
                next: position.after_taking(piece),
                score: 0,
            })
            .collect()
    } else {
        let mut turns = Vec::new();
        position.turns(&mut turns);
        turns
            .into_iter()
            .map(|turn| Choice {
                mv: turn.first_move(),
                next: position.after(turn),
                score: 0,
            })
            .collect()
    };
    choices.shuffle(rng);
    Search::new(limit, &game.seen).rank(&mut choices);
    choices.first().map(|choice| choice.mv)
}

struct Choice {
    mv: MorrisMove,
    next: Position,
    score: i32,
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
    turns_ahead: i8,
    bound: Bound,
    best: Turn,
}

struct Search {
    memory: Vec<Memory>,
    looked_at: u32,
    limit: u32,
    /// The first round always finishes, so that every move has been looked at once.
    first_round: bool,
    out_of_looks: bool,
    /// Positions of the game so far, then of the line being searched
    seen: Vec<u64>,
    /// How often each quiet move refuted another, to try it earlier next time
    refuted: [[i32; 24]; 25],
    /// Lists to fill again instead of making new ones
    turns: Vec<Vec<Turn>>,
}

impl Search {
    fn new(limit: u32, seen: &[u64]) -> Self {
        let slots = (limit as usize).next_power_of_two().clamp(1 << 8, 1 << 17);
        Self {
            memory: vec![Memory::default(); slots],
            looked_at: 0,
            limit,
            first_round: true,
            out_of_looks: false,
            seen: seen.to_vec(),
            refuted: [[0; 24]; 25],
            turns: Vec::new(),
        }
    }

    fn slot(&self, key: u64) -> usize {
        let spread = key.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (spread >> (64 - self.memory.len().trailing_zeros())) as usize
    }

    /// Put the best choice first.
    fn rank(&mut self, choices: &mut [Choice]) {
        if choices.len() < 2 {
            return;
        }
        for turns_ahead in 0..MAX_TURNS {
            self.first_round = turns_ahead == 0;
            let (mut best, mut best_at) = (-WIN * 2, 0);
            let mut scores = Vec::with_capacity(choices.len());
            for (i, choice) in choices.iter().enumerate() {
                // First ask only whether it beats the best so far, which is quick.
                let better =
                    i == 0 || -self.search(choice.next, turns_ahead, -best - 1, -best, 1) > best;
                let score = if better {
                    -self.search(choice.next, turns_ahead, -WIN * 2, -best, 1)
                } else {
                    -WIN * 2
                };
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
                choice.score = score;
            }
            choices.sort_by_key(|choice| -choice.score);
            if best.abs() > DECIDED {
                return;
            }
        }
    }

    /// The score of a position for the side to move, `ply` turns after the real one.
    fn search(
        &mut self,
        position: Position,
        turns_ahead: i32,
        mut alpha: i32,
        beta: i32,
        ply: i32,
    ) -> i32 {
        self.looked_at += 1;
        if self.looked_at > self.limit && !self.first_round {
            self.out_of_looks = true;
            return 0;
        }
        if !position.placing() && position.ours.count_ones() < 3 {
            return ply - WIN;
        }
        let key = position.key();
        // Going around in circles gets nobody anywhere. A game that is still
        // placing pieces can't repeat.
        if !position.placing() && self.seen.contains(&key) {
            return 0;
        }

        let slot = self.slot(key);
        let memory = self.memory[slot];
        let known = memory.key == key && memory.bound != Bound::Unset;
        if known && i32::from(memory.turns_ahead) >= turns_ahead {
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

        let mut turns = self.turns.pop().unwrap_or_default();
        position.turns(&mut turns);
        let score = if turns.is_empty() {
            ply - WIN
        } else if turns_ahead <= 0 {
            self.follow_captures(position, &mut turns, turns_ahead, alpha, beta, ply)
        } else {
            let before = known.then_some(memory.best);
            turns.sort_by_cached_key(|&turn| {
                -if Some(turn) == before {
                    i32::MAX
                } else if turn.taken != NONE {
                    i32::MAX / 2
                } else {
                    self.refuted[turn.from as usize][turn.to as usize]
                }
            });
            let start = alpha;
            let (mut best, mut best_turn) = (-WIN * 2, turns[0]);
            self.seen.push(key);
            for (i, &turn) in turns.iter().enumerate() {
                let next = position.after(turn);
                let mut score = alpha;
                if i > 0 {
                    score = -self.search(next, turns_ahead - 1, -alpha - 1, -alpha, ply + 1);
                }
                if i == 0 || (score > alpha && score < beta) {
                    score = -self.search(next, turns_ahead - 1, -beta, -alpha, ply + 1);
                }
                if self.out_of_looks {
                    break;
                }
                if score > best {
                    (best, best_turn) = (score, turn);
                }
                alpha = alpha.max(score);
                if alpha >= beta {
                    if turn.taken == NONE {
                        self.refuted[turn.from as usize][turn.to as usize] +=
                            turns_ahead * turns_ahead;
                    }
                    break;
                }
            }
            self.seen.pop();
            if !self.out_of_looks {
                self.memory[slot] = Memory {
                    key,
                    // Count the turns to a win from here, not from the real position.
                    score: match best {
                        win if win > DECIDED => win + ply,
                        loss if loss < -DECIDED => loss - ply,
                        score => score,
                    },
                    turns_ahead: turns_ahead as i8,
                    bound: if best >= beta {
                        Bound::AtLeast
                    } else if best <= start {
                        Bound::AtMost
                    } else {
                        Bound::Exact
                    },
                    best: best_turn,
                };
            }
            best
        };
        self.turns.push(turns);
        score
    }

    /// Past the end of the search, only follow turns that take a piece, so that
    /// it never stops right before one.
    fn follow_captures(
        &mut self,
        position: Position,
        turns: &mut Vec<Turn>,
        turns_ahead: i32,
        mut alpha: i32,
        beta: i32,
        ply: i32,
    ) -> i32 {
        let mut best = position.worth();
        if turns_ahead <= -CAPTURES_AHEAD || self.looked_at >= self.limit {
            return best;
        }
        turns.retain(|turn| turn.taken != NONE);
        for &turn in turns.iter() {
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
            let next = position.after(turn);
            best = best.max(-self.search(next, turns_ahead - 1, -beta, -alpha, ply + 1));
            if self.out_of_looks {
                break;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::super::logic::{apply_move, get_legal_moves};
    use super::super::{MorrisDifficulty, MorrisPhase};
    use super::*;
    use rand::{RngExt, SeedableRng};
    use rand_chacha::ChaCha8Rng;

    /// Every position one full turn later, by the rules of the real game.
    fn by_the_rules(game: &MorrisGame) -> Vec<u64> {
        let mut after = Vec::new();
        for mv in get_legal_moves(game) {
            let mut next = game.clone();
            apply_move(&mut next, mv);
            if next.must_capture {
                for mv in get_legal_moves(&next) {
                    let mut taken = next.clone();
                    apply_move(&mut taken, mv);
                    after.push(position_key(&taken));
                }
            } else {
                after.push(position_key(&next));
            }
        }
        after.sort_unstable();
        after
    }

    #[test]
    fn knows_every_turn_the_rules_allow() {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let (mut captures, mut flights, mut finished) = (0, 0, 0);
        for _ in 0..60 {
            let mut game = MorrisGame::new(MorrisDifficulty::Novice);
            for _ in 0..200 {
                if game.game_result.is_some() {
                    finished += 1;
                    break;
                }
                if !game.must_capture {
                    let position = Position::of(&game);
                    let mut turns = Vec::new();
                    position.turns(&mut turns);
                    let mut found: Vec<u64> = turns
                        .iter()
                        .map(|&turn| position.after(turn).key())
                        .collect();
                    found.sort_unstable();
                    assert_eq!(found, by_the_rules(&game));
                    flights += u32::from(game.can_fly(game.current_player));
                }
                captures += u32::from(game.must_capture);
                let moves = get_legal_moves(&game);
                apply_move(&mut game, moves[rng.random_range(0..moves.len())]);
            }
        }
        assert!(captures > 100 && flights > 20 && finished > 20);
    }

    #[test]
    fn a_lead_is_not_wasted_by_going_in_circles() {
        // Six pieces against four, and no line to fill or block right away.
        let mut game = MorrisGame::new(MorrisDifficulty::Master);
        for (points, player) in [
            (&[0, 4, 9, 13, 20, 22][..], Player::Ai),
            (&[3, 7, 16, 23][..], Player::Human),
        ] {
            for &point in points {
                game.board[point] = Some(player);
            }
        }
        game.pieces_to_place = (0, 0);
        game.pieces_on_board = (4, 6);
        game.phase = MorrisPhase::Moving;
        game.current_player = Player::Ai;

        // Each position it moves to counts as seen before. It keeps finding another.
        let mut played = Vec::new();
        for seed in 0..5 {
            let mv = best_move(&game, 2_000, &mut ChaCha8Rng::seed_from_u64(seed)).unwrap();
            assert!(!played.contains(&mv), "{mv:?} again after {played:?}");
            played.push(mv);
            let mut next = game.clone();
            next.seen.clear();
            apply_move(&mut next, mv);
            game.seen.extend(next.seen);
        }
    }
}
