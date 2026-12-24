use super::types::*;
use rand::{Rng, RngExt};

/// Roll the enhancement outcome without modifying any state.
/// Returns (success, new_level).
pub fn roll_enhancement<R: Rng>(current_level: u8, rng: &mut R) -> (bool, u8) {
    if current_level >= MAX_ENHANCEMENT_LEVEL {
        return (false, current_level);
    }

    let target_level = current_level + 1;
    let rate = success_rate(target_level);

    if rng.random::<f64>() < rate {
        (true, target_level)
    } else {
        let penalty = fail_penalty(target_level);
        (false, current_level.saturating_sub(penalty))
    }
}

/// Apply a pre-rolled enhancement result to the state.
pub fn apply_enhancement_result(
    enhancement: &mut EnhancementProgress,
    slot_index: usize,
    new_level: u8,
    success: bool,
) {
    enhancement.set_level(slot_index, new_level);
    enhancement.total_attempts += 1;
    if success {
        enhancement.total_successes += 1;
    } else {
        enhancement.total_failures += 1;
    }
}

/// Settle an attempt when its hammering ends: charge the cost and apply the
/// rolled outcome.
///
/// The cost was checked and the outcome rolled when the hammering started, but a
/// cloud pull can replace the hero and the account in between. So check again,
/// and drop a stale attempt whole: nothing is charged, changed or counted. The
/// cost, the odds and the outcome all belong to the level the slot had, so a
/// changed level makes the roll meaningless even if the hero can pay.
pub fn settle_attempt(
    enhancement: &mut EnhancementProgress,
    prestige_rank: &mut u32,
    attempt: &EnhancementResult,
) -> Result<(), AttemptCancelled> {
    if !enhancement.discovered {
        // An undiscovered Soulforge is not saved, so the ranks would buy nothing.
        return Err(AttemptCancelled::NotDiscovered);
    }
    let now = enhancement.level(attempt.slot_index);
    if now != attempt.old_level {
        return Err(AttemptCancelled::LevelChanged {
            rolled_from: attempt.old_level,
            now,
        });
    }
    *prestige_rank =
        prestige_rank
            .checked_sub(attempt.cost)
            .ok_or(AttemptCancelled::CannotAfford {
                cost: attempt.cost,
                have: *prestige_rank,
            })?;
    apply_enhancement_result(
        enhancement,
        attempt.slot_index,
        attempt.new_level,
        attempt.success,
    );
    Ok(())
}

pub fn soulforge_discovery_chance(prestige_rank: u32) -> f64 {
    if prestige_rank < SOULFORGE_MIN_PRESTIGE_RANK {
        return 0.0;
    }
    SOULFORGE_DISCOVERY_BASE_CHANCE
        + (prestige_rank - SOULFORGE_MIN_PRESTIGE_RANK) as f64 * SOULFORGE_DISCOVERY_RANK_BONUS
}

pub fn try_discover_soulforge<R: Rng>(
    enhancement: &mut EnhancementProgress,
    prestige_rank: u32,
    rng: &mut R,
) -> bool {
    if enhancement.discovered {
        return false;
    }
    let chance = soulforge_discovery_chance(prestige_rank);
    if chance <= 0.0 {
        return false;
    }
    if rng.random::<f64>() < chance {
        enhancement.discovered = true;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A discovered Soulforge with the first slot at `level`.
    fn at_level(level: u8) -> EnhancementProgress {
        let mut enhancement = EnhancementProgress::new();
        enhancement.discovered = true;
        enhancement.levels[0] = level;
        enhancement
    }

    /// A winning +8 attempt, rolled while the slot was at +7.
    fn attempt() -> EnhancementResult {
        EnhancementResult {
            slot_index: 0,
            success: true,
            old_level: 7,
            new_level: 8,
            cost: enhancement_cost(8),
        }
    }

    #[test]
    fn settling_charges_the_cost_and_applies_the_roll() {
        for (success, new_level) in [(true, 8), (false, 6)] {
            let mut enhancement = at_level(7);
            let mut ranks = 20;
            let attempt = EnhancementResult {
                success,
                new_level,
                ..attempt()
            };
            assert_eq!(
                settle_attempt(&mut enhancement, &mut ranks, &attempt),
                Ok(())
            );
            assert_eq!(ranks, 16);
            assert_eq!(enhancement.levels, [new_level, 0, 0, 0, 0, 0, 0]);
            assert_eq!(enhancement.total_attempts, 1);
            assert_eq!(enhancement.total_successes, u32::from(success));
            assert_eq!(enhancement.total_failures, u32::from(!success));
        }
    }

    #[test]
    fn a_hero_with_exactly_the_cost_can_pay() {
        let mut ranks = attempt().cost;
        assert_eq!(
            settle_attempt(&mut at_level(7), &mut ranks, &attempt()),
            Ok(())
        );
        assert_eq!(ranks, 0);
    }

    #[test]
    fn a_stale_attempt_charges_changes_and_counts_nothing() {
        let hidden = EnhancementProgress {
            discovered: false,
            ..at_level(7)
        };
        let changed = |now| AttemptCancelled::LevelChanged {
            rolled_from: 7,
            now,
        };
        let short = |have| AttemptCancelled::CannotAfford { cost: 4, have };
        for (mut enhancement, mut ranks, reason) in [
            (at_level(7), 3, short(3)),
            (at_level(7), 0, short(0)),
            (at_level(2), 20, changed(2)),
            (at_level(9), 20, changed(9)),
            (hidden, 20, AttemptCancelled::NotDiscovered),
        ] {
            let before = (ranks, format!("{enhancement:?}"));
            let settled = settle_attempt(&mut enhancement, &mut ranks, &attempt());
            assert_eq!(settled, Err(reason));
            assert_eq!((ranks, format!("{enhancement:?}")), before, "{reason}");
        }
    }
}
