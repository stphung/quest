//! Core game state and logic.

pub mod clock;
pub mod constants;
pub mod discoveries;
pub mod enemy_spawning;
#[allow(unused_imports)] // some re-exports are only for tests
pub mod game_logic;
#[allow(unused_imports)] // some re-exports are only for tests
pub mod game_state;
pub mod offline;
pub mod paths;
pub mod recent_drops;
pub mod save_file;
pub mod tick;
pub mod tick_stages;
pub mod tick_types;
pub mod ticker;
pub mod xp;

pub mod power_rating;

pub mod game_state_serde;
pub mod tick_context;

pub use constants::*;
pub use game_state::*;
#[allow(unused_imports)] // for the library and tests
pub use tick_types::{TickEvent, TickResult};
