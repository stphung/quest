//! Character power rating — a single number capturing overall combat strength.
//!
//! Power = sqrt(effective_DPS × effective_HP), a geometric mean that naturally
//! balances offense and survivability. All bonus sources (equipment, enhancement,
//! prestige, Haven, god items, sigils, ascension) flow through DerivedStats and
//! CombatBonuses, so they're automatically incorporated.

use crate::character::derived_stats::DerivedStats;
use crate::combat::events::CombatBonuses;
use crate::combat::logic::{crit_stats, CritStats};
use crate::core::constants::ATTACK_INTERVAL_SECONDS;
use crate::core::game_state::GameState;
use crate::core::tick_stages::{boosted_max_hp, combat_bonuses};
use crate::items::Equipment;

/// What critical hits multiply the damage by on average.
fn average_crit_factor(derived: &DerivedStats, bonuses: &CombatBonuses) -> f64 {
    let crit = crit_stats(derived, bonuses);
    1.0 + (crit.chance_percent / 100.0) * (crit.multiplier - 1.0)
}

/// Compute the character's power rating from current stats and bonuses.
///
/// Inputs:
/// - `derived`: Base stats from attributes + equipment + enhancement levels
/// - `bonuses`: Merged combat bonuses (Haven, god items, prestige, sigils, ascension)
/// - `player_max_hp`: Fully-boosted max HP (after flat prestige HP, ascension, sigil HP%)
pub fn compute_power_rating(
    derived: &DerivedStats,
    bonuses: &CombatBonuses,
    player_max_hp: u64,
) -> f64 {
    // ── Effective damage per hit (mirrors player_attack.rs pipeline) ──
    let base_dmg = derived.physical_damage.max(derived.magic_damage) as f64;
    let after_early = base_dmg * (1.0 + bonuses.early_damage_percent / 100.0);
    let after_haven = after_early * (1.0 + bonuses.damage_percent / 100.0);
    let after_flat = after_haven + bonuses.flat_damage as f64;
    let after_asc = after_flat * bonuses.ascension_multiplier;

    // ── Effective crit factor ──
    let crit_factor = average_crit_factor(derived, bonuses);

    // ── Double strike factor ──
    let double_strike = 1.0 + bonuses.double_strike_chance / 100.0;

    // ── Hits per second (attack speed) ──
    let effective_interval = ATTACK_INTERVAL_SECONDS / (1.0 + bonuses.attack_speed_percent / 100.0);
    let hits_per_second = 1.0 / effective_interval;

    // ── Effective DPS ──
    let effective_dps = after_asc * crit_factor * double_strike * hits_per_second;

    // ── Effective HP (DR makes HP worth more) ──
    let dr = bonuses.damage_reduction_percent.min(99.0);
    let dr_factor = 1.0 / (1.0 - dr / 100.0);
    let effective_hp = player_max_hp as f64 * dr_factor;

    // ── Power = geometric mean of DPS and eHP ──
    (effective_dps * effective_hp).sqrt().round()
}

/// Combat modifiers for the current hero, using the last tick's cached bonuses.
pub fn current_combat_bonuses(state: &GameState) -> CombatBonuses {
    combat_bonuses(
        state,
        &state.cached_haven_bonuses,
        &state.cached_sigil_bonuses,
        crate::ascension::ascension_combat_multiplier(state.ascension_level),
    )
}

/// The critical hits of the hero in play, from every source, for the screens.
pub fn hero_crit_stats(state: &GameState) -> CritStats {
    let sigils = &state.cached_sigil_bonuses;
    let bonuses = combat_bonuses(state, &state.cached_haven_bonuses, sigils, 1.0);
    crit_stats(&state.cached_derived_stats, &bonuses)
}

/// How strong the hero fights with `equipment`: average damage over time × max HP.
///
/// Only for comparing equipment on the same hero, so it leaves out what no item
/// changes. Unlike [`compute_power_rating`], the number shown to the player, it
/// counts both kinds of damage and the attack speed of items, as a fight does.
pub fn fight_strength(state: &GameState, equipment: &Equipment) -> f64 {
    let derived = DerivedStats::calculate_derived_stats(
        &state.attributes,
        equipment,
        &state.cached_enhancement_levels,
    );
    let sigils = &state.cached_sigil_bonuses;
    let ascension_mult = crate::ascension::ascension_combat_multiplier(state.ascension_level);
    let bonuses = combat_bonuses(state, &state.cached_haven_bonuses, sigils, ascension_mult);

    // The order of player_attack.rs: percentages first, then the flat prestige bonus.
    let hit = derived.total_damage() as f64
        * (1.0 + bonuses.early_damage_percent / 100.0)
        * (1.0 + bonuses.damage_percent / 100.0)
        + bonuses.flat_damage as f64;
    let crit_factor = average_crit_factor(&derived, &bonuses);
    let attack_speed = derived.attack_speed_multiplier + bonuses.attack_speed_percent / 100.0;
    let max_hp = boosted_max_hp(state, derived.max_hp, sigils, ascension_mult);

    hit * crit_factor * attack_speed * max_hp as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::attributes::AttributeType;

    #[test]
    fn test_fresh_character_power() {
        let derived = DerivedStats::default();
        let bonuses = CombatBonuses::default();
        let power = compute_power_rating(&derived, &bonuses, 50);
        // Fresh character: low but positive
        assert!(power > 0.0, "Power should be positive: {}", power);
        assert!(
            power < 100.0,
            "Fresh character power should be modest: {}",
            power
        );
    }

    #[test]
    fn test_power_increases_with_ascension() {
        let derived = DerivedStats {
            physical_damage: 50,
            max_hp: 100,
            crit_chance_percent: 10,
            crit_multiplier: 2.0,
            ..DerivedStats::default()
        };
        let base_bonuses = CombatBonuses::default();
        let base_power = compute_power_rating(&derived, &base_bonuses, 100);

        let asc_bonuses = CombatBonuses {
            ascension_multiplier: 64.0,
            ..CombatBonuses::default()
        };
        // Ascension boosts HP too: 100 * 64 = 6400
        let asc_power = compute_power_rating(&derived, &asc_bonuses, 6400);

        assert!(
            asc_power > base_power * 10.0,
            "Ascension VI should dramatically increase power: base={}, asc={}",
            base_power,
            asc_power
        );
    }

    #[test]
    fn test_power_increases_with_damage() {
        let low = DerivedStats {
            physical_damage: 10,
            max_hp: 50,
            crit_chance_percent: 5,
            crit_multiplier: 2.0,
            ..DerivedStats::default()
        };
        let high = DerivedStats {
            physical_damage: 100,
            max_hp: 50,
            crit_chance_percent: 5,
            crit_multiplier: 2.0,
            ..DerivedStats::default()
        };
        let bonuses = CombatBonuses::default();
        let low_power = compute_power_rating(&low, &bonuses, 50);
        let high_power = compute_power_rating(&high, &bonuses, 50);
        assert!(high_power > low_power);
    }

    #[test]
    fn test_power_increases_with_hp() {
        let derived = DerivedStats {
            physical_damage: 50,
            max_hp: 100,
            crit_chance_percent: 5,
            crit_multiplier: 2.0,
            ..DerivedStats::default()
        };
        let bonuses = CombatBonuses::default();
        let low_hp_power = compute_power_rating(&derived, &bonuses, 100);
        let high_hp_power = compute_power_rating(&derived, &bonuses, 500);
        assert!(high_hp_power > low_hp_power);
    }

    /// The Watchtower and prestige count in the heading, and in comparing gear.
    #[test]
    fn crit_from_bonuses_counts_above_100_percent() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.attributes.set(AttributeType::Dexterity, 400);
        state.cached_derived_stats = DerivedStats::calculate_derived_stats(
            &state.attributes,
            &state.equipment,
            &state.cached_enhancement_levels,
        );
        let own = hero_crit_stats(&state);
        assert_eq!(own.multiplier, 2.0);
        assert!(own.total_percent > 100.0);
        let strength = fight_strength(&state, &state.equipment);

        state.cached_haven_bonuses.crit_chance_percent = 20.0;
        let with_watchtower = hero_crit_stats(&state);
        assert_eq!(with_watchtower.total_percent, own.total_percent + 20.0);
        assert!((with_watchtower.multiplier - 2.2).abs() < 1e-9);
        let gain = fight_strength(&state, &state.equipment) / strength;
        assert!((gain - 1.1).abs() < 1e-9, "{gain}");
    }
}
