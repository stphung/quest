//! Legal chess moves, filling the holes in the `chess-engine` crate's own list.

use chess_engine::{Board, Evaluate, Move, Piece, Position};

/// Every legal move for the side to move.
///
/// Use this instead of `Board::get_legal_moves()`, and don't use the crate's
/// `play_move()`, `is_checkmate()`, or `is_stalemate()`, which build on that
/// list. It has three faults:
/// - A pawn with captures on both sides gets only the one toward the a-file.
/// - Queen-side castling is left out while king-side castling is possible.
/// - Queen-side castling may put the king in check.
pub fn legal_moves(board: &Board) -> Vec<Move> {
    let color = board.get_turn_color();
    let mut moves = board.get_legal_moves();

    for row in 0..8 {
        for col in 0..8 {
            let Some(Piece::Pawn(owner, from)) = board.get_piece(Position::new(row, col)) else {
                continue;
            };
            let ahead = from.pawn_up(owner);
            let (left, right) = (ahead.next_left(), ahead.next_right());
            if owner != color
                || !board.has_enemy_piece(left, color)
                || !board.has_enemy_piece(right, color)
            {
                continue;
            }
            let capture = Move::Piece(from, right);
            if !board.apply_eval_move(capture).is_in_check(color) {
                moves.push(capture);
            }
        }
    }

    moves.retain(|m| *m != Move::QueenSideCastle);
    let king_lands_on = Position::queen_pos(color).next_left();
    if board.can_queenside_castle(color) && !board.is_threatened(king_lands_on, color) {
        moves.push(Move::QueenSideCastle);
    }

    moves
}

/// `legal_moves()` with the biggest captures by the smallest pieces in front,
/// which lets a search skip far more of the rest.
pub(super) fn captures_first(board: &Board) -> Vec<Move> {
    let mut moves = legal_moves(board);
    moves.sort_by_cached_key(|m| {
        let Move::Piece(from, to) = *m else { return 0 };
        let Some(taken) = board.get_piece(to) else {
            return 0;
        };
        // A king counts as 99,999, so cap what the capturing piece can take off.
        let taker = board
            .get_piece(from)
            .map_or(0, |p| p.get_material_value().min(50));
        taker - 100 * taken.get_material_value()
    });
    moves
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use chess_engine::{BoardBuilder, Color};

    pub(in crate::challenges::chess) fn board_from(rows: [&str; 8]) -> Board {
        let mut builder = BoardBuilder::default();
        for (from_top, row) in rows.iter().enumerate() {
            for (col, symbol) in row.chars().enumerate() {
                let pos = Position::new(7 - from_top as i32, col as i32);
                let color = if symbol.is_uppercase() {
                    Color::White
                } else {
                    Color::Black
                };
                builder = match symbol.to_ascii_lowercase() {
                    'k' => builder.piece(Piece::King(color, pos)),
                    'q' => builder.piece(Piece::Queen(color, pos)),
                    'r' => builder.piece(Piece::Rook(color, pos)),
                    'b' => builder.piece(Piece::Bishop(color, pos)),
                    'n' => builder.piece(Piece::Knight(color, pos)),
                    'p' => builder.piece(Piece::Pawn(color, pos)),
                    _ => builder,
                };
            }
        }
        builder.enable_castling().build()
    }

    /// The number of ways to play `depth` moves from this board.
    fn count_lines(board: &Board, depth: u32) -> usize {
        let moves = legal_moves(board);
        if depth == 1 {
            return moves.len();
        }
        moves
            .into_iter()
            .map(|m| count_lines(&board.apply_eval_move(m), depth - 1))
            .sum()
    }

    /// "Kiwipete", a position that chess programs use to test their moves,
    /// with the published counts. It is full of pins, castling, en passant,
    /// and pawns that can capture on both sides.
    #[test]
    fn test_move_counts_match_the_published_ones() {
        let board = board_from([
            "r...k..r", "p.ppqpb.", "bn..pnp.", "...PN...", ".p..P...", "..N..Q.p", "PPPBBPPP",
            "R...K..R",
        ]);
        assert_eq!(count_lines(&board, 1), 48);
        assert_eq!(count_lines(&board, 2), 2_039);
        assert_eq!(count_lines(&board, 3), 97_862);
    }
}
