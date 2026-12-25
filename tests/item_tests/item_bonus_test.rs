//! What the bonuses on equipped items do for the hero, from the item to the
//! hit it lands and the XP it earns.

use quest::character::derived_stats::DerivedStats;
use quest::character::CharacterManager;
use quest::core::game_state::GameState;
use quest::items::{Affix, AffixType, AttributeBonuses, EquipmentSlot, Item, Rarity};

const NO_SOULFORGE: [u8; 7] = [0; 7];

fn item(slot: EquipmentSlot, attributes: AttributeBonuses, affixes: &[(AffixType, f64)]) -> Item {
    Item {
        slot,
        rarity: Rarity::Rare,
        ilvl: 100,
        tier: 9,
        base_name: "Test".to_string(),
        display_name: "Test".to_string(),
        attributes,
        affixes: affixes
            .iter()
            .map(|&(affix_type, value)| Affix { affix_type, value })
            .collect(),
        god_item_id: None,
    }
}

fn hero_with(items: Vec<Item>) -> GameState {
    let mut state = GameState::new("Hero".to_string(), 0);
    for item in items {
        state.equipment.set(item.slot, Some(item));
    }
    state
}

#[test]
fn crit_multiplier_affix_adds_its_value() {
    let state = hero_with(vec![
        item(
            EquipmentSlot::Weapon,
            AttributeBonuses::new(),
            &[(AffixType::CritMultiplier, 1.40)],
        ),
        item(
            EquipmentSlot::Ring,
            AttributeBonuses::new(),
            &[(AffixType::CritMultiplier, 0.25)],
        ),
    ]);
    let stats =
        DerivedStats::calculate_derived_stats(&state.attributes, &state.equipment, &NO_SOULFORGE);
    assert!((stats.crit_multiplier - 3.65).abs() < 1e-9);
}

/// Until February 2026 a Crit Multiplier was stored in percent, on items that had
/// no item level yet. Read as today's numbers, one would add 30x to a critical hit.
#[test]
fn a_crit_multiplier_in_percent_from_an_old_save_keeps_its_meaning() {
    let state = hero_with(vec![item(
        EquipmentSlot::Weapon,
        AttributeBonuses::new(),
        &[
            (AffixType::CritMultiplier, 30.0),
            (AffixType::DamagePercent, 30.0),
        ],
    )]);
    let mut save = serde_json::to_value(&state).unwrap();
    save["version"] = 2.into();
    let weapon = save["equipment"]["weapon"].as_object_mut().unwrap();
    weapon.remove("ilvl");
    weapon.remove("tier");

    let affixes = |state: &GameState| -> Vec<f64> {
        let weapon = state.equipment.weapon.as_ref().unwrap();
        weapon.affixes.iter().map(|a| a.value).collect()
    };
    let loaded: GameState = serde_json::from_value(save.clone()).unwrap();
    assert_eq!(affixes(&loaded), [0.30, 30.0]);

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("hero.json"), save.to_string()).unwrap();
    let manager = CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
    let loaded = manager.load_character("hero.json").unwrap();
    assert_eq!(affixes(&loaded), [0.30, 30.0]);

    // Saving and loading again must not shrink it a second time.
    manager.save_character(&loaded).unwrap();
    let again = manager.load_character("hero.json").unwrap();
    assert_eq!(affixes(&again), [0.30, 30.0]);
}

#[test]
fn todays_crit_multipliers_load_unchanged() {
    // The best roll of Zone 1, and the best one there is
    for (ilvl, value) in [(10, 0.35), (500, 6.07)] {
        let mut weapon = item(
            EquipmentSlot::Weapon,
            AttributeBonuses::new(),
            &[(AffixType::CritMultiplier, value)],
        );
        weapon.ilvl = ilvl;
        let state = hero_with(vec![weapon]);
        let loaded: GameState =
            serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        assert_eq!(loaded.equipment, state.equipment);
    }
}
