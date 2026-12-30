//! Type definitions for the input handling module.

use crate::core::game_logic::OfflineReport;
use crate::items;
use crate::ui::clock::now_millis;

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
        self.opened_at_ms = Some(now_millis());
    }

    pub fn close(&mut self) {
        self.showing = false;
        self.confirmation = HavenConfirmation::None;
        self.opened_at_ms = None;
    }

    pub fn open_elapsed_ms(&self) -> Option<u128> {
        self.opened_at_ms
            .map(|start| now_millis().saturating_sub(start))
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
    /// Loom of Worlds discovery celebration modal
    LoomDiscovery,
    /// Vessel signal discovery celebration modal (Zone 50 final boss)
    VesselDiscovery,
    /// The Vessel screen ([V]): what the Vessel still needs, and the way
    /// into the departure once it is ready
    Vessel,
    /// The departure being watched, full screen, from the Vessel screen
    VesselDeparture(crate::vessel::departure::Departure),
    /// Pattern milestone unlock celebration modal
    PatternMilestoneUnlock {
        milestone: crate::loom::PatternMilestone,
    },
}

/// Result of handling a game input event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputResult {
    /// Continue the game loop normally.
    Continue,
    /// Player quit to character select. State should be saved first.
    QuitToSelect,
    /// State was modified (haven build, etc.) and should be saved.
    NeedsSave,
    /// Start a Chrono Surge with the given number of ticks.
    StartChronoSurge { ticks: u64 },
}
