//! Item power (⚡) as base power × roll quality: the acceptance criteria of
//! issue #618, the issue's reference items, and robustness for odd items.

use quest::god_items::{get_god_item_definition, GodItemId};
use quest::items::drops::ilvl_for_zone;
use quest::items::generation::generate_item_with_rng;
use quest::items::types::{Affix, AffixType, AttributeBonuses, EquipmentSlot, Item, Rarity};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// The generator shares its roll ranges with the power score. This pins the
/// generator's output, so a change to the shared code can't silently alter the
/// roll sequence that fixtures and seeded runs depend on.
#[test]
fn generator_roll_sequence_is_unchanged() {
    let mut rng = ChaCha8Rng::seed_from_u64(618);
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for _ in 0..50 {
        for rarity in [
            Rarity::Common,
            Rarity::Magic,
            Rarity::Rare,
            Rarity::Epic,
            Rarity::Legendary,
            Rarity::Mythic,
        ] {
            for ilvl in [1, 10, 40, 100, 300, 500] {
                let item = generate_item_with_rng(EquipmentSlot::Weapon, rarity, ilvl, &mut rng);
                for byte in serde_json::to_string(&item).unwrap().bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
    }
    assert_eq!(hash, 0x5ab3_a153_6ecb_a07b, "got {hash:#018x}");
}

const GOD_ITEMS: [GodItemId; 3] = [
    GodItemId::Asprika,
    GodItemId::Sleipnir,
    GodItemId::Megingjord,
];

fn item(rarity: Rarity, ilvl: u32, tier: u8, attrs: &[u64], affixes: &[(AffixType, f64)]) -> Item {
    let attr = |i: usize| attrs.get(i).copied().unwrap_or(0);
    Item {
        slot: EquipmentSlot::Weapon,
        rarity,
        ilvl,
        tier,
        base_name: "Test".to_string(),
        display_name: "Test".to_string(),
        attributes: AttributeBonuses {
            str: attr(0),
            dex: attr(1),
            con: attr(2),
            int: attr(3),
            wis: attr(4),
            cha: attr(5),
        },
        affixes: affixes
            .iter()
            .map(|&(affix_type, value)| Affix { affix_type, value })
            .collect(),
        god_item_id: None,
    }
}

// ── Reference items from issue #618 ─────────────────────────────────

#[test]
fn reference_items_score_as_designed() {
    use AffixType::*;
    let legendary = |ilvl, tier, attrs: &[u64], affixes: &[(AffixType, f64)]| {
        item(Rarity::Legendary, ilvl, tier, attrs, affixes).power()
    };

    let a = legendary(
        40,
        6,
        &[6],
        &[
            (HPBonus, 125.0),
            (DamageReduction, 14.0),
            (CritMultiplier, 0.53),
            (DamageReduction, 15.0),
            (HPBonus, 121.0),
        ],
    );
    let b = legendary(
        40,
        9,
        &[10, 8],
        &[
            (HPBonus, 102.0),
            (HPRegen, 13.0),
            (DamageReflection, 13.0),
            (XPGain, 12.0),
        ],
    );
    let c = legendary(
        100,
        9,
        &[22, 18, 16],
        &[
            (DamagePercent, 38.0),
            (DamagePercent, 36.0),
            (DamagePercent, 33.0),
            (CritChance, 30.0),
            (CritMultiplier, 1.30),
        ],
    );
    let d = legendary(
        300,
        9,
        &[53, 43],
        &[
            (DamagePercent, 96.0),
            (CritChance, 75.0),
            (HPBonus, 693.0),
            (DamageReduction, 85.0),
            (XPGain, 75.0),
        ],
    );
    let e = legendary(500, 9, &[104, 104, 104], &[(DamagePercent, 173.0); 5]);
    let [asprika, sleipnir, megingjord] =
        GOD_ITEMS.map(|id| get_god_item_definition(id).to_item().power());

    assert_eq!(
        [a, b, c, d, e, asprika, sleipnir, megingjord],
        [154, 180, 388, 1010, 1733, 2304, 2600, 2564],
    );
}

// ── Statistical checks over generated items ─────────────────────────

#[test]
fn generated_legendaries_order_by_tier() {
    let mut rng = ChaCha8Rng::seed_from_u64(6180);
    let mut by_tier: Vec<Vec<u32>> = vec![Vec::new(); 10];
    for _ in 0..50_000 {
        let item = generate_item_with_rng(EquipmentSlot::Weapon, Rarity::Legendary, 100, &mut rng);
        by_tier[item.tier as usize].push(item.power());
    }

    let mean = |powers: &[u32]| powers.iter().sum::<u32>() as f64 / powers.len() as f64;
    for (tier, pair) in by_tier.windows(2).enumerate() {
        assert!(
            mean(&pair[0]) < mean(&pair[1]),
            "T{tier} should average below T{}",
            tier + 1
        );
    }
    assert!(by_tier[9].iter().min() >= by_tier[6].iter().max());
    for powers in &by_tier {
        let (min, max) = (powers.iter().min().unwrap(), powers.iter().max().unwrap());
        assert!(*max as f64 / *min as f64 <= 1.3);
    }
}

#[test]
fn median_legendary_power_rises_with_every_zone() {
    let mut previous = 0;
    for zone in 1..=50 {
        // Same seed per zone, so only the zone differs between samples.
        let mut rng = ChaCha8Rng::seed_from_u64(50);
        let mut powers: Vec<u32> = (0..1_001)
            .map(|_| {
                generate_item_with_rng(
                    EquipmentSlot::Weapon,
                    Rarity::Legendary,
                    ilvl_for_zone(zone),
                    &mut rng,
                )
                .power()
            })
            .collect();
        powers.sort_unstable();
        let median = powers[powers.len() / 2];
        assert!(
            median > previous,
            "Zone {zone} median {median} should exceed the previous zone's {previous}"
        );
        previous = median;
    }
}

// ── God items ───────────────────────────────────────────────────────

#[test]
fn god_items_outscore_a_perfect_zone_50_legendary() {
    let perfect = item(
        Rarity::Legendary,
        ilvl_for_zone(50),
        9,
        &[104, 104, 104],
        &[(AffixType::DamagePercent, 173.0); 5],
    );
    for id in GOD_ITEMS {
        let mut god_item = get_god_item_definition(id).to_item();
        assert!(god_item.power() > perfect.power(), "{id:?}");

        // A god item saved without tier or ilvl loads as T1 / ilvl 10.
        god_item.tier = 1;
        god_item.ilvl = 10;
        assert!(
            god_item.power() > perfect.power(),
            "{id:?} from an old save"
        );
    }
}

// ── Odd and legacy items ────────────────────────────────────────────

#[test]
fn gaining_an_affix_never_lowers_power() {
    let rolls = [
        (AffixType::DamagePercent, 40.0),
        (AffixType::CritChance, 38.0),
        (AffixType::HPBonus, 200.0),
        (AffixType::Unknown, 100.0),
        (AffixType::XPGain, 1.0),
        (AffixType::HPRegen, 24.0),
        (AffixType::DamageReduction, 24.0),
    ];
    let powers: Vec<u32> = (0..=rolls.len())
        .map(|n| item(Rarity::Legendary, 100, 9, &[24], &rolls[..n]).power())
        .collect();
    assert!(powers.is_sorted(), "{powers:?}");
}

#[test]
fn unknown_affixes_add_nothing() {
    let plain = item(Rarity::Magic, 10, 5, &[1], &[]);
    let unknown = item(Rarity::Magic, 10, 5, &[1], &[(AffixType::Unknown, 1e9)]);
    assert_eq!(plain.power(), unknown.power());
}

#[test]
fn values_beyond_todays_ranges_count_as_perfect_rolls() {
    // Affixes were rebalanced downwards, so old saves hold larger values.
    let perfect = item(
        Rarity::Epic,
        10,
        9,
        &[12],
        &[(AffixType::DamagePercent, 6.0); 4],
    );
    let oversized = item(
        Rarity::Epic,
        10,
        9,
        &[u64::from(u32::MAX); 6],
        &[(AffixType::DamagePercent, f64::MAX); 9],
    );
    assert_eq!(oversized.power(), perfect.power());
}

#[test]
fn malformed_items_score_within_their_rarity() {
    // Nothing rolled at all: the base alone, with no roll bonus.
    assert_eq!(item(Rarity::Common, 10, 9, &[], &[]).power(), 10);
    // Commons never roll affixes, so one adds nothing.
    let common = item(Rarity::Common, 10, 9, &[1], &[(AffixType::HPBonus, 50.0)]);
    assert_eq!(
        common.power(),
        item(Rarity::Common, 10, 9, &[1], &[]).power()
    );

    let base = item(Rarity::Legendary, 100, 9, &[], &[]).power();
    for bad in [-50.0, f64::NAN, f64::NEG_INFINITY] {
        let broken = item(
            Rarity::Legendary,
            100,
            9,
            &[],
            &[(AffixType::CritChance, bad)],
        );
        assert_eq!(broken.power(), base, "value {bad}");
    }

    // An ilvl no zone drops scores as the last zone; an unknown tier as T5,
    // matching how the generator scales it.
    let top = item(Rarity::Legendary, 500, 9, &[], &[]).power();
    assert_eq!(item(Rarity::Legendary, u32::MAX, 9, &[], &[]).power(), top);
    assert_eq!(
        item(Rarity::Legendary, 0, 200, &[], &[]).power(),
        item(Rarity::Legendary, 10, 5, &[], &[]).power()
    );
}
