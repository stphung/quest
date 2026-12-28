//! Offline progression processing.

use crate::core::clock::UtcTime;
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
    let mut rng = rand::rng();

    let now = UtcTime::now();
    let summary = crate::deep::missions::tick_all_missions(
        &mut deep.session,
        &mut deep.persistent,
        now,
        &mut rng,
    );

    crate::core::tick_stages::credit_deep_missions(
        &summary,
        &mut deep.persistent,
        achievements,
        &state.character_name,
    );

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

/// Process offline XP and announce it on the ticker. Returns the report if XP was gained.
pub fn apply_offline_xp(
    state: &mut GameState,
    haven: &haven::Haven,
    achievements: &mut crate::achievements::Achievements,
) -> Option<OfflineReport> {
    let haven_offline_bonus = haven.get_bonus(haven::HavenBonusType::OfflineXpPercent);
    let sigil_offline_bonus =
        crate::stormglass::sigils::SigilBonuses::compute(&state.storm_sigils).offline_xp_percent;
    let before = state.character_level;
    let report = process_offline_progression(
        &mut rand::rng(),
        state,
        haven_offline_bonus + sigil_offline_bonus,
    );
    if state.character_level > before {
        achievements.on_level_up(state.character_level, Some(&state.character_name));
    }
    if report.xp_gained > 0 {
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

    #[test]
    fn offline_levels_are_recorded_before_the_next_prestige() {
        let mut state = crate::fixtures::fresh("Hero", crate::core::clock::now_secs() - 86400);
        let mut achievements = crate::achievements::Achievements::default();
        apply_offline_xp(&mut state, &haven::Haven::new(), &mut achievements).unwrap();
        assert!(state.character_level > 1);
        assert_eq!(achievements.highest_level, state.character_level);
    }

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

    /// A Deep with one finished mission of a crew that is almost sure to win.
    fn deep_with_finished_mission(
        mission_type: crate::deep::MissionType,
        layer: u32,
    ) -> crate::deep::DeepState {
        use crate::core::clock::SignedDuration;
        use crate::deep::{MercArchetype, MercQuality, MercStatus, Mission, MissionStatus};

        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        let mut merc = crate::deep::generate_mercenary(
            1,
            MercArchetype::Vanguard,
            MercQuality::Common,
            &mut rand::rng(),
        );
        merc.power = 999_999;
        merc.resilience = 999_999;
        merc.status = MercStatus::OnMission(1);
        deep.session.roster.insert(1, merc);
        let now = UtcTime::now();
        deep.session.active_missions.push(Mission {
            id: 1,
            mission_type,
            layer,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(4),
            ends_at: now - SignedDuration::from_secs(5),
            events: Vec::new(),
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        });
        deep
    }

    /// Resolves finished missions, each in a new Deep whose fracture cap is `cap`,
    /// until one of them succeeds: even the best crew can fail.
    fn succeed_offline(
        mission_type: crate::deep::MissionType,
        layer: u32,
        cap: u32,
    ) -> (crate::deep::DeepState, crate::achievements::Achievements) {
        let state = crate::fixtures::fresh("Hero", 0);
        for _ in 0..500 {
            let mut deep = deep_with_finished_mission(mission_type, layer);
            deep.persistent.fracture_zone_cap = cap;
            let mut achievements = crate::achievements::Achievements::default();
            resolve_deep_offline(&mut deep, &mut achievements, &state);
            assert_eq!(achievements.total_deep_missions_completed, 1);
            let result = deep.session.pending_results[0].result.as_ref().unwrap();
            if matches!(result.outcome, crate::deep::MissionOutcome::Success) {
                return (deep, achievements);
            }
        }
        panic!("no {mission_type:?} succeeded");
    }

    #[test]
    fn a_breakthrough_while_away_counts_and_opens_its_region() {
        use crate::achievements::AchievementId;
        use crate::deep::MissionType::Breakthrough;

        let (deep, achievements) = succeed_offline(Breakthrough, 3, 0);
        assert_eq!(deep.persistent.fracture_zone_cap, 14);
        assert!(deep.persistent.pending_fracture_region_unlock.is_some());
        assert_eq!(achievements.highest_deep_layer, 3);
        let first = &achievements.unlocked[&AchievementId::FirstBreakthrough];
        assert_eq!(first.character_name.as_deref(), Some("Hero"));

        // The region is announced only if it is new.
        let (deep, _) = succeed_offline(Breakthrough, 3, 17);
        assert_eq!(deep.persistent.fracture_zone_cap, 17);
        assert!(deep.persistent.pending_fracture_region_unlock.is_none());

        // Layer 4 opens none.
        let (deep, achievements) = succeed_offline(Breakthrough, 4, 0);
        assert_eq!(deep.persistent.fracture_zone_cap, 0);
        assert!(deep.persistent.pending_fracture_region_unlock.is_none());
        assert_eq!(achievements.highest_deep_layer, 4);
    }

    #[test]
    fn a_gateway_opened_while_away_is_an_achievement() {
        use crate::achievements::AchievementId;

        let gateway = crate::deep::MissionType::GatewayExpedition;
        let (deep, achievements) = succeed_offline(gateway, 30, 26);
        assert!(achievements.is_unlocked(AchievementId::GatewayOpened));
        // It clears Layer 30 as well.
        assert_eq!(achievements.highest_deep_layer, 30);
        assert_eq!(deep.persistent.fracture_zone_cap, 30);
    }
}
