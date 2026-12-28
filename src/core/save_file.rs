//! Writes save files so that a crash or a full disk never damages one.

mod recovery;
pub use recovery::{complete_save, recover, save_group};

use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const TEMP_PREFIX: &str = ".quest-save-";

/// Git ignore rule for the temporary files. The save history must not hold one.
pub const TEMP_IGNORE_RULE: &str = ".quest-save-*";

/// Replace the file at `path` with `content`, all of it or not at all.
///
/// Every save file must be written with this. The content goes to a temporary
/// file in the same folder and is flushed to the disk before it takes the place
/// of the old version. If anything fails, the old version is still there.
///
/// A file that already holds `content` is left alone: the flush takes a few
/// milliseconds, and most saves change only some of the files.
pub fn write_save_file(path: &Path, content: &str) -> io::Result<()> {
    if fs::read(path).is_ok_and(|current| current == content.as_bytes()) {
        return Ok(());
    }
    replace_file(path, |file| file.write_all(content.as_bytes()))
}

/// Write `value` to `path` as JSON, with [`write_save_file`].
pub fn save_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    write_save_file(path, &json)
}

/// Read the JSON file at `path`. Gives the default if there is no path, or if
/// the file is missing or damaged.
pub fn load_json_or_default<T: DeserializeOwned + Default>(path: io::Result<PathBuf>) -> T {
    path.and_then(fs::read_to_string)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

// Inject a failure at the actual replacement, including on an autosave thread.
// Tests use a unique temporary directory, so other saves are unaffected.
#[cfg(test)]
pub(crate) static FAIL_RENAME: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

fn replace_file(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let target = follow_links(path)?;
    let (temp, mut file) = create_temp_file(&target)?;
    let result = (|| {
        // Before the content is written, so that nobody can read a private file.
        // Only on a difference: some shared folders refuse any change.
        if let Ok(old) = fs::metadata(&target) {
            if old.permissions() != file.metadata()?.permissions() {
                fs::set_permissions(&temp, old.permissions())?;
            }
        }
        write(&mut file)?;
        // Without this, a power cut can leave an empty file under the new name.
        file.sync_all().or_else(ignore_unsupported)?;
        drop(file);
        #[cfg(test)]
        if FAIL_RENAME
            .lock()
            .unwrap()
            .take_if(|p| *p == target)
            .is_some()
        {
            return Err(io::Error::other("injected rename failure"));
        }
        fs::rename(&temp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Some network and shared folders cannot flush a file. Saving there without it
/// is better than never saving.
fn ignore_unsupported(error: io::Error) -> io::Result<()> {
    /// Some FUSE file systems on macOS answer with this.
    const ENOTTY: i32 = 25;
    match error.kind() {
        io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput => Ok(()),
        _ if error.raw_os_error() == Some(ENOTTY) => Ok(()),
        _ => Err(error),
    }
}

/// The file that `path` leads to. Renaming over a link would replace the link.
fn follow_links(path: &Path) -> io::Result<PathBuf> {
    let mut target = path.to_path_buf();
    for _ in 0..32 {
        match fs::read_link(&target) {
            // `join` keeps an absolute link as it is.
            Ok(link) => target = folder_of(&target).join(link),
            // Not a link, or nothing there yet.
            Err(_) => return Ok(target),
        }
    }
    Err(io::Error::other("too many links"))
}

/// The name is unique, because an autosave runs next to the game loop, and two
/// games can share a save folder.
fn create_temp_file(target: &Path) -> io::Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("{TEMP_PREFIX}{}-{number}.tmp", std::process::id());
        let temp = folder_of(target).join(name);
        match File::create_new(&temp) {
            Ok(file) => return Ok((temp, file)),
            // Left behind by a game that was killed and had the same process ID.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

fn folder_of(path: &Path) -> &Path {
    path.parent().unwrap_or(Path::new(""))
}

/// Delete the temporary files of games that were killed during a save.
///
/// Files from the last minute stay: another running game may be writing them.
pub fn remove_leftovers(quest_dir: &Path) {
    let Ok(entries) = fs::read_dir(quest_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let is_temp = entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(TEMP_PREFIX) && name != recovery::JOURNAL);
        let age = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.elapsed().ok());
        if is_temp && age.is_some_and(|age| age > Duration::from_secs(60)) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn creates_and_replaces_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hero.json");
        for content in ["first version", "second"] {
            write_save_file(&path, content).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
        }
        assert_eq!(names(dir.path()), ["hero.json"]);
    }

    #[test]
    fn a_write_that_fails_halfway_keeps_the_old_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hero.json");
        write_save_file(&path, "old").unwrap();

        let result = replace_file(&path, |file| {
            file.write_all(b"half of the n")?;
            Err(io::ErrorKind::StorageFull.into())
        });

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(names(dir.path()), ["hero.json"]);
    }

    #[test]
    fn a_folder_that_cannot_flush_can_still_be_saved_to() {
        for kind in [io::ErrorKind::Unsupported, io::ErrorKind::InvalidInput] {
            ignore_unsupported(kind.into()).unwrap();
        }
        ignore_unsupported(io::ErrorKind::StorageFull.into()).unwrap_err();
    }

    #[test]
    fn a_failed_rename_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hero.json");
        fs::create_dir(&path).unwrap();
        write_save_file(&path, "new").unwrap_err();
        assert_eq!(names(dir.path()), ["hero.json"]);
    }

    #[test]
    fn a_file_that_has_not_changed_is_not_written_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("haven.json");
        write_save_file(&path, "same").unwrap();
        let long_ago = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let file = File::options().write(true).open(&path).unwrap();
        file.set_modified(long_ago).unwrap();
        drop(file);

        write_save_file(&path, "same").unwrap();
        let modified = || fs::metadata(&path).unwrap().modified().unwrap();
        assert_eq!(modified(), long_ago);
        write_save_file(&path, "other").unwrap();
        assert_ne!(modified(), long_ago);
    }

    #[cfg(unix)]
    #[test]
    fn keeps_the_permissions_of_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("private.json");
        write_save_file(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();

        write_save_file(&path, "new").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn writes_through_a_link_and_keeps_it() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let synced = dir.path().join("synced");
        fs::create_dir(&synced).unwrap();
        // The file behind the link does not exist before the first save.
        let link = dir.path().join("hero.json");
        symlink("synced/real.json", &link).unwrap();

        for content in ["first", "second"] {
            write_save_file(&link, content).unwrap();
            assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
            let real = fs::read_to_string(synced.join("real.json")).unwrap();
            assert_eq!(real, content);
        }
        assert_eq!(names(&synced), ["real.json"]);
        assert_eq!(names(dir.path()), ["hero.json", "synced"]);

        let circle = dir.path().join("circle.json");
        symlink("circle.json", &circle).unwrap();
        write_save_file(&circle, "never").unwrap_err();
    }

    #[test]
    fn only_old_temporary_files_are_leftovers() {
        let dir = tempfile::tempdir().unwrap();
        let old = SystemTime::now() - Duration::from_secs(3600);
        for (name, is_old) in [
            (".quest-save-1-0.tmp", true),
            (".quest-save-2-0.tmp", false),
            (recovery::JOURNAL, true),
            ("hero.json", true),
        ] {
            let file = File::create(dir.path().join(name)).unwrap();
            if is_old {
                file.set_modified(old).unwrap();
            }
        }
        remove_leftovers(dir.path());
        assert_eq!(
            names(dir.path()),
            [".quest-save-2-0.tmp", recovery::JOURNAL, "hero.json"]
        );
    }
}
