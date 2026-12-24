//! Pure functions for Stormglass spending calculations.

use crate::challenges::menu::ChallengeType;
use crate::fishing::generation::{LEVIATHAN_MIN_RANK, LEVIATHAN_REQUIRED_ENCOUNTERS};
use crate::fishing::types::FishingState;
use rand::seq::SliceRandom;
use rand::Rng;

use super::types::*;

/// Returns the (ticks, cost, label) for a Chrono Surge option, or None if out of range.
pub fn chrono_surge_cost(option_index: usize) -> Option<(u64, u64, &'static str)> {
    CHRONO_SURGE_OPTIONS.get(option_index).copied()
}

/// All challenge types available for Invoke Challenge.
const TRIAL_CHALLENGE_TYPES: [ChallengeType; 13] = [
    ChallengeType::Chess,
    ChallengeType::Morris,
    ChallengeType::Gomoku,
    ChallengeType::Minesweeper,
    ChallengeType::Rune,
    ChallengeType::Go,
    ChallengeType::FlappyBird,
    ChallengeType::Snake,
    ChallengeType::Jezzball,
    ChallengeType::RunicShift,
    ChallengeType::Sudoku,
    ChallengeType::ShardFusion,
    ChallengeType::VaultWarden,
];

/// Number of trial options presented when invoking a trial.
pub const TRIAL_OPTION_COUNT: usize = 3;

/// Returns how many challenge types are available for invoke (not already pending).
pub fn available_trial_types(exclude: &[ChallengeType]) -> usize {
    TRIAL_CHALLENGE_TYPES
        .iter()
        .filter(|ct| !exclude.contains(ct))
        .count()
}

/// Generate 3 unique trial options with different challenge types.
/// Excludes any challenge types already pending in the player's challenge menu.
pub fn generate_trial_options<R: Rng>(rng: &mut R, exclude: &[ChallengeType]) -> Vec<TrialOption> {
    let mut types: Vec<ChallengeType> = TRIAL_CHALLENGE_TYPES
        .iter()
        .filter(|ct| !exclude.contains(ct))
        .cloned()
        .collect();
    types.shuffle(rng);

    types
        .into_iter()
        .take(TRIAL_OPTION_COUNT)
        .map(|ct| {
            let display_name = challenge_type_name(&ct).to_string();
            TrialOption {
                challenge_type: ct,
                display_name,
            }
        })
        .collect()
}

/// Why a Storm Lure cannot be bought right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StormLureBlock {
    LeviathanCaught,
    /// All 10 encounters are done. The lure's job is to bring the Leviathan to
    /// the hero, so there is nothing left for it to do.
    EncountersComplete,
    AlreadyActive,
    RankTooLow,
    NotEnoughStormglass,
}

/// Returns what stops the player buying a Storm Lure, or `None` if they can.
/// The menu, the confirmation screen and the rendered prices all use this.
pub fn storm_lure_block(stormglass: u64, fishing: &FishingState) -> Option<StormLureBlock> {
    if fishing.leviathan_caught {
        Some(StormLureBlock::LeviathanCaught)
    } else if fishing.leviathan_encounters >= LEVIATHAN_REQUIRED_ENCOUNTERS {
        Some(StormLureBlock::EncountersComplete)
    } else if fishing.storm_lure_active {
        Some(StormLureBlock::AlreadyActive)
    } else if fishing.rank < LEVIATHAN_MIN_RANK {
        Some(StormLureBlock::RankTooLow)
    } else if stormglass < STORM_LURE_COST {
        Some(StormLureBlock::NotEnoughStormglass)
    } else {
        None
    }
}

/// Full display name for a challenge type (matches challenge menu titles).
fn challenge_type_name(ct: &ChallengeType) -> &'static str {
    match ct {
        ChallengeType::Chess => "Chess: The Hooded Challenger",
        ChallengeType::Morris => "Morris: The Millkeeper's Game",
        ChallengeType::Gomoku => "Gomoku: Five Stones",
        ChallengeType::Minesweeper => "Minesweeper: Trap Detection",
        ChallengeType::Rune => "Rune Deciphering: Ancient Tablet",
        ChallengeType::Go => "Go: Territory Control",
        ChallengeType::FlappyBird => "Skyward Gauntlet",
        ChallengeType::Snake => "Serpent's Path",
        ChallengeType::Jezzball => "Containment Breach",
        ChallengeType::RunicShift => "Sigil Surge",
        ChallengeType::Sudoku => "Sigil Matrix: Arcane Grid",
        ChallengeType::ShardFusion => "Shard Fusion",
        ChallengeType::RunicLights => "Runic Lights",
        ChallengeType::VaultWarden => "Vault Warden",
    }
}
