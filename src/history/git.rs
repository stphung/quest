//! Time Vault git repository backend.
//!
//! `HistoryRepo` wraps `git2::Repository` to provide high-level operations for
//! save-state versioning: initializing a repo, committing snapshots, listing
//! branches/commits, and restoring to earlier states.

use std::cell::RefCell;
use std::path::Path;

use git2::{
    BranchType, Commit, IndexAddOption, ObjectType, Oid, Repository, Signature, StatusOptions,
};

use super::types::{CommitInfo, CommitMetadata, SaveEvent, TimelineInfo};
use crate::core::save_file::complete_save;

// ── HistoryError ────────────────────────────────────────────────────────

/// Errors produced by history git operations.
#[derive(Debug)]
pub enum HistoryError {
    /// A required file could not be written before taking a snapshot.
    SaveFailed,
    /// An underlying libgit2 error.
    Git(git2::Error),
    /// `commit()` was called but no files had changed.
    NothingToCommit,
    /// A branch name was not found.
    BranchNotFound(String),
    /// A commit SHA was not found.
    CommitNotFound(String),
    /// A branch name failed validation.
    InvalidBranchName(String),
    /// A branch with this name already exists.
    BranchAlreadyExists(String),
}

/// Move the active timeline to `commit` and replace the save files with it.
///
/// If this fails, the timeline still ends where it did.
pub(super) fn replace_saves(
    repo: &Repository,
    commit: &git2::Commit<'_>,
) -> Result<(), git2::Error> {
    let _guard = check_unlocked(repo)?;
    write_saves(repo, commit)?;
    repo.reset(commit.as_object(), git2::ResetType::Mixed, None)
}

/// Where `quest update` copies the saves to.
const BACKUPS: &str = "backups";

/// Replace the save files with those of `commit`. The caller then moves HEAD.
///
/// The player relies on the backups of `quest update` to go back by hand, so
/// this never takes one away, whatever the snapshot holds.
fn write_saves(repo: &Repository, commit: &Commit<'_>) -> Result<(), git2::Error> {
    let files = tree_with_backups(repo, commit)?;
    let mut force = git2::build::CheckoutBuilder::new();
    repo.checkout_tree(files.as_object(), Some(force.force()))
}

/// The files of `commit`, with the backups of the current snapshot added.
fn tree_with_backups<'r>(
    repo: &'r Repository,
    commit: &Commit<'_>,
) -> Result<git2::Tree<'r>, git2::Error> {
    let backups = |tree: &git2::Tree<'_>| {
        let entry = tree.get_name(BACKUPS)?;
        repo.find_tree(entry.id()).ok()
    };
    let target = commit.tree()?;
    let current = repo.head()?.peel_to_tree()?;
    let Some(kept) = backups(&current) else {
        return repo.find_tree(target.id());
    };
    let mut all = repo.treebuilder(backups(&target).as_ref())?;
    for entry in kept.iter() {
        all.insert(entry.name_bytes(), entry.id(), entry.filemode())?;
    }
    let mut files = repo.treebuilder(Some(&target))?;
    files.insert(BACKUPS, all.write()?, git2::FileMode::Tree.into())?;
    repo.find_tree(files.write()?)
}

/// Fail if another program, or a game that was killed, has locked the history.
///
/// Hold the returned guard until the replacement is finished so no regular save
/// can start halfway through. Git replaces the files first and only then
/// notices the lock. That looks as if nothing had changed, so the game would
/// keep its old progress and save it over the new files.
pub(super) fn check_unlocked(repo: &Repository) -> Result<std::fs::File, git2::Error> {
    let active = repo.find_reference("HEAD").and_then(|head| {
        let target = head.symbolic_target()?;
        Ok(target.map(str::to_string))
    });
    let active = active.ok().flatten();
    for name in ["index", "HEAD"].into_iter().chain(active.as_deref()) {
        check_file_unlocked(repo, name)?;
    }
    complete_save(save_dir(repo)?).map_err(|e| git2::Error::from_str(&e.to_string()))
}

fn save_dir(repo: &Repository) -> Result<&Path, git2::Error> {
    repo.workdir()
        .ok_or_else(|| git2::Error::from_str("missing save directory"))
}

/// Fail if this file of the history, such as `refs/heads/main`, is locked.
pub(super) fn check_file_unlocked(repo: &Repository, name: &str) -> Result<(), git2::Error> {
    let lock = repo.path().join(format!("{name}.lock"));
    if !lock.exists() {
        return Ok(());
    }
    // The same text as git's own, for `locked_note()`.
    let text = format!("{LOCKED}'{}' for writing", lock.display());
    Err(git2::Error::from_str(&text))
}

/// How git starts the error text for a file that is locked. The path of the lock
/// file comes next, in quotes.
const LOCKED: &str = "failed to lock file ";

/// What the player can do if `error` says that the history is locked.
///
/// The game never deletes a lock file itself. A program that was killed leaves
/// the same empty file behind as one that is still at work, and nothing in it,
/// or its age, tells which.
pub fn locked_note(error: &str) -> Option<String> {
    let (_, path) = error.split_once(LOCKED)?;
    let path = path.strip_prefix('\'')?;
    let end = path.rfind(".lock'")? + ".lock".len();
    Some(format!(
        "The save history is locked by {}. If no other program is using your saves, \
         delete this file.",
        &path[..end]
    ))
}

impl HistoryError {
    /// The error in words that help the player.
    pub fn explain(&self) -> String {
        let text = self.to_string();
        locked_note(&text).unwrap_or(text)
    }
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HistoryError::SaveFailed => write!(f, "Save failed. Check disk space and permissions."),
            HistoryError::Git(e) => write!(f, "git error: {e}"),
            HistoryError::NothingToCommit => write!(f, "nothing to commit"),
            HistoryError::BranchNotFound(name) => write!(f, "branch not found: {name}"),
            HistoryError::CommitNotFound(id) => write!(f, "commit not found: {id}"),
            HistoryError::InvalidBranchName(name) => {
                write!(f, "invalid branch name: {name}")
            }
            HistoryError::BranchAlreadyExists(name) => {
                write!(f, "branch already exists: {name}")
            }
        }
    }
}

impl std::error::Error for HistoryError {}

impl From<git2::Error> for HistoryError {
    fn from(e: git2::Error) -> Self {
        HistoryError::Git(e)
    }
}

// ── HistoryRepo ─────────────────────────────────────────────────────────

/// Starts the message of a commit made by [`HistoryRepo::restore_to`].
const RESTORED_PREFIX: &str = "Restored: ";

/// A git repository used for save-state history tracking.
pub struct HistoryRepo {
    repo: Repository,
    /// What the player hasn't been told yet.
    news: RefCell<Option<String>>,
    /// Why the last snapshot failed. The save files hold progress that no
    /// snapshot has, until the next one succeeds.
    snapshot_error: RefCell<Option<String>>,
}

impl HistoryRepo {
    /// Initialize or open a git repository at `quest_dir`.
    ///
    /// If the directory does not yet contain a `.git/` folder, a new repository
    /// is created, all files are staged, and an initial commit is recorded.
    /// The default branch is renamed to "main" if it was created as "master".
    pub fn init(quest_dir: &Path) -> Result<Self, HistoryError> {
        std::fs::create_dir_all(quest_dir).map_err(|e| git2::Error::from_str(&e.to_string()))?;
        let _guard = complete_save(quest_dir).map_err(|_| HistoryError::SaveFailed)?;
        let is_new = !quest_dir.join(".git").exists();

        let repo = if is_new {
            Repository::init(quest_dir)?
        } else {
            Repository::open(quest_dir)?
        };

        // Not in .gitignore: changing that file would count as progress that is
        // in no snapshot, and the next download would become a conflict.
        repo.add_ignore_rule(crate::core::save_file::TEMP_IGNORE_RULE)?;

        // Ensure .gitignore exists with .cloud.json excluded.
        Self::ensure_gitignore(quest_dir);

        if is_new {
            // Stage everything.
            let mut index = repo.index()?;
            index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
            index.write()?;

            let tree_oid = index.write_tree()?;
            let tree = repo.find_tree(tree_oid)?;
            let sig = Self::signature()?;

            repo.commit(
                Some("HEAD"),
                &sig,
                &sig,
                "Initialize save history",
                &tree,
                &[],
            )?;

            // Rename master -> main if needed.
            if let Ok(mut master) = repo.find_branch("master", BranchType::Local) {
                master.rename("main", true)?;
            }
        }

        // If .cloud.json was previously tracked, remove it from the index.
        if let Ok(mut index) = repo.index() {
            if index
                .get_path(std::path::Path::new(".cloud.json"), 0)
                .is_some()
            {
                let _ = index.remove_path(std::path::Path::new(".cloud.json"));
                let _ = index.write();
            }
        }

        Ok(Self {
            repo,
            news: RefCell::new(None),
            snapshot_error: RefCell::new(None),
        })
    }

    /// Tell the player something about the history. The game says that there is
    /// news until the Time Vault, or the end of the game, has shown it.
    pub fn add_news(&self, text: String) {
        *self.news.borrow_mut() = Some(text);
    }

    /// The news, which the caller must show.
    pub fn take_news(&self) -> Option<String> {
        self.news.borrow_mut().take()
    }

    /// Whether the player should open the Time Vault, which says why.
    pub fn needs_attention(&self) -> bool {
        self.news.borrow().is_some() || self.snapshot_error.borrow().is_some()
    }

    /// Why the last snapshot failed, if it did.
    pub fn snapshot_error(&self) -> Option<String> {
        self.snapshot_error.borrow().clone()
    }

    /// Ensure a `.gitignore` exists that excludes `.cloud.json`.
    fn ensure_gitignore(quest_dir: &Path) {
        let path = quest_dir.join(".gitignore");
        let entry = ".cloud.json";

        if path.exists() {
            if let Ok(contents) = std::fs::read_to_string(&path) {
                if contents.lines().any(|l| l.trim() == entry) {
                    return; // Already present.
                }
                // Append the entry.
                let sep = if contents.ends_with('\n') { "" } else { "\n" };
                let _ = std::fs::write(&path, format!("{contents}{sep}{entry}\n"));
            }
        } else {
            let _ = std::fs::write(&path, format!("{entry}\n"));
        }
    }

    /// Stage all changes and create a commit with a formatted message.
    ///
    /// Returns `Err(HistoryError::NothingToCommit)` if nothing changed since the
    /// last commit. A new backup alone doesn't count.
    pub fn commit(&self, event: &SaveEvent, meta: &CommitMetadata) -> Result<(), HistoryError> {
        let message = event.commit_message(
            meta.level,
            meta.prestige,
            meta.zone_id,
            meta.subzone_id,
            meta.play_time_seconds,
            &meta.character_name,
        );
        self.commit_raw(&message)
    }

    /// Create a commit with a raw message string.
    ///
    /// For when no hero's metadata is available. Returns
    /// [`HistoryError::NothingToCommit`] if there are no changes.
    pub fn commit_raw(&self, message: &str) -> Result<(), HistoryError> {
        let result = self.add_commit(message);
        *self.snapshot_error.borrow_mut() = match &result {
            Ok(()) | Err(HistoryError::NothingToCommit) => None,
            Err(error) => Some(format!("The last snapshot failed. {}", error.explain())),
        };
        result
    }

    fn add_commit(&self, message: &str) -> Result<(), HistoryError> {
        let _guard = complete_save(save_dir(&self.repo)?).map_err(|_| HistoryError::SaveFailed)?;
        if !self.has_changes()? {
            return Err(HistoryError::NothingToCommit);
        }
        // For this file, git's own error doesn't say which one it is.
        check_file_unlocked(&self.repo, "index")?;

        let mut index = self.repo.index()?;
        index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
        index.write()?;

        let tree_oid = index.write_tree()?;
        let tree = self.repo.find_tree(tree_oid)?;
        let sig = Self::signature()?;

        let parent = self.head_commit()?;
        self.repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])?;

        Ok(())
    }

    /// List all branches with head commit info.
    ///
    /// The currently active branch is listed first, then the rest
    /// alphabetically.
    pub fn list_branches(&self) -> Result<Vec<TimelineInfo>, HistoryError> {
        let head_ref = self.repo.head().ok();
        let active_branch = head_ref
            .as_ref()
            .and_then(|r| r.shorthand().ok().map(|s| s.to_string()));

        let mut branches: Vec<TimelineInfo> = Vec::new();

        for branch_result in self.repo.branches(Some(BranchType::Local))? {
            let (branch, _) = branch_result?;
            let name = branch.name().unwrap_or("(unnamed)").to_string();
            let is_active = active_branch.as_deref() == Some(&name);

            let head_commit = branch
                .get()
                .peel_to_commit()
                .ok()
                .map(|c| self.commit_to_info(&c));

            branches.push(TimelineInfo {
                name,
                is_active,
                head_commit,
            });
        }

        // Sort: active first, then alphabetically.
        branches.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then_with(|| a.name.cmp(&b.name))
        });

        Ok(branches)
    }

    /// List commits on a branch, newest first.
    pub fn list_commits(&self, branch_name: &str) -> Result<Vec<CommitInfo>, HistoryError> {
        let branch = self
            .repo
            .find_branch(branch_name, BranchType::Local)
            .map_err(|_| HistoryError::BranchNotFound(branch_name.to_string()))?;

        let branch_oid = branch
            .get()
            .target()
            .ok_or_else(|| HistoryError::BranchNotFound(branch_name.to_string()))?;

        let mut revwalk = self.repo.revwalk()?;
        revwalk.push(branch_oid)?;
        revwalk.set_sorting(git2::Sort::TIME | git2::Sort::TOPOLOGICAL)?;

        let mut commits = Vec::new();
        for oid_result in revwalk {
            let oid = oid_result?;
            let commit = self.repo.find_commit(oid)?;
            commits.push(self.commit_to_info(&commit));
        }

        Ok(commits)
    }

    /// Bring back the saves from the given commit, as a new commit on top of
    /// the current branch.
    ///
    /// The branch never moves backwards. If it did, it would look out of date
    /// next to a cloud copy that already has the later commits, and the next
    /// pull would undo the restore (#843). It also keeps the later snapshots,
    /// so a restore can itself be undone.
    pub fn restore_to(&self, commit_id: &str) -> Result<(), HistoryError> {
        let oid = self.resolve_commit_id(commit_id)?;
        let target = self
            .repo
            .find_commit(oid)
            .map_err(|_| HistoryError::CommitNotFound(commit_id.to_string()))?;
        let head = self.head_commit()?;

        let files = tree_with_backups(&self.repo, &target)?;
        let restored = if files.id() == head.tree_id() {
            head
        } else {
            let sig = Self::signature()?;
            // Keep the target's suffix: it describes the restored save.
            let original = target.message().unwrap_or("");
            let original = original.strip_prefix(RESTORED_PREFIX).unwrap_or(original);
            let message = format!("{RESTORED_PREFIX}{original}");
            // Not committed to HEAD here: the reset below moves the branch and
            // needs the old HEAD to know which files to remove.
            let oid = self
                .repo
                .commit(None, &sig, &sig, &message, &files, &[&head])?;
            self.repo.find_commit(oid)?
        };
        replace_saves(&self.repo, &restored)?;

        Ok(())
    }

    /// The commit at the end of the active branch.
    pub fn head_id(&self) -> Option<String> {
        self.head_commit()
            .ok()
            .map(|commit| commit.id().to_string())
    }

    /// Create a new branch at the given commit and check it out.
    ///
    /// Validates the branch name, ensures no duplicate exists, creates the
    /// branch pointing at `commit_id`, and performs a hard checkout.
    pub fn fork_timeline(&self, branch_name: &str, commit_id: &str) -> Result<(), HistoryError> {
        validate_branch_name(branch_name)?;
        let _guard = check_unlocked(&self.repo)?;

        // Check for duplicate.
        if self
            .repo
            .find_branch(branch_name, BranchType::Local)
            .is_ok()
        {
            return Err(HistoryError::BranchAlreadyExists(branch_name.to_string()));
        }

        let oid = self.resolve_commit_id(commit_id)?;
        let commit = self
            .repo
            .find_commit(oid)
            .map_err(|_| HistoryError::CommitNotFound(commit_id.to_string()))?;

        // Create the branch at the target commit.
        self.repo.branch(branch_name, &commit, false)?;

        // Check out the new branch.
        let refname = format!("refs/heads/{branch_name}");
        write_saves(&self.repo, &commit)?;
        self.repo.set_head(&refname)?;
        self.repo
            .reset(commit.as_object(), git2::ResetType::Mixed, None)?;

        Ok(())
    }

    /// Switch to an existing branch.
    ///
    /// Verifies the branch exists, updates HEAD, and performs a hard checkout.
    pub fn switch_timeline(&self, branch_name: &str) -> Result<(), HistoryError> {
        // Verify branch exists.
        let commit = self
            .repo
            .find_branch(branch_name, BranchType::Local)
            .map_err(|_| HistoryError::BranchNotFound(branch_name.to_string()))?
            .get()
            .peel_to_commit()?;
        let _guard = check_unlocked(&self.repo)?;

        let refname = format!("refs/heads/{branch_name}");
        write_saves(&self.repo, &commit)?;
        self.repo.set_head(&refname)?;
        self.repo
            .reset(commit.as_object(), git2::ResetType::Mixed, None)?;

        Ok(())
    }

    /// Delete a branch.
    ///
    /// Rejects deletion of "main" and the currently active branch.
    pub fn delete_timeline(&self, branch_name: &str) -> Result<(), HistoryError> {
        if branch_name == "main" {
            return Err(HistoryError::InvalidBranchName(
                "cannot delete main".to_string(),
            ));
        }

        // Check if it's the active branch.
        let head_ref = self.repo.head().ok();
        let active = head_ref
            .as_ref()
            .and_then(|r| r.shorthand().ok().map(|s| s.to_string()));
        if active.as_deref() == Some(branch_name) {
            return Err(HistoryError::InvalidBranchName(
                "cannot delete active branch".to_string(),
            ));
        }

        let mut branch = self
            .repo
            .find_branch(branch_name, BranchType::Local)
            .map_err(|_| HistoryError::BranchNotFound(branch_name.to_string()))?;

        branch.delete()?;
        Ok(())
    }

    // ── Private helpers ─────────────────────────────────────────────────

    /// The committer/author signature used for all history commits.
    fn signature() -> Result<Signature<'static>, git2::Error> {
        Signature::now("Quest", "quest@localhost")
    }

    /// Whether the save folder holds anything that the last snapshot lacks.
    ///
    /// New files in `backups/` don't count, because `quest update` makes them
    /// without anything being played. Counted, they would turn newer saves in
    /// the cloud into a conflict. They stay in the folder and join the next
    /// snapshot. Any other change counts, also one to an older backup.
    fn has_changes(&self) -> Result<bool, HistoryError> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true).recurse_untracked_dirs(true);
        let statuses = self.repo.statuses(Some(&mut opts))?;
        let new_backup = |file: &git2::StatusEntry<'_>| {
            let folder = file.path_bytes().split(|&byte| byte == b'/').next();
            file.status() == git2::Status::WT_NEW && folder == Some(BACKUPS.as_bytes())
        };
        let changed = statuses.iter().any(|file| !new_backup(&file));
        Ok(changed)
    }

    /// Get the HEAD commit.
    fn head_commit(&self) -> Result<Commit<'_>, HistoryError> {
        let head = self.repo.head()?;
        let commit = head.peel_to_commit()?;
        Ok(commit)
    }

    /// Convert a `git2::Commit` into a `CommitInfo`.
    fn commit_to_info(&self, commit: &Commit<'_>) -> CommitInfo {
        let id = format!("{:.7}", commit.id());
        let message = commit.message().unwrap_or("").to_string();
        let timestamp = commit.time().seconds();

        let (level, prestige, zone, playtime) = parse_commit_suffix(&message);

        CommitInfo {
            id,
            message,
            timestamp,
            level,
            prestige,
            zone,
            playtime,
        }
    }

    /// Resolve a short or full commit id string to an Oid.
    fn resolve_commit_id(&self, commit_id: &str) -> Result<Oid, HistoryError> {
        // Try exact OID first.
        if let Ok(oid) = Oid::from_str(commit_id) {
            if self.repo.find_commit(oid).is_ok() {
                return Ok(oid);
            }
        }

        // Try as a prefix (short SHA).
        let obj = self
            .repo
            .revparse_single(commit_id)
            .map_err(|_| HistoryError::CommitNotFound(commit_id.to_string()))?;

        obj.peel(ObjectType::Commit)
            .map(|o| o.id())
            .map_err(|_| HistoryError::CommitNotFound(commit_id.to_string()))
    }
}

// ── Branch name validation ──────────────────────────────────────────────

/// Validate a branch name for use as a timeline name.
///
/// Rules: lowercase letters, digits, hyphens, underscores only; max 16 chars;
/// cannot be empty, "main", or start with a hyphen.
pub fn validate_branch_name(name: &str) -> Result<(), HistoryError> {
    if name.is_empty() {
        return Err(HistoryError::InvalidBranchName(
            "name cannot be empty".to_string(),
        ));
    }
    if name.len() > 16 {
        return Err(HistoryError::InvalidBranchName(
            "name too long (max 16 chars)".to_string(),
        ));
    }
    if name == "main" {
        return Err(HistoryError::InvalidBranchName(
            "cannot use reserved name 'main'".to_string(),
        ));
    }
    if name.starts_with('-') {
        return Err(HistoryError::InvalidBranchName(
            "name cannot start with a hyphen".to_string(),
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(HistoryError::InvalidBranchName(
            "only lowercase letters, digits, hyphens, underscores".to_string(),
        ));
    }
    Ok(())
}

// ── Commit suffix parsing ───────────────────────────────────────────────

/// Parse the suffix portion of a commit message to extract level, prestige,
/// zone, and playtime.
///
/// Expected format after " | ": `Lv{N} P{N} Z{N}-{N} {N}h{NN}m`
///
/// Returns `(level, prestige, zone, playtime_seconds)` with zeros for
/// any values that cannot be parsed.
pub fn parse_commit_suffix(message: &str) -> (u32, u64, u32, u64) {
    let suffix = match message.split(" | ").nth(1) {
        Some(s) => s,
        None => return (0, 0, 0, 0),
    };

    let mut level = 0u32;
    let mut prestige = 0u64;
    let mut zone = 0u32;
    let mut playtime = 0u64;

    for token in suffix.split_whitespace() {
        if let Some(rest) = token.strip_prefix("Lv") {
            if let Ok(n) = rest.parse::<u32>() {
                level = n;
            }
        } else if let Some(rest) = token.strip_prefix('P') {
            // Must start with digit to avoid matching other P-words.
            if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                if let Ok(n) = rest.parse::<u64>() {
                    prestige = n;
                }
            }
        } else if let Some(rest) = token.strip_prefix('Z') {
            // Parse "Z2-3" -> zone 2 (we store zone_id, not subzone).
            if let Some(dash_pos) = rest.find('-') {
                if let Ok(n) = rest[..dash_pos].parse::<u32>() {
                    zone = n;
                }
            }
        } else if token.contains('h') && token.ends_with('m') {
            // Parse "2h15m" -> playtime in seconds.
            playtime = parse_playtime(token);
        }
    }

    (level, prestige, zone, playtime)
}

/// Parse a playtime string like "2h15m" into seconds.
fn parse_playtime(s: &str) -> u64 {
    let Some(h_pos) = s.find('h') else {
        return 0;
    };
    let hours: u64 = s[..h_pos].parse().unwrap_or(0);
    let minutes_str = &s[h_pos + 1..];
    let minutes: u64 = minutes_str
        .strip_suffix('m')
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    hours * 3600 + minutes * 60
}

// ── Unit tests ──────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_suffix_basic() {
        let (level, prestige, zone, playtime) =
            parse_commit_suffix("Level up to 18 | Lv18 P0 Z2-3 2h15m");
        assert_eq!(level, 18);
        assert_eq!(prestige, 0);
        assert_eq!(zone, 2);
        assert_eq!(playtime, 8100);
    }

    #[test]
    fn parse_commit_suffix_reads_a_prestige_rank_past_32_bits() {
        let (_, prestige, _, _) = parse_commit_suffix("Autosave | Lv9 P5000000000 Z2-3 1h00m");
        assert_eq!(prestige, 5_000_000_000);
    }

    #[test]
    fn parse_suffix_missing() {
        let (level, prestige, zone, playtime) = parse_commit_suffix("Initialize save history");
        assert_eq!(level, 0);
        assert_eq!(prestige, 0);
        assert_eq!(zone, 0);
        assert_eq!(playtime, 0);
    }

    #[test]
    fn parse_suffix_large_values() {
        let (level, prestige, zone, playtime) =
            parse_commit_suffix("Manual save | Lv50 P20 Z8-4 45h10m");
        assert_eq!(level, 50);
        assert_eq!(prestige, 20);
        assert_eq!(zone, 8);
        assert_eq!(playtime, 162600);
    }

    #[test]
    fn parse_playtime_zero() {
        assert_eq!(parse_playtime("0h00m"), 0);
    }

    #[test]
    fn parse_playtime_minutes_only() {
        assert_eq!(parse_playtime("0h30m"), 1800);
    }

    #[test]
    fn validate_name_valid() {
        assert!(validate_branch_name("my-save").is_ok());
        assert!(validate_branch_name("run_2").is_ok());
        assert!(validate_branch_name("abc").is_ok());
        assert!(validate_branch_name("a1b2c3d4e5f6g7h8").is_ok()); // 16 chars
    }

    #[test]
    fn validate_name_empty() {
        assert!(validate_branch_name("").is_err());
    }

    #[test]
    fn validate_name_too_long() {
        assert!(validate_branch_name("a1b2c3d4e5f6g7h8x").is_err()); // 17 chars
    }

    #[test]
    fn validate_name_main() {
        assert!(validate_branch_name("main").is_err());
    }

    #[test]
    fn validate_name_leading_hyphen() {
        assert!(validate_branch_name("-foo").is_err());
    }

    #[test]
    fn validate_name_uppercase() {
        assert!(validate_branch_name("MyBranch").is_err());
    }

    #[test]
    fn validate_name_spaces() {
        assert!(validate_branch_name("my branch").is_err());
    }

    /// Git's own error text must name the file, too.
    #[test]
    fn a_locked_history_names_the_file_to_delete() {
        let dir = tempfile::tempdir().unwrap();
        let vault = HistoryRepo::init(dir.path()).unwrap();
        for (name, blocks_snapshots) in [
            ("index.lock", true),
            ("refs/heads/main.lock", true),
            ("HEAD.lock", false),
        ] {
            let lock = vault.repo.path().join(name);
            std::fs::write(dir.path().join("hero.json"), name).unwrap();
            std::fs::write(&lock, "").unwrap();
            let result = vault.commit_raw("snapshot");
            assert_eq!(result.is_err(), blocks_snapshots, "{name}");
            assert_eq!(vault.needs_attention(), blocks_snapshots, "{name}");
            let checked = HistoryError::Git(check_unlocked(&vault.repo).unwrap_err());
            let notes = result.err().map(|error| error.explain());
            for note in notes.into_iter().chain([checked.explain()]) {
                let path = lock.display().to_string();
                assert!(note.contains(&path), "{note}");
                assert!(note.contains("delete this file"), "{note}");
            }
            assert!(lock.exists(), "a program may still hold it");

            // The next snapshot has what the last one could not take.
            std::fs::remove_file(&lock).unwrap();
            assert_eq!(vault.commit_raw("snapshot").is_ok(), blocks_snapshots);
            assert_eq!(vault.snapshot_error(), None);
            assert!(!vault.has_changes().unwrap(), "{name}");
        }
    }

    /// Every way to load other saves used to delete the backups that `quest
    /// update` had made since.
    #[test]
    fn loading_older_saves_keeps_the_update_backups() {
        type Load = fn(&HistoryRepo, &str);
        let ways: [(&str, Load); 4] = [
            ("restore", |vault, old| vault.restore_to(old).unwrap()),
            ("fork", |vault, old| {
                vault.fork_timeline("new", old).unwrap()
            }),
            ("switch", |vault, _| vault.switch_timeline("old").unwrap()),
            ("pull", |vault, old| {
                let commit = vault.repo.find_commit(Oid::from_str(old).unwrap());
                replace_saves(&vault.repo, &commit.unwrap()).unwrap();
            }),
        ];
        for (way, load) in ways {
            let dir = tempfile::tempdir().unwrap();
            let write = |file: &str, text: &str| {
                let path = dir.path().join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            };
            let read = |file: &str| std::fs::read_to_string(dir.path().join(file)).ok();
            write("hero.json", "old");
            write("backups/1/hero.json", "first backup");
            let vault = HistoryRepo::init(dir.path()).unwrap();
            let old = vault.head_id().unwrap();
            let commit = vault.head_commit().unwrap();
            vault.repo.branch("old", &commit, false).unwrap();

            write("hero.json", "new");
            write("second.json", "a new hero");
            write("backups/2/hero.json", "second backup");
            vault.commit_raw("snapshot").unwrap();

            load(&vault, &old);
            assert_eq!(read("hero.json").as_deref(), Some("old"), "{way}");
            assert_eq!(read("second.json"), None, "{way}");
            for (backup, text) in [("1", "first backup"), ("2", "second backup")] {
                let file = format!("backups/{backup}/hero.json");
                assert_eq!(read(&file).as_deref(), Some(text), "{way}");
            }
            // The next snapshot holds everything that is in the folder.
            write("hero.json", "next");
            vault.commit_raw("next").unwrap();
            assert!(!vault.has_changes().unwrap(), "{way}");
            let tree = vault.head_commit().unwrap().tree().unwrap();
            for file in ["backups/1/hero.json", "backups/2/hero.json"] {
                assert!(tree.get_path(Path::new(file)).is_ok(), "{way}");
            }
            assert!(tree.get_name("second.json").is_none(), "{way}");
        }
    }
}
