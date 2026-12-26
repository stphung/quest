//! Zone access gate queries (weapon gates, subzone access, zone unlock checks).

use super::data::Zone;
use super::progression::ZoneProgression;
use crate::achievements::{AchievementId, Achievements};
use crate::core::constants::EXPANSE_ZONE_ID;

/// A zone the hero can't enter yet, and what it asks for that is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClosedGate {
    pub zone_id: u32,
    /// The Prestige Rank to reach, if the hero's own is too low.
    pub prestige_rank: Option<u64>,
    /// The Ascension level to reach, if the hero's own is too low.
    pub ascension_level: Option<u32>,
}

impl ClosedGate {
    /// Says which zone is closed and what it needs, e.g. "Z3 locked — need P5".
    pub fn hint(&self) -> String {
        let rank = self.prestige_rank.map(|rank| format!("P{rank}"));
        let ascension = self.ascension_level.map(|level| {
            // Only `required_ascension()` sets the level, so it is 7 to 10.
            let numeral = match level {
                7 => "VII",
                8 => "VIII",
                9 => "IX",
                _ => "X",
            };
            format!("Asc {numeral}")
        });
        let needs: Vec<String> = rank.into_iter().chain(ascension).collect();
        format!(
            "Z{} locked \u{2014} need {}",
            self.zone_id,
            needs.join(", ")
        )
    }
}

impl ZoneProgression {
    /// The first zone ahead of the hero that the rank and Ascension level held
    /// now don't open. Looks only at zones that the Deep and the Loom have
    /// opened (`fracture_zone_cap`, `loom_zone_cap`). Follows `on_boss_defeated_with_cap()`: only
    /// Zones 12 and 31 stay open once unlocked, and Zone 11 needs no rank.
    pub fn next_closed_gate(
        &self,
        prestige_rank: u64,
        ascension_level: u32,
        fracture_zone_cap: u32,
        loom_zone_cap: u32,
    ) -> Option<ClosedGate> {
        // Below Zone 30 the Deep stops the hero before any Loom zone.
        let last_zone = if fracture_zone_cap >= 30 {
            loom_zone_cap.max(30)
        } else {
            fracture_zone_cap.max(EXPANSE_ZONE_ID)
        };
        (self.current_zone_id + 1..=last_zone).find_map(|zone_id| {
            let zone = super::data::get_zone(zone_id)?;
            let stays_open = matches!(zone_id, 12 | 31) && self.is_zone_unlocked(zone_id);
            if zone_id == EXPANSE_ZONE_ID || stays_open {
                return None;
            }
            let ascension = super::access::required_ascension(zone_id);
            let gate = ClosedGate {
                zone_id,
                prestige_rank: (prestige_rank < zone.prestige_requirement)
                    .then_some(zone.prestige_requirement),
                ascension_level: (ascension_level < ascension).then_some(ascension),
            };
            (gate.prestige_rank.is_some() || gate.ascension_level.is_some()).then_some(gate)
        })
    }

    /// Checks if the current boss requires a weapon the player doesn't have.
    /// Returns Some(weapon_name) if blocked, None if can proceed.
    ///
    /// Uses the TheStormbreaker achievement to check if the player has forged Stormbreaker.
    pub fn boss_weapon_blocked(&self, achievements: &Achievements) -> Option<&'static str> {
        if !self.fighting_boss {
            return None;
        }

        let zone = super::data::get_zone(self.current_zone_id)?;

        // Only the zone's final boss requires the weapon
        let is_zone_boss = self.current_subzone_id == zone.subzones.len() as u32;
        let has_stormbreaker = achievements.is_unlocked(AchievementId::TheStormbreaker);
        let needs_weapon = zone.requires_weapon && is_zone_boss && !has_stormbreaker;

        if needs_weapon {
            zone.weapon_name
        } else {
            None
        }
    }

    /// Checks if a boss has been defeated.
    pub fn is_boss_defeated(&self, zone_id: u32, subzone_id: u32) -> bool {
        self.defeated_bosses.contains(&(zone_id, subzone_id))
    }

    /// Checks if a zone is unlocked.
    pub fn is_zone_unlocked(&self, zone_id: u32) -> bool {
        self.unlocked_zones.contains(&zone_id)
    }

    /// Checks if a zone can be unlocked based on prestige rank.
    pub fn can_unlock_zone(&self, zone: &Zone, prestige_rank: u64) -> bool {
        // Check prestige requirement
        if prestige_rank < zone.prestige_requirement {
            return false;
        }

        // Check if previous zone's final boss is defeated (if not first zone)
        if zone.id > 1 {
            let prev_zone_id = zone.id - 1;
            if let Some(prev_zone) = super::data::get_zone(prev_zone_id) {
                let last_subzone_id = prev_zone.subzones.len() as u32;
                if !self.is_boss_defeated(prev_zone_id, last_subzone_id) {
                    return false;
                }
            }
        }

        true
    }

    /// Checks if the player can enter a specific subzone.
    #[allow(dead_code)] // only tests need it
    pub fn can_enter_subzone(&self, zone_id: u32, subzone_id: u32) -> bool {
        // Zone must be unlocked
        if !self.is_zone_unlocked(zone_id) {
            return false;
        }

        // First subzone is always accessible if zone is unlocked
        if subzone_id == 1 {
            return true;
        }

        // Need previous subzone's boss defeated
        self.is_boss_defeated(zone_id, subzone_id - 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::achievements::{AchievementId, Achievements};
    use crate::zones::data::get_all_zones;
    use crate::zones::ZoneProgression;

    /// The next gate for a hero who prestiged at `unlocked_at` and holds `rank` now,
    /// as (zone, rank to reach, Ascension level to reach).
    fn next_gate(
        zone_id: u32,
        unlocked_at: u64,
        (rank, ascension): (u64, u32),
        last_zone: u32,
    ) -> Option<(u32, Option<u64>, Option<u32>)> {
        let mut prog = ZoneProgression::new();
        prog.reset_for_prestige(unlocked_at);
        prog.current_zone_id = zone_id;
        prog.next_closed_gate(rank, ascension, last_zone.min(30), last_zone)
            .map(|g| (g.zone_id, g.prestige_rank, g.ascension_level))
    }

    #[test]
    fn the_next_gate_goes_by_the_rank_held_now() {
        // Ranks spent since the prestige close zones it had unlocked.
        assert_eq!(next_gate(2, 12, (2, 0), 11), Some((3, Some(5), None)));
        assert_eq!(next_gate(12, 60, (25, 0), 17), Some((13, Some(50), None)));
        assert_eq!(next_gate(12, 60, (25, 0), 14), Some((13, Some(50), None)));
        // Nothing spent: the first zone the rank doesn't reach.
        assert_eq!(next_gate(2, 12, (12, 0), 11), Some((7, Some(15), None)));
        assert_eq!(next_gate(12, 60, (60, 0), 14), None);
    }

    #[test]
    fn zones_11_12_and_31_are_no_gate_when_the_way_is_open() {
        // Beating Zone 10 opens the Expanse at any rank.
        assert_eq!(next_gate(10, 20, (3, 0), 11), None);
        // Zone 12 stays open after spending, Zone 13 doesn't.
        assert_eq!(next_gate(11, 50, (49, 0), 14), Some((13, Some(50), None)));
        assert_eq!(next_gate(11, 49, (49, 0), 14), Some((12, Some(50), None)));

        let mut prog = ZoneProgression::new();
        prog.current_zone_id = 30;
        let gate =
            |prog: &ZoneProgression| prog.next_closed_gate(1_999, 0, 30, 34).unwrap().zone_id;
        assert_eq!(gate(&prog), 31);
        prog.unlock_zone(31);
        assert_eq!(gate(&prog), 32);
    }

    #[test]
    fn the_next_gate_names_a_missing_ascension_level() {
        assert_eq!(
            next_gate(31, 0, (4_000, 6), 38),
            Some((35, Some(5_000), Some(7)))
        );
        assert_eq!(next_gate(31, 0, (5_000, 6), 38), Some((35, None, Some(7))));
    }

    /// The gate named to the player is the one that stops the hero.
    #[test]
    fn the_next_gate_is_where_the_hero_gets_stuck() {
        let mut achievements = Achievements::default();
        achievements.unlock(AchievementId::StormsEnd, None);
        for (rank, spent_to, last_zone) in [(60, 25, 17), (12, 2, 11), (75, 50, 17), (50, 50, 14)] {
            let mut prog = ZoneProgression::new();
            prog.reset_for_prestige(rank);
            let stuck_before = prog
                .next_closed_gate(spent_to, 0, last_zone, 0)
                .map_or(last_zone + 1, |gate| gate.zone_id);

            for _ in 0..300 {
                let zone = crate::zones::get_zone(prog.current_zone_id).unwrap();
                if zone.requires_weapon {
                    // Zone 10 needs Stormbreaker, which is no rank gate.
                    prog.current_zone_id = 11;
                    prog.current_subzone_id = 1;
                }
                prog.fighting_boss = true;
                prog.on_boss_defeated_with_cap(spent_to, &mut achievements, last_zone, 30, 0);
            }

            assert_eq!(
                prog.current_zone_id + 1,
                stuck_before,
                "P{rank} -> P{spent_to}"
            );
        }
    }

    #[test]
    fn test_subzone_access() {
        let mut prog = ZoneProgression::new();

        // Can enter first subzone
        assert!(prog.can_enter_subzone(1, 1));

        // Cannot enter second subzone without defeating first boss
        assert!(!prog.can_enter_subzone(1, 2));

        // Defeat first boss
        prog.defeat_boss(1, 1);

        // Now can enter second subzone
        assert!(prog.can_enter_subzone(1, 2));
    }

    #[test]
    fn test_zone_unlock_prestige_gate() {
        let prog = ZoneProgression::new();
        let zones = get_all_zones();

        // Zone 3 requires prestige 5
        assert!(!prog.can_unlock_zone(&zones[2], 0));
        assert!(!prog.can_unlock_zone(&zones[2], 4));
        // Note: Also needs zone 2's boss defeated
    }

    #[test]
    fn test_zone_unlock_boss_gate() {
        let mut prog = ZoneProgression::new();
        let zones = get_all_zones();

        // Zone 3 requires P5 AND zone 2's final boss defeated
        // With P5 but no boss defeated
        assert!(!prog.can_unlock_zone(&zones[2], 5));

        // Defeat zone 2's bosses
        prog.defeat_boss(2, 1);
        prog.defeat_boss(2, 2);
        prog.defeat_boss(2, 3);

        // Now should be able to unlock
        assert!(prog.can_unlock_zone(&zones[2], 5));
    }

    // =========================================================================
    // WEAPON GATE QUERY TESTS (boss_weapon_blocked)
    // =========================================================================

    #[test]
    fn test_weapon_gate_blocks_zone_10_final_boss_without_stormbreaker() {
        let mut prog = ZoneProgression::new();
        let achievements = Achievements::default();

        prog.current_zone_id = 10;
        prog.current_subzone_id = 4;
        prog.unlock_zone(10);
        prog.fighting_boss = true;

        let blocked = prog.boss_weapon_blocked(&achievements);
        assert_eq!(blocked, Some("Stormbreaker"));
    }

    #[test]
    fn test_weapon_gate_allows_zone_10_final_boss_with_stormbreaker() {
        let mut prog = ZoneProgression::new();
        let mut achievements = Achievements::default();
        achievements.unlock(AchievementId::TheStormbreaker, None);

        prog.current_zone_id = 10;
        prog.current_subzone_id = 4;
        prog.unlock_zone(10);
        prog.fighting_boss = true;

        let blocked = prog.boss_weapon_blocked(&achievements);
        assert!(blocked.is_none());
    }

    #[test]
    fn test_weapon_gate_does_not_apply_to_non_final_subzone() {
        let mut prog = ZoneProgression::new();
        let achievements = Achievements::default();

        // Zone 10, subzone 3 (not the final subzone 4), no stormbreaker
        prog.current_zone_id = 10;
        prog.current_subzone_id = 3;
        prog.unlock_zone(10);
        prog.fighting_boss = true;

        let blocked = prog.boss_weapon_blocked(&achievements);
        assert!(blocked.is_none());
    }

    #[test]
    fn test_weapon_gate_does_not_apply_to_other_zones() {
        let mut prog = ZoneProgression::new();
        let achievements = Achievements::default();

        // Zone 5, final subzone (4), no stormbreaker - should not be blocked
        prog.current_zone_id = 5;
        prog.current_subzone_id = 4;
        prog.unlock_zone(5);
        prog.fighting_boss = true;

        let blocked = prog.boss_weapon_blocked(&achievements);
        assert!(blocked.is_none());
    }

    #[test]
    fn test_weapon_gate_returns_none_when_not_fighting_boss() {
        let mut prog = ZoneProgression::new();
        let achievements = Achievements::default();

        // At zone 10 final subzone but not fighting boss
        prog.current_zone_id = 10;
        prog.current_subzone_id = 4;
        prog.unlock_zone(10);
        prog.fighting_boss = false;

        assert!(prog.boss_weapon_blocked(&achievements).is_none());
    }

    #[test]
    fn test_can_enter_subzone_locked_zone() {
        let prog = ZoneProgression::new();

        // Zone 5 is not unlocked at P0
        assert!(!prog.can_enter_subzone(5, 1));
    }

    #[test]
    fn test_can_unlock_zone_1_always_true() {
        let prog = ZoneProgression::new();
        let zones = get_all_zones();

        // Zone 1 has no previous zone requirement and P0 prestige
        assert!(prog.can_unlock_zone(&zones[0], 0));
    }

    #[test]
    fn test_can_unlock_zone_exact_prestige_boundary() {
        let mut prog = ZoneProgression::new();
        let zones = get_all_zones();

        // Defeat zone 2's bosses to satisfy boss gate
        prog.defeat_boss(2, 1);
        prog.defeat_boss(2, 2);
        prog.defeat_boss(2, 3);

        // Zone 3 requires exactly P5
        assert!(!prog.can_unlock_zone(&zones[2], 4));
        assert!(prog.can_unlock_zone(&zones[2], 5));
        assert!(prog.can_unlock_zone(&zones[2], 6));
    }
}
