use super::generation::generate_item_with_rng;
use super::types::{EquipmentSlot, Item, Rarity};
use crate::core::constants::*;
use crate::core::game_state::GameState;
use rand::{Rng, RngExt};

pub fn drop_chance_for_prestige(prestige_rank: u64) -> f64 {
    let chance = ITEM_DROP_BASE_CHANCE + (prestige_rank as f64 * ITEM_DROP_PRESTIGE_BONUS);
    chance.min(ITEM_DROP_MAX_CHANCE)
}

/// The chance that an ordinary enemy drops an item. `bonus_percent` is the
/// Trophy Hall and the Drop Rate sigils together. It counts on top of the 25%
/// at which the prestige bonus stops, because every hero with a Haven has that.
pub fn mob_drop_chance(prestige_rank: u64, bonus_percent: f64) -> f64 {
    drop_chance_for_prestige(prestige_rank) * (1.0 + bonus_percent / 100.0)
}

/// Calculate item level from zone ID.
/// Zone 1 = ilvl 10, Zone 10 = ilvl 100.
pub fn ilvl_for_zone(zone_id: usize) -> u32 {
    (zone_id as u32) * ZONE_ILVL_MULTIPLIER
}

/// Try to drop an item from a normal mob (non-boss).
/// Legendaries CANNOT drop from normal mobs.
/// Haven bonuses apply to mob drops.
pub fn try_drop_from_mob(
    game_state: &GameState,
    zone_id: usize,
    haven_drop_rate_percent: f64,
    haven_rarity_percent: f64,
    rng: &mut impl Rng,
) -> Option<Item> {
    let drop_chance = mob_drop_chance(game_state.prestige_rank, haven_drop_rate_percent);

    if rng.random::<f64>() > drop_chance {
        return None;
    }

    // Roll rarity - capped at Epic for mobs
    let rarity = roll_rarity_for_mob(game_state.prestige_rank, haven_rarity_percent, rng);

    // Roll random equipment slot
    let slot = roll_random_slot(rng);

    // Generate item with zone-based ilvl
    let ilvl = ilvl_for_zone(zone_id);
    Some(generate_item_with_rng(slot, rarity, ilvl, rng))
}

/// Try to drop an item from a boss.
/// Bosses always drop an item and can drop Legendaries.
/// Haven bonuses do NOT apply to boss drops (fixed rates).
pub fn try_drop_from_boss(zone_id: usize, is_final_zone: bool, rng: &mut impl Rng) -> Item {
    // Roll rarity with boss drop table
    let rarity = roll_rarity_for_boss(is_final_zone, rng);

    // Roll random equipment slot
    let slot = roll_random_slot(rng);

    // Generate item with zone-based ilvl
    let ilvl = ilvl_for_zone(zone_id);
    generate_item_with_rng(slot, rarity, ilvl, rng)
}

/// Roll rarity for mob drops - caps at Epic (no legendaries).
/// Prestige gives a flat bonus (shifts Common → Rare/Epic).
/// Haven Workshop bonus is multiplicative on non-Common rates.
pub fn roll_rarity_for_mob(
    prestige_rank: u64,
    haven_rarity_percent: f64,
    rng: &mut impl Rng,
) -> Rarity {
    let roll = rng.random::<f64>();

    // Step 1: Prestige flat bonus — shifts from Common to Rare (60%) and Epic (remainder)
    let prestige_bonus = (prestige_rank as f64 * MOB_RARITY_PRESTIGE_BONUS_PER_RANK)
        .min(MOB_RARITY_PRESTIGE_BONUS_CAP);

    let common_base = (MOB_RARITY_COMMON_BASE - prestige_bonus).max(MOB_RARITY_COMMON_FLOOR);
    let magic_base = MOB_RARITY_MAGIC_BASE;
    let rare_base = MOB_RARITY_RARE_BASE + prestige_bonus * MOB_RARITY_RARE_BONUS_SHARE;
    let epic_base = 1.0 - common_base - magic_base - rare_base;

    // Step 2: Haven Workshop — multiplicative on non-Common rates
    let haven_mult = 1.0 + (haven_rarity_percent / 100.0).min(MOB_RARITY_HAVEN_BONUS_CAP);
    let magic = magic_base * haven_mult;
    let rare = rare_base * haven_mult;
    let epic = epic_base * haven_mult;

    // Common absorbs the remainder (floored at 20%)
    let common = (1.0 - magic - rare - epic).max(MOB_RARITY_COMMON_FLOOR);

    if roll < common {
        Rarity::Common
    } else if roll < common + magic {
        Rarity::Magic
    } else if roll < common + magic + rare {
        Rarity::Rare
    } else {
        Rarity::Epic
    }
}

/// Roll rarity for boss drops - can include Legendary.
/// Fixed rates, no Haven/prestige bonuses.
pub fn roll_rarity_for_boss(is_final_zone: bool, rng: &mut impl Rng) -> Rarity {
    let roll = rng.random::<f64>();

    if is_final_zone {
        // Any boss in Zone 10: 20% Magic, 40% Rare, 35% Epic, 5% Legendary
        if roll < BOSS_FINAL_MAGIC_THRESHOLD {
            Rarity::Magic
        } else if roll < BOSS_FINAL_RARE_THRESHOLD {
            Rarity::Rare
        } else if roll < BOSS_FINAL_EPIC_THRESHOLD {
            Rarity::Epic
        } else {
            Rarity::Legendary
        }
    } else {
        // Any other boss: 40% Magic, 35% Rare, 23% Epic, 2% Legendary
        if roll < BOSS_NORMAL_MAGIC_THRESHOLD {
            Rarity::Magic
        } else if roll < BOSS_NORMAL_RARE_THRESHOLD {
            Rarity::Rare
        } else if roll < BOSS_NORMAL_EPIC_THRESHOLD {
            Rarity::Epic
        } else {
            Rarity::Legendary
        }
    }
}

pub fn roll_random_slot(rng: &mut impl Rng) -> EquipmentSlot {
    match rng.random_range(0..NUM_EQUIPMENT_SLOTS) {
        0 => EquipmentSlot::Weapon,
        1 => EquipmentSlot::Armor,
        2 => EquipmentSlot::Helmet,
        3 => EquipmentSlot::Gloves,
        4 => EquipmentSlot::Boots,
        5 => EquipmentSlot::Amulet,
        6 => EquipmentSlot::Ring,
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn test_ilvl_for_zone() {
        assert_eq!(ilvl_for_zone(1), 10);
        assert_eq!(ilvl_for_zone(5), 50);
        assert_eq!(ilvl_for_zone(10), 100);
    }

    #[test]
    fn test_mob_drops_never_legendary() {
        let mut rng = ChaCha8Rng::seed_from_u64(100);

        // Legendary is structurally impossible for mobs (code never rolls it), 1000 suffices
        for _ in 0..1_000 {
            let rarity = roll_rarity_for_mob(10, 25.0, &mut rng); // Max bonuses
            assert_ne!(
                rarity,
                Rarity::Legendary,
                "Mobs should never drop legendary"
            );
        }
    }

    #[test]
    fn test_boss_can_drop_legendary() {
        let mut rng = ChaCha8Rng::seed_from_u64(200);
        let mut found_legendary = false;

        // Normal boss has 2% legendary rate
        for _ in 0..500 {
            if roll_rarity_for_boss(false, &mut rng) == Rarity::Legendary {
                found_legendary = true;
                break;
            }
        }
        assert!(found_legendary, "Boss should be able to drop legendary");
    }

    #[test]
    fn test_final_boss_higher_legendary_rate() {
        let mut rng = ChaCha8Rng::seed_from_u64(300);
        let trials = 2_000;

        let mut normal_legendaries = 0;
        let mut final_legendaries = 0;

        for _ in 0..trials {
            if roll_rarity_for_boss(false, &mut rng) == Rarity::Legendary {
                normal_legendaries += 1;
            }
            if roll_rarity_for_boss(true, &mut rng) == Rarity::Legendary {
                final_legendaries += 1;
            }
        }

        // Final boss (5%) vs normal boss (2%) — 2k trials gives ~40 vs ~100 expected
        assert!(
            final_legendaries > normal_legendaries,
            "Final boss should have higher legendary rate: normal={}, final={}",
            normal_legendaries,
            final_legendaries
        );
    }

    #[test]
    fn test_boss_never_drops_common() {
        let mut rng = ChaCha8Rng::seed_from_u64(400);

        // Common is structurally impossible for bosses (code never rolls it), 200 suffices
        for _ in 0..200 {
            let rarity = roll_rarity_for_boss(false, &mut rng);
            assert_ne!(rarity, Rarity::Common, "Bosses should never drop common");

            let rarity = roll_rarity_for_boss(true, &mut rng);
            assert_ne!(
                rarity,
                Rarity::Common,
                "Final boss should never drop common"
            );
        }
    }

    #[test]
    fn test_mob_distribution_base() {
        let mut rng = ChaCha8Rng::seed_from_u64(500);
        let trials = 3_000;

        let mut common = 0;
        let mut magic = 0;
        let mut rare = 0;
        let mut epic = 0;

        for _ in 0..trials {
            match roll_rarity_for_mob(0, 0.0, &mut rng) {
                Rarity::Common => common += 1,
                Rarity::Magic => magic += 1,
                Rarity::Rare => rare += 1,
                Rarity::Epic => epic += 1,
                Rarity::Legendary | Rarity::Mythic => panic!("Should never happen"),
            }
        }

        // Expected: 60% common, 28% magic, 10% rare, 2% epic
        assert!(common > 1400, "Common should be ~60%, got {}", common);
        assert!(magic > 600, "Magic should be ~28%, got {}", magic);
        assert!(rare > 150, "Rare should be ~10%, got {}", rare);
        assert!(epic > 15, "Epic should be ~2%, got {}", epic);
    }

    #[test]
    fn test_try_drop_from_mob_respects_zone_ilvl() {
        let game_state = GameState::new("Test Hero".to_string(), clock::now_secs());
        let mut rng = ChaCha8Rng::seed_from_u64(300);

        // Try to get drops from different zones
        let mut zone1_drops = Vec::new();
        let mut zone10_drops = Vec::new();

        for _ in 0..300 {
            if let Some(item) = try_drop_from_mob(&game_state, 1, 0.0, 0.0, &mut rng) {
                zone1_drops.push(item);
            }
            if let Some(item) = try_drop_from_mob(&game_state, 10, 0.0, 0.0, &mut rng) {
                zone10_drops.push(item);
            }
        }

        // Verify ilvls
        for item in &zone1_drops {
            assert_eq!(item.ilvl, 10, "Zone 1 items should have ilvl 10");
        }
        for item in &zone10_drops {
            assert_eq!(item.ilvl, 100, "Zone 10 items should have ilvl 100");
        }
    }

    #[test]
    fn test_try_drop_from_boss_always_drops() {
        let mut rng = ChaCha8Rng::seed_from_u64(400);
        // Boss drops are guaranteed
        for zone_id in 1..=10 {
            let item = try_drop_from_boss(zone_id, zone_id == 10, &mut rng);
            assert_eq!(item.ilvl, (zone_id as u32) * 10);
            assert!(!item.display_name.is_empty());
        }
    }

    #[test]
    fn test_roll_random_slot_all_slots_reachable() {
        let mut rng = ChaCha8Rng::seed_from_u64(600);
        let mut slots_seen = std::collections::HashSet::new();

        for _ in 0..500 {
            slots_seen.insert(format!("{:?}", roll_random_slot(&mut rng)));
        }

        assert_eq!(
            slots_seen.len(),
            7,
            "All 7 equipment slots should be reachable"
        );
    }

    #[test]
    fn test_drop_chance_capped_at_max() {
        let chance = drop_chance_for_prestige(100);
        assert!(
            (chance - ITEM_DROP_MAX_CHANCE).abs() < f64::EPSILON,
            "Drop chance should cap at {}%, got {}%",
            ITEM_DROP_MAX_CHANCE * 100.0,
            chance * 100.0,
        );
    }

    /// The Haven opens at the rank where the prestige bonus stops, so its
    /// Trophy Hall has to count on top.
    #[test]
    fn test_drop_bonuses_count_on_top_of_the_prestige_limit() {
        assert!((mob_drop_chance(0, 15.0) - 0.1725).abs() < 1e-9);
        assert!((mob_drop_chance(10, 0.0) - 0.25).abs() < 1e-9);
        assert!((mob_drop_chance(200, 15.0) - 0.2875).abs() < 1e-9);
        assert!((mob_drop_chance(200, 25.0) - 0.3125).abs() < 1e-9);

        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 200;
        let mut rng = ChaCha8Rng::seed_from_u64(700);
        let drops = (0..20_000)
            .filter(|_| try_drop_from_mob(&state, 20, 25.0, 0.0, &mut rng).is_some())
            .count();
        assert!((6_000..6_500).contains(&drops), "{drops} of 20,000");
    }

    #[test]
    fn test_haven_bonuses_affect_mob_drops() {
        let mut rng = ChaCha8Rng::seed_from_u64(700);
        let trials = 3_000;

        let mut common_no_bonus = 0;
        let mut common_with_bonus = 0;

        for _ in 0..trials {
            if roll_rarity_for_mob(0, 0.0, &mut rng) == Rarity::Common {
                common_no_bonus += 1;
            }
            if roll_rarity_for_mob(0, 25.0, &mut rng) == Rarity::Common {
                common_with_bonus += 1;
            }
        }

        // With +25% haven bonus, common rate should drop significantly
        assert!(
            common_with_bonus < common_no_bonus - 100,
            "Haven bonus should reduce common rate: no_bonus={}, with_bonus={}",
            common_no_bonus,
            common_with_bonus
        );
    }
}
