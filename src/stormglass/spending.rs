//! Pure functions for Stormglass spending calculations.

use crate::challenges::menu::{discoverable_challenge_types, ChallengeType};
use crate::fishing::generation::{LEVIATHAN_MIN_RANK, LEVIATHAN_REQUIRED_ENCOUNTERS};
use crate::fishing::types::FishingState;
use rand::seq::SliceRandom;
use rand::Rng;

use super::types::*;

/// Returns the (ticks, cost, label) for a Chrono Surge option, or None if out of range.
pub fn chrono_surge_cost(option_index: usize) -> Option<(u64, u64, &'static str)> {
    CHRONO_SURGE_OPTIONS.get(option_index).copied()
}

/// Number of trial options presented when invoking a trial.
pub const TRIAL_OPTION_COUNT: usize = 3;

/// Returns how many challenge types are available for invoke (not already pending).
pub fn available_trial_types(exclude: &[ChallengeType]) -> usize {
    discoverable_challenge_types()
        .filter(|ct| !exclude.contains(ct))
        .count()
}

/// Generate 3 unique trial options with different challenge types.
/// Excludes any challenge types already pending in the player's challenge menu.
pub fn generate_trial_options<R: Rng>(rng: &mut R, exclude: &[ChallengeType]) -> Vec<TrialOption> {
    let mut types: Vec<ChallengeType> = discoverable_challenge_types()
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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    /// Invoke Challenge offers every type that can be discovered. Runic Lights
    /// was missing (#881).
    #[test]
    fn invoke_challenge_can_offer_all_14_types() {
        assert_eq!(available_trial_types(&[]), 14);

        let mut offered: Vec<ChallengeType> = Vec::new();
        for seed in 0..200 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            for option in generate_trial_options(&mut rng, &[]) {
                if !offered.contains(&option.challenge_type) {
                    offered.push(option.challenge_type);
                }
            }
        }
        assert_eq!(offered.len(), 14);
        assert!(offered.contains(&ChallengeType::RunicLights));
    }

    #[test]
    fn invoke_challenge_leaves_out_pending_types() {
        let pending = [ChallengeType::RunicLights, ChallengeType::Chess];
        assert_eq!(available_trial_types(&pending), 12);
        for seed in 0..50 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            assert!(generate_trial_options(&mut rng, &pending)
                .iter()
                .all(|o| !pending.contains(&o.challenge_type)));
        }
    }
}
