//! The Loom's own clock: the only place that turns real time into Loom time.
//!
//! [`LoomPersistent::advanced_to_ms`] says up to which moment the Loom has been
//! simulated. It is saved with the rest of the Loom, so a Loom and its clock
//! always belong together. Every caller asks for the same thing: bring the Loom
//! up to now. Whether the time since the last call was a tick, a night with the
//! computer asleep, or a week with the game closed makes no difference, and no
//! moment can be credited twice.
//!
//! [`LoomPersistent::advanced_to_ms`]: super::types::LoomPersistent::advanced_to_ms

use super::types::{LoomState, Resource};
use crate::achievements::Achievements;
use crate::core::constants::{EXPANSE_ZONE_ID, MAX_OFFLINE_SECONDS};
use crate::core::game_state::GameState;
use std::collections::HashMap;

/// Long gaps are simulated in steps of this length.
const STEP_SECONDS: f64 = 10.0;

/// A longer gap counts as time away: the player was not watching the Loom.
const AWAY_SECONDS: i64 = 60;

/// What happened while the Loom caught up.
#[derive(Debug, Default)]
pub struct LoomProgress {
    /// Whether the Loom moved at all.
    pub advanced: bool,
    /// Whether the time credited was time away.
    pub away: bool,
    /// The number of completed patterns after each pattern that was completed.
    pub completed_counts: Vec<usize>,
    /// Whether a Shuttle, an Extractor or a pattern became ready.
    pub changed: bool,
}

/// Bring the Loom up to `now_ms` (Unix time in milliseconds), at most 7 days.
///
/// A clock that has not started yet starts now. A computer clock that was set
/// backwards credits nothing, and the Loom goes on from the new time.
pub fn advance_to(loom: &mut LoomState, now_ms: i64) -> LoomProgress {
    let mut progress = LoomProgress::default();
    if !loom.persistent.discovered {
        return progress;
    }
    let from_ms = std::mem::replace(&mut loom.persistent.advanced_to_ms, now_ms);
    if from_ms == 0 || now_ms <= from_ms {
        return progress;
    }
    progress.advanced = true;
    let elapsed = (now_ms - from_ms) as f64 / 1000.0;
    progress.away = elapsed > AWAY_SECONDS as f64;

    // The debug time warp makes the Loom live through more seconds than passed.
    let mut remaining = (elapsed * loom.time_warp.max(1.0)).min(MAX_OFFLINE_SECONDS as f64);
    while remaining > 0.0 {
        let seconds = remaining.min(STEP_SECONDS);
        step(loom, seconds, &mut progress);
        remaining -= seconds;
    }
    if progress.changed || progress.away {
        loom.graph_dirty = true;
    }
    progress
}

/// [`advance_to`] for the hero in play or being loaded: also hands out what the
/// completed patterns bring. Returns whether to save soon.
///
/// Prestige Ranks from the Weave Rate are not paid here but by the tick.
///
/// Act 1 stands still for a hero on the Voyage, so the Loom waits there for the
/// account's next hero.
pub fn catch_up(
    loom: &mut LoomState,
    state: &mut GameState,
    achievements: &mut Achievements,
    now_ms: i64,
) -> bool {
    if crate::vessel::on_voyage(state) {
        return false;
    }
    let progress = advance_to(loom, now_ms);
    if progress.away {
        log_time_away(state, progress.completed_counts.len());
    }
    for &count in &progress.completed_counts {
        achievements.on_loom_pattern_completed(count, Some(&state.character_name));
        // The next tick announces it.
        if let Some(milestone) = super::PatternMilestone::from_count(count) {
            loom.persistent.pending_pattern_milestones.push(milestone);
        }
    }
    if let Some(&count) = progress.completed_counts.last() {
        state.cached_loom_zone_cap = super::loom_zone_cap_for_patterns(count);
        let storms_end = state.zone_progression.is_zone_unlocked(EXPANSE_ZONE_ID);
        crate::zones::sync_account_zone_unlocks(
            &mut state.zone_progression,
            storms_end,
            state.cached_fracture_zone_cap,
            state.prestige_rank,
            state.cached_loom_zone_cap,
            state.ascension_level,
        );
    }
    progress.changed
}

/// Say in the combat log what the Loom did while the player was away.
fn log_time_away(state: &mut GameState, patterns: usize) {
    let mut log = |message| state.combat_state.add_log_entry(message, false, true);
    log("\u{1f52e} Loom produced resources while offline".to_string());
    if patterns > 0 {
        let plural = if patterns == 1 { "" } else { "s" };
        log(format!(
            "\u{1f9f5} {patterns} Woven Pattern{plural} completed offline"
        ));
    }
}

/// Let the Loom go on from `now` (Unix time in seconds) without crediting the
/// time before it. For save files that are replaced while a hero is in play.
pub fn restart_at(loom: &mut LoomState, now: i64) {
    let persistent = &mut loom.persistent;
    persistent.advanced_to_ms = now * 1000;
    if persistent.wr_pr_last_granted_at != 0 {
        persistent.wr_pr_last_granted_at = now;
    }
}

/// Everything the Loom does in `seconds` of its time.
fn step(loom: &mut LoomState, seconds: f64, progress: &mut LoomProgress) {
    let finished_shuttles = super::tick_shuttle_construction(loom, seconds);
    let mut produced = super::tick_shuttle_pull(loom, seconds);
    super::tick_stall_detection(loom);
    super::tick_shuttle_stall_detection(loom);
    // Before production, so a finished upgrade counts at once.
    super::tick_node_upgrades(loom, seconds);
    for (resource, amount) in super::tick_base_production(loom, seconds) {
        *produced.entry(resource).or_insert(0.0) += amount;
    }
    let unlocked = super::tick_neighbor_unlocking(loom, seconds);

    let rates = measure_rates(loom, &produced, seconds);
    let completed = super::tick_pattern_sustain(&mut loom.persistent, &rates, seconds);
    loom.scratch_rates = rates;
    if completed {
        progress
            .completed_counts
            .push(loom.persistent.completed_pattern_count());
    }
    progress.changed |= completed || !finished_shuttles.is_empty() || !unlocked.is_empty();
}

/// Record what was produced in `seconds` and return the measured rates.
fn measure_rates(
    loom: &mut LoomState,
    produced: &HashMap<Resource, f64>,
    seconds: f64,
) -> HashMap<Resource, f64> {
    // Reuse the map: this runs every tick.
    let mut rates = std::mem::take(&mut loom.scratch_rates);
    rates.clear();
    for resource in Resource::ALL {
        let amount = produced.get(&resource).copied().unwrap_or(0.0);
        let tracker = loom.rate_trackers.entry(resource).or_default();
        tracker.push(amount, seconds);
        rates.insert(resource, tracker.rate_per_hour());
    }
    rates
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::loom_finished;
    use crate::loom::persistence::{load_loom_from_path, save_loom_to_path};
    use crate::loom::{NodeId, RateTracker};

    const HOUR: i64 = 3_600_000;
    const DAY: i64 = 24 * HOUR;
    /// Any moment will do, as long as no test reads the real clock.
    const START: i64 = 1_800_000_000_000;

    fn new_loom() -> LoomState {
        let mut loom = LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        advance_to(&mut loom, START);
        loom
    }

    fn weave_rate(loom: &LoomState) -> f64 {
        loom.rate_trackers[&Resource::WovenReality].rate_per_hour()
    }

    /// How long the Loom has lived: the endless pattern of a finished Loom
    /// counts every second in which Woven Reality is made.
    fn lived_seconds(loom: &LoomState) -> f64 {
        loom.persistent.patterns[28].requirements[0].sustained_secs
    }

    fn assert_lived(loom: &LoomState, seconds: f64, what: &str) {
        let lived = lived_seconds(loom);
        assert!(
            (lived - seconds).abs() < 0.01,
            "{what}: {lived} s, not {seconds} s"
        );
    }

    #[test]
    fn an_upgrade_finishes_while_the_game_is_closed() {
        let mut loom = new_loom();
        loom.persistent.nodes[0].buffer = 250.0;
        assert!(crate::loom::try_upgrade_node(
            &mut loom,
            NodeId::EmberSpindle
        ));

        // The upgrade to level 2 takes 2 hours. The rest is production.
        advance_to(&mut loom, START + 4 * HOUR);
        let ember = &loom.persistent.nodes[0];
        assert!(!ember.upgrading);
        assert_eq!((ember.level, ember.buffer_capacity), (2, 375.0));
        assert!(
            (ember.buffer - (125.0 + 2.0 * 37.5)).abs() < 0.2,
            "{}",
            ember.buffer
        );
    }

    /// Time away and play go through the same steps, so they give the same Loom.
    #[test]
    fn a_night_away_equals_a_night_of_play() {
        let mut away = new_loom();
        away.persistent.nodes[0].buffer = 250.0;
        crate::loom::try_upgrade_node(&mut away, NodeId::EmberSpindle);
        let mut played = away.clone();

        let end = START + 12 * HOUR;
        let progress = advance_to(&mut away, end);
        assert!(progress.away && progress.changed);
        let mut patterns = Vec::new();
        for now in (START..=end).step_by(500) {
            patterns.extend(advance_to(&mut played, now).completed_counts);
        }
        assert_eq!(progress.completed_counts, patterns);
        assert!(!patterns.is_empty());
        for (a, b) in away.persistent.nodes.iter().zip(&played.persistent.nodes) {
            assert_eq!((a.level, a.unlocked), (b.level, b.unlocked), "{:?}", a.id);
            assert!(
                (a.buffer - b.buffer).abs() < 1.0,
                "{:?}: {} {}",
                a.id,
                a.buffer,
                b.buffer
            );
        }
    }

    #[test]
    fn at_most_seven_days_are_credited_and_the_rest_is_gone() {
        let mut loom = loom_finished(7);
        advance_to(&mut loom, START);
        advance_to(&mut loom, START + 10 * DAY);
        assert_lived(&loom, 7.0 * 86_400.0, "10 days away");
        advance_to(&mut loom, START + 10 * DAY + 100);
        assert_lived(&loom, 7.0 * 86_400.0 + 0.1, "the next tick");
    }

    #[test]
    fn a_clock_set_backwards_credits_nothing_and_the_loom_goes_on() {
        let mut loom = loom_finished(7);
        advance_to(&mut loom, START);
        let progress = advance_to(&mut loom, START - 3 * DAY);
        assert!(!progress.advanced);
        assert_lived(&loom, 0.0, "set back");
        advance_to(&mut loom, START - 3 * DAY + 1_000);
        assert_lived(&loom, 1.0, "after it was set back");
    }

    #[test]
    fn a_loom_that_is_not_discovered_stands_still() {
        let mut loom = LoomState::new();
        assert!(!advance_to(&mut loom, START).advanced);
        assert!(!advance_to(&mut loom, START + DAY).advanced);
        assert_eq!(loom.persistent.advanced_to_ms, 0);
    }

    #[test]
    fn a_loom_without_a_clock_starts_it_and_credits_nothing() {
        let mut loom = loom_finished(7);
        assert_eq!(loom.persistent.advanced_to_ms, 0);
        assert!(!advance_to(&mut loom, START).advanced);
        assert_lived(&loom, 0.0, "first tick");
    }

    /// A Time Vault restore can start the clock of a Loom that is only
    /// discovered later.
    #[test]
    fn a_discovery_does_not_bring_the_time_before_it() {
        let mut loom = LoomState::new();
        restart_at(&mut loom, START / 1000);
        crate::loom::complete_discovery(&mut loom);
        assert!(!advance_to(&mut loom, START + 5 * HOUR).advanced);
        assert_eq!(loom.persistent.nodes[0].buffer, 0.0);
    }

    /// Whatever the player does, the Loom lives through each second once.
    #[test]
    fn no_mix_of_playing_closing_sleeping_and_restoring_credits_a_second_twice() {
        use rand::{RngExt, SeedableRng};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        let snapshot = dir.path().join("snapshot.json");
        for seed in 0..8 {
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let (mut now, mut lived) = (START, 0.0);
            let mut loom = loom_finished(7);
            advance_to(&mut loom, now);
            save_loom_to_path(&loom, &path).unwrap();
            std::fs::copy(&path, &snapshot).unwrap();
            let mut snapshot_at = (now, lived);
            let (mut saved_at, mut saved_lived) = (now, lived);
            for _ in 0..40 {
                let gap = rng.random_range(1..3 * HOUR);
                let action = rng.random_range(0..7);
                match action {
                    // Play for a while in ticks of uneven length.
                    0 => {
                        for _ in 0..50 {
                            let tick = rng.random_range(100..400);
                            now += tick;
                            lived += tick as f64 / 1000.0;
                            advance_to(&mut loom, now);
                        }
                    }
                    // The computer sleeps, with or without a save before.
                    1 => {
                        now += gap;
                        lived += gap as f64 / 1000.0;
                        advance_to(&mut loom, now);
                    }
                    2 => {
                        save_loom_to_path(&loom, &path).unwrap();
                        (saved_at, saved_lived) = (now, lived);
                    }
                    // Leave the hero and open any other one from the start screen.
                    3 => {
                        save_loom_to_path(&loom, &path).unwrap();
                        (saved_at, saved_lived) = (now, lived);
                        now += gap;
                        lived += gap as f64 / 1000.0;
                        advance_to(&mut loom, now);
                    }
                    // The game dies. The next start goes on from the last save.
                    4 => {
                        now += gap;
                        lived = saved_lived + (now - saved_at) as f64 / 1000.0;
                        loom = load_loom_from_path(&path);
                        advance_to(&mut loom, now);
                        // Opening another hero right away brings nothing more.
                        advance_to(&mut loom, now);
                    }
                    5 => {
                        save_loom_to_path(&loom, &snapshot).unwrap();
                        snapshot_at = (now, lived);
                    }
                    // Restore a snapshot, during play or on the start screen.
                    _ => {
                        std::fs::copy(&snapshot, &path).unwrap();
                        (saved_at, saved_lived) = snapshot_at;
                        loom = load_loom_from_path(&path);
                        lived = saved_lived;
                        if rng.random() {
                            restart_at(&mut loom, now / 1000);
                            loom.persistent.advanced_to_ms = now; // whole seconds only
                        } else {
                            lived += (now - saved_at) as f64 / 1000.0;
                        }
                        advance_to(&mut loom, now);
                        save_loom_to_path(&loom, &path).unwrap();
                        (saved_at, saved_lived) = (now, lived);
                    }
                }
                let days = (now - snapshot_at.0) / DAY;
                if days >= 6 {
                    // Keep every gap below the limit of 7 days.
                    save_loom_to_path(&loom, &snapshot).unwrap();
                    save_loom_to_path(&loom, &path).unwrap();
                    snapshot_at = (now, lived);
                    (saved_at, saved_lived) = (now, lived);
                }
                assert_lived(&loom, lived, &format!("seed {seed}, action {action}"));
            }
        }
    }

    #[test]
    fn the_measured_rate_does_not_depend_on_how_long_a_tick_takes() {
        for (level, expected) in [(7, 50.0), (20, 131.25)] {
            for tick in [100, 104, 137, 900, 60_000] {
                let mut loom = loom_finished(level);
                for i in 0..500 {
                    advance_to(&mut loom, START + i * tick);
                }
                let rate = weave_rate(&loom);
                assert!((rate - expected).abs() < 1e-6, "{tick} ms: {rate}/hr");
                let shuttle = loom.persistent.shuttles[4]
                    .output_rate_tracker
                    .rate_per_hour();
                assert!((shuttle - expected).abs() < 1e-6, "{tick} ms: {shuttle}/hr");
            }
        }
    }

    /// First Thread asks for 25 Ember/hr, exactly what a level-1 Extractor makes.
    #[test]
    fn a_rate_exactly_at_the_requirement_is_enough_on_every_tick() {
        let mut loom = new_loom();
        let mut now = START;
        for i in 0..20_000 {
            now += 100 + (i * 7919) % 53;
            advance_to(&mut loom, now);
            assert_eq!(loom.rate_trackers[&Resource::Ember].rate_per_hour(), 25.0);
        }
        let sustained = loom.persistent.patterns[0].requirements[0].sustained_secs;
        assert!(
            (sustained - (now - START) as f64 / 1000.0).abs() < 0.001,
            "{sustained}"
        );
    }

    #[test]
    fn the_time_warp_speeds_the_loom_up_but_not_its_rates() {
        let mut loom = loom_finished(7);
        advance_to(&mut loom, START);
        loom.time_warp = 1_000.0;
        advance_to(&mut loom, START + 100);
        assert_lived(&loom, 100.0, "warped tick");
        assert!((weave_rate(&loom) - 50.0).abs() < 1e-6);
    }

    #[test]
    fn the_rate_window_covers_the_last_20_seconds() {
        let mut tracker = RateTracker::new();
        for _ in 0..100 {
            tracker.push(1.0, 1.0);
        }
        for _ in 0..10 {
            tracker.push(0.0, 1.0);
        }
        assert!((tracker.rate_per_hour() - 1800.0).abs() < 1e-6);
        // Very short ticks don't pile up samples.
        for _ in 0..100_000 {
            tracker.push(1e-6, 1e-6);
        }
        assert!((tracker.rate_per_hour() - 3600.0).abs() < 0.01);
    }
}
