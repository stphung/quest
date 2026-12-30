//! Local saves and autosave coordination.

use std::thread::JoinHandle;
use std::time::Instant;

use crate::achievements;
use crate::character::manager::CharacterManager;
use crate::core::game_state::GameState;
use crate::deep;
use crate::enhancement;
use crate::haven;
use crate::loom;

/// Save the regular files as one recoverable group.
///
/// Writes character, achievements, haven, enhancement, deep, and loom state.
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

        fn save_files(&self) -> bool {
            save_files(
                &self.manager,
                &self.state,
                &self.achievements,
                &self.haven,
                &self.enhancement,
                &self.deep,
                &self.loom,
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

    fn fail_replacement(account: &Account, file: &str) {
        *crate::core::save_file::FAIL_RENAME.lock().unwrap() = Some(account.dir.path().join(file));
    }

    fn contents(account: &Account) -> [Vec<u8>; 6] {
        ALL_FILES.map(|name| std::fs::read(account.dir.path().join(name)).unwrap())
    }

    #[test]
    fn local_progress_leaves_legacy_metadata_alone() {
        let a = Account::new(true);
        let dir = a.dir.path();
        assert!(a.save_files());
        assert!(!dir.join(".git").exists());
        assert!(!dir.join(".gitignore").exists());
        std::fs::create_dir(dir.join(".git")).unwrap();
        let head = dir.join(".git/HEAD");
        let config = dir.join(".cloud.json");
        std::fs::write(&head, "ref: refs/heads/main").unwrap();
        // Even a legacy config with hero-like fields must never reach the roster.
        let legacy = r#"{"character_name":"private"}"#;
        std::fs::write(&config, legacy).unwrap();
        let manager = CharacterManager::new().unwrap();
        let heroes = manager.list_characters().unwrap();
        assert_eq!(heroes.len(), 1);
        assert_eq!(heroes[0].filename, "hero.json");
        assert!(a.save_files());
        assert_eq!(
            std::fs::read_to_string(head).unwrap(),
            "ref: refs/heads/main"
        );
        assert_eq!(std::fs::read_to_string(config).unwrap(), legacy);
    }

    #[test]
    fn restart_after_each_failed_replacement_recovers_the_last_complete_autosave() {
        for file in ALL_FILES {
            let mut a = Account::new(true);
            assert!(a.save_files());
            a.state.prestige_rank = 10;
            a.haven.rooms.clear();
            assert!(a.save_files());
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
            assert!(!a.save_files());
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
            assert!(a.save_files());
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
            assert!(a.save_files());
            a.state.prestige_rank = 6;
            a.achievements.total_kills += 1;
            a.haven.build_room(HavenRoomId::Hearthstone);
            a.enhancement.set_level(3, 7);
            a.deep.persistent.deepest_layer_reached += 1;
            a.loom.persistent.nodes[0].level += 1;
            fail_replacement(&a, file);
            assert!(!a.save_files());
            a.state.character_level += 1;
            assert!(a.save_files());
            let saved = contents(&a);
            let reopened = CharacterManager::new().unwrap();
            let hero = reopened.load_character("hero.json").unwrap();
            assert_eq!((hero.character_level, hero.prestige_rank), (43, 6));
            assert_eq!(haven::load_haven().room_tier(HavenRoomId::Hearthstone), 2);
            assert!(contents(&a) == saved);
        }
    }

    #[test]
    fn first_save_failure_removes_only_files_created_by_the_attempt() {
        let a = Account::new(true);
        let other = fixtures::fresh("Other", 0);
        a.manager.save_character(&other).unwrap();
        fail_replacement(&a, "loom.json");
        assert!(!a.save_files());
        assert!(a.dir.path().join("deep.json").exists());
        let manager = CharacterManager::new().unwrap();
        assert_eq!(a.files(), ["other.json"]);
        assert_eq!(
            manager.load_character("other.json").unwrap().character_id,
            other.character_id
        );
        assert!(a.save_files());
        a.assert_everything_loads_back();
    }

    #[test]
    fn a_failed_rollback_can_restart_without_exposing_partial_progress() {
        let mut a = Account::new(true);
        assert!(a.save_files());
        let old = contents(&a);
        a.state.prestige_rank += 1;
        a.achievements.total_kills += 1;
        a.haven.build_room(HavenRoomId::Hearthstone);
        fail_replacement(&a, "haven.json");
        assert!(!a.save_files());

        // The hero is restored, then the second replacement fails twice.
        for _ in 0..2 {
            fail_replacement(&a, "achievements.json");
            let error = CharacterManager::new().err().unwrap();
            assert!(error.to_string().contains("recover"));
            assert!(a.manager.load_character("hero.json").is_err());
            assert!(a.manager.list_characters().is_err());
        }
        CharacterManager::new().unwrap();
        assert!(contents(&a) == old);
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
    fn a_temporary_save_file_is_not_a_hero() {
        let account = Account::new(true);
        account.save_files();
        let hero = account.dir.path().join("hero.json");
        let temp = account.dir.path().join(".quest-save-1-0.tmp");
        std::fs::copy(hero, &temp).unwrap();
        assert_eq!(account.manager.list_characters().unwrap().len(), 1);
    }
    #[test]
    fn a_completed_dungeon_is_a_milestone() {
        use crate::core::{tick::game_tick_with_context, tick_context::TickContext};
        let mut account = Account::new(true);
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
            finished.then(|| result.needs_save())
        });
        assert!(event.expect("the boss dies"));
        assert!(account.save_files());
        assert!(account
            .manager
            .load_character("hero.json")
            .unwrap()
            .active_dungeon
            .is_none());
    }
}
