//! Tick processing and offline catchup for Power Cores.
//!
//! Each tick, for every unlocked core, we check whether wall-clock elapsed
//! time since `last_granted_at` has reached `fill_duration_secs()`.  If so,
//! we grant +1 prestige rank and reset the timestamp.  Multiple completed
//! cycles are each counted individually (batched offline catchup).

use super::types::{fill_duration_secs, get_unlocked_cores};
use crate::achievements::{AchievementId, Achievements};
use crate::core::clock;
use crate::core::game_state::GameState;
use crate::core::tick_types::{TickEvent, TickResult};
use crate::deep::DeepState;

/// What [`claim_cycles`] found for one core.
enum Claim {
    /// The core had never run. Its first cycle starts now.
    Started,
    /// The current cycle is not full yet.
    Filling,
    /// This many cycles, at least one, were full.
    Completed(u64),
}

/// Take the full cycles of a core and move its `last_granted_at` forward by
/// exactly those, so the time since the last one still counts.
///
/// A `last_granted_at` of 0 means the core was just unlocked (or the save is
/// brand-new). It is set to `now`, so the first cycle starts from there.
fn claim_cycles(deep: &mut DeepState, core: AchievementId, fill_secs: i64, now: i64) -> Claim {
    let last_granted = &mut deep.persistent.power_core_last_granted;
    let last = last_granted.get(&core).copied().unwrap_or(0);
    if last == 0 {
        last_granted.insert(core, now);
        return Claim::Started;
    }

    let elapsed = now - last;
    if elapsed < fill_secs {
        return Claim::Filling;
    }

    let cycles = elapsed / fill_secs;
    last_granted.insert(core, last + fill_secs * cycles);
    Claim::Completed(cycles as u64)
}

/// Process one game tick for all Power Cores.
///
/// For each unlocked core whose fill timer has elapsed, this grants +1 PR to
/// `state.prestige_rank`, emits a [`TickEvent::PowerCoreGranted`], and
/// updates `last_granted_at`.
///
/// Sets `result.deep_changed` when any grant occurs so that the
/// caller knows to persist Deep state to disk.
pub fn tick_power_cores(
    state: &mut GameState,
    deep: &mut DeepState,
    achievements: &Achievements,
    result: &mut TickResult,
) {
    let now = clock::now_secs();
    let unlocked = get_unlocked_cores(achievements);

    for def in unlocked {
        let fill_secs = fill_duration_secs(def.pr_per_day);
        let completed_cycles = match claim_cycles(deep, def.achievement_id, fill_secs, now) {
            Claim::Started => {
                result.deep_changed = true;
                continue;
            }
            Claim::Filling => continue,
            Claim::Completed(cycles) => cycles,
        };

        // 1 PR per cycle by design
        state.prestige_rank = state.prestige_rank.saturating_add(completed_cycles);
        // Recalculate prestige bonuses; mark derived stats dirty so Stage 3
        // of the next tick recalculates them with the correct enhancement levels.
        state.recalculate_prestige_bonuses();
        state.derived_stats_dirty = true;

        // Emit one event per cycle so the ticker reflects each grant.
        for _ in 0..completed_cycles {
            result.events.push(TickEvent::PowerCoreGranted {
                core_name: def.name,
            });
        }

        result.deep_changed = true;
    }
}

/// Process offline catchup for Power Cores when a character is loaded.
///
/// Calculates completed cycles per core while the game was closed and grants
/// accumulated PR to `state`.  Unlike the per-tick function this does NOT
/// emit `TickEvent`s — the offline report is the caller's
/// responsibility.
///
/// Returns the total prestige ranks granted, or 0 if none.
pub fn apply_offline_power_cores(
    state: &mut GameState,
    deep: &mut DeepState,
    achievements: &Achievements,
) -> u64 {
    let now = clock::now_secs();
    let unlocked = get_unlocked_cores(achievements);
    let mut total_pr_granted = 0u64;

    for def in unlocked {
        let fill_secs = fill_duration_secs(def.pr_per_day);
        if let Claim::Completed(cycles) = claim_cycles(deep, def.achievement_id, fill_secs, now) {
            state.prestige_rank = state.prestige_rank.saturating_add(cycles);
            total_pr_granted += cycles;
        }
    }

    if total_pr_granted > 0 {
        state.recalculate_prestige_bonuses();
        state.derived_stats_dirty = true;
    }

    total_pr_granted
}

/// Initialise a newly unlocked core's timestamp so its first cycle starts
/// from the moment of unlock rather than the epoch.
///
/// `tick_power_cores()` starts the clock itself, so the game does not call this.
#[allow(dead_code)] // Used only by tests
pub fn init_new_core(deep: &mut DeepState, achievement_id: crate::achievements::AchievementId) {
    let now = clock::now_secs();
    // Only initialise if not already set (idempotent).
    deep.persistent
        .power_core_last_granted
        .entry(achievement_id)
        .or_insert(now);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{AchievementId, Achievements};
    use crate::core::game_state::GameState;
    use crate::core::tick_types::TickResult;
    use crate::power_cores::types::ALL_POWER_CORES;

    fn unlocked_achievements() -> Achievements {
        let mut ach = Achievements::default();
        // Manually unlock the PowerCoreI achievement so one core is active.
        ach.unlock(AchievementId::PowerCoreI, None);
        ach
    }

    #[test]
    fn no_grant_when_fill_timer_not_elapsed() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = unlocked_achievements();
        let mut result = TickResult::default();

        let now = clock::now_secs();
        // Last granted just now — no elapsed time.
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, now);

        let pr_before = state.prestige_rank;
        tick_power_cores(&mut state, &mut deep, &achievements, &mut result);

        assert_eq!(state.prestige_rank, pr_before);
        assert!(!result.deep_changed);
        assert!(result.events.is_empty());
    }

    #[test]
    fn grants_one_pr_after_fill_duration_elapses() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = unlocked_achievements();
        let mut result = TickResult::default();

        let now = clock::now_secs();
        let fill = fill_duration_secs(2); // 43200s for Red Fault (2 PR/day)
                                          // Simulate fill duration + 1 second of elapsed time.
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, now - fill - 1);

        let pr_before = state.prestige_rank;
        tick_power_cores(&mut state, &mut deep, &achievements, &mut result);

        assert_eq!(state.prestige_rank, pr_before + 1);
        assert!(result.deep_changed);
        assert_eq!(result.events.len(), 1);
        assert!(matches!(
            result.events[0],
            TickEvent::PowerCoreGranted {
                core_name: "Red Fault"
            }
        ));
    }

    #[test]
    fn grants_multiple_pr_for_multiple_elapsed_cycles() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = unlocked_achievements();
        let mut result = TickResult::default();

        let now = clock::now_secs();
        let fill = fill_duration_secs(2);
        // Simulate 3 complete cycles.
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, now - fill * 3 - 1);

        let pr_before = state.prestige_rank;
        tick_power_cores(&mut state, &mut deep, &achievements, &mut result);

        assert_eq!(state.prestige_rank, pr_before + 3);
        assert_eq!(result.events.len(), 3);
    }

    #[test]
    fn zero_timestamp_initialises_without_granting() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default(); // all timestamps missing (0)
        let achievements = unlocked_achievements();
        let mut result = TickResult::default();

        let pr_before = state.prestige_rank;
        tick_power_cores(&mut state, &mut deep, &achievements, &mut result);

        // No PR granted — just initialised.
        assert_eq!(state.prestige_rank, pr_before);
        // The timestamp should now be set to approximately now.
        assert!(deep
            .persistent
            .power_core_last_granted
            .contains_key(&AchievementId::PowerCoreI));
        assert!(result.deep_changed);
    }

    #[test]
    fn offline_catchup_grants_pr() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = unlocked_achievements();

        let now = clock::now_secs();
        let fill = fill_duration_secs(2);
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, now - fill * 2 - 1);

        let pr_before = state.prestige_rank;
        let granted = apply_offline_power_cores(&mut state, &mut deep, &achievements);

        assert_eq!(granted, 2);
        assert_eq!(state.prestige_rank, pr_before + 2);
    }

    #[test]
    fn offline_catchup_initialises_uninitialised_core_without_granting() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default(); // all timestamps missing (0)
        let achievements = unlocked_achievements();

        let pr_before = state.prestige_rank;
        let granted = apply_offline_power_cores(&mut state, &mut deep, &achievements);

        assert_eq!(granted, 0);
        assert_eq!(state.prestige_rank, pr_before);
        assert!(deep
            .persistent
            .power_core_last_granted
            .contains_key(&AchievementId::PowerCoreI));
    }

    #[test]
    fn offline_catchup_no_grant_when_fill_timer_not_elapsed() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = unlocked_achievements();

        let now = clock::now_secs();
        // Last granted just now — no elapsed time, so no offline catchup.
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, now);

        let pr_before = state.prestige_rank;
        let granted = apply_offline_power_cores(&mut state, &mut deep, &achievements);

        assert_eq!(granted, 0);
        assert_eq!(state.prestige_rank, pr_before);
    }

    #[test]
    fn init_new_core_sets_timestamp_when_absent() {
        let mut deep = DeepState::default();
        assert!(!deep
            .persistent
            .power_core_last_granted
            .contains_key(&AchievementId::PowerCoreI));

        init_new_core(&mut deep, AchievementId::PowerCoreI);

        let ts = *deep
            .persistent
            .power_core_last_granted
            .get(&AchievementId::PowerCoreI)
            .unwrap();
        assert!(ts > 0);
    }

    #[test]
    fn init_new_core_is_idempotent_when_already_set() {
        let mut deep = DeepState::default();
        deep.persistent
            .power_core_last_granted
            .insert(AchievementId::PowerCoreI, 12345);

        init_new_core(&mut deep, AchievementId::PowerCoreI);

        // Existing timestamp should not be overwritten.
        assert_eq!(
            deep.persistent
                .power_core_last_granted
                .get(&AchievementId::PowerCoreI)
                .copied(),
            Some(12345)
        );
    }

    #[test]
    fn no_grant_for_locked_cores() {
        let mut state = GameState::new("Test".to_string(), 0);
        let mut deep = DeepState::default();
        let achievements = Achievements::default(); // nothing unlocked
        let mut result = TickResult::default();

        // Set timestamps far in the past for all cores.
        for def in ALL_POWER_CORES {
            deep.persistent
                .power_core_last_granted
                .insert(def.achievement_id, clock::now_secs() - 86400 * 10);
        }

        let pr_before = state.prestige_rank;
        tick_power_cores(&mut state, &mut deep, &achievements, &mut result);

        // Achievements are all locked, so nothing should grant.
        assert_eq!(state.prestige_rank, pr_before);
        assert!(!result.deep_changed);
    }
}
