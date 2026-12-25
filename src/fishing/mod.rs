//! Fishing system: types, generation, and logic.

pub mod discovery;
pub mod drops;
pub mod generation;
pub mod logic;
pub mod rank;
pub mod types;

#[allow(unused_imports)] // Only the integration tests take this from here
pub use discovery::*;
pub use generation::*;
pub use logic::*;
pub use rank::*;
pub use types::*;
