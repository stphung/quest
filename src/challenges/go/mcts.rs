//! Monte Carlo Tree Search AI for Go.

use super::board::{point, to_move, Board, Point, PASS};
use super::types::{GoGame, GoMove, Stone, BOARD_SIZE};
use rand::{Rng, RngExt};
use std::sync::{Arc, OnceLock};

/// UCT exploration constant
const UCT_C: f64 = 1.4;

/// Maximum moves in a simulation before scoring
const MAX_SIMULATION_MOVES: u32 = 120;

/// MCTS tree node
struct MctsNode {
    /// Move that led to this node. The root's is never read.
    move_taken: Point,
    /// Parent node index
    parent: Option<usize>,
    /// Child node indices
    children: Vec<u32>,
    /// Number of visits
    visits: u32,
    /// Number of wins (from perspective of player who made the move)
    wins: f32,
    /// Moves not yet expanded
    untried_moves: Vec<Point>,
    /// Player who just moved (to reach this state)
    player_just_moved: Stone,
}

impl MctsNode {
    /// A node for `board`, right after `move_taken`.
    fn new(parent: Option<usize>, move_taken: Point, board: &Board) -> Self {
        Self {
            move_taken,
            parent,
            children: Vec::new(),
            visits: 0,
            wins: 0.0,
            untried_moves: board.legal_moves(),
            player_just_moved: board.to_play().opponent(),
        }
    }

    fn uct_value(&self, parent_log_visits: f64) -> f64 {
        if self.visits == 0 {
            return f64::INFINITY;
        }
        let exploitation = self.wins as f64 / self.visits as f64;
        let exploration = UCT_C * (parent_log_visits / self.visits as f64).sqrt();
        exploitation + exploration
    }
}

/// Run MCTS and return the best move.
#[allow(dead_code)] // Synchronous library API. The game uses start_search.
pub fn mcts_best_move<R: Rng>(game: &GoGame, rng: &mut R) -> GoMove {
    mcts_best_move_with_limit(game, rng, game.difficulty.simulation_count())
}

/// Run MCTS with a custom simulation limit.
/// Useful for tests that only need to verify move legality without full simulation count.
#[allow(dead_code)] // Synchronous library API.
pub fn mcts_best_move_with_limit<R: Rng>(game: &GoGame, rng: &mut R, simulations: u32) -> GoMove {
    search(game, rng, simulations, || false).expect("uninterrupted search")
}

/// The worker owns a snapshot without a reply slot. Dropping the live turn
/// leaves the worker as the only owner, so it stops between simulations.
pub(super) fn start_search<R: Rng>(game: &GoGame, rng: &mut R) -> Option<Arc<OnceLock<GoMove>>> {
    use rand::SeedableRng;

    let position = game.clone();
    let mut search_rng = rand_chacha::ChaCha8Rng::from_rng(rng);
    let simulations = game.difficulty.simulation_count();
    let reply = Arc::new(OnceLock::new());
    let worker = Arc::clone(&reply);
    std::thread::Builder::new()
        .name("go-search".into())
        .spawn(move || {
            if let Some(mv) = search(&position, &mut search_rng, simulations, || {
                Arc::strong_count(&worker) == 1
            }) {
                let _ = worker.set(mv);
            }
        })
        .ok()?;
    Some(reply)
}

fn search<R: Rng>(
    game: &GoGame,
    rng: &mut R,
    simulations: u32,
    mut cancelled: impl FnMut() -> bool,
) -> Option<GoMove> {
    let start = Board::new(game);
    let mut nodes: Vec<MctsNode> = Vec::with_capacity(simulations as usize + 1);
    nodes.push(MctsNode::new(None, PASS, &start));

    for _ in 0..simulations {
        if cancelled() {
            return None;
        }
        let mut board = start.clone();

        // Selection: traverse tree using UCT
        let mut node_idx = 0;
        while nodes[node_idx].untried_moves.is_empty() && !nodes[node_idx].children.is_empty() {
            node_idx = select_child(&nodes, node_idx);
            board.play(nodes[node_idx].move_taken);
        }

        // Expansion: add a new child if possible
        if !nodes[node_idx].untried_moves.is_empty() && !board.is_over() {
            let mv_idx = rng.random_range(0..nodes[node_idx].untried_moves.len());
            let mv = nodes[node_idx].untried_moves.swap_remove(mv_idx);
            board.play(mv);

            let child_idx = nodes.len();
            nodes.push(MctsNode::new(Some(node_idx), mv, &board));
            nodes[node_idx].children.push(child_idx as u32);
            node_idx = child_idx;
        }

        // Simulation: random playout
        let winner = simulate_random_game(&mut board, rng);

        // Backpropagation: update statistics
        backpropagate(&mut nodes, node_idx, winner);
    }

    // Select best move (most visits)
    Some(select_best_move(&nodes))
}

/// Select child with highest UCT value.
fn select_child(nodes: &[MctsNode], parent_idx: usize) -> usize {
    let parent_log_visits = (nodes[parent_idx].visits as f64).ln();
    nodes[parent_idx]
        .children
        .iter()
        .map(|&child| child as usize)
        .max_by(|&a, &b| {
            nodes[a]
                .uct_value(parent_log_visits)
                .total_cmp(&nodes[b].uct_value(parent_log_visits))
        })
        .unwrap_or(parent_idx)
}

/// Play random moves to the end of the game, or for `MAX_SIMULATION_MOVES`, and
/// return the winner.
fn simulate_random_game<R: Rng>(board: &mut Board, rng: &mut R) -> Option<Stone> {
    let mut moves_made = 0;
    while !board.is_over() && moves_made < MAX_SIMULATION_MOVES {
        let mv = random_move(board, rng);
        board.play(mv);
        moves_made += 1;
    }
    board.leader()
}

/// A random legal move, or a pass if there is none.
/// Tries random points instead of listing the legal moves first.
fn random_move<R: Rng>(board: &Board, rng: &mut R) -> Point {
    // Try up to 10 random positions, or fewer if board is mostly full
    for _ in 0..board.empty_points().min(10) {
        let row = rng.random_range(0..BOARD_SIZE);
        let col = rng.random_range(0..BOARD_SIZE);
        if board.is_legal(point(row, col)) {
            return point(row, col);
        }
    }

    // Fallback: linear scan for any legal move (rare case)
    for row in 0..BOARD_SIZE {
        for col in 0..BOARD_SIZE {
            if board.is_legal(point(row, col)) {
                return point(row, col);
            }
        }
    }

    PASS
}

/// Backpropagate result through the tree.
fn backpropagate(nodes: &mut [MctsNode], start_idx: usize, winner: Option<Stone>) {
    let mut node_idx = Some(start_idx);

    while let Some(idx) = node_idx {
        nodes[idx].visits += 1;

        // Add win if this node's player matches the winner
        if let Some(w) = winner {
            if nodes[idx].player_just_moved == w {
                nodes[idx].wins += 1.0;
            }
        } else {
            // Draw - half point
            nodes[idx].wins += 0.5;
        }

        node_idx = nodes[idx].parent;
    }
}

/// Select the best move (most visited child of root).
fn select_best_move(nodes: &[MctsNode]) -> GoMove {
    nodes[0]
        .children
        .iter()
        .max_by_key(|&&idx| nodes[idx as usize].visits)
        .map_or(GoMove::Pass, |&idx| to_move(nodes[idx as usize].move_taken))
}

#[cfg(test)]
mod tests {
    use super::super::types::GoDifficulty;
    use super::*;

    #[test]
    fn cancelling_between_simulations_discards_the_partial_search() {
        use rand::SeedableRng;
        let game = GoGame::new(GoDifficulty::Master);
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(42);
        let mut checks = 0;
        let result = search(&game, &mut rng, 5, || {
            checks += 1;
            checks == 2
        });
        assert_eq!(checks, 2);
        assert_eq!(result, None);
    }

    /// The replies of the search from before it had its own board. A faster board
    /// must not change what the computer plays.
    #[test]
    fn replies_match_the_search_on_the_rules_board() {
        use super::super::logic::make_move;
        use rand::SeedableRng;
        let mut game = GoGame::new(GoDifficulty::Novice);
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(7);
        let mut played = Vec::new();
        for _ in 0..24 {
            let mv = mcts_best_move_with_limit(&game, &mut rng, 60);
            let GoMove::Place(row, col) = mv else {
                panic!("no reason to pass yet")
            };
            played.push(format!("{}{}", (b'a' + col as u8) as char, row + 1));
            make_move(&mut game, mv);
        }
        assert_eq!(
            played.join(" "),
            "b7 h7 c8 b6 a1 i6 g2 i1 c6 h1 c7 a7 h2 d5 g9 a6 i4 f3 e9 f2 i9 d8 g3 b9"
        );
    }

    #[test]
    fn test_mcts_returns_move() {
        let game = GoGame::new(GoDifficulty::Novice);
        let mut rng = rand::rng();
        let mv = mcts_best_move_with_limit(&game, &mut rng, 15);
        // Should return some move (likely a placement, not pass on empty board)
        match mv {
            GoMove::Place(r, c) => {
                assert!(r < BOARD_SIZE);
                assert!(c < BOARD_SIZE);
            }
            GoMove::Pass => {} // Also valid
        }
    }

    #[test]
    fn test_mcts_avoids_obvious_suicide() {
        let mut game = GoGame::new(GoDifficulty::Novice);
        // Create a situation where (4,4) would be suicide for White
        game.board[3][4] = Some(Stone::Black);
        game.board[5][4] = Some(Stone::Black);
        game.board[4][3] = Some(Stone::Black);
        game.board[4][5] = Some(Stone::Black);
        game.current_player = Stone::White;

        let mut rng = rand::rng();
        let mv = mcts_best_move_with_limit(&game, &mut rng, 15);

        // Should not play at (4,4) - it's suicide
        assert_ne!(mv, GoMove::Place(4, 4));
    }

    #[test]
    fn test_uct_value() {
        let node = MctsNode {
            move_taken: point(4, 4),
            parent: Some(0),
            children: vec![],
            visits: 10,
            wins: 5.0,
            untried_moves: vec![],
            player_just_moved: Stone::Black,
        };

        let parent_log_visits = (100_f64).ln();
        let uct = node.uct_value(parent_log_visits);
        // Should be roughly 0.5 (exploitation) + exploration bonus
        assert!(uct > 0.5);
        assert!(uct < 2.0);
    }

    #[test]
    fn test_unvisited_node_has_infinite_uct() {
        let node = MctsNode {
            move_taken: point(4, 4),
            parent: Some(0),
            children: vec![],
            visits: 0,
            wins: 0.0,
            untried_moves: vec![],
            player_just_moved: Stone::Black,
        };

        let parent_log_visits = (100_f64).ln();
        assert!(node.uct_value(parent_log_visits).is_infinite());
    }
}
