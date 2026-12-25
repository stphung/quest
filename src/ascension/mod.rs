//! Ascension system — per-character combat power multiplier gated by Deep layers and Loom patterns.

pub mod logic;
pub mod types;

pub use logic::{ascend, can_ascend, AscendResult};
pub use types::ascension_combat_multiplier;
