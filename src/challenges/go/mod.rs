//! Go (Territory Control) minigame.

mod board;
pub mod logic;
pub mod mcts;
pub mod types;

#[cfg(test)]
mod thinking_tests;

pub use logic::{apply_go_result, process_ai_thinking, process_input, GoInput};
pub use types::*;
