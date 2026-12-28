use super::events::CombatBonuses;
use crate::character::derived_stats::DerivedStats;
use crate::core::constants::*;
use crate::core::game_state::GameState;
use crate::dungeon::types::RoomType;
use crate::zones::get_zone;

/// Seconds between the hero's attacks. Attack speed from items multiplies the rate;
/// God Items and Storm Sigils add to that multiplier.
pub fn effective_player_attack_interval(item_multiplier: f64, bonus_percent: f64) -> f64 {
    ATTACK_INTERVAL_SECONDS / (item_multiplier + bonus_percent / 100.0)
}

/// What the player is told beside a crit bonus. See [`CritStats`].
pub const CRIT_EXCESS_NOTE: &str = "What goes above 100% adds to critical damage";

/// The hero's critical hits with every source counted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CritStats {
    /// Everything added up. Can be above 100.
    pub total_percent: f64,
    /// The chance that a hit is critical, at most 100.
    pub chance_percent: f64,
    /// What a critical hit multiplies the damage by. Each point that the
    /// bonuses (Watchtower, sigils, prestige) put above 100 adds 0.01, so that
    /// none of them is ever wasted. Dexterity and gear don't count here: late in
    /// the game they alone reach several hundred.
    pub multiplier: f64,
}

/// Adds up the hero's crit from attributes, gear and `bonuses`.
pub fn crit_stats(derived: &DerivedStats, bonuses: &CombatBonuses) -> CritStats {
    let total_percent = derived.crit_chance_percent as f64 + bonuses.crit_chance_percent;
    let excess = (total_percent - 100.0).clamp(0.0, bonuses.crit_chance_percent.max(0.0));
    CritStats {
        total_percent,
        chance_percent: total_percent.min(100.0),
        multiplier: derived.crit_multiplier + excess / 100.0,
    }
}

/// Damage before the critical hit roll, shared with the fight display.
pub fn player_hit(state: &GameState, derived: &DerivedStats, bonuses: &CombatBonuses) -> u64 {
    // 1. Base damage from DerivedStats (STR/INT + equipment)
    let base_damage = derived.total_damage();
    // 1b. Apply early damage percent (e.g. Giant's Might): +% base damage
    let early_boosted_damage =
        (base_damage as f64 * (1.0 + bonuses.early_damage_percent / 100.0)) as u64;
    // 2. Apply damage percent multiplier (e.g. Haven Armory): +% damage
    let boosted_damage =
        (early_boosted_damage as f64 * (1.0 + bonuses.damage_percent / 100.0)) as u64;
    // 3. Apply flat damage bonus (e.g. prestige), added after % bonuses, before defense
    let pre_defense_damage = boosted_damage.saturating_add(bonuses.flat_damage);
    // 4. Apply Ascension multiplier to damage
    let pre_crit_damage = (pre_defense_damage as f64 * bonuses.ascension_multiplier) as u64;
    // 5. Apply enemy defense: min damage floor of 1
    let enemy_def = state
        .combat_state
        .current_enemy
        .as_ref()
        .map_or(0, |e| e.defense);
    pre_crit_damage.saturating_sub(enemy_def).max(1)
}

/// Incoming damage after defense and damage reduction.
pub fn enemy_hit(damage: u64, derived: &DerivedStats, bonuses: &CombatBonuses) -> u64 {
    let base_defense = derived.defense.saturating_add(bonuses.flat_defense);
    let total_defense = (base_defense as f64 * bonuses.ascension_multiplier) as u64;
    let base_damage = damage.saturating_sub(total_defense).max(1);
    // Apply damage reduction (e.g. Divine Bulwark)
    if bonuses.damage_reduction_percent > 0.0 {
        (((base_damage as f64) * (1.0 - bonuses.damage_reduction_percent / 100.0)) as u64).max(1)
    } else {
        base_damage
    }
}

/// Seconds a timer may be short of its interval and still count as full. Sums
/// of 0.1 are not exact.
const TIMER_SLACK_SECONDS: f64 = 1e-6;

pub(crate) fn timer_is_full(timer: f64, interval: f64) -> bool {
    timer + TIMER_SLACK_SECONDS >= interval
}

/// What a full timer keeps for the next round: the part of the last tick that
/// it did not need. Without it, every interval would be rounded up to a whole
/// tick, and small speed bonuses would do nothing. A whole tick or more is not
/// a remainder but time in which there was nothing to attack.
pub(crate) fn timer_remainder(timer: f64, interval: f64) -> f64 {
    let remainder = timer - interval;
    let tick = TICK_INTERVAL_MS as f64 / 1000.0;
    if (0.0..tick).contains(&remainder) {
        remainder
    } else {
        0.0
    }
}

/// Calculates the effective enemy attack interval for the current encounter.
/// Uses fixed constants per enemy tier (game design doc values).
pub fn effective_enemy_attack_interval(state: &GameState) -> f64 {
    // Check dungeon room type first
    if let Some(dungeon) = &state.active_dungeon {
        if let Some(room) = dungeon.current_room() {
            return match room.room_type {
                RoomType::Boss => ENEMY_DUNGEON_BOSS_ATTACK_INTERVAL_SECONDS,
                RoomType::Elite => ENEMY_DUNGEON_ELITE_ATTACK_INTERVAL_SECONDS,
                _ => ENEMY_ATTACK_INTERVAL_SECONDS,
            };
        }
    }

    // Overworld boss
    if state.zone_progression.fighting_boss {
        // Check if this is a zone boss (last subzone of the zone).
        // Zone ids are contiguous, so use the O(1) index lookup instead of
        // scanning all 50 zones on every combat tick of a boss fight.
        let is_zone_boss = get_zone(state.zone_progression.current_zone_id).is_some_and(|zone| {
            state.zone_progression.current_subzone_id == zone.subzones.len() as u32
        });
        if is_zone_boss {
            return ENEMY_ZONE_BOSS_ATTACK_INTERVAL_SECONDS;
        }
        return ENEMY_BOSS_ATTACK_INTERVAL_SECONDS;
    }

    // Normal mob
    ENEMY_ATTACK_INTERVAL_SECONDS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::Achievements;
    use crate::combat::orchestration::update_combat;
    use crate::combat::{CombatEvent, Enemy};
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn derived(crit_chance_percent: u64) -> DerivedStats {
        DerivedStats {
            crit_chance_percent,
            ..DerivedStats::default()
        }
    }

    fn crit_bonus(crit_chance_percent: f64) -> CombatBonuses {
        CombatBonuses {
            crit_chance_percent,
            ..CombatBonuses::default()
        }
    }

    #[test]
    fn crit_above_100_percent_becomes_crit_damage() {
        let below = crit_stats(&derived(60), &crit_bonus(27.5));
        assert_eq!((below.total_percent, below.chance_percent), (87.5, 87.5));
        assert_eq!(below.multiplier, 2.0);

        let above = crit_stats(&derived(93), &crit_bonus(35.0));
        assert_eq!((above.total_percent, above.chance_percent), (128.0, 100.0));
        assert!((above.multiplier - 2.28).abs() < 1e-9);
    }

    #[test]
    fn only_bonuses_become_crit_damage() {
        let dexterity = crit_stats(&derived(400), &crit_bonus(0.0));
        assert_eq!(dexterity.total_percent, 400.0);
        assert_eq!(dexterity.multiplier, 2.0);

        let both = crit_stats(&derived(400), &crit_bonus(35.0));
        assert!((both.multiplier - 2.35).abs() < 1e-9);
        assert_eq!(crit_stats(&derived(400), &crit_bonus(-5.0)).multiplier, 2.0);
    }

    /// One fight against an enemy that never dies and never hurts.
    fn long_fight(bonuses: &CombatBonuses, crit: u64, seconds: u32) -> Vec<u64> {
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut enemy = Enemy::new("Dummy".to_string(), u64::MAX, 0);
        enemy.damage = 0;
        state.combat_state.current_enemy = Some(enemy);
        let derived = DerivedStats {
            physical_damage: 500,
            magic_damage: 500,
            ..derived(crit)
        };
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut hits = Vec::new();
        for _ in 0..seconds * 10 {
            state.combat_state.current_fight_elapsed = 0.0;
            state.combat_state.player_current_hp = state.combat_state.player_max_hp;
            for event in update_combat(
                &mut rng,
                &mut state,
                0.1,
                bonuses,
                &mut Achievements::default(),
                &derived,
                11,
                30,
            ) {
                if let CombatEvent::PlayerAttack { damage, .. } = event {
                    hits.push(damage);
                }
            }
        }
        hits
    }

    #[test]
    fn an_attack_uses_the_crit_above_100_percent() {
        let hits = long_fight(&crit_bonus(28.0), 100, 15);
        assert_eq!(hits, vec![2280; 10]);
    }

    #[test]
    fn every_bit_of_attack_speed_counts() {
        let attacks = |attack_speed_percent| {
            let bonuses = CombatBonuses {
                attack_speed_percent,
                ..CombatBonuses::default()
            };
            long_fight(&bonuses, 0, 100).len()
        };
        assert_eq!(attacks(0.0), 66);
        assert_eq!(attacks(10.0), 73);
        assert_eq!(attacks(100.0), 133);
    }

    #[test]
    fn only_part_of_a_tick_is_carried_over() {
        assert!((timer_remainder(0.8, 0.75) - 0.05).abs() < 1e-9);
        assert_eq!(timer_remainder(1.4999999, 1.5), 0.0);
        // A timer that filled up while there was nothing to attack.
        assert_eq!(timer_remainder(60.0, 1.5), 0.0);
    }

    /// 0.625 seconds: 7 ticks if every recovery is rounded up, 6.25 on average.
    #[test]
    fn every_bit_of_a_shorter_recovery_counts() {
        let bonuses = CombatBonuses {
            hp_regen_percent: 100.0,
            hp_regen_delay_reduction: 50.0,
            damage_percent: 1e9,
            ..CombatBonuses::default()
        };
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut regen_ticks = 0;
        for _ in 0..40 {
            state.combat_state.current_enemy = Some(Enemy::new("Dummy".to_string(), 1, 0));
            state.combat_state.player_attack_timer = ATTACK_INTERVAL_SECONDS;
            while state.combat_state.current_enemy.is_some() || state.combat_state.is_regenerating {
                regen_ticks += u32::from(state.combat_state.is_regenerating);
                update_combat(
                    &mut rng,
                    &mut state,
                    0.1,
                    &bonuses,
                    &mut Achievements::default(),
                    &derived(0),
                    11,
                    30,
                );
            }
        }
        assert_eq!(regen_ticks, 250);
    }
}
