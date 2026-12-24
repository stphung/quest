//! Shared helpers for cloud sync operations to avoid duplication
//! between the game loop (main.rs) and character screens.

/// Spawn a background thread to push all branches to cloud.
///
/// Sets `cloud_op_in_flight` to `true` and sends the result via `tx`.
/// Callers must check `cloud_op_in_flight` and `cloud_config` before calling.
pub fn spawn_cloud_push(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<crate::history::cloud::CloudOpResult>,
    quest_dir: &std::path::Path,
    token: &str,
) {
    *cloud_op_in_flight = true;
    let tx = tx.clone();
    let dir = quest_dir.to_path_buf();
    let tok = token.to_string();
    std::thread::spawn(move || {
        let tx2 = tx.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let res = match crate::history::cloud::push_all_branches(&dir, &tok) {
                Ok(()) => crate::history::cloud::CloudOpResult::Pushed,
                Err(e) => crate::history::cloud::CloudOpResult::Failed(e),
            };
            let _ = tx.send(res);
        }));
        if result.is_err() {
            let _ = tx2.send(crate::history::cloud::CloudOpResult::Failed(
                "Cloud operation failed unexpectedly".to_string(),
            ));
        }
    });
}

/// Reload all account-level state from disk after the save files changed
/// underneath the running game: a Time Vault restore/fork/switch, or a cloud
/// pull or conflict resolution.
///
/// Every account file that `save_files()` writes must be reloaded here.
/// Anything left out keeps its old in-memory value, and the next save writes
/// that over the restored file (#828).
///
/// When a character is already in play, follow this with
/// [`finish_in_game_reload`].
pub fn reload_account_state(
    haven: &mut crate::haven::types::Haven,
    enhancement: &mut crate::enhancement::types::EnhancementProgress,
    global_achievements: &mut crate::achievements::types::Achievements,
    deep: &mut crate::deep::DeepState,
    loom: &mut crate::loom::LoomState,
) {
    *haven = crate::haven::load_haven();
    *enhancement = crate::enhancement::load_enhancement();
    *global_achievements = crate::achievements::load_achievements();
    crate::achievements::titles::validate_selected_title(global_achievements);
    global_achievements.refresh_progress();
    *deep = crate::deep::load_deep();
    *loom = crate::loom::load_loom();
    // The Loom overlay caches its graph; make it rebuild from the new state.
    loom.graph_dirty = true;
}

/// Settle a running game onto freshly reloaded account state.
///
/// - Marks derived stats dirty: the character was reloaded using the
///   Soulforge levels from before the reload.
/// - Restarts the WR→PR and Power Core clocks at `now`. An older snapshot
///   carries older grant times, which would otherwise pay out PR as offline
///   progress. Zero means a clock has not started and is left alone.
///
/// Not used on the start screen, where loading a character applies offline
/// progress normally.
pub fn finish_in_game_reload(
    state: &mut crate::core::game_state::GameState,
    deep: &mut crate::deep::DeepState,
    loom: &mut crate::loom::LoomState,
    now: i64,
) {
    state.derived_stats_dirty = true;
    if loom.persistent.wr_pr_last_granted_at != 0 {
        loom.persistent.wr_pr_last_granted_at = now;
    }
    for last_granted in deep.persistent.power_core_last_granted.values_mut() {
        if *last_granted != 0 {
            *last_granted = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{AchievementId, Achievements};
    use crate::character::manager::CharacterManager;
    use crate::core::game_state::GameState;
    use crate::core::paths::test_override::QuestDirGuard;
    use crate::deep::DeepState;
    use crate::enhancement::EnhancementProgress;
    use crate::fixtures;
    use crate::haven::Haven;
    use crate::history::{HistoryRepo, SaveEvent};
    use crate::input::{GameOverlay, InputResult};
    use crate::loom::LoomState;
    use crate::main_helpers::cloud_sync::CloudSyncState;
    use crate::main_helpers::input_routing::{dispatch_time_vault_action, TimeVaultAction};
    use crate::main_helpers::persistence::{commit_save, save_files};
    use chrono::Utc;

    /// One running game: everything the main loop holds and `save_files()`
    /// writes, over a real vault in a temp directory.
    struct Game {
        dir: tempfile::TempDir,
        _guard: QuestDirGuard,
        manager: CharacterManager,
        repo: HistoryRepo,
        state: GameState,
        haven: Haven,
        enhancement: EnhancementProgress,
        achievements: Achievements,
        deep: DeepState,
        loom: LoomState,
    }

    impl Game {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let guard = QuestDirGuard::new(dir.path());
            Self {
                manager: CharacterManager::with_dir(dir.path().to_path_buf()).unwrap(),
                repo: HistoryRepo::init(dir.path()).unwrap(),
                dir,
                _guard: guard,
                // Saved as `my_hero.json`: the reload must look for that name.
                state: fixtures::fresh("My Hero", 0),
                haven: Haven::new(),
                enhancement: EnhancementProgress::default(),
                achievements: Achievements::default(),
                deep: DeepState::new(),
                loom: LoomState::new(),
            }
        }

        fn save(&self) {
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

        /// Save and commit, returning the snapshot's commit id.
        fn snapshot(&self) -> String {
            self.save();
            assert!(commit_save(&self.state, &SaveEvent::ManualSave, &self.repo));
            self.repo.list_commits("main").unwrap()[0].id.clone()
        }

        /// Run a Time Vault action the way the main loop does.
        fn vault(&mut self, action: InputResult, now: i64) {
            let TimeVaultAction::StateReloaded(reloaded) = self.dispatch(action) else {
                panic!("the vault action should reload the game");
            };
            self.reload();
            self.state = *reloaded;
            finish_in_game_reload(&mut self.state, &mut self.deep, &mut self.loom, now);
        }

        fn dispatch(&mut self, action: InputResult) -> TimeVaultAction {
            let mut cloud = CloudSyncState::new(self.dir.path());
            dispatch_time_vault_action(
                &action,
                &self.state,
                &mut GameOverlay::None,
                Some(&self.repo),
                &mut cloud,
                self.dir.path(),
                &self.manager,
                &self.achievements,
                &self.haven,
                &self.enhancement,
                &self.deep,
                &self.loom,
                false,
                &mut None,
                &mut None,
                &mut None,
                &mut None,
            )
        }

        fn reload(&mut self) {
            reload_account_state(
                &mut self.haven,
                &mut self.enhancement,
                &mut self.achievements,
                &mut self.deep,
                &mut self.loom,
            );
        }

        /// Give every account system recognisable progress.
        fn set_progress(&mut self, n: u8) {
            self.haven.discovered = true;
            self.enhancement.discovered = true;
            self.enhancement.levels = [n; 7];
            self.deep.persistent.discovered = true;
            self.deep.persistent.deepest_layer_reached = n as u32;
            self.loom.persistent.discovered = true;
            self.loom.persistent.active_pattern = n as usize;
        }

        fn assert_progress(&self, n: u8) {
            assert_eq!(self.enhancement.levels, [n; 7]);
            assert_eq!(self.deep.persistent.deepest_layer_reached, n as u32);
            assert_eq!(self.loom.persistent.active_pattern, n as usize);
        }

        /// The restored state must also survive the next save: before #828
        /// the stale in-memory Deep and Loom were written over it.
        fn assert_progress_survives_save(&mut self, n: u8) {
            self.assert_progress(n);
            self.save();
            self.reload();
            self.assert_progress(n);
        }
    }

    #[test]
    fn restore_reloads_every_account_system_and_survives_the_next_save() {
        let mut game = Game::new();
        game.set_progress(3);
        let old = game.snapshot();
        game.set_progress(7);

        game.vault(InputResult::RestoreSave { commit_id: old }, 1_000);
        game.assert_progress_survives_save(3);
    }

    #[test]
    fn fork_and_switch_reload_every_account_system() {
        let mut game = Game::new();
        game.set_progress(3);
        let old = game.snapshot();
        game.set_progress(7);

        let branch_name = "past".to_string();
        game.vault(
            InputResult::ForkSave {
                commit_id: old,
                branch_name,
            },
            1_000,
        );
        game.assert_progress_survives_save(3);

        let branch_name = "main".to_string();
        game.vault(InputResult::SwitchSaveBranch { branch_name }, 1_000);
        game.assert_progress_survives_save(7);
    }

    #[test]
    fn restore_to_before_discovery_forgets_the_deep_and_the_loom() {
        let mut game = Game::new();
        let old = game.snapshot();
        game.set_progress(7);

        game.vault(InputResult::RestoreSave { commit_id: old }, 1_000);
        assert!(!game.deep.persistent.discovered);
        assert!(!game.loom.persistent.discovered);

        game.save();
        assert!(!game.dir.path().join("deep.json").exists());
        assert!(!game.dir.path().join("loom.json").exists());
    }

    #[test]
    fn restore_does_not_pay_out_loom_pr_for_the_time_since_the_snapshot() {
        let mut game = Game::new();
        game.set_progress(3);
        game.loom.persistent.wr_pr_last_granted_at = 1_000;
        let old = game.snapshot();
        game.set_progress(7);

        let now = Utc::now().timestamp();
        game.vault(InputResult::RestoreSave { commit_id: old }, now);
        assert_eq!(game.loom.persistent.wr_pr_last_granted_at, now);
    }

    #[test]
    fn restore_does_not_pay_out_power_cores_for_the_time_since_the_snapshot() {
        const CORE: AchievementId = AchievementId::PowerCoreI;
        let now = Utc::now().timestamp();
        let mut game = Game::new();
        game.set_progress(3);
        game.achievements.unlock(CORE, None);
        let clocks = &mut game.deep.persistent.power_core_last_granted;
        clocks.insert(CORE, now - 30 * 86_400);
        clocks.insert(AchievementId::PowerCoreII, 0);
        let old = game.snapshot();
        let rank = game.state.prestige_rank;

        game.vault(InputResult::RestoreSave { commit_id: old }, now);
        crate::power_cores::tick_power_cores(
            &mut game.state,
            &mut game.deep,
            &game.achievements,
            &mut Default::default(),
        );
        assert_eq!(game.state.prestige_rank, rank);
        let clocks = &game.deep.persistent.power_core_last_granted;
        assert_eq!(clocks[&CORE], now);
        assert_eq!(clocks[&AchievementId::PowerCoreII], 0, "not started");
    }

    #[test]
    fn restore_to_before_the_hero_existed_leaves_the_game() {
        let mut game = Game::new();
        game.set_progress(3);
        let old = game.snapshot();

        // A hero made after the target snapshot. The vault saves it on the
        // current timeline first, then loads files that don't contain it.
        let mut leaves = |hero: &str, action, held, expected, heroes| {
            game.state = fixtures::fresh(hero, 0);
            game.set_progress(held);
            let outcome = game.dispatch(action);
            assert!(matches!(outcome, TimeVaultAction::HeroMissing), "{hero}");
            game.reload();
            game.assert_progress(expected);
            assert_eq!(game.manager.list_characters().unwrap().len(), heroes);
        };

        let commit_id = old.clone();
        leaves("Restorer", InputResult::RestoreSave { commit_id }, 5, 3, 1);

        let (commit_id, branch_name) = (old, "past".to_string());
        let fork = InputResult::ForkSave {
            commit_id,
            branch_name,
        };
        leaves("Forker", fork, 7, 3, 1);

        // The fork saved the Forker and its progress on main.
        let branch_name = "main".to_string();
        let switch = InputResult::SwitchSaveBranch { branch_name };
        leaves("Switcher", switch, 9, 7, 2);
    }

    #[test]
    fn restore_recalculates_the_hero_from_the_restored_soulforge() {
        let mut game = Game::new();
        game.set_progress(3);
        let old = game.snapshot();
        game.set_progress(7);

        game.vault(InputResult::RestoreSave { commit_id: old }, 1_000);
        assert!(game.state.derived_stats_dirty);
        assert!(game.loom.graph_dirty);
    }

    #[test]
    fn finishing_a_reload_leaves_an_unstarted_loom_conversion_alone() {
        let mut state = fixtures::fresh("Hero", 0);
        let mut loom = LoomState::new();
        finish_in_game_reload(&mut state, &mut DeepState::new(), &mut loom, 1_000);
        assert_eq!(loom.persistent.wr_pr_last_granted_at, 0);
    }
}
