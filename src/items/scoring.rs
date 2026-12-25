use super::generation::{
    ilvl_multiplier, max_affix_count, max_affix_value, max_attribute_total, tier_multiplier,
};
use super::types::{Affix, Item, Rarity};
use crate::core::constants::{
    ITEM_POWER_BASE_COMMON, ITEM_POWER_BASE_EPIC, ITEM_POWER_BASE_LEGENDARY, ITEM_POWER_BASE_MAGIC,
    ITEM_POWER_BASE_MYTHIC, ITEM_POWER_BASE_RARE, ITEM_POWER_ROLL_BONUS, MAX_DROP_ILVL,
    TIER_MULTIPLIERS,
};
use crate::core::game_state::GameState;
use crate::core::power_rating::fight_strength;
use crate::god_items::get_god_item_definition;

/// Intrinsic power score (⚡): what the item's rarity, ilvl and tier are worth,
/// raised by up to 25% for good rolls. See [`Item::power`].
pub(super) fn item_power(item: &Item) -> u32 {
    let (ilvl, tier) = power_scale(item);
    let base = rarity_power_base(item.rarity) * ilvl_multiplier(ilvl) * tier_multiplier(tier);
    (base * (1.0 + ITEM_POWER_ROLL_BONUS * roll_quality(item))).round() as u32
}

fn rarity_power_base(rarity: Rarity) -> f64 {
    match rarity {
        Rarity::Common => ITEM_POWER_BASE_COMMON,
        Rarity::Magic => ITEM_POWER_BASE_MAGIC,
        Rarity::Rare => ITEM_POWER_BASE_RARE,
        Rarity::Epic => ITEM_POWER_BASE_EPIC,
        Rarity::Legendary => ITEM_POWER_BASE_LEGENDARY,
        Rarity::Mythic => ITEM_POWER_BASE_MYTHIC,
    }
}

/// The ilvl and tier an item's base power is taken from.
///
/// God items have fixed stats but are the ceiling of the game, so they are
/// pinned to the best possible drop: last zone, top tier. To score them on
/// their own ilvl instead, drop the Mythic arm.
fn power_scale(item: &Item) -> (u32, u8) {
    match item.rarity {
        Rarity::Mythic => (MAX_DROP_ILVL, TIER_MULTIPLIERS.len() as u8 - 1),
        // No zone drops above MAX_DROP_ILVL; the cap keeps a corrupt ilvl finite.
        _ => (item.ilvl.min(MAX_DROP_ILVL), item.tier),
    }
}

/// How well an item rolled, from 0.0 (nothing) to 1.0 (perfect).
///
/// The attribute total and each affix are judged against the best the generator
/// could have rolled at this rarity, ilvl and tier, then averaged over every
/// roll the item could have had. An affix that never rolled counts as zero, so
/// gaining an affix never lowers the score.
///
/// A god item's passive counts as one more affix and may exceed a perfect roll.
/// Ordinary rolls can't, which bounds legacy items from older roll ranges.
fn roll_quality(item: &Item) -> f64 {
    let affix_quality = |affix: &Affix| {
        let max = max_affix_value(affix.affix_type, item.rarity, item.ilvl, item.tier);
        if max > 0.0 {
            // f64::max also maps NaN to 0.
            (affix.value / max).max(0.0)
        } else {
            0.0
        }
    };

    let attribute_total: f64 = item.attributes.as_array().iter().map(|&v| v as f64).sum();
    let max_total = max_attribute_total(item.rarity, item.ilvl, item.tier) as f64;
    let attributes = (attribute_total / max_total).min(1.0);
    let affixes: f64 = item.affixes.iter().map(|a| affix_quality(a).min(1.0)).sum();
    let passive = item.god_item_id.map_or(0.0, |id| {
        affix_quality(&get_god_item_definition(id).passive.as_affix())
    });

    let possible_rolls = 1 + max_affix_count(item.rarity);
    ((attributes + affixes + passive) / possible_rolls as f64).min(1.0)
}

/// Whether the hero would win fewer fights with `item` than with what it
/// replaces. Power counts every roll alike, so a better roll on a minor bonus can
/// cost most of the hero's damage, and a hero too weak for its zone gets stuck.
fn weakens_hero(item: &Item, state: &GameState) -> bool {
    let mut equipment = state.equipment.clone();
    equipment.set(item.slot, Some(item.clone()));
    fight_strength(state, &equipment) < fight_strength(state, &state.equipment)
}

/// Equips `item` if it has more power than the one in its slot and doesn't make
/// the hero weaker. An empty slot always takes it, and so does a God Item.
pub fn auto_equip_if_better(item: Item, game_state: &mut GameState) -> bool {
    // Never auto-replace a Mythic (god) item
    if let Some(current) = game_state.equipment.get(item.slot).as_ref() {
        if current.rarity == Rarity::Mythic && item.rarity != Rarity::Mythic {
            return false;
        }
    }

    let new_power = item.power();
    let current = game_state.equipment.get(item.slot).as_ref();
    let current_power = current.map_or(0, |current| current.power());
    let always_fits = current.is_none() || item.rarity == Rarity::Mythic;

    if new_power > current_power && (always_fits || !weakens_hero(&item, game_state)) {
        game_state.equipment.set(item.slot, Some(item));
        game_state.invalidate_derived_stats();
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::generation::extreme_roll;
    use super::super::types::{AffixType, AttributeBonuses, EquipmentSlot};
    use super::*;
    use chrono::Utc;

    fn create_test_item(slot: EquipmentSlot, rarity: Rarity, str_bonus: u32) -> Item {
        Item {
            slot,
            rarity,
            ilvl: 10,
            tier: 5,
            base_name: "Test".to_string(),
            display_name: "Test Item".to_string(),
            attributes: AttributeBonuses {
                str: str_bonus,
                ..AttributeBonuses::new()
            },
            affixes: vec![],
            god_item_id: None,
        }
    }

    #[test]
    fn test_auto_equip_empty_slot() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());
        let item = create_test_item(EquipmentSlot::Weapon, Rarity::Common, 2);

        let equipped = auto_equip_if_better(item, &mut game_state);
        assert!(equipped);
        assert!(game_state.equipment.get(EquipmentSlot::Weapon).is_some());
    }

    #[test]
    fn test_auto_equip_higher_power_replaces() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());

        // Equip weak item
        let weak = create_test_item(EquipmentSlot::Weapon, Rarity::Common, 1);
        auto_equip_if_better(weak, &mut game_state);

        // Try stronger item
        let strong = create_test_item(EquipmentSlot::Weapon, Rarity::Rare, 10);
        let equipped = auto_equip_if_better(strong, &mut game_state);

        assert!(equipped);
        assert_eq!(
            game_state
                .equipment
                .get(EquipmentSlot::Weapon)
                .as_ref()
                .unwrap()
                .attributes
                .str,
            10
        );
    }

    #[test]
    fn test_auto_equip_rejects_lower_power() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());

        // Equip strong item
        let strong = create_test_item(EquipmentSlot::Weapon, Rarity::Rare, 10);
        auto_equip_if_better(strong, &mut game_state);

        // Try weaker item
        let weak = create_test_item(EquipmentSlot::Weapon, Rarity::Common, 1);
        let equipped = auto_equip_if_better(weak, &mut game_state);

        assert!(!equipped);
        assert_eq!(
            game_state
                .equipment
                .get(EquipmentSlot::Weapon)
                .as_ref()
                .unwrap()
                .attributes
                .str,
            10
        );
    }

    /// A Tier 5 weapon from Zone 1.
    fn weapon(rarity: Rarity, attributes: AttributeBonuses, affixes: Vec<Affix>) -> Item {
        Item {
            slot: EquipmentSlot::Weapon,
            rarity,
            ilvl: 10,
            tier: 5,
            base_name: "Test".to_string(),
            display_name: "Test".to_string(),
            attributes,
            affixes,
            god_item_id: None,
        }
    }

    fn strength(str: u32) -> AttributeBonuses {
        AttributeBonuses {
            str,
            ..AttributeBonuses::new()
        }
    }

    fn affix(affix_type: AffixType, value: f64) -> Vec<Affix> {
        vec![Affix { affix_type, value }]
    }

    /// A hero who holds `worn`. Returns whether it takes `found` in its place.
    fn takes(worn: Item, found: Item) -> bool {
        let mut state = GameState::new("Test Hero".to_string(), 0);
        state.recalculate_derived_stats(&[0; 7]);
        assert!(auto_equip_if_better(worn, &mut state));
        auto_equip_if_better(found, &mut state)
    }

    #[test]
    fn an_upgrade_that_weakens_the_hero_is_refused() {
        let worn = weapon(Rarity::Common, strength(20), vec![]);
        let useless = weapon(
            Rarity::Epic,
            AttributeBonuses::new(),
            affix(AffixType::XPGain, 5.0),
        );
        assert!(useless.power() > worn.power());
        assert!(!takes(worn, useless));
    }

    #[test]
    fn an_upgrade_may_trade_damage_for_more_hp() {
        let worn = weapon(Rarity::Common, strength(4), vec![]);
        let sturdy = weapon(
            Rarity::Rare,
            AttributeBonuses::new(),
            affix(AffixType::HPBonus, 100.0),
        );
        assert!(takes(worn, sturdy));
    }

    #[test]
    fn attack_speed_counts_as_strength() {
        let worn = weapon(Rarity::Common, strength(4), vec![]);
        let slow = weapon(Rarity::Rare, strength(2), vec![]);
        let fast = weapon(
            Rarity::Rare,
            strength(2),
            affix(AffixType::AttackSpeed, 100.0),
        );
        assert!(!takes(worn.clone(), slow));
        assert!(takes(worn, fast));
    }

    #[test]
    fn a_crit_multiplier_counts_as_strength() {
        let worn = weapon(Rarity::Common, strength(4), vec![]);
        let cruel = weapon(
            Rarity::Rare,
            strength(3),
            affix(AffixType::CritMultiplier, 6.0),
        );
        let plain = weapon(Rarity::Rare, strength(3), vec![]);
        assert!(!takes(worn.clone(), plain));
        assert!(takes(worn, cruel));
    }

    #[test]
    fn a_stronger_item_with_less_power_is_refused() {
        let worn = weapon(Rarity::Epic, strength(2), vec![]);
        let strong = weapon(Rarity::Common, strength(20), vec![]);
        assert!(strong.power() < worn.power());
        assert!(!takes(worn, strong));
    }

    #[test]
    fn the_check_counts_the_soulforge_level_of_the_slot() {
        let gain = |level: u8| {
            let mut state = GameState::new("Test Hero".to_string(), 0);
            let mut levels = [0; 7];
            levels[0] = level;
            state.recalculate_derived_stats(&levels);
            let mut equipment = state.equipment.clone();
            let bare = fight_strength(&state, &equipment);
            equipment.set(
                EquipmentSlot::Weapon,
                Some(weapon(Rarity::Common, strength(20), vec![])),
            );
            fight_strength(&state, &equipment) / bare
        };
        assert!(gain(10) > gain(0));
    }

    #[test]
    fn a_god_item_is_always_worn() {
        let worn = weapon(Rarity::Common, strength(500), vec![]);
        let god = weapon(Rarity::Mythic, strength(1), vec![]);
        assert!(takes(worn, god));
    }

    #[test]
    fn test_auto_equip_different_slots_independent() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());

        let weapon = create_test_item(EquipmentSlot::Weapon, Rarity::Common, 3);
        let armor = Item {
            slot: EquipmentSlot::Armor,
            rarity: Rarity::Common,
            ilvl: 10,
            tier: 5,
            base_name: "Test".to_string(),
            display_name: "Test".to_string(),
            attributes: AttributeBonuses {
                con: 4,
                ..AttributeBonuses::new()
            },
            affixes: vec![],
            god_item_id: None,
        };

        assert!(auto_equip_if_better(weapon, &mut game_state));
        assert!(auto_equip_if_better(armor, &mut game_state));

        assert!(game_state.equipment.get(EquipmentSlot::Weapon).is_some());
        assert!(game_state.equipment.get(EquipmentSlot::Armor).is_some());
    }

    #[test]
    fn test_mythic_item_never_auto_replaced() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());

        // Equip a Mythic item (weak stats)
        let mythic = Item {
            slot: EquipmentSlot::Armor,
            rarity: Rarity::Mythic,
            ilvl: 100,
            tier: 5,
            base_name: "Asprika".to_string(),
            display_name: "Asprika".to_string(),
            attributes: AttributeBonuses {
                con: 1,
                ..AttributeBonuses::new()
            },
            affixes: vec![],
            god_item_id: None,
        };
        game_state.equipment.set(EquipmentSlot::Armor, Some(mythic));

        // Try to equip a Legendary with higher power
        let legendary = Item {
            slot: EquipmentSlot::Armor,
            rarity: Rarity::Legendary,
            ilvl: 100,
            tier: 5,
            base_name: "Test".to_string(),
            display_name: "Test".to_string(),
            attributes: AttributeBonuses {
                con: 50,
                str: 50,
                ..AttributeBonuses::new()
            },
            affixes: vec![Affix {
                affix_type: AffixType::DamagePercent,
                value: 100.0,
            }],
            god_item_id: None,
        };
        let equipped = auto_equip_if_better(legendary, &mut game_state);
        assert!(
            !equipped,
            "Mythic item should never be auto-replaced by a Legendary"
        );
        assert_eq!(
            game_state
                .equipment
                .get(EquipmentSlot::Armor)
                .as_ref()
                .unwrap()
                .rarity,
            Rarity::Mythic,
        );
    }

    #[test]
    fn test_auto_equip_affix_item_beats_attribute_item() {
        let mut game_state = GameState::new("Test Hero".to_string(), Utc::now().timestamp());

        // Equip a small attribute-only item
        let weak = create_test_item(EquipmentSlot::Weapon, Rarity::Common, 1);
        auto_equip_if_better(weak, &mut game_state);

        // An item with good affixes should replace it
        let affix_item = Item {
            slot: EquipmentSlot::Weapon,
            rarity: Rarity::Magic,
            ilvl: 10,
            tier: 5,
            base_name: "Test".to_string(),
            display_name: "Test".to_string(),
            attributes: AttributeBonuses {
                str: 1,
                ..AttributeBonuses::new()
            },
            affixes: vec![Affix {
                affix_type: AffixType::DamagePercent,
                value: 20.0,
            }],
            god_item_id: None,
        };

        let equipped = auto_equip_if_better(affix_item, &mut game_state);
        assert!(
            equipped,
            "Item with strong affix should replace weak attribute-only item"
        );
    }

    const DROP_RARITIES: [Rarity; 5] = [
        Rarity::Common,
        Rarity::Magic,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
    ];
    const AFFIX_TYPES: [AffixType; 9] = [
        AffixType::DamagePercent,
        AffixType::CritChance,
        AffixType::CritMultiplier,
        AffixType::AttackSpeed,
        AffixType::HPBonus,
        AffixType::DamageReduction,
        AffixType::HPRegen,
        AffixType::DamageReflection,
        AffixType::XPGain,
    ];

    /// Lowest and highest power the generator can produce, over all affix types.
    fn power_bounds(rarity: Rarity, ilvl: u32, tier: u8) -> (u32, u32) {
        let powers = |best| {
            AFFIX_TYPES
                .into_iter()
                .map(move |a| extreme_roll(rarity, ilvl, tier, a, best).power())
        };
        (powers(false).min().unwrap(), powers(true).max().unwrap())
    }

    fn all_drop_ilvls() -> impl Iterator<Item = u32> {
        crate::zones::get_all_zones()
            .iter()
            .map(|zone| crate::items::ilvl_for_zone(zone.id as usize))
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn max_drop_ilvl_matches_the_last_zone() {
        assert_eq!(all_drop_ilvls().max(), Some(MAX_DROP_ILVL));
    }

    #[test]
    fn worst_t9_is_never_below_best_t6() {
        for ilvl in all_drop_ilvls() {
            for rarity in DROP_RARITIES {
                let (worst_t9, _) = power_bounds(rarity, ilvl, 9);
                let (_, best_t6) = power_bounds(rarity, ilvl, 6);
                assert!(
                    worst_t9 >= best_t6,
                    "{rarity:?} ilvl {ilvl}: worst T9 {worst_t9} < best T6 {best_t6}"
                );
            }
        }
    }

    #[test]
    fn roll_luck_is_bounded() {
        for ilvl in all_drop_ilvls() {
            for rarity in DROP_RARITIES {
                for tier in 0..=9 {
                    let (worst, best) = power_bounds(rarity, ilvl, tier);
                    let ratio = best as f64 / worst as f64;
                    assert!(
                        ratio <= 1.3,
                        "{rarity:?} ilvl {ilvl} T{tier}: {best}/{worst} = {ratio:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn perfect_roll_of_every_affix_type_scores_the_same() {
        for affix_type in AFFIX_TYPES {
            let item = extreme_roll(Rarity::Legendary, 500, 9, affix_type, true);
            assert!((roll_quality(&item) - 1.0).abs() < 1e-9, "{affix_type:?}");
        }
    }

    #[test]
    fn worst_god_item_beats_every_possible_drop() {
        let best_drop = all_drop_ilvls()
            .flat_map(|ilvl| (0..=9).map(move |tier| (ilvl, tier)))
            .map(|(ilvl, tier)| power_bounds(Rarity::Legendary, ilvl, tier).1)
            .max()
            .unwrap();
        let bare_god_item = create_test_item(EquipmentSlot::Armor, Rarity::Mythic, 0);
        assert!(bare_god_item.power() > best_drop);
    }
}
