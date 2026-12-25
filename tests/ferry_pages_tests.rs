//! What the player has to read after a ferry run sailed itself (#902).

use quest::core::clock::{SignedDuration, UtcTime};
use quest::vessel::colony::ColonyState;
use quest::vessel::junction::current_junction_cards;
use quest::vessel::persistence::{load_voyage_from_path, save_voyage_to_path};
use quest::vessel::route::{self, RoadId, WaypointId};
use quest::vessel::scenes::{
    finale_carved_beat, ports_passed_beat, scene_def, FERRY_LANDFALL, FINALE_LAMP,
    PORTS_PASSED_TITLE,
};
use quest::vessel::souls::{soul, SoulId, Station};
use quest::vessel::voyage::{
    real_duration_for_game_minutes, PortsPassed, ScenePlayback, SceneState, VoyagePhase,
    VoyageState, PORT_CALL_GAME_MINUTES,
};

fn t0() -> UtcTime {
    "2026-07-03T12:00:00Z".parse().unwrap()
}

/// The hero's own crossing: every port read, the first open road taken.
fn maiden() -> VoyageState {
    let mut v = VoyageState::begin("pages".to_string(), 7, t0());
    v.intro_pending = false;
    let mut now = t0();
    while !v.arrived() {
        if v.current_waypoint().is_some() {
            v.play_arrival_scene();
            if v.pending_ask.is_some() && !v.accept_ask() {
                v.decline_ask();
            }
            if v.pending_refit.is_some() {
                v.choose_refit(true);
            }
            let cards = current_junction_cards(&v);
            let road = cards.iter().find(|c| c.selectable).unwrap().road.id;
            v.depart(road).unwrap();
        }
        now += SignedDuration::from_hours(6);
        v.tick(now);
    }
    v
}

fn ferry() -> VoyageState {
    let colony = ColonyState::found("pages".to_string());
    VoyageState::begin_ferry(&maiden(), 5, t0(), &colony, 1.0)
}

fn long_after() -> UtcTime {
    t0() + SignedDuration::from_hours(60 * 24)
}

/// Lie at the port at the end of this road, about to sail on by herself.
fn come_in_by(v: &mut VoyageState, road: u16) {
    let road = route::road(RoadId(road));
    v.phase = VoyagePhase::HoldingStation {
        waypoint: road.to,
        arrived_at_min: v.processed_minutes,
        scene_state: SceneState::Waiting,
        arrived_by: Some(road.id),
    };
}

fn port_call(v: &mut VoyageState) {
    let minutes = v.processed_minutes + PORT_CALL_GAME_MINUTES + 1;
    v.tick(t0() + real_duration_for_game_minutes(minutes as i64 + 1));
    assert!(matches!(v.phase, VoyagePhase::Traveling { .. }));
}

/// Close the game and open it again.
fn reload(v: &VoyageState) -> VoyageState {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("voyage.json");
    save_voyage_to_path(v, &path).unwrap();
    load_voyage_from_path(&path, "pages").unwrap()
}

/// Rows the text fills when it is wrapped at this width.
fn rows(text: &str, width: usize) -> usize {
    let mut rows = 1;
    let mut used = 0;
    for word in text.split(' ').map(|w| w.chars().count()) {
        if used > 0 && used + 1 + word > width {
            rows += 1;
            used = 0;
        }
        used += word + usize::from(used > 0);
    }
    rows
}

/// A page has 38 columns and 14 rows on a 40x16 terminal. The keys take one
/// row, and two are empty.
fn fits_the_smallest_screen(text: &str) -> bool {
    rows(text, 38) <= 11
}

#[test]
fn a_whole_run_away_is_two_pages() {
    let mut v = ferry();
    v.tick(long_after());
    assert!(v.unread_scenes.is_empty(), "every port is known");
    let finale = v.take_finale_playback().unwrap();
    assert_eq!(finale.paragraphs.len(), 2);
    assert_eq!(
        finale.paragraphs[0],
        "She has made these ports before, and wakes nobody for them. She called \
         at 24 of them, from the Lightship Vigil to the Bloom Fields, and the log \
         has every one. The hold took on 428 provisions. 6 keepsakes came aboard."
    );
    assert_eq!(finale.paragraphs[1], FERRY_LANDFALL);
    assert_eq!(v.take_next_unread_scene(), None, "told once");
    // The log does have every port: the pier, 24 ports, and the Tree.
    for port in &v.visited {
        let name = route::waypoint(*port).name;
        assert!(v.log.iter().any(|line| line.text == name), "{name}");
    }
}

#[test]
fn the_summary_changes_nothing_but_the_pages() {
    // A run on which every port is new tells each one in full.
    let mut new = ferry();
    new.charted.clear();
    for (post, soul) in Station::ALL.into_iter().zip(0..) {
        new.set_station(SoulId(soul), Some(post));
    }
    let mut known = new.clone();
    known.charted = maiden().visited;
    let mut in_steps = known.clone();
    new.tick(long_after());
    known.tick(long_after());
    for hour in 1..=60 * 24 {
        in_steps.tick(t0() + SignedDuration::from_hours(hour));
    }

    assert_eq!(
        serde_json::to_value(&known).unwrap(),
        serde_json::to_value(&in_steps).unwrap(),
        "one step or many"
    );
    assert_eq!(new.unread_scenes.len(), 25);
    let strip = |v: &VoyageState| {
        let mut json = serde_json::to_value(v).unwrap();
        for field in ["charted", "unread_scenes", "passed"] {
            json.as_object_mut().unwrap().remove(field).unwrap();
        }
        json
    };
    assert_eq!(
        strip(&known),
        strip(&new),
        "the same run in every other way"
    );
}

#[test]
fn a_port_the_hero_never_saw_is_told_in_full() {
    let mut v = ferry();
    let unseen = WaypointId(13);
    v.charted.retain(|port| *port != unseen);
    v.tick(long_after());
    let titles: Vec<&str> = v.unread_scenes.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, [route::waypoint(unseen).name]);
    assert_eq!(v.passed.unwrap().ports.len(), 23);
}

#[test]
fn a_threat_is_told_apart_from_what_the_port_gives() {
    // (road, hold before, at Easy, gained, toll, scars)
    let cases = [
        (29, 50.0, false, 14.0, 10.0, 0), // the Silence, nobody at rest
        (29, 98.0, false, 12.0, 10.0, 0), // the hold has room for 12 only
        (29, 4.0, false, 14.0, 4.0, 0),   // it takes no more than there is
        (9, 50.0, false, 0.0, 15.0, 1),   // the Warden, hurried
        (9, 50.0, true, 0.0, 15.0, 0),    // the Warden, respected
    ];
    for (road, hold, easy, gained, toll, scars) in cases {
        let mut v = ferry();
        v.refits.clear();
        v.charted = route::WAYPOINTS.iter().map(|w| w.id).collect();
        v.souls.retain(|s| s.soul.0 < 3); // without Sefa, whom the Warden knows
        for (post, soul) in Station::ALL.into_iter().zip(0..) {
            v.set_station(SoulId(soul), Some(post));
        }
        if easy {
            v.set_trim(quest::vessel::voyage::Trim::Quiet);
        }
        v.provisions = hold;
        come_in_by(&mut v, road);
        port_call(&mut v);
        let passed = v.passed.as_ref().unwrap();
        let got = (passed.provisions, passed.toll, passed.scars);
        assert_eq!(got, (gained, toll, scars), "road {road}, hold {hold}");
        assert!(v.unread_scenes.is_empty());
        let page = ports_passed_beat(passed);
        assert!(page.contains(&format!("toll: {toll} provisions")), "{page}");
        assert_eq!(page.contains("a scar on the hull"), scars == 1, "{page}");
    }
}

#[test]
fn a_loss_is_never_summed_up() {
    let mut v = ferry();
    v.refits.clear();
    v.charted = route::WAYPOINTS.iter().map(|w| w.id).collect();
    v.set_station(SoulId(0), Some(Station::Helm));
    come_in_by(&mut v, 42);
    v.tick(long_after());
    assert_eq!(v.current_waypoint(), Some(WaypointId(36)), "she waits");
    let scene = v.play_arrival_scene().unwrap();
    assert!(scene.payout_note.contains("Torvald is lost"));
    assert!(v.passed.as_ref().unwrap().ports.is_empty());

    v.tick(long_after() + SignedDuration::from_hours(10 * 24));
    let finale = v.take_finale_playback().unwrap();
    let carved = finale_carved_beat(&[soul(SoulId(0)).name]);
    assert_eq!(finale.paragraphs, [FERRY_LANDFALL.to_string(), carved]);
}

#[test]
fn an_earlier_loss_is_not_read_out_again() {
    let mut before = maiden();
    before.mark_lost(SoulId(0));
    let colony = ColonyState::found("pages".to_string());
    let mut v = VoyageState::begin_ferry(&before, 5, t0(), &colony, 1.0);
    v.tick(long_after());
    assert_eq!(v.take_finale_playback().unwrap().paragraphs.len(), 2);
}

#[test]
fn going_ashore_still_plays_the_whole_scene() {
    let mut v = ferry();
    come_in_by(&mut v, 3);
    let scene = v.play_arrival_scene().unwrap();
    assert_eq!(scene.title, "The Kelp Meadows");
    assert!(scene
        .paragraphs
        .contains(&scene_def(WaypointId(5)).beats[0].to_string()));
    port_call(&mut v);
    assert!(v.passed.unwrap().ports.is_empty(), "the player was there");
}

#[test]
fn one_page_for_each_absence() {
    let day = |days: i64| t0() + real_duration_for_game_minutes(days * 24 * 60);
    let mut v = ferry();
    // Watched live, she calls at port after port without opening a page.
    for minute in 0..5 * 24 * 60 {
        v.tick(t0() + real_duration_for_game_minutes(minute));
        assert_eq!(v.take_next_unread_scene(), None);
    }
    let passed = v.passed.clone().unwrap().ports.len();
    assert!(passed >= 2);

    // Closed and opened again: one page, for the ports before and after that.
    let mut v = reload(&v);
    v.tick(day(12));
    let ports = v.passed.clone().unwrap();
    assert!(ports.ports.len() > passed);
    let page = v.take_next_unread_scene().unwrap();
    assert_eq!(page.title, PORTS_PASSED_TITLE);
    assert_eq!(page.paragraphs, [ports_passed_beat(&ports)]);
    assert_eq!(v.take_next_unread_scene(), None);
    v.pages.scene = Some(quest::vessel::ScenePlay {
        playback: page.clone(),
        index: 0,
    });
    let mut v = reload(&v);
    assert_eq!(v.pages.scene.take().unwrap().playback, page, "still open");
    assert_eq!(v.take_next_unread_scene(), None);

    // The computer slept without closing the game.
    v.tick(day(20));
    assert!(v.take_next_unread_scene().is_some());

    // The rest of the way is told at the landfall.
    v.tick(long_after());
    let mut v = reload(&v);
    assert_eq!(v.take_finale_playback().unwrap().paragraphs.len(), 2);
}

#[test]
fn the_last_landfall_ends_at_the_closed_door() {
    let mut v = ferry();
    v.tick(long_after());
    let finale = v.take_finale_playback().unwrap();
    v.open_finale(finale, true);
    let open = v.pages.scene.unwrap().playback;
    assert_eq!(open.paragraphs.len(), 3);
    assert_eq!(open.paragraphs[2], FINALE_LAMP);
}

#[test]
fn an_older_save_gets_its_known_ports_on_one_page() {
    let scene = |title: &str, note: &str| ScenePlayback {
        title: title.to_string(),
        paragraphs: vec!["As it was told.".to_string(); 2],
        payout_note: note.to_string(),
    };
    let mut v = ferry();
    v.charted.retain(|port| *port != WaypointId(6));
    v.charted.push(WaypointId(9));
    v.unread_scenes = vec![
        scene("The Last Harbor", ""),
        scene(
            "The Lightship Vigil",
            "the hold gains 12 \u{00b7} kept: a spare wick from the last lightship",
        ),
        scene("The Shoal Markets", "the hold gains 25"),
        scene("The Tollgate", "the hold gains 12"), // new to this hero
        scene("The Ossuary Reef", "the Warden takes 15"),
    ];
    let mut json = serde_json::to_value(&v).unwrap();
    json.as_object_mut().unwrap().remove("passed");
    let mut v: VoyageState = serde_json::from_value(json).unwrap();
    v.tick(t0());
    let mut read = || v.take_next_unread_scene();
    assert_eq!(read().unwrap().title, "The Tollgate");
    assert_eq!(read().unwrap().payout_note, "the Warden takes 15");
    assert_eq!(
        read().unwrap().paragraphs,
        [
            "She has made these ports before, and wakes nobody for them. She called at \
          the Lightship Vigil and the Shoal Markets. The hold took on 37 provisions. \
          Kept: a spare wick from the last lightship."
        ]
    );
    assert_eq!(read(), None);
}

#[test]
fn the_pages_fit_the_smallest_screen() {
    let known: Vec<WaypointId> = route::WAYPOINTS[1..37].iter().map(|w| w.id).collect();
    let keepsakes: Vec<String> = known
        .iter()
        .filter_map(|port| scene_def(*port).payout.keepsake)
        .map(String::from)
        .collect();
    for ports in [1, 2, 3, 4, 36] {
        for start in 0..=known.len() - ports {
            for kept in keepsakes.windows(2).chain([keepsakes.as_slice()]) {
                let passed = PortsPassed {
                    ports: known[start..start + ports].to_vec(),
                    provisions: 480.0,
                    toll: 45.0,
                    scars: 2,
                    rumors: 2,
                    keepsakes: kept.to_vec(),
                };
                let page = ports_passed_beat(&passed);
                assert!(fits_the_smallest_screen(&page), "{page}");
            }
        }
    }
    // The landfall can be the last page, with a line under it and its space.
    assert!(rows(FERRY_LANDFALL, 38) <= 9);
}
