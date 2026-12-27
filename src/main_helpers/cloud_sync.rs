//! Cloud sync state and operations.
//!
//! Bundles all cloud-related variables and provides helper functions for polling
//! cloud operation results and dispatching cloud input actions.

use super::cloud_ops::{
    ask_about_waiting_conflict, finish_pull, refresh_after_sync, report_replaced, resolve_conflict,
    status_after_upload,
};
use super::persistence::{finish_background_save, snapshot_current};
use crate::achievements::Achievements;
use crate::character::manager::CharacterManager;
use crate::core::clock;
use crate::core::game_state::GameState;
use crate::deep::DeepState;
use crate::enhancement;
use crate::haven::Haven;
use crate::history;
use crate::history::cloud::{CloudConfig, CloudOpResult, CloudStatus};
use crate::history::HistoryError;
use crate::input::{GameOverlay, InputResult};
use crate::loom::LoomState;
use crate::ui::time_vault_scene::TimeVaultState;

/// All cloud sync runtime state.
pub struct CloudSyncState {
    pub config: Option<CloudConfig>,
    pub status: CloudStatus,
    pub username: Option<String>,
    pub op_in_flight: bool,
    pub tx: std::sync::mpsc::Sender<CloudOpResult>,
    pub rx: std::sync::mpsc::Receiver<CloudOpResult>,
}

impl CloudSyncState {
    /// Initialize cloud sync state from disk.
    pub fn new(quest_dir: &std::path::Path) -> Self {
        Self::with_config(history::cloud::load_config(quest_dir))
    }

    /// No cloud, whatever is configured on disk. For a game without a save
    /// history: it could not keep what a pull replaces.
    pub fn offline() -> Self {
        Self::with_config(None)
    }

    fn with_config(config: Option<CloudConfig>) -> Self {
        let status = if config.is_some() {
            CloudStatus::Linked
        } else {
            CloudStatus::Offline
        };
        let username = config.as_ref().map(|c| c.username.clone());
        let (tx, rx) = std::sync::mpsc::channel::<CloudOpResult>();
        Self {
            config,
            status,
            username,
            op_in_flight: false,
            tx,
            rx,
        }
    }
}

/// Return value from `poll_cloud_result` when a cloud operation completes.
/// Pass it to `cloud_ops::apply_cloud_action`.
#[derive(Default)]
pub struct CloudActionResult {
    /// Reloaded game state when character data was refreshed from disk. `None`
    /// with `account_state_reloaded` set means the hero is not in the new save
    /// files: the caller must leave the game without saving.
    pub reloaded_state: Option<GameState>,
    /// True when account-level state (haven/enhancement/achievements) was reloaded.
    pub account_state_reloaded: bool,
    /// True when a cloud push completed successfully.
    pub pushed: bool,
}

/// Poll the cloud result channel and apply state transitions.
///
/// Call once per frame. Returns `Some` when an operation completed (whether
/// successfully or not). The caller is responsible for applying `CloudActionResult`
/// fields to the surrounding game state before it saves.
///
/// Applying a pull replaces the save files, so `autosave` is finished first.
/// `snapshot` must put the running game's progress into a snapshot. See
/// [`finish_pull`] for when it is called.
#[allow(clippy::too_many_arguments)]
pub fn poll_cloud_result(
    cloud: &mut CloudSyncState,
    overlay: &mut GameOverlay,
    quest_dir: &std::path::Path,
    character_manager: &CharacterManager,
    character_name: &str,
    enhancement: &enhancement::EnhancementProgress,
    autosave: &mut Option<std::thread::JoinHandle<()>>,
    history_repo: Option<&history::HistoryRepo>,
    snapshot: impl FnOnce() -> Result<(), HistoryError>,
) -> Option<CloudActionResult> {
    if let Some(browser) = open_browser(overlay) {
        browser.cloud_busy = cloud.op_in_flight;
        browser.snapshot_error = history_repo.and_then(|repo| repo.snapshot_error());
        ask_about_waiting_conflict(quest_dir, browser);
    }
    if !cloud.op_in_flight {
        return None;
    }
    let result = cloud.rx.try_recv().ok()?;
    cloud.op_in_flight = false;

    let mut action_result = CloudActionResult::default();
    let mut downloaded = false;
    let mut linked = false;

    match report_replaced(result, history_repo, open_browser(overlay)) {
        CloudOpResult::Replaced { .. } => {} // Reported above.
        CloudOpResult::TokenValidated {
            username,
            token,
            repos,
        } => {
            cloud.status = if cloud.config.is_some() {
                CloudStatus::Linked
            } else {
                CloudStatus::Offline
            };
            if let GameOverlay::TimeVault { ref mut browser } = overlay {
                browser.cloud_validated_token = Some(token);
                browser.cloud_repos = repos;
                browser.cloud_repo_selected = 0;
                browser.cloud_repo_input.clear();
                browser.cloud_username = Some(username);
                browser.cloud_current_repo = cloud
                    .config
                    .as_ref()
                    .map(|c| history::cloud::repo_name_from_url(&c.repo_url));
                browser.mode = crate::ui::time_vault_scene::BrowserMode::SelectingRepo;
            }
        }
        CloudOpResult::Linked(config) => {
            cloud.username = Some(config.username.clone());
            cloud.config = Some(config);
            // Linking has downloaded what the cloud holds.
            downloaded = true;
            linked = true;
        }
        // The cloud was unlinked while this ran.
        CloudOpResult::Pushed | CloudOpResult::Fetched | CloudOpResult::LocalKept { .. }
            if cloud.config.is_none() => {}
        CloudOpResult::Pushed => {
            cloud.status = status_after_upload(quest_dir);
            action_result.pushed = matches!(cloud.status, CloudStatus::Linked);
        }
        result @ (CloudOpResult::Fetched | CloudOpResult::LocalKept { .. }) => {
            action_result.pushed = matches!(result, CloudOpResult::LocalKept { pushed: true });
            downloaded = true;
        }
        CloudOpResult::TokenUpdated(new_config) => {
            cloud.status = CloudStatus::Linked;
            cloud.username = Some(new_config.username.clone());
            cloud.config = Some(new_config);
        }
        CloudOpResult::Failed(msg) => {
            if history::cloud::is_auth_error(&msg) {
                cloud.status = CloudStatus::TokenExpired;
            } else {
                cloud.status = CloudStatus::Error(msg);
            }
        }
    }

    if downloaded {
        finish_background_save(autosave);
        let browser = open_browser(overlay);
        if finish_pull(quest_dir, snapshot, &mut cloud.status, browser) {
            action_result.account_state_reloaded = true;
            action_result.reloaded_state =
                reload_character(character_manager, character_name, enhancement);
        }
        if let (Some(browser), Some(repo)) = (open_browser(overlay), history_repo) {
            refresh_after_sync(repo, browser);
        }
    }
    // Upload the local saves right after linking.
    if let (true, CloudStatus::Linked, Some(config)) = (linked, &cloud.status, &cloud.config) {
        let (in_flight, token) = (&mut cloud.op_in_flight, &config.token);
        super::cloud_ops::spawn_cloud_push(in_flight, &cloud.tx, quest_dir, token);
        cloud.status = CloudStatus::Syncing;
    }

    // Update Time Vault overlay if open
    if let GameOverlay::TimeVault { ref mut browser } = overlay {
        browser.cloud_status = cloud.status.clone();
        browser.cloud_username = cloud.username.clone();
        browser.cloud_current_repo = cloud
            .config
            .as_ref()
            .map(|c| history::cloud::repo_name_from_url(&c.repo_url));
    }

    Some(action_result)
}

/// Upload the timelines in the background, unless no cloud is linked or another
/// cloud operation is still running.
pub fn start_upload(
    cloud: &mut CloudSyncState,
    overlay: &mut GameOverlay,
    quest_dir: &std::path::Path,
) {
    let (false, Some(config)) = (cloud.op_in_flight, &cloud.config) else {
        return;
    };
    super::cloud_ops::spawn_cloud_push(
        &mut cloud.op_in_flight,
        &cloud.tx,
        quest_dir,
        &config.token,
    );
    cloud.status = CloudStatus::Syncing;
    if let Some(browser) = open_browser(overlay) {
        browser.cloud_status = CloudStatus::Syncing;
    }
}

/// Spawn a background thread that validates a GitHub token and fetches the repo list.
fn spawn_token_validation(tx: &std::sync::mpsc::Sender<CloudOpResult>, token: String) {
    let tx = tx.clone();
    std::thread::spawn(move || {
        let tx2 = tx.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match history::cloud::github_get_username(&token) {
                Ok(username) => {
                    let repos = history::cloud::github_list_repos(&token).unwrap_or_default();
                    let _ = tx.send(CloudOpResult::TokenValidated {
                        username,
                        token,
                        repos,
                    });
                }
                Err(e) => {
                    let _ = tx.send(CloudOpResult::Failed(e));
                }
            }
        }));
        if result.is_err() {
            let _ = tx2.send(CloudOpResult::Failed(
                "Cloud operation failed unexpectedly".to_string(),
            ));
        }
    });
}

/// Dispatch async (non-blocking) cloud `InputResult` variants.
///
/// Handles: `ValidateToken`, `ChangeRepo`, `LinkCloud`, `PushCloud`, `PullCloud`,
/// `UnlinkCloud`, `UpdateToken`.
///
/// Returns `true` if the result was handled (caller should `continue` the event loop),
/// `false` if the result is not a cloud action.
pub fn dispatch_cloud_action(
    result: &InputResult,
    cloud: &mut CloudSyncState,
    overlay: &mut GameOverlay,
    quest_dir: &std::path::Path,
) -> bool {
    match result {
        InputResult::ValidateToken { token } => {
            if !cloud.op_in_flight {
                cloud.op_in_flight = true;
                spawn_token_validation(&cloud.tx, token.clone());
                if let GameOverlay::TimeVault { ref mut browser } = overlay {
                    browser.cloud_status = CloudStatus::Syncing;
                }
            }
            true
        }
        InputResult::ChangeRepo => {
            if !cloud.op_in_flight {
                if let Some(ref config) = cloud.config {
                    cloud.op_in_flight = true;
                    spawn_token_validation(&cloud.tx, config.token.clone());
                    if let GameOverlay::TimeVault { ref mut browser } = overlay {
                        browser.cloud_status = CloudStatus::Syncing;
                    }
                }
            }
            true
        }
        InputResult::LinkCloud {
            token,
            repo_name,
            private,
        } => {
            if !cloud.op_in_flight {
                cloud.status = CloudStatus::Syncing;
                cloud.op_in_flight = true;
                let tx = cloud.tx.clone();
                let dir = quest_dir.to_path_buf();
                let tok = token.clone();
                let rname = repo_name.clone();
                let priv_ = *private;
                std::thread::spawn(move || {
                    let tx2 = tx.clone();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let res = match history::cloud::link_github(&dir, &tok, &rname, priv_) {
                            Ok(config) => CloudOpResult::Linked(config),
                            Err(e) => CloudOpResult::Failed(e),
                        };
                        let _ = tx.send(res);
                    }));
                    if result.is_err() {
                        let _ = tx2.send(CloudOpResult::Failed(
                            "Cloud operation failed unexpectedly".to_string(),
                        ));
                    }
                });
                if let GameOverlay::TimeVault { ref mut browser } = overlay {
                    browser.cloud_status = cloud.status.clone();
                }
            }
            true
        }
        InputResult::PushCloud => {
            start_upload(cloud, overlay, quest_dir);
            true
        }
        InputResult::PullCloud => {
            if !cloud.op_in_flight {
                if let Some(ref config) = cloud.config {
                    cloud.status = CloudStatus::Syncing;
                    super::cloud_ops::spawn_cloud_pull(
                        &mut cloud.op_in_flight,
                        &cloud.tx,
                        quest_dir,
                        &config.token,
                    );
                    if let GameOverlay::TimeVault { ref mut browser } = overlay {
                        browser.cloud_status = cloud.status.clone();
                    }
                }
            }
            true
        }
        InputResult::UnlinkCloud => {
            let _ = history::cloud::unlink(quest_dir);
            cloud.config = None;
            cloud.username = None;
            cloud.status = CloudStatus::Offline;
            if let GameOverlay::TimeVault { ref mut browser } = overlay {
                browser.cloud_status = cloud.status.clone();
                browser.cloud_username = None;
            }
            true
        }
        InputResult::UpdateToken { token } => {
            if !cloud.op_in_flight {
                if let Some(ref config) = cloud.config {
                    cloud.op_in_flight = true;
                    cloud.status = CloudStatus::Syncing;
                    if let GameOverlay::TimeVault { ref mut browser } = overlay {
                        browser.cloud_status = cloud.status.clone();
                    }
                    let quest = quest_dir.to_path_buf();
                    let cfg = config.clone();
                    let tx = cloud.tx.clone();
                    let tok = token.clone();
                    std::thread::spawn(move || {
                        let tx2 = tx.clone();
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let op_result = match history::cloud::update_token(&quest, &tok, &cfg) {
                                Ok(new_config) => CloudOpResult::TokenUpdated(new_config),
                                Err(e) => {
                                    if history::cloud::is_auth_error(&e) {
                                        CloudOpResult::Failed("invalid token".to_string())
                                    } else {
                                        CloudOpResult::Failed(e)
                                    }
                                }
                            };
                            let _ = tx.send(op_result);
                        }));
                        if result.is_err() {
                            let _ = tx2.send(CloudOpResult::Failed(
                                "Cloud operation failed unexpectedly".to_string(),
                            ));
                        }
                    });
                }
            }
            true
        }
        _ => false,
    }
}

/// Settle a cloud conflict the way the player chose.
///
/// Returns `None` if `result` is something else. Finish any background save
/// first, and pass what this returns to `cloud_ops::apply_cloud_action`.
#[allow(clippy::too_many_arguments)]
pub fn apply_cloud_resolve(
    result: &InputResult,
    cloud: &mut CloudSyncState,
    overlay: &mut GameOverlay,
    quest_dir: &std::path::Path,
    character_manager: &CharacterManager,
    state: &GameState,
    global_achievements: &Achievements,
    haven: &Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep: &DeepState,
    loom_state: &LoomState,
    history_repo: Option<&history::HistoryRepo>,
) -> Option<CloudActionResult> {
    let InputResult::ResolveConflict {
        choice,
        branch_name,
    } = result
    else {
        return None;
    };
    let mut action_result = CloudActionResult::default();
    let (Some(repo), Some(config)) = (history_repo, &cloud.config) else {
        return Some(action_result);
    };

    // Not pushed: the cloud would reject a diverged timeline.
    let snapshot = snapshot_current(
        character_manager,
        state,
        global_achievements,
        haven,
        enhancement,
        deep,
        loom_state,
        repo,
    );
    match snapshot {
        Ok(()) => {
            action_result.account_state_reloaded = resolve_conflict(
                *choice,
                branch_name,
                quest_dir,
                &config.token,
                &mut cloud.status,
                open_browser(overlay),
                &mut cloud.op_in_flight,
                &cloud.tx,
            );
        }
        Err(e) => cloud.status = CloudStatus::Error(format!("Failed to back up: {e}")),
    }
    if action_result.account_state_reloaded {
        action_result.reloaded_state =
            reload_character(character_manager, &state.character_name, enhancement);
    }
    if let Some(browser) = open_browser(overlay) {
        browser.cloud_status = cloud.status.clone();
        browser.cloud_username = cloud.username.clone();
        refresh_after_sync(repo, browser);
    }
    Some(action_result)
}

/// The Time Vault, if it is open.
fn open_browser(overlay: &mut GameOverlay) -> Option<&mut TimeVaultState> {
    match overlay {
        GameOverlay::TimeVault { browser } => Some(browser),
        _ => None,
    }
}

/// Reload the active character from disk and recalculate stats.
fn reload_character(
    character_manager: &CharacterManager,
    character_name: &str,
    enhancement: &enhancement::EnhancementProgress,
) -> Option<GameState> {
    let filename = format!(
        "{}.json",
        crate::character::manager::sanitize_name(character_name)
    );
    if let Ok(mut reloaded) = character_manager.load_character(&filename) {
        reloaded.recalculate_derived_stats(&enhancement.levels);
        reloaded.recalculate_prestige_bonuses();
        reloaded.last_save_time = clock::now_secs();
        Some(reloaded)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_character_finds_a_name_with_capitals_and_spaces() {
        let dir = tempfile::tempdir().unwrap();
        let manager = CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
        manager
            .save_character(&crate::fixtures::fresh("My Hero", 0))
            .unwrap();

        let reloaded = reload_character(&manager, "My Hero", &Default::default());
        assert_eq!(reloaded.unwrap().character_name, "My Hero");
    }

    /// A vault whose current timeline is at one snapshot, and a cloud copy
    /// already downloaded that `change` made one snapshot newer.
    fn vault_behind_cloud(change: impl FnOnce(&CharacterManager)) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let manager = CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
        manager
            .save_character(&crate::fixtures::fresh("My Hero", 0))
            .unwrap();
        let vault = history::HistoryRepo::init(dir.path()).unwrap();
        let repo = git2::Repository::open(dir.path()).unwrap();
        let old = repo.head().unwrap().peel_to_commit().unwrap();
        change(&manager);
        let _ = vault.commit_raw("from another machine");
        let new = repo.head().unwrap().target().unwrap();
        let remote_main = format!("refs/remotes/{}/main", history::cloud::REMOTE_NAME);
        repo.reference(&remote_main, new, true, "test").unwrap();
        repo.reset(old.as_object(), git2::ResetType::Hard, None)
            .unwrap();
        dir
    }

    /// Apply a finished download to a game with nothing new to snapshot.
    /// Returns how often it was asked for one, too.
    fn poll_fetched(dir: &std::path::Path) -> (CloudActionResult, CloudStatus, u32) {
        let mut snapshots = 0;
        let manager = CharacterManager::with_dir(dir.to_path_buf()).unwrap();
        let mut cloud = CloudSyncState::with_config(Some(CloudConfig {
            token: "token".to_string(),
            username: "user".to_string(),
            repo_url: String::new(),
        }));
        cloud.op_in_flight = true;
        cloud.tx.send(CloudOpResult::Fetched).unwrap();
        let action = poll_cloud_result(
            &mut cloud,
            &mut GameOverlay::None,
            dir,
            &manager,
            "My Hero",
            &Default::default(),
            &mut None,
            None,
            || {
                snapshots += 1;
                Ok(())
            },
        );
        (action.unwrap(), cloud.status, snapshots)
    }

    /// The files are older than the running game, which may hold offline
    /// progress that has not been saved yet.
    #[test]
    fn a_pull_that_changed_nothing_does_not_reload() {
        let dir = vault_behind_cloud(|_| {});
        let (unchanged, status, snapshots) = poll_fetched(dir.path());
        assert!(matches!(status, CloudStatus::Linked));
        assert_eq!(snapshots, 0, "every launch would add one");
        assert!(!unchanged.account_state_reloaded);
        assert!(unchanged.reloaded_state.is_none());
    }

    #[test]
    fn a_pull_with_newer_saves_reloads_the_hero() {
        let dir = vault_behind_cloud(|manager| {
            let mut hero = crate::fixtures::fresh("My Hero", 0);
            hero.character_level = 42;
            manager.save_character(&hero).unwrap();
        });
        let (pulled, status, snapshots) = poll_fetched(dir.path());
        assert!(matches!(status, CloudStatus::Linked));
        assert_eq!(snapshots, 1);
        assert!(pulled.account_state_reloaded);
        assert_eq!(pulled.reloaded_state.unwrap().character_level, 42);
    }

    #[test]
    fn a_pull_without_the_hero_reports_it_missing() {
        let dir = vault_behind_cloud(|manager| {
            manager.delete_character("my_hero.json").unwrap();
        });
        let (pulled, _, _) = poll_fetched(dir.path());
        assert!(pulled.account_state_reloaded);
        assert!(pulled.reloaded_state.is_none());
    }

    /// #862: the upload never ended, and every later cloud action was refused.
    #[test]
    fn a_cloud_that_stops_answering_can_be_tried_again() {
        let dir = vault_behind_cloud(|_| {});
        let remote = tempfile::tempdir().unwrap();
        let cloud_repo = git2::Repository::init_bare(remote.path()).unwrap();
        let url = remote.path().to_str().unwrap();
        let repo = git2::Repository::open(dir.path()).unwrap();
        repo.remote(history::cloud::REMOTE_NAME, url).unwrap();
        let config = CloudConfig {
            token: "token".to_string(),
            username: "user".to_string(),
            repo_url: url.to_string(),
        };
        history::cloud::save_config(dir.path(), &config).unwrap();
        let manager = CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
        let mut cloud = CloudSyncState::new(dir.path());
        let mut overlay = GameOverlay::TimeVault {
            browser: Box::new(TimeVaultState::new(vec![], vec![])),
        };
        let poll = |cloud: &mut CloudSyncState, overlay: &mut GameOverlay| {
            poll_cloud_result(
                cloud,
                overlay,
                dir.path(),
                &manager,
                "My Hero",
                &Default::default(),
                &mut None,
                None,
                || panic!("an upload does not take a snapshot"),
            )
            .unwrap()
        };

        // What git reports when its time limit is up.
        let no_answer = "Failed to push branch 'main': could not read from \
                         socket: timed out; class=Net (12); code=Timeout (-37)";
        cloud.status = CloudStatus::Syncing;
        cloud.op_in_flight = true;
        let failed = CloudOpResult::Failed(no_answer.to_string());
        cloud.tx.send(failed).unwrap();
        assert!(!poll(&mut cloud, &mut overlay).pushed);
        let browser = open_browser(&mut overlay).unwrap();
        assert_eq!(browser.cloud_status, CloudStatus::Error(no_answer.into()));

        start_upload(&mut cloud, &mut overlay, dir.path());
        assert_eq!(cloud.status, CloudStatus::Syncing);
        let browser = open_browser(&mut overlay).unwrap();
        assert_eq!(browser.cloud_status, CloudStatus::Syncing);
        let done = cloud.rx.recv().unwrap();
        cloud.tx.send(done).unwrap();
        assert!(poll(&mut cloud, &mut overlay).pushed);
        assert_eq!(cloud.status, CloudStatus::Linked);
        assert!(cloud_repo.refname_to_id("refs/heads/main").is_ok());
    }

    #[test]
    fn the_game_runs_one_cloud_operation_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut cloud = CloudSyncState::with_config(Some(CloudConfig {
            token: "token".to_string(),
            username: "user".to_string(),
            repo_url: String::new(),
        }));
        cloud.op_in_flight = true;
        let mut overlay = GameOverlay::TimeVault {
            browser: Box::new(TimeVaultState::new(vec![], vec![])),
        };
        for action in [
            InputResult::ValidateToken { token: "t".into() },
            InputResult::ChangeRepo,
            InputResult::LinkCloud {
                token: "t".into(),
                repo_name: "saves".into(),
                private: true,
            },
            InputResult::PushCloud,
            InputResult::PullCloud,
            InputResult::UpdateToken { token: "t".into() },
        ] {
            assert!(dispatch_cloud_action(
                &action,
                &mut cloud,
                &mut overlay,
                dir.path()
            ));
            assert_eq!(cloud.status, CloudStatus::Linked);
            let browser = open_browser(&mut overlay).unwrap();
            assert_eq!(browser.cloud_status, CloudStatus::Offline);
        }
    }
}
