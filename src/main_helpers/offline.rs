//! Offline progression processing.

use crate::core::game_logic::{process_offline_progression, OfflineReport};
use crate::core::game_state::GameState;
use crate::haven;

/// Resolve Deep missions that completed while the game was closed.
///
/// Act 1 stands still for a hero on the Voyage, so the missions wait there for
/// the account's next hero.
pub fn resolve_deep_offline(
    deep: &mut crate::deep::DeepState,
    achievements: &mut crate::achievements::Achievements,
    state: &GameState,
) {
    if !deep.persistent.discovered || crate::vessel::on_voyage(state) {
        return;
    }
    let character_name = state.character_name.as_str();

    let mut rng = rand::rng();

    let now = chrono::Utc::now();
    let summary = crate::deep::missions::tick_all_missions(
        &mut deep.session,
        &mut deep.persistent,
        now,
        &mut rng,
    );

    // Fire achievement handlers
    for _ in 0..summary.missions_completed {
        achievements.on_deep_mission_complete(Some(character_name));
    }
    for layer in &summary.breakthroughs {
        achievements.on_deep_breakthrough(*layer, Some(character_name));
        // Check if this breakthrough unlocks a fracture region (mirrors tick_stages.rs)
        if let Some(region) = crate::zones::FractureRegion::from_layer(*layer) {
            let new_cap = region.end_zone_id();
            if new_cap > deep.persistent.fracture_zone_cap {
                deep.persistent.fracture_zone_cap = new_cap;
                deep.persistent.pending_fracture_region_unlock = Some(region);
            }
        }
    }
    for _ in 0..summary.mercs_lost {
        achievements.on_deep_merc_lost(Some(character_name));
    }
    if summary.gateway_opened {
        achievements.on_deep_gateway_opened(Some(character_name));
    }

    // After offline resolution, refresh the mission pool if stale or empty.
    // This ensures players always have missions available when they return.
    crate::deep::missions::maybe_refresh_mission_pool(
        &mut deep.session,
        &deep.persistent,
        now,
        &mut rng,
    );

    crate::deep::missions::run_softlock_safeguards(
        &mut deep.session,
        &mut deep.persistent,
        now,
        &mut rng,
    );
}

/// Process offline XP and add combat log entries. Returns the report if XP was gained.
pub fn apply_offline_xp(state: &mut GameState, haven: &haven::Haven) -> Option<OfflineReport> {
    let haven_offline_bonus = haven.get_bonus(haven::HavenBonusType::OfflineXpPercent);
    let sigil_offline_bonus =
        crate::stormglass::sigils::SigilBonuses::compute(&state.storm_sigils).offline_xp_percent;
    let report = process_offline_progression(
        &mut rand::rng(),
        state,
        haven_offline_bonus + sigil_offline_bonus,
    );
    if report.xp_gained > 0 {
        let hours = report.elapsed_seconds / 3600;
        let minutes = (report.elapsed_seconds % 3600) / 60;
        let away_str = if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}m", minutes)
        };
        state.combat_state.add_log_entry(
            format!("\u{2600}\u{fe0f} Welcome back! ({} away)", away_str),
            false,
            true,
        );
        state.combat_state.add_log_entry(
            format!(
                "\u{2694}\u{fe0f} +{} XP gained offline",
                crate::ui::game_common::format_number_short(report.xp_gained)
            ),
            false,
            true,
        );
        if report.total_level_ups > 0 {
            state.combat_state.add_log_entry(
                format!(
                    "\u{1f4c8} Leveled up {} times! ({} \u{2192} {})",
                    report.total_level_ups, report.level_before, report.level_after,
                ),
                false,
                true,
            );
        }
        state.ticker.push(crate::core::game_state::TickerEntry {
            icon: "\u{2600}",
            text: format!(
                "+{} XP offline",
                crate::ui::game_common::format_number_short(report.xp_gained)
            ),
            color: ratatui::style::Color::Green,
            bold: false,
            segments: None,
        });
        Some(report)
    } else {
        None
    }
}

/// Time the computer slept with a hero in play, until it is credited.
#[derive(Default)]
pub struct TimeAsleep {
    seconds: i64,
}

impl TimeAsleep {
    /// Call this every frame, before the autosave. That syncs
    /// `state.last_save_time` every 30 seconds, so a longer gap means that the
    /// program stood still.
    pub fn notice(&mut self, state: &mut GameState, now: i64) {
        let gap = now - state.last_save_time;
        if gap > 60 {
            self.seconds += gap;
            state.last_save_time = now;
        }
    }

    /// Turn the time into time away for `apply_offline_xp()`, once the
    /// welcome-back message can open. Returns whether there is any.
    pub fn hand_over(&mut self, state: &mut GameState, now: i64) -> bool {
        let seconds = std::mem::take(&mut self.seconds);
        if seconds > 0 {
            state.last_save_time = now - seconds;
        }
        seconds > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The next autosave used to overwrite the time asleep while the
    /// welcome-back message or the Time Vault was open.
    #[test]
    fn time_asleep_waits_for_an_open_message() {
        let start = 1_000_000;
        let mut state = crate::fixtures::fresh("Hero", start);
        let mut asleep = TimeAsleep::default();
        asleep.notice(&mut state, start + 60);
        assert!(!asleep.hand_over(&mut state, start + 60), "just playing");
        assert_eq!(state.last_save_time, start);

        // Two naps of an hour, each followed by autosaves, with a message open.
        let mut now = start;
        for _ in 0..2 {
            now += 3600;
            asleep.notice(&mut state, now);
            for _ in 0..3 {
                now += 30;
                asleep.notice(&mut state, now);
                state.last_save_time = now;
            }
        }
        // The message closes 10 seconds later.
        now += 10;
        asleep.notice(&mut state, now);
        assert!(asleep.hand_over(&mut state, now));
        assert_eq!(now - state.last_save_time, 2 * 3600);

        state.last_save_time = now;
        asleep.notice(&mut state, now);
        assert!(!asleep.hand_over(&mut state, now), "only once");
    }
}
