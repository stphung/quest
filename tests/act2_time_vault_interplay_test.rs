//! Act 2 ↔ Time Vault interplay (release-polish spec, "Act 2 State
//! Participates In Time Vault Timelines"): the vault repo is the whole
//! quest dir, so every hero's crossing and colony are snapshotted with every
//! commit and rewound by every restore — the hero and the era rewind
//! together. This pins that semantic in both directions.

use quest::history::git::HistoryRepo;
use quest::history::types::{CommitMetadata, SaveEvent};
use quest::vessel::colony::ColonyState;
use quest::vessel::persistence::{
    load_colony_in, load_voyage_in, save_colony_in, save_voyage_in, save_voyage_to_path,
};
use quest::vessel::route::WaypointId;
use quest::vessel::voyage::VoyageState;

fn meta(name: &str) -> CommitMetadata {
    CommitMetadata {
        level: 80,
        prestige: 250_000,
        zone_id: 50,
        subzone_id: 5,
        play_time_seconds: 3_600,
        character_name: name.to_string(),
    }
}

#[test]
fn the_vault_rewinds_the_hero_and_the_era_together() {
    let dir = tempfile::tempdir().unwrap();
    let quest_dir = dir.path();
    let t0 = "2026-07-03T12:00:00Z".parse().unwrap();

    // Commit A: pre-launch — a character save exists, no vessel files.
    // (init commits the empty dir; writing the save afterwards gives the
    // ManualSave commit something to record.)
    let repo = HistoryRepo::init(quest_dir).expect("init");
    std::fs::write(quest_dir.join("hero.json"), r#"{"pre":"launch"}"#).unwrap();
    repo.commit(&SaveEvent::ManualSave, &meta("Hero")).unwrap();

    // Commit B: post-launch — a crossing underway, a colony founded.
    let voyage = VoyageState::begin("hero".to_string(), 7, t0);
    save_voyage_in(quest_dir, &voyage).unwrap();
    let colony = ColonyState::found("hero".to_string());
    save_colony_in(quest_dir, &colony).unwrap();
    repo.commit(&SaveEvent::VesselLaunched, &meta("Hero"))
        .unwrap();

    let commits = repo.list_commits("main").expect("list");
    // Newest first: [B (VesselLaunched), A (ManualSave), init].
    let commit_b = commits[0].id.clone();
    let commit_a = commits[1].id.clone();

    // Restore to A: the era rewinds with the hero — the vessel files are gone.
    repo.restore_to(&commit_a).expect("restore to pre-launch");
    assert!(
        !quest_dir.join("voyage-hero.json").exists(),
        "a pre-launch restore removes the in-progress crossing"
    );
    assert!(
        !quest_dir.join("colony-hero.json").exists(),
        "a pre-launch restore removes the colony"
    );
    // A launch from here would begin a FRESH crossing: nothing to load.
    assert!(load_voyage_in(quest_dir, "hero").is_none());

    // Restore forward to B (the commit id survives): the crossing returns
    // intact and loads through the real paths.
    repo.restore_to(&commit_b).expect("restore forward");
    let restored =
        load_voyage_in(quest_dir, "hero").expect("the crossing came back with the timeline");
    assert_eq!(restored.character_id, "hero");
    assert_eq!(restored.crossing_number, voyage.crossing_number);
    assert!(
        load_colony_in(quest_dir, "hero").is_some(),
        "the colony came back with the timeline"
    );
}

/// #888: a snapshot from an older version has one crossing for all heroes, in
/// `voyage.json`. Going back and forth never mixes the two layouts.
#[test]
fn snapshots_from_before_the_files_were_split_still_restore() {
    let dir = tempfile::tempdir().unwrap();
    let quest_dir = dir.path();
    let t0 = "2026-07-03T12:00:00Z".parse().unwrap();
    let voyage = |id: &str, seed| VoyageState::begin(id.to_string(), seed, t0);
    let seeds = || ["a", "b"].map(|id| load_voyage_in(quest_dir, id).map(|v| v.voyage_seed));

    let repo = HistoryRepo::init(quest_dir).expect("init");
    save_voyage_to_path(&voyage("a", 1), &quest_dir.join("voyage.json")).unwrap();
    repo.commit(&SaveEvent::ManualSave, &meta("Hero")).unwrap();
    let old = repo.head_id().unwrap();

    save_voyage_in(quest_dir, &voyage("a", 2)).unwrap();
    save_voyage_in(quest_dir, &voyage("b", 3)).unwrap();
    repo.commit(&SaveEvent::ManualSave, &meta("Hero")).unwrap();
    let new = repo.head_id().unwrap();
    assert_eq!(seeds(), [Some(2), Some(3)]);

    repo.restore_to(&old).unwrap();
    assert_eq!(seeds(), [Some(1), None]);
    repo.restore_to(&new).unwrap();
    assert_eq!(seeds(), [Some(2), Some(3)]);
    repo.fork_timeline("past", &old).unwrap();
    assert_eq!(seeds(), [Some(1), None]);
    repo.switch_timeline("main").unwrap();
    assert_eq!(seeds(), [Some(2), Some(3)]);
}

/// #902: the message about a damaged file says that the vault may have an earlier
/// save. The damaged file is in no hero list, and in the snapshots.
#[test]
fn a_damaged_voyage_can_be_restored_from_an_earlier_snapshot() {
    use quest::vessel::recovery::open_crossing;
    let dir = tempfile::tempdir().unwrap();
    let quest_dir = dir.path();
    let t0 = "2026-07-03T12:00:00Z".parse().unwrap();
    let mut hero = quest::GameState::new("Hero".to_string(), 0);
    hero.character_id = "hero".to_string();
    let manager = quest::character::CharacterManager::with_dir(quest_dir.to_path_buf()).unwrap();
    manager.save_character(&hero).unwrap();

    let repo = HistoryRepo::init(quest_dir).expect("init");
    save_voyage_in(quest_dir, &VoyageState::begin("hero".to_string(), 7, t0)).unwrap();
    repo.commit(&SaveEvent::ManualSave, &meta("Hero")).unwrap();
    let sound = repo.head_id().unwrap();

    std::fs::write(quest_dir.join("voyage-hero.json"), "{{").unwrap();
    let open = open_crossing(quest_dir, &hero, 8, t0, true);
    assert_eq!(open.voyage.voyage_seed, 8);
    let heroes = manager.list_characters().unwrap();
    assert_eq!(heroes.len(), 1, "the damaged file is not listed as a hero");
    repo.commit(&SaveEvent::ManualSave, &meta("Hero")).unwrap();
    let after = repo.head_id().unwrap();

    repo.restore_to(&sound).unwrap();
    assert_eq!(load_voyage_in(quest_dir, "hero").unwrap().voyage_seed, 7);
    let open = open_crossing(quest_dir, &hero, 9, t0, true);
    assert!(open.voyage.voyage_seed == 7 && open.voyage.pages.is_empty());

    let aside = quest_dir.join("voyage-hero.json.damaged");
    repo.restore_to(&after).unwrap();
    assert_eq!(std::fs::read_to_string(&aside).unwrap(), "{{");
    manager.delete_character("hero.json").unwrap();
    assert!(!aside.exists(), "it goes with its hero");
}

/// Fixtures for the `drive-game` skill: a second hero leaves the first one's
/// files alone, and making a hero again replaces its old ones.
#[test]
fn mkstate_gives_each_hero_its_own_files() {
    let dir = tempfile::tempdir().unwrap();
    let mkstate = |args: &[&str]| {
        let run = std::process::Command::new(env!("CARGO_BIN_EXE_mkstate"))
            .arg("custom")
            .args(args)
            .env("QUEST_DIR", dir.path())
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
    };
    mkstate(&["--name", "Astrid", "--voyage", "3"]);
    mkstate(&["--name", "Bjorn", "--voyage-arrived", "--colony"]);
    mkstate(&["--name", "Astrid", "--voyage", "7"]);

    let manager = quest::character::CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
    let id = |file: &str| manager.load_character(file).unwrap().character_id;
    let astrid = load_voyage_in(dir.path(), &id("astrid.json")).unwrap();
    assert_eq!(astrid.visited.last(), Some(&WaypointId(7)));
    assert!(load_colony_in(dir.path(), &astrid.character_id).is_none());
    let bjorn = id("bjorn.json");
    assert!(load_voyage_in(dir.path(), &bjorn).unwrap().arrived());
    assert!(load_colony_in(dir.path(), &bjorn).is_some());
    // Two heroes, two crossings, one colony.
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 5);
}
