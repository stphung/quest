//! Modal notification queue for the achievement system.
//!
//! Manages the 500ms accumulation window that batches achievement notifications
//! before displaying them in a modal overlay.

use super::types::{AchievementId, Achievements};
use std::time::{Duration, Instant};

impl Achievements {
    /// Check if the achievement modal is ready to show.
    /// Returns true if there are queued achievements and 500ms has elapsed.
    pub fn is_modal_ready(&self) -> bool {
        self.is_modal_ready_at(Instant::now())
    }

    /// Check the batch at a specific instant relative to its first unlock.
    pub fn is_modal_ready_at(&self, now: Instant) -> bool {
        !self.modal_queue.is_empty()
            && self
                .accumulation_start
                .is_some_and(|start| now.duration_since(start) >= Duration::from_millis(500))
    }

    /// Take the modal queue for display (clears queue and resets timer).
    pub fn take_modal_queue(&mut self) -> Vec<AchievementId> {
        self.accumulation_start = None;
        std::mem::take(&mut self.modal_queue)
    }
}
