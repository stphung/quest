//! The computer's chess search, on a board built for speed.
//!
//! The `chess-engine` crate copies its whole board and collects lists for every
//! move it checks. This one keeps a set of squares per piece in one 64-bit number,
//! and gets the same scores from the crate's own piece values. The tests compare
//! its choice with a plain search on the crate's board.

use super::rules::captures_first;
use chess_engine::{Board, BoardBuilder, Color, Evaluate, Move, Piece, Position};
use std::sync::OnceLock;

/// A checkmate, far above any material. Each move before it takes off 1.
const MATE: i32 = 1_000_000;

const PAWN: usize = 0;
const KNIGHT: usize = 1;
const BISHOP: usize = 2;
const ROOK: usize = 3;
const QUEEN: usize = 4;
const KING: usize = 5;

/// White's king side, White's queen side, then Black's two.
const CORNERS: [usize; 4] = [7, 0, 63, 56];

/// The best move for the side to move, looking `depth` moves past its own.
///
/// Use this instead of the crate's `get_best_next_move()`. With no legal move
/// left, that one scores a stalemate as a won game, and a mate in three the same
/// as a mate now, so it gives away won endings and never gets around to mating.
pub fn best_move(board: &Board, depth: i32) -> Move {
    let mut best = Move::Resign;
    let mut best_score = -MATE * 2;
    for m in captures_first(board) {
        let next = Squares::new(&board.apply_eval_move(m));
        let score = -search(&next, depth, -MATE * 2, -best_score, 1);
        if score > best_score {
            best_score = score;
            best = m;
        }
    }
    best
}

/// Alpha-beta search. The score is from the view of the side to move, and `ply`
/// counts the moves already made.
fn search(board: &Squares, depth: i32, mut alpha: i32, beta: i32, ply: i32) -> i32 {
    if depth == 0 {
        return board.score();
    }
    if board.too_few_pieces(0) && board.too_few_pieces(1) {
        return 0;
    }

    let none = -MATE * 2;
    let mut best = none;
    let mut steps = board.steps();
    for i in 0..steps.len {
        let step = steps.take_next(i);
        let next = board.play(step);
        // The score of the last move is known at once. Only look whether it is
        // legal if it would count.
        if depth == 1 && -next.score() <= best {
            continue;
        }
        if next.attacked(next.king(board.side), next.side) {
            continue;
        }
        let score = -search(&next, depth - 1, -beta, -alpha, ply + 1);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }

    if best == none {
        return if board.attacked(board.king(board.side), 1 - board.side) {
            ply - MATE
        } else {
            0
        };
    }
    best
}

/// One move. `order` is higher for moves to try first.
#[derive(Clone, Copy, Default)]
struct Step {
    from: u8,
    to: u8,
    order: i16,
}

/// The moves of one position, which may still leave the own king in check.
struct Steps {
    list: [Step; 224],
    len: usize,
}

impl Steps {
    /// Bring the most promising of the moves from `i` on to the front.
    fn take_next(&mut self, i: usize) -> Step {
        let rest = &mut self.list[i..self.len];
        let mut first = 0;
        for j in 1..rest.len() {
            if rest[j].order > rest[first].order {
                first = j;
            }
        }
        rest.swap(0, first);
        rest[0]
    }
}

/// A position. Square 0 is a1, 7 is h1 and 63 is h8. White is side 0.
#[derive(Clone, Copy)]
struct Squares {
    pieces: [u64; 6],
    sides: [u64; 2],
    side: usize,
    /// The square behind a pawn that just moved two squares
    en_passant: Option<u8>,
    /// Who may still castle where, in the order of `CORNERS`
    castling: [bool; 4],
    /// White's lead in half points of the crate's scale, which has halves
    lead: i32,
}

impl Squares {
    fn new(board: &Board) -> Self {
        let mut squares = Self {
            pieces: [0; 6],
            sides: [0; 2],
            side: side_of(board.get_turn_color()),
            en_passant: board
                .get_en_passant()
                .map(|p| (p.get_row() * 8 + p.get_col()) as u8),
            castling: castling_rights(board),
            lead: 0,
        };
        for square in 0..64 {
            let position = Position::new(square as i32 / 8, square as i32 % 8);
            if let Some(piece) = board.get_piece(position) {
                let kind = match piece {
                    Piece::Pawn(..) => PAWN,
                    Piece::Knight(..) => KNIGHT,
                    Piece::Bishop(..) => BISHOP,
                    Piece::Rook(..) => ROOK,
                    Piece::Queen(..) => QUEEN,
                    Piece::King(..) => KING,
                };
                squares.toggle(side_of(piece.get_color()), kind, square);
            }
        }
        squares
    }

    fn score(&self) -> i32 {
        if self.side == 0 {
            self.lead
        } else {
            -self.lead
        }
    }

    fn king(&self, side: usize) -> usize {
        (self.pieces[KING] & self.sides[side]).trailing_zeros() as usize
    }

    fn kind_at(&self, square: usize) -> Option<usize> {
        let bit = 1 << square;
        if (self.sides[0] | self.sides[1]) & bit == 0 {
            return None;
        }
        (0..6).find(|&kind| self.pieces[kind] & bit != 0)
    }

    /// Put a piece down, or take it off if it is there.
    fn toggle(&mut self, side: usize, kind: usize, square: usize) {
        let bit = 1 << square;
        self.pieces[kind] ^= bit;
        self.sides[side] ^= bit;
        let worth = tables().worth[side][kind][square];
        self.lead += if self.sides[side] & bit != 0 {
            worth
        } else {
            -worth
        };
    }

    /// A king, alone or with one or two knights or one or two bishops
    fn too_few_pieces(&self, side: usize) -> bool {
        let all = self.sides[side];
        let count = all.count_ones();
        count == 1
            || (count <= 3
                && [KNIGHT, BISHOP]
                    .iter()
                    .any(|&kind| (self.pieces[kind] & all).count_ones() == count - 1))
    }

    /// Can `by` take a piece on `square`?
    fn attacked(&self, square: usize, by: usize) -> bool {
        let t = tables();
        let them = self.sides[by];
        let (rooks, bishops) = (
            (self.pieces[ROOK] | self.pieces[QUEEN]) & them,
            (self.pieces[BISHOP] | self.pieces[QUEEN]) & them,
        );
        // A pawn attacks this square from where one of ours here would attack.
        t.pawn[1 - by][square] & self.pieces[PAWN] & them != 0
            || t.knight[square] & self.pieces[KNIGHT] & them != 0
            || t.king[square] & self.pieces[KING] & them != 0
            || (t.lines[0][square] & rooks != 0 && self.slide(square, 0) & rooks != 0)
            || (t.lines[1][square] & bishops != 0 && self.slide(square, 1) & bishops != 0)
    }

    /// Squares a rook (0) or bishop (1) on `square` reaches, with the first piece in its way.
    fn slide(&self, square: usize, shape: usize) -> u64 {
        let occupied = self.sides[0] | self.sides[1];
        let rays = &tables().rays[square];
        let mut reach = 0;
        // Rays 0 to 3 go up the board, 4 to 7 down. Odd ones are diagonal.
        for direction in [shape, shape + 2] {
            let ray = rays[direction];
            let blocker = (ray & occupied) | (1 << 63);
            reach |= ray & !tables().rays[blocker.trailing_zeros() as usize][direction];
        }
        for direction in [shape + 4, shape + 6] {
            let ray = rays[direction];
            let blocker = (ray & occupied) | 1;
            reach |= ray & !tables().rays[63 - blocker.leading_zeros() as usize][direction];
        }
        reach
    }

    fn steps(&self) -> Steps {
        let t = tables();
        let mut steps = Steps {
            list: [Step::default(); 224],
            len: 0,
        };
        let (us, them) = (self.sides[self.side], self.sides[1 - self.side]);
        let empty = !(us | them);

        let mut movers = us;
        while movers != 0 {
            let from = movers.trailing_zeros() as usize;
            movers &= movers - 1;
            let kind = self.kind_at(from).expect("a piece stands here");
            let to = match kind {
                PAWN => {
                    let forward = |bits: u64| if self.side == 0 { bits << 8 } else { bits >> 8 };
                    let one = forward(1 << from) & empty;
                    let home = if self.side == 0 { 1 } else { 6 };
                    let two = if from / 8 == home {
                        forward(one) & empty
                    } else {
                        0
                    };
                    let behind = self.en_passant.map_or(0, |square| 1 << square);
                    one | two | (t.pawn[self.side][from] & (them | behind))
                }
                KNIGHT => t.knight[from] & !us,
                BISHOP => self.slide(from, 1) & !us,
                ROOK => self.slide(from, 0) & !us,
                QUEEN => (self.slide(from, 0) | self.slide(from, 1)) & !us,
                _ => (t.king[from] & !us) | self.castling_squares(from),
            };
            self.add(&mut steps, from, kind, to);
        }
        steps
    }

    fn add(&self, steps: &mut Steps, from: usize, kind: usize, mut to: u64) {
        while to != 0 {
            let square = to.trailing_zeros() as usize;
            to &= to - 1;
            let order = self
                .kind_at(square)
                .map_or(0, |taken| 8 * (taken as i16 + 1) - kind as i16);
            steps.list[steps.len] = Step {
                from: from as u8,
                to: square as u8,
                order,
            };
            steps.len += 1;
        }
    }

    fn castling_squares(&self, king: usize) -> u64 {
        let occupied = self.sides[0] | self.sides[1];
        let rooks = self.pieces[ROOK] & self.sides[self.side];
        let enemy = 1 - self.side;
        let mut to = 0;
        for (wing, step) in [(0, 1), (1, -1)] {
            let index = self.side * 2 + wing;
            if !self.castling[index] {
                continue; // the king may be anywhere
            }
            let corner = CORNERS[index];
            let between = if wing == 0 {
                0b11 << (king + 1)
            } else {
                0b111 << (corner + 1)
            };
            if rooks >> corner & 1 == 1
                && occupied & between == 0
                && !(0..3).any(|i| self.attacked(king.wrapping_add_signed(step * i), enemy))
            {
                to |= 1 << king.wrapping_add_signed(step * 2);
            }
        }
        to
    }

    fn play(&self, step: Step) -> Self {
        let (from, to) = (step.from as usize, step.to as usize);
        let (us, them) = (self.side, 1 - self.side);
        let kind = self.kind_at(from).expect("a piece moves");
        let mut next = *self;
        next.en_passant = None;
        next.side = them;

        if let Some(taken) = self.kind_at(to) {
            next.toggle(them, taken, to);
        }
        next.toggle(us, kind, from);
        let last_row = !(8..56).contains(&to);
        next.toggle(
            us,
            if kind == PAWN && last_row {
                QUEEN
            } else {
                kind
            },
            to,
        );

        match kind {
            PAWN if self.en_passant == Some(step.to) => {
                next.toggle(them, PAWN, if us == 0 { to - 8 } else { to + 8 });
            }
            PAWN if from.abs_diff(to) == 16 => {
                next.en_passant = Some(((from + to) / 2) as u8);
            }
            // The crate lets go of a wing when a rook leaves either corner of it.
            ROOK if from == 7 || from == 63 => next.castling[us * 2] = false,
            ROOK if from == 0 || from == 56 => next.castling[us * 2 + 1] = false,
            KING => {
                if from.abs_diff(to) == 2 {
                    let wing = usize::from(to < from);
                    next.toggle(us, ROOK, CORNERS[us * 2 + wing]);
                    next.toggle(us, ROOK, (from + to) / 2);
                }
                next.castling[us * 2] = false;
                next.castling[us * 2 + 1] = false;
            }
            _ => {}
        }
        next
    }
}

fn side_of(color: Color) -> usize {
    usize::from(color == Color::Black)
}

/// The crate doesn't tell who may still castle. A right is there if taking it
/// away makes a different board.
fn castling_rights(board: &Board) -> [bool; 4] {
    let without = |change: fn(BoardBuilder, Color) -> BoardBuilder, color| {
        let king_home = board
            .get_king_pos(color)
            .is_some_and(|king| king == Position::king_pos(color));
        king_home && change(BoardBuilder::from(*board), color).build() != *board
    };
    [
        without(BoardBuilder::disable_kingside_castle, Color::White),
        without(BoardBuilder::disable_queenside_castle, Color::White),
        without(BoardBuilder::disable_kingside_castle, Color::Black),
        without(BoardBuilder::disable_queenside_castle, Color::Black),
    ]
}

struct Tables {
    /// What each piece on each square adds to White's lead: twice the crate's value,
    /// and below zero for Black. By side and kind.
    worth: [[[i32; 64]; 6]; 2],
    /// Squares a pawn of each side attacks
    pawn: [[u64; 64]; 2],
    knight: [u64; 64],
    king: [u64; 64],
    /// The squares from each square to the edge, in eight directions
    rays: [[u64; 8]; 64],
    /// All squares in line with each square: straight, then diagonal
    lines: [[u64; 64]; 2],
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut t = Tables {
            worth: [[[0; 64]; 6]; 2],
            pawn: [[0; 64]; 2],
            knight: [0; 64],
            king: [0; 64],
            rays: [[0; 8]; 64],
            lines: [[0; 64]; 2],
        };
        // Up, up-right, right... in the order `slide()` expects
        const RAYS: [(i32, i32); 8] = [
            (0, 1),
            (1, 1),
            (1, 0),
            (1, -1),
            (0, -1),
            (-1, -1),
            (-1, 0),
            (-1, 1),
        ];
        const JUMPS: [(i32, i32); 8] = [
            (1, 2),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ];
        for square in 0..64 {
            let (row, col) = (square as i32 / 8, square as i32 % 8);
            let bit = |(up, right): (i32, i32), steps: i32| {
                let (r, c) = (row + up * steps, col + right * steps);
                if (0..8).contains(&r) && (0..8).contains(&c) {
                    1u64 << (r * 8 + c)
                } else {
                    0
                }
            };
            for (i, ray) in RAYS.into_iter().enumerate() {
                t.rays[square][i] = (1..8).fold(0, |all, steps| all | bit(ray, steps));
                t.lines[i % 2][square] |= t.rays[square][i];
                t.king[square] |= bit(ray, 1);
            }
            for jump in JUMPS {
                t.knight[square] |= bit(jump, 1);
            }
            t.pawn[0][square] = bit((1, -1), 1) | bit((1, 1), 1);
            t.pawn[1][square] = bit((-1, -1), 1) | bit((-1, 1), 1);

            let at = Position::new(row, col);
            for (side, color) in [Color::White, Color::Black].into_iter().enumerate() {
                let kinds = [
                    Piece::Pawn(color, at),
                    Piece::Knight(color, at),
                    Piece::Bishop(color, at),
                    Piece::Rook(color, at),
                    Piece::Queen(color, at),
                    Piece::King(color, at),
                ];
                for (kind, piece) in kinds.iter().enumerate() {
                    // Both sides always have a king, so leave out its huge price.
                    let price = if kind == KING {
                        f64::from(piece.get_material_value() * 10)
                    } else {
                        0.0
                    };
                    t.worth[side][kind][square] =
                        ((piece.get_weighted_value() - price) * [2.0, -2.0][side]) as i32;
                }
            }
        }
        t
    })
}

#[cfg(test)]
mod tests {
    use super::super::rules::legal_moves;
    use super::super::rules::tests::board_from;
    use super::*;
    use rand::{RngExt, SeedableRng};
    use rand_chacha::ChaCha8Rng;

    /// The same search in its plainest form, on the crate's board.
    fn plain_search(board: &Board, depth: i32, mut alpha: f64, beta: f64, ply: i32) -> f64 {
        let color = board.get_turn_color();
        if depth == 0 {
            return board.value_for(color) * 2.0;
        }
        if board.has_insufficient_material(color) && board.has_insufficient_material(!color) {
            return 0.0;
        }
        let moves = captures_first(board);
        if moves.is_empty() {
            return if board.is_in_check(color) {
                f64::from(ply - MATE)
            } else {
                0.0
            };
        }
        let mut best = f64::NEG_INFINITY;
        for m in moves {
            let next = board.apply_eval_move(m);
            best = best.max(-plain_search(&next, depth - 1, -beta, -alpha, ply + 1));
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
        best
    }

    fn plain_best_move(board: &Board, depth: i32) -> Move {
        let mut best = (f64::NEG_INFINITY, Move::Resign);
        for m in captures_first(board) {
            let next = board.apply_eval_move(m);
            let score = -plain_search(&next, depth, f64::NEG_INFINITY, -best.0, 1);
            if score > best.0 {
                best = (score, m);
            }
        }
        best.1
    }

    /// White's lead after every legal move, by the crate and by this module
    fn outcomes(board: &Board) -> (Vec<i32>, Vec<i32>) {
        let mut plain: Vec<i32> = legal_moves(board)
            .into_iter()
            .map(|m| (board.apply_eval_move(m).value_for(Color::White) * 2.0) as i32)
            .collect();
        let squares = Squares::new(board);
        let mut steps = squares.steps();
        let mut fast: Vec<i32> = (0..steps.len)
            .map(|i| squares.play(steps.take_next(i)))
            .filter(|next| !next.attacked(next.king(squares.side), next.side))
            .map(|next| next.lead)
            .collect();
        plain.sort_unstable();
        fast.sort_unstable();
        (plain, fast)
    }

    #[test]
    fn plays_exactly_like_the_plain_search() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        let mut positions = 0;
        for game in 0..30 {
            let mut board = Board::default();
            for turn in 0..120 {
                let moves = legal_moves(&board);
                if moves.is_empty() {
                    break;
                }
                let (plain, fast) = outcomes(&board);
                assert_eq!(plain, fast, "{board}");
                if turn % 12 == game % 12 {
                    for depth in 1..=2 {
                        let expected = plain_best_move(&board, depth);
                        assert_eq!(best_move(&board, depth), expected, "{board}");
                    }
                    positions += 1;
                }
                board = board.apply_eval_move(moves[rng.random_range(0..moves.len())]);
            }
        }
        assert!(positions > 200);
    }

    #[test]
    fn castles_exactly_when_the_rules_allow_it() {
        // Rooks that attack each other, so rights, checks and captures all matter.
        let board = board_from([
            "r...k..r", "p.ppqpb.", "bn..pnp.", "...PN...", ".p..P...", "..N..Q.p", "PPPBBPPP",
            "R...K..R",
        ]);
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        let mut castled = 0;
        for _ in 0..60 {
            let mut board = board;
            for _ in 0..12 {
                let moves = legal_moves(&board);
                if moves.is_empty() {
                    break;
                }
                let (plain, fast) = outcomes(&board);
                assert_eq!(plain, fast, "{board}");
                let m = moves[rng.random_range(0..moves.len())];
                castled += u32::from(matches!(m, Move::KingSideCastle | Move::QueenSideCastle));
                board = board.apply_eval_move(m);
            }
        }
        assert!(castled > 10);
    }

    fn black_replies(board: &Board, m: Move) -> (bool, bool) {
        let next = board.apply_eval_move(m);
        (
            legal_moves(&next).is_empty(),
            next.is_in_check(Color::Black),
        )
    }

    #[test]
    fn test_a_won_ending_is_never_given_away_as_stalemate() {
        // Qb7 mates. Qb6 leaves the lone king no move and no check, which the
        // crate's own search takes for a win too.
        let board = board_from([
            "k.......", "........", "..K.....", ".Q......", "........", "........", "........",
            "........",
        ]);
        let stalemate = Move::Piece(Position::new(4, 1), Position::new(5, 1));
        assert_eq!(black_replies(&board, stalemate), (true, false));
        for depth in 1..=3 {
            let reply = best_move(&board, depth);
            assert_eq!(black_replies(&board, reply), (true, true), "{reply:?}");
        }
    }

    #[test]
    fn test_stalemate_scores_as_a_draw_and_checkmate_as_a_loss() {
        let stalemate = board_from([
            "k.......", "........", ".QK.....", "........", "........", "........", "........",
            "........",
        ])
        .set_turn(Color::Black);
        let checkmate = board_from([
            "k.......", ".Q......", "..K.....", "........", "........", "........", "........",
            "........",
        ])
        .set_turn(Color::Black);
        assert!(legal_moves(&stalemate).is_empty() && legal_moves(&checkmate).is_empty());

        let score = |board| search(&Squares::new(board), 1, -MATE, MATE, 1);
        assert_eq!(score(&stalemate), 0);
        assert_eq!(score(&checkmate), 1 - MATE);
    }
}
