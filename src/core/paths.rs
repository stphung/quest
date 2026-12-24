//! Centralized save path resolution for the quest save directory.

use std::io;
use std::path::PathBuf;

/// Environment variable that overrides the save directory location.
/// Used by test harnesses and fixture tooling to run the game against
/// an isolated state directory instead of the player's real saves.
pub const QUEST_DIR_ENV: &str = "QUEST_DIR";

/// Returns the path to the quest save directory.
///
/// Defaults to `~/.quest`. Set the `QUEST_DIR` environment variable to
/// point at a different directory (must be non-empty).
///
/// All persistence modules must use this function instead of independently
/// calling `dirs::home_dir()` and constructing the path themselves.
pub fn get_quest_dir() -> io::Result<PathBuf> {
    if let Ok(dir) = std::env::var(QUEST_DIR_ENV) {
        if !dir.trim().is_empty() {
            return Ok(PathBuf::from(dir));
        }
    }
    let home_dir = dirs::home_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Could not determine home directory",
        )
    })?;
    Ok(home_dir.join(".quest"))
}

/// Test-only isolation for code that resolves the save directory through
/// [`get_quest_dir`].
#[cfg(test)]
pub(crate) mod test_support {
    use super::QUEST_DIR_ENV;
    use std::path::Path;
    use std::sync::{Mutex, MutexGuard};

    static QUEST_DIR_LOCK: Mutex<()> = Mutex::new(());

    /// Points `QUEST_DIR` at a fresh temp directory until dropped.
    ///
    /// `QUEST_DIR` is process-global and tests run in parallel threads, so
    /// every test that sets it must hold this guard. Without that, one test
    /// clearing the variable can send another test's save to the real
    /// `~/.quest`.
    pub(crate) struct QuestDirGuard {
        dir: tempfile::TempDir,
        saved: Option<String>,
        _lock: MutexGuard<'static, ()>,
    }

    impl QuestDirGuard {
        pub(crate) fn new() -> Self {
            // A failed test poisons the lock; the env var was still restored
            // by its guard, so later tests can carry on.
            let lock = QUEST_DIR_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let saved = std::env::var(QUEST_DIR_ENV).ok();
            let dir = tempfile::tempdir().expect("create temp quest dir");
            std::env::set_var(QUEST_DIR_ENV, dir.path());
            Self {
                dir,
                saved,
                _lock: lock,
            }
        }

        pub(crate) fn path(&self) -> &Path {
            self.dir.path()
        }
    }

    impl Drop for QuestDirGuard {
        // Runs before the fields drop, so the lock is still held here.
        fn drop(&mut self) {
            match &self.saved {
                Some(v) => std::env::set_var(QUEST_DIR_ENV, v),
                None => std::env::remove_var(QUEST_DIR_ENV),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Env vars are process-global, so override, empty, and fallback cases
    /// share one test, holding the guard that serializes `QUEST_DIR` users.
    #[test]
    fn test_quest_dir_env_override() {
        let guard = test_support::QuestDirGuard::new();
        assert_eq!(get_quest_dir().unwrap(), guard.path());

        std::env::set_var(QUEST_DIR_ENV, "/tmp/quest-test-override");
        assert_eq!(
            get_quest_dir().unwrap(),
            PathBuf::from("/tmp/quest-test-override")
        );

        // Empty and whitespace-only values fall back to the default.
        std::env::set_var(QUEST_DIR_ENV, "");
        let dir = get_quest_dir().unwrap();
        assert!(dir.ends_with(".quest"), "got {dir:?}");
        std::env::set_var(QUEST_DIR_ENV, "   ");
        assert!(get_quest_dir().unwrap().ends_with(".quest"));

        std::env::remove_var(QUEST_DIR_ENV);
        assert!(get_quest_dir().unwrap().ends_with(".quest"));
    }
}
