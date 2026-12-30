## 1. Same opponent, faster board

- [x] 1.1 Go: play the random games on a board that tracks groups and their free points. Check it against the rules, and check 24 replies recorded from the old code.
- [x] 1.2 Chess: search on bit sets. Check every move and score against a plain search on the `chess-engine` board.

## 2. New Morris and Gomoku searches

- [x] 2.1 Morris: count placing or moving and taking as one turn, stop at a set number of positions, and remember positions to avoid circles.
- [x] 2.2 Gomoku: keep counts for all 572 possible fives, and look for wins by one four after another.
- [x] 2.3 Give each tier one row of dials, and set it to play about as well as before.
- [x] 2.4 Add a check that plays the tiers against each other and prints P50, P90, P99 and the slowest move.

## 3. Verify

- [x] 3.1 Play Morris and Gomoku in the real game with `drive-game`.
- [x] 3.2 Run `cargo test challenges`, `cargo test snapshot_all_minigames` and `cargo test input::replay_tests`.
- [x] 3.3 Run every step of `make check`. With clippy 1.95 its clippy step stops at a line in `src/input/deep_input.rs` that this change does not touch, so run that step with `-A clippy::collapsible_match`.
