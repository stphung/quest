//! What a squad brings to a mission: its Power, the chance of success, the time
//! and the Warband Marks.
//!
//! [`squad_forecast`] is the one place that works these out. The launch screens
//! show its figures and `missions::launch_mission` uses them, so a mission takes
//! the time that the player saw.

use crate::deep::economy::{compute_mark_reward_with_expertise, MarkRewardParams};
use crate::deep::layers::mission_power_threshold;
use crate::deep::missions::{effective_duration_secs, FREE_SUPPLY_RUN_MIN_DURATION_SECS};
use crate::deep::types::{
    AvailableMission, DeepPersistent, DeepSession, Infrastructure, LayerTier, MercArchetype,
    Mercenary, MissionOutcome, MissionType,
};

/// Extra Power, in percent, of a squad with the recommended class in it.
pub const RECOMMENDED_CLASS_POWER_PERCENT: u32 = 10;
/// Time, in percent, that a Scout or a Saboteur saves. It counts once per squad.
pub const FAST_CLASS_TIME_PERCENT: u32 = 10;
/// From this multiple of the recommended Power on, a squad is overpowered.
pub const OVERPOWERED_RATIO: f64 = 1.5;
/// Time, in percent, that an overpowered squad saves on a mission that can fail.
pub const OVERPOWERED_TIME_PERCENT: u32 = 10;
/// How much less likely, in percent, a Medic makes harm for everybody else.
pub const MEDIC_HARM_PERCENT: u32 = 20;
/// How much less likely, in percent, a Vanguard makes harm for the whole squad.
pub const VANGUARD_HARM_PERCENT: u32 = 20;
/// Resilience beyond this doesn't lower the chance of harm any further.
pub const RESILIENCE_CAP: u32 = 40;
/// Extra Marks, in percent, for each point of Expertise of the best member.
pub const EXPERTISE_MARKS_PERCENT: f64 = 0.5;

/// Whether a mission of this type can end in anything but a success.
pub fn can_fail(mission_type: MissionType) -> bool {
    !matches!(
        mission_type,
        MissionType::SupplyRun | MissionType::Construction(_)
    )
}

/// Whether a squad can shorten a mission of this type. The Gateway Expedition
/// always takes the same time.
pub fn squad_changes_time(mission_type: MissionType) -> bool {
    mission_type != MissionType::GatewayExpedition
}

/// Combined Power of a squad, with the bonus for the recommended class.
pub fn squad_power(squad: &[&Mercenary], recommended: Option<MercArchetype>) -> u32 {
    let total: u32 = squad.iter().map(|m| m.effective_power()).sum();
    if recommended.is_some_and(|class| has_class(squad, class)) {
        total * (100 + RECOMMENDED_CLASS_POWER_PERCENT) / 100
    } else {
        total
    }
}

/// Whether somebody in the squad has this class.
pub fn has_class(squad: &[&Mercenary], class: MercArchetype) -> bool {
    squad.iter().any(|m| m.archetype == class)
}

/// Expertise of the best member. Only this one counts for the Marks.
pub fn best_expertise(squad: &[&Mercenary]) -> u32 {
    squad.iter().map(|m| m.expertise).max().unwrap_or(0)
}

/// Chance (0.0–1.0) that a mission which can fail ends in a full success, for a
/// squad with `power_ratio` times the recommended Power.
pub fn success_chance(power_ratio: f64) -> f64 {
    if power_ratio >= OVERPOWERED_RATIO {
        0.95
    } else if power_ratio >= 1.0 {
        (0.60 + power_ratio * 0.25).clamp(0.60, 0.90)
    } else if power_ratio >= 0.75 {
        0.30
    } else {
        0.0
    }
}

/// Chance (0.0–1.0) that a mission which can fail fails outright. The rest are
/// partial successes.
pub fn failure_chance(power_ratio: f64) -> f64 {
    if power_ratio >= 1.0 {
        0.0
    } else if power_ratio >= 0.75 {
        0.20
    } else {
        0.50
    }
}

/// Time a mission on offer takes before the squad changes it.
///
/// Worked out from the Layer as it is now, so an Outpost, a Bridge or a new
/// familiarity level counts at once.
pub fn offer_duration_secs(offer: &AvailableMission, persistent: &DeepPersistent) -> u64 {
    let secs = effective_duration_secs(
        LayerTier::from_layer(offer.layer),
        offer.mission_type,
        offer.layer,
        persistent,
    );
    at_least_free_supply_run(offer, secs)
}

/// Free Supply Runs are intentionally slower than paid ones.
fn at_least_free_supply_run(offer: &AvailableMission, secs: u64) -> u64 {
    if offer.mission_type == MissionType::SupplyRun && offer.marks_cost == 0 {
        secs.max(FREE_SUPPLY_RUN_MIN_DURATION_SECS)
    } else {
        secs
    }
}

/// What a squad can expect from a mission on offer.
#[derive(Debug, Clone, PartialEq)]
pub struct SquadForecast {
    /// Combined Power, with the bonus for the recommended class.
    pub power: u32,
    /// Power the mission recommends.
    pub recommended_power: u32,
    /// Whether the recommended class is in the squad and adds to `power`.
    pub has_recommended_class: bool,
    /// Whether the squad has so much Power that the mission takes less time.
    pub overpowered: bool,
    /// Chance (0.0–1.0) of a full success.
    pub success_chance: f64,
    /// Time from launch to the end of the mission.
    pub duration_secs: u64,
    /// Lowest and highest Marks for a full success.
    pub marks: (u32, u32),
    /// Expertise of the best member. Its bonus is already in `marks`.
    pub expertise: u32,
}

impl SquadForecast {
    /// Power as a multiple of the recommended Power.
    pub fn power_ratio(&self) -> f64 {
        self.power as f64 / self.recommended_power.max(1) as f64
    }

    /// Power in percent of the recommended Power, rounded down.
    pub fn power_percent(&self) -> u32 {
        self.power * 100 / self.recommended_power.max(1)
    }
}

/// Work out what `squad` can expect from `offer` if it left now.
pub fn squad_forecast(
    offer: &AvailableMission,
    squad: &[u64],
    session: &DeepSession,
    persistent: &DeepPersistent,
) -> SquadForecast {
    let members: Vec<&Mercenary> = squad
        .iter()
        .filter_map(|&id| session.find_merc(id))
        .collect();
    let risky = can_fail(offer.mission_type);

    let recommended = offer.recommended_archetype.filter(|_| risky);
    let power = squad_power(&members, recommended);
    let recommended_power = mission_power_threshold(offer.layer, offer.mission_type);
    let ratio = power as f64 / recommended_power.max(1) as f64;
    let overpowered = risky && ratio >= OVERPOWERED_RATIO;

    let mut duration_secs = offer_duration_secs(offer, persistent);
    if squad_changes_time(offer.mission_type) {
        if has_class(&members, MercArchetype::Scout) || has_class(&members, MercArchetype::Saboteur)
        {
            duration_secs = less_percent(duration_secs, FAST_CLASS_TIME_PERCENT);
        }
        if overpowered {
            duration_secs = less_percent(duration_secs, OVERPOWERED_TIME_PERCENT);
        }
        duration_secs = at_least_free_supply_run(offer, duration_secs);
    }

    let record = persistent.layer_record(offer.layer);
    let expertise = best_expertise(&members);
    let marks_at = |rng_variance: f64| {
        compute_mark_reward_with_expertise(
            &MarkRewardParams {
                mission_type: offer.mission_type,
                layer: offer.layer,
                familiarity: record.map_or(0, |r| r.familiarity),
                has_supply_cache: record
                    .is_some_and(|r| r.has_infrastructure(Infrastructure::SupplyCache)),
                outcome: MissionOutcome::Success,
                rng_variance,
            },
            expertise,
        )
    };

    SquadForecast {
        power,
        recommended_power,
        has_recommended_class: recommended.is_some_and(|class| has_class(&members, class)),
        overpowered,
        success_chance: if risky { success_chance(ratio) } else { 1.0 },
        duration_secs,
        marks: (marks_at(0.0), marks_at(1.0)),
        expertise,
    }
}

fn less_percent(value: u64, percent: u32) -> u64 {
    value * (100 - percent as u64) / 100
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::{SignedDuration, UtcTime};
    use crate::deep::missions::{launch_mission, maybe_refresh_mission_pool};
    use crate::deep::{build_infrastructure, mark_layer_cleared, MercQuality, MercStatus};
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn merc(id: u64, archetype: MercArchetype, power: u32, expertise: u32) -> Mercenary {
        Mercenary {
            id,
            name: format!("Merc {id}"),
            archetype,
            power,
            resilience: 10,
            expertise,
            level: 1,
            missions_completed: 0,
            quality: MercQuality::Common,
            status: MercStatus::Available,
        }
    }

    fn session(mercs: Vec<Mercenary>) -> DeepSession {
        DeepSession {
            warband_marks: 100_000,
            roster: mercs.into_iter().map(|m| (m.id, m)).collect(),
            ..DeepSession::default()
        }
    }

    fn offer(
        mission_type: MissionType,
        layer: u32,
        recommended: Option<MercArchetype>,
    ) -> AvailableMission {
        AvailableMission {
            mission_type,
            layer,
            duration_secs: 0,
            min_squad_power: mission_power_threshold(layer, mission_type),
            required_archetype: None,
            recommended_archetype: recommended,
            marks_cost: 10,
            description: String::new(),
        }
    }

    // Layer 5: an Expedition recommends 70 Power and takes 9 hours.
    const HOURS: u64 = 3600;

    #[test]
    fn recommended_class_adds_power_and_can_decide_the_chance_and_the_time() {
        use MercArchetype::{Arcanist, Vanguard};
        let deep = DeepPersistent::new();
        let session = session(vec![merc(1, Vanguard, 96, 0)]);
        let forecast = |recommended| {
            let offer = offer(MissionType::Expedition, 5, Some(recommended));
            squad_forecast(&offer, &[1], &session, &deep)
        };

        let other = forecast(Arcanist);
        assert_eq!(other.power, 96);
        assert!(!other.has_recommended_class && !other.overpowered);
        assert_eq!(other.duration_secs, 9 * HOURS);

        // 96 + 10% = 105, which is 150% of 70.
        let starred = forecast(Vanguard);
        assert_eq!(starred.power, 105);
        assert!(starred.has_recommended_class && starred.overpowered);
        assert_eq!(starred.success_chance, 0.95);
        assert_eq!(starred.duration_secs, 9 * HOURS * 9 / 10);

        // Nothing where nothing can go wrong.
        let supply_run = offer(MissionType::SupplyRun, 5, Some(Vanguard));
        let safe = squad_forecast(&supply_run, &[1], &session, &deep);
        assert_eq!(safe.power, 96);
        assert!(!safe.has_recommended_class);
    }

    #[test]
    fn scouts_and_saboteurs_save_time_once_and_add_to_the_cut_for_power() {
        use MercArchetype::{Saboteur, Scout, Vanguard};
        let deep = DeepPersistent::new();
        let session = session(vec![
            merc(1, Scout, 35, 0),
            merc(2, Saboteur, 35, 0),
            merc(3, Vanguard, 35, 0),
        ]);
        let secs = |mission_type, squad: &[u64]| {
            squad_forecast(&offer(mission_type, 5, None), squad, &session, &deep).duration_secs
        };

        let base = 9 * HOURS;
        assert_eq!(secs(MissionType::Expedition, &[3]), base);
        assert_eq!(secs(MissionType::Expedition, &[1]), base * 9 / 10);
        assert_eq!(secs(MissionType::Expedition, &[2]), base * 9 / 10);
        assert_eq!(secs(MissionType::Expedition, &[1, 2]), base * 9 / 10);
        assert_eq!(secs(MissionType::Expedition, &[1, 2, 3]), base * 81 / 100);

        // Spare Power saves nothing where nothing can go wrong.
        let supply = 2 * HOURS;
        assert_eq!(secs(MissionType::SupplyRun, &[2, 3]), supply * 9 / 10);
        assert_eq!(secs(MissionType::SupplyRun, &[3]), supply);
    }

    #[test]
    fn the_gateway_takes_72_hours_whatever_the_squad() {
        let deep = DeepPersistent::new();
        let session = session(vec![merc(1, MercArchetype::Scout, 100_000, 0)]);
        let gateway = offer(MissionType::GatewayExpedition, 30, None);
        let forecast = squad_forecast(&gateway, &[1], &session, &deep);
        assert_eq!(forecast.duration_secs, 72 * HOURS);
        assert_eq!(forecast.success_chance, 0.95);
    }

    #[test]
    fn a_free_supply_run_stays_slow() {
        let deep = DeepPersistent::new();
        let session = session(vec![merc(1, MercArchetype::Scout, 10, 0)]);
        let mut free = offer(MissionType::SupplyRun, 8, None);
        assert_eq!(
            squad_forecast(&free, &[1], &session, &deep).duration_secs,
            3 * HOURS * 9 / 10
        );
        free.marks_cost = 0;
        assert_eq!(
            squad_forecast(&free, &[1], &session, &deep).duration_secs,
            3 * HOURS
        );
    }

    #[test]
    fn only_the_best_expertise_adds_marks() {
        let deep = DeepPersistent::new();
        let session = session(vec![
            merc(1, MercArchetype::Vanguard, 10, 0),
            merc(2, MercArchetype::Arcanist, 10, 40),
            merc(3, MercArchetype::Arcanist, 10, 20),
        ]);
        let expedition = offer(MissionType::Expedition, 5, None);
        let marks = |squad: &[u64]| squad_forecast(&expedition, squad, &session, &deep).marks;

        // 185 base Marks, 15% up or down.
        assert_eq!(marks(&[1]), (157, 213));
        // 40 points are 20% more, and the second Arcanist changes nothing.
        assert_eq!(marks(&[1, 2]), (189, 255));
        assert_eq!(marks(&[1, 2, 3]), (189, 255));
    }

    #[test]
    fn a_new_outpost_shortens_the_offer_the_forecast_and_the_launch() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let now = UtcTime::now();
        let mut deep = DeepPersistent::new();
        mark_layer_cleared(&mut deep, 1);
        let mut session = session(vec![merc(1, MercArchetype::Scout, 1, 0)]);
        maybe_refresh_mission_pool(&mut session, &deep, now, &mut rng);

        let find = |session: &DeepSession| {
            session
                .available_missions
                .iter()
                .position(|m| m.layer == 1 && m.mission_type == MissionType::Expedition)
                .unwrap()
        };
        let index = find(&session);
        assert_eq!(session.available_missions[index].duration_secs, 3 * HOURS);

        build_infrastructure(deep.layer_record_mut(1), Infrastructure::Outpost).unwrap();
        // At once, before the list is looked after.
        let offer = &session.available_missions[index];
        assert_eq!(offer_duration_secs(offer, &deep), 3 * HOURS * 3 / 4);

        // The list follows without being drawn anew, and then settles.
        assert!(maybe_refresh_mission_pool(
            &mut session,
            &deep,
            now,
            &mut rng
        ));
        assert!(!maybe_refresh_mission_pool(
            &mut session,
            &deep,
            now,
            &mut rng
        ));
        let index = find(&session);
        let offer = &session.available_missions[index];
        assert_eq!(offer.duration_secs, 3 * HOURS * 3 / 4);

        // Launching gives the time of the forecast, and that is settled from then on.
        let shown = squad_forecast(offer, &[1], &session, &deep).duration_secs;
        assert_eq!(shown, 3 * HOURS * 3 / 4 * 9 / 10);
        let recommended = offer.recommended_archetype;
        launch_mission(&mut session, &mut deep, index, &[1], now).unwrap();
        assert_eq!(
            session.active_missions[0].ends_at,
            now + SignedDuration::from_secs(shown as i64)
        );
        assert!(recommended.is_some());
        assert_eq!(
            session.active_missions[0].recommended_archetype,
            recommended
        );
    }
}
