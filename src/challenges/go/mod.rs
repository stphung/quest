//! Go (Territory Control) minigame.

pub mod logic;
pub mod mcts;
pub mod types;

pub use logic::{apply_go_result, process_ai_thinking, process_input, GoInput};
pub use types::*;
