# History Module (Time Vault)

Git-based save versioning system. Every meaningful game event creates a git commit containing the full save state. Players browse, restore, and fork save branches through the Time Vault overlay.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Public re-exports: `HistoryRepo`, `HistoryError`, `validate_branch_name`, `SaveEvent`, `CommitInfo`, `TimelineInfo` |
| `types.rs` | `SaveEvent` enum (24 variants), `CommitInfo` struct, `TimelineInfo` struct, commit message formatting and suffix parsing |
| `git.rs` | `HistoryRepo` struct wrapping `git2::Repository`; all local git operations (init, commit, list branches/commits, restore, fork, switch, delete) |
| `cloud.rs` | GitHub cloud sync: `CloudConfig`, `CloudStatus`, `CloudOpResult`; PAT validation, repo creation, push/pull, divergence detection and resolution |

## Key Types

- **`SaveEvent`**: Describes why a commit was made. 24 variants covering milestone progression (LevelUp, PrestigeRank, ZoneBossDefeated, ZoneUnlocked, DungeonCompleted, FishingRankUp, StormLeviathanCaught, AchievementUnlocked), Act 2 Vessel milestones (VesselLaunched, VesselArrived, LastCrossing), state-changing actions (HavenRoomBuilt, HavenRoomUpgraded, SoulforgeEnhanced, SoulforgeFailed, ChallengeWon, GodItemForged, CharacterCreated, CharacterDeleted, EquipmentUpgrade, StormSigilActivated), ChronoSurge, and manual/auto saves (ManualSave, AutoSave). Each variant produces a human-readable `description()` and a full `commit_message()` with encoded metadata suffix.
- **`CommitInfo`**: Metadata extracted from a single history commit -- short SHA (`id`), full `message`, Unix `timestamp`, and parsed snapshot fields (`level`, `prestige`, `zone`, `playtime`).
- **`TimelineInfo`**: Summary of a git branch -- `name`, `is_active` flag, and optional `head_commit`.
- **`CommitMetadata`**: Snapshot metadata (`level`, `prestige`, `zone_id`, `subzone_id`, `play_time_seconds`, `character_name`) bundled and passed alongside a `SaveEvent` to `HistoryRepo::commit()`.
- **`HistoryRepo`**: Wrapper around `git2::Repository` providing high-level save versioning operations.
- **`HistoryError`**: Error enum with variants: `Git`, `NothingToCommit`, `BranchNotFound`, `CommitNotFound`, `InvalidBranchName`, `BranchAlreadyExists`.
- **`CloudConfig`**: Persisted cloud configuration (token, username, repo URL) stored in `~/.quest/.cloud.json` (git-ignored).
- **`CloudStatus`**: State machine: `Offline` -> `Linked` -> `Syncing` -> `Linked` (success) / `OutOfSync` (diverged) / `TokenExpired` (auth failure) / `Error`.

## How It Works

### Local Git Operations (`git.rs`)

`HistoryRepo::init(quest_dir)` initializes or opens a git repo at `~/.quest/`. On first run, it stages all files, creates an initial commit, and renames master to main. It also ensures `.cloud.json` is in `.gitignore`, and makes this repository handle ignore the temporary files of `core/save_file.rs`. That rule is only in memory: a change to `.gitignore` would count as progress in no snapshot and turn the next download into a conflict.

**Commit flow**: `commit()` checks for working tree changes, stages everything with `index.add_all(["*"])`, writes the tree, and creates a commit with the formatted message. The message format is `"{event description} | Lv{N} P{N} Z{N}-{N} {N}h{NN}m @{name}"`. `commit_raw()` takes the message as it is. Its snapshots carry no level or playtime, so prefer `commit()`: a cloud conflict shows those details to the player.

**Branch operations**:
- `add_news()` / `take_news()` / `needs_attention()` -- something the player must be told about the history, which can come up while the Time Vault is closed. The start screen and the save indicator point to the vault, and whoever takes the news shows it
- `list_branches()` -- lists all local branches sorted by active-first, then alphabetical
- `list_commits(branch)` -- walks the commit graph newest-first using `revwalk`
- **Replacing the save files**: use `replace_saves()`, or call `check_unlocked()` before the first change. Git replaces the files and only then fails on a leftover lock file (`index.lock`, `HEAD.lock`, or the one of the active branch); the game would keep its old progress in memory and save it over the new files
- **Backups stay**: `replace_saves()`, `restore_to()`, `fork_timeline()`, and `switch_timeline()` write files through `write_saves()`, which keeps the folders in `backups/` that the target snapshot lacks. A plain hard reset or checkout would delete them
- **A new backup alone is no change**: `has_changes()` leaves out new files in `backups/`, so an update makes no snapshot and no conflict with newer cloud saves. They join the next snapshot. Everything else counts, so the player is asked when in doubt
- **Lock files**: the game never deletes one. It can't tell a leftover from the lock of a program that still runs. `HistoryError::explain()` and `locked_note()` turn git's error into the path of the file to delete; `sanitize_cloud_error()` does the same for cloud errors
- `snapshot_error()` -- why the last `commit()` or `commit_raw()` failed; gone once one succeeds or finds nothing to do. It counts for `needs_attention()`
- `restore_to(commit_id)` -- brings back a target commit's saves as a new "Restored: ..." commit on the current branch. Never moves the branch backwards: a cloud pull would then fast-forward over the restore
- `fork_timeline(name, commit_id)` -- creates a new branch at a commit and checks it out
- `switch_timeline(name)` -- loads the saves of an existing branch and switches HEAD to it
- `delete_timeline(name)` -- deletes a branch (rejects "main" and active branch)

**Branch name validation**: Lowercase letters, digits, hyphens, underscores only; max 16 chars; cannot be empty, "main", or start with a hyphen.

**Commit suffix parsing**: `parse_commit_suffix()` extracts `(level, prestige, zone, playtime_seconds)` from the metadata suffix embedded after " | " in commit messages.

### Cloud Sync (`cloud.rs`)

Uses `ureq` for GitHub API calls and `git2` for remote operations. Cloud operations run in background threads with results delivered via `mpsc` channels (managed in `main.rs`).

**Key operations**:
- `github_get_username(token)` -- validates a GitHub PAT, returns the authenticated username
- `github_list_repos(token)` -- lists the authenticated user's repos
- `link_github()` -- validates PAT, ensures remote repo exists (creates if needed), adds git remote, fetches, saves config. Fails if the fetch fails: otherwise a conflict with saves already in the cloud goes unnoticed
- `push_all_branches()` -- pushes all local branches to the cloud remote, except those that conflict or of which the cloud has a newer version. Fails if this computer has not downloaded that version yet; never force that. When GitHub refuses a branch, `replace_snapshots()` may replace its history with one commit, but only if GitHub's text names a secret (`names_a_secret()`; the status alone is the same for every rule) and an unsent commit holds `.cloud.json`. It uploads the new commit before it moves the local branch. **Any other refusal is an error and changes nothing.** `replaced` names the branches; the result arrives as `CloudOpResult::Replaced`, and `cloud_ops::report_replaced()` tells the player. Afterwards, get the status from `cloud_ops::status_after_upload()`: a conflict may be left
- `has_unsent_snapshots()` -- whether `push_all_branches()` has anything to send, by what the cloud had when last contacted; `false` on an unplayed computer. It leaves conflicts out, so also use `check_divergence()` to find out if everything is in the cloud
- `fetch_all()` -- downloads the remote's branches; safe on a background thread because no save file changes
- `apply_fetched()` -- fast-forwards local branches to what was downloaded. One that has diverged is left alone and reported, and doesn't hold up the others. This can replace the save files, so call it only from the thread that saves, after `finish_background_save()`, and reload before the next save. **It compares snapshots only, so saves in no snapshot are lost** (#861): if `would_replace_saves()`, make a snapshot first, which turns the pull into a conflict. `main_helpers::cloud_ops::finish_pull()` does all of this; don't call `apply_fetched()` on its own
- `link_and_pull()` -- the start screen's restore prompt: validates the PAT, then `link_and_fetch()` adds the remote, fetches, and saves the config. Neither touches a save file; the caller applies the pull
- `take_cloud_main_if_unplayed()` -- private; part of `apply_fetched()`. Every computer starts its own history, so a new one shares no commit with the cloud and would count as diverged (#857). It takes the cloud's `main` only if `is_unplayed()`: one timeline (`main`, checked out), one snapshot holding at most `.gitignore`, and nothing in the save folder but `.git`, `.gitignore`, and `.cloud.json`. **Anything else, or an error, counts as progress and stays a conflict.** If `init()` or the game ever writes another file before a hero is played, add it to that list, or new computers get the conflict again. It also refuses a cloud `main` without the `.cloud.json` ignore rule: that isn't a save history, and the next commit would include the token
- `is_behind_cloud()` -- whether a downloaded version holds snapshots that a local branch lacks, because of a conflict or because loading it failed
- `check_divergence()` -- detects branches that are both ahead AND behind remote; the active one comes first. Lists every hero of both versions, read from the save files in the snapshots: a snapshot's message names only one hero, who may be a minute old
- `reset_to_remote()` -- discards a branch's local commits and takes the cloud's version as downloaded last. Don't download first: the player has only seen that version. Returns whether the save files were replaced, which is only the case for the current branch
- `backup_and_reset()` -- keeps the local branch's last commit as a backup branch, then does the same. Commit the current progress first
- `keep_local()` -- downloads, then overwrites the cloud's branch with the local one. Uploads nothing if the cloud changed since the last download: the player has not seen that version
- These three settle a conflict on one branch: always pass `BranchDivergence.branch_name`, never `"main"` (#856). Go through `main_helpers::cloud_ops::resolve_conflict()`, which also finishes the interrupted pull and asks about the next conflict
- `force_push_branch()` -- overwrites the cloud's branch without looking. To settle a conflict, use `keep_local()`
- `update_token()` -- replaces expired PAT while preserving repo link and the downloaded branches (deleting a git remote deletes those too)
- `set_git_timeouts()` -- limits how long git waits for a server; without it git waits forever, and the cloud stays "syncing" (#862). `main` calls it before the first thread starts. The limits are per read or write and global for the process, so only `tests/cloud_timeout_tests.rs` sets short ones
- `make_callbacks()` -- private; gives git the token once. Git asks again after every rejection, up to 15 times
- `check_status()` -- private; every answer from the GitHub API goes through it. It turns an error status into `status code N: <GitHub's message>`, the text that the next two functions look for. ureq's own error has only the number, so a 403 for a rate limit would look like a rejected token
- `is_auth_error()` -- detects HTTP 401/403 from the GitHub API (excludes rate-limiting) and a token that the git server rejected
- `sanitize_cloud_error()` -- converts raw API errors to user-friendly messages

**Cloud status flow**: Offline (no config) -> Linked (config exists, idle) -> Syncing (operation in progress) -> Linked (success) / OutOfSync (diverged) / TokenExpired (auth failure) / Error (other).

## Integration Points

- **Called from**: `main_helpers/persistence.rs` (commit after save), `main_helpers/input_routing.rs` (save-with-event routing), `main.rs` game loop (Time Vault actions, cloud operations)
- **UI**: `ui/time_vault_scene.rs` renders the Time Vault overlay; `input/time_vault_input.rs` handles keyboard input and emits `TimeVaultAction` / `InputResult` variants
- **Dependencies**: `git2` (vendored-openssl), `ureq` (HTTP client), `serde` (config persistence)

## Key Constants

- Commit signature: `"Quest" <quest@localhost>` (normal saves, `git.rs`); the commit in `cloud.rs` that takes a tracked `.cloud.json` out of the index uses `"Quest" <quest@game>` instead
- Default cloud repo name: `"quest-saves"`
- Git remote name: `"cloud"`
- GitHub API timeout: 15 seconds for a whole request
- Git timeouts: 10 seconds to connect, 30 seconds for each read or write
- Branch name max length: 16 characters
