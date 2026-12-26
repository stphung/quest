//! Chrono Surge batched tick execution.

use crate::core::clock::SignedDuration;

use crate::achievements::Achievements;
use crate::core::game_state::GameState;
use crate::core::tick_context::TickContext;
use crate::deep::DeepState;
use crate::enhancement::types::EnhancementProgress;
use crate::haven::types::Haven;
use crate::history::SaveEvent;
use crate::main_helpers::persistence::extract_save_event;
use crate::stormglass::types::{ChronoSurgeState, ChronoSurgeSummary};

/// Result returned from a single Chrono Surge batch execution.
pub struct ChronoSurgeBatchResult {
    /// Whether state changes occurred that require saving (mid-surge save).
    pub needs_save: bool,
    /// Present if the surge completed this batch. Contains the final summary
    /// and a pre-built `SaveEvent` for the completion git commit.
    pub completed: Option<(ChronoSurgeSummary, SaveEvent)>,
}

/// Execute one batch of Chrono Surge ticks.
///
/// Runs `surge.current_batch_size()` ticks (capped to `ticks_remaining`),
/// suppresses stormglass salvage earned during the batch (temporal
/// displacement), tallies summary counters, and decrements `ticks_remaining`.
///
/// Returns a `ChronoSurgeBatchResult` describing whether a mid-surge save is
/// needed and whether the surge finished. The caller is responsible for:
/// - Saving when `needs_save` is true.
/// - Setting `state.chrono_surge_active = false` and storing the summary when
///   `completed` is `Some`.
/// - Saving on completion, with the returned `SaveEvent` for the snapshot
///   (unless in debug mode).
#[allow(clippy::too_many_arguments)]
pub fn run_chrono_surge_batch(
    surge: &mut ChronoSurgeState,
    state: &mut GameState,
    tick_counter: &mut u32,
    haven: &mut Haven,
    enhancement: &mut EnhancementProgress,
    deep_state: &mut DeepState,
    global_achievements: &mut Achievements,
    loom_state: &mut crate::loom::LoomState,
    debug_mode: bool,
) -> ChronoSurgeBatchResult {
    let batch = surge.current_batch_size().min(surge.ticks_remaining);

    let mut rng = rand::rng();
    let mut needs_save = false;
    let sg_before_batch = state.stormglass;
    let level_before_batch = state.character_level;

    for _ in 0..batch {
        let mut ctx = TickContext {
            state,
            tick_counter,
            haven,
            enhancement,
            deep: deep_state,
            achievements: global_achievements,
            loom: loom_state,
            debug_mode,
        };
        let tick_result = crate::core::tick::game_tick_with_context(&mut ctx, &mut rng);

        // Collect summary counters only and avoid per-tick UI work.
        tally_chrono_surge_events(surge, &tick_result.events);

        if tick_result.achievements_changed
            || tick_result.haven_changed
            || tick_result.enhancement_changed
            || tick_result.god_items_changed
            || tick_result.deep_changed
            || tick_result.loom_changed
            || extract_save_event(&tick_result.events).is_some()
        {
            needs_save = true;
        }

        surge.ticks_remaining -= 1;
    }

    // One kill can give several levels, but only one LeveledUp event.
    surge.levels_gained += state.character_level.saturating_sub(level_before_batch);

    // Accelerate Deep mission timers by the wall-clock equivalent of this batch.
    if deep_state.persistent.discovered {
        let acceleration = SignedDuration::from_millis((batch as i64) * 100);
        let missions_done =
            crate::deep::missions::accelerate_missions(&mut deep_state.session, acceleration);
        if missions_done > 0 {
            surge.missions_completed += missions_done;
            needs_save = true;
        }
    }

    // No SG earned during Chrono Surge — temporal displacement
    // prevents salvage from materializing
    state.stormglass = sg_before_batch;

    let completed = if surge.ticks_remaining == 0 {
        let summary = ChronoSurgeSummary {
            kills: surge.kills,
            levels_gained: surge.levels_gained,
            items_equipped: surge.items_equipped,
            missions_completed: surge.missions_completed,
            ticks_completed: surge.ticks_total,
            ticks_total: surge.ticks_total,
            overcharged: surge.overcharged,
        };
        let save_event = SaveEvent::ChronoSurge {
            levels_gained: surge.levels_gained,
            kills: surge.kills,
            ticks: surge.ticks_total,
        };
        Some((summary, save_event))
    } else {
        None
    };

    ChronoSurgeBatchResult {
        needs_save,
        completed,
    }
}

/// Run everything that is left of a surge at once ([Esc] skips the show).
///
/// The batches are the ones the show would have run, so a skipped surge gives
/// what a watched one gives. Returns the summary and the event for the snapshot;
/// the caller saves once at the end.
#[allow(clippy::too_many_arguments)]
pub fn finish_chrono_surge(
    surge: &mut ChronoSurgeState,
    state: &mut GameState,
    tick_counter: &mut u32,
    haven: &mut Haven,
    enhancement: &mut EnhancementProgress,
    deep_state: &mut DeepState,
    global_achievements: &mut Achievements,
    loom_state: &mut crate::loom::LoomState,
    debug_mode: bool,
) -> (ChronoSurgeSummary, SaveEvent) {
    loop {
        let batch = run_chrono_surge_batch(
            surge,
            state,
            tick_counter,
            haven,
            enhancement,
            deep_state,
            global_achievements,
            loom_state,
            debug_mode,
        );
        if let Some(completed) = batch.completed {
            return completed;
        }
    }
}

fn tally_chrono_surge_events(
    surge: &mut ChronoSurgeState,
    events: &[crate::core::tick::TickEvent],
) {
    for event in events {
        match event {
            crate::core::tick::TickEvent::EnemyDefeated { .. }
            | crate::core::tick::TickEvent::SubzoneBossDefeated { .. }
            | crate::core::tick::TickEvent::DungeonBossDefeated { .. }
            | crate::core::tick::TickEvent::DungeonEliteDefeated { .. } => {
                surge.kills += 1;
            }
            crate::core::tick::TickEvent::ItemDropped { equipped: true, .. }
            | crate::core::tick::TickEvent::DungeonTreasureFound { equipped: true, .. }
            | crate::core::tick::TickEvent::FishingItemFound { equipped: true, .. } => {
                surge.items_equipped += 1;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::UtcTime;
    use crate::deep::{Mission, MissionStatus, MissionType};

    struct Surge {
        surge: ChronoSurgeState,
        state: GameState,
        deep: DeepState,
    }

    impl Surge {
        fn new(ticks: u64) -> Self {
            let mut state = GameState::new("Hero".to_string(), 0);
            state.chrono_surge_active = true;
            let mut deep = DeepState::new();
            deep.persistent.discovered = true;
            Self {
                surge: ChronoSurgeState::new(ticks, false),
                state,
                deep,
            }
        }

        fn add_mission(&mut self, id: u64, left: SignedDuration) {
            let now = UtcTime::now();
            self.deep.session.active_missions.push(Mission {
                id,
                mission_type: MissionType::SupplyRun,
                layer: 1,
                squad: Vec::new(),
                started_at: now - SignedDuration::from_hours(1),
                ends_at: now + left,
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            });
        }

        fn finish(&mut self) -> (ChronoSurgeSummary, SaveEvent) {
            finish_chrono_surge(
                &mut self.surge,
                &mut self.state,
                &mut 0,
                &mut Haven::new(),
                &mut EnhancementProgress::new(),
                &mut self.deep,
                &mut Achievements::default(),
                &mut crate::loom::LoomState::new(),
                true,
            )
        }
    }

    /// Skipping the show moves Deep missions as far as watching it (#881).
    #[test]
    fn skipping_a_surge_moves_deep_missions() {
        let mut s = Surge::new(9_000); // 15 minutes
        s.add_mission(1, SignedDuration::from_mins(10));
        s.add_mission(2, SignedDuration::from_hours(3));

        let (summary, _) = s.finish();

        assert_eq!(s.surge.ticks_remaining, 0);
        assert_eq!(summary.ticks_completed, 9_000);
        assert_eq!(summary.missions_completed, 1);
        let results = &s.deep.session.pending_results;
        assert_eq!(results.iter().map(|m| m.id).collect::<Vec<_>>(), [1]);
        let left = s.deep.session.active_missions[0].ends_at - UtcTime::now();
        let expected = SignedDuration::from_hours(3) - SignedDuration::from_mins(15);
        assert!(
            (left - expected).abs() < SignedDuration::from_mins(1),
            "{left}"
        );
    }

    /// The summary counts levels, not kills that gave a level.
    #[test]
    fn surge_summary_counts_every_level_of_one_kill() {
        let mut s = Surge::new(3_000);
        // The first XP gained turns the banked XP into hundreds of levels, far
        // more than a new hero can win fights in five minutes.
        s.state.character_xp = 1_000_000_000;
        let level_before = s.state.character_level;

        let (summary, _) = s.finish();

        let gained = s.state.character_level - level_before;
        assert!(u64::from(gained) > summary.kills, "one kill, many levels");
        assert_eq!(summary.levels_gained, gained);
    }
}
