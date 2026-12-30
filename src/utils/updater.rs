//! Auto-update functionality for Quest.
//!
//! Checks GitHub releases for updates and handles download/installation.

use crate::core::clock::UtcTime;
use serde::Deserialize;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Repository owner and name for GitHub API
const GITHUB_OWNER: &str = "stphung";
const GITHUB_REPO: &str = "quest";

/// Information about a GitHub release
#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub commit: String,
    pub date: String,
    pub download_url: Option<String>,
}

/// A commit in the changelog
#[derive(Debug, Clone)]
pub struct ChangelogEntry {
    pub message: String,
    pub committed_at: Option<String>,
}

/// A commit summary for timeline/history displays.
#[derive(Debug, Clone)]
pub struct CommitSummary {
    pub text: String,
    pub committed_at: Option<String>,
}

/// Result of checking for updates
#[derive(Debug)]
pub enum UpdateCheck {
    /// No update available, already on latest
    UpToDate,
    /// Update available with release info and changelog
    UpdateAvailable {
        current_commit: String,
        current_date: String,
        latest: ReleaseInfo,
        changelog: Vec<ChangelogEntry>,
    },
    /// Failed to check (network error, etc.)
    CheckFailed(String),
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    published_at: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitHubCompare {
    commits: Vec<GitHubCommit>,
}

#[derive(Deserialize)]
struct GitHubCommit {
    sha: String,
    commit: GitHubCommitDetail,
}

#[derive(Deserialize)]
struct GitHubCommitDetail {
    message: String,
    author: Option<GitHubCommitPerson>,
    committer: Option<GitHubCommitPerson>,
}

#[derive(Deserialize)]
struct GitHubCommitPerson {
    date: Option<String>,
}

fn commit_date_iso(commit: &GitHubCommit) -> Option<String> {
    commit
        .commit
        .committer
        .as_ref()
        .and_then(|p| p.date.clone())
        .or_else(|| commit.commit.author.as_ref().and_then(|p| p.date.clone()))
}

/// Parse release tag to extract full commit hash.
/// Format: "build-4993005923a4924e5c338655f872ea9ebc9efe10" -> full hash
fn parse_release_tag(tag: &str) -> Option<String> {
    tag.strip_prefix("build-").map(|s| s.to_string())
}

/// Shorten a commit hash for display (7 chars).
fn short_commit(hash: &str) -> String {
    hash.chars().take(7).collect()
}

/// Parse published_at timestamp to extract date.
/// Format: "2026-02-02T18:30:13Z" -> "2026-02-02"
fn parse_release_date(timestamp: &str) -> String {
    timestamp.chars().take(10).collect()
}

/// Get the asset name for the current platform.
fn get_platform_asset_name() -> &'static str {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        "quest-x86_64-unknown-linux-gnu.tar.gz"
    }

    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "quest-x86_64-apple-darwin.tar.gz"
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "quest-aarch64-apple-darwin.tar.gz"
    }

    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        "quest-x86_64-pc-windows-msvc.zip"
    }

    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
    )))]
    {
        "unsupported-platform"
    }
}

/// Fetch the latest release from GitHub.
fn fetch_latest_release() -> Result<GitHubRelease, Box<dyn Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_OWNER, GITHUB_REPO
    );

    let response: GitHubRelease = ureq::get(&url)
        .header("User-Agent", "quest-updater")
        .call()?
        .into_body()
        .read_json()?;

    Ok(response)
}

/// Fetch changelog between two commits.
fn fetch_changelog(from: &str, to: &str) -> Result<Vec<ChangelogEntry>, Box<dyn Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/compare/{}...{}",
        GITHUB_OWNER, GITHUB_REPO, from, to
    );

    let response: GitHubCompare = ureq::get(&url)
        .header("User-Agent", "quest-updater")
        .call()?
        .into_body()
        .read_json()?;

    let entries: Vec<ChangelogEntry> = response
        .commits
        .into_iter()
        .rev() // Reverse to show newest commits first
        .map(|c| {
            // Take first line of commit message
            let message = c.commit.message.lines().next().unwrap_or("").to_string();
            let committed_at = commit_date_iso(&c);
            ChangelogEntry {
                message,
                committed_at,
            }
        })
        .collect();

    Ok(entries)
}

/// Check for updates against the current build.
pub fn check_for_updates(current_commit: &str, current_date: &str) -> UpdateCheck {
    // Fetch latest release
    let release = match fetch_latest_release() {
        Ok(r) => r,
        Err(e) => return UpdateCheck::CheckFailed(e.to_string()),
    };

    // Parse release info
    let latest_commit_full = match parse_release_tag(&release.tag_name) {
        Some(c) => c,
        None => return UpdateCheck::CheckFailed("Invalid release tag format".to_string()),
    };

    // Compare short commits (7 chars) to handle both local builds (7 char)
    // and release builds (full hash in tag, 7 char in binary)
    let latest_commit_short = short_commit(&latest_commit_full);
    let current_commit_short = short_commit(current_commit);

    // Check if we're already up to date (same commit)
    if latest_commit_short == current_commit_short {
        return UpdateCheck::UpToDate;
    }

    let latest_date = parse_release_date(&release.published_at);

    // Only skip update if we're on a NEWER commit (different commit + newer date)
    // This prevents "updating" to an older release when on a dev build
    // But allows updating when commits differ, even if dates are the same
    if current_commit_short != latest_commit_short && current_date > latest_date.as_str() {
        return UpdateCheck::UpToDate;
    }

    // Find download URL for current platform
    let asset_name = get_platform_asset_name();
    let download_url = release
        .assets
        .iter()
        .find(|a| a.name == asset_name)
        .map(|a| a.browser_download_url.clone());

    // Fetch changelog using full commit hashes for GitHub API
    let changelog = fetch_changelog(current_commit, &latest_commit_full).unwrap_or_default();

    UpdateCheck::UpdateAvailable {
        current_commit: current_commit.to_string(),
        current_date: current_date.to_string(),
        latest: ReleaseInfo {
            commit: latest_commit_full,
            date: latest_date,
            download_url,
        },
        changelog,
    }
}

/// Get the Quest data directory (~/.quest)
fn get_quest_dir() -> Option<PathBuf> {
    crate::core::paths::get_quest_dir().ok()
}

/// Backup all character saves to a timestamped directory.
/// Returns the backup path on success, or None if no saves exist.
pub fn backup_saves() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let quest_dir = get_quest_dir().ok_or("Could not find home directory")?;

    if !quest_dir.exists() {
        return Ok(None); // No saves to backup
    }

    let _guard = crate::core::save_file::complete_save(&quest_dir)?;
    // Find all JSON files (character saves)
    let saves: Vec<_> = fs::read_dir(&quest_dir)?
        .filter_map(|e| e.ok())
        // A legacy credential file can share the save directory.
        .filter(|e| e.file_name() != ".cloud.json")
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "json"))
        .collect();

    if saves.is_empty() {
        return Ok(None); // No saves to backup
    }

    // Create backup directory with timestamp
    let timestamp = UtcTime::now().format_local("%Y-%m-%d_%H%M%S");
    let backup_dir = quest_dir.join("backups").join(timestamp);
    fs::create_dir_all(&backup_dir)?;

    // Copy each save file
    for entry in saves {
        let src = entry.path();
        let dst = backup_dir.join(entry.file_name());
        fs::copy(&src, &dst)?;
    }

    Ok(Some(backup_dir))
}

/// Download a file from URL to the specified path, showing progress.
pub fn download_file(
    url: &str,
    dest: &Path,
    progress_callback: impl Fn(u64, u64),
) -> Result<(), Box<dyn Error>> {
    let response = ureq::get(url)
        .header("User-Agent", "quest-updater")
        .call()?;

    let total_size: u64 = response
        .headers()
        .get("Content-Length")
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut reader = response.into_body().into_reader();
    let mut file = File::create(dest)?;
    let mut downloaded: u64 = 0;
    let mut buffer = [0u8; 8192];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        file.write_all(&buffer[..bytes_read])?;
        downloaded += bytes_read as u64;
        progress_callback(downloaded, total_size);
    }

    Ok(())
}

/// Extract a tar.gz archive to a directory.
#[cfg(not(target_os = "windows"))]
pub fn extract_archive(archive_path: &Path, dest_dir: &Path) -> Result<PathBuf, Box<dyn Error>> {
    use flate2::read::GzDecoder;
    use tar::Archive;

    let file = File::open(archive_path)?;
    let decoder = GzDecoder::new(file);
    let mut archive = Archive::new(decoder);

    archive.unpack(dest_dir)?;

    // Return path to extracted binary
    Ok(dest_dir.join("quest"))
}

/// Extract a zip archive to a directory.
#[cfg(target_os = "windows")]
pub fn extract_archive(archive_path: &Path, dest_dir: &Path) -> Result<PathBuf, Box<dyn Error>> {
    use std::io::BufReader;
    use zip::ZipArchive;

    let file = File::open(archive_path)?;
    let reader = BufReader::new(file);
    let mut archive = ZipArchive::new(reader)?;

    archive.extract(dest_dir)?;

    // Return path to extracted binary
    Ok(dest_dir.join("quest.exe"))
}

/// Replace the current binary with a new one.
///
/// If that fails, the old binary is put back.
pub fn replace_binary(new_binary: &Path) -> Result<(), Box<dyn Error>> {
    let current_exe = std::env::current_exe()?;
    replace_program(&current_exe, new_binary)?;

    // On macOS, ad-hoc sign the binary to prevent Gatekeeper from killing it
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let _ = Command::new("codesign")
            .args(["-s", "-", "-f"])
            .arg(&current_exe)
            .output();
        // Ignore errors - codesign may not be available, but binary might still work
    }

    Ok(())
}

fn replace_program(current: &Path, new: &Path) -> Result<(), Box<dyn Error>> {
    // Writing to a running program fails on Linux with ETXTBSY (Text file busy).
    // Rename it out of the way first. It keeps running under the new name.
    let old = current.with_extension(if cfg!(windows) { "exe.old" } else { "old" });
    match fs::rename(current, &old) {
        Ok(()) => {
            let result = install(current, new);
            keep_or_restore(result, current, &old, || fs::rename(&old, current))?;
            // Ignore errors: Windows cannot delete a program that is running.
            let _ = fs::remove_file(&old);
            Ok(())
        }
        Err(e) if cfg!(windows) => Err(e.into()),
        // The folder may be read-only while the program itself can be written.
        Err(rename_err) => overwrite_program(current, new)
            .map_err(|e| format!("rename failed: {rename_err}, copy failed: {e}").into()),
    }
}

/// Put the new program where no file is.
fn install(current: &Path, new: &Path) -> io::Result<()> {
    fs::copy(new, current)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(current, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Write the new program over the current one.
fn overwrite_program(current: &Path, new: &Path) -> Result<(), Box<dyn Error>> {
    // Fails without a change if the program cannot be written.
    File::options().write(true).open(current)?;
    // Its folder takes no other file, so keep a copy next to the download.
    let old = new.with_extension("old");
    fs::copy(current, &old)?;
    let overwrite = |from: &Path| -> io::Result<()> {
        io::copy(&mut File::open(from)?, &mut File::create(current)?)?;
        Ok(())
    };
    keep_or_restore(overwrite(new), current, &old, || overwrite(&old))
}

/// After a failed replacement, put the old program back, and say where it is if
/// that fails as well.
fn keep_or_restore(
    replaced: io::Result<()>,
    current: &Path,
    old: &Path,
    restore: impl FnOnce() -> io::Result<()>,
) -> Result<(), Box<dyn Error>> {
    let Err(error) = replaced else {
        return Ok(());
    };
    match restore() {
        Ok(()) => Err(format!("{error}. The old version is still installed.").into()),
        Err(restore_error) => Err(format!(
            "{error}. The old version could not be put back either: {restore_error}. \
             It is now at {}. Move it to {} to use it again.",
            old.display(),
            current.display()
        )
        .into()),
    }
}

/// Full update information for in-game display
#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub current_version: String,
    pub current_commit: String,
    pub new_version: String,
    pub new_commit: String,
    pub changelog: Vec<String>,
    pub changelog_times: Vec<Option<String>>,
    pub changelog_total: usize,
    pub current_and_previous: Vec<String>,
    pub current_and_previous_times: Vec<Option<String>>,
}

/// Result of in-game background update checks.
#[derive(Debug, Clone)]
pub enum UpdateInfoStatus {
    /// A newer release is available.
    UpdateAvailable(UpdateInfo),
    /// Current build matches or is newer than latest release.
    UpToDate {
        /// Recent changes in the current build (commit summaries).
        current_and_previous: Vec<String>,
        current_and_previous_times: Vec<Option<String>>,
    },
    /// Could not determine update status (network/auth/etc.).
    CheckFailed(String),
}

/// Fetch commit summaries from a branch/revision head (newest first).
fn fetch_commit_summaries(head: &str, limit: usize) -> Result<Vec<CommitSummary>, Box<dyn Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/commits?sha={}&per_page={}",
        GITHUB_OWNER, GITHUB_REPO, head, limit
    );

    let response: Vec<GitHubCommit> = ureq::get(&url)
        .header("User-Agent", "quest-updater")
        .call()?
        .into_body()
        .read_json()?;

    Ok(response
        .into_iter()
        .map(|c| {
            let msg = c.commit.message.lines().next().unwrap_or("").to_string();
            let text = if msg.is_empty() {
                short_commit(&c.sha)
            } else {
                format!("{}  {}", short_commit(&c.sha), msg)
            };
            let committed_at = commit_date_iso(&c);
            CommitSummary { text, committed_at }
        })
        .collect())
}

/// Check for updates and return full info including changelog.
pub fn check_update_info() -> UpdateInfoStatus {
    use crate::utils::build_info::{BUILD_COMMIT, BUILD_DATE};

    match check_for_updates(BUILD_COMMIT, BUILD_DATE) {
        UpdateCheck::UpdateAvailable {
            current_commit,
            current_date,
            latest,
            changelog,
        } => {
            let total = changelog.len();
            let pending_changelog: Vec<ChangelogEntry> = changelog
                .into_iter()
                .take(30) // Keep a larger preview for splash sections
                .map(|e| {
                    // Take first line only (multi-line commit messages)
                    let message = e.message.lines().next().unwrap_or(&e.message).to_string();
                    ChangelogEntry {
                        message,
                        committed_at: e.committed_at,
                    }
                })
                .collect();
            let changelog_text = pending_changelog
                .iter()
                .map(|e| e.message.clone())
                .collect::<Vec<_>>();
            let changelog_times = pending_changelog
                .iter()
                .map(|e| e.committed_at.clone())
                .collect::<Vec<_>>();

            // Show "your current build + 5 before it" as a version timeline.
            let current_commit_short = short_commit(&current_commit);
            let current_and_previous =
                fetch_commit_summaries(&current_commit, 6).unwrap_or_else(|_| {
                    vec![CommitSummary {
                        text: format!("{}  (current build)", current_commit_short),
                        committed_at: None,
                    }]
                });
            let current_and_previous_text = current_and_previous
                .iter()
                .map(|e| e.text.clone())
                .collect::<Vec<_>>();
            let current_and_previous_times = current_and_previous
                .iter()
                .map(|e| e.committed_at.clone())
                .collect::<Vec<_>>();

            UpdateInfoStatus::UpdateAvailable(UpdateInfo {
                current_version: current_date,
                current_commit: current_commit_short,
                new_version: latest.date,
                new_commit: short_commit(&latest.commit),
                changelog: changelog_text,
                changelog_times,
                changelog_total: total,
                current_and_previous: current_and_previous_text,
                current_and_previous_times,
            })
        }
        UpdateCheck::UpToDate => {
            let current_commit_short = short_commit(BUILD_COMMIT);
            let current_and_previous =
                fetch_commit_summaries(BUILD_COMMIT, 6).unwrap_or_else(|_| {
                    vec![CommitSummary {
                        text: format!("{}  (current build)", current_commit_short),
                        committed_at: None,
                    }]
                });
            let current_and_previous_text = current_and_previous
                .iter()
                .map(|e| e.text.clone())
                .collect::<Vec<_>>();
            let current_and_previous_times = current_and_previous
                .iter()
                .map(|e| e.committed_at.clone())
                .collect::<Vec<_>>();
            UpdateInfoStatus::UpToDate {
                current_and_previous: current_and_previous_text,
                current_and_previous_times,
            }
        }
        UpdateCheck::CheckFailed(err) => UpdateInfoStatus::CheckFailed(err),
    }
}

/// Run the update command (quest update).
/// Returns Ok(true) if updated, Ok(false) if already up to date.
pub fn run_update_command() -> Result<bool, Box<dyn Error>> {
    use crate::utils::build_info::{BUILD_COMMIT, BUILD_DATE};

    println!("Checking for updates...\n");

    let check = check_for_updates(BUILD_COMMIT, BUILD_DATE);

    match check {
        UpdateCheck::UpToDate => {
            println!("No updates available.\n");
            println!("  Current version: {} ({})", BUILD_DATE, BUILD_COMMIT);
            println!("\nYou're running the latest version!");
            Ok(false)
        }
        UpdateCheck::CheckFailed(err) => {
            eprintln!("Failed to check for updates: {}", err);
            Err(err.into())
        }
        UpdateCheck::UpdateAvailable {
            current_commit,
            current_date,
            latest,
            changelog,
        } => {
            println!("Update available!");
            println!("  Your build:  {} ({})", current_date, current_commit);
            println!(
                "  Latest:      {} ({})",
                latest.date,
                short_commit(&latest.commit)
            );
            println!();

            // Show changelog (max 15 entries)
            if !changelog.is_empty() {
                println!("What's new:");
                for entry in changelog.iter().take(15) {
                    println!("  • {}", entry.message);
                }
                if changelog.len() > 15 {
                    println!("  ...and {} more", changelog.len() - 15);
                }
                println!();
            }

            // Check for download URL
            let download_url = match &latest.download_url {
                Some(url) => url,
                None => {
                    eprintln!("No download available for your platform.");
                    return Err("Unsupported platform".into());
                }
            };

            // Ask user to confirm
            print!("Install update? [Y/n] ");
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim().to_lowercase();
            if input == "n" || input == "no" {
                println!("Update cancelled.");
                return Ok(false);
            }

            // Get current executable path for display
            let current_exe = std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "quest".to_string());

            // Set up paths
            let temp_dir = std::env::temp_dir().join("quest-update");
            let archive_path = temp_dir.join("update.archive");

            // Show the plan
            println!("Update plan:");
            let backups = crate::core::paths::get_quest_dir()
                .map(|dir| dir.join("backups").display().to_string())
                .unwrap_or_else(|_| "~/.quest/backups".to_string());
            println!("  1. Backup saves to {backups}");
            println!(
                "  2. Download {} to {}",
                download_url,
                archive_path.display()
            );
            println!("  3. Extract archive to {}", temp_dir.display());
            println!("  4. Replace {}", current_exe);
            println!();

            // Step 1: Backup saves
            println!("[1/4] Backing up saves...");
            match backup_saves() {
                Ok(Some(path)) => {
                    println!("       ✓ Saved to: {}", path.display());
                }
                Ok(None) => {
                    println!("       ✓ Skipped (no saves found)");
                }
                Err(e) => {
                    println!("       ✗ Failed: {}", e);
                    return Err(e);
                }
            }

            // Step 2: Download update
            println!("[2/4] Downloading update...");
            fs::create_dir_all(&temp_dir)?;
            print!("       ");
            io::stdout().flush()?;
            download_file(download_url, &archive_path, |downloaded, total| {
                if let Some(percent) = (downloaded * 100).checked_div(total) {
                    print!("\r       {}%", percent);
                    let _ = io::stdout().flush();
                }
            })?;
            println!("\r       ✓ Downloaded");

            // Step 3: Extract archive
            println!("[3/4] Extracting archive...");
            let new_binary = extract_archive(&archive_path, &temp_dir)?;
            println!("       ✓ Extracted to: {}", new_binary.display());

            // Step 4: Replace binary
            println!("[4/4] Replacing binary...");
            replace_binary(&new_binary)?;
            println!("       ✓ Replaced: {}", current_exe);

            // Cleanup
            println!();
            println!("Cleaning up temporary files...");
            let _ = fs::remove_dir_all(&temp_dir);
            println!("       ✓ Done");

            println!();
            println!("✓ Update complete! Run 'quest' to play.");

            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_release_tag() {
        assert_eq!(
            parse_release_tag("build-4993005923a4924e5c338655f872ea9ebc9efe10"),
            Some("4993005923a4924e5c338655f872ea9ebc9efe10".to_string())
        );
        assert_eq!(parse_release_tag("v1.0.0"), None);
        assert_eq!(parse_release_tag("build-abc"), Some("abc".to_string()));
    }

    #[test]
    fn test_short_commit() {
        assert_eq!(
            short_commit("4993005923a4924e5c338655f872ea9ebc9efe10"),
            "4993005"
        );
        assert_eq!(short_commit("abc"), "abc");
    }

    /// #888: a hero's crossing has its own file, beside the hero's.
    #[test]
    fn a_backup_holds_the_crossing_and_colony_of_every_hero() {
        use crate::vessel::{colony::ColonyState, persistence::*, voyage::VoyageState};
        let dir = crate::core::paths::test_support::QuestDirGuard::new();
        for id in ["a", "b"] {
            save_voyage(&VoyageState::begin(
                id.into(),
                1,
                crate::core::clock::UtcTime::now(),
            ))
            .unwrap();
            save_colony(&ColonyState::found(id.into())).unwrap();
        }
        let legacy = dir.path().join(".cloud.json");
        fs::write(&legacy, "legacy").unwrap();
        let backup = backup_saves().unwrap().expect("a backup");
        assert!(!backup.join(".cloud.json").exists());
        assert_eq!(fs::read_to_string(legacy).unwrap(), "legacy");
        assert!(backup.starts_with(dir.path()));
        for id in ["a", "b"] {
            assert!(load_voyage_in(&backup, id).is_some(), "{id}");
            assert!(load_colony_in(&backup, id).is_some(), "{id}");
        }
    }

    #[test]
    fn test_parse_release_date() {
        assert_eq!(parse_release_date("2026-02-02T18:30:13Z"), "2026-02-02");
        assert_eq!(parse_release_date("2025-12-31T00:00:00Z"), "2025-12-31");
    }

    /// An installed program and a downloaded one, in folders of their own.
    #[cfg(unix)]
    fn install_for_test() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        let download = dir.path().join("quest-update");
        fs::create_dir(&bin).unwrap();
        fs::create_dir(&download).unwrap();
        let (current, new) = (bin.join("quest"), download.join("quest"));
        fs::write(&current, "old program").unwrap();
        fs::write(&new, "new program").unwrap();
        (dir, current, new)
    }

    #[cfg(unix)]
    #[test]
    fn an_update_replaces_the_program_and_removes_the_old_one() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, current, new) = install_for_test();
        replace_program(&current, &new).unwrap();
        assert!(fs::read(&current).unwrap().starts_with(b"new program"));
        let mode = fs::metadata(&current).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        assert!(!current.with_extension("old").exists());
    }

    #[cfg(unix)]
    #[test]
    fn the_old_program_comes_back_when_the_new_one_cannot_be_copied() {
        let (_dir, current, new) = install_for_test();
        fs::remove_file(&new).unwrap();
        let error = replace_program(&current, &new).unwrap_err().to_string();
        assert!(error.contains("still installed"), "{error}");
        assert_eq!(fs::read_to_string(&current).unwrap(), "old program");
        assert!(!current.with_extension("old").exists());
    }

    /// Then the new program is written over the old one.
    #[cfg(unix)]
    #[test]
    fn the_old_program_comes_back_in_a_folder_that_is_read_only() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, current, new) = install_for_test();
        let folder = current.parent().unwrap();
        let set_mode = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode));

        // A folder can be opened but not read, so the copy fails after the
        // program has been emptied.
        let unreadable = new.with_file_name("unreadable");
        fs::create_dir(&unreadable).unwrap();
        set_mode(0o555).unwrap();
        let failed = replace_program(&current, &unreadable);
        let after_failure = fs::read_to_string(&current).unwrap();
        let updated = replace_program(&current, &new);
        set_mode(0o755).unwrap();

        let error = failed.unwrap_err().to_string();
        assert!(error.contains("still installed"), "{error}");
        assert_eq!(after_failure, "old program");
        updated.unwrap();
        assert_eq!(fs::read_to_string(&current).unwrap(), "new program");
    }

    #[test]
    fn a_failed_restore_says_where_the_old_program_is() {
        let error = keep_or_restore(
            Err(io::ErrorKind::StorageFull.into()),
            Path::new("/bin/quest"),
            Path::new("/bin/quest.old"),
            || Err(io::ErrorKind::PermissionDenied.into()),
        )
        .unwrap_err()
        .to_string();
        for part in [
            io::ErrorKind::StorageFull.to_string(),
            io::ErrorKind::PermissionDenied.to_string(),
            "It is now at /bin/quest.old. Move it to /bin/quest".to_string(),
        ] {
            assert!(error.contains(&part), "{part} is not in: {error}");
        }
    }

    #[test]
    fn test_get_platform_asset_name() {
        let name = get_platform_asset_name();
        assert!(name.starts_with("quest-"));
        assert!(name.ends_with(".tar.gz") || name.ends_with(".zip"));
    }
}
