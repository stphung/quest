//! Character attributes, stats, and persistence.

pub mod attributes;
pub mod calculation;
pub mod combat_bonuses;
pub mod creation;
pub mod delete;
#[allow(unused_imports)] // two of its imports are only for its tests
pub mod derived_stats;
pub mod input;
pub mod manager;
pub mod multipliers;
pub mod name_validation;
pub mod persistence;
pub mod prestige;
pub mod prestige_actions;
pub mod rename;
pub mod select;
pub mod tiers;

pub use attributes::*;
pub use derived_stats::*;
#[allow(unused_imports)] // for tests and mkstate
pub use manager::CharacterManager;
#[allow(unused_imports)] // for the library
pub use prestige::PrestigeTier;
