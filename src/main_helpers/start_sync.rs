//! Cloud sync on the start screen: get the newest saves, then upload what the
//! cloud doesn't have yet.
//!
//! The player can go on at any time. Anything that uses the saves waits for the
//! download, and closing the game waits for the upload, but one key skips
//! either wait.

use super::cloud_ops::{spawn_cloud_pull, spawn_cloud_push};
use crate::history::cloud::{
    check_divergence, has_unsent_snapshots, sanitize_cloud_error, BranchDivergence, CloudConfig,
    CloudOpResult, CloudStatus,
};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime};

/// How long a download counts as the newest saves. After that, another computer
/// may have uploaded a session while this start screen was left open.
const FRESH: Duration = Duration::from_secs(60);

/// What the player chose to do next. A hero is named by its save file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextStep {
    Play(String),
    Create,
    Delete(String),
    Rename(String),
    /// Close the game.
    Quit,
}

/// What to do now that nothing is left to wait for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ready {
    Go(NextStep),
    /// A timeline conflicts with the cloud. Open the Time Vault, which asks
    /// about it: whatever is played first ends up on one side of the conflict.
    SettleConflict,
}

/// The start screen's sync, from when it opens until the player leaves it.
pub struct StartSync {
    download_due: bool,
    downloading: bool,
    /// When the last download ended, by the wall clock: an `Instant` doesn't
    /// count the time that the computer sleeps.
    downloaded_at: Option<SystemTime>,
    upload_due: bool,
    skip_wait: bool,
    /// The conflict that the player has seen, so don't hold them up with it.
    seen: Option<BranchDivergence>,
    /// The address and token used last.
    cloud: Option<(String, String)>,
    next: Option<NextStep>,
}

impl StartSync {
    pub fn new() -> Self {
        Self {
            download_due: true,
            downloading: false,
            downloaded_at: None,
            upload_due: true,
            skip_wait: false,
            seen: None,
            cloud: None,
            next: None,
        }
    }

    /// Start the next cloud operation unless one is running. Call this every
    /// frame, after the result of the last one was applied.
    ///
    /// An upload needs a finished download, or the cloud could refuse it. Each
    /// happens once until the player does something, so an error stays on the
    /// screen.
    pub fn start_next(
        &mut self,
        quest_dir: &Path,
        config: Option<&CloudConfig>,
        status: &mut CloudStatus,
        op_in_flight: &mut bool,
        tx: &Sender<CloudOpResult>,
    ) {
        if *op_in_flight {
            return;
        }
        if std::mem::take(&mut self.downloading) {
            self.downloaded_at = Some(SystemTime::now());
        }
        let Some(config) = config else {
            self.download_due = false;
            self.cloud = None;
            return;
        };
        let cloud = (config.repo_url.clone(), config.token.clone());
        if let Some((url, token)) = self.cloud.replace(cloud) {
            // With the old token, neither may have worked.
            if url == config.repo_url && token != config.token {
                self.download_due = true;
                self.upload_due = true;
            }
        }
        if self.download_due {
            self.download_due = false;
            self.downloading = true;
            *status = CloudStatus::Syncing;
            spawn_cloud_pull(op_in_flight, tx, quest_dir, &config.token);
        } else if self.upload_due && matches!(status, CloudStatus::Linked | CloudStatus::OutOfSync)
        {
            self.upload_due = false;
            if has_unsent_snapshots(quest_dir).unwrap_or(false) {
                *status = CloudStatus::Syncing;
                spawn_cloud_push(op_in_flight, tx, quest_dir, &config.token);
            }
        }
    }

    /// The player's choice. [`Self::take_ready`] returns it when it can be
    /// carried out.
    ///
    /// Before closing the game, make a snapshot of what isn't in one.
    pub fn choose(&mut self, next: NextStep) {
        if next == NextStep::Quit {
            self.upload_due = true;
        } else if let Some(downloaded_at) = self.downloaded_at {
            // An error means that the clock was set back.
            let fresh = downloaded_at.elapsed().is_ok_and(|age| age <= FRESH);
            self.download_due |= !fresh && !self.downloading;
        }
        self.next = Some(next);
    }

    /// What the player waits for, if anything.
    pub fn waiting_for(&self) -> Option<&NextStep> {
        self.next.as_ref()
    }

    /// Carry out the player's choice now, whatever is still running.
    pub fn skip_wait(&mut self) {
        self.skip_wait = true;
    }

    /// Forget the player's choice.
    pub fn go_back(&mut self) {
        self.next = None;
    }

    /// The player sees the question about this conflict.
    pub fn conflict_shown(&mut self, conflict: &BranchDivergence) {
        if !self.has_seen(conflict) {
            self.seen = Some(conflict.clone());
        }
    }

    /// Whether the player was asked about this conflict, or about an earlier
    /// local version of it. Another version in the cloud is news.
    fn has_seen(&self, conflict: &BranchDivergence) -> bool {
        self.seen.as_ref().is_some_and(|seen| {
            (&seen.branch_name, &seen.cloud) == (&conflict.branch_name, &conflict.cloud)
        })
    }

    /// The player used the Time Vault, which may have made snapshots or
    /// timelines that the cloud doesn't have.
    pub fn vault_used(&mut self) {
        self.upload_due = true;
    }

    /// The player's choice, once it can be carried out. Call this after
    /// [`Self::start_next`].
    ///
    /// Closing the game waits while something runs and the cloud lacks a
    /// snapshot, or while the answer to a conflict is carried out. Everything
    /// else waits for the download only.
    pub fn take_ready(&mut self, quest_dir: &Path, op_in_flight: bool) -> Option<Ready> {
        let quitting = *self.next.as_ref()? == NextStep::Quit;
        let conflict = || check_divergence(quest_dir).ok().flatten();
        let wait = if quitting {
            // An unsent conflict doesn't count as unsent, but "Keep my saves"
            // sends it, and that is not one of the downloads started here.
            op_in_flight
                && (has_unsent_snapshots(quest_dir).unwrap_or(false)
                    || !self.downloading && conflict().is_some())
        } else {
            self.download_due || self.downloading
        };
        if wait && !self.skip_wait {
            return None;
        }
        self.skip_wait = false;
        let next = self.next.take()?;
        if quitting || self.cloud.is_none() {
            return Some(Ready::Go(next));
        }
        match conflict() {
            Some(conflict) if !self.has_seen(&conflict) => {
                self.conflict_shown(&conflict);
                Some(Ready::SettleConflict)
            }
            _ => Some(Ready::Go(next)),
        }
    }
}

/// What to tell the player if the game closes while the cloud lacks something.
pub fn unsent_note(quest_dir: &Path, linked: bool, status: &CloudStatus) -> Option<String> {
    if !linked {
        return None;
    }
    if matches!(check_divergence(quest_dir), Ok(Some(_))) {
        return Some(
            "Not everything is in the cloud: it has other versions of your saves.\n\
             To choose which to keep, start the game and press T."
                .to_string(),
        );
    }
    if !has_unsent_snapshots(quest_dir).unwrap_or(false) {
        return None;
    }
    let reason = match status {
        CloudStatus::TokenExpired => "GitHub rejected the token. Press T in the game to update it.",
        CloudStatus::Error(msg) => &sanitize_cloud_error(msg),
        _ => "the upload was not finished. It starts again with the game.",
    };
    Some(format!("Your latest saves are not in the cloud: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::cloud::{self, REMOTE_NAME};
    use crate::history::HistoryRepo;
    use crate::main_helpers::cloud_ops::status_after_upload;
    use std::sync::mpsc::{channel, Receiver};

    const HERO: &str = "hero.json";

    fn play() -> NextStep {
        NextStep::Play(HERO.to_string())
    }

    /// A computer with one snapshot, linked to a cloud in a temp folder.
    struct Computer {
        dir: tempfile::TempDir,
        cloud: tempfile::TempDir,
        repo: HistoryRepo,
        config: Option<CloudConfig>,
        status: CloudStatus,
        in_flight: bool,
        tx: Sender<CloudOpResult>,
        rx: Receiver<CloudOpResult>,
    }

    impl Computer {
        fn new() -> Self {
            let (dir, cloud) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
            git2::Repository::init_bare(cloud.path()).unwrap();
            let repo = HistoryRepo::init(dir.path()).unwrap();
            let url = cloud.path().to_str().unwrap();
            let git = git2::Repository::open(dir.path()).unwrap();
            git.remote(REMOTE_NAME, url).unwrap();
            let config = Some(CloudConfig {
                token: "token".to_string(),
                username: "user".to_string(),
                repo_url: url.to_string(),
            });
            let (tx, rx) = channel();
            let computer = Self {
                dir,
                cloud,
                repo,
                config,
                status: CloudStatus::Linked,
                in_flight: false,
                tx,
                rx,
            };
            computer.play("a");
            computer
        }

        /// Another computer has uploaded something else in the meantime.
        fn with_conflict() -> Self {
            let computer = Self::new();
            computer.play_elsewhere();
            computer.play("ours");
            computer
        }

        /// Another computer plays the active timeline on and uploads it.
        fn play_elsewhere(&self) {
            let git = git2::Repository::open(self.dir.path()).unwrap();
            let base = git.head().unwrap().peel_to_commit().unwrap();
            self.play("theirs");
            cloud::push_all_branches(self.dir.path(), "token", &mut vec![]).unwrap();
            git.reset(base.as_object(), git2::ResetType::Hard, None)
                .unwrap();
        }

        fn play(&self, progress: &str) {
            let hero = format!(r#"{{"character_name": "{progress}", "character_level": 1}}"#);
            std::fs::write(self.dir.path().join(HERO), hero).unwrap();
            self.repo.commit_raw(progress).unwrap();
        }

        fn conflict(&self) -> BranchDivergence {
            check_divergence(self.dir.path()).unwrap().unwrap()
        }

        fn start_next(&mut self, sync: &mut StartSync) {
            sync.start_next(
                self.dir.path(),
                self.config.as_ref(),
                &mut self.status,
                &mut self.in_flight,
                &self.tx,
            );
        }

        /// One frame of the start screen, up to the choice.
        fn frame(&mut self, sync: &mut StartSync) -> Option<Ready> {
            self.start_next(sync);
            sync.take_ready(self.dir.path(), self.in_flight)
        }

        /// Wait for the running operation. `status` is what applying its result
        /// left.
        fn finish(&mut self, status: CloudStatus) -> CloudOpResult {
            assert!(self.in_flight, "nothing is running");
            self.in_flight = false;
            self.status = status;
            self.rx.recv().unwrap()
        }

        fn is_uploaded(&self, branch: &str) -> bool {
            let tip = |path: &Path| {
                let repo = git2::Repository::open(path).unwrap();
                let tip = repo.refname_to_id(&format!("refs/heads/{branch}"));
                tip.ok()
            };
            tip(self.dir.path()) == tip(self.cloud.path())
        }
    }

    #[test]
    fn the_start_screen_downloads_then_uploads_once() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        assert!(matches!(computer.status, CloudStatus::Syncing));
        let result = computer.finish(CloudStatus::Linked);
        assert!(matches!(result, CloudOpResult::Fetched));

        assert!(!computer.is_uploaded("main"));
        computer.frame(&mut sync);
        assert!(matches!(computer.status, CloudStatus::Syncing));
        let result = computer.finish(CloudStatus::Linked);
        assert!(matches!(result, CloudOpResult::Pushed));
        assert!(computer.is_uploaded("main"));

        computer.play("b");
        computer.frame(&mut sync);
        assert!(!computer.in_flight, "that is for the next visit");
    }

    /// Otherwise it would try again every frame, or upload blindly.
    #[test]
    fn nothing_is_uploaded_after_an_error() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::Error("no network".to_string()));
        computer.frame(&mut sync);
        assert!(!computer.in_flight);
        assert!(!computer.is_uploaded("main"));
    }

    /// One conflict used to keep every other timeline out of the cloud.
    #[test]
    fn a_conflict_holds_up_only_its_own_timeline() {
        let mut computer = Computer::with_conflict();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::OutOfSync);
        computer.frame(&mut sync);
        assert!(!computer.in_flight, "the cloud would refuse it");

        let tip = computer.repo.list_commits("main").unwrap()[0].id.clone();
        computer.repo.fork_timeline("side", &tip).unwrap();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::OutOfSync);
        computer.frame(&mut sync);
        let result = computer.finish(CloudStatus::OutOfSync);
        assert!(matches!(result, CloudOpResult::Pushed));
        assert!(computer.is_uploaded("side"));
        assert!(!computer.is_uploaded("main"));
        let status = status_after_upload(computer.dir.path());
        assert!(matches!(status, CloudStatus::OutOfSync));
    }

    /// The hero would be played on one side of the conflict, and the player
    /// would only find out in the Time Vault.
    #[test]
    fn a_conflict_is_asked_about_once_before_the_player_goes_on() {
        for next in [play(), NextStep::Create, NextStep::Delete(HERO.into())] {
            let mut computer = Computer::with_conflict();
            let mut sync = StartSync::new();
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), None);
            computer.finish(CloudStatus::OutOfSync);
            assert_eq!(computer.frame(&mut sync), Some(Ready::SettleConflict));
            assert_eq!(computer.frame(&mut sync), None, "not by itself");
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), Some(Ready::Go(next)));
        }

        // Closing the game doesn't make it worse. A question the player has
        // seen in the Time Vault isn't asked again either.
        for (next, shown) in [(NextStep::Quit, false), (play(), true)] {
            let mut computer = Computer::with_conflict();
            let mut sync = StartSync::new();
            computer.frame(&mut sync);
            computer.finish(CloudStatus::OutOfSync);
            if shown {
                sync.conflict_shown(&computer.conflict());
            }
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), Some(Ready::Go(next)));
        }
    }

    #[test]
    fn a_new_token_starts_over() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::TokenExpired);
        computer.frame(&mut sync);
        assert!(!computer.in_flight);

        computer.config.as_mut().unwrap().token = "new".to_string();
        computer.status = CloudStatus::Linked;
        computer.frame(&mut sync);
        let result = computer.finish(CloudStatus::Linked);
        assert!(matches!(result, CloudOpResult::Fetched));
        computer.frame(&mut sync);
        computer.finish(CloudStatus::Linked);
        assert!(computer.is_uploaded("main"));
    }

    /// With a cloud that takes over a minute to answer, the question came back
    /// after every wait, and the hero never started.
    #[test]
    fn a_repeated_download_asks_only_about_another_version() {
        let mut computer = Computer::with_conflict();
        let mut sync = StartSync::new();
        sync.choose(play());
        computer.frame(&mut sync);
        assert!(sync.downloaded_at.is_none(), "it counts from the end");
        computer.finish(CloudStatus::OutOfSync);
        assert_eq!(computer.frame(&mut sync), Some(Ready::SettleConflict));

        let seen = computer.conflict();
        for (seen, ready) in [
            (seen.clone(), Ready::Go(play())),
            // Playing on here is not another version in the cloud.
            (
                BranchDivergence {
                    local: vec![],
                    ..seen.clone()
                },
                Ready::Go(play()),
            ),
            (
                BranchDivergence {
                    cloud: vec![],
                    ..seen
                },
                Ready::SettleConflict,
            ),
        ] {
            sync.seen = Some(seen);
            sync.downloaded_at = Some(SystemTime::now() - FRESH * 2);
            sync.choose(play());
            assert_eq!(computer.frame(&mut sync), None);
            computer.finish(CloudStatus::OutOfSync);
            assert_eq!(computer.frame(&mut sync), Some(ready));
        }
    }

    /// The conflict is not settled before the upload ends, so the cloud would
    /// have kept the version that the player just replaced.
    #[test]
    fn closing_the_game_waits_for_keep_my_saves() {
        let mut computer = Computer::with_conflict();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        // A download may bring a conflict to settle later, so don't wait.
        sync.choose(NextStep::Quit);
        let quit = Some(Ready::Go(NextStep::Quit));
        assert_eq!(computer.frame(&mut sync), quit);

        computer.finish(CloudStatus::OutOfSync);
        computer.frame(&mut sync);
        computer.in_flight = true;
        sync.choose(NextStep::Quit);
        assert_eq!(computer.frame(&mut sync), None);
        cloud::keep_local(computer.dir.path(), "main", "token").unwrap();
        computer.in_flight = false;
        assert_eq!(computer.frame(&mut sync), quit);
        assert!(computer.is_uploaded("main"));
    }

    /// For example, the backup that "Keep both" makes.
    #[test]
    fn what_the_time_vault_made_is_uploaded_right_away() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        for _ in ["download", "upload"] {
            computer.frame(&mut sync);
            computer.finish(CloudStatus::Linked);
        }
        let tip = computer.repo.list_commits("main").unwrap()[0].id.clone();
        computer.repo.fork_timeline("backup", &tip).unwrap();
        sync.vault_used();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::Linked);
        assert!(computer.is_uploaded("backup"));
    }

    /// Another computer may have uploaded a session in the meantime.
    /// The player goes on with that one, so its conflict can't wait.
    #[test]
    fn the_conflict_of_the_active_timeline_comes_first() {
        let computer = Computer::with_conflict();
        let tip = computer.repo.list_commits("main").unwrap()[0].id.clone();
        for branch in ["a", "z"] {
            computer.repo.fork_timeline(branch, &tip).unwrap();
            computer.play_elsewhere();
            computer.play(branch);
        }
        for branch in ["a", "main", "z"] {
            computer.repo.switch_timeline(branch).unwrap();
            assert_eq!(computer.conflict().branch_name, branch);
        }
    }

    /// The download came, but the save files could not be replaced.
    #[test]
    fn a_cloud_version_that_was_not_loaded_is_not_in_sync() {
        let computer = Computer::new();
        computer.play_elsewhere();
        let status = status_after_upload(computer.dir.path());
        assert!(matches!(status, CloudStatus::OutOfSync), "{status:?}");
    }

    #[test]
    fn a_start_screen_left_open_downloads_again() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::Linked);
        computer.frame(&mut sync);
        computer.finish(CloudStatus::Linked);
        for (age, waits) in [(FRESH / 2, false), (FRESH * 2, true)] {
            sync.downloaded_at = Some(SystemTime::now() - age);
            sync.choose(play());
            assert_eq!(computer.frame(&mut sync).is_none(), waits, "{age:?}");
            assert_eq!(sync.downloading, waits, "{age:?}");
        }

        // Going back and choosing again waits for the same download.
        sync.go_back();
        sync.choose(play());
        computer.finish(CloudStatus::Linked);
        assert!(computer.frame(&mut sync).is_some());
    }

    #[test]
    fn closing_the_game_says_what_is_not_in_the_cloud() {
        let computer = Computer::new();
        let note = |computer: &Computer, linked, status: &CloudStatus| {
            unsent_note(computer.dir.path(), linked, status).unwrap_or_default()
        };
        for (status, reason) in [
            (CloudStatus::Error("no route to host".into()), "not reach"),
            (CloudStatus::TokenExpired, "token"),
            (CloudStatus::Syncing, "not finished"),
        ] {
            let note = note(&computer, true, &status);
            assert!(note.contains(reason), "{note}");
        }
        assert_eq!(note(&computer, false, &CloudStatus::Offline), "");

        cloud::push_all_branches(computer.dir.path(), "token", &mut vec![]).unwrap();
        for status in [CloudStatus::Linked, CloudStatus::Error("late".into())] {
            assert_eq!(note(&computer, true, &status), "");
        }
        let conflict = Computer::with_conflict();
        let note = note(&conflict, true, &CloudStatus::OutOfSync);
        assert!(note.contains("press T"), "{note}");
    }

    /// The last session's upload can still be running.
    #[test]
    fn the_download_waits_for_an_operation_that_is_still_running() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.in_flight = true;
        sync.choose(play());
        assert_eq!(computer.frame(&mut sync), None);
        assert!(!sync.downloading);
        computer.in_flight = false;
        assert_eq!(computer.frame(&mut sync), None);
        assert!(sync.downloading);
    }

    #[test]
    fn a_hero_waits_for_the_download_but_not_for_the_upload() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        sync.choose(play());
        assert_eq!(computer.frame(&mut sync), None);
        computer.finish(CloudStatus::Linked);
        assert_eq!(computer.frame(&mut sync), Some(Ready::Go(play())));
        assert!(computer.in_flight, "the upload has started");
    }

    #[test]
    fn closing_the_game_waits_until_the_cloud_has_everything() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        sync.choose(NextStep::Quit);
        assert_eq!(computer.frame(&mut sync), None);
        computer.finish(CloudStatus::Linked);
        // An upload that has sent nothing yet. A real one could be done before
        // `frame` looks, and then there is nothing left to wait for.
        computer.in_flight = true;
        assert_eq!(computer.frame(&mut sync), None);
        computer.in_flight = false;
        computer.start_next(&mut sync);
        computer.finish(CloudStatus::Linked);
        assert_eq!(computer.frame(&mut sync), Some(Ready::Go(NextStep::Quit)));
        assert!(computer.is_uploaded("main"));

        // Nothing to upload: don't wait for the download either.
        let mut sync = StartSync::new();
        sync.choose(NextStep::Quit);
        assert_eq!(computer.frame(&mut sync), Some(Ready::Go(NextStep::Quit)));
    }

    #[test]
    fn a_failed_download_does_not_hold_the_player_up() {
        for next in [play(), NextStep::Quit] {
            let mut computer = Computer::new();
            let mut sync = StartSync::new();
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), None);
            computer.finish(CloudStatus::Error("no network".to_string()));
            assert_eq!(computer.frame(&mut sync), Some(Ready::Go(next)));
        }
    }

    #[test]
    fn the_player_can_skip_either_wait() {
        for next in [play(), NextStep::Quit] {
            let mut computer = Computer::new();
            let mut sync = StartSync::new();
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), None);
            sync.skip_wait();
            assert_eq!(computer.frame(&mut sync), Some(Ready::Go(next)));
            assert!(computer.in_flight);
        }
    }

    #[test]
    fn without_a_cloud_nothing_waits() {
        let mut computer = Computer::new();
        computer.config = None;
        computer.status = CloudStatus::Offline;
        for next in [play(), NextStep::Quit] {
            let mut sync = StartSync::new();
            sync.choose(next.clone());
            assert_eq!(computer.frame(&mut sync), Some(Ready::Go(next)));
            assert!(!computer.in_flight);
        }
    }

    /// An empty first snapshot in the cloud would make a conflict on the
    /// computer that has the saves.
    #[test]
    fn a_computer_where_nothing_was_played_uploads_nothing() {
        let dir = tempfile::tempdir().unwrap();
        HistoryRepo::init(dir.path()).unwrap();
        assert!(!cloud::has_unsent_snapshots(dir.path()).unwrap());
        assert!(cloud::has_unsent_snapshots(Computer::new().dir.path()).unwrap());
    }
}
