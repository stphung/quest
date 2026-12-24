//! Shared helpers for cloud sync operations to avoid duplication
//! between the game loop (main.rs) and character screens.

use super::cloud_sync::CloudActionResult;
use crate::history::cloud::CloudOpResult;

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
    use crate::history::cloud::{self, CloudConfig, CloudStatus, PullOutcome};
    use crate::history::{HistoryRepo, SaveEvent};
    use crate::input::{GameOverlay, InputResult};
    use crate::loom::LoomState;
    use crate::main_helpers::cloud_sync::{
        apply_cloud_resolve, dispatch_cloud_action, poll_cloud_result, CloudSyncState,
    };
    use crate::main_helpers::input_routing::{dispatch_time_vault_action, TimeVaultAction};
    use crate::main_helpers::persistence::{commit_save, save_files, spawn_background_save};
    use chrono::Utc;
    use std::collections::BTreeMap;
    use std::thread::JoinHandle;

    /// A repository in a temp folder that stands in for the one on GitHub.
    fn empty_cloud() -> (tempfile::TempDir, CloudConfig) {
        let remote = tempfile::tempdir().unwrap();
        git2::Repository::init_bare(remote.path()).unwrap();
        let config = CloudConfig {
            token: "token".to_string(),
            username: "user".to_string(),
            repo_url: remote.path().to_str().unwrap().to_string(),
        };
        (remote, config)
    }

    /// A cloud with the saves of another computer: a hero, account progress
    /// `n`, and a second timeline, "past".
    fn cloud_from_another_computer(n: u8) -> (tempfile::TempDir, CloudConfig) {
        let (remote, config) = empty_cloud();
        let mut other = Game::new();
        // Each computer makes its own first snapshot. Two made in the same
        // second are the same commit, which hides #857.
        let long_ago = git2::Time::new(1_600_000_000, 0);
        let long_ago = git2::Signature::new("Quest", "quest@localhost", &long_ago).unwrap();
        let long_ago = Some(&long_ago);
        let git = other.git();
        let first = git.head().unwrap().peel_to_commit().unwrap();
        first
            .amend(Some("HEAD"), long_ago, long_ago, None, None, None)
            .unwrap();

        other.set_progress(n);
        let id = other.snapshot();
        other.repo.fork_timeline("past", &id).unwrap();
        other.repo.switch_timeline("main").unwrap();
        cloud::link_and_restore(other.dir.path(), &config).unwrap();
        cloud::push_all_branches(other.dir.path(), "token").unwrap();
        (remote, config)
    }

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

        /// Link the vault to a cloud where another machine has reached
        /// `ahead`. This machine still has the snapshot from before that, and
        /// goes on playing from it. The cloud is a repository in a temp folder.
        fn link_cloud(&mut self, ahead: u8) -> (tempfile::TempDir, CloudSyncState) {
            let quest_dir = self.dir.path().to_path_buf();
            let (remote, config) = empty_cloud();
            let repo = self.git();
            repo.remote(cloud::REMOTE_NAME, &config.repo_url).unwrap();
            cloud::save_config(&quest_dir, &config).unwrap();

            let base = repo.head().unwrap().target().unwrap();
            self.set_progress(ahead);
            self.snapshot();
            cloud::force_push_branch(&quest_dir, "main", "token").unwrap();
            let base = repo.find_commit(base).unwrap();
            repo.reset(base.as_object(), git2::ResetType::Hard, None)
                .unwrap();
            (remote, CloudSyncState::new(&quest_dir))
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
                &mut GameOverlay::None,
                self.dir.path(),
                &self.manager,
                &self.state.character_name,
                &self.enhancement,
                autosave,
            );
            self.apply(action.expect("a cloud operation should have finished"))
        }

        fn resolve(&mut self, choice: InputResult, cloud: &mut CloudSyncState) -> bool {
            let action = apply_cloud_resolve(
                &choice,
                cloud,
                &mut GameOverlay::None,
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
            self.apply(action.expect("the choice should be handled"))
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

        fn backup_branch(&self) -> Option<String> {
            let branches = self.repo.list_branches().unwrap();
            let mut names = branches.into_iter().map(|branch| branch.name);
            names.find(|name| name.starts_with("backup-main-"))
        }

        fn git(&self) -> git2::Repository {
            git2::Repository::open(self.dir.path()).unwrap()
        }

        /// Enter a token in the restore prompt, then do what the start screen
        /// does when that finishes. Returns whether it reports a conflict.
        fn restore_from_cloud(&mut self, config: &CloudConfig) -> bool {
            cloud::link_and_restore(self.dir.path(), config).unwrap();
            let conflict = cloud::check_divergence(self.dir.path()).unwrap();
            self.reload();
            conflict.is_some()
        }

        fn heroes(&self) -> Vec<String> {
            let heroes = self.manager.list_characters().unwrap();
            heroes.into_iter().map(|hero| hero.character_name).collect()
        }

        /// Every file on disk, and where every timeline points.
        fn everything_local(&self) -> BTreeMap<String, Vec<u8>> {
            let files = std::fs::read_dir(self.dir.path()).unwrap();
            let files = files.map(|file| file.unwrap());
            let files = files.filter(|file| file.file_type().unwrap().is_file());
            let mut all: BTreeMap<_, _> = files
                .map(|file| {
                    let name = file.file_name().into_string().unwrap();
                    (name, std::fs::read(file.path()).unwrap())
                })
                .collect();
            all.remove(".cloud.json");
            let git = self.git();
            for branch in git.branches(Some(git2::BranchType::Local)).unwrap() {
                let reference = branch.unwrap().0.into_reference();
                let tip = reference.target().unwrap().as_bytes().to_vec();
                all.insert(reference.name().unwrap().to_string(), tip);
            }
            all
        }

        /// Give every account system recognisable progress.
        fn set_progress(&mut self, n: u8) {
            self.haven.discovered = true;
            self.achievements.total_kills = n as u64;
            self.enhancement.discovered = true;
            self.enhancement.levels = [n; 7];
            self.deep.persistent.discovered = true;
            self.deep.persistent.deepest_layer_reached = n as u32;
            self.loom.persistent.discovered = true;
            self.loom.persistent.active_pattern = n as usize;
        }

        fn assert_progress(&self, n: u8) {
            assert!(self.haven.discovered);
            assert_eq!(self.achievements.total_kills, n as u64);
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
        let (_remote, mut cloud) = game.link_cloud(9);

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
        let (_remote, mut cloud) = game.link_cloud(9);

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
        let (_remote, mut cloud) = game.link_cloud(9);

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
        let (_remote, mut cloud) = game.link_cloud(9);
        game.set_progress(2);
        game.snapshot();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));

        game.set_progress(7);
        game.state.character_level = 42;
        assert!(game.resolve(InputResult::ResolveKeepBoth, &mut cloud));
        assert!(matches!(cloud.status, CloudStatus::Linked));
        game.assert_progress_survives_save(9);
        assert_ne!(game.state.character_level, 42);

        let branch_name = game.backup_branch().expect("a backup timeline");
        game.vault(InputResult::SwitchSaveBranch { branch_name }, 1_000);
        game.assert_progress_survives_save(7);
        assert_eq!(game.state.character_level, 42);
    }

    #[test]
    fn keep_both_leaves_the_game_alone_when_it_cannot_finish() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let mut cloud = CloudSyncState::new(game.dir.path());

        // Nothing was ever downloaded, so there is no cloud version to take.
        game.set_progress(7);
        assert!(game.resolve(InputResult::ResolveKeepBoth, &mut cloud));
        assert!(matches!(cloud.status, CloudStatus::Error(_)));
        game.assert_progress_survives_save(7);
    }

    /// #857: this was reported as a conflict, with no heroes to play.
    #[test]
    fn a_new_computer_takes_the_saves_from_the_cloud() {
        let (_remote, config) = cloud_from_another_computer(9);
        let mut game = Game::new();
        let first = game.git().head().unwrap().target().unwrap();
        assert!(!game.restore_from_cloud(&config), "nothing to lose here");

        let git = game.git();
        let cloud_main = git.refname_to_id("refs/remotes/cloud/main").unwrap();
        assert!(
            git.merge_base(first, cloud_main).is_err(),
            "the test needs two separate first snapshots"
        );
        assert_eq!(game.heroes(), ["My Hero"]);
        assert_eq!(game.repo.list_branches().unwrap().len(), 2);
        game.assert_progress_survives_save(9);

        // The next snapshot continues the cloud's timeline, without the token.
        game.snapshot();
        let head = git.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(
            git.graph_ahead_behind(head.id(), cloud_main).unwrap(),
            (1, 0)
        );
        assert!(head.tree().unwrap().get_name(".cloud.json").is_none());
        assert!(cloud::load_config(game.dir.path()).is_some());
    }

    /// A computer that hit #857 is linked and still empty. The next pull, on
    /// launch, brings the saves in.
    #[test]
    fn an_empty_computer_that_is_already_linked_takes_the_saves_on_the_next_pull() {
        let (_remote, config) = cloud_from_another_computer(9);
        let mut game = Game::new();
        let git = game.git();
        git.remote(cloud::REMOTE_NAME, &config.repo_url).unwrap();
        cloud::save_config(game.dir.path(), &config).unwrap();
        cloud::fetch_all(game.dir.path(), "token").unwrap();

        let pull = || cloud::apply_fetched(game.dir.path()).unwrap();
        assert!(matches!(pull(), PullOutcome::Pulled));
        assert!(matches!(pull(), PullOutcome::UpToDate));
        assert_eq!(game.heroes(), ["My Hero"]);
        game.reload();
        game.assert_progress(9);
    }

    /// The restore prompt shows whenever there are no heroes, so it can show
    /// on a computer that still has something to lose.
    #[test]
    fn a_restore_never_replaces_anything_made_on_this_computer() {
        fn write(game: &Game, name: &str) {
            std::fs::write(game.dir.path().join(name), "{}").unwrap();
        }
        fn commit(game: &Game) {
            game.repo.commit_raw("snapshot").unwrap();
        }
        type Setup = fn(&mut Game);
        let cases: [(&str, Setup); 13] = [
            ("the last hero was deleted, everything else kept", |game| {
                game.set_progress(4);
                game.snapshot();
                game.manager.delete_character("my_hero.json").unwrap();
            }),
            ("a hero that is only in an earlier snapshot", |game| {
                game.manager.save_character(&game.state).unwrap();
                commit(game);
                game.manager.delete_character("my_hero.json").unwrap();
                commit(game);
            }),
            ("a hero in no snapshot", |game| {
                game.manager.save_character(&game.state).unwrap();
            }),
            ("achievements in no snapshot", |game| {
                game.achievements.unlock(AchievementId::SlayerI, None);
                crate::achievements::save_achievements(&game.achievements).unwrap();
            }),
            ("Haven in no snapshot", |game| write(game, "haven.json")),
            ("Soulforge", |game| write(game, "enhancement.json")),
            ("the Deep", |game| write(game, "deep.json")),
            ("the Loom", |game| write(game, "loom.json")),
            ("a file the game doesn't know", |game| write(game, "notes")),
            ("a file git ignores", |game| {
                let exclude = game.dir.path().join(".git/info/exclude");
                std::fs::write(exclude, "old_hero").unwrap();
                write(game, "old_hero");
                game.repo.commit_raw("git sees no change").unwrap_err();
            }),
            ("another timeline", |game| {
                let first = game.repo.list_commits("main").unwrap()[0].id.clone();
                game.repo.fork_timeline("run_2", &first).unwrap();
                game.manager.save_character(&game.state).unwrap();
                commit(game);
                game.repo.switch_timeline("main").unwrap();
            }),
            ("an old snapshot checked out by hand", |game| {
                let git = game.git();
                let first = git.head().unwrap().target().unwrap();
                game.manager.save_character(&game.state).unwrap();
                commit(game);
                git.set_head_detached(first).unwrap();
                game.manager.delete_character("my_hero.json").unwrap();
            }),
            ("another timeline in use", |game| {
                let first = game.repo.list_commits("main").unwrap()[0].id.clone();
                game.repo.fork_timeline("run_2", &first).unwrap();
            }),
        ];
        let (_remote, config) = cloud_from_another_computer(9);
        for (what, setup) in cases {
            let mut game = Game::new();
            setup(&mut game);
            let before = game.everything_local();

            assert!(game.restore_from_cloud(&config), "{what}: not a conflict");
            // The next launch pulls again.
            let pulled = cloud::apply_fetched(game.dir.path()).unwrap();
            assert!(matches!(pulled, PullOutcome::Diverged(_)), "{what}");

            let mut after = game.everything_local();
            // The cloud's other timeline comes in beside the local ones.
            assert!(after.remove("refs/heads/past").is_some(), "{what}");
            assert_eq!(after, before, "{what}: changed by the restore");
        }
    }

    /// The first snapshot holds whatever was on disk before the vault existed.
    #[test]
    fn a_restore_keeps_saves_that_are_only_in_the_first_snapshot() {
        let (_remote, config) = cloud_from_another_computer(9);
        let mut game = Game::new();
        let haven = game.dir.path().join("haven.json");
        std::fs::write(&haven, "{}").unwrap();
        std::fs::remove_dir_all(game.dir.path().join(".git")).unwrap();
        game.repo = HistoryRepo::init(game.dir.path()).unwrap();
        std::fs::remove_file(&haven).unwrap();

        let before = game.everything_local();
        assert!(game.restore_from_cloud(&config));
        assert_eq!(game.git().head().unwrap().shorthand(), Ok("main"));
        assert_eq!(
            game.everything_local()["refs/heads/main"],
            before["refs/heads/main"]
        );
    }

    /// Linking still works, and the saves made here are the first in the cloud.
    #[test]
    fn restoring_from_an_empty_cloud_links_and_changes_nothing() {
        let (_remote, config) = empty_cloud();
        let mut game = Game::new();
        let before = game.everything_local();
        assert!(!game.restore_from_cloud(&config));
        assert_eq!(game.everything_local(), before);
        assert!(cloud::load_config(game.dir.path()).is_some());

        // Pushing an unplayed vault and pulling it back is not news.
        cloud::push_all_branches(game.dir.path(), "token").unwrap();
        cloud::fetch_all(game.dir.path(), "token").unwrap();
        let pulled = cloud::apply_fetched(game.dir.path()).unwrap();
        assert!(matches!(pulled, PullOutcome::UpToDate));

        game.set_progress(3);
        game.snapshot();
        cloud::push_all_branches(game.dir.path(), "token").unwrap();
        drop(game);
        let mut another = Game::new();
        assert!(!another.restore_from_cloud(&config));
        another.assert_progress(3);
    }

    /// `main` here stays as it is. The other timelines arrive, and the player
    /// can switch to one in the Time Vault.
    #[test]
    fn restoring_from_a_cloud_without_a_main_timeline_brings_the_others() {
        let (remote, config) = cloud_from_another_computer(9);
        let cloud_repo = git2::Repository::open(remote.path()).unwrap();
        let mut main = cloud_repo.find_reference("refs/heads/main").unwrap();
        main.delete().unwrap();

        let mut game = Game::new();
        let before = game.everything_local();
        assert!(!game.restore_from_cloud(&config));
        let mut after = game.everything_local();
        assert!(after.remove("refs/heads/past").is_some());
        assert_eq!(after, before);

        game.repo.switch_timeline("past").unwrap();
        assert_eq!(game.heroes(), ["My Hero"]);
        game.reload();
        game.assert_progress(9);
    }

    /// The player can type any repo name. Files from one that holds no saves
    /// must not land in the save folder: without the ignore rule, the next
    /// snapshot would hold the token.
    #[test]
    fn restoring_from_a_repo_without_saves_changes_nothing() {
        let (remote, config) = empty_cloud();
        let cloud_repo = git2::Repository::open(remote.path()).unwrap();
        let readme = cloud_repo.blob(b"# My website").unwrap();
        let mut tree = cloud_repo.treebuilder(None).unwrap();
        tree.insert("README.md", readme, 0o100644).unwrap();
        let tree = cloud_repo.find_tree(tree.write().unwrap()).unwrap();
        let author = git2::Signature::now("Player", "player@localhost").unwrap();
        let main = Some("refs/heads/main");
        cloud_repo
            .commit(main, &author, &author, "Initial commit", &tree, &[])
            .unwrap();

        let mut game = Game::new();
        let before = game.everything_local();
        assert!(game.restore_from_cloud(&config));
        assert_eq!(game.everything_local(), before);
    }

    /// A computer that already shares history with the cloud is only brought
    /// up to date, as before.
    #[test]
    fn linking_again_updates_a_computer_that_is_behind_and_keeps_one_that_is_ahead() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, cloud) = game.link_cloud(9);
        let config = cloud.config.unwrap();
        assert!(!game.restore_from_cloud(&config));
        game.assert_progress(9);

        game.set_progress(12);
        game.snapshot();
        assert!(!game.restore_from_cloud(&config));
        game.assert_progress_survives_save(12);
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
