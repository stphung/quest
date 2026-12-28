//! Game state persistence (save files & commit).

use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::achievements;
use crate::character::manager::CharacterManager;
use crate::core::game_state::GameState;
use crate::core::tick::TickEvent;
use crate::deep;
use crate::enhancement;
use crate::haven;
use crate::history::{CommitMetadata, HistoryError, HistoryRepo, SaveEvent};
use crate::loom;
use crate::zones::BossDefeatResult;

/// Save the regular files as one recoverable group, without a git commit.
///
/// Writes character, achievements, haven, enhancement, deep, and loom state.
/// Call [`commit_save`] separately to create a git commit.
pub fn save_files(
    character_manager: &CharacterManager,
    state: &GameState,
    global_achievements: &achievements::Achievements,
    haven: &haven::Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep: &deep::DeepState,
    loom_state: &loom::LoomState,
) -> bool {
    let dir = character_manager.save_dir();
    // The account writers resolve the same directory independently.
    if !crate::core::paths::get_quest_dir().is_ok_and(|account| account == dir) {
        return false;
    }
    let hero = crate::character::manager::sanitize_name(&state.character_name);
    let discovered = [
        haven.discovered,
        enhancement.discovered,
        deep.persistent.discovered,
        loom_state.persistent.discovered,
    ];
    crate::core::save_file::save_group(dir, hero, discovered, || {
        character_manager.save_character(state)?;
        achievements::save_achievements(global_achievements)?;
        if haven.discovered {
            haven::save_haven(haven)?;
        }
        if enhancement.discovered {
            enhancement::save_enhancement(enhancement)?;
        }
        if deep.persistent.discovered {
            deep::save_deep(deep)?;
        }
        if loom_state.persistent.discovered {
            loom::save_loom(loom_state)?;
        }
        Ok(())
    })
    .is_ok()
}

/// Only completed writes advance the displayed clock. Suspension detection
/// uses a separate wall clock, even when a save is skipped.
pub fn record_save(
    saved: bool,
    state: &mut GameState,
    last_save_instant: &mut Option<Instant>,
    last_save_time: &mut Option<crate::core::clock::UtcTime>,
) -> bool {
    if saved {
        *last_save_instant = Some(Instant::now());
        *last_save_time = Some(crate::core::clock::UtcTime::now());
    } else {
        *last_save_instant = None;
        state.ticker.push(crate::core::game_state::TickerEntry {
            icon: "⚠",
            text: "Save failed. Check disk space and permissions.".into(),
            color: ratatui::style::Color::Red,
            bold: true,
            segments: None,
        });
    }
    saved
}

/// Name the snapshot that is about to be made after `event`.
///
/// A snapshot holds the whole save folder, so events that meet share one, and
/// only one of them can name it. The latest does: a launch must keep its name
/// whatever came just before it, and nothing follows a launch. An achievement
/// comes along with the event that earned it, so it never takes another's name.
pub fn name_next_commit(pending: &mut Option<SaveEvent>, event: SaveEvent) {
    if pending.is_none() || !matches!(event, SaveEvent::AchievementUnlocked(_)) {
        *pending = Some(event);
    }
}

/// The milestone in these events that is worth a snapshot, if there is one.
/// [`name_next_commit`] picks it if there are several. The game saves at once
/// for it.
pub fn extract_save_event(events: &[TickEvent]) -> Option<SaveEvent> {
    let mut milestone = None;
    for event in events.iter().filter_map(save_event) {
        name_next_commit(&mut milestone, event);
    }
    milestone
}

fn save_event(event: &TickEvent) -> Option<SaveEvent> {
    match event {
        TickEvent::SubzoneBossDefeated { result, .. } => match result {
            BossDefeatResult::ZoneComplete { old_zone, .. } => {
                Some(SaveEvent::ZoneBossDefeated(old_zone.to_string()))
            }
            BossDefeatResult::StormsEnd => {
                Some(SaveEvent::ZoneBossDefeated("Storm Citadel".to_string()))
            }
            _ => None,
        },
        // This is what completes a dungeon. `DungeonCompleted` is never sent.
        TickEvent::DungeonBossDefeated { .. } => Some(SaveEvent::DungeonCompleted),
        TickEvent::StormLeviathanCaught => Some(SaveEvent::StormLeviathanCaught),
        TickEvent::AchievementUnlocked { name } => {
            Some(SaveEvent::AchievementUnlocked(name.clone()))
        }
        _ => None,
    }
}

/// Create a git commit for the current save state.
///
/// Returns `true` if the commit was created successfully.
pub fn commit_save(state: &GameState, save_event: &SaveEvent, history_repo: &HistoryRepo) -> bool {
    commit_state(state, save_event, history_repo).is_ok()
}

/// Whether a commit that follows a save may start.
///
/// The save spinner shows for half a second first, or it would be set and
/// cleared between two frames. A failed write clears the spinner, so a queued
/// milestone must wait for another successful save before it can be uploaded.
/// The Voyage shows no spinner, so nothing waits there.
pub fn commit_is_due(last_save: Option<Instant>, on_voyage: bool) -> bool {
    on_voyage || last_save.is_some_and(|t| t.elapsed() >= Duration::from_millis(500))
}

fn commit_state(
    state: &GameState,
    save_event: &SaveEvent,
    history_repo: &HistoryRepo,
) -> Result<(), HistoryError> {
    let meta = CommitMetadata {
        level: state.character_level,
        prestige: state.prestige_rank,
        zone_id: state.zone_progression.current_zone_id,
        subzone_id: state.zone_progression.current_subzone_id,
        play_time_seconds: state.play_time_seconds,
        character_name: state.character_name.clone(),
    };
    history_repo.commit(save_event, &meta)
}

/// Save the running game and make sure a snapshot holds it.
///
/// Succeeds when the last snapshot already matches. On an error the current
/// progress is not in the history, so don't replace the save files.
#[allow(clippy::too_many_arguments)]
pub fn snapshot_current(
    character_manager: &CharacterManager,
    state: &GameState,
    global_achievements: &achievements::Achievements,
    haven: &haven::Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep: &deep::DeepState,
    loom_state: &loom::LoomState,
    history_repo: &HistoryRepo,
) -> Result<(), HistoryError> {
    if !save_files(
        character_manager,
        state,
        global_achievements,
        haven,
        enhancement,
        deep,
        loom_state,
    ) {
        return Err(HistoryError::SaveFailed);
    }
    match commit_state(state, &SaveEvent::AutoSave, history_repo) {
        Err(HistoryError::NothingToCommit) => Ok(()),
        result => result,
    }
}

/// Make sure a snapshot holds the save files as they are on disk, for the start
/// screen, where no hero is in play.
///
/// The snapshot's label in the Time Vault names the hero saved last.
pub fn snapshot_files(
    character_manager: &CharacterManager,
    history_repo: &HistoryRepo,
) -> Result<(), HistoryError> {
    let heroes = character_manager
        .list_characters()
        .map_err(|_| HistoryError::SaveFailed)?;
    let last_saved = heroes
        .iter()
        .filter(|hero| !hero.is_corrupted)
        .max_by_key(|hero| hero.last_save_time)
        .and_then(|hero| character_manager.load_character(&hero.filename).ok());
    let result = match last_saved {
        Some(hero) => commit_state(&hero, &SaveEvent::AutoSave, history_repo),
        None => history_repo.commit_raw("Auto-save"),
    };
    match result {
        Err(HistoryError::NothingToCommit) => Ok(()),
        result => result,
    }
}

/// Save all game state files and optionally create a git commit.
///
/// Returns whether all requested work succeeded. Without both an event and
/// a repository only the file writes are requested, as when leaving a hero.
#[allow(clippy::too_many_arguments)]
pub fn save_all(
    character_manager: &CharacterManager,
    state: &GameState,
    global_achievements: &achievements::Achievements,
    haven: &haven::Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep: &deep::DeepState,
    loom_state: &loom::LoomState,
    save_event: Option<&SaveEvent>,
    history_repo: Option<&HistoryRepo>,
) -> bool {
    if !save_files(
        character_manager,
        state,
        global_achievements,
        haven,
        enhancement,
        deep,
        loom_state,
    ) {
        return false;
    }

    if let (Some(event), Some(repo)) = (save_event, history_repo) {
        commit_save(state, event, repo)
    } else {
        true
    }
}

/// Spawn a background thread to save all game state files to disk.
///
/// Clones all state up front so the main game loop is not blocked by file I/O.
/// Returns a [`JoinHandle`] that the caller should track to avoid spawning
/// concurrent saves (check with `is_finished()` before spawning another).
pub fn spawn_background_save(
    character_manager: &CharacterManager,
    state: &GameState,
    global_achievements: &achievements::Achievements,
    haven: &haven::Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep: &deep::DeepState,
    loom_state: &loom::LoomState,
) -> JoinHandle<bool> {
    let cm = character_manager.clone();
    let st = state.clone();
    let ach = global_achievements.clone();
    let hv = haven.clone();
    let enh = enhancement.clone();
    let dp = deep.clone();
    let lm = loom_state.clone();

    std::thread::spawn(move || save_files(&cm, &st, &ach, &hv, &enh, &dp, &lm))
}

/// Wait for a save started by [`spawn_background_save`].
///
/// Call this before replacing the save files. A save still being written would
/// land on top of the new ones.
pub fn finish_background_save(handle: &mut Option<JoinHandle<bool>>) -> bool {
    handle
        .take()
        .is_some_and(|save| save.join().unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::AchievementId;
    use crate::core::paths::test_support::QuestDirGuard;
    use crate::fixtures;
    use crate::haven::HavenRoomId;

    /// Distinctive, non-default state for everything `save_files` writes, over
    /// a temp quest dir that is held for the lifetime of the value.
    struct Account {
        manager: CharacterManager,
        state: GameState,
        achievements: achievements::Achievements,
        haven: haven::Haven,
        enhancement: enhancement::EnhancementProgress,
        deep: deep::DeepState,
        loom: loom::LoomState,
        dir: QuestDirGuard,
    }

    impl Account {
        fn new(discovered: bool) -> Self {
            let dir = QuestDirGuard::new();
            let manager = CharacterManager::with_dir(dir.path().into()).unwrap();
            let mut state = fixtures::fresh("Hero", 0);
            state.character_level = 42;
            state.prestige_rank = 7;
            state.play_time_seconds = 2 * 3600 + 15 * 60;
            let mut achievements = achievements::Achievements::default();
            achievements.unlock(AchievementId::SlayerI, Some("Hero".into()));
            let mut haven = haven::Haven::new();
            haven.build_room(HavenRoomId::Hearthstone);
            haven.discovered = discovered;
            let mut enhancement = enhancement::EnhancementProgress::new();
            enhancement.set_level(3, 6);
            enhancement.discovered = discovered;
            let mut deep = deep::DeepState::new();
            deep.persistent.deepest_layer_reached = 12;
            deep.persistent.discovered = discovered;
            let mut loom = fixtures::loom_state_with_shuttle();
            loom.persistent.discovered = discovered;
            loom.persistent.advanced_to_ms = 1_700_000_000_123;
            Self {
                manager,
                state,
                achievements,
                haven,
                enhancement,
                deep,
                loom,
                dir,
            }
        }

        fn save_files(&self) {
            save_files(
                &self.manager,
                &self.state,
                &self.achievements,
                &self.haven,
                &self.enhancement,
                &self.deep,
                &self.loom,
            );
        }

        fn save_all(&self, event: Option<&SaveEvent>, repo: Option<&HistoryRepo>) -> bool {
            save_all(
                &self.manager,
                &self.state,
                &self.achievements,
                &self.haven,
                &self.enhancement,
                &self.deep,
                &self.loom,
                event,
                repo,
            )
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<_> = std::fs::read_dir(self.dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| n.ends_with(".json"))
                .collect();
            names.sort();
            names
        }

        fn assert_everything_loads_back(&self) {
            let state = self.manager.load_character("hero.json").unwrap();
            assert_eq!(state.character_id, self.state.character_id);
            assert_eq!((state.character_level, state.prestige_rank), (42, 7));
            let achievements = achievements::load_achievements();
            assert!(achievements.is_unlocked(AchievementId::SlayerI));
            let haven = haven::load_haven();
            assert_eq!(haven.room_tier(HavenRoomId::Hearthstone), 1);
            assert_eq!(enhancement::load_enhancement().level(3), 6);
            assert_eq!(deep::load_deep().persistent.deepest_layer_reached, 12);
            assert_eq!(
                serde_json::to_value(&loom::load_loom().persistent).unwrap(),
                serde_json::to_value(&self.loom.persistent).unwrap()
            );
        }
    }

    const ALL_FILES: [&str; 6] = [
        "achievements.json",
        "deep.json",
        "enhancement.json",
        "haven.json",
        "hero.json",
        "loom.json",
    ];

    #[test]
    fn a_commit_waits_for_the_save_spinner_only_where_there_is_one() {
        let just_saved = Some(Instant::now());
        assert!(!commit_is_due(just_saved, false));
        assert!(commit_is_due(just_saved, true), "the launch, at once");
        assert!(
            !commit_is_due(None, false),
            "a failed write cleared the spinner"
        );
        assert!(commit_is_due(
            Some(Instant::now() - Duration::from_secs(1)),
            false
        ));
    }

    /// Launching unlocks "The Burn". The next tick can report that before the
    /// launch is in the history, and it took the snapshot's name (#902).
    #[test]
    fn an_achievement_never_takes_the_name_of_another_event() {
        let achievement = |name: &str| SaveEvent::AchievementUnlocked(name.into());
        let named_after = |events: &[SaveEvent]| {
            let mut pending = None;
            for event in events {
                name_next_commit(&mut pending, event.clone());
            }
            pending.unwrap()
        };
        for event in [
            SaveEvent::VesselLaunched,
            SaveEvent::PrestigeRank(7),
            SaveEvent::SoulforgeEnhanced("Weapon".into(), 5),
            SaveEvent::ChronoSurge {
                levels_gained: 1,
                kills: 2,
                ticks: 3,
            },
            // How gaining an Ascension level is reported.
            achievement("Ascension II"),
        ] {
            let burn = achievement("The Burn");
            assert_eq!(named_after(&[event.clone(), burn.clone()]), event);
            if !matches!(event, SaveEvent::AchievementUnlocked(_)) {
                assert_eq!(named_after(&[burn, event.clone()]), event);
            }
        }
        assert_eq!(
            named_after(&[SaveEvent::DungeonCompleted, SaveEvent::VesselLaunched]),
            SaveEvent::VesselLaunched,
            "the latest of two named events"
        );

        let unlocked = TickEvent::AchievementUnlocked {
            name: "Dungeon Diver".into(),
        };
        let caught = TickEvent::StormLeviathanCaught;
        for events in [[unlocked.clone(), caught.clone()], [caught, unlocked]] {
            assert_eq!(
                extract_save_event(&events),
                Some(SaveEvent::StormLeviathanCaught)
            );
        }
    }

    fn fail_replacement(account: &Account, file: &str) {
        *crate::core::save_file::FAIL_RENAME.lock().unwrap() = Some(account.dir.path().join(file));
    }

    fn contents(account: &Account) -> [Vec<u8>; 6] {
        ALL_FILES.map(|name| std::fs::read(account.dir.path().join(name)).unwrap())
    }

    #[test]
    fn restart_after_each_failed_replacement_recovers_the_last_complete_autosave() {
        for file in ALL_FILES {
            let mut a = Account::new(true);
            let repo = HistoryRepo::init(a.dir.path()).unwrap();
            assert!(a.save_all(Some(&SaveEvent::AutoSave), Some(&repo)));
            let snapshot = repo.head_id().unwrap();
            let original = contents(&a);
            a.state.prestige_rank = 10;
            a.haven.rooms.clear();
            assert!(a.save_all(None, None));
            let before = contents(&a);

            assert_eq!(
                haven::try_build_room(
                    HavenRoomId::Hearthstone,
                    &mut a.haven,
                    &mut a.state.prestige_rank
                ),
                Some((1, 1))
            );
            a.achievements.total_kills += 1;
            a.enhancement.set_level(3, 7);
            a.deep.persistent.deepest_layer_reached += 1;
            a.loom.persistent.nodes[0].level += 1;
            fail_replacement(&a, file);
            assert!(!a.save_all(Some(&SaveEvent::AutoSave), Some(&repo)));
            assert_eq!(repo.head_id().unwrap(), snapshot);
            let reopened = CharacterManager::new().unwrap();
            assert_eq!(
                reopened.load_character("hero.json").unwrap().prestige_rank,
                10,
                "{file}"
            );
            assert_eq!(
                haven::load_haven().room_tier(HavenRoomId::Hearthstone),
                0,
                "{file}"
            );
            assert!(contents(&a) == before, "{file}");
            snapshot_files(&reopened, &repo).unwrap();
            let recovered = repo.head_id().unwrap();
            assert_ne!(recovered, snapshot);
            repo.restore_to(&snapshot).unwrap();
            assert!(contents(&a) == original);
            repo.restore_to(&recovered).unwrap();
            assert!(contents(&a) == before);
        }
    }

    #[test]
    fn interrupted_background_save_pays_a_power_core_cycle_once() {
        use crate::power_cores::apply_offline_power_cores;
        for file in ["hero.json", "deep.json"] {
            let mut a = Account::new(true);
            let core = AchievementId::PowerCoreI;
            a.achievements.unlock(core, None);
            a.deep
                .persistent
                .power_core_last_granted
                .insert(core, crate::core::clock::now_secs() - 12 * 3600 - 2);
            assert!(a.save_all(None, None));
            assert_eq!(
                apply_offline_power_cores(&mut a.state, &mut a.deep, &a.achievements),
                1
            );
            fail_replacement(&a, file);
            let save = spawn_background_save(
                &a.manager,
                &a.state,
                &a.achievements,
                &a.haven,
                &a.enhancement,
                &a.deep,
                &a.loom,
            );
            assert!(!save.join().unwrap());
            let mut hero = CharacterManager::new()
                .unwrap()
                .load_character("hero.json")
                .unwrap();
            let mut deep = deep::load_deep();
            let achievements = achievements::load_achievements();
            assert_eq!(
                apply_offline_power_cores(&mut hero, &mut deep, &achievements),
                1
            );
            assert_eq!(hero.prestige_rank, 8);
            assert_eq!(
                apply_offline_power_cores(&mut hero, &mut deep, &achievements),
                0
            );
        }
    }

    #[test]
    fn retry_uses_live_progress_after_each_failed_replacement() {
        for file in ALL_FILES {
            let mut a = Account::new(true);
            let repo = HistoryRepo::init(a.dir.path()).unwrap();
            assert!(a.save_all(None, None));
            a.state.prestige_rank = 6;
            a.achievements.total_kills += 1;
            a.haven.build_room(HavenRoomId::Hearthstone);
            a.enhancement.set_level(3, 7);
            a.deep.persistent.deepest_layer_reached += 1;
            a.loom.persistent.nodes[0].level += 1;
            fail_replacement(&a, file);
            assert!(!a.save_all(None, None));
            assert!(snapshot_files(&a.manager, &repo).is_err());
            assert!(repo.commit_raw("partial").is_err());
            a.state.character_level += 1;
            assert!(a.save_all(Some(&SaveEvent::AutoSave), Some(&repo)));
            let saved = contents(&a);
            let reopened = CharacterManager::new().unwrap();
            let hero = reopened.load_character("hero.json").unwrap();
            assert_eq!((hero.character_level, hero.prestige_rank), (43, 6));
            assert_eq!(haven::load_haven().room_tier(HavenRoomId::Hearthstone), 2);
            assert!(contents(&a) == saved);
            snapshot_files(&reopened, &repo).unwrap();
            assert_eq!(repo.list_commits("main").unwrap().len(), 2);
        }
    }

    #[test]
    fn first_save_failure_removes_only_files_created_by_the_attempt() {
        let a = Account::new(true);
        let other = fixtures::fresh("Other", 0);
        a.manager.save_character(&other).unwrap();
        fail_replacement(&a, "loom.json");
        assert!(!a.save_all(None, None));
        assert!(a.dir.path().join("deep.json").exists());
        assert!(HistoryRepo::init(a.dir.path()).is_err());
        let manager = CharacterManager::new().unwrap();
        assert_eq!(a.files(), ["other.json"]);
        assert_eq!(
            manager.load_character("other.json").unwrap().character_id,
            other.character_id
        );
        assert!(a.save_all(None, None));
        a.assert_everything_loads_back();
    }

    #[test]
    fn a_failed_rollback_can_restart_without_exposing_partial_progress() {
        let mut a = Account::new(true);
        let repo = HistoryRepo::init(a.dir.path()).unwrap();
        assert!(a.save_all(Some(&SaveEvent::AutoSave), Some(&repo)));
        let snapshot = repo.head_id().unwrap();
        let old = contents(&a);
        a.state.prestige_rank += 1;
        a.achievements.total_kills += 1;
        a.haven.build_room(HavenRoomId::Hearthstone);
        fail_replacement(&a, "haven.json");
        assert!(!a.save_all(None, None));

        // The hero is restored, then the second replacement fails twice.
        for _ in 0..2 {
            fail_replacement(&a, "achievements.json");
            let error = CharacterManager::new().err().unwrap();
            assert!(error.to_string().contains("recover"));
            assert!(a.manager.load_character("hero.json").is_err());
            assert!(a.manager.list_characters().is_err());
            assert!(repo.restore_to(&snapshot).is_err());
            assert!(repo.fork_timeline("mixed", &snapshot).is_err());
            assert!(repo.commit_raw("mixed").is_err());
            assert_eq!(repo.head_id().unwrap(), snapshot);
        }
        CharacterManager::new().unwrap();
        assert!(contents(&a) == old);
        snapshot_files(&a.manager, &repo).unwrap();
        assert_eq!(repo.head_id().unwrap(), snapshot);
    }

    #[test]
    fn save_files_round_trips_every_discovered_system() {
        let account = Account::new(true);
        account.save_files();
        assert_eq!(account.files(), ALL_FILES);
        account.assert_everything_loads_back();
    }

    /// A file opened before a save still holds the whole old version after it.
    /// If the save had written over it, a crash halfway would have ruined it.
    #[cfg(unix)]
    #[test]
    fn a_save_never_writes_over_the_last_good_version() {
        use std::io::Read;
        let mut account = Account::new(true);
        account.save_files();
        let path = |file: &str| account.dir.path().join(file);
        let before = ALL_FILES.map(|file| {
            let content = std::fs::read_to_string(path(file)).unwrap();
            (file, content, std::fs::File::open(path(file)).unwrap())
        });

        account.state.character_level = 43;
        account
            .achievements
            .unlock(AchievementId::SlayerII, Some("Hero".into()));
        account.haven.build_room(HavenRoomId::Hearthstone);
        account.enhancement.set_level(3, 7);
        account.deep.persistent.deepest_layer_reached = 13;
        account.loom.persistent.nodes[0].level += 1;
        account.save_files();

        for (file, content, mut old) in before {
            let mut still_there = String::new();
            old.read_to_string(&mut still_there).unwrap();
            assert_eq!(still_there, content, "{file} was written in place");
            let now = std::fs::read_to_string(path(file)).unwrap();
            assert_ne!(now, content, "{file} was not saved");
        }
    }

    #[test]
    fn save_files_skips_undiscovered_systems() {
        let account = Account::new(false);
        account.save_files();
        assert_eq!(account.files(), ["achievements.json", "hero.json"]);
    }

    /// Each system is gated on its own flag, not on a neighbour's.
    #[test]
    fn each_system_is_gated_on_its_own_discovery_flag() {
        type Discover = fn(&mut Account);
        let cases: [(&str, Discover); 4] = [
            ("haven.json", |a| a.haven.discovered = true),
            ("enhancement.json", |a| a.enhancement.discovered = true),
            ("deep.json", |a| a.deep.persistent.discovered = true),
            ("loom.json", |a| a.loom.persistent.discovered = true),
        ];
        for (file, discover) in cases {
            let mut account = Account::new(false);
            discover(&mut account);
            account.save_files();
            let mut expected = vec!["achievements.json", "hero.json", file];
            expected.sort();
            assert_eq!(account.files(), expected);
        }
    }

    #[test]
    fn a_failed_background_save_keeps_the_last_successful_save_time() {
        let mut account = Account::new(true);
        let mut instant = None;
        let mut time = None;
        record_save(true, &mut account.state, &mut instant, &mut time);
        let last = time;
        std::fs::create_dir(account.dir.path().join("hero.json")).unwrap();
        let mut save = Some(spawn_background_save(
            &account.manager,
            &account.state,
            &account.achievements,
            &account.haven,
            &account.enhancement,
            &account.deep,
            &account.loom,
        ));
        assert!(!record_save(
            finish_background_save(&mut save),
            &mut account.state,
            &mut instant,
            &mut time
        ));
        assert!(instant.is_none());
        assert_eq!(last, time);
        // An unreadable previous hero stops the group before any replacements.
        assert!(!account.dir.path().join("achievements.json").exists());
        assert!(!finish_background_save(&mut save));
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        assert!(matches!(
            snapshot_current(
                &account.manager,
                &account.state,
                &account.achievements,
                &account.haven,
                &account.enhancement,
                &account.deep,
                &account.loom,
                &repo
            ),
            Err(HistoryError::SaveFailed)
        ));
    }

    #[test]
    fn background_save_writes_a_snapshot_taken_at_spawn() {
        let mut account = Account::new(true);
        let handle = spawn_background_save(
            &account.manager,
            &account.state,
            &account.achievements,
            &account.haven,
            &account.enhancement,
            &account.deep,
            &account.loom,
        );
        // The game keeps mutating live state while the thread writes.
        account.state.character_level = 99;
        assert!(handle.join().unwrap());
        assert_eq!(account.files(), ALL_FILES);
        account.assert_everything_loads_back();
    }

    #[test]
    fn save_all_commits_the_saved_files_with_the_event_and_snapshot() {
        let account = Account::new(true);
        let repo = HistoryRepo::init(account.dir.path()).unwrap();

        let event = SaveEvent::PrestigeRank(7);
        assert!(account.save_all(Some(&event), Some(&repo)));

        account.assert_everything_loads_back();
        let commits = repo.list_commits("main").unwrap();
        assert_eq!(commits.len(), 2, "initial commit plus this one");
        let git = git2::Repository::open(account.dir.path()).unwrap();
        let head = git.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(
            head.message().unwrap(),
            "Prestige to rank 7 | Lv42 P7 Z1-1 2h15m @Hero"
        );
        let tree = head.tree().unwrap();
        for file in ALL_FILES {
            assert!(tree.get_name(file).is_some(), "{file} was not committed");
        }
    }

    /// A killed game can leave one behind, and an autosave can be writing one.
    #[test]
    fn a_temporary_save_file_is_neither_a_hero_nor_a_change_to_commit() {
        let account = Account::new(true);
        account.save_files();
        let hero = account.dir.path().join("hero.json");
        let temp = account.dir.path().join(".quest-save-1-0.tmp");
        std::fs::copy(hero, &temp).unwrap();
        assert_eq!(account.manager.list_characters().unwrap().len(), 1);

        // Both a new history and an existing one.
        for _ in 0..2 {
            let repo = HistoryRepo::init(account.dir.path()).unwrap();
            repo.commit_raw("Auto-save").unwrap_err();
        }
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        std::fs::write(account.dir.path().join("haven.json"), "{}").unwrap();
        repo.commit_raw("Auto-save").unwrap();
        let git = git2::Repository::open(account.dir.path()).unwrap();
        let tree = git.head().unwrap().peel_to_tree().unwrap();
        assert!(tree.get_name(".quest-save-1-0.tmp").is_none());
        assert!(tree.get_name("hero.json").is_some());
    }

    #[test]
    fn save_all_without_both_an_event_and_a_repo_saves_but_does_not_commit() {
        let account = Account::new(true);
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        assert!(account.save_all(None, Some(&repo)));
        assert!(account.save_all(Some(&SaveEvent::ManualSave), None));
        assert_eq!(account.files(), ALL_FILES);
        assert_eq!(repo.list_commits("main").unwrap().len(), 1);
    }

    #[test]
    fn commit_save_reports_failure_when_nothing_changed() {
        let account = Account::new(true);
        account.save_files();
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        assert!(!commit_save(&account.state, &SaveEvent::ManualSave, &repo));
        assert_eq!(repo.list_commits("main").unwrap().len(), 1);
    }

    /// Each hero is the latest in turn: the order in which the system lists
    /// the files must not matter.
    #[test]
    fn a_snapshot_of_the_files_describes_the_hero_saved_last() {
        let account = Account::new(true);
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        account.save_files();
        let other = fixtures::fresh("Another", 0);
        account.manager.save_character(&other).unwrap();
        let set_saved_at = |file: &str, time: i64| {
            let path = account.dir.path().join(file);
            let json = std::fs::read_to_string(&path).unwrap();
            let mut json: serde_json::Value = serde_json::from_str(&json).unwrap();
            json["last_save_time"] = time.into();
            std::fs::write(&path, json.to_string()).unwrap();
        };
        let commits = || repo.list_commits("main").unwrap();

        set_saved_at("another.json", 1_000);
        set_saved_at("hero.json", 2_000);
        snapshot_files(&account.manager, &repo).unwrap();
        let hero = "Auto-save | Lv42 P7 Z1-1 2h15m @Hero";
        assert_eq!(commits()[0].message, hero);

        snapshot_files(&account.manager, &repo).unwrap();
        assert_eq!(commits().len(), 2, "nothing new to snapshot");

        set_saved_at("another.json", 3_000);
        snapshot_files(&account.manager, &repo).unwrap();
        let another = "Auto-save | Lv1 P0 Z1-1 0h00m @Another";
        assert_eq!(commits()[0].message, another);
    }

    #[test]
    fn the_files_can_be_snapshotted_without_a_hero() {
        let account = Account::new(true);
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        account.save_files();
        account.manager.delete_character("hero.json").unwrap();
        snapshot_files(&account.manager, &repo).unwrap();
        assert_eq!(repo.list_commits("main").unwrap()[0].message, "Auto-save");
    }

    /// The boss's death ends a dungeon run. It used to make no snapshot.
    #[test]
    fn a_completed_dungeon_is_a_milestone() {
        use crate::core::{tick::game_tick_with_context, tick_context::TickContext};
        let mut account = Account::new(true);
        let repo = HistoryRepo::init(account.dir.path()).unwrap();
        account.state = fixtures::fresh("Hero", 0);
        let mut dungeon = fixtures::dungeon_in_progress(1);
        let position = dungeon.player_position;
        let room = dungeon.get_room_mut(position.0, position.1).unwrap();
        room.room_type = crate::dungeon::RoomType::Boss;
        dungeon.current_room_cleared = false;
        account.state.active_dungeon = Some(dungeon);
        let mut boss = crate::combat::Enemy::new("Boss".to_string(), 1, 1);
        boss.defense = 0;
        account.state.combat_state.current_enemy = Some(boss);

        let mut rng = rand::rng();
        let mut tick_counter = 0;
        let event = (0..100).find_map(|_| {
            let mut ctx = TickContext {
                state: &mut account.state,
                tick_counter: &mut tick_counter,
                haven: &mut account.haven,
                enhancement: &mut account.enhancement,
                deep: &mut account.deep,
                achievements: &mut account.achievements,
                loom: &mut account.loom,
                debug_mode: false,
            };
            let result = game_tick_with_context(&mut ctx, &mut rng);
            let finished = account.state.active_dungeon.is_none();
            finished.then(|| extract_save_event(&result.events))
        });
        let event = event.expect("the boss dies").expect("a milestone");
        assert_eq!(event, SaveEvent::DungeonCompleted);
        assert!(account.save_all(Some(&event), Some(&repo)));
        let label = &repo.list_commits("main").unwrap()[0].message;
        assert!(label.starts_with("Completed a dungeon | "), "{label}");
    }
}
