//! Cloud sync for Time Vault — push/pull save branches to a private GitHub repo.
//!
//! Uses `ureq` for GitHub API calls and `git2` for remote operations.
//! All functions return `Result<T, String>` for simplicity.

use crate::core::clock::UtcTime;
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::time::Duration;

use super::git::{check_file_unlocked, check_unlocked, locked_note, replace_saves};
use git2::{BranchType, Oid, Repository};
use serde::{Deserialize, Serialize};

// ── Constants ────────────────────────────────────────────────────────────

/// Name of the git remote added for cloud sync.
pub const REMOTE_NAME: &str = "cloud";

/// Default GitHub repository name created for save sync.
pub const DEFAULT_REPO_NAME: &str = "quest-saves";

/// User-Agent header sent with GitHub API requests.
const USER_AGENT: &str = "quest-cloud-sync";

/// GitHub topic used to tag quest save repositories.
const REPO_TOPIC: &str = "quest-time-vaults";

/// GitHub API base URL.
const GITHUB_API: &str = "https://api.github.com";

/// Timeout for HTTP requests to GitHub API.
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

/// Longest wait for a connection to the cloud's git server.
pub const GIT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Longest wait for the git server to send or accept more data. Git servers
/// send a sign of life every 5 seconds while they prepare or process saves, so
/// a longer silence means that the connection is dead, not slow.
pub const GIT_SERVER_TIMEOUT: Duration = Duration::from_secs(30);

/// Error text for a token that the git server doesn't accept.
const TOKEN_REJECTED: &str = "the server rejected the token";

/// Label of the snapshot that replaces those of a timeline.
const REPLACED_LABEL: &str = "Older snapshots removed: they held your token";

/// Starts the error text for an upload that GitHub refused.
const UPLOAD_REFUSED: &str = "GitHub refused the upload";

/// How often to try again to replace a timeline while the game adds snapshots.
const MAX_REPLACE_TRIES: usize = 3;

/// Limit how long git waits for a server. Without this it waits forever, and
/// the cloud stays "syncing" until the game is restarted (#862).
///
/// `server` limits each single read and write, not the whole operation. A slow
/// connection can take as long as it needs, as long as data keeps moving. The
/// limits cover `http://` and `https://` on macOS and Linux. They don't cover
/// looking up the server's name, which the system limits, or Windows, where
/// libgit2 uses WinHTTP and ignores them.
///
/// # Safety
/// The limits are global variables in libgit2 that every git thread reads
/// without a lock. Call this before the first of those threads starts.
pub unsafe fn set_git_timeouts(connect: Duration, server: Duration) {
    // Setting a limit only fails for negative numbers.
    let _ = git2::opts::set_server_connect_timeout_in_milliseconds(connect.as_millis() as i32);
    let _ = git2::opts::set_server_timeout_in_milliseconds(server.as_millis() as i32);
}

/// Create a ureq agent with standard timeout configuration.
///
/// An answer with an error status is not an `Err`, because ureq would only keep
/// the number. Pass every answer through [`check_status`].
fn github_agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(HTTP_TIMEOUT))
            .http_status_as_error(false)
            .build(),
    )
}

type GithubAnswer = ureq::http::Response<ureq::Body>;

/// Turn an answer with an error status into the text that [`is_auth_error`] and
/// [`sanitize_cloud_error`] look for.
///
/// It includes GitHub's own message: a 403 can be a rejected token or a rate
/// limit, and only the message tells which.
fn check_status(answer: GithubAnswer) -> Result<GithubAnswer, String> {
    #[derive(Deserialize)]
    struct GithubError {
        message: String,
    }

    let status = answer.status();
    if !status.is_client_error() && !status.is_server_error() {
        return Ok(answer);
    }
    // An outage may answer with a web page instead.
    let error = answer.into_body().read_json::<GithubError>();
    let message = error.map(|error| error.message).unwrap_or_default();
    Err(format!(
        "GitHub API error: status code {}: {message}",
        status.as_u16()
    ))
}

/// Repository metadata returned from the GitHub API.
#[derive(Debug, Clone)]
pub struct RepoInfo {
    pub name: String,
    pub private: bool,
}

// ── Types ────────────────────────────────────────────────────────────────

/// Persisted cloud configuration (stored in `~/.quest/.cloud.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudConfig {
    /// GitHub personal access token.
    pub token: String,
    /// GitHub username (validated via API).
    pub username: String,
    /// Full clone URL of the remote repository.
    pub repo_url: String,
}

/// Current cloud sync status for UI display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloudStatus {
    /// No cloud config present.
    Offline,
    /// Linked to a remote but not currently syncing.
    Linked,
    /// A sync operation is in progress.
    Syncing,
    /// Local and remote have diverged on at least one branch.
    OutOfSync,
    /// The stored PAT is expired or revoked (HTTP 401/403).
    TokenExpired,
    /// An error occurred during the last operation.
    Error(String),
}

/// Result of a cloud operation, returned to the caller for UI feedback.
#[derive(Debug, Clone)]
pub enum CloudOpResult {
    /// Successfully linked to a remote. Contains the saved config.
    Linked(CloudConfig),
    /// Token validated; here are the username and existing repos for selection.
    TokenValidated {
        username: String,
        token: String,
        repos: Vec<RepoInfo>,
    },
    /// All branches pushed to remote.
    Pushed,
    /// The snapshots of these timelines were replaced with a single one, because
    /// an old one held the token. Tell the player, then handle `then`, which is
    /// how the upload ended.
    Replaced {
        branches: Vec<String>,
        then: Box<CloudOpResult>,
    },
    /// "Keep local" is done, and the pull it interrupted can go on. Handle this
    /// like [`Fetched`](Self::Fetched), but commit the current progress first:
    /// the game went on during the upload, and the player only agreed to keep
    /// their saves.
    LocalKept {
        /// False if nothing was uploaded, see [`keep_local`].
        pushed: bool,
    },
    /// The cloud's branches were downloaded. No save file has changed yet: the
    /// thread that saves the game must call [`apply_fetched`].
    Fetched,
    /// Token was successfully updated. Contains the new config.
    TokenUpdated(CloudConfig),
    /// Operation failed with an error message.
    Failed(String),
}

/// What [`apply_fetched`] did with the downloaded branches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullOutcome {
    /// Whether the save files on disk have been replaced. If so, the game must
    /// reload them. If not, it must not: they are older than what it holds in
    /// memory.
    pub replaced: bool,
    /// A branch that has diverged (ahead AND behind) and was left as it is.
    pub conflict: Option<BranchDivergence>,
}

/// Describes a single branch that has diverged between local and remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchDivergence {
    /// Name of the diverged branch.
    pub branch_name: String,
    /// The heroes in each version.
    pub local: Vec<HeroSummary>,
    pub cloud: Vec<HeroSummary>,
}

/// What the player tells one version of a hero from another by. The names are
/// those of the save file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HeroSummary {
    pub character_name: String,
    pub character_level: u32,
    #[serde(default)]
    pub prestige_rank: u64,
    #[serde(default)]
    pub play_time_seconds: u64,
}

/// How the player settles a [`BranchDivergence`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictChoice {
    /// Overwrite the cloud's version with the local one.
    KeepLocal,
    /// Take the cloud's version and discard the local one.
    UseCloud,
    /// Take the cloud's version and keep the local one as a backup branch.
    KeepBoth,
}

// ── Config persistence ───────────────────────────────────────────────────

/// Load cloud config from `~/.quest/.cloud.json`.
///
/// Returns `None` if the file does not exist or cannot be parsed.
pub fn load_config(quest_dir: &Path) -> Option<CloudConfig> {
    let path = quest_dir.join(".cloud.json");
    let data = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

/// Save cloud config to `~/.quest/.cloud.json`.
pub fn save_config(quest_dir: &Path, config: &CloudConfig) -> Result<(), String> {
    let path = quest_dir.join(".cloud.json");
    let data = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    crate::core::save_file::write_save_file(&path, &data).map_err(|e| e.to_string())
}

/// Delete cloud config from `~/.quest/.cloud.json`.
pub fn delete_config(quest_dir: &Path) -> Result<(), String> {
    let path = quest_dir.join(".cloud.json");
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

// ── GitHub API helpers ───────────────────────────────────────────────────

/// Validate a GitHub personal access token and return the username.
///
/// Calls `GET /user` to verify the token is valid.
pub fn github_get_username(token: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    struct GithubUser {
        login: String,
    }

    let url = format!("{GITHUB_API}/user");
    let resp: GithubUser = github_agent()
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub API error: {e}"))
        .and_then(check_status)?
        .into_body()
        .read_json()
        .map_err(|e| format!("Failed to parse GitHub response: {e}"))?;

    Ok(resp.login)
}

/// List the authenticated user's repositories that may contain quest saves.
///
/// First tries the GitHub search API filtered by the `quest-time-vaults` topic.
/// If no tagged repos are found, falls back to listing all user repos so that
/// repos created before topic tagging was added still appear.
pub fn github_list_repos(token: &str) -> Result<Vec<RepoInfo>, String> {
    let username = github_get_username(token)?;

    // Try topic-filtered search first.
    let tagged = github_list_repos_by_topic(token, &username)?;
    if !tagged.is_empty() {
        return Ok(tagged);
    }

    // Fallback: list all user repos (handles pre-topic repos).
    github_list_all_user_repos(token)
}

/// Search for repos tagged with the quest topic.
fn github_list_repos_by_topic(token: &str, username: &str) -> Result<Vec<RepoInfo>, String> {
    #[derive(Deserialize)]
    struct SearchResult {
        items: Vec<SearchItem>,
    }
    #[derive(Deserialize)]
    struct SearchItem {
        name: String,
        private: bool,
    }

    let query = format!("topic:{REPO_TOPIC} user:{username}");
    let url = format!(
        "{GITHUB_API}/search/repositories?q={}&per_page=100",
        urlencoded(&query)
    );
    let result: SearchResult = github_agent()
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub API error: {e}"))
        .and_then(check_status)?
        .into_body()
        .read_json()
        .map_err(|e| format!("Failed to parse search response: {e}"))?;

    Ok(result
        .items
        .into_iter()
        .map(|r| RepoInfo {
            name: r.name,
            private: r.private,
        })
        .collect())
}

/// List all repositories owned by the authenticated user.
fn github_list_all_user_repos(token: &str) -> Result<Vec<RepoInfo>, String> {
    #[derive(Deserialize)]
    struct RepoItem {
        name: String,
        private: bool,
    }

    let url = format!("{GITHUB_API}/user/repos?per_page=100&sort=updated&affiliation=owner");
    let repos: Vec<RepoItem> = github_agent()
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub API error: {e}"))
        .and_then(check_status)?
        .into_body()
        .read_json()
        .map_err(|e| format!("Failed to parse repos response: {e}"))?;

    Ok(repos
        .into_iter()
        .map(|r| RepoInfo {
            name: r.name,
            private: r.private,
        })
        .collect())
}

/// Extract the repository name from a GitHub clone URL.
///
/// `https://github.com/user/repo-name.git` → `repo-name`
pub fn repo_name_from_url(url: &str) -> String {
    url.rsplit('/')
        .next()
        .unwrap_or(url)
        .trim_end_matches(".git")
        .to_string()
}

/// Minimal URL-encoding for query parameters.
fn urlencoded(s: &str) -> String {
    s.replace(' ', "+").replace(':', "%3A")
}

/// Ensure a repository exists on GitHub, creating it if needed.
///
/// Returns the HTTPS clone URL. The `private` flag is only used when creating
/// a new repo; existing repos keep their current visibility.
pub fn github_ensure_repo(token: &str, repo_name: &str, private: bool) -> Result<String, String> {
    #[derive(Deserialize)]
    struct GithubRepo {
        clone_url: String,
    }

    // First, try to get the repo directly (works for both owner and org repos).
    let username = github_get_username(token)?;
    let get_url = format!("{GITHUB_API}/repos/{username}/{repo_name}");

    let answer = github_agent()
        .get(&get_url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub API error checking repo: {e}"))?;

    if answer.status() != ureq::http::StatusCode::NOT_FOUND {
        let repo: GithubRepo = check_status(answer)?
            .into_body()
            .read_json()
            .map_err(|e| format!("Failed to parse repo response: {e}"))?;
        return Ok(repo.clone_url);
    }

    // Repo doesn't exist, create it.
    #[derive(Serialize)]
    struct CreateRepo<'a> {
        name: &'a str,
        private: bool,
        description: &'a str,
        auto_init: bool,
    }

    let create_url = format!("{GITHUB_API}/user/repos");
    let body = CreateRepo {
        name: repo_name,
        private,
        description: "Quest save data (managed by Quest cloud sync)",
        auto_init: false,
    };

    let resp: GithubRepo = github_agent()
        .post(&create_url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .send_json(&body)
        .map_err(|e| format!("GitHub API error creating repo: {e}"))
        .and_then(check_status)?
        .into_body()
        .read_json()
        .map_err(|e| format!("Failed to parse create-repo response: {e}"))?;

    // Tag the new repo with our topic so it shows up in the repo picker.
    github_set_topic(token, &username, repo_name);

    // Delete any auto-applied rulesets that would block pushes.
    // GitHub can apply default branch rulesets to new repos which reject
    // pushes with "push declined due to repository rule violations".
    github_delete_rulesets(token, &username, repo_name);

    // Disable secret scanning push protection which is enabled by default
    // on all GitHub repos (since 2024). It can reject pushes if it detects
    // anything resembling a secret in commit content.
    github_disable_push_protection(token, &username, repo_name);

    Ok(resp.clone_url)
}

/// Delete all rulesets on a repository (best-effort, failure is non-fatal).
///
/// GitHub may auto-apply default rulesets to newly created repos that block
/// pushes. We remove them so cloud sync can push freely.
fn github_delete_rulesets(token: &str, owner: &str, repo_name: &str) {
    #[derive(Deserialize)]
    struct Ruleset {
        id: u64,
    }

    let url = format!("{GITHUB_API}/repos/{owner}/{repo_name}/rulesets");
    let Ok(resp) = github_agent()
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .call()
    else {
        return;
    };

    let Ok(rulesets): Result<Vec<Ruleset>, _> = resp.into_body().read_json() else {
        return;
    };

    for ruleset in rulesets {
        let delete_url = format!(
            "{GITHUB_API}/repos/{owner}/{repo_name}/rulesets/{}",
            ruleset.id
        );
        let _ = github_agent()
            .delete(&delete_url)
            .header("User-Agent", USER_AGENT)
            .header("Authorization", &format!("Bearer {token}"))
            .header("Accept", "application/vnd.github+json")
            .call();
    }
}

/// Disable secret scanning push protection on a repository (best-effort).
///
/// GitHub enables push protection by default on all repos since 2024. This can
/// reject pushes if it detects patterns resembling secrets in commit content.
/// Since quest saves are game data (not code), we disable this to avoid false
/// positives blocking sync.
fn github_disable_push_protection(token: &str, owner: &str, repo_name: &str) {
    let url = format!("{GITHUB_API}/repos/{owner}/{repo_name}");
    let body = serde_json::json!({
        "security_and_analysis": {
            "secret_scanning_push_protection": {
                "status": "disabled"
            }
        }
    });

    let _ = github_agent()
        .patch(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .send_json(&body);
}

/// Set the quest topic on a repository (best-effort, failure is non-fatal).
fn github_set_topic(token: &str, owner: &str, repo_name: &str) {
    #[derive(Serialize)]
    struct TopicBody {
        names: Vec<&'static str>,
    }

    let url = format!("{GITHUB_API}/repos/{owner}/{repo_name}/topics");
    let _ = github_agent()
        .put(&url)
        .header("User-Agent", USER_AGENT)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .send_json(&TopicBody {
            names: vec![REPO_TOPIC],
        });
}

/// Transform an HTTPS clone URL into one with embedded token credentials.
///
/// `https://github.com/user/repo.git` becomes
/// `https://x-access-token:TOKEN@github.com/user/repo.git`
pub fn authenticated_url(clone_url: &str, token: &str) -> String {
    clone_url.replacen("https://", &format!("https://x-access-token:{token}@"), 1)
}

// ── git2 remote operations ───────────────────────────────────────────────

/// Build git2 `RemoteCallbacks` that authenticate via a PAT.
///
/// Git asks again each time the server rejects the answer, so this gives the
/// token only once. The same token would be rejected again.
fn make_callbacks(token: &str) -> git2::RemoteCallbacks<'_> {
    let mut callbacks = git2::RemoteCallbacks::new();
    let mut token = Some(token.to_string());
    callbacks.credentials(
        move |_url, _username_from_url, _allowed_types| match token.take() {
            Some(token) => git2::Cred::userpass_plaintext("x-access-token", &token),
            None => Err(git2::Error::new(
                git2::ErrorCode::Auth,
                git2::ErrorClass::Http,
                TOKEN_REJECTED,
            )),
        },
    );
    callbacks
}

/// Why a branch was not uploaded.
enum PushError {
    /// The cloud received the branch but did not accept it.
    Refused {
        /// What the cloud said about this branch.
        status: String,
        /// Whether it said that the reason is a secret in the snapshots.
        found_secret: bool,
        /// What the cloud has instead. Zero if it doesn't have the branch.
        cloud_tip: Oid,
    },
    Failed(String),
}

impl From<PushError> for String {
    fn from(error: PushError) -> Self {
        match error {
            PushError::Refused {
                found_secret: true, ..
            } => format!("{UPLOAD_REFUSED}: it found a secret in your snapshots"),
            PushError::Refused { status, .. } => format!("{UPLOAD_REFUSED}: {status}"),
            PushError::Failed(message) => message,
        }
    }
}

/// Whether GitHub names a secret as the reason for refusing an upload.
///
/// The status of the branch doesn't tell: it is "push declined due to repository
/// rule violations" for every rule. The text that git prints does.
fn names_a_secret(text: &str) -> bool {
    let text = text.to_lowercase();
    [
        "push cannot contain secrets",
        "secrets detected",
        "detected secret",
    ]
    .iter()
    .any(|reason| text.contains(reason))
}

/// Push a single branch to the cloud remote.
fn push_branch(
    repo: &Repository,
    branch_name: &str,
    token: &str,
    force: bool,
) -> Result<(), PushError> {
    let prefix = if force { "+" } else { "" };
    let source = format!("{prefix}refs/heads/{branch_name}");
    push_to_branch(repo, &source, branch_name, token, None)
}

/// Push `source`, a branch or a commit, to a branch of the cloud remote. With
/// `expected`, only if that is what the cloud has now.
fn push_to_branch(
    repo: &Repository,
    source: &str,
    branch_name: &str,
    token: &str,
    expected: Option<Oid>,
) -> Result<(), PushError> {
    let mut remote = repo
        .find_remote(REMOTE_NAME)
        .map_err(|e| PushError::Failed(format!("Remote '{REMOTE_NAME}' not found: {e}")))?;
    let refspec = format!("{source}:refs/heads/{branch_name}");

    // git2's remote.push() can return Ok(()) even when the remote rejects refs.
    // The only way to detect that is through push_update_reference.
    let refused = RefCell::new(None);
    // What git prints after "remote:". It can arrive in pieces.
    let remote_text = RefCell::new(Vec::new());
    let cloud_tip = Cell::new(Oid::ZERO_SHA1);

    let mut callbacks = make_callbacks(token);
    callbacks.push_update_reference(|_, status| {
        if let Some(status) = status {
            *refused.borrow_mut() = Some(status.to_string());
        }
        Ok(())
    });
    callbacks.sideband_progress(|text| {
        remote_text.borrow_mut().extend_from_slice(text);
        true
    });
    callbacks.push_negotiation(|updates| {
        let tip = updates.first().map(|update| update.src());
        let tip = tip.unwrap_or(Oid::ZERO_SHA1);
        cloud_tip.set(tip);
        if expected.is_some_and(|expected| expected != tip) {
            return Err(git2::Error::from_str("the cloud has changed meanwhile"));
        }
        Ok(())
    });

    let mut push_opts = git2::PushOptions::new();
    push_opts.remote_callbacks(callbacks);
    let pushed = remote.push(&[&refspec], Some(&mut push_opts));
    drop(push_opts);
    pushed.map_err(|e| PushError::Failed(format!("Failed to push branch '{branch_name}': {e}")))?;

    match refused.into_inner() {
        None => Ok(()),
        Some(status) => {
            let text = String::from_utf8_lossy(&remote_text.borrow()).into_owned();
            Err(PushError::Refused {
                found_secret: names_a_secret(&status) || names_a_secret(&text),
                status,
                cloud_tip: cloud_tip.get(),
            })
        }
    }
}

/// Push all local branches to the cloud remote, except those for which it has a
/// newer version or that have diverged.
///
/// Fails if the cloud has a newer version that isn't downloaded yet. Never force
/// that: it would delete progress made on another computer.
///
/// `replaced` gets the timelines whose snapshots were replaced with a single
/// one, also if the upload fails later. The player must be told.
pub fn push_all_branches(
    quest_dir: &Path,
    token: &str,
    replaced: &mut Vec<String>,
) -> Result<(), String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    // Safety: ensure .cloud.json is not in the index before pushing.
    // If it was accidentally tracked in an older version, remove it now
    // and create a cleanup commit.
    scrub_cloud_config_from_index(&repo);

    let branches: Vec<String> = repo
        .branches(Some(BranchType::Local))
        .map_err(|e| format!("Failed to list branches: {e}"))?
        .filter_map(|b| b.ok())
        .filter_map(|(branch, _)| branch.name().ok().map(|n| n.to_string()))
        .collect();

    for branch_name in &branches {
        // The server would refuse it, and the branches after it would wait.
        let known = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{branch_name}"));
        let local = repo.refname_to_id(&format!("refs/heads/{branch_name}"));
        if let (Ok(local_oid), Ok(remote_oid)) = (local, known) {
            let (_, behind) = repo
                .graph_ahead_behind(local_oid, remote_oid)
                .map_err(|e| format!("Failed to compare '{branch_name}': {e}"))?;
            if behind > 0 {
                continue;
            }
        }
        match push_branch(&repo, branch_name, token, false) {
            Ok(()) => {}
            // This deletes snapshots, so be sure that it is the reason and that
            // it helps. Everything else is for the player to look at.
            Err(PushError::Refused {
                found_secret: true,
                cloud_tip,
                ..
            }) if unsent_snapshots_hold_token(&repo, branch_name).unwrap_or(false) => {
                replace_snapshots(&repo, branch_name, token, cloud_tip)?;
                replaced.push(branch_name.clone());
            }
            Err(e) => return Err(e.into()),
        }
    }

    Ok(())
}

/// What the player is told when [`push_all_branches`] has replaced snapshots.
pub fn replaced_note(branches: &[String]) -> String {
    let names = branches.join(", ");
    format!(
        "GitHub refused your old snapshots because they held your access token. \
         Only one, with your newest saves, is left on: {names}"
    )
}

/// Whether a snapshot that the cloud doesn't have holds the cloud configuration,
/// and with it the token.
fn unsent_snapshots_hold_token(repo: &Repository, branch_name: &str) -> Result<bool, git2::Error> {
    let mut walk = repo.revwalk()?;
    walk.push_ref(&format!("refs/heads/{branch_name}"))?;
    if let Ok(sent) = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{branch_name}")) {
        walk.hide(sent)?;
    }
    for commit in walk {
        let mut found = false;
        // Also in folders: `quest update` used to copy it into its backups.
        repo.find_commit(commit?)?
            .tree()?
            .walk(git2::TreeWalkMode::PreOrder, |_, entry| {
                found |= entry.name() == Ok(".cloud.json");
                git2::TreeWalkResult::Ok
            })?;
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Replace a branch, in the cloud and here, with a single commit that holds its
/// newest saves without `.cloud.json`.
///
/// This is a last resort for snapshots that hold the token, which GitHub
/// refuses. The cloud comes first: as long as it hasn't accepted the new commit,
/// nothing is lost here. `cloud_tip` is what it had when it refused the branch.
/// If it has something else by now, another computer has uploaded.
fn replace_snapshots(
    repo: &Repository,
    branch_name: &str,
    token: &str,
    mut cloud_tip: Oid,
) -> Result<(), String> {
    let failed = |e: git2::Error| format!("Failed to replace the snapshots: {e}");
    let refname = format!("refs/heads/{branch_name}");
    for _ in 0..MAX_REPLACE_TRIES {
        check_file_unlocked(repo, &refname).map_err(failed)?;
        let tip = repo.refname_to_id(&refname).map_err(failed)?;
        let newest = repo.find_commit(tip).map_err(failed)?;
        let tree = newest.tree().map_err(failed)?;
        let tree = build_tree_without(repo, &tree, ".cloud.json")?;
        let tree = repo.find_tree(tree).map_err(failed)?;
        // Say in the Time Vault why the others are gone. Keep the details that
        // it reads from the end of the label.
        let label = newest.message().unwrap_or_default();
        let details = label.split_once(" | ").map(|(_, details)| details);
        let label = match details {
            Some(details) => format!("{REPLACED_LABEL} | {details}"),
            None => REPLACED_LABEL.to_string(),
        };
        let author = newest.author();
        let single = repo
            .commit(None, &author, &author, &label, &tree, &[])
            .map_err(failed)?;

        push_to_branch(
            repo,
            &format!("+{single}"),
            branch_name,
            token,
            Some(cloud_tip),
        )?;
        cloud_tip = single;
        // Only if the game hasn't added a snapshot during the upload.
        match repo.reference_matching(&refname, single, true, tip, REPLACED_LABEL) {
            Ok(_) => return Ok(()),
            Err(e) if e.code() == git2::ErrorCode::Modified => {}
            Err(e) => return Err(failed(e)),
        }
    }
    Err("New snapshots kept coming while the old ones were replaced".to_string())
}

/// Rebuild a tree object with one entry removed (by name).
fn build_tree_without(
    repo: &Repository,
    tree: &git2::Tree<'_>,
    remove_name: &str,
) -> Result<git2::Oid, String> {
    let mut builder = repo
        .treebuilder(Some(tree))
        .map_err(|e| format!("Failed to create tree builder: {e}"))?;
    let _ = builder.remove(remove_name); // ignore if not present
    builder
        .write()
        .map_err(|e| format!("Failed to write clean tree: {e}"))
}

/// Remove `.cloud.json` from the git index and rewrite HEAD if it was tracked.
///
/// If `.cloud.json` is in the current index (meaning it would appear in commits),
/// remove it and create a new commit so the pushed history doesn't contain the
/// cloud config (which includes the PAT token).
fn scrub_cloud_config_from_index(repo: &Repository) {
    let Ok(mut index) = repo.index() else {
        return;
    };

    let cloud_path = std::path::Path::new(".cloud.json");
    if index.get_path(cloud_path, 0).is_none() {
        return; // Not tracked, nothing to do.
    }

    // Remove from index.
    let _ = index.remove_path(cloud_path);
    let _ = index.write();

    // Create a new commit with the cleaned tree.
    let Ok(tree_oid) = index.write_tree() else {
        return;
    };
    let Ok(tree) = repo.find_tree(tree_oid) else {
        return;
    };
    let Ok(head) = repo.head() else {
        return;
    };
    let Ok(parent) = head.peel_to_commit() else {
        return;
    };
    let Ok(sig) = git2::Signature::now("Quest", "quest@game") else {
        return;
    };

    let _ = repo.commit(
        Some("HEAD"),
        &sig,
        &sig,
        "Remove cloud config from tracking",
        &tree,
        &[&parent],
    );
}

/// Fetch all branches from the cloud remote.
pub fn fetch_all(quest_dir: &Path, token: &str) -> Result<(), String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    let mut remote = repo
        .find_remote(REMOTE_NAME)
        .map_err(|e| format!("Remote '{REMOTE_NAME}' not found: {e}"))?;

    let callbacks = make_callbacks(token);
    let mut fetch_opts = git2::FetchOptions::new();
    fetch_opts.remote_callbacks(callbacks);

    remote
        .fetch(
            &[] as &[&str],
            Some(&mut fetch_opts),
            Some("cloud sync fetch"),
        )
        .map_err(|e| format!("Failed to fetch from cloud: {e}"))?;

    Ok(())
}

/// Check whether any branch has diverged (both ahead AND behind remote).
///
/// Returns the active branch if it has diverged, because the player goes on with
/// that one, otherwise the first one found. `None` if all are fast-forwardable
/// or up-to-date.
pub fn check_divergence(quest_dir: &Path) -> Result<Option<BranchDivergence>, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    let mut branches: Vec<String> = repo
        .branches(Some(BranchType::Local))
        .map_err(|e| format!("Failed to list branches: {e}"))?
        .filter_map(|b| b.ok())
        .filter_map(|(branch, _)| branch.name().ok().map(|n| n.to_string()))
        .collect();
    let head = repo.head().ok();
    let active = head.as_ref().and_then(|head| head.shorthand().ok());
    branches.sort_by_key(|name| Some(name.as_str()) != active);

    for branch_name in &branches {
        if let Some(divergence) = compare_with_cloud(&repo, branch_name)? {
            return Ok(Some(divergence));
        }
    }

    Ok(None)
}

/// Whether the cloud, as downloaded last, has snapshots of a local branch that
/// the branch lacks.
pub fn is_behind_cloud(quest_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let branches = repo
        .branches(Some(BranchType::Local))
        .map_err(|e| format!("Failed to list branches: {e}"))?;
    for (branch, _) in branches.filter_map(|b| b.ok()) {
        let (Some(local_oid), Ok(name)) = (branch.get().target(), branch.get().shorthand()) else {
            continue;
        };
        if let Ok(remote_oid) = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{name}")) {
            let (_, behind) = repo
                .graph_ahead_behind(local_oid, remote_oid)
                .map_err(|e| format!("Failed to compare '{name}': {e}"))?;
            if behind > 0 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether this branch has diverged. See [`check_divergence`].
pub fn has_diverged(quest_dir: &Path, branch_name: &str) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    Ok(compare_with_cloud(&repo, branch_name)?.is_some())
}

/// Both versions of a branch if it has diverged, otherwise `None`.
fn compare_with_cloud(
    repo: &Repository,
    branch_name: &str,
) -> Result<Option<BranchDivergence>, String> {
    let remote_ref = format!("refs/remotes/{REMOTE_NAME}/{branch_name}");
    let local_ref = format!("refs/heads/{branch_name}");
    let (Ok(remote_oid), Ok(local_oid)) = (
        repo.refname_to_id(&remote_ref),
        repo.refname_to_id(&local_ref),
    ) else {
        return Ok(None); // Only on one side.
    };
    let (ahead, behind) = repo
        .graph_ahead_behind(local_oid, remote_oid)
        .map_err(|e| format!("Failed to compare '{branch_name}': {e}"))?;
    if ahead == 0 || behind == 0 {
        return Ok(None);
    }

    let heroes = |oid| {
        heroes_in(repo, oid)
            .map_err(|e| format!("Failed to read the saves of '{branch_name}': {e}"))
    };
    Ok(Some(BranchDivergence {
        branch_name: branch_name.to_string(),
        local: heroes(local_oid)?,
        cloud: heroes(remote_oid)?,
    }))
}

/// Every hero in a snapshot, in the order of their file names.
///
/// The snapshot's message names only one of them, which may not be the one that
/// the player cares about.
fn heroes_in(repo: &Repository, commit: git2::Oid) -> Result<Vec<HeroSummary>, git2::Error> {
    let tree = repo.find_commit(commit)?.tree()?;
    // The account's own files have no name and level, so they don't parse.
    let hero = |entry: git2::TreeEntry| {
        let blob = repo.find_blob(entry.id()).ok()?;
        serde_json::from_slice(blob.content()).ok()
    };
    Ok(tree.iter().filter_map(hero).collect())
}

/// Whether [`apply_fetched`] would replace the save files with a newer version
/// from the cloud.
///
/// Saves that are in no snapshot would be lost without a word, because only
/// snapshots are compared. Make a snapshot first: if there was anything to
/// save, the timeline has then diverged, and the player is asked (#861).
///
/// Taking the cloud's saves on an unplayed computer doesn't count, because
/// there are no save files to lose.
pub fn would_replace_saves(quest_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let head = repo
        .head()
        .map_err(|e| format!("Failed to read the active timeline: {e}"))?;
    let (Some(local_oid), Ok(branch_name)) = (head.target(), head.shorthand()) else {
        return Ok(false);
    };
    let Ok(remote_oid) = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{branch_name}"))
    else {
        return Ok(false); // Only on this computer.
    };
    let (ahead, behind) = repo
        .graph_ahead_behind(local_oid, remote_oid)
        .map_err(|e| format!("Failed to compare '{branch_name}': {e}"))?;
    Ok(ahead == 0 && behind > 0)
}

/// Whether [`push_all_branches`] has anything to send: snapshots that the cloud
/// didn't have when it was last contacted, on a branch that hasn't diverged. A
/// computer on which nothing was played has none to offer.
pub fn has_unsent_snapshots(quest_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    if is_unplayed(&repo, quest_dir).unwrap_or(false) {
        return Ok(false);
    }
    let branches = repo
        .branches(Some(BranchType::Local))
        .map_err(|e| format!("Failed to list branches: {e}"))?;
    for (branch, _) in branches.filter_map(|b| b.ok()) {
        let (Some(local_oid), Ok(name)) = (branch.get().target(), branch.get().shorthand()) else {
            continue;
        };
        let Ok(remote_oid) = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{name}"))
        else {
            return Ok(true);
        };
        let (ahead, behind) = repo
            .graph_ahead_behind(local_oid, remote_oid)
            .map_err(|e| format!("Failed to compare '{name}': {e}"))?;
        if ahead > 0 && behind == 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Second half of a pull: bring the branches downloaded by [`fetch_all`] into
/// the local timelines. One that has diverged is left as it is and doesn't hold
/// up the others.
///
/// This can replace the save files. Call it from the thread that saves the
/// game, with no background save running, and reload before the next save.
/// Otherwise that save writes the old progress over the pulled files (#841).
/// See [`would_replace_saves`] for what to do first.
pub fn apply_fetched(quest_dir: &Path) -> Result<PullOutcome, String> {
    let restored = take_cloud_main_if_unplayed(quest_dir)?;
    // First, so that nothing can fail once the save files have been replaced.
    let conflict = check_divergence(quest_dir)?;
    Ok(PullOutcome {
        replaced: fast_forward_all(quest_dir)? || restored,
        conflict,
    })
}

/// Take the cloud's `main` if nothing has ever been played on this computer.
/// Returns whether it did.
///
/// Every computer starts its own history, so the `main` of a new one shares no
/// snapshot with the cloud's and would count as a conflict (#857).
///
/// Does nothing if the cloud has no `main`, or one that isn't from this game:
/// the player can type any repo name.
fn take_cloud_main_if_unplayed(quest_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let Ok(cloud_main) = repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/main")) else {
        return Ok(false);
    };
    if repo.refname_to_id("refs/heads/main") == Ok(cloud_main)
        || !is_unplayed(&repo, quest_dir).unwrap_or(false)
        || !is_save_history(&repo, cloud_main).unwrap_or(false)
    {
        return Ok(false);
    }
    reset_to_remote(quest_dir, "main")?;
    Ok(true)
}

/// Whether this computer holds nothing but what `HistoryRepo::init` creates.
///
/// The caller overwrites the history and the save files, so anything else
/// counts as progress: a second timeline, a second snapshot, a file in the
/// first snapshot, or any file on disk, even one the game doesn't know. Treat
/// an error as progress too.
fn is_unplayed(repo: &Repository, quest_dir: &Path) -> Result<bool, Box<dyn std::error::Error>> {
    let head = repo.head()?;
    let only_main =
        head.name()? == "refs/heads/main" && repo.branches(Some(BranchType::Local))?.count() == 1;
    let snapshot = head.peel_to_commit()?;
    let only_first_snapshot = snapshot.parent_count() == 0;
    let empty_snapshot = snapshot
        .tree()?
        .iter()
        .all(|entry| entry.name() == Ok(".gitignore"));
    if !(only_main && only_first_snapshot && empty_snapshot) {
        return Ok(false);
    }
    // Look at the folder itself. Git's status leaves out ignored files.
    for entry in std::fs::read_dir(quest_dir)? {
        let name = entry?.file_name();
        if ![".git", ".gitignore", ".cloud.json"]
            .iter()
            .any(|own| name == *own)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether a commit holds the ignore rule that every save history has.
///
/// Without that rule, the next snapshot would include the GitHub token.
fn is_save_history(repo: &Repository, commit: git2::Oid) -> Result<bool, git2::Error> {
    let tree = repo.find_commit(commit)?.tree()?;
    let Some(ignore) = tree.get_name(".gitignore") else {
        return Ok(false);
    };
    let ignore = repo.find_blob(ignore.id())?;
    let rules = String::from_utf8_lossy(ignore.content());
    Ok(rules.lines().any(|rule| rule.trim() == ".cloud.json"))
}

/// Fast-forward all local branches that are behind their remote counterpart.
///
/// Also creates local branches for remote-only branches. If the current
/// branch was updated, resets the working tree to match.
///
/// Returns `Ok(true)` only if the current branch was updated, which means the
/// save files on disk changed. Updates to other branches leave the files, and
/// any saves not yet committed, alone.
fn fast_forward_all(quest_dir: &Path) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let mut newer_saves = None;

    // Determine which branch is currently checked out.
    let head_branch = repo
        .head()
        .ok()
        .and_then(|r| r.shorthand().ok().map(|s| s.to_string()));

    // Collect remote branch names.
    let remote_branches: Vec<String> = repo
        .branches(Some(BranchType::Remote))
        .map_err(|e| format!("Failed to list remote branches: {e}"))?
        .filter_map(|b| b.ok())
        .filter_map(|(branch, _)| branch.name().ok().map(|n| n.to_string()))
        .filter(|n| n.starts_with(&format!("{REMOTE_NAME}/")))
        .collect();

    for remote_branch_name in &remote_branches {
        let local_name = match remote_branch_name.strip_prefix(&format!("{REMOTE_NAME}/")) {
            // Not a timeline. Running `git fetch` by hand creates it.
            Some("HEAD") | None => continue,
            Some(n) => n,
        };

        let remote_ref = format!("refs/remotes/{remote_branch_name}");
        let remote_oid = repo
            .refname_to_id(&remote_ref)
            .map_err(|e| format!("Failed to resolve remote ref: {e}"))?;

        // Check if local branch exists.
        let local_ref = format!("refs/heads/{local_name}");
        match repo.refname_to_id(&local_ref) {
            Ok(local_oid) => {
                if local_oid == remote_oid {
                    continue; // Already up to date.
                }

                let (ahead, behind) = repo
                    .graph_ahead_behind(local_oid, remote_oid)
                    .map_err(|e| format!("Failed to compare '{local_name}': {e}"))?;

                if ahead > 0 {
                    continue; // Local is ahead or diverged — skip (don't lose local work).
                }

                if behind > 0 && head_branch.as_deref() == Some(local_name) {
                    newer_saves = Some(remote_oid);
                } else if behind > 0 {
                    // Fast-forward: move the local ref to the remote commit.
                    repo.reference(
                        &local_ref,
                        remote_oid,
                        true,
                        &format!("cloud sync: fast-forward {local_name}"),
                    )
                    .map_err(|e| format!("Failed to fast-forward '{local_name}': {e}"))?;
                }
            }
            Err(_) => {
                // Local branch doesn't exist — create it from remote.
                let remote_commit = repo
                    .find_commit(remote_oid)
                    .map_err(|e| format!("Failed to find remote commit: {e}"))?;

                repo.branch(local_name, &remote_commit, false)
                    .map_err(|e| format!("Failed to create branch '{local_name}': {e}"))?;
            }
        }
    }

    // The current branch comes last, so that nothing can fail once the save
    // files have been replaced. It must not move without them: the next save
    // would then count as newer than the cloud's version and replace it.
    let Some(oid) = newer_saves else {
        return Ok(false);
    };
    repo.find_commit(oid)
        .and_then(|commit| replace_saves(&repo, &commit))
        .map_err(|e| format!("Can't load newer saves: {e}"))?;
    Ok(true)
}

// ── High-level operations ────────────────────────────────────────────────

/// Link to GitHub: validate PAT, ensure repo, add remote, fetch, save config.
///
/// Returns the saved `CloudConfig` on success.
pub fn link_github(
    quest_dir: &Path,
    token: &str,
    repo_name: &str,
    private: bool,
) -> Result<CloudConfig, String> {
    // 1. Validate the token and get the username.
    let username = github_get_username(token)?;

    // 2. Ensure the remote repo exists.
    let clone_url = github_ensure_repo(token, repo_name, private)?;

    // 3. Add or update the git remote.
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let auth_url = authenticated_url(&clone_url, token);

    // Remove existing remote if present, then add fresh.
    if repo.find_remote(REMOTE_NAME).is_ok() {
        repo.remote_delete(REMOTE_NAME)
            .map_err(|e| format!("Failed to remove old remote: {e}"))?;
    }
    repo.remote(REMOTE_NAME, &auth_url)
        .map_err(|e| format!("Failed to add remote: {e}"))?;

    // 4. Configure fetch refspec so `fetch_all` works.
    configure_fetch_refspec(&repo)?;

    // 5. Fetch remote refs. Don't go on without them: a conflict with saves
    // already in the cloud would go unnoticed, and the upload that follows
    // would fail with an error that doesn't explain it.
    fetch_all(quest_dir, token)?;

    // 6. Save config.
    let config = CloudConfig {
        token: token.to_string(),
        username,
        repo_url: clone_url,
    };
    save_config(quest_dir, &config)?;

    Ok(config)
}

/// Link and download: validate PAT, ensure repo, then [`link_and_fetch`].
///
/// Designed for new machines restoring saves from the cloud. It doesn't touch
/// the save files, so it can run on a background thread. Whoever receives the
/// result applies the pull.
pub fn link_and_pull(
    quest_dir: &Path,
    token: &str,
    repo_name: &str,
) -> Result<CloudConfig, String> {
    let username = github_get_username(token)?;
    // Creates the repo if there is none with this name.
    let repo_url = github_ensure_repo(token, repo_name, true)?;
    let config = CloudConfig {
        token: token.to_string(),
        username,
        repo_url,
    };
    link_and_fetch(quest_dir, &config)?;
    Ok(config)
}

/// The part of [`link_and_pull`] that doesn't need GitHub's API: add remote,
/// fetch, save config.
pub fn link_and_fetch(quest_dir: &Path, config: &CloudConfig) -> Result<(), String> {
    // 1. Add or update the git remote.
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    let auth_url = authenticated_url(&config.repo_url, &config.token);

    if repo.find_remote(REMOTE_NAME).is_ok() {
        repo.remote_delete(REMOTE_NAME)
            .map_err(|e| format!("Failed to remove old remote: {e}"))?;
    }
    repo.remote(REMOTE_NAME, &auth_url)
        .map_err(|e| format!("Failed to add remote: {e}"))?;

    // 2. Configure fetch refspec so `fetch_all` works.
    configure_fetch_refspec(&repo)?;

    // 3. Fetch all branches from remote.
    fetch_all(quest_dir, &config.token)?;

    // 4. Save config.
    save_config(quest_dir, config)
}

/// Update the PAT for an existing cloud link.
///
/// Validates the new token, then updates the saved config and the git remote.
/// The existing repo link is preserved.
pub fn update_token(
    quest_dir: &Path,
    new_token: &str,
    config: &CloudConfig,
) -> Result<CloudConfig, String> {
    // 1. Validate the new token.
    let username = github_get_username(new_token)?;

    // 2. Put the new credentials in the git remote.
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    set_remote_url(&repo, &authenticated_url(&config.repo_url, new_token))?;
    configure_fetch_refspec(&repo)?;

    // 3. Save updated config.
    let new_config = CloudConfig {
        token: new_token.to_string(),
        username,
        repo_url: config.repo_url.clone(),
    };
    save_config(quest_dir, &new_config)?;

    Ok(new_config)
}

/// Point the cloud remote at `url`, which must be the same repository.
///
/// Don't delete the remote and add it again: that also deletes the branches
/// downloaded from it, and with them any conflict that is still open.
fn set_remote_url(repo: &Repository, url: &str) -> Result<(), String> {
    if repo.find_remote(REMOTE_NAME).is_ok() {
        repo.remote_set_url(REMOTE_NAME, url)
    } else {
        repo.remote(REMOTE_NAME, url).map(|_| ())
    }
    .map_err(|e| format!("Failed to update remote: {e}"))
}

/// Remove the cloud remote and delete the saved config.
pub fn unlink(quest_dir: &Path) -> Result<(), String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    if repo.find_remote(REMOTE_NAME).is_ok() {
        repo.remote_delete(REMOTE_NAME)
            .map_err(|e| format!("Failed to remove remote: {e}"))?;
    }

    delete_config(quest_dir)
}

/// Settle a conflict by overwriting the cloud's copy of a branch with the
/// local one.
///
/// The player compared the local version with the one downloaded last. If the
/// cloud has a different one by now, this uploads nothing and returns
/// `Ok(false)`, and the player must be asked again.
pub fn keep_local(quest_dir: &Path, branch_name: &str, token: &str) -> Result<bool, String> {
    let cloud_head = || {
        Repository::open(quest_dir)
            .and_then(|repo| {
                repo.refname_to_id(&format!("refs/remotes/{REMOTE_NAME}/{branch_name}"))
            })
            .ok()
    };
    let compared = cloud_head();
    fetch_all(quest_dir, token)?;
    if cloud_head() != compared {
        return Ok(false);
    }
    force_push_branch(quest_dir, branch_name, token)?;
    Ok(true)
}

/// Force-push a single branch to the cloud remote (overwrites remote history).
///
/// To settle a conflict, use [`keep_local`].
pub fn force_push_branch(quest_dir: &Path, branch_name: &str, token: &str) -> Result<(), String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;
    push_branch(&repo, branch_name, token, true).map_err(String::from)
}

/// Reset a local branch to match the remote, discarding local commits.
/// Unlike `fast_forward_all`, this works even when the branch has diverged.
///
/// Returns `Ok(true)` only if this is the current branch, which means the save
/// files on disk were replaced. Another branch leaves them alone.
pub fn reset_to_remote(quest_dir: &Path, branch_name: &str) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    // Resolve remote head.
    let remote_ref = format!("refs/remotes/{REMOTE_NAME}/{branch_name}");
    let remote_oid = repo
        .refname_to_id(&remote_ref)
        .map_err(|e| format!("Remote branch '{branch_name}' not found: {e}"))?;
    let remote_commit = repo
        .find_commit(remote_oid)
        .map_err(|e| format!("Failed to find remote commit: {e}"))?;

    // If this is the current branch, use git reset --hard which atomically
    // moves the branch ref, updates the index, and resets the working tree.
    let head_branch = repo
        .head()
        .ok()
        .and_then(|r| r.shorthand().ok().map(|s| s.to_string()));
    let is_current = head_branch.as_deref() == Some(branch_name);
    if is_current {
        replace_saves(&repo, &remote_commit)
            .map_err(|e| format!("Can't load the cloud's saves: {e}"))?;
    } else {
        // Not on this branch — just move the ref directly.
        let local_ref = format!("refs/heads/{branch_name}");
        repo.reference(
            &local_ref,
            remote_oid,
            true,
            &format!("cloud sync: reset {branch_name} to remote"),
        )
        .map_err(|e| format!("Failed to reset branch: {e}"))?;
    }

    Ok(is_current)
}

/// Create a backup branch at the current local head (e.g.
/// `backup-main-20260223-1430`), then [`reset_to_remote`].
///
/// The backup holds only what is committed, so commit the current progress
/// first (#840).
pub fn backup_and_reset(quest_dir: &Path, branch_name: &str) -> Result<bool, String> {
    let repo = Repository::open(quest_dir).map_err(|e| format!("Failed to open repo: {e}"))?;

    // Before the backup, or trying again would find that it exists already.
    check_unlocked(&repo).map_err(|e| format!("Can't load the cloud's saves: {e}"))?;

    // Resolve local head.
    let local_oid = repo
        .refname_to_id(&format!("refs/heads/{branch_name}"))
        .map_err(|e| format!("Branch '{branch_name}' not found: {e}"))?;
    let local_commit = repo
        .find_commit(local_oid)
        .map_err(|e| format!("Failed to find commit: {e}"))?;

    // Generate a timestamped backup name.
    let time = UtcTime::now().format_local("%Y%m%d-%H%M");
    let backup_name = format!("backup-{branch_name}-{time}");

    // Create backup branch at local head.
    repo.branch(&backup_name, &local_commit, false)
        .map_err(|e| format!("Failed to create backup branch: {e}"))?;

    reset_to_remote(quest_dir, branch_name)
}

// ── Internal helpers ─────────────────────────────────────────────────────

/// Configure the fetch refspec for the cloud remote so that `git fetch`
/// populates `refs/remotes/cloud/*`.
fn configure_fetch_refspec(repo: &Repository) -> Result<(), String> {
    // Check if the refspec is already configured.
    let remote = repo
        .find_remote(REMOTE_NAME)
        .map_err(|e| format!("Remote not found: {e}"))?;

    let expected = format!("+refs/heads/*:refs/remotes/{REMOTE_NAME}/*");
    let has_refspec = remote
        .fetch_refspecs()
        .map(|specs| specs.iter().any(|s| s.is_ok_and(|s| s == expected)))
        .unwrap_or(false);

    if !has_refspec {
        repo.remote_add_fetch(REMOTE_NAME, &expected)
            .map_err(|e| format!("Failed to configure fetch refspec: {e}"))?;
    }

    Ok(())
}

/// Check whether an error message indicates an authentication failure (expired/revoked PAT).
///
/// Matches HTTP 401/403 status codes as [`check_status`] writes them, and common GitHub auth
/// error strings. Excludes rate-limiting (HTTP 403 with "rate limit") which is transient, not
/// an auth issue.
pub fn is_auth_error(error_msg: &str) -> bool {
    let msg = error_msg.to_lowercase();
    // Rate-limiting is NOT an auth error — user doesn't need a new token.
    if msg.contains("rate limit") {
        return false;
    }
    msg.contains("status code 401")
        || msg.contains("status code 403")
        || msg.contains("bad credentials")
        || msg.contains(TOKEN_REJECTED)
        || (msg.contains("401") && (msg.contains("unauthorized") || msg.contains("auth")))
}

/// [`explain_cloud_error`] for places with room for one short line. Messages the
/// game doesn't recognize are cut to 60 characters.
pub fn sanitize_cloud_error(error_msg: &str) -> String {
    let message = explain_cloud_error(error_msg);
    if message == error_msg && message.chars().count() > 60 && !message.starts_with(UPLOAD_REFUSED)
    {
        let start: String = message.chars().take(57).collect();
        return format!("{start}...");
    }
    message
}

/// Convert a raw cloud error message into a user-friendly string.
pub fn explain_cloud_error(error_msg: &str) -> String {
    // Before anything that could match a part of the path.
    if let Some(note) = locked_note(error_msg) {
        return note;
    }
    // GitHub's own words for why say more than anything below.
    if error_msg.starts_with(UPLOAD_REFUSED) {
        return error_msg.to_string();
    }
    // Git writes "unexpected http status code: 503".
    let msg = error_msg.to_lowercase().replace("code: ", "code ");
    if msg.contains("rate limit") {
        return "GitHub rate limit reached — try again in a minute".to_string();
    }
    if msg.contains("status code 500")
        || msg.contains("status code 502")
        || msg.contains("status code 503")
    {
        return "GitHub is temporarily unavailable — try again later".to_string();
    }
    if msg.contains("connection") && (msg.contains("refused") || msg.contains("reset")) {
        return "Could not connect to GitHub — check your internet".to_string();
    }
    // A computer without internet. Git, ureq, and each system word it differently.
    let no_network = [
        "dns",
        "resolve",
        "lookup address",
        "host not found",
        "unreachable",
        "no route to host",
    ];
    if no_network.iter().any(|text| msg.contains(text)) {
        return "Could not reach GitHub — check your internet".to_string();
    }
    // OpenSSL hides that it was a timeout and only passes on the last errno.
    if msg.contains("timed out")
        || msg.contains("timeout")
        || msg.contains("resource temporarily unavailable")
    {
        return "GitHub timed out — try again".to_string();
    }
    if is_auth_error(error_msg) {
        return "GitHub rejected the token — enter a new one".to_string();
    }
    error_msg.to_string()
}

// ── Tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticated_url_inserts_token() {
        let url = "https://github.com/user/repo.git";
        let result = authenticated_url(url, "ghp_abc123");
        assert_eq!(
            result,
            "https://x-access-token:ghp_abc123@github.com/user/repo.git"
        );
    }

    #[test]
    fn authenticated_url_handles_no_https() {
        // If the URL doesn't start with https://, replacen does nothing.
        let url = "http://github.com/user/repo.git";
        let result = authenticated_url(url, "token");
        assert_eq!(result, "http://github.com/user/repo.git");
    }

    #[test]
    fn fast_forward_reports_only_changes_to_the_current_branch() {
        let dir = tempfile::tempdir().unwrap();
        let save = dir.path().join("save.json");
        let vault = crate::history::HistoryRepo::init(dir.path()).unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        let remote_at = |branch: &str, oid| {
            let name = format!("refs/remotes/{REMOTE_NAME}/{branch}");
            repo.reference(&name, oid, true, "test").unwrap();
        };
        let head = || repo.refname_to_id("refs/heads/main").unwrap();

        std::fs::write(&save, "old").unwrap();
        vault.commit_raw("old").unwrap();
        let old = head();
        std::fs::write(&save, "new").unwrap();
        vault.commit_raw("new").unwrap();
        let new = head();
        // Another machine made the newer save; this one is still on the old.
        repo.reset(
            repo.find_commit(old).unwrap().as_object(),
            git2::ResetType::Hard,
            None,
        )
        .unwrap();

        // The remote matches, or only has news about another timeline.
        std::fs::write(&save, "not committed yet").unwrap();
        remote_at("main", old);
        assert_eq!(fast_forward_all(dir.path()), Ok(false));
        remote_at("other", old);
        assert_eq!(fast_forward_all(dir.path()), Ok(false));
        remote_at("other", new);
        assert_eq!(fast_forward_all(dir.path()), Ok(false));
        assert_eq!(repo.refname_to_id("refs/heads/other").unwrap(), new);
        assert_eq!(std::fs::read_to_string(&save).unwrap(), "not committed yet");

        remote_at("main", new);
        assert_eq!(fast_forward_all(dir.path()), Ok(true));
        assert_eq!(std::fs::read_to_string(&save).unwrap(), "new");
    }

    /// A player who runs `git fetch` in the save folder gets a `cloud/HEAD`.
    #[test]
    fn a_pull_ignores_the_clouds_head() {
        let dir = tempfile::tempdir().unwrap();
        crate::history::HistoryRepo::init(dir.path()).unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        let tip = repo.head().unwrap().target().unwrap();
        let (main, head) = ("refs/remotes/cloud/main", "refs/remotes/cloud/HEAD");
        repo.reference(main, tip, true, "test").unwrap();
        repo.reference_symbolic(head, main, true, "test").unwrap();
        assert!(!fast_forward_all(dir.path()).unwrap());
        assert_eq!(repo.branches(Some(BranchType::Local)).unwrap().count(), 1);
    }

    #[test]
    fn a_new_token_keeps_an_open_conflict() {
        let dir = tempfile::tempdir().unwrap();
        crate::history::HistoryRepo::init(dir.path()).unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        let theirs = format!("refs/remotes/{REMOTE_NAME}/main");
        for token in ["old", "new"] {
            let url = authenticated_url("https://github.com/u/r.git", token);
            set_remote_url(&repo, &url).unwrap();
            configure_fetch_refspec(&repo).unwrap();
            if token == "old" {
                let main = repo.refname_to_id("refs/heads/main").unwrap();
                repo.reference(&theirs, main, true, "test").unwrap();
            }
        }
        let url = repo.find_remote(REMOTE_NAME).unwrap();
        assert!(url.url().unwrap().contains("new@"));
        assert!(repo.refname_to_id(&theirs).is_ok());
    }

    /// A restore first pushes the current progress, so the cloud already has
    /// everything the player is going back from.
    #[test]
    fn a_pull_does_not_undo_a_restore() {
        let dir = tempfile::tempdir().unwrap();
        let save = dir.path().join("save.json");
        let vault = crate::history::HistoryRepo::init(dir.path()).unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        let head = || repo.refname_to_id("refs/heads/main").unwrap();
        for content in ["old", "new"] {
            std::fs::write(&save, content).unwrap();
            vault.commit_raw(content).unwrap();
        }
        let old = vault.list_commits("main").unwrap()[1].id.clone();
        let pushed = head();
        let remote_main = format!("refs/remotes/{REMOTE_NAME}/main");
        repo.reference(&remote_main, pushed, true, "test").unwrap();

        vault.restore_to(&old).unwrap();
        assert!(check_divergence(dir.path()).unwrap().is_none());
        assert_eq!(fast_forward_all(dir.path()), Ok(false));
        assert_eq!(std::fs::read_to_string(&save).unwrap(), "old");
        // The next push is a plain update, so other machines get the restore.
        assert_eq!(repo.graph_ahead_behind(head(), pushed).unwrap(), (1, 0));
    }

    #[test]
    fn config_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let config = CloudConfig {
            token: "ghp_test".to_string(),
            username: "testuser".to_string(),
            repo_url: "https://github.com/testuser/quest-saves.git".to_string(),
        };

        save_config(dir.path(), &config).unwrap();
        let loaded = load_config(dir.path()).unwrap();
        assert_eq!(loaded.token, config.token);
        assert_eq!(loaded.username, config.username);
        assert_eq!(loaded.repo_url, config.repo_url);
    }

    #[test]
    fn config_load_missing_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load_config(dir.path()).is_none());
    }

    #[test]
    fn config_delete_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        // Deleting non-existent config should succeed.
        assert!(delete_config(dir.path()).is_ok());
    }

    #[test]
    fn config_delete_removes_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = CloudConfig {
            token: "t".to_string(),
            username: "u".to_string(),
            repo_url: "r".to_string(),
        };
        save_config(dir.path(), &config).unwrap();
        assert!(load_config(dir.path()).is_some());

        delete_config(dir.path()).unwrap();
        assert!(load_config(dir.path()).is_none());
    }

    /// Goes through ureq, so that a change in what it reports fails here.
    #[test]
    fn what_github_answers_is_recognized() {
        use std::io::{Read, Write};
        let limit = r#"{"message": "API rate limit exceeded for user ID 1."}"#;
        let other_limit = r#"{"message": "You have exceeded a secondary rate limit."}"#;
        let no_access = r#"{"message": "Resource not accessible by this token"}"#;
        for (answer, body, is_auth, shown) in [
            ("401 Unauthorized", "", true, "GitHub rejected"),
            ("403 Forbidden", no_access, true, "GitHub rejected"),
            ("403 Forbidden", limit, false, "GitHub rate limit"),
            ("429 Too Many", other_limit, false, "GitHub rate limit"),
            ("503 Unavailable", "<html>", false, "GitHub is temporar"),
        ] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/user", listener.local_addr().unwrap());
            let server = std::thread::spawn(move || {
                let (mut connection, _) = listener.accept().unwrap();
                let _ = connection.read(&mut [0; 4096]);
                let length = body.len();
                let head = format!("HTTP/1.1 {answer}\r\nContent-Length: {length}");
                write!(connection, "{head}\r\nConnection: close\r\n\r\n{body}").unwrap();
            });
            let error = check_status(github_agent().get(&url).call().unwrap()).unwrap_err();
            server.join().unwrap();
            assert_eq!(is_auth_error(&error), is_auth, "{error}");
            let text = sanitize_cloud_error(&error);
            assert!(text.starts_with(shown), "{error} is shown as {text}");
        }
    }

    #[test]
    fn is_auth_error_detects_401() {
        assert!(is_auth_error(
            "https://api.github.com/user: status code 401"
        ));
    }

    #[test]
    fn is_auth_error_detects_403() {
        assert!(is_auth_error("GitHub API error: status code 403"));
    }

    #[test]
    fn is_auth_error_detects_bad_credentials() {
        assert!(is_auth_error("Bad credentials"));
    }

    #[test]
    fn is_auth_error_rejects_404() {
        assert!(!is_auth_error("status code 404"));
    }

    #[test]
    fn is_auth_error_rejects_network_error() {
        assert!(!is_auth_error("connection refused"));
    }

    #[test]
    fn is_auth_error_rejects_rate_limit() {
        assert!(!is_auth_error("API rate limit exceeded for user"));
        assert!(!is_auth_error("status code 403 - rate limit"));
    }

    #[test]
    fn sanitize_cloud_error_rate_limit() {
        let msg = sanitize_cloud_error("API rate limit exceeded for user");
        assert!(msg.contains("rate limit"));
        assert!(msg.contains("try again"));
    }

    #[test]
    fn sanitize_cloud_error_server_down() {
        let msg = sanitize_cloud_error("GitHub API error: status code 502");
        assert!(msg.contains("temporarily unavailable"));
    }

    #[test]
    fn sanitize_cloud_error_no_network() {
        for raw in [
            "GitHub API error: io: failed to lookup address information: \
             nodename nor servname provided, or not known",
            "GitHub API error: io: failed to lookup address information: \
             Temporary failure in name resolution",
            "GitHub API error: io: Network is unreachable (os error 51)",
            "GitHub API error: io: No route to host (os error 65)",
            "GitHub API error: host not found",
            "Failed to fetch from cloud: failed to resolve address for github.com: \
             nodename nor servname provided, or not known; class=Net (12)",
        ] {
            let msg = sanitize_cloud_error(raw);
            assert!(msg.contains("Could not reach GitHub"), "{raw}: {msg}");
        }
    }

    #[test]
    fn sanitize_cloud_error_timeout() {
        for raw in [
            "operation timed out",
            // Git over HTTPS on Linux.
            "Failed to fetch from cloud: SSL error: syscall failure: \
             Resource temporarily unavailable; class=Os (2)",
        ] {
            let msg = sanitize_cloud_error(raw);
            assert!(msg.contains("timed out"), "{msg}");
        }
    }

    #[test]
    fn sanitize_cloud_error_passes_short_unknown() {
        assert_eq!(sanitize_cloud_error("some error"), "some error");
    }

    #[test]
    fn sanitize_cloud_error_truncates_long_messages() {
        let long = "a".repeat(100);
        let result = sanitize_cloud_error(&long);
        assert!(result.len() < 65);
        assert!(result.ends_with("..."));
        // A folder name can put any character at the cut.
        assert!(sanitize_cloud_error(&"é".repeat(100)).ends_with("é..."));
    }

    #[test]
    fn explain_cloud_error_keeps_the_whole_message() {
        let long = "a".repeat(100);
        assert_eq!(explain_cloud_error(&long), long);
    }
}
