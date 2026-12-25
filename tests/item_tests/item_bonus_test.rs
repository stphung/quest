//! What the bonuses on equipped items do for the hero, from the item to the
//! hit it lands and the XP it earns.

use quest::achievements::Achievements;
use quest::character::attributes::AttributeType;
use quest::character::derived_stats::DerivedStats;
use quest::character::CharacterManager;
use quest::combat::events::{CombatBonuses, CombatEvent};
use quest::combat::logic::update_combat;
use quest::combat::Enemy;
use quest::core::game_state::GameState;
use quest::core::offline::process_offline_progression;
use quest::god_items::{asprika_definition, megingjord_definition, sleipnir_definition};
use quest::items::{Affix, AffixType, AttributeBonuses, EquipmentSlot, Item, Rarity};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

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

/// XP from one kill. The same random numbers every time, so only the hero differs.
fn kill_xp(state: &mut GameState, soulforge: &[u8; 7]) -> u64 {
    let derived =
        DerivedStats::calculate_derived_stats(&state.attributes, &state.equipment, soulforge);
    state.combat_state.current_enemy = Some(Enemy::new("Rat".to_string(), 1, 0));
    state.combat_state.player_attack_timer = 10.0;
    let events = update_combat(
        &mut ChaCha8Rng::seed_from_u64(7),
        state,
        0.1,
        &CombatBonuses::default(),
        &mut Achievements::default(),
        &derived,
        11,
        30,
    );
    events
        .iter()
        .find_map(|e| match e {
            CombatEvent::EnemyDied { xp_gained } => Some(*xp_gained),
            _ => None,
        })
        .expect("the enemy dies")
}

/// XP for an hour away.
fn offline_xp(state: &mut GameState) -> u64 {
    state.last_save_time = quest::core::clock::now_secs() - 3600;
    process_offline_progression(&mut ChaCha8Rng::seed_from_u64(7), state, 0.0).xp_gained
}

/// The clock can move a second between two calls.
fn assert_ratio(with: u64, without: u64, expected: f64) {
    let ratio = with as f64 / without as f64;
    assert!(
        (ratio - expected).abs() < 0.01,
        "expected {expected}x the XP, got {ratio}x ({with} against {without})"
    );
}

#[test]
fn xp_gain_affix_raises_kill_and_offline_xp() {
    let learned = || {
        hero_with(vec![item(
            EquipmentSlot::Amulet,
            AttributeBonuses::new(),
            &[(AffixType::XPGain, 40.0)],
        )])
    };
    assert_ratio(
        kill_xp(&mut learned(), &NO_SOULFORGE),
        kill_xp(&mut hero_with(vec![]), &NO_SOULFORGE),
        1.4,
    );
    assert_ratio(
        offline_xp(&mut learned()),
        offline_xp(&mut hero_with(vec![])),
        1.4,
    );
}

#[test]
fn xp_gain_affixes_add_up() {
    let mut state = hero_with(vec![
        item(
            EquipmentSlot::Amulet,
            AttributeBonuses::new(),
            &[(AffixType::XPGain, 40.0)],
        ),
        item(
            EquipmentSlot::Ring,
            AttributeBonuses::new(),
            &[(AffixType::XPGain, 50.0)],
        ),
    ]);
    assert_ratio(
        kill_xp(&mut state, &NO_SOULFORGE),
        kill_xp(&mut hero_with(vec![]), &NO_SOULFORGE),
        1.9,
    );
}

#[test]
fn wisdom_and_charisma_on_items_count_like_the_heros_own() {
    let attributes = AttributeBonuses {
        wis: 7,
        cha: 13,
        ..AttributeBonuses::new()
    };
    let worn = || hero_with(vec![item(EquipmentSlot::Helmet, attributes.clone(), &[])]);
    let born = || {
        let mut state = hero_with(vec![]);
        state.attributes.set(AttributeType::Wisdom, 17);
        state.attributes.set(AttributeType::Charisma, 23);
        state
    };

    let plain = kill_xp(&mut hero_with(vec![]), &NO_SOULFORGE);
    let expected = kill_xp(&mut born(), &NO_SOULFORGE);
    assert!(expected > plain);
    assert_eq!(kill_xp(&mut worn(), &NO_SOULFORGE), expected);
    assert_ratio(offline_xp(&mut worn()), offline_xp(&mut born()), 1.0);
}

#[test]
fn soulforge_level_raises_the_xp_an_item_gives() {
    let mut levels = NO_SOULFORGE;
    levels[5] = 5; // Amulet, x1.30
    let mut state = hero_with(vec![item(
        EquipmentSlot::Amulet,
        AttributeBonuses::new(),
        &[(AffixType::XPGain, 40.0)],
    )]);
    let plain = kill_xp(&mut hero_with(vec![]), &NO_SOULFORGE);
    assert_ratio(kill_xp(&mut state, &levels), plain, 1.52);

    state.recalculate_derived_stats(&levels);
    let plain = offline_xp(&mut hero_with(vec![]));
    assert_ratio(offline_xp(&mut state), plain, 1.52);
}

#[test]
fn god_items_raise_xp() {
    let plain = kill_xp(&mut hero_with(vec![]), &NO_SOULFORGE);
    // +40% XP, and +20 Wisdom (+50% XP) on the first two
    for (definition, expected) in [
        (asprika_definition(), 2.1),
        (sleipnir_definition(), 2.1),
        (megingjord_definition(), 1.4),
    ] {
        let mut state = hero_with(vec![definition.to_item()]);
        assert_ratio(kill_xp(&mut state, &NO_SOULFORGE), plain, expected);
        assert_ratio(
            offline_xp(&mut state),
            offline_xp(&mut hero_with(vec![])),
            expected,
        );
    }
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
