//! Shared helpers for cloud sync operations to avoid duplication
//! between the game loop (main.rs) and character screens.

use super::cloud_sync::CloudActionResult;
use crate::history::cloud::{self, CloudConfig, CloudOpResult, CloudStatus, ConflictChoice};
use crate::history::{HistoryError, HistoryRepo};
use crate::stormglass::types::{ChronoSurgeState, ChronoSurgeSummary, ExchangeUiState};
use crate::ui::time_vault_scene::{BrowserMode, TimeVaultState};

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
    spawn_cloud_op(cloud_op_in_flight, tx, move || {
        let mut branches = Vec::new();
        let then = match cloud::push_all_branches(&dir, &tok, &mut branches) {
            Ok(()) => CloudOpResult::Pushed,
            Err(e) => CloudOpResult::Failed(e),
        };
        if branches.is_empty() {
            return then;
        }
        let then = Box::new(then);
        CloudOpResult::Replaced { branches, then }
    });
}

/// Spawn a background thread that downloads the cloud's branches.
///
/// The thread never touches the save files. It sends
/// [`CloudOpResult::Fetched`], and whoever receives that applies the pull with
/// [`finish_pull`] and reloads, with no save in between.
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

/// Spawn a background thread that validates a GitHub token and fetches the
/// list of repositories.
///
/// Callers must check `cloud_op_in_flight` before calling.
pub fn spawn_token_validation(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    token: String,
) {
    spawn_cloud_op(
        cloud_op_in_flight,
        tx,
        move || match cloud::github_get_username(&token) {
            Ok(username) => {
                let repos = cloud::github_list_repos(&token).unwrap_or_default();
                CloudOpResult::TokenValidated {
                    username,
                    token,
                    repos,
                }
            }
            Err(e) => CloudOpResult::Failed(e),
        },
    );
}

/// Spawn a background thread that links the saves to a GitHub repository.
///
/// Callers must check `cloud_op_in_flight` before calling.
pub fn spawn_cloud_link(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    quest_dir: &std::path::Path,
    token: String,
    repo_name: String,
    private: bool,
) {
    let dir = quest_dir.to_path_buf();
    spawn_cloud_op(cloud_op_in_flight, tx, move || {
        match cloud::link_github(&dir, &token, &repo_name, private) {
            Ok(config) => CloudOpResult::Linked(config),
            Err(e) => CloudOpResult::Failed(e),
        }
    });
}

/// Spawn a background thread that links an empty computer to the repository
/// that holds the player's saves, and downloads them.
///
/// Callers must check `cloud_op_in_flight` before calling.
pub fn spawn_cloud_restore(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    quest_dir: &std::path::Path,
    token: String,
    repo_name: String,
) {
    let dir = quest_dir.to_path_buf();
    spawn_cloud_op(cloud_op_in_flight, tx, move || {
        match cloud::link_and_pull(&dir, &token, &repo_name) {
            Ok(config) => CloudOpResult::Linked(config),
            Err(e) => CloudOpResult::Failed(e),
        }
    });
}

/// Spawn a background thread that replaces the token of a linked cloud.
///
/// Callers must check `cloud_op_in_flight` before calling.
pub fn spawn_token_update(
    cloud_op_in_flight: &mut bool,
    tx: &std::sync::mpsc::Sender<CloudOpResult>,
    quest_dir: &std::path::Path,
    token: String,
    config: CloudConfig,
) {
    let dir = quest_dir.to_path_buf();
    spawn_cloud_op(cloud_op_in_flight, tx, move || {
        match cloud::update_token(&dir, &token, &config) {
            Ok(new_config) => CloudOpResult::TokenUpdated(new_config),
            Err(e) if cloud::is_auth_error(&e) => {
                CloudOpResult::Failed("invalid token".to_string())
            }
            Err(e) => CloudOpResult::Failed(e),
        }
    });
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

/// Tell the player if an upload has replaced snapshots. Returns how the
/// operation ended.
pub fn report_replaced(
    result: CloudOpResult,
    repo: Option<&HistoryRepo>,
    browser: Option<&mut TimeVaultState>,
) -> CloudOpResult {
    let CloudOpResult::Replaced { branches, then } = result else {
        return result;
    };
    if let Some(repo) = repo {
        repo.add_news(cloud::replaced_note(&branches));
        if let Some(browser) = browser {
            browser.news = repo.take_news();
            refresh_after_sync(repo, browser);
        }
    }
    *then
}

/// Bring what was downloaded into the local timelines and show the result: the
/// new status, and the conflict dialog if a timeline has diverged.
///
/// `snapshot` must put the current progress into a snapshot. It is called only
/// if the pull would replace the save files. If they held anything new, that
/// makes the timeline a conflict, and the player is asked instead of losing it
/// (#861). If it fails, nothing is replaced.
///
/// Returns whether the save files were replaced. The rules of
/// `history::cloud::apply_fetched()` apply: call this from the thread that
/// saves, and reload before the next save.
#[must_use]
pub fn finish_pull(
    quest_dir: &std::path::Path,
    snapshot: impl FnOnce() -> Result<(), HistoryError>,
    status: &mut CloudStatus,
    browser: Option<&mut TimeVaultState>,
) -> bool {
    let ready = match cloud::would_replace_saves(quest_dir) {
        Ok(true) => snapshot().map_err(|e| format!("Failed to back up: {e}")),
        Ok(false) => Ok(()),
        Err(msg) => Err(msg),
    };
    if let Err(msg) = ready {
        *status = CloudStatus::Error(msg);
        return false;
    }
    apply_pull(quest_dir, status, browser)
}

/// [`finish_pull`] for when the current progress is in a snapshot already.
fn apply_pull(
    quest_dir: &std::path::Path,
    status: &mut CloudStatus,
    browser: Option<&mut TimeVaultState>,
) -> bool {
    let outcome = match cloud::apply_fetched(quest_dir) {
        Ok(outcome) => outcome,
        Err(msg) => {
            *status = CloudStatus::Error(msg);
            return false;
        }
    };
    *status = match outcome.conflict {
        None => {
            if let Some(browser) = browser {
                browser.conflict_settled();
            }
            CloudStatus::Linked
        }
        Some(divergence) => {
            if let Some(browser) = browser {
                browser.ask_about(divergence);
            }
            CloudStatus::OutOfSync
        }
    };
    outcome.replaced
}

/// What the Time Vault says when a restore, a fork, a switch, or a deletion
/// failed.
pub fn vault_error(error: &HistoryError) -> String {
    format!("That failed. {}", error.explain())
}

/// The status after an upload. It leaves out timelines that conflict, and those
/// that are newer in the cloud because loading them failed.
pub fn status_after_upload(quest_dir: &std::path::Path) -> CloudStatus {
    match cloud::is_behind_cloud(quest_dir) {
        Ok(false) => CloudStatus::Linked,
        Ok(true) => CloudStatus::OutOfSync,
        Err(msg) => CloudStatus::Error(msg),
    }
}

/// Open the Time Vault at the timeline being played. Asks about a conflict that
/// is not settled yet.
pub fn open_vault(
    repo: &HistoryRepo,
    quest_dir: &std::path::Path,
    config: Option<&CloudConfig>,
    status: &CloudStatus,
    username: Option<&String>,
) -> Option<TimeVaultState> {
    let branches = repo.list_branches().ok()?;
    let commits = branches
        .first()
        .and_then(|branch| repo.list_commits(&branch.name).ok())
        .unwrap_or_default();
    let mut browser = TimeVaultState::new(branches, commits);
    browser.news = repo.take_news();
    browser.snapshot_error = repo.snapshot_error();
    browser.cloud_status = status.clone();
    browser.cloud_username = username.cloned();
    browser.cloud_current_repo = config.map(|c| cloud::repo_name_from_url(&c.repo_url));
    // Whatever the status: a failed upload replaces "out of sync".
    if config.is_some() {
        ask_about_conflict(quest_dir, &mut browser);
    }
    Some(browser)
}

/// Ask the player about a conflict that is not settled yet, if there is one.
///
/// Reads the timelines again, so the question shows them as they are now.
pub fn ask_about_conflict(quest_dir: &std::path::Path, browser: &mut TimeVaultState) {
    if let Ok(Some(divergence)) = cloud::check_divergence(quest_dir) {
        browser.ask_about(divergence);
    }
}

/// Ask about a conflict that had to wait for another dialog to close. Call this
/// every frame while the vault is open.
pub fn ask_about_waiting_conflict(quest_dir: &std::path::Path, browser: &mut TimeVaultState) {
    if browser.conflict_waiting && browser.mode == BrowserMode::Browse {
        browser.conflict_waiting = false;
        ask_about_conflict(quest_dir, browser);
    }
}

/// Refresh the Time Vault browser's branch and commit lists after an operation
/// on the history. The browser selects the branch `select_branch`, if any, and
/// otherwise keeps its selection within the list.
pub fn refresh_vault_browser(
    repo: &HistoryRepo,
    browser: &mut TimeVaultState,
    select_branch: Option<&str>,
) {
    if let Ok(branches) = repo.list_branches() {
        if let Some(name) = select_branch {
            // The sort order may have changed.
            browser.selected_branch = branches.iter().position(|b| b.name == name).unwrap_or(0);
        }
        browser.branches = branches;
        if browser.selected_branch >= browser.branches.len() {
            browser.selected_branch = browser.branches.len().saturating_sub(1);
        }
        if let Some(b) = browser.branches.get(browser.selected_branch) {
            browser.commits = repo.list_commits(&b.name).unwrap_or_default();
            browser.selected_commit = 0;
        }
    }
}

/// Show the timelines as a cloud operation left them.
///
/// Keeps the selection, because the player may be about to use it. Does nothing
/// while a dialog is open that acts on the selection.
pub fn refresh_after_sync(repo: &HistoryRepo, browser: &mut TimeVaultState) {
    if !matches!(
        browser.mode,
        BrowserMode::Browse | BrowserMode::DivergenceResolution
    ) {
        return;
    }
    let Ok(branches) = repo.list_branches() else {
        return;
    };
    let branch = browser.selected_branch_name().map(str::to_string);
    let commit = browser.selected_commit_id().map(str::to_string);
    let position = branches
        .iter()
        .position(|b| Some(&b.name) == branch.as_ref());
    browser.selected_branch = position.unwrap_or(0);
    browser.branches = branches;
    browser.commits = browser
        .selected_branch_name()
        .and_then(|name| repo.list_commits(name).ok())
        .unwrap_or_default();
    let position = browser
        .commits
        .iter()
        .position(|c| Some(&c.id) == commit.as_ref());
    browser.selected_commit = position.unwrap_or(0);
}

/// Settle a conflict on `branch_name` the way the player chose, then go on with
/// the pull it interrupted. That asks about the next conflict, if there is one.
///
/// While another cloud operation runs, for example the upload of a snapshot,
/// this only asks again. Otherwise the choice would be lost without a word. If
/// the timeline doesn't conflict any more, this only goes on with the pull.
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
        if let Some(browser) = browser {
            ask_about_conflict(quest_dir, browser);
        }
        return false;
    }
    // The question may be out of date. Answering it must not discard anything.
    match cloud::has_diverged(quest_dir, branch_name) {
        Ok(true) => {}
        Ok(false) => return apply_pull(quest_dir, status, browser),
        Err(msg) => {
            *status = CloudStatus::Error(msg);
            return false;
        }
    }
    let replaced = match choice {
        ConflictChoice::KeepLocal => {
            *status = CloudStatus::Syncing;
            let dir = quest_dir.to_path_buf();
            let (branch, tok) = (branch_name.to_string(), token.to_string());
            spawn_cloud_op(cloud_op_in_flight, tx, move || {
                match cloud::keep_local(&dir, &branch, &tok) {
                    Ok(pushed) => CloudOpResult::LocalKept { pushed },
                    Err(e) => CloudOpResult::Failed(e),
                }
            });
            return false;
        }
        // The version the player was shown. The cloud may have another one by
        // now, but the next pull brings that, or asks.
        ConflictChoice::UseCloud => cloud::reset_to_remote(quest_dir, branch_name),
        ConflictChoice::KeepBoth => cloud::backup_and_reset(quest_dir, branch_name),
    };
    match replaced {
        Ok(replaced) => apply_pull(quest_dir, status, browser) || replaced,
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
/// - Restarts the clocks of the Loom, the WR→PR conversion and the Power Cores
///   at `now`. An older snapshot carries older times, which would otherwise pay
///   out as offline progress. Zero means that the conversion or a core has not
///   started, and is left alone.
/// - Drops what the replaced hero bought with Stormglass, because the new hero
///   didn't pay for it (#864): closes the Exchange with any roll in it, stops a
///   Chrono Surge, and closes the summary of one that just ended.
///
/// Not used on the start screen, where loading a character applies offline
/// progress normally.
pub fn finish_in_game_reload(
    state: &mut crate::core::game_state::GameState,
    deep: &mut crate::deep::DeepState,
    loom: &mut crate::loom::LoomState,
    exchange_ui: &mut ExchangeUiState,
    chrono_surge: &mut Option<ChronoSurgeState>,
    chrono_summary: &mut Option<ChronoSurgeSummary>,
    now: i64,
) {
    exchange_ui.close();
    *chrono_surge = None;
    *chrono_summary = None;
    state.derived_stats_dirty = true;
    crate::loom::restart_at(loom, now);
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
    exchange_ui: &mut ExchangeUiState,
    chrono_surge: &mut Option<ChronoSurgeState>,
    chrono_summary: &mut Option<ChronoSurgeSummary>,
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
    finish_in_game_reload(
        state,
        deep,
        loom,
        exchange_ui,
        chrono_surge,
        chrono_summary,
        now,
    );
    state.last_save_time = now;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::{AchievementId, Achievements};
    use crate::character::manager::CharacterManager;
    use crate::core::clock::{self, SignedDuration, UtcTime};
    use crate::core::game_state::GameState;
    use crate::core::paths::test_support::QuestDirGuard;
    use crate::deep::DeepState;
    use crate::enhancement::EnhancementProgress;
    use crate::fixtures;
    use crate::haven::Haven;
    use crate::history::{HistoryError, SaveEvent};
    use crate::input::harness::InputHarness;
    use crate::input::{check_sigil_animation_timeout, GameOverlay, InputResult};
    use crate::loom::LoomState;
    use crate::main_helpers::chrono_surge::run_chrono_surge_batch;
    use crate::main_helpers::cloud_sync::{
        apply_cloud_resolve, dispatch_cloud_action, poll_cloud_result, CloudSyncState,
    };
    use crate::main_helpers::input_routing::{
        dispatch_chrono_surge, dispatch_time_vault_action, TimeVaultAction,
    };
    use crate::main_helpers::persistence::{
        commit_save, save_files, snapshot_current, snapshot_files, spawn_background_save,
    };
    use crate::stormglass::sigils::ETCH_COST;
    use crate::stormglass::types::{ExchangePhase, CHRONO_SURGE_OPTIONS, INVOKE_TRIAL_COST};
    use crate::ui::clock::freeze_at_millis;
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
        cloud::link_and_fetch(other.dir.path(), &config).unwrap();
        cloud::push_all_branches(other.dir.path(), "token", &mut vec![]).unwrap();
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
        overlay: GameOverlay,
        exchange_ui: ExchangeUiState,
        chrono_surge: Option<ChronoSurgeState>,
        chrono_summary: Option<ChronoSurgeSummary>,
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
                exchange_ui: ExchangeUiState::new(),
                chrono_surge: None,
                chrono_summary: None,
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
            finish_in_game_reload(
                &mut self.state,
                &mut self.deep,
                &mut self.loom,
                &mut self.exchange_ui,
                &mut self.chrono_surge,
                &mut self.chrono_summary,
                now,
            );
        }

        /// Without a cloud: the game uploads every snapshot in the background,
        /// and the test could not tell when that is done.
        fn dispatch(&mut self, action: InputResult) -> TimeVaultAction {
            let mut cloud = CloudSyncState::new(self.dir.path());
            cloud.config = None;
            self.dispatch_linked(action, &mut cloud)
        }

        fn dispatch_linked(
            &mut self,
            action: InputResult,
            cloud: &mut CloudSyncState,
        ) -> TimeVaultAction {
            dispatch_time_vault_action(
                &action,
                &self.state,
                &mut self.overlay,
                Some(&self.repo),
                cloud,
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
            let (remote, config) = empty_cloud();
            let repo = self.git();
            repo.remote(cloud::REMOTE_NAME, &config.repo_url).unwrap();
            cloud::save_config(quest_dir, &config).unwrap();
            cloud::force_push_branch(quest_dir, "main", "token").unwrap();
            (remote, CloudSyncState::new(quest_dir))
        }

        /// Another machine plays the active timeline on from this machine's
        /// last snapshot, and pushes the result.
        fn play_elsewhere(&mut self, progress: u8) {
            let repo = self.git();
            let head = repo.head().unwrap();
            let base = head.peel_to_commit().unwrap();
            self.set_progress(progress);
            self.snapshot();
            let branch = head.shorthand().unwrap();
            cloud::force_push_branch(self.dir.path(), branch, "token").unwrap();
            repo.reset(base.as_object(), git2::ResetType::Hard, None)
                .unwrap();
        }

        /// The same, but this machine has not downloaded it yet.
        fn play_elsewhere_unseen(&mut self, progress: u8) {
            let repo = self.git();
            let head = repo.head().unwrap();
            let downloaded = format!(
                "refs/remotes/{}/{}",
                cloud::REMOTE_NAME,
                head.shorthand().unwrap()
            );
            let seen = repo.refname_to_id(&downloaded).unwrap();
            self.play_elsewhere(progress);
            repo.reference(&downloaded, seen, true, "test").unwrap();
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
        /// the cloud's `main`, as downloaded last.
        fn level_on(&self, branch: &str) -> u8 {
            level_in(self.dir.path(), branch)
        }

        fn open_vault(&mut self) {
            self.dispatch(InputResult::OpenTimeVault);
        }

        fn browser(&mut self) -> &mut TimeVaultState {
            match &mut self.overlay {
                GameOverlay::TimeVault { browser } => browser,
                _ => panic!("the vault should be open"),
            }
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
            autosave: &mut Option<JoinHandle<bool>>,
        ) -> bool {
            let action = self.poll_frame(cloud, autosave);
            self.apply(action.expect("a cloud operation should have finished"))
        }

        /// One frame of the main loop, whether or not something finished.
        fn poll_frame(
            &mut self,
            cloud: &mut CloudSyncState,
            autosave: &mut Option<JoinHandle<bool>>,
        ) -> Option<CloudActionResult> {
            poll_cloud_result(
                cloud,
                &mut self.overlay,
                self.dir.path(),
                &self.manager,
                &self.state.character_name,
                &self.enhancement,
                autosave,
                Some(&self.repo),
                || {
                    snapshot_current(
                        &self.manager,
                        &self.state,
                        &self.achievements,
                        &self.haven,
                        &self.enhancement,
                        &self.deep,
                        &self.loom,
                        &self.repo,
                    )
                },
            )
        }

        /// Settle a conflict, waiting for the upload if there is one. The game
        /// must go on. Returns whether it was reloaded.
        fn resolve(
            &mut self,
            choice: ConflictChoice,
            branch: &str,
            cloud: &mut CloudSyncState,
        ) -> bool {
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
            let action = action.expect("the choice should be handled");
            let mut reloaded = action.account_state_reloaded;
            assert!(self.apply(action));
            if cloud.op_in_flight {
                let result = cloud.rx.recv().unwrap();
                cloud.tx.send(result).unwrap();
                let action = self.poll_frame(cloud, &mut None).unwrap();
                reloaded |= action.account_state_reloaded;
                assert!(self.apply(action));
            }
            reloaded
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
                &mut self.exchange_ui,
                &mut self.chrono_surge,
                &mut self.chrono_summary,
                clock::now_secs(),
            )
        }

        /// Press keys in the running game, with the Exchange as it was left.
        fn press(&mut self, script: &str) -> InputResult {
            let mut h = InputHarness::new(self.state.clone());
            h.exchange_ui = self.exchange_ui.clone();
            let result = h.replay(script);
            self.state = h.state;
            self.exchange_ui = h.exchange_ui;
            result
        }

        /// Pay for the shortest Chrono Surge and run its first batch.
        fn start_surge(&mut self) {
            let result = self.press("g Down Enter Enter");
            self.chrono_surge = dispatch_chrono_surge(&result, &mut self.state);
            assert!(self.chrono_surge.is_some());
            self.state.chrono_surge_active = true;
            self.surge_frame();
        }

        /// What the main loop does with a surge in one frame, if one runs.
        fn surge_frame(&mut self) {
            let Some(surge) = &mut self.chrono_surge else {
                return;
            };
            let batch = run_chrono_surge_batch(
                surge,
                &mut self.state,
                &mut 0,
                &mut self.haven,
                &mut self.enhancement,
                &mut self.deep,
                &mut self.achievements,
                &mut self.loom,
                false,
            );
            if let Some((summary, _)) = batch.completed {
                self.state.chrono_surge_active = false;
                self.chrono_surge = None;
                self.chrono_summary = Some(summary);
            }
        }

        /// More frames than any surge takes.
        fn finish_surge(&mut self) {
            for _ in 0..200 {
                self.surge_frame();
            }
        }

        /// What a surge changes, or pays with.
        fn hero(&self) -> (u64, u32, u64, u64) {
            let hero = &self.state;
            (
                hero.stormglass,
                hero.character_level,
                hero.character_xp,
                hero.play_time_seconds,
            )
        }

        fn backup_of(&self, branch: &str) -> Option<String> {
            let branches = self.repo.list_branches().unwrap();
            let mut names = branches.into_iter().map(|branch| branch.name);
            names.find(|name| name.starts_with(&format!("backup-{branch}-")))
        }

        fn git(&self) -> git2::Repository {
            git2::Repository::open(self.dir.path()).unwrap()
        }

        /// Enter a token in the restore prompt, then do what the start screen
        /// does when that finishes. Returns whether it reports a conflict.
        fn restore_from_cloud(&mut self, config: &CloudConfig) -> bool {
            cloud::link_and_fetch(self.dir.path(), config).unwrap();
            let mut status = CloudStatus::Syncing;
            let snapshot = || snapshot_files(&self.manager, &self.repo);
            let _ = finish_pull(self.dir.path(), snapshot, &mut status, None);
            self.reload();
            assert!(!matches!(status, CloudStatus::Error(_)), "{status:?}");
            matches!(status, CloudStatus::OutOfSync)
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

    /// The Soulforge level in the last snapshot of a timeline in `repo`.
    fn level_in(repo: &std::path::Path, branch: &str) -> u8 {
        let repo = git2::Repository::open(repo).unwrap();
        let file = repo
            .revparse_single(&format!("{branch}:enhancement.json"))
            .unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(file.as_blob().unwrap().content()).unwrap();
        json["levels"][0].as_u64().unwrap() as u8
    }

    #[test]
    fn manual_cloud_push_snapshots_the_live_game_and_refuses_a_stale_upload() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (remote, mut cloud) = game.link_cloud();
        game.set_progress(4);
        game.open_vault();
        cloud.op_in_flight = true;
        game.dispatch_linked(InputResult::PushCloud, &mut cloud);
        assert_eq!(game.level_on("main"), 1);
        cloud.op_in_flight = false;
        assert!(matches!(
            game.dispatch_linked(InputResult::PushCloud, &mut cloud),
            TimeVaultAction::Handled
        ));
        assert!(cloud.op_in_flight);
        cloud
            .rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        assert_eq!(level_in(remote.path(), "main"), 4);
        cloud.op_in_flight = false;
        // A later file fails after some replacements. A restart must find
        // the old snapshot and the complete old account on both sides.
        game.set_progress(5);
        *crate::core::save_file::FAIL_RENAME.lock().unwrap() =
            Some(game.dir.path().join("deep.json"));
        game.dispatch_linked(InputResult::PushCloud, &mut cloud);
        assert!(!cloud.op_in_flight);
        assert_eq!(level_in(remote.path(), "main"), 4);
        assert_eq!(game.level_on("main"), 4);
        CharacterManager::new().unwrap();
        assert_eq!(crate::enhancement::load_enhancement().levels[0], 4);
        game.browser().error = None;
        // A file write failure is just as important as a Git failure.
        let hero = game.dir.path().join("my_hero.json");
        std::fs::remove_file(&hero).unwrap();
        std::fs::create_dir(&hero).unwrap();
        game.dispatch_linked(InputResult::PushCloud, &mut cloud);
        assert!(!cloud.op_in_flight);
        assert!(game
            .browser()
            .error
            .as_deref()
            .unwrap()
            .contains("Save failed"));
        assert_eq!(level_in(remote.path(), "main"), 4);
        std::fs::remove_dir(&hero).unwrap();
        game.browser().error = None;
        game.set_progress(6);
        std::fs::write(game.dir.path().join(".git/index.lock"), "").unwrap();
        game.dispatch_linked(InputResult::PushCloud, &mut cloud);
        assert!(!cloud.op_in_flight);
        assert!(game.browser().error.is_some());
        assert_eq!(level_in(remote.path(), "main"), 4);
    }

    /// Git replaces the files and only then notices the lock. The game took
    /// that for a pull without any news, and saved its old progress over the
    /// new files.
    #[test]
    fn nothing_changes_while_the_history_is_locked() {
        type Change = fn(&Game) -> Result<(), String>;
        let first = |game: &Game| game.repo.list_commits("main").unwrap()[0].id.clone();
        let pull: Change = |game| {
            let mut status = CloudStatus::Syncing;
            let snapshot = || snapshot_files(&game.manager, &game.repo);
            assert!(!finish_pull(game.dir.path(), snapshot, &mut status, None));
            match status {
                CloudStatus::Error(msg) => Err(msg),
                _ => Ok(()),
            }
        };
        let changes: [(&str, bool, Change); 6] = [
            ("pull", false, pull),
            ("use the cloud's", true, |game| {
                cloud::reset_to_remote(game.dir.path(), "main").map(drop)
            }),
            ("keep both", true, |game| {
                cloud::backup_and_reset(game.dir.path(), "main").map(drop)
            }),
            ("restore", false, |game| {
                let commits = game.repo.list_commits("main").unwrap();
                let restored = game.repo.restore_to(&commits.last().unwrap().id);
                restored.map_err(|e| e.to_string())
            }),
            ("fork", false, |game| {
                let commits = game.repo.list_commits("main").unwrap();
                let forked = game.repo.fork_timeline("new", &commits.last().unwrap().id);
                forked.map_err(|e| e.to_string())
            }),
            ("switch", false, |game| {
                let switched = game.repo.switch_timeline("old");
                switched.map_err(|e| e.to_string())
            }),
        ];
        for (what, conflict, change) in changes {
            let mut game = Game::new();
            game.repo.fork_timeline("old", &first(&game)).unwrap();
            game.repo.switch_timeline("main").unwrap();
            game.set_progress(1);
            game.snapshot();
            let (_remote, _cloud) = game.link_cloud();
            game.play_elsewhere(7);
            if conflict {
                game.set_progress(2);
                game.snapshot();
            }
            let before = game.everything_local();
            let lock = game.dir.path().join(".git/index.lock");
            std::fs::write(&lock, "").unwrap();
            let error = change(&game).unwrap_err();
            let shown = cloud::sanitize_cloud_error(&error);
            assert!(shown.contains("/.git/index.lock"), "{shown}");
            assert!(shown.contains("delete this file"), "{shown}");
            assert_eq!(game.everything_local(), before, "{what}");

            std::fs::remove_file(&lock).unwrap();
            if what == "pull" {
                let snapshot = || snapshot_files(&game.manager, &game.repo);
                let mut status = CloudStatus::Syncing;
                assert!(finish_pull(game.dir.path(), snapshot, &mut status, None));
            } else {
                change(&game).unwrap();
            }
            assert_ne!(game.everything_local(), before, "{what}");
        }
    }

    /// It used to happen without a word (#881).
    #[test]
    fn the_player_is_told_when_an_upload_replaced_the_snapshots() {
        for vault_open in [false, true] {
            for (then, linked) in [
                (CloudOpResult::Pushed, true),
                (CloudOpResult::Failed("no network".to_string()), false),
            ] {
                let mut game = Game::new();
                game.snapshot();
                let (_remote, mut cloud) = game.link_cloud();
                if vault_open {
                    game.open_vault();
                }
                cloud.op_in_flight = true;
                let result = CloudOpResult::Replaced {
                    branches: vec!["main".to_string(), "run_2".to_string()],
                    then: Box::new(then),
                };
                cloud.tx.send(result).unwrap();
                assert!(game.poll(&mut cloud, &mut None));
                assert_eq!(matches!(cloud.status, CloudStatus::Linked), linked);

                assert_eq!(game.repo.needs_attention(), !vault_open);
                if !vault_open {
                    game.open_vault();
                }
                let news = game.browser().news.clone().unwrap();
                assert!(news.contains("access token"), "{news}");
                assert!(news.ends_with("main, run_2"), "{news}");
                assert!(!game.repo.needs_attention(), "it was shown");
            }
        }
    }

    /// The hero used to start on old saves, which made `main` a conflict too,
    /// and `main` was never uploaded.
    #[test]
    fn a_conflict_on_one_timeline_does_not_hold_up_the_others() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (remote, _cloud) = game.link_cloud();
        // "alt" sorts before "main", which sorts before "side".
        for branch in ["alt", "side"] {
            game.fork(branch);
        }
        game.diverge(2, 3);
        game.switch("alt");
        game.play_elsewhere(4);
        game.switch("main");

        // Nothing is applied yet, so the cloud has a newer "alt".
        game.set_progress(5);
        game.snapshot();
        assert_eq!(
            cloud::push_all_branches(game.dir.path(), "token", &mut vec![]),
            Ok(())
        );
        let in_cloud = |branch| level_in(remote.path(), branch);
        assert_eq!(["alt", "main", "side"].map(in_cloud), [4, 5, 3]);

        game.play_elsewhere(6);
        let mut status = CloudStatus::Syncing;
        let snapshot = || snapshot_files(&game.manager, &game.repo);
        assert!(finish_pull(game.dir.path(), snapshot, &mut status, None));
        assert!(matches!(status, CloudStatus::OutOfSync));
        let here = |branch| level_in(game.dir.path(), branch);
        assert_eq!(["alt", "main", "side"].map(here), [4, 6, 2]);
        game.reload();
        game.assert_progress(6);
    }

    /// #861: only snapshots were compared, so the pull replaced this progress
    /// without a word. What the last save holds makes no difference.
    #[test]
    fn a_pull_asks_before_it_replaces_progress_in_no_snapshot() {
        for saved in [false, true] {
            let mut game = Game::new();
            game.set_progress(1);
            game.snapshot();
            let (_remote, mut cloud) = game.link_cloud();
            game.play_elsewhere(9);

            game.set_progress(4);
            game.state.character_level = 42;
            game.open_vault();
            game.start_pull(&mut cloud);
            if saved {
                game.save();
            }
            let action = game.poll_frame(&mut cloud, &mut None).unwrap();
            assert!(!action.account_state_reloaded, "the game goes on");
            assert!(game.apply(action));
            assert!(matches!(cloud.status, CloudStatus::OutOfSync));
            assert_eq!(game.asked_about(), Some("main"));
            let divergence = game.browser().cloud_divergence.as_ref().unwrap();
            assert_eq!(divergence.local[0].character_level, 42);
            game.assert_progress_survives_save(4);
            assert_eq!((game.level_on("main"), game.level_on("cloud/main")), (4, 9));

            game.resolve(ConflictChoice::UseCloud, "main", &mut cloud);
            assert!(matches!(cloud.status, CloudStatus::Linked));
            game.assert_progress_survives_save(9);
        }
    }

    /// A linked game whose hero has `stormglass` to spend and one empty sigil
    /// slot, in the last snapshot too.
    fn exchange_game(stormglass: u64) -> (Game, tempfile::TempDir, CloudSyncState) {
        let mut game = Game::new();
        game.state.stormglass_discovered = true;
        game.state.stormglass = stormglass;
        game.state.storm_sigils.slots_unlocked = 1;
        game.set_progress(1);
        game.snapshot();
        let (remote, cloud) = game.link_cloud();
        (game, remote, cloud)
    }

    const ETCH: &str = "g Down Down Enter Enter y";
    const INVOKE: &str = "g Enter y";

    /// Pay for a roll and let it end by itself: the choices are on screen.
    fn roll(game: &mut Game, script: &str) {
        game.press(script);
        assert_eq!(game.state.stormglass, 0, "{script} should be paid for");
        game.save();
        let later = clock::now_millis() + 60_000;
        let _clock = freeze_at_millis(later);
        check_sigil_animation_timeout(&mut game.exchange_ui);
        assert!(matches!(
            game.exchange_ui.phase,
            ExchangePhase::SigilPick | ExchangePhase::InvokeTrial
        ));
    }

    /// #864: the pull brings the Stormglass back, so what it paid for must go.
    /// The choices used to stay on screen, and picking one was free.
    #[test]
    fn a_pull_takes_back_what_the_exchange_was_paid_for() {
        for (cost, script) in [(ETCH_COST, ETCH), (INVOKE_TRIAL_COST, INVOKE)] {
            let (mut game, _remote, mut cloud) = exchange_game(cost);
            game.play_elsewhere(9);
            game.open_vault();
            game.start_pull(&mut cloud);
            roll(&mut game, script);

            assert!(game.poll(&mut cloud, &mut None));
            assert_eq!(game.asked_about(), Some("main"));
            assert!(game.exchange_ui.open, "still paid for: {script}");

            game.resolve(ConflictChoice::UseCloud, "main", &mut cloud);
            game.assert_progress(9);
            assert_eq!(game.state.stormglass, cost, "{script}");
            assert!(!game.exchange_ui.open, "{script}");

            game.press("Enter");
            assert!(game.state.storm_sigils.sigils[0].is_none(), "{script}");
            assert!(game.state.challenge_menu.challenges.is_empty(), "{script}");
        }
    }

    /// Nothing was replaced, so the roll is still paid for.
    #[test]
    fn a_pull_with_nothing_new_leaves_a_paid_roll_open() {
        for (cost, script) in [(ETCH_COST, ETCH), (INVOKE_TRIAL_COST, INVOKE)] {
            let (mut game, _remote, mut cloud) = exchange_game(cost);
            game.start_pull(&mut cloud);
            roll(&mut game, script);

            assert!(game.poll(&mut cloud, &mut None));
            assert!(matches!(cloud.status, CloudStatus::Linked));
            assert_eq!(game.state.stormglass, 0, "{script}");

            game.press("Enter");
            let etched = game.state.storm_sigils.sigils[0].is_some();
            let invoked = game.state.challenge_menu.challenges.len() == 1;
            assert_eq!((etched, invoked), (script == ETCH, script == INVOKE));
        }
    }

    /// #864, for the purchase that goes on after the Exchange has closed. The
    /// summary would show levels that the pulled hero doesn't have.
    #[test]
    fn a_pull_stops_a_surge_and_closes_its_summary() {
        let (ticks, cost, _) = CHRONO_SURGE_OPTIONS[0];
        for finished in [false, true] {
            let (mut game, _remote, mut cloud) = exchange_game(cost);
            let pulled = game.hero();
            game.play_elsewhere(9);
            game.open_vault();
            game.start_pull(&mut cloud);
            game.start_surge();
            if finished {
                game.finish_surge();
            }
            assert_ne!(game.hero(), pulled);

            assert!(game.poll(&mut cloud, &mut None));
            assert_eq!(game.asked_about(), Some("main"));
            assert_eq!(game.chrono_summary.is_some(), finished);
            assert_eq!(game.chrono_surge.is_some(), !finished, "still paid for");

            game.resolve(ConflictChoice::UseCloud, "main", &mut cloud);
            game.assert_progress(9);
            assert!(!game.state.chrono_surge_active);
            game.finish_surge();
            assert_eq!(game.hero(), pulled, "{ticks} ticks, {finished}");
            assert!(game.chrono_summary.is_none(), "finished: {finished}");
        }
    }

    #[test]
    fn a_pull_with_nothing_new_leaves_a_surge_running() {
        let (ticks, cost, _) = CHRONO_SURGE_OPTIONS[0];
        let (mut game, _remote, mut cloud) = exchange_game(cost);
        game.start_pull(&mut cloud);
        game.start_surge();

        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::Linked));
        assert!(game.state.chrono_surge_active);
        game.finish_surge();
        assert_eq!(game.chrono_summary.unwrap().ticks_completed, ticks);
        assert_eq!(game.state.stormglass, 0);
    }

    /// The autosave runs on its own thread, with progress from a moment ago. It
    /// must not land on top of whatever the pull leaves.
    #[test]
    fn a_pull_waits_for_an_autosave_in_progress() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);

        game.set_progress(3);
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
                .unwrap()
            })
        };
        game.set_progress(4);
        let mut autosave = Some(save);
        assert!(game.poll(&mut cloud, &mut autosave));

        assert!(autosave.is_none(), "the pull should wait for the autosave");
        assert_eq!(game.level_on("main"), 4);
        game.reload();
        game.assert_progress(4);
    }

    /// The local version is uploaded only when the player chooses to.
    #[test]
    fn an_upload_leaves_out_a_known_conflict() {
        let (game, remote, _cloud) = side_conflict();
        let newest = level_in(remote.path(), "side");
        assert_eq!(
            cloud::push_all_branches(game.dir.path(), "token", &mut vec![]),
            Ok(())
        );
        assert_eq!(level_in(remote.path(), "side"), newest);
    }

    /// The cloud refuses it, because this computer hasn't seen that version.
    #[test]
    fn an_upload_never_replaces_a_newer_version_in_the_cloud() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (remote, _cloud) = game.link_cloud();
        game.play_elsewhere_unseen(9);
        game.set_progress(4);
        game.snapshot();
        let error = cloud::push_all_branches(game.dir.path(), "token", &mut vec![]).unwrap_err();
        assert!(error.contains("main"), "{error}");
        assert_eq!(level_in(remote.path(), "main"), 9);
    }

    /// The upload used to be refused with an error that didn't explain it, or
    /// the pull after it to replace this progress.
    #[test]
    fn linking_in_the_game_asks_about_newer_saves_in_the_cloud() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.play_elsewhere(9);
        game.set_progress(4);

        let config = cloud.config.take().unwrap();
        cloud.op_in_flight = true;
        cloud.tx.send(CloudOpResult::Linked(config)).unwrap();
        game.open_vault();
        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        assert_eq!(game.asked_about(), Some("main"));
        assert!(!cloud.op_in_flight, "nothing to upload yet");
        game.assert_progress_survives_save(4);
    }

    /// The upload used to report the cloud as in sync, though none was linked.
    #[test]
    fn a_result_that_comes_after_unlinking_is_ignored() {
        for late in [CloudOpResult::Pushed, CloudOpResult::Fetched] {
            let mut game = Game::new();
            game.set_progress(1);
            game.snapshot();
            let (_remote, mut cloud) = game.link_cloud();
            game.play_elsewhere(9);
            game.set_progress(4);
            cloud.config = None;
            cloud.status = CloudStatus::Offline;
            cloud.op_in_flight = true;
            cloud.tx.send(late).unwrap();
            assert!(game.poll(&mut cloud, &mut None));
            assert!(matches!(cloud.status, CloudStatus::Offline));
            game.assert_progress(4);
        }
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
        game.open_vault();
        game.resolve(ConflictChoice::KeepBoth, "main", &mut cloud);
        assert!(matches!(cloud.status, CloudStatus::Linked));
        assert_eq!(game.browser().branches.len(), 2, "the backup is listed");
        game.assert_progress_survives_save(9);
        assert_ne!(game.state.character_level, 42);

        let backup = game.backup_of("main").expect("a backup timeline");
        game.switch(&backup);
        game.assert_progress_survives_save(7);
        assert_eq!(game.state.character_level, 42);
    }

    /// #888: "Use cloud" and "Keep both" swap the crossing of every hero.
    #[test]
    fn crossings_of_all_heroes_follow_the_answer_to_a_conflict() {
        use crate::vessel::persistence::{load_voyage, save_voyage, save_voyage_to_path};
        use crate::vessel::voyage::VoyageState;
        let voyage = |id: &str, seed: u64| VoyageState::begin(id.into(), seed, UtcTime::now());
        let sail = |seed: u64| {
            for id in ["a", "b"] {
                save_voyage(&voyage(id, seed)).unwrap();
            }
        };
        let seeds = || ["a", "b"].map(|id| load_voyage(id).map(|voyage| voyage.voyage_seed));

        let mut game = Game::new();
        sail(1);
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        sail(5);
        game.play_elsewhere(5);
        assert_eq!(seeds(), [Some(1); 2]);
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert!(game.resolve(ConflictChoice::UseCloud, "main", &mut cloud));
        assert_eq!(seeds(), [Some(5); 2]);

        // The other computer has an older version, with one file for all heroes.
        let dir = game.dir.path().to_path_buf();
        for id in ["a", "b"] {
            std::fs::remove_file(dir.join(format!("voyage-{id}.json"))).unwrap();
        }
        save_voyage_to_path(&voyage("b", 9), &dir.join("voyage.json")).unwrap();
        game.play_elsewhere(9);
        assert_eq!(seeds(), [Some(5); 2]);
        sail(6);
        game.set_progress(6);
        game.snapshot();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        assert_eq!(seeds(), [Some(6); 2]);

        sail(7);
        game.open_vault();
        game.resolve(ConflictChoice::KeepBoth, "main", &mut cloud);
        assert_eq!(seeds(), [None, Some(9)]);
        let backup = game.backup_of("main").expect("a backup timeline");
        game.switch(&backup);
        assert_eq!(seeds(), [Some(7); 2]);
        assert!(!dir.join("voyage.json").exists());
    }

    #[test]
    fn a_choice_that_cannot_finish_leaves_the_game_alone() {
        let (mut game, _remote, mut cloud) = side_conflict();
        // The name of the backup is taken, also if the minute ends now.
        let repo = git2::Repository::open(game.dir.path()).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        for minutes in 0..2 {
            let time = UtcTime::now() + SignedDuration::from_mins(minutes);
            let name = format!("backup-side-{}", time.format_local("%Y%m%d-%H%M"));
            repo.branch(&name, &head, false).unwrap();
        }

        game.set_progress(7);
        game.resolve(ConflictChoice::KeepBoth, "side", &mut cloud);
        assert!(matches!(cloud.status, CloudStatus::Error(_)));
        game.assert_progress_survives_save(7);
        assert_eq!(game.level_on("side"), 7);
    }

    /// Whatever kept the question open: [C] would discard progress for nothing.
    #[test]
    fn an_answer_to_a_settled_conflict_changes_nothing() {
        for choice in CHOICES {
            let (mut game, _remote, mut cloud) = side_conflict();
            cloud::force_push_branch(game.dir.path(), "side", "token").unwrap();
            game.set_progress(7);
            assert!(!game.resolve(choice, "side", &mut cloud), "{choice:?}");
            assert!(matches!(cloud.status, CloudStatus::Linked), "{choice:?}");
            game.assert_progress_survives_save(7);
            assert_eq!(game.level_on("side"), 7);
            assert_eq!(game.level_on("cloud/side"), 3);
            assert!(game.backup_of("side").is_none());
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
            let reloaded = game.resolve(choice, "side", &mut cloud);
            assert!(!reloaded, "{choice:?}");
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

    /// The upload takes a while and the game goes on. A pull that then replaces
    /// the timeline being played must ask about that progress first.
    #[test]
    fn progress_made_while_keep_local_uploads_is_not_replaced() {
        let (mut game, _remote, mut cloud) = side_conflict();
        game.switch("main");
        game.play_elsewhere(8);
        game.repo.switch_timeline("side").unwrap();
        cloud::force_push_branch(game.dir.path(), "side", "token").unwrap();
        game.repo.switch_timeline("main").unwrap();
        game.open_vault();
        cloud.op_in_flight = true;
        let done = CloudOpResult::LocalKept { pushed: true };
        cloud.tx.send(done).unwrap();

        game.set_progress(6);
        let mut autosave = Some(std::thread::spawn(|| true));
        let action = game.poll_frame(&mut cloud, &mut autosave).unwrap();
        assert!(
            autosave.is_none(),
            "an autosave would land on the new files"
        );
        assert!(action.pushed);
        assert!(game.apply(action));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        assert_eq!(game.asked_about(), Some("main"));
        game.assert_progress_survives_save(6);
        let newest = &game.browser().commits[0];
        assert!(newest.message.starts_with("Auto-save"), "in the list");
    }

    /// The player compared their saves with what was downloaded, not with what
    /// another machine has uploaded since.
    #[test]
    fn keep_local_does_not_overwrite_a_cloud_version_the_player_has_not_seen() {
        let (mut game, remote, mut cloud) = side_conflict();
        game.play_elsewhere_unseen(10);
        game.open_vault();
        assert_eq!(game.level_on("cloud/side"), 9);
        assert_eq!(level_in(remote.path(), "side"), 10);

        game.set_progress(4);
        game.resolve(ConflictChoice::KeepLocal, "side", &mut cloud);
        assert_eq!(level_in(remote.path(), "side"), 10);
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        assert_eq!(game.asked_about(), Some("side"));
        game.assert_progress_survives_save(4);

        game.resolve(ConflictChoice::KeepLocal, "side", &mut cloud);
        assert_eq!(level_in(remote.path(), "side"), 4);
        assert!(matches!(cloud.status, CloudStatus::Linked));
    }

    /// The newer version may be a worse one, and the local one is discarded.
    #[test]
    fn use_cloud_takes_the_version_the_player_has_seen() {
        let (mut game, _remote, mut cloud) = side_conflict();
        game.play_elsewhere_unseen(2);
        game.set_progress(4);
        assert!(game.resolve(ConflictChoice::UseCloud, "side", &mut cloud));
        assert!(matches!(cloud.status, CloudStatus::Linked));
        game.assert_progress_survives_save(9);

        game.open_vault();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert_eq!(game.asked_about(), Some("side"));
        game.assert_progress(9);
    }

    /// Without the download, there is no telling what would be overwritten.
    #[test]
    fn keep_local_uploads_nothing_if_it_cannot_look_at_the_cloud_first() {
        let (mut game, remote, mut cloud) = side_conflict();
        let repo = git2::Repository::open(game.dir.path()).unwrap();
        // Downloads fail: this can't be stored next to `cloud/side`.
        let impossible = "+refs/heads/side:refs/remotes/cloud/side/x";
        repo.remote_add_fetch(cloud::REMOTE_NAME, impossible)
            .unwrap();

        game.resolve(ConflictChoice::KeepLocal, "side", &mut cloud);
        assert!(matches!(cloud.status, CloudStatus::Error(_)));
        assert_eq!(level_in(remote.path(), "side"), 9);
    }

    #[test]
    fn keep_local_replaces_nothing_if_the_progress_since_cannot_be_snapshotted() {
        let (mut game, _remote, mut cloud) = side_conflict();
        game.switch("main");
        game.play_elsewhere(8);
        game.repo.switch_timeline("side").unwrap();
        cloud::force_push_branch(game.dir.path(), "side", "token").unwrap();
        game.repo.switch_timeline("main").unwrap();
        cloud.op_in_flight = true;
        let done = CloudOpResult::LocalKept { pushed: true };
        cloud.tx.send(done).unwrap();

        let action = poll_cloud_result(
            &mut cloud,
            &mut game.overlay,
            game.dir.path(),
            &game.manager,
            "My Hero",
            &game.enhancement,
            &mut None,
            Some(&game.repo),
            || Err(HistoryError::BranchNotFound("test".to_string())),
        );
        assert!(!action.unwrap().account_state_reloaded);
        assert!(matches!(&cloud.status, CloudStatus::Error(e) if e.contains("back up")));
        assert_eq!(game.level_on("main"), 2);
    }

    /// Reopening the vault during the upload asks again. Once the upload is
    /// done, that question is out of date: [C] would discard new progress.
    #[test]
    fn a_question_is_taken_back_when_its_conflict_is_settled() {
        let (mut game, _remote, mut cloud) = side_conflict();
        cloud::force_push_branch(game.dir.path(), "main", "token").unwrap();
        for waiting in [false, true] {
            game.open_vault();
            let divergence = cloud::check_divergence(game.dir.path()).unwrap();
            let divergence = divergence.expect("a conflict");
            if waiting {
                game.browser().mode = BrowserMode::ConfirmPush;
            }
            game.browser().ask_about(divergence);

            let repo = git2::Repository::open(game.dir.path()).unwrap();
            let theirs = repo.refname_to_id("refs/remotes/cloud/side").unwrap();
            cloud::force_push_branch(game.dir.path(), "side", "token").unwrap();
            cloud.op_in_flight = true;
            let done = CloudOpResult::LocalKept { pushed: true };
            cloud.tx.send(done).unwrap();
            assert!(game.poll(&mut cloud, &mut None));
            assert!(matches!(cloud.status, CloudStatus::Linked));
            assert_eq!(game.asked_about(), None);
            assert!(!game.browser().conflict_waiting);
            let expected = if waiting {
                BrowserMode::ConfirmPush
            } else {
                BrowserMode::Browse
            };
            assert_eq!(game.browser().mode, expected);

            // The conflict again, for the next round.
            repo.reference("refs/remotes/cloud/side", theirs, true, "test")
                .unwrap();
        }
    }

    #[test]
    fn an_open_question_shows_what_a_later_pull_brings() {
        let (mut game, _remote, mut cloud) = side_conflict();
        game.open_vault();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert_eq!(game.asked_about(), Some("side"));

        game.state.character_level = 77;
        game.play_elsewhere_unseen(10);
        game.state.character_level = 1;
        game.set_progress(4);
        game.snapshot();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert_eq!(game.asked_about(), Some("side"));
        let divergence = game.browser().cloud_divergence.as_ref().unwrap();
        assert_eq!(divergence.cloud[0].character_level, 77);
    }

    /// A result arrives at any time. It must not take over a dialog the player
    /// is typing in, because the next letter would answer it.
    #[test]
    fn a_conflict_waits_until_another_dialog_is_closed() {
        let (mut game, _remote, mut cloud) = side_conflict();
        game.open_vault();
        let typing = BrowserMode::NamingFork {
            commit_id: "abc".to_string(),
        };
        game.browser().mode = typing.clone();
        game.start_pull(&mut cloud);
        assert!(game.poll(&mut cloud, &mut None));
        assert!(matches!(cloud.status, CloudStatus::OutOfSync));
        assert_eq!(game.browser().mode, typing);
        assert!(game.poll_frame(&mut cloud, &mut None).is_none());
        assert_eq!(game.asked_about(), None);

        game.browser().mode = BrowserMode::Browse;
        assert!(game.poll_frame(&mut cloud, &mut None).is_none());
        assert_eq!(game.asked_about(), Some("side"));

        // "Later" means later, not the next frame.
        game.browser().cloud_divergence = None;
        game.browser().mode = BrowserMode::Browse;
        assert!(game.poll_frame(&mut cloud, &mut None).is_none());
        assert_eq!(game.asked_about(), None);
    }

    /// A failed upload leaves the conflict open, but its error message takes
    /// the place of "out of sync".
    #[test]
    fn reopening_the_vault_asks_again_after_a_failed_upload() {
        let (mut game, remote, mut cloud) = side_conflict();
        game.open_vault();
        drop(remote);
        game.resolve(ConflictChoice::KeepLocal, "side", &mut cloud);
        assert!(matches!(cloud.status, CloudStatus::Error(_)));
        assert_eq!(game.asked_about(), None);

        game.dispatch_linked(InputResult::OpenTimeVault, &mut cloud);
        assert_eq!(game.asked_about(), Some("side"));
    }

    #[test]
    fn a_pull_shows_new_timelines_and_keeps_the_selection() {
        let mut game = Game::new();
        game.set_progress(1);
        game.snapshot();
        let (_remote, mut cloud) = game.link_cloud();
        game.set_progress(2);
        game.snapshot();
        let repo = git2::Repository::open(game.dir.path()).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        repo.branch("another", &head, false).unwrap();
        cloud::force_push_branch(game.dir.path(), "another", "token").unwrap();
        let delete = |name| {
            let branch = repo.find_branch(name, git2::BranchType::Local);
            branch.unwrap().delete().unwrap();
        };
        delete("another");
        repo.branch("side", &head, false).unwrap();

        game.open_vault();
        let commits = game.repo.list_commits("side").unwrap();
        let selected = commits[1].id.clone();
        let browser = game.browser();
        (browser.selected_branch, browser.selected_commit) = (1, 1);
        browser.commits = commits;

        // A dialog that acts on the selection must not see it change.
        for mode in [BrowserMode::ConfirmRestore, BrowserMode::Browse] {
            let browsing = mode == BrowserMode::Browse;
            game.browser().mode = mode;
            game.start_pull(&mut cloud);
            assert!(game.poll(&mut cloud, &mut None));
            let browser = game.browser();
            let names: Vec<_> = browser.branches.iter().map(|b| b.name.as_str()).collect();
            let expected: &[&str] = if browsing {
                &["main", "another", "side"]
            } else {
                &["main", "side"]
            };
            assert_eq!(names, expected);
            assert_eq!(browser.selected_branch_name(), Some("side"));
            assert_eq!(browser.selected_commit_id(), Some(selected.as_str()));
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

        for replaced in [true, false] {
            let pulled = cloud::apply_fetched(game.dir.path()).unwrap();
            assert_eq!((pulled.replaced, pulled.conflict), (replaced, None));
        }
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
            assert!(!pulled.replaced && pulled.conflict.is_some(), "{what}");

            let mut after = game.everything_local();
            assert!(after.remove("refs/heads/past").is_some(), "{what}");
            assert_eq!(after, before, "{what}");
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
        cloud::push_all_branches(game.dir.path(), "token", &mut vec![]).unwrap();
        cloud::fetch_all(game.dir.path(), "token").unwrap();
        let pulled = cloud::apply_fetched(game.dir.path()).unwrap();
        assert_eq!((pulled.replaced, pulled.conflict), (false, None));

        game.set_progress(3);
        game.snapshot();
        cloud::push_all_branches(game.dir.path(), "token", &mut vec![]).unwrap();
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
        let (_remote, cloud) = game.link_cloud();
        game.play_elsewhere(9);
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
    fn restore_replaces_both_heroes_and_shared_progress() {
        let mut game = Game::new();
        let mut other = fixtures::fresh("Other", 0);
        game.state.character_level = 12;
        other.character_level = 20;
        game.manager.save_character(&other).unwrap();
        game.set_progress(3);
        let old = game.snapshot();

        game.state.character_level = 14;
        other.character_level = 25;
        game.manager.save_character(&other).unwrap();
        game.set_progress(7);
        game.vault(InputResult::RestoreSave { commit_id: old }, 1_000);

        assert_eq!(game.state.character_level, 12);
        game.assert_progress_survives_save(3);
        assert_eq!(
            game.manager
                .load_character("other.json")
                .unwrap()
                .character_level,
            20
        );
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

        let now = clock::now_secs();
        game.vault(InputResult::RestoreSave { commit_id: old }, now);
        assert_eq!(game.loom.persistent.wr_pr_last_granted_at, now);
    }

    /// A restore during play credits the Loom nothing for the time since the
    /// snapshot. On the start screen the time counts, once, as time away.
    #[test]
    fn a_restore_credits_the_loom_once_or_not_at_all() {
        let now = clock::now_secs();
        let two_days = 2 * 86_400;
        let lived = |game: &Game| {
            let eternal = &game.loom.persistent.patterns[28];
            eternal.requirements[0].sustained_secs.round() as i64
        };
        let mut game = Game::new();
        game.loom = fixtures::loom_finished(7);
        game.loom.persistent.advanced_to_ms = (now - two_days) * 1000;
        game.loom.persistent.wr_pr_last_granted_at = now - two_days;
        let old = game.snapshot();
        // Two days of play after the snapshot.
        crate::loom::advance_to(&mut game.loom, now * 1000);
        assert_eq!(lived(&game), two_days);

        let commit_id = old.clone();
        game.vault(InputResult::RestoreSave { commit_id }, now);
        crate::loom::advance_to(&mut game.loom, now * 1000);
        assert_eq!(lived(&game), 0, "restored during play");

        game.repo.restore_to(&old).unwrap();
        for hero in ["first", "second"] {
            game.reload();
            crate::loom::advance_to(&mut game.loom, now * 1000);
            assert_eq!(
                lived(&game),
                two_days,
                "{hero} hero opened after the restore"
            );
            game.save();
        }
    }

    #[test]
    fn restore_does_not_pay_out_power_cores_for_the_time_since_the_snapshot() {
        const CORE: AchievementId = AchievementId::PowerCoreI;
        let now = clock::now_secs();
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
        finish_in_game_reload(
            &mut state,
            &mut DeepState::new(),
            &mut loom,
            &mut ExchangeUiState::new(),
            &mut None,
            &mut None,
            1_000,
        );
        assert_eq!(loom.persistent.wr_pr_last_granted_at, 0);
    }
    #[test]
    fn a_cloud_operation_that_panics_is_reported() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut in_flight = false;
        spawn_cloud_op(&mut in_flight, &tx, || panic!("a bug"));
        assert!(in_flight);
        let CloudOpResult::Failed(error) = rx.recv().unwrap() else {
            panic!("it did not fail");
        };
        assert_eq!(error, "Cloud operation failed unexpectedly");
    }
}
