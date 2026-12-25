//! Integration tests for The Ferryman (spec 9): the crossing loop, the
//! colony's growth, Drive compounding, and the era ending.

use quest::core::clock::{SignedDuration, UtcTime};
use quest::vessel::colony::{ColonyState, District};
use quest::vessel::junction::current_junction_cards;
use quest::vessel::souls::{SoulId, Station};
use quest::vessel::voyage::VoyageState;

fn t0() -> UtcTime {
    "2026-07-03T12:00:00Z".parse().unwrap()
}

fn can_buy_drive(c: &ColonyState) -> bool {
    !c.drive_maxed() && c.salvage >= c.drive_cost()
}
fn can_buy_ward(c: &ColonyState) -> bool {
    !c.ward_maxed() && c.salvage >= c.ward_cost()
}

/// The "balanced" line the campaign is tuned around: spend the Salvage in
/// hand keeping the two yards in step — Drive when it's behind or level,
/// otherwise the hold. A Drive at its limit sells nothing, so then the rest
/// goes to the hold. Mirrors how a player steering the middle would spend.
fn balanced_spend(c: &mut ColonyState) {
    loop {
        let bought = if c.drive_level <= c.cap_level && can_buy_drive(c) {
            c.buy_drive()
        } else if c.salvage >= c.cap_cost() {
            c.buy_capacity()
        } else if can_buy_drive(c) {
            c.buy_drive()
        } else {
            false
        };
        if !bought {
            break;
        }
    }
}

fn drive_only_spend(c: &mut ColonyState) {
    while c.buy_drive() {}
}
fn cap_only_spend(c: &mut ColonyState) {
    while c.buy_capacity() {}
}
/// Ward-lean line: soften the dark's daily bite first — keep the Ward a
/// step ahead of both other yards, then spend like the balanced line. The
/// documented "deliberate slower branch": more crossings, a longer era,
/// and the highest share of the world saved.
fn ward_lean_spend(c: &mut ColonyState) {
    loop {
        let bought = if c.ward_level <= c.drive_level.min(c.cap_level) + 1 && can_buy_ward(c) {
            c.buy_ward()
        } else if c.drive_level <= c.cap_level && can_buy_drive(c) {
            c.buy_drive()
        } else if c.salvage >= c.cap_cost() {
            c.buy_capacity()
        } else if can_buy_drive(c) {
            c.buy_drive()
        } else if can_buy_ward(c) {
            c.buy_ward()
        } else {
            false
        };
        if !bought {
            break;
        }
    }
}

/// Souls-first optimal line: empty the world in the fewest crossings (each
/// crossing is a dark toll), so lean into the hold — but keep just enough
/// Drive that the crossings still turn around fast. Two hold levels per Drive.
fn cap_lean_spend(c: &mut ColonyState) {
    loop {
        let bought = if c.cap_level <= c.drive_level * 2 && c.salvage >= c.cap_cost() {
            c.buy_capacity()
        } else if can_buy_drive(c) {
            c.buy_drive()
        } else if c.salvage >= c.cap_cost() {
            c.buy_capacity()
        } else {
            false
        };
        if !bought {
            break;
        }
    }
}

/// The ferry-era balance envelope, asserted (vessel-act2 spec). Once a
/// manual `#[ignore]`d tuning sweep, now the CI gate that validates the
/// era's pacing constants (including the Riftglass/Dock magnitudes) against
/// the campaign's targets. Bands carry wide headroom in the spirit of
/// `simulator --check-progression` — only structural regressions trip them.
///
/// Measured 2026-12-25 (deterministic — seeded sim, pure-function weather):
///   drive-only:  98 crossings, 11.2 mo, 66.7% saved   (the reckless trap)
///   cap-only:    14 crossings,  7.9 mo, 74.3% saved   (the other trap: twice the era)
///   balanced:    20 crossings,  3.1 mo, 87.0% saved   (the tuned ~3-month campaign)
///   cap-lean:    18 crossings,  3.0 mo, 87.7% saved   (souls-first)
///   ward-lean:   28 crossings,  4.8 mo, 92.9% saved   (deliberate slow branch)
#[test]
fn strategy_sweep_holds_the_campaign_envelope() {
    let scale = quest::vessel::voyage::time_scale();
    let mut months = std::collections::HashMap::new();
    let mut saved = std::collections::HashMap::new();
    let mut crossings_by = std::collections::HashMap::new();
    for (name, spend) in [
        ("drive-only", drive_only_spend as fn(&mut ColonyState)),
        ("cap-only", cap_only_spend),
        ("balanced", balanced_spend),
        ("cap-lean", cap_lean_spend),
        ("ward-lean", ward_lean_spend),
    ] {
        let (crossings, first, _last, delivered, total, dock_hours) = run_era_with(spend, 1.0);
        let mo = (total as f64 / scale + dock_hours / 24.0) / 30.0;
        let pct = delivered as f64 / (quest::vessel::colony::INITIAL_SOULS as f64) * 100.0;
        eprintln!(
            "{name:>12}: {crossings:>3} crossings  {mo:>4.1} mo total  {pct:>4.1}% saved  \
             (C1 {:.0}d)",
            first as f64 / scale,
        );
        months.insert(name, mo);
        saved.insert(name, pct);
        crossings_by.insert(name, crossings);
    }

    // The tuned campaign: a long, felt run of crossings across ~3 months.
    assert!(
        (15..=30).contains(&crossings_by["balanced"]),
        "balanced era is a long, felt run of crossings ({})",
        crossings_by["balanced"]
    );
    assert!(
        (2.5..=4.5).contains(&months["balanced"]),
        "balanced era lands on the ~3-month campaign target ({:.1})",
        months["balanced"]
    );
    assert!(
        saved["balanced"] >= 84.0,
        "the balanced line carries most of the world ({:.1}%)",
        saved["balanced"]
    );
    // The naive extreme stays a trap — chasing pure speed never widens the
    // hold, so the world stays full and bleeds the longest.
    assert!(
        saved["drive-only"] <= 74.0,
        "the reckless drive-only line leaves the most to the dark ({:.1}%)",
        saved["drive-only"]
    );
    // The Ward branch is the documented deliberate trade: a longer era for
    // the highest share of the world saved.
    assert!(
        saved["ward-lean"] >= 90.0,
        "the ward-lean line saves the most ({:.1}%)",
        saved["ward-lean"]
    );
    assert!(
        months["ward-lean"] > months["balanced"],
        "the ward-lean line pays for it in era length ({:.1} vs {:.1} mo)",
        months["ward-lean"],
        months["balanced"]
    );
}

/// The collection-achievement thresholds stay earnable inside the balance
/// envelope (achievements spec, Vessel Act Milestones): a balanced era must
/// actually set records that clear Heavy Lading and The Swift Passage, and
/// the capacity formula's Lv7 floor must clear Heavy Lading on its own. A
/// retune of `CAP_GROWTH` / `DRIVE_DECAY` / port-call time that strands
/// either achievement fails here instead of shipping unearnable.
#[test]
fn the_collection_thresholds_stay_inside_the_envelope() {
    use quest::achievements::data::{HEAVY_LADING_SOULS, SWIFT_PASSAGE_DAYS};
    use quest::vessel::colony::{BASE_CAPACITY, CAP_GROWTH};

    let colony = run_era_colony(balanced_spend, 1.0);
    assert!(
        colony.records.most_carried >= HEAVY_LADING_SOULS,
        "a balanced era carries a Heavy Lading load ({} < {})",
        colony.records.most_carried,
        HEAVY_LADING_SOULS
    );
    assert!(
        colony.records.fastest_days <= SWIFT_PASSAGE_DAYS,
        "a balanced era sets a Swift Passage record ({} > {})",
        colony.records.fastest_days,
        SWIFT_PASSAGE_DAYS
    );

    let cap7 = (f64::from(BASE_CAPACITY) * CAP_GROWTH.powi(7)).round() as u32;
    assert!(
        cap7 >= HEAVY_LADING_SOULS,
        "Cap Lv7 alone clears Heavy Lading ({cap7} < {HEAVY_LADING_SOULS})"
    );
}

/// End-to-end: the collection observers read a REAL maiden crossing the
/// way `main.rs` does (mask conversion and all). `cross()` plays the
/// accept-everyone line — every ask accepted, every refit door taken — so
/// the crew fills to seven and The Full Table unlocks from genuine voyage
/// state; the maiden's ~37 sea-days and 7-soul delivery correctly do NOT
/// clear The Swift Passage or Heavy Lading. (The achievement handlers are
/// not themselves act2-gated — the gate is the voyage loop that calls
/// them, which is why this lives beside the era harness, not the flag-on
/// suite.)
#[test]
fn the_collection_observers_read_a_real_crossing() {
    use quest::achievements::types::AchievementId;
    use quest::achievements::Achievements;

    let mut v = VoyageState::begin("observe".to_string(), 7, t0());
    v.intro_pending = false;
    let days = cross(&mut v);

    let mut a = Achievements::default();
    // The exact mask math the voyage loop uses.
    let visited_mask = v
        .visited
        .iter()
        .fold(0u64, |m, w| m | (1u64 << (w.0 as u64 % 64)));
    let hailed_mask = v.hailed.iter().fold(0u8, |m, s| m | (1u8 << (s % 8)));
    a.on_voyage_observed(
        visited_mask,
        hailed_mask,
        v.rumors.len(),
        v.refits.len(),
        None,
    );

    assert_eq!(
        a.waypoints_docked_mask.count_ones() as usize,
        v.visited.len(),
        "the union mirrors the crossing's docks exactly"
    );
    assert!(
        (22..=28).contains(&v.visited.len()),
        "one crossing sees one path's worth of the chart ({})",
        v.visited.len()
    );
    assert!(
        !a.is_unlocked(AchievementId::EveryStarAHarbor),
        "a single crossing cannot cover all 38 waypoints"
    );

    let delivered = v.aboard_count() as u32;
    a.on_landfall(delivered, days, v.aboard_count(), None);
    assert_eq!(v.aboard_count(), 7, "accept-everyone fills the table");
    assert!(a.is_unlocked(AchievementId::TheFullTable));
    assert!(
        !a.is_unlocked(AchievementId::TheSwiftPassage),
        "the maiden voyage ({days} sea-days) is no Swift Passage"
    );
    assert!(!a.is_unlocked(AchievementId::HeavyLading));
}

/// The Dock's patience trade, asserted (vessel-act2 spec): jumping at full
/// Riftglass charge must never save fewer souls than always jumping at 0%.
/// This is what validates `RIFTGLASS_BASE_HOURS_TO_FULL` and the
/// partial-charge penalty magnitudes (once flagged "not yet
/// simulator-validated") against the era's targets.
///
/// Measured 2026-12-25: full charge 20 crossings / 3.1 mo / 87.0% saved;
/// always-0% jumps save 84.8% — patience pays.
#[test]
fn dock_time_across_charge_policies() {
    let scale = quest::vessel::voyage::time_scale();
    let mut results = Vec::new();
    for (name, charge) in [("always full charge", 1.0), ("always jump at 0%", 0.0)] {
        let (crossings, _first, _last, delivered, total, dock_hours) =
            run_era_with(balanced_spend, charge);
        let mo = (total as f64 / scale + dock_hours / 24.0) / 30.0;
        let pct = delivered as f64 / (quest::vessel::colony::INITIAL_SOULS as f64) * 100.0;
        eprintln!("{name:>20}: {crossings:>3} crossings  {mo:>4.1} mo total  {pct:>4.1}% saved");
        results.push((delivered, mo));
    }
    let (full_delivered, full_mo) = results[0];
    let (rush_delivered, _) = results[1];
    assert!(
        full_delivered >= rush_delivered,
        "patience at the Dock never saves fewer souls ({full_delivered} vs {rush_delivered})"
    );
    assert!(
        (2.5..=4.5).contains(&full_mo),
        "the patient balanced era still lands in the ~3-month campaign window ({full_mo:.1} mo)"
    );
}

/// Sail a whole crossing to the Tree, staffing the crew, and return its
/// day count and the finale.
fn cross(v: &mut VoyageState) -> u64 {
    use quest::vessel::voyage::real_duration_for_game_minutes;
    v.set_station(SoulId(0), Some(Station::Helm));
    v.set_station(SoulId(1), Some(Station::Tender));
    v.set_station(SoulId(2), Some(Station::Watch));
    // The maiden voyage (crossing 1) is navigated by the ferryman; ferry runs
    // (crossing 2+) navigate themselves, so we only make the choices on the
    // first. Step in fine game-minute increments so the measured day count is
    // the real one, not a coarse-stepping artifact.
    let maiden = v.crossing_number == 1;
    let mut now = t0();
    let mut guard = 0;
    while !v.arrived() {
        guard += 1;
        assert!(guard < 200_000, "stuck at {:?}", v.phase);
        if maiden && v.current_waypoint().is_some() {
            v.play_arrival_scene();
            if v.pending_ask.is_some() && !v.accept_ask() {
                v.decline_ask();
            }
            if v.pending_refit.is_some() {
                v.choose_refit(true);
            }
            let cards = current_junction_cards(v);
            if !cards.is_empty() && !v.arrived() {
                let road = cards.iter().find(|c| c.selectable).unwrap().road.id;
                v.depart(road).unwrap();
            }
        }
        now += real_duration_for_game_minutes(60);
        v.tick(now);
    }
    v.day_index()
}

/// Play a full era: crossing after crossing until the world empties.
/// Returns (crossings, first-crossing days, last-crossing days, delivered).
fn run_era() -> (u32, u64, u64, u64) {
    let (c, f, l, d, _, _) = run_era_with(balanced_spend, 1.0);
    (c, f, l, d)
}

/// Play a full era under an arbitrary spend policy, jumping through the
/// Dock/Wormhole (spec 9 addendum) at a fixed Riftglass `charge` every
/// crossing. Returns (crossings, first-days, last-days, delivered,
/// total-game-days, total-dock-real-hours). For records-level assertions
/// (`CrossingRecords`), use `run_era_colony`, which shares this loop.
fn run_era_with(spend: fn(&mut ColonyState), charge: f64) -> (u32, u64, u64, u64, u64, f64) {
    let (c, f, l, d, t, h, _) = run_era_full(spend, charge);
    (c, f, l, d, t, h)
}

/// Play a full era and return the finished colony (records and all).
fn run_era_colony(spend: fn(&mut ColonyState), charge: f64) -> ColonyState {
    run_era_full(spend, charge).6
}

#[allow(clippy::type_complexity)]
fn run_era_full(
    spend: fn(&mut ColonyState),
    charge: f64,
) -> (u32, u64, u64, u64, u64, f64, ColonyState) {
    let mut colony = ColonyState::found("era".to_string());
    let mut before: Option<VoyageState> = None;
    let mut first_days = 0;
    let mut last_days;
    let mut total_days = 0u64;
    let mut total_dock_hours = 0.0f64;
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 500, "era never ended");
        let n = colony.crossings_completed;
        let mut v = match &before {
            None => VoyageState::begin("era".to_string(), 7, t0()),
            Some(before) => {
                VoyageState::begin_ferry(before, colony.era_seed ^ n as u64, t0(), &colony, charge)
            }
        };
        v.intro_pending = false;
        let days = cross(&mut v);
        if n == 0 {
            first_days = days;
        }
        last_days = days;
        total_days += days;
        let delivered = v.delivered();
        if std::env::var("RAMPDBG").is_ok() {
            eprintln!(
                "  C{:>2}: {:>4.1} real-days  (drive Lv{} cap Lv{})  carried {}",
                colony.crossings_completed + 1,
                days as f64 / quest::vessel::voyage::time_scale(),
                colony.drive_level,
                colony.cap_level,
                delivered
            );
        }
        colony.deliver_crossing(delivered, days, days * 10, days);
        before = Some(v);
        // On arrival, spend the crossing's Salvage in the yards.
        spend(&mut colony);
        if colony.era_over() {
            return (
                colony.crossings_completed,
                first_days,
                last_days,
                colony.souls_delivered,
                total_days,
                total_dock_hours,
                colony,
            );
        }
        // Dock/Wormhole (spec 9 addendum): real time passes reaching
        // `charge` before the next crossing begins.
        colony.dock(t0());
        total_dock_hours += colony.riftglass_hours_to_full() * charge.clamp(0.0, 1.0);
        colony.undock();
    }
}

#[test]
fn the_first_crossing_founds_the_colony_and_delivers_its_crew() {
    let mut v = VoyageState::begin("found".to_string(), 7, t0());
    v.intro_pending = false;
    cross(&mut v);
    let survivors = v.aboard_count() as u32;
    assert!(survivors >= 3, "the launch trio at least came ashore");

    let mut colony = ColonyState::found("found".to_string());
    colony.deliver_crossing(survivors, v.day_index(), 200, 12);
    assert_eq!(colony.souls_delivered, survivors as u64);
    assert_eq!(colony.crossings_completed, 1);
    assert!(
        colony.salvage > quest::vessel::colony::STARTING_SALVAGE,
        "the maiden landfall pays out Salvage on top of the founding grant"
    );
}

#[test]
fn a_late_look_at_the_landfall_costs_nothing() {
    let mut seen_at_once = VoyageState::begin("late".to_string(), 7, t0());
    let days = cross(&mut seen_at_once);
    let mut seen_late = seen_at_once.clone();
    seen_late.tick(t0() + SignedDuration::from_hours(60 * 24));
    assert_eq!(seen_late.day_index(), days);
    seen_late.take_finale_playback().unwrap();
    assert_eq!(seen_late.log.last().unwrap().day, days);
}

#[test]
fn the_finale_puts_an_open_scene_back_and_the_epilogue_is_not_kept() {
    use quest::vessel::persistence::{load_voyage_from_path, save_voyage_to_path};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("voyage.json");
    let reload = |v: &VoyageState| {
        save_voyage_to_path(v, &path).unwrap();
        load_voyage_from_path(&path, "pages").unwrap()
    };
    let mut v = VoyageState::begin("pages".to_string(), 7, t0());
    let port = v.play_arrival_scene().unwrap();
    v.pages.scene = Some(quest::vessel::ScenePlay {
        playback: port.clone(),
        index: 1,
    });
    cross(&mut v);
    v.unread_scenes.clear();
    let finale = v.take_finale_playback().unwrap();
    v.open_finale(finale.clone(), false);
    let mut v = reload(&v);
    assert_eq!(v.pages.scene.take().unwrap().playback, finale);
    assert_eq!(v.take_next_unread_scene(), Some(port));

    // The epilogue counts as played from the moment it opens.
    let mut colony = ColonyState::found("pages".to_string());
    colony.souls_remaining = 0;
    let playback = colony.take_era_end_playback().unwrap();
    v.pages.scene = Some(quest::vessel::ScenePlay { playback, index: 0 });
    assert!(reload(&v).pages.is_empty());
}

#[test]
fn a_ferry_run_carries_passengers_and_the_rested_crew() {
    let mut colony = ColonyState::found("ferry".to_string());
    // 8,000 delivered founds the Quay (500) and Granary (3,500), not yet the
    // Hearth (10k). Three Shipwright levels widen the base hold; the two
    // founded districts add their standing bonuses on top. Some Drive too.
    colony.souls_delivered = 8_000;
    colony.cap_level = 3;
    colony.drive_level = 2;
    let widened = (f64::from(quest::vessel::colony::BASE_CAPACITY)
        * quest::vessel::colony::CAP_GROWTH.powi(3))
    .round() as u32;
    let expected_capacity = widened + 110 + 140;
    // A crew with a strained soul (spec 8) — coming home is rest.
    let mut before = VoyageState::begin("ferry".to_string(), 1, t0());
    before.souls[2].strain = 2;

    colony.crossings_completed = 16;
    let v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 1.0);
    assert_eq!(v.crossing_number, 17);
    colony.crossings_completed = 1;
    let v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 1.0);
    assert_eq!(v.crossing_number, 2);
    assert_eq!(
        v.passengers, expected_capacity,
        "base plus every founded district's bonus"
    );
    assert!(v.drive_time_mult < 1.0, "drive sails her faster");
    assert!(
        v.souls.iter().all(|s| s.strain == 0),
        "the crew came home to rest"
    );
    // Ferry runs get no authored recruit asks.
    let mut v = v;
    v.set_station(SoulId(0), Some(Station::Helm));
    v.set_station(SoulId(1), Some(Station::Tender));
    let mut now = t0();
    for _ in 0..300 {
        v.play_arrival_scene();
        assert!(v.pending_ask.is_none(), "no pilgrims board a ferry run");
        if v.pending_refit.is_some() {
            v.choose_refit(true);
        }
        let cards = current_junction_cards(&v);
        if !cards.is_empty() && !v.arrived() {
            let road = cards.iter().find(|c| c.selectable).unwrap().road.id;
            v.depart(road).unwrap();
        }
        now += SignedDuration::from_hours(12);
        v.tick(now);
        if v.arrived() {
            break;
        }
    }
    assert!(v.arrived(), "the ferry run reaches the Tree");
}

#[test]
fn an_era_ferries_most_of_the_world_across_a_ramping_run_of_crossings() {
    let (crossings, first_days, last_days, delivered) = run_era();
    eprintln!("era: {crossings} crossings, {first_days}d -> {last_days}d, {delivered} delivered");
    // The tuned campaign: a long run of crossings you feel the ramp in — a
    // two-week maiden voyage that builds up over the first handful, then a fast
    // fun stretch of quick turnarounds while the loads climb.
    assert!(
        (15..=30).contains(&crossings),
        "the era is a long, felt run of crossings ({crossings})"
    );
    assert!(
        delivered >= 78_000,
        "the balanced line still carries most of the 100k world ({delivered} delivered)"
    );
    assert!(
        last_days < first_days,
        "drive trims each crossing — the maiden voyage is the slowest ({first_days}d -> {last_days}d)"
    );

    // Prove the loop feels like progress the whole way: playing the balanced
    // line (Salvage spent on both yards each arrival), the hold grows across
    // the era, all six districts are founded, and they land spread out.
    let mut colony = ColonyState::found("districts".to_string());
    let mut founded_on = Vec::new();
    let mut world_milestones_on = Vec::new();
    let mut sizes = Vec::new();
    let mut crossing = 0;
    while !colony.era_over() {
        crossing += 1;
        let carried = if crossing == 1 {
            6
        } else {
            colony.next_expedition()
        };
        sizes.push(colony.expedition_size());
        let delivery = colony.deliver_crossing(carried, 32, 320, 10);
        for d in delivery.new_districts {
            founded_on.push((colony.crossings_completed, d));
        }
        for m in delivery.new_world_milestones {
            world_milestones_on.push((colony.crossings_completed, m));
        }
        balanced_spend(&mut colony);
    }
    assert_eq!(
        founded_on.len(),
        6,
        "all six districts founded: {founded_on:?}"
    );
    // World milestones (the ferry era's other discovery axis, the old
    // world's decline rather than the colony's growth) all fire exactly
    // once each, in order, somewhere across the era.
    assert_eq!(
        world_milestones_on.len(),
        5,
        "all five world milestones pass exactly once: {world_milestones_on:?}"
    );
    assert!(
        world_milestones_on
            .windows(2)
            .all(|w| w[0].0 <= w[1].0 && w[0].1.title() != w[1].1.title()),
        "world milestones fire in order, one each: {world_milestones_on:?}"
    );
    assert!(
        colony.has_district(District::Charthouse),
        "the Charthouse (pop 66k) is reached near the finale"
    );
    // Districts are spread out, not bunched — at least three distinct crossings.
    let distinct: std::collections::HashSet<u32> = founded_on.iter().map(|(c, _)| *c).collect();
    assert!(
        distinct.len() >= 3,
        "milestones are spread across the era: {founded_on:?}"
    );
    // The hold never shrinks — the Shipwright only ever widens her — and grows
    // dramatically from launch to finale as Salvage is spent.
    assert!(
        sizes.windows(2).all(|w| w[1] >= w[0]),
        "the hold grows (or holds) every crossing: {sizes:?}"
    );
    assert!(
        *sizes.last().unwrap() > sizes[1] * 5,
        "the ferry ends far larger than it began ({} -> {})",
        sizes[1],
        sizes.last().unwrap()
    );
}

#[test]
fn skilled_play_saves_far_more_souls_than_reckless_play() {
    // The design intent, as a gate: because the dark takes a toll every day a
    // crossing is underway, the souls-first line (a big hold that empties the
    // world fast, kept quick with just enough Drive) saves most of it — while
    // chasing pure speed and never widening the hold runs a hundred near-empty
    // crossings, so the world stays full and a full world loses the most each
    // day. The margin is meant to be wide — skill is rewarded, not marginal.
    let (_, _, _, souls_first, _, _) = run_era_with(cap_lean_spend, 1.0);
    let (_, _, _, reckless, _, _) = run_era_with(drive_only_spend, 1.0);
    eprintln!("souls-first {souls_first} vs reckless {reckless}");
    assert!(
        souls_first >= 82_000,
        "the souls-first line carries most of the world home ({souls_first})"
    );
    assert!(
        reckless <= 74_000,
        "the reckless drive-only line leaves the most to the dark ({reckless})"
    );
    assert!(
        souls_first >= reckless + 15_000,
        "skilled play saves far more — a wide margin ({souls_first} vs {reckless})"
    );
}

#[test]
fn the_colony_grows_through_its_districts() {
    let mut colony = ColonyState::found("grow".to_string());
    assert!(colony.districts().is_empty());
    // Deliver until the Hearth (pop 10,000).
    while !colony.has_district(District::Hearth) {
        colony.souls_remaining = colony.souls_remaining.max(600);
        colony.deliver_crossing(600, 30, 300, 10);
    }
    assert!(colony.has_district(District::Quay));
    assert!(colony.has_district(District::Granary));
    assert!(colony.has_district(District::Hearth));
}

#[test]
fn old_saves_have_no_colony_and_resume_on_crossing_one() {
    // A pre-ferryman voyage has crossing_number defaulting to 1.
    let v = VoyageState::begin("compat".to_string(), 1, t0());
    let mut json: serde_json::Value = serde_json::to_value(&v).unwrap();
    let obj = json.as_object_mut().unwrap();
    obj.remove("crossing_number");
    obj.remove("passengers");
    obj.remove("drive_time_mult");
    let loaded: VoyageState = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.crossing_number, 1);
    assert_eq!(loaded.passengers, 0);
    assert_eq!(loaded.drive_time_mult, 1.0);
}

#[test]
fn the_ferry_loop_is_offline_equivalent() {
    let colony = {
        let mut c = ColonyState::found("eq".to_string());
        c.souls_delivered = 500;
        c.drive_level = 2;
        c.cap_level = 1;
        c
    };
    let before = {
        let mut v = VoyageState::begin("eq".to_string(), 1, t0());
        v.intro_pending = false;
        v
    };
    let build = || {
        let mut v = VoyageState::begin_ferry(&before, 9, t0(), &colony, 1.0);
        v.set_station(SoulId(0), Some(Station::Helm));
        v.play_arrival_scene();
        v.depart(
            quest::vessel::route::roads_from(quest::vessel::route::ROUTE_START)
                .next()
                .unwrap()
                .id,
        )
        .unwrap();
        v
    };
    let horizon = t0() + SignedDuration::from_hours(8 * 24);
    let mut live = build();
    let mut now = t0();
    while now < horizon {
        now += SignedDuration::from_mins(173);
        live.tick(now.min(horizon));
    }
    let mut offline = build();
    offline.tick(horizon);
    assert_eq!(live.phase, offline.phase);
    assert_eq!(live.provisions.to_bits(), offline.provisions.to_bits());
}

#[test]
fn a_full_charge_jump_applies_no_penalty() {
    let colony = ColonyState::found("charge".to_string());
    let before = {
        let mut v = VoyageState::begin("charge".to_string(), 1, t0());
        v.intro_pending = false;
        v
    };
    let full = VoyageState::begin_ferry(&before, 3, t0(), &colony, 1.0);
    let baseline = VoyageState::begin_ferry(&before, 3, t0(), &colony, 1.0);
    assert_eq!(
        full.provisions, baseline.provisions,
        "full charge starts with a full hold, same as today"
    );
    assert_eq!(full.hull_wear, 0, "full charge starts with no hull wear");
}

#[test]
fn a_partial_charge_jump_docks_provisions_and_pre_applies_hull_wear() {
    let colony = ColonyState::found("charge".to_string());
    let before = {
        let mut v = VoyageState::begin("charge".to_string(), 1, t0());
        v.intro_pending = false;
        v
    };
    let zero = VoyageState::begin_ferry(&before, 3, t0(), &colony, 0.0);
    assert_eq!(
        zero.provisions,
        quest::vessel::voyage::LAUNCH_PROVISIONS
            - quest::vessel::voyage::MAX_PARTIAL_CHARGE_PROVISIONS_DEFICIT,
        "an immediate (0% charge) jump docks the full deficit from a full hold"
    );
    assert_eq!(
        zero.hull_wear,
        quest::vessel::voyage::MAX_PARTIAL_CHARGE_HULL_WEAR,
        "an immediate jump pre-applies the full hull-wear penalty"
    );

    let half = VoyageState::begin_ferry(&before, 3, t0(), &colony, 0.5);
    assert!(
        half.provisions > zero.provisions
            && half.provisions < quest::vessel::voyage::LAUNCH_PROVISIONS,
        "a half charge docks half the deficit — worse than full, better than zero"
    );
    assert!(
        half.hull_wear <= zero.hull_wear,
        "a higher charge never yields a worse (or equal at most) hull-wear penalty"
    );
}

#[test]
fn the_partial_charge_penalty_is_deterministic() {
    let colony = ColonyState::found("charge".to_string());
    let before = {
        let mut v = VoyageState::begin("charge".to_string(), 1, t0());
        v.intro_pending = false;
        v
    };
    let a = VoyageState::begin_ferry(&before, 3, t0(), &colony, 0.3);
    let b = VoyageState::begin_ferry(&before, 3, t0(), &colony, 0.3);
    assert_eq!(
        a.provisions.to_bits(),
        b.provisions.to_bits(),
        "same charge in, same penalty out — no randomness"
    );
    assert_eq!(a.hull_wear, b.hull_wear);
}

#[test]
fn a_jump_keeps_the_refits_the_carved_names_and_the_chart() {
    use quest::vessel::refits::RefitId;
    let mut colony = ColonyState::found("ship".to_string());
    let mut maiden = VoyageState::begin("ship".to_string(), 7, t0());
    cross(&mut maiden);
    let refits = maiden.refits.clone();
    assert!(refits.contains(&RefitId::StormSail));
    maiden.set_station(SoulId(0), None);
    assert!(maiden.mark_lost(SoulId(1)));
    let carved = maiden.carved_names();
    assert_eq!(carved.len(), 1);

    let mut second = VoyageState::begin_ferry(&maiden, 5, t0(), &colony, 1.0);
    assert_eq!(second.refits, refits);
    assert_eq!(second.carved_names(), carved);
    assert!(second.souls.iter().all(|s| s.soul != SoulId(1)));
    assert!(maiden.visited.iter().all(|p| second.charted.contains(p)));
    assert_eq!(second.visited.len(), 1, "a new crossing, a new wake");
    let mut bare = second.clone();
    bare.refits.clear();
    assert!(
        second.time_mult() < bare.time_mult(),
        "the sail still pulls"
    );

    // No yard asks a ferry run, and the names stay for every later jump.
    colony.crossings_completed = 1;
    cross(&mut second);
    assert_eq!(second.refits, refits);
    let third = VoyageState::begin_ferry(&second, 6, t0(), &colony, 1.0);
    assert_eq!(third.carved_names(), carved);
    assert!(maiden
        .visited
        .iter()
        .chain(&second.visited)
        .all(|p| third.charted.contains(p)));
}

#[test]
fn a_yard_makes_no_offer_to_a_ferry_run() {
    let colony = ColonyState::found("yard".to_string());
    // A maiden voyage that met only two yards leaves the third pair open.
    let mut before = VoyageState::begin("yard".to_string(), 1, t0());
    before.refit_doors_seen = 2;
    let mut v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 1.0);
    let mut now = t0();
    while !v.arrived() {
        now += quest::vessel::voyage::real_duration_for_game_minutes(1);
        v.tick(now);
        assert!(v.pending_refit.is_none(), "offered at {:?}", v.phase);
    }
}

#[test]
fn the_long_hold_and_the_granary_add_up() {
    use quest::vessel::refits::RefitId;
    let mut colony = ColonyState::found("hold".to_string());
    let mut before = VoyageState::begin("hold".to_string(), 1, t0());
    before.refits.push(RefitId::LongHold);
    let start = before.jump_start(&colony, 1.0);
    assert_eq!((start.provisions, start.provisions_cap), (150.0, 150.0));
    colony.souls_delivered = District::Granary.founded_at();
    let start = before.jump_start(&colony, 0.0);
    assert_eq!((start.provisions, start.provisions_cap), (135.0, 175.0));
}

#[test]
fn the_shipyard_mends_what_an_early_jump_does_to_the_hull() {
    let mut colony = ColonyState::found("slips".to_string());
    let before = VoyageState::begin("slips".to_string(), 1, t0());
    colony.souls_delivered = District::Shipyard.founded_at() - 1;
    assert_eq!(before.jump_start(&colony, 0.0).hull_wear, 3);
    colony.souls_delivered += 1;
    let v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 0.0);
    assert_eq!(v.hull_wear, 0);
    assert_eq!(v.provisions, 85.0, "the provisions are still short");
}

#[test]
fn the_beacon_builds_one_drive_level_with_each_crossing() {
    let mut colony = ColonyState::found("beacon".to_string());
    colony.souls_delivered = District::Beacon.founded_at() - 1;
    let founding = colony.deliver_crossing(10, 8, 80, 8);
    assert_eq!(founding.new_districts, [District::Beacon]);
    assert_eq!(colony.drive_level, 0, "from the next landfall on");
    let salvage = colony.salvage;
    assert!(colony.deliver_crossing(0, 8, 80, 8).beacon_built_drive);
    assert_eq!(colony.drive_level, 1);
    assert_eq!(colony.salvage, salvage + 3, "it costs no Salvage");
    for _ in 0..20 {
        colony.deliver_crossing(0, 8, 80, 8);
    }
    assert!(colony.drive_maxed());
    assert_eq!(colony.drive_level, 9);
    assert!(!colony.deliver_crossing(0, 8, 80, 8).beacon_built_drive);
}

#[test]
fn a_ferry_run_takes_the_cheapest_road_when_the_first_costs_too_much() {
    use quest::vessel::route::{WaypointId, ROADS};
    use quest::vessel::voyage::{SceneState, Trim, VoyagePhase};
    let colony = ColonyState::found("fair".to_string());
    let before = VoyageState::begin("fair".to_string(), 1, t0());
    let from_the_fair = |provisions: f64| {
        let mut v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 1.0);
        v.set_trim(Trim::Run);
        v.provisions = provisions;
        v.phase = VoyagePhase::HoldingStation {
            waypoint: WaypointId(12),
            arrived_at_min: 0,
            scene_state: SceneState::Played,
            arrived_by: Some(ROADS.iter().find(|r| r.to == WaypointId(12)).unwrap().id),
        };
        v.tick(t0() + quest::vessel::voyage::real_duration_for_game_minutes(400));
        v.current_road().map(|r| r.to)
    };
    assert_eq!(from_the_fair(90.0), Some(WaypointId(13)));
    assert_eq!(from_the_fair(20.0), Some(WaypointId(15)));
}
