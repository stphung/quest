//! UI-agnostic input handling for character management screens.
//!
//! Each screen has its own sibling module with input enum, result enum, and process function.
//! This module re-exports them for the start screen.

pub use super::creation::{process_creation_input, CreationInput, CreationResult};
pub use super::delete::{process_delete_input, DeleteInput, DeleteResult};
pub use super::rename::{process_rename_input, RenameInput, RenameResult};
pub use super::select::{process_select_input, SelectInput, SelectResult};
