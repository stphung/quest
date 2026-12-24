//! Cloud sync on the start screen: get the newest saves, then upload what the
//! cloud doesn't have yet.
//!
//! The player can go on at any time. Starting a hero waits for the download,
//! and closing the game waits for the upload, but one key skips either wait.

use super::cloud_ops::{spawn_cloud_pull, spawn_cloud_push};
use crate::history::cloud::{has_unsent_snapshots, CloudConfig, CloudOpResult, CloudStatus};
use std::path::Path;
use std::sync::mpsc::Sender;

/// What the player chose to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextStep {
    /// Play the hero in this file.
    Play(String),
    /// Close the game.
    Quit,
}

/// The start screen's sync, from when it opens until the player leaves it.
pub struct StartSync {
    download_due: bool,
    downloading: bool,
    upload_due: bool,
    skip_wait: bool,
    /// Set this when the player makes a choice. [`Self::take_ready`] returns it
    /// once nothing is left to wait for.
    pub next: Option<NextStep>,
}

impl StartSync {
    pub fn new() -> Self {
        Self {
            download_due: true,
            downloading: false,
            upload_due: true,
            skip_wait: false,
            next: None,
        }
    }

    /// Start the next cloud operation unless one is running. Call this every
    /// frame, after the result of the last one was applied.
    ///
    /// An upload needs a finished download with no conflict left. Otherwise
    /// the cloud would refuse it. Each happens at most once, so an error stays
    /// on the screen.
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
        self.downloading = false;
        let Some(config) = config else {
            self.download_due = false;
            return;
        };
        if self.download_due {
            self.download_due = false;
            self.downloading = true;
            *status = CloudStatus::Syncing;
            spawn_cloud_pull(op_in_flight, tx, quest_dir, &config.token);
        } else if self.upload_due && matches!(status, CloudStatus::Linked) {
            self.upload_due = false;
            if has_unsent_snapshots(quest_dir).unwrap_or(false) {
                *status = CloudStatus::Syncing;
                spawn_cloud_push(op_in_flight, tx, quest_dir, &config.token);
            }
        }
    }

    /// Carry out the player's choice now, whatever is still running.
    pub fn skip_wait(&mut self, next: NextStep) {
        self.next = Some(next);
        self.skip_wait = true;
    }

    /// The player's choice, once it can be carried out. Call this after
    /// [`Self::start_next`].
    ///
    /// A hero waits for the download only. Closing the game waits while
    /// something runs and the cloud lacks a snapshot.
    pub fn take_ready(&mut self, quest_dir: &Path, op_in_flight: bool) -> Option<NextStep> {
        let wait = match self.next.as_ref()? {
            NextStep::Play(_) => self.download_due || self.downloading,
            NextStep::Quit => op_in_flight && has_unsent_snapshots(quest_dir).unwrap_or(false),
        };
        if wait && !self.skip_wait {
            None
        } else {
            self.skip_wait = false;
            self.next.take()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::cloud::{self, REMOTE_NAME};
    use crate::history::HistoryRepo;
    use std::sync::mpsc::{channel, Receiver};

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

        fn play(&self, progress: &str) {
            std::fs::write(self.dir.path().join("hero.json"), progress).unwrap();
            self.repo.commit_raw(progress).unwrap();
        }

        /// One frame of the start screen, up to the choice.
        fn frame(&mut self, sync: &mut StartSync) -> Option<NextStep> {
            sync.start_next(
                self.dir.path(),
                self.config.as_ref(),
                &mut self.status,
                &mut self.in_flight,
                &self.tx,
            );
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

        fn is_uploaded(&self) -> bool {
            let tip = |path: &Path| {
                let repo = git2::Repository::open(path).unwrap();
                let tip = repo.refname_to_id("refs/heads/main");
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

        assert!(!computer.is_uploaded());
        computer.frame(&mut sync);
        assert!(matches!(computer.status, CloudStatus::Syncing));
        let result = computer.finish(CloudStatus::Linked);
        assert!(matches!(result, CloudOpResult::Pushed));
        assert!(computer.is_uploaded());

        computer.play("b");
        computer.frame(&mut sync);
        assert!(!computer.in_flight, "that is for the next visit");
    }

    /// Otherwise it would try again every frame, or upload blindly.
    #[test]
    fn nothing_is_uploaded_after_an_error_or_with_a_conflict_open() {
        for status in [
            CloudStatus::Error("no network".to_string()),
            CloudStatus::OutOfSync,
        ] {
            let mut computer = Computer::new();
            let mut sync = StartSync::new();
            computer.frame(&mut sync);
            computer.finish(status);
            computer.frame(&mut sync);
            assert!(!computer.in_flight);
            assert!(!computer.is_uploaded());
        }

        // The player settles the conflict in the Time Vault.
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.frame(&mut sync);
        computer.finish(CloudStatus::OutOfSync);
        computer.frame(&mut sync);
        computer.status = CloudStatus::Linked;
        computer.frame(&mut sync);
        assert!(matches!(
            computer.finish(CloudStatus::Linked),
            CloudOpResult::Pushed
        ));
    }

    /// The last session's upload can still be running.
    #[test]
    fn the_download_waits_for_an_operation_that_is_still_running() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        computer.in_flight = true;
        sync.next = Some(NextStep::Play("hero.json".to_string()));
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
        let play = NextStep::Play("hero.json".to_string());
        sync.next = Some(play.clone());
        assert_eq!(computer.frame(&mut sync), None);
        computer.finish(CloudStatus::Linked);
        assert_eq!(computer.frame(&mut sync), Some(play));
        assert!(computer.in_flight, "the upload has started");
    }

    #[test]
    fn closing_the_game_waits_until_the_cloud_has_everything() {
        let mut computer = Computer::new();
        let mut sync = StartSync::new();
        sync.next = Some(NextStep::Quit);
        assert_eq!(computer.frame(&mut sync), None);
        computer.finish(CloudStatus::Linked);
        assert_eq!(computer.frame(&mut sync), None);
        computer.finish(CloudStatus::Linked);
        assert_eq!(computer.frame(&mut sync), Some(NextStep::Quit));
        assert!(computer.is_uploaded());

        // Nothing to upload: don't wait for the download either.
        let mut sync = StartSync::new();
        sync.next = Some(NextStep::Quit);
        assert_eq!(computer.frame(&mut sync), Some(NextStep::Quit));
    }

    #[test]
    fn a_failed_download_does_not_hold_the_player_up() {
        for next in [NextStep::Play("hero.json".to_string()), NextStep::Quit] {
            let mut computer = Computer::new();
            let mut sync = StartSync::new();
            sync.next = Some(next.clone());
            assert_eq!(computer.frame(&mut sync), None);
            computer.finish(CloudStatus::Error("no network".to_string()));
            assert_eq!(computer.frame(&mut sync), Some(next));
        }
    }

    #[test]
    fn the_player_can_skip_either_wait() {
        for next in [NextStep::Play("hero.json".to_string()), NextStep::Quit] {
            let mut computer = Computer::new();
            let mut sync = StartSync::new();
            sync.next = Some(next.clone());
            assert_eq!(computer.frame(&mut sync), None);
            sync.skip_wait(next.clone());
            assert_eq!(computer.frame(&mut sync), Some(next));
            assert!(computer.in_flight);
        }
    }

    #[test]
    fn without_a_cloud_nothing_waits() {
        let mut computer = Computer::new();
        computer.config = None;
        computer.status = CloudStatus::Offline;
        for next in [NextStep::Play("hero.json".to_string()), NextStep::Quit] {
            let mut sync = StartSync::new();
            sync.next = Some(next.clone());
            assert_eq!(computer.frame(&mut sync), Some(next));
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
