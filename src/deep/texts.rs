//! What the screens of The Deep say about its rules, as plain text.
//!
//! The numbers come from the constants of the rules, so the texts follow a
//! balance change. Colours and places are up to the screens in `src/ui`.

use super::layers::{
    bridges_before, layer_gets_missions, waits_for_gateway, FamiliarityLevel, BRIDGE_MAX_COUNT,
    BRIDGE_TIME_PERCENT, MISSION_LAYERS_BEHIND_FRONTIER, SUPPLY_CACHE_MARKS_PERCENT,
    WATCHTOWER_FAMILIARITY,
};
use super::squad::{
    can_fail, failure_chance, squad_changes_time, SquadForecast, EXPERTISE_MARKS_PERCENT,
    FAST_CLASS_TIME_PERCENT, MEDIC_HARM_PERCENT, OVERPOWERED_TIME_PERCENT,
    RECOMMENDED_CLASS_POWER_PERCENT, RESILIENCE_CAP, VANGUARD_HARM_PERCENT,
};
use super::types::{
    effective_concurrent_missions, AvailableMission, DeepPersistent, GuildRank, Infrastructure,
    MercArchetype, MissionType, EXTRA_SLOT_LAYER, GATEWAY_LAYER,
};

// ── Mercenaries ───────────────────────────────────────────────────────────────

/// What a class does for its squad.
pub fn class_effect(class: MercArchetype) -> String {
    match class {
        MercArchetype::Vanguard => format!("{VANGUARD_HARM_PERCENT}% less harm to the whole squad"),
        MercArchetype::Scout | MercArchetype::Saboteur => {
            format!("{FAST_CLASS_TIME_PERCENT}% less time, once per squad")
        }
        MercArchetype::Arcanist => "Best Expertise, so more Marks".to_string(),
        MercArchetype::Medic => format!("No losses, non-Medics -{MEDIC_HARM_PERCENT}% harm"),
    }
}

/// How far Resilience helps.
pub fn resilience_note() -> String {
    format!("counts up to {RESILIENCE_CAP}")
}

/// What this much Expertise is worth, if nobody in the squad has more.
pub fn expertise_effect(expertise: u32) -> String {
    format!("+{}% Marks", expertise as f64 * EXPERTISE_MARKS_PERCENT)
}

/// What to do about a full roster.
pub fn roster_full_advice(rank: GuildRank) -> String {
    if rank.can_advance() {
        "Upgrade Guild Rank for more slots".to_string()
    } else {
        format!("{} mercs is the most you can have", rank.max_roster())
    }
}

// ── Missions ──────────────────────────────────────────────────────────────────

/// What a type of mission is for.
pub fn mission_hint(mission_type: MissionType) -> &'static str {
    match mission_type {
        MissionType::SupplyRun => "Baseline run: best Warband Marks per hour on cleared ground",
        MissionType::Recon => "Quick scout: raises Familiarity efficiently to cut future times",
        MissionType::Expedition => "Deep push: best Familiarity per mission, with more risk",
        MissionType::Breakthrough => "Progression run: clears the frontier to open next layer",
        MissionType::GatewayExpedition => {
            "Opens the sealed Gateway. Layer 30 needs no Breakthrough"
        }
        MissionType::Construction(_) => "Builds infrastructure \u{2014} survives prestige",
    }
}

/// What the recommended class adds. `None` for a mission that can't fail.
pub fn recommended_class_hint(offer: &AvailableMission) -> Option<String> {
    let class = offer.recommended_archetype?;
    can_fail(offer.mission_type).then(|| {
        format!(
            "{} adds {RECOMMENDED_CLASS_POWER_PERCENT}% Power",
            class.display_name()
        )
    })
}

/// How a mission is likely to end for this squad, and what spare Power saves.
pub fn forecast_text(mission_type: MissionType, forecast: &SquadForecast) -> String {
    if !can_fail(mission_type) {
        return "Always succeeds".to_string();
    }
    let percent = |chance: f64| format!("{:.0}%", chance * 100.0);
    let success = match forecast.success_chance {
        0.0 => "No success".to_string(),
        chance => format!("{} success", percent(chance)),
    };
    let failure = failure_chance(forecast.power_ratio());
    if failure > 0.0 {
        format!("{success}, {} failure", percent(failure))
    } else if forecast.overpowered && squad_changes_time(mission_type) {
        format!("{success}, {OVERPOWERED_TIME_PERCENT}% less time")
    } else {
        success
    }
}

/// Said when all mission slots are in use: what brings the next one, if
/// anything does.
pub fn mission_slots_full_text(active: u32, persistent: &DeepPersistent) -> String {
    let deepest = persistent.deepest_layer_reached;
    let now = effective_concurrent_missions(persistent.guild_rank, deepest);
    let full = format!("All mission slots are in use ({active}/{now}).");
    if effective_concurrent_missions(persistent.guild_rank, EXTRA_SLOT_LAYER) > now {
        return format!("{full} Clear Layer {EXTRA_SLOT_LAYER} for one more.");
    }
    let next = std::iter::successors(persistent.guild_rank.next(), |rank| rank.next())
        .find(|&rank| effective_concurrent_missions(rank, deepest) > now);
    match next {
        Some(rank) => format!("{full} Guild Rank {} brings one more.", rank.0),
        None => full,
    }
}

// ── Layers ────────────────────────────────────────────────────────────────────

/// What a familiarity level does for missions on its Layer.
pub fn familiarity_effect(level: FamiliarityLevel) -> String {
    let change = |factor: f64| ((factor - 1.0) * 100.0).round() as i32;
    let time = change(level.duration_factor());
    let marks = change(level.mark_yield_multiplier());
    match (time, marks) {
        (0, 0) => "No bonus yet".to_string(),
        (time, 0) => format!("{time:+}% mission time"),
        (time, marks) => format!("{time:+}% mission time, {marks:+}% Marks"),
    }
}

/// What a building does, and for which Layer.
pub fn building_effect(building: Infrastructure) -> String {
    match building {
        Infrastructure::Outpost => format!(
            "-{:.0}% time on this Layer",
            building.duration_reduction() * 100.0
        ),
        Infrastructure::SupplyCache => {
            format!("+{SUPPLY_CACHE_MARKS_PERCENT}% Supply Run Marks here")
        }
        Infrastructure::Watchtower => format!("+{WATCHTOWER_FAMILIARITY} familiarity here, once"),
        Infrastructure::Bridge => format!("-{BRIDGE_TIME_PERCENT}% time on deeper Layers"),
    }
}

/// Construction itself raises familiarity before the tower takes effect.
pub fn building_offer(persistent: &DeepPersistent, building: Infrastructure, layer: u32) -> String {
    if building == Infrastructure::Watchtower {
        let familiarity = persistent
            .layer_record(layer)
            .map_or(0, |record| record.familiarity);
        let after = familiarity
            .saturating_add(super::layers::familiarity_gain(MissionType::Construction(
                building,
            )))
            .min(100);
        if FamiliarityLevel::from_familiarity(after) == FamiliarityLevel::Mastered {
            return "No further tier bonus".into();
        }
        let gain = WATCHTOWER_FAMILIARITY.min(100 - after);
        return format!("+{gain} familiarity here, once");
    }
    building_effect(building)
}

/// How long a new building on `layer` would be of use.
pub fn building_lasts(persistent: &DeepPersistent, building: Infrastructure, layer: u32) -> String {
    match building {
        Infrastructure::Bridge if bridges_before(persistent, u32::MAX) >= BRIDGE_MAX_COUNT => {
            format!("No use: only {BRIDGE_MAX_COUNT} Bridges count")
        }
        Infrastructure::Bridge => format!("Of use for good, up to {BRIDGE_MAX_COUNT}"),
        _ => format!("Of use until Layer {} is cleared", last_clear(layer)),
    }
}

/// What Bridges on the Layers before `layer` do for missions here.
pub fn bridges_effect(persistent: &DeepPersistent, layer: u32) -> Option<String> {
    let bridges = bridges_before(persistent, layer);
    (bridges > 0).then(|| {
        format!(
            "-{}% time here from {bridges} earlier Bridge{}",
            bridges.min(BRIDGE_MAX_COUNT) * BRIDGE_TIME_PERCENT,
            if bridges == 1 { "" } else { "s" }
        )
    })
}

/// Whether, and how long, a cleared Layer still gets missions, or what the
/// frontier waits for.
pub fn layer_outlook(persistent: &DeepPersistent, layer: u32) -> String {
    if waits_for_gateway(persistent, layer) {
        format!("Open the Gateway on Layer {GATEWAY_LAYER} first.")
    } else if layer_gets_missions(persistent, layer) {
        format!(
            "Missions here end once Layer {} is cleared.",
            last_clear(layer)
        )
    } else if layer == GATEWAY_LAYER && !persistent.gateway_opened {
        "Only the Gateway Expedition is left here.".to_string()
    } else if persistent
        .layer_record(layer)
        .is_some_and(|r| r.has_infrastructure(Infrastructure::Bridge))
    {
        if bridges_before(persistent, u32::MAX) > BRIDGE_MAX_COUNT {
            format!("No more missions here. Only {BRIDGE_MAX_COUNT} Bridges count.")
        } else {
            "No more missions here, but the Bridge helps.".to_string()
        }
    } else {
        "No more missions here.".to_string()
    }
}

/// The Layer whose clearing takes `layer` off the list of missions.
fn last_clear(layer: u32) -> u32 {
    layer + MISSION_LAYERS_BEHIND_FRONTIER
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep::{clearing_mission, mark_layer_cleared, DeepState};

    fn at_rank(rank: u8, deepest: u32) -> DeepPersistent {
        let mut persistent = DeepPersistent::new();
        persistent.guild_rank = GuildRank(rank);
        persistent.deepest_layer_reached = deepest;
        persistent
    }

    /// The advice has to be true: whatever it names really brings a slot.
    #[test]
    fn full_mission_slots_name_what_brings_the_next_one() {
        let full = |rank, deepest| mission_slots_full_text(1, &at_rank(rank, deepest));
        assert!(full(1, 0).ends_with("Clear Layer 3 for one more."));
        assert!(full(1, 3).ends_with("Guild Rank 4 brings one more."));
        assert!(full(2, 7).ends_with("Guild Rank 4 brings one more."));
        assert!(full(3, 13).ends_with("Guild Rank 4 brings one more."));
        assert!(full(4, 19).ends_with("Guild Rank 5 brings one more."));
        assert!(full(5, 40).ends_with("(1/4)."));
    }

    #[test]
    fn a_full_roster_at_the_highest_rank_gets_no_advice_to_rank_up() {
        assert!(roster_full_advice(GuildRank(4)).contains("Guild Rank"));
        let top = roster_full_advice(GuildRank::MAX);
        assert!(top.contains("15") && !top.contains("Guild Rank"), "{top}");
    }

    /// The announced end of missions on a Layer is the real one.
    #[test]
    fn outlook_names_the_clear_that_ends_missions_on_a_layer() {
        let mut deep = DeepState::new().persistent;
        for layer in 1..=6 {
            mark_layer_cleared(&mut deep, layer);
        }
        assert!(layer_gets_missions(&deep, 5));
        assert!(layer_outlook(&deep, 5).contains("Layer 7"));
        assert!(building_lasts(&deep, Infrastructure::Outpost, 5).contains("Layer 7"));
        mark_layer_cleared(&mut deep, 7);
        assert!(!layer_gets_missions(&deep, 5));
        assert_eq!(layer_outlook(&deep, 5), "No more missions here.");
        deep.layer_record_mut(5)
            .infrastructure
            .push(Infrastructure::Bridge);
        assert!(layer_outlook(&deep, 5).contains("Bridge"));

        // A Bridge helps the Layers after its own.
        assert_eq!(bridges_effect(&deep, 5), None);
        assert!(bridges_effect(&deep, 6).unwrap().starts_with("-2%"));
    }

    #[test]
    fn a_bridge_beyond_the_fifteenth_is_not_sold_as_useful() {
        let mut deep = DeepState::new().persistent;
        for layer in 1..=17 {
            mark_layer_cleared(&mut deep, layer);
        }
        let bridge = |deep: &mut DeepPersistent, layer| {
            deep.layer_record_mut(layer)
                .infrastructure
                .push(Infrastructure::Bridge);
        };
        for layer in 1..=14 {
            bridge(&mut deep, layer);
        }
        let offer = |deep: &DeepPersistent| building_lasts(deep, Infrastructure::Bridge, 17);
        assert_eq!(offer(&deep), "Of use for good, up to 15");
        bridge(&mut deep, 15);
        assert_eq!(offer(&deep), "No use: only 15 Bridges count");
        assert!(layer_outlook(&deep, 1).contains("the Bridge helps"));
        bridge(&mut deep, 17);
        assert!(layer_outlook(&deep, 1).contains("Only 15 Bridges count"));
        assert!(bridges_effect(&deep, 18).unwrap().starts_with("-30%"));
    }

    /// An older guild may be past Layer 30 with the Gateway closed. The Gateway
    /// Expedition is then on offer, and no Breakthrough.
    #[test]
    fn past_a_closed_gateway_the_frontier_names_the_gateway() {
        let mut deep = DeepState::new().persistent;
        for layer in 1..=30 {
            mark_layer_cleared(&mut deep, layer);
        }
        assert_eq!(clearing_mission(&deep, 31), None);
        assert_eq!(
            clearing_mission(&deep, 30),
            Some(MissionType::GatewayExpedition)
        );
        assert_eq!(
            layer_outlook(&deep, 31),
            "Open the Gateway on Layer 30 first."
        );
        deep.gateway_opened = true;
        assert_eq!(clearing_mission(&deep, 31), Some(MissionType::Breakthrough));
        assert!(!waits_for_gateway(&deep, 31));
    }

    /// Texts of a detail panel in a terminal of 80 columns.
    #[test]
    fn watchtower_counts_the_build_missions_own_gain() {
        let mut deep = DeepPersistent::new();
        for (before, expected) in [
            (0, "+40"),
            (69, "+26"),
            (70, "No further"),
            (100, "No further"),
        ] {
            deep.layer_record_mut(1).familiarity = before;
            assert!(building_offer(&deep, Infrastructure::Watchtower, 1).starts_with(expected));
        }
    }

    #[test]
    fn texts_fit_the_detail_panels() {
        for &class in MercArchetype::ALL {
            assert!(class_effect(class).chars().count() <= 34, "{class:?}");
        }
        for &building in Infrastructure::ALL {
            assert!(
                building_effect(building).chars().count() <= 26,
                "{building:?}"
            );
        }
    }
}
