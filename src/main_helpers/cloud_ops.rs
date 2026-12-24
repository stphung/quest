//! Shared helpers for cloud sync operations to avoid duplication
//! between the game loop (main.rs) and character screens.

use super::cloud_sync::CloudActionResult;
use crate::history::cloud::{self, CloudOpResult, CloudStatus, ConflictChoice, PullOutcome};
use crate::ui::time_vault_scene::TimeVaultState;

/// Spawn a background thread to push all branches to cloud.
///
/// Sets `cloud_op_in_flight` to `true` and sends the result via `tx`.
/// Callers must check `cloud_op_in_flight` and `cloud_config` before calling.
pub fn spawn_cloud_push(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    quest_dir: &std::path::Path,
    token: &str,
) {
    let dir = quest_dir.to_path_buf();
    let tok = token.to_string();
    spawn_cloud_op(
        cloud_op_in_flight,
        tx,
        move || match crate::history::cloud::push_all_branches(&dir, &tok) {
            Ok(()) => CloudOpResult::Pushed,
            Err(e) => CloudOpResult::Failed(e),
        },
    );
}

/// Spawn a background thread that downloads the cloud's branches.
///
/// The thread never touches the save files. It sends
/// [`CloudOpResult::Fetched`], and whoever receives that applies the pull with
/// `history::cloud::apply_fetched()` and reloads, with no save in between.
///
/// Callers must check `cloud_op_in_flight` and `cloud_config` before calling.
pub fn spawn_cloud_pull(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    quest_dir: &std::path::Path,
    token: &str,
) {
    let dir = quest_dir.to_path_buf();
    let tok = token.to_string();
    spawn_cloud_op(
        cloud_op_in_flight,
        tx,
        move || match crate::history::cloud::fetch_all(&dir, &tok) {
            Ok(()) => CloudOpResult::Fetched,
            Err(e) => CloudOpResult::Failed(e),
        },
    );
}

/// Run `op` on a background thread and send its result, or a failure if it
/// panics.
fn spawn_cloud_op(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    op: impl FnOnce() -> CloudOpResult + Send + 'static,
) {
    *cloud_op_in_flight = true;
    let tx = tx.clone();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(op));
        let _ = tx.send(result.unwrap_or_else(|_| {
            CloudOpResult::Failed("Cloud operation failed unexpectedly".to_string())
        }));
    });
}

/// Bring what was downloaded into the local timelines and show the result: the
/// new status, and the conflict dialog if a timeline has diverged.
///
/// Returns whether the save files were replaced. The rules of
/// `history::cloud::apply_fetched()` apply: call this from the thread that
/// saves, and reload before the next save.
#[must_use]
pub fn finish_pull(
    quest_dir: &std::path::Path,
    status: &mut CloudStatus,
    browser: Option<&mut TimeVaultState>,
) -> bool {
    let outcome = cloud::apply_fetched(quest_dir);
    let pulled = matches!(outcome, Ok(PullOutcome::Pulled));
    *status = match outcome {
        Ok(PullOutcome::Pulled | PullOutcome::UpToDate) => CloudStatus::Linked,
        Ok(PullOutcome::Diverged(divergence)) => {
            if let Some(browser) = browser {
                browser.ask_about(divergence);
            }
            CloudStatus::OutOfSync
        }
        Err(msg) => CloudStatus::Error(msg),
    };
    pulled
}

/// Settle a conflict on `branch_name` the way the player chose, then go on with
/// the pull it interrupted. That asks about the next conflict, if there is one.
///
/// While another cloud operation runs, for example the upload of a snapshot,
/// this only asks again. Otherwise the choice would be lost without a word.
///
/// Commit the current progress first, whichever timeline is being played. The
/// backup needs it (#840), and it turns a timeline that the rest of the pull
/// would replace into a conflict the player is asked about.
///
/// "Keep local" uploads in the background and sends
/// [`CloudOpResult::LocalKept`]. Returns whether the save files were replaced.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn resolve_conflict(
    choice: ConflictChoice,
    branch_name: &str,
    quest_dir: &std::path::Path,
    token: &str,
    status: &mut CloudStatus,
    browser: Option<&mut TimeVaultState>,
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
) -> bool {
    if *cloud_op_in_flight {
        if let (Some(browser), Ok(Some(divergence))) = (browser, cloud::check_divergence(quest_dir))
        {
            browser.ask_about(divergence);
        }
        return false;
    }
    let replaced = match choice {
        ConflictChoice::KeepLocal => {
            *status = CloudStatus::Syncing;
            let dir = quest_dir.to_path_buf();
            let (branch, tok) = (branch_name.to_string(), token.to_string());
            spawn_cloud_op(
                cloud_op_in_flight,
                tx,
                move || match cloud::force_push_branch(&dir, &branch, &tok) {
                    Ok(()) => CloudOpResult::LocalKept,
                    Err(e) => CloudOpResult::Failed(e),
                },
            );
            return false;
        }
        ConflictChoice::UseCloud => {
            // Best effort: without a connection, use what was downloaded.
            let _ = cloud::fetch_all(quest_dir, token);
            cloud::reset_to_remote(quest_dir, branch_name)
        }
        ConflictChoice::KeepBoth => cloud::backup_and_reset(quest_dir, branch_name),
    };
    match replaced {
        Ok(replaced) => finish_pull(quest_dir, status, browser) || replaced,
        // The local saves are still in place, so keep playing on them.
        Err(msg) => {
            *status = CloudStatus::Error(msg);
            false
        }
    }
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

/// Put the running game onto the save files a cloud pull or conflict
/// resolution left on disk, if it replaced them.
///
/// Returns `false` if the hero is not in the new files. Saving would write it
/// over them, so the caller must leave the game without saving.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn apply_cloud_action(
    action: CloudActionResult,
    state: &mut crate::core::game_state::GameState,
    haven: &mut crate::haven::types::Haven,
    enhancement: &mut crate::enhancement::types::EnhancementProgress,
    global_achievements: &mut crate::achievements::types::Achievements,
    deep: &mut crate::deep::DeepState,
    loom: &mut crate::loom::LoomState,
    now: i64,
) -> bool {
    if !action.account_state_reloaded {
        return true;
    }
    reload_account_state(haven, enhancement, global_achievements, deep, loom);
    let Some(reloaded) = action.reloaded_state else {
        return false;
    };
    *state = reloaded;
    finish_in_game_reload(state, deep, loom, now);
    state.last_save_time = now;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{AchievementId, Achievements};
    use crate::character::manager::CharacterManager;
    use crate::core::game_state::GameState;
    use crate::core::paths::test_support::QuestDirGuard;
    use crate::deep::DeepState;
    use crate::enhancement::EnhancementProgress;
    use crate::fixtures;
    use crate::haven::Haven;
    use crate::history::cloud::CloudConfig;
    use crate::history::{HistoryRepo, SaveEvent};
    use crate::input::{GameOverlay, InputResult};
    use crate::loom::LoomState;
    use crate::main_helpers::cloud_sync::{
        apply_cloud_resolve, dispatch_cloud_action, poll_cloud_result, CloudSyncState,
    };
    use crate::main_helpers::input_routing::{dispatch_time_vault_action, TimeVaultAction};
    use crate::main_helpers::persistence::{commit_save, save_files, spawn_background_save};
    use crate::ui::time_vault_scene::BrowserMode;
    use chrono::Utc;
    use std::thread::JoinHandle;

    /// One running game: everything the main loop holds and `save_files()`
    /// writes, over a real vault in a temp directory.
    struct Game {
        dir: QuestDirGuard,
        manager: CharacterManager,
        repo: HistoryRepo,
        state: GameState,
        haven: Haven,
        enhancement: EnhancementProgress,
        achievements: Achievements,
        deep: DeepState,
        loom: LoomState,
        overlay: GameOverlay,
    }

    impl Game {
        fn new() -> Self {
            let dir = QuestDirGuard::new();
            Self {
                manager: CharacterManager::with_dir(dir.path().to_path_buf()).unwrap(),
                repo: HistoryRepo::init(dir.path()).unwrap(),
                dir,
                // Saved as `my_hero.json`: the reload must look for that name.
                state: fixtures::fresh("My Hero", 0),
                haven: Haven::new(),
                enhancement: EnhancementProgress::default(),
                achievements: Achievements::default(),
                deep: DeepState::new(),
                loom: LoomState::new(),
                overlay: GameOverlay::None,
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

        /// Link the vault to a cloud that has this machine's `main`. The cloud
        /// is a repository in a temp folder.
        fn link_cloud(&self) -> (tempfile::TempDir, CloudSyncState) {
            let quest_dir = self.dir.path();
            let remote = tempfile::tempdir().unwrap();
            git2::Repository::init_bare(remote.path()).unwrap();
            let url = remote.path().to_str().unwrap().to_string();
            let repo = git2::Repository::open(quest_dir).unwrap();
            repo.remote(cloud::REMOTE_NAME, &url).unwrap();
            let config = CloudConfig {
                token: "token".to_string(),
                username: "user".to_string(),
                repo_url: url,
            };
            cloud::save_config(quest_dir, &config).unwrap();
            cloud::force_push_branch(quest_dir, "main", "token").unwrap();
            (remote, CloudSyncState::new(quest_dir))
        }

        /// Another machine plays the active timeline on from this machine's
        /// last snapshot, and pushes the result.
        fn play_elsewhere(&mut self, progress: u8) {
            let repo = git2::Repository::open(self.dir.path()).unwrap();
            let head = repo.head().unwrap();
            let base = head.peel_to_commit().unwrap();
            self.set_progress(progress);
            self.snapshot();
            let branch = head.shorthand().unwrap();
            cloud::force_push_branch(self.dir.path(), branch, "token").unwrap();
            repo.reset(base.as_object(), git2::ResetType::Hard, None)
                .unwrap();
        }

        /// Both machines play the active timeline on from its last snapshot.
        fn diverge(&mut self, here: u8, elsewhere: u8) {
            self.play_elsewhere(elsewhere);
            self.set_progress(here);
            self.snapshot();
        }

        /// Fork the last snapshot of `main` and play on from there.
        fn fork(&mut self, branch_name: &str) {
            let commit_id = self.repo.list_commits("main").unwrap()[0].id.clone();
            let branch_name = branch_name.to_string();
            let fork = InputResult::ForkSave {
                commit_id,
                branch_name,
            };
            self.vault(fork, 1_000);
        }

        fn switch(&mut self, branch_name: &str) {
            let branch_name = branch_name.to_string();
            self.vault(InputResult::SwitchSaveBranch { branch_name }, 1_000);
        }

        /// The Soulforge level in a timeline's last snapshot. `cloud/main` is
        /// the cloud's `main`.
        fn level_on(&self, branch: &str) -> u8 {
            let repo = git2::Repository::open(self.dir.path()).unwrap();
            let file = repo
                .revparse_single(&format!("{branch}:enhancement.json"))
                .unwrap();
            let json: serde_json::Value =
                serde_json::from_slice(file.as_blob().unwrap().content()).unwrap();
            json["levels"][0].as_u64().unwrap() as u8
        }

        fn open_vault(&mut self) {
            let branches = self.repo.list_branches().unwrap();
            self.overlay = GameOverlay::TimeVault {
                browser: Box::new(TimeVaultState::new(branches, vec![])),
            };
        }

        /// The timeline the open conflict dialog asks about.
        fn asked_about(&self) -> Option<&str> {
            let GameOverlay::TimeVault { browser } = &self.overlay else {
                return None;
            };
            let divergence = browser.cloud_divergence.as_ref();
            assert_eq!(
                divergence.is_some(),
                browser.mode == BrowserMode::DivergenceResolution
            );
            divergence.map(|divergence| divergence.branch_name.as_str())
        }

        /// Press "pull" and wait for the background thread to finish. Nothing
        /// is applied yet: that is the moment before the main loop looks.
        fn start_pull(&self, cloud: &mut CloudSyncState) {
            let handled = dispatch_cloud_action(
                &InputResult::PullCloud,
                cloud,
                &mut GameOverlay::None,
                self.dir.path(),
            );
            assert!(handled && cloud.op_in_flight);
            let result = cloud.rx.recv().unwrap();
            cloud.tx.send(result).unwrap();
        }

        /// What the main loop does with a finished cloud operation. Returns
        /// whether the game goes on.
        fn poll(
            &mut self,
            cloud: &mut CloudSyncState,
            autosave: &mut Option<JoinHandle<()>>,
        ) -> bool {
            let action = poll_cloud_result(
                cloud,
                &mut self.overlay,
                self.dir.path(),
                &self.manager,
                &self.state.character_name,
                &self.enhancement,
                autosave,
            );
            self.apply(action.expect("a cloud operation should have finished"))
        }

        /// Settle a conflict, waiting for the upload if there is one. The game
        /// must go on.
        fn resolve(&mut self, choice: ConflictChoice, branch: &str, cloud: &mut CloudSyncState) {
            if let GameOverlay::TimeVault { browser } = &mut self.overlay {
                browser.cloud_divergence = None;
                browser.mode = BrowserMode::Browse;
            }
            let action = apply_cloud_resolve(
                &InputResult::ResolveConflict {
                    choice,
                    branch_name: branch.to_string(),
                },
                cloud,
                &mut self.overlay,
                self.dir.path(),
                &self.manager,
                &self.state,
                &self.achievements,
                &self.haven,
                &self.enhancement,
                &self.deep,
                &self.loom,
                Some(&self.repo),
            );
            assert!(self.apply(action.expect("the choice should be handled")));
            if cloud.op_in_flight {
                let result = cloud.rx.recv().unwrap();
                cloud.tx.send(result).unwrap();
                assert!(self.poll(cloud, &mut None));
            }
        }

        fn apply(&mut self, action: CloudActionResult) -> bool {
            apply_cloud_action(
                action,
                &mut self.state,
                &mut self.haven,
                &mut self.enhancement,
                &mut self.achievements,
                &mut self.deep,
                &mut self.loom,
                Utc::now().timestamp(),
            )
        }

        fn backup_of(&self, branch: &str) -> Option<String> {
            let branches = self.repo.list_branches().unwrap();
            let mut names = branches.into_iter().map(|branch| branch.name);
            names.find(|name| name.starts_with(&format!("backup-{branch}-")))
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

    /// #841: the pull used to replace the files on its own thread, so a save
    /// before the main loop noticed put the old progress back.
    #[test]
    fn a_save_just_before_a_pull_is_applied_does_not_undo_it() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);

        game.set_progress(1);
        game.start_pull(&mut cloud);
        game.save();
        assert!(game.poll(&mut cloud, &mut None));

        assert!(matches!(cloud.status, CloudStatus::Linked));
        game.assert_progress_survives_save(9);
    }

    /// The autosave runs on its own thread, with the progress from before the
    /// pull.
    #[test]
    fn an_autosave_in_progress_does_not_undo_a_pull() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);

        game.set_progress(1);
        game.start_pull(&mut cloud);
        let save = {
            let (manager, state) = (game.manager.clone(), game.state.clone());
            let (achievements, haven) = (game.achievements.clone(), game.haven.clone());
            let (enhancement, deep) = (game.enhancement.clone(), game.deep.clone());
            let loom = game.loom.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(100));
                spawn_background_save(
                    &manager,
                    &state,
                    &achievements,
                    &haven,
                    &enhancement,
                    &deep,
                    &loom,
                )
                .join()
                .unwrap();
            })
        };
        let mut autosave = Some(save);
        assert!(game.poll(&mut cloud, &mut autosave));

        assert!(autosave.is_none(), "the pull should wait for the autosave");
        game.reload();
        game.assert_progress(9);
    }

    #[test]
    fn a_snapshot_taken_while_a_pull_downloads_is_a_conflict_not_a_loss() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);

        game.set_progress(4);
        game.start_pull(&mut cloud);
        game.snapshot();
        assert!(game.poll(&mut cloud, &mut None));

        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        game.assert_progress_survives_save(4);
    }

    /// #840: the backup used to hold only the last snapshot.
    #[test]
    fn keep_both_backs_up_progress_made_since_the_last_snapshot() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);
        game.set_progress(2);
        game.snapshot();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));

        game.set_progress(7);
        game.state.character_level = 42;
        game.resolve(ConflictChoice::KeepBoth, "main", &mut cloud);
        assert!(matches!(cloud.status, CloudStatus::Linked));
        game.assert_progress_survives_save(9);
        assert_ne!(game.state.character_level, 42);

        let backup = game.backup_of("main").expect("a backup timeline");
        game.switch(&backup);
        game.assert_progress_survives_save(7);
        assert_eq!(game.state.character_level, 42);
    }

    #[test]
    fn a_choice_that_cannot_finish_leaves_the_game_alone() {
        for choice in [ConflictChoice::UseCloud, ConflictChoice::KeepBoth] {
            let mut game = Game::new();
            game.set_progress(1);
            game.snapshot();
            let (_remote, mut cloud) = game.link_cloud();
            game.play_elsewhere(9);
            game.fork("side");

            // The cloud has never seen this timeline.
            game.set_progress(7);
            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Error(_)));
            game.assert_progress_survives_save(7);
        }
    }

    /// A game whose `side` timeline has diverged: 3 here, 9 in the cloud. Its
    /// `main` is at 2, one snapshot ahead of the cloud's, which is no conflict.
    fn side_conflict() -> (Game, tempfile::TempDir, CloudSyncState) {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (remote, cloud) = game.link_cloud();
        game.set_progress(2);
        game.snapshot();
        game.fork("side");
        game.diverge(3, 9);
        assert_eq!((game.level_on("main"), game.level_on("cloud/main")), (2, 1));
        assert_eq!((game.level_on("side"), game.level_on("cloud/side")), (3, 9));
        (game, remote, cloud)
    }

    const CHOICES: [ConflictChoice; 3] = [
        ConflictChoice::KeepLocal,
        ConflictChoice::UseCloud,
        ConflictChoice::KeepBoth,
    ];

    /// #856: every choice used to be applied to `main`.
    #[test]
    fn a_choice_settles_the_timeline_that_conflicts_and_leaves_main_alone() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.start_pull(&mut cloud);
            assert!(game.poll(&mut cloud, &mut None));
            assert!(matches!(cloud.status, CloudStatus::OutOfSync));

            game.set_progress(4);
            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            assert!(cloud::check_divergence(game.dir.path()).unwrap().is_none());

            let expected = if choice == ConflictChoice::KeepLocal {
                4
            } else {
                9
            };
            game.assert_progress_survives_save(expected);
            assert_eq!(game.level_on("side"), expected);
            assert_eq!(game.level_on("cloud/side"), expected);
            assert_eq!(game.level_on("main"), 2, "{choice:?}");
            assert_eq!(game.level_on("cloud/main"), 1, "{choice:?}");

            assert!(game.backup_of("main").is_none());
            let backup = game.backup_of("side").map(|name| game.level_on(&name));
            let expected = (choice == ConflictChoice::KeepBoth).then_some(4);
            assert_eq!(backup, expected, "{choice:?}");
        }
    }

    /// The files of the timeline being played don't change, so a reload would
    /// only throw away what is not saved yet.
    #[test]
    fn a_choice_about_another_timeline_does_not_touch_the_running_game() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.switch("main");
            game.start_pull(&mut cloud);
            assert!(game.poll(&mut cloud, &mut None));

            game.set_progress(5);
            game.state.character_level = 42;
            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            assert_eq!(game.state.character_level, 42);
            game.assert_progress_survives_save(5);
            assert_eq!(game.level_on("main"), 5);

            let expected = if choice == ConflictChoice::KeepLocal {
                3
            } else {
                9
            };
            game.switch("side");
            game.assert_progress(expected);
        }
    }

    #[test]
    fn a_second_conflict_is_asked_about_before_the_cloud_counts_as_linked() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.switch("main");
            game.play_elsewhere(8);
            game.set_progress(6);
            game.open_vault();
            game.start_pull(&mut cloud);
            game.snapshot();
            assert!(game.poll(&mut cloud, &mut None));
            let first = game.asked_about().expect("a conflict").to_string();
            let second = if first == "main" { "side" } else { "main" };

            game.resolve(choice, &first, &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::OutOfSync), "{choice:?}");
            assert_eq!(game.asked_about(), Some(second), "{choice:?}");

            game.resolve(choice, second, &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            assert_eq!(game.asked_about(), None);
            for (branch, here, elsewhere) in [("main", 6, 8), ("side", 3, 9)] {
                let kept = choice == ConflictChoice::KeepLocal;
                let expected = if kept { here } else { elsewhere };
                assert_eq!(game.level_on(branch), expected, "{choice:?} {branch}");
            }
            game.assert_progress_survives_save(game.level_on("main"));
        }
    }

    /// The game uploads each snapshot, also while the dialog is open.
    #[test]
    fn a_choice_made_during_an_upload_is_asked_again() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.open_vault();
            cloud.status = CloudStatus::Syncing;
            cloud.op_in_flight = true;
            cloud.tx.send(CloudOpResult::Pushed).unwrap();

            // The upload finishes right after the key press.
            game.resolve(choice, "side", &mut cloud);
            assert_eq!(game.asked_about(), Some("side"), "{choice:?}");
            assert_eq!(game.level_on("side"), 3);
            assert_eq!(game.level_on("cloud/side"), 9);

            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            assert_eq!(game.asked_about(), None);
        }
    }

    /// The conflict stopped the pull before it reached the other timelines.
    #[test]
    fn settling_a_conflict_finishes_the_pull_it_interrupted() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.switch("main");
            game.play_elsewhere(8);
            // Not `switch`: that would snapshot `main`, and make it conflict.
            game.repo.switch_timeline("side").unwrap();
            game.set_progress(3);
            assert_eq!(game.level_on("main"), 2);

            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            assert_eq!(game.level_on("main"), 8, "{choice:?}");
        }
    }

    /// Going on with the pull must not replace progress the player was never
    /// asked about.
    #[test]
    fn settling_a_conflict_asks_before_it_replaces_the_timeline_being_played() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            game.switch("main");
            game.play_elsewhere(8);
            game.set_progress(6);
            game.open_vault();

            game.resolve(choice, "side", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::OutOfSync), "{choice:?}");
            assert_eq!(game.asked_about(), Some("main"), "{choice:?}");
            game.assert_progress_survives_save(6);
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
