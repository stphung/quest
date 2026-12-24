//! Type definitions for the input handling module.

use crate::core::game_logic::OfflineReport;
use crate::items;
use std::time::{SystemTime, UNIX_EPOCH};

/// Haven confirmation dialog state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HavenConfirmation {
    None,
    Build,
    Forge,
}

/// Haven overlay state, shared between CharacterSelect and Game screens.
pub struct HavenUiState {
    pub showing: bool,
    pub selected_room: usize,
    pub confirmation: HavenConfirmation,
    opened_at_ms: Option<u128>,
}

impl HavenUiState {
    fn current_millis() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    }

    pub fn new() -> Self {
        Self {
            showing: false,
            selected_room: 0,
            confirmation: HavenConfirmation::None,
            opened_at_ms: None,
        }
    }

    pub fn open(&mut self) {
        self.showing = true;
        self.selected_room = 0;
        self.confirmation = HavenConfirmation::None;
        self.opened_at_ms = Some(Self::current_millis());
    }

    pub fn close(&mut self) {
        self.showing = false;
        self.confirmation = HavenConfirmation::None;
        self.opened_at_ms = None;
    }

    pub fn open_elapsed_ms(&self) -> Option<u128> {
        self.opened_at_ms
            .map(|start| Self::current_millis().saturating_sub(start))
    }
}

/// Game-screen overlay state. At most one is active at a time.
pub enum GameOverlay {
    None,
    HavenDiscovery,
    SoulforgeDiscovery,
    PrestigeConfirm,
    VaultSelection {
        selected_index: usize,
        selected_slots: Vec<items::EquipmentSlot>,
        confirm_pending: bool,
    },
    OfflineWelcome {
        report: OfflineReport,
    },
    Achievements {
        browser: crate::ui::achievement_browser_scene::AchievementBrowserState,
        title_browser: crate::ui::title_browser_scene::TitleBrowserState,
    },
    /// Achievement unlock celebration modal
    AchievementUnlocked {
        achievements: Vec<crate::achievements::AchievementId>,
    },
    /// Storm Leviathan encounter modal (fishing)
    LeviathanEncounter {
        encounter_number: u8,
        lure_consumed: bool,
    },
    /// Storm Leviathan catch-miss modal (appeared but wasn't caught)
    LeviathanCatchMiss {
        lure_consumed: bool,
    },
    /// Stormglass discovery celebration modal
    StormglassDiscovery,
    /// The Deep discovery celebration modal
    DeepDiscovery,
    /// Fracture region unlock celebration modal
    FractureRegionUnlock {
        region: crate::zones::FractureRegion,
    },
    /// Ascension confirmation dialog
    AscensionConfirm,
    /// Quit confirmation when pending challenges exist
    QuitConfirm,
    /// Fallback modal showing a URL when browser can't open
    BrowserLink {
        url: String,
    },
    /// Bug report overlay with game state summary
    BugReport {
        summary: String,
        clipboard_ready: bool,
        error: Option<String>,
    },
    /// Time Vault (save history browser)
    TimeVault {
        browser: Box<crate::ui::time_vault_scene::TimeVaultState>,
    },
    /// Loom of Worlds discovery celebration modal
    LoomDiscovery,
    /// Vessel signal discovery celebration modal (Zone 50 final boss)
    VesselDiscovery,
    /// The Vessel construction overlay ([V]); `confirm_pending` is the
    /// all-or-nothing launch confirmation modal
    Vessel {
        confirm_pending: bool,
    },
    /// Pattern milestone unlock celebration modal
    PatternMilestoneUnlock {
        milestone: crate::loom::PatternMilestone,
    },
}

/// Result of handling a game input event.
///
/// Variants are dispatched in priority order in the main game loop:
///
/// 1. **Chrono Surge** -- `dispatch_chrono_surge()` handles `StartChronoSurge`
/// 2. **Time Vault** -- `dispatch_time_vault_action()` handles `OpenTimeVault`,
///    `RefreshSaveHistoryCommits`, `RestoreSave`, `ForkSave`, `SwitchSaveBranch`,
///    `DeleteSaveBranch`
/// 3. **Cloud sync** -- `dispatch_cloud_action()` / `apply_cloud_resolve()` handle
///    `ValidateToken`, `ChangeRepo`, `LinkCloud`, `PushCloud`, `PullCloud`,
///    `UnlinkCloud`, `ResolveConflict`, `UpdateToken`
/// 4. **Game routing** -- `route_game_input()` handles `Continue`, `QuitToSelect`,
///    `NeedsSave`, `NeedsSaveAll`, `NeedsSaveWithEvent`, `NeedsSaveAllWithEvent`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputResult {
    /// Continue the game loop normally.
    Continue,
    /// Player quit to character select. State should be saved first.
    QuitToSelect,
    /// State was modified (haven build, etc.) and should be saved.
    NeedsSave,
    /// State was modified and should be saved with a git history commit.
    NeedsSaveWithEvent(crate::history::SaveEvent),
    /// Haven was modified along with state -- save both.
    NeedsSaveAll,
    /// Haven was modified and should be saved with a git history commit.
    NeedsSaveAllWithEvent(crate::history::SaveEvent),
    /// Start a Chrono Surge with the given number of ticks.
    StartChronoSurge { ticks: u64 },
    /// Open the Time Vault (main.rs populates state from HistoryRepo).
    OpenTimeVault,
    /// Restore game state to a specific commit in save history.
    RestoreSave { commit_id: String },
    /// Reload commits for a different branch in the save history browser.
    RefreshSaveHistoryCommits { branch_name: String },
    /// Fork a new save branch at a specific commit.
    ForkSave {
        commit_id: String,
        branch_name: String,
    },
    /// Switch the active save branch.
    SwitchSaveBranch { branch_name: String },
    /// Delete a save branch.
    DeleteSaveBranch { branch_name: String },
    /// Validate a PAT and fetch repos for selection.
    ValidateToken { token: String },
    /// Change the linked cloud repo (re-use existing PAT from config).
    ChangeRepo,
    /// Link a GitHub account for cloud sync.
    LinkCloud {
        token: String,
        repo_name: String,
        private: bool,
    },
    /// Push all save branches to the cloud.
    PushCloud,
    /// Pull save branches from the cloud.
    PullCloud,
    /// Unlink the GitHub cloud account.
    UnlinkCloud,
    /// Settle a cloud conflict on the named timeline.
    ResolveConflict {
        choice: crate::history::cloud::ConflictChoice,
        branch_name: String,
    },
    /// Update the stored PAT with a new token.
    UpdateToken { token: String },
}

impl InputResult {
    /// True for actions that can replace the save files with another version.
    pub fn replaces_save_files(&self) -> bool {
        matches!(
            self,
            Self::RestoreSave { .. }
                | Self::ForkSave { .. }
                | Self::SwitchSaveBranch { .. }
                | Self::ResolveConflict { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::cloud::ConflictChoice;

    /// The main loop waits for a running autosave before it handles these.
    #[test]
    fn every_action_that_can_replace_the_save_files_says_so() {
        let (commit_id, branch_name) = ("abc".to_string(), "side".to_string());
        for action in [
            InputResult::RestoreSave {
                commit_id: commit_id.clone(),
            },
            InputResult::ForkSave {
                commit_id,
                branch_name: branch_name.clone(),
            },
            InputResult::SwitchSaveBranch {
                branch_name: branch_name.clone(),
            },
            InputResult::ResolveConflict {
                choice: ConflictChoice::KeepLocal,
                branch_name,
            },
        ] {
            assert!(action.replaces_save_files(), "{action:?}");
        }
        assert!(!InputResult::PullCloud.replaces_save_files());
    }
}
