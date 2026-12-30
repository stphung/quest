//! A regular save spans the current hero and up to five account files.
//! Publish the undo record before the first write. Removing it commits the set.
//! Until then, even an interrupted rollback can be replayed from the beginning.

use super::{folder_of, follow_links, ignore_unsupported, replace_file, write_save_file};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

// Unlike scratch files the recovery journal must never age out.
pub(super) const JOURNAL: &str = ".quest-save-rollback";

#[derive(Serialize, Deserialize)]
enum Previous {
    Unchanged,
    Missing,
    Saved(String),
    // An old damaged account file may not even be UTF-8. Keep its exact bytes.
    Damaged(Vec<u8>),
}

#[derive(Serialize, Deserialize)]
struct Rollback {
    hero: String,
    files: [Previous; 6],
}

impl Rollback {
    // Never interpret arbitrary paths from a recovery file.
    fn paths(&self, dir: &Path) -> io::Result<[PathBuf; 6]> {
        use crate::character::name_validation::{sanitize_name, RESERVED_NAMES};
        if self.hero.is_empty()
            || self.hero != sanitize_name(&self.hero)
            || RESERVED_NAMES.contains(&self.hero.as_str())
        {
            return Err(io::Error::other("invalid hero in recovery file"));
        }
        Ok([
            dir.join(format!("{}.json", self.hero)),
            dir.join("achievements.json"),
            dir.join("haven.json"),
            dir.join("enhancement.json"),
            dir.join("deep.json"),
            dir.join("loom.json"),
        ])
    }

    fn publish(&self, path: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec(self)?;
        replace_file(path, |file| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o600))?;
            }
            writeln!(file, "{}", checksum(&bytes))?;
            file.write_all(&bytes)
        })
    }

    fn read(path: &Path) -> io::Result<Self> {
        let data = fs::read_to_string(path)?;
        let Some((expected, body)) = data.split_once('\n') else {
            return Err(io::Error::other("incomplete recovery file"));
        };
        if checksum(body.as_bytes()) != expected {
            return Err(io::Error::other("damaged recovery file"));
        }
        Ok(serde_json::from_str(body)?)
    }

    fn finish(&self, dir: &Path, folder: &File) -> io::Result<()> {
        // A save may have replaced a file through a link into another directory.
        for (path, previous) in self.paths(dir)?.iter().zip(&self.files) {
            if !matches!(previous, Previous::Unchanged) {
                let target = follow_links(path)?;
                if folder_of(&target) != dir {
                    File::open(folder_of(&target))?
                        .sync_all()
                        .or_else(ignore_unsupported)?;
                }
            }
        }
        folder.sync_all().or_else(ignore_unsupported)?;
        fs::remove_file(dir.join(JOURNAL))?;
        folder.sync_all().or_else(ignore_unsupported)
    }
}

// Keep the blob checksum used by older builds so interrupted saves can
// still be recovered. This detects accidental damage, not tampering.
fn checksum(bytes: &[u8]) -> String {
    use sha1::{Digest, Sha1};
    use std::fmt::Write;

    let mut hash = Sha1::new();
    hash.update(format!("blob {}\0", bytes.len()));
    hash.update(bytes);
    let mut hex = String::with_capacity(40);
    for byte in hash.finalize() {
        write!(&mut hex, "{byte:02x}").unwrap();
    }
    hex
}

// A second game must not mistake a running autosave for a crashed one.
// The OS releases the directory lock on exit, even after a crash.
fn lock(dir: &Path) -> io::Result<File> {
    let folder = File::open(dir)?;
    folder.lock()?;
    Ok(folder)
}

fn pending(dir: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(dir.join(JOURNAL)) {
        Ok(meta) if meta.is_file() => Ok(true),
        Ok(_) => Err(io::Error::other("invalid recovery file")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Hold the directory lock while reading a complete save or making a backup.
pub fn complete_save(dir: &Path) -> io::Result<File> {
    let folder = lock(dir)?;
    if pending(dir)? {
        return Err(io::Error::other(
            "unfinished save, retry saving or restart Quest",
        ));
    }
    Ok(folder)
}

/// Restore the last complete set before any hero or shared progress is read.
pub fn recover(dir: &Path) -> io::Result<()> {
    lock(dir)
        .and_then(|folder| rollback(dir, &folder))
        .map_err(|e| {
            io::Error::other(format!(
                "Could not recover the last complete save in {}. \
             Check disk space and permissions, then restart Quest. {e}",
                dir.display()
            ))
        })
}

fn rollback(dir: &Path, folder: &File) -> io::Result<()> {
    if !pending(dir)? {
        return Ok(());
    }
    let old = Rollback::read(&dir.join(JOURNAL))?;
    for (path, previous) in old.paths(dir)?.iter().zip(&old.files) {
        match previous {
            Previous::Unchanged => (),
            Previous::Saved(text) => write_save_file(path, text)?,
            Previous::Damaged(bytes) => replace_file(path, |file| file.write_all(bytes))?,
            Previous::Missing => match fs::remove_file(follow_links(path)?) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
                _ => (),
            },
        }
    }
    old.finish(dir, folder)
}

/// Cover the hero, achievements and each discovered system in write order.
pub fn save_group(
    dir: &Path,
    hero: String,
    discovered: [bool; 4],
    write: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let folder = lock(dir)?;
    rollback(dir, &folder)?;
    let mut old = Rollback {
        hero,
        files: std::array::from_fn(|_| Previous::Unchanged),
    };
    for (i, path) in old.paths(dir)?.iter().enumerate() {
        if i >= 2 && !discovered[i - 2] {
            continue;
        }
        old.files[i] = match fs::read(path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => Previous::Saved(text),
                Err(e) => Previous::Damaged(e.into_bytes()),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => Previous::Missing,
            Err(e) => return Err(e),
        };
    }
    old.publish(&dir.join(JOURNAL))?;
    folder.sync_all().or_else(ignore_unsupported)?;
    write()?;
    old.finish(dir, &folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_save_from_a_previous_build_recovers() {
        let dir = tempfile::tempdir().unwrap();
        let hero = dir.path().join("hero.json");
        fs::write(&hero, "partial").unwrap();
        // The first line is the old writer's Git blob ID for the JSON below.
        let journal = concat!(
            "13f7c4b117667e176e1e65262e4f4d58a6fc667f\n",
            r#"{"hero":"hero","files":["Missing","Unchanged","Unchanged","Unchanged","Unchanged","Unchanged"]}"#
        );
        fs::write(dir.path().join(JOURNAL), journal).unwrap();
        recover(dir.path()).unwrap();
        assert!(!hero.exists());
        assert!(!dir.path().join(JOURNAL).exists());
    }

    #[test]
    fn failure_to_publish_the_journal_leaves_every_destination_untouched() {
        let dir = crate::core::paths::test_support::QuestDirGuard::new();
        let hero = dir.path().join("hero.json");
        fs::write(&hero, "old").unwrap();
        *super::super::FAIL_RENAME.lock().unwrap() = Some(dir.path().join(JOURNAL));
        assert!(save_group(dir.path(), "hero".into(), [false; 4], || {
            write_save_file(&hero, "new")
        })
        .is_err());
        assert_eq!(fs::read_to_string(hero).unwrap(), "old");
        assert!(!pending(dir.path()).unwrap());
    }

    #[test]
    fn damaged_journal_stops_recovery_before_changing_any_file() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let hero = dir.join("hero.json");
        let journal = dir.join(JOURNAL);
        fs::write(&hero, "before").unwrap();
        save_group(dir, "hero".into(), [false; 4], || {
            write_save_file(&hero, "after")?;
            Err(io::Error::other("interrupted"))
        })
        .unwrap_err();
        let good = fs::read_to_string(&journal).unwrap();
        for bad in ["truncated".to_string(), good.replace("before", "broken")] {
            fs::write(&journal, &bad).unwrap();
            assert!(recover(dir).is_err());
            assert!(save_group(dir, "hero".into(), [false; 4], || panic!()).is_err());
            assert_eq!(fs::read_to_string(&hero).unwrap(), "after");
            assert_eq!(fs::read_to_string(&journal).unwrap(), bad);
        }
        fs::write(&journal, good).unwrap();
        recover(dir).unwrap();
        assert_eq!(fs::read_to_string(hero).unwrap(), "before");
        assert!(!journal.exists());
    }

    #[test]
    fn recovery_keeps_legacy_bytes_and_undiscovered_systems() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        fs::write(dir.join("achievements.json"), [0xff]).unwrap();
        save_group(dir, "hero".into(), [false; 4], || {
            write_save_file(&dir.join("achievements.json"), "{}")?;
            Err(io::Error::other("interrupted"))
        })
        .unwrap_err();
        fs::write(dir.join("loom.json"), "untouched").unwrap();
        recover(dir).unwrap();
        assert_eq!(fs::read(dir.join("achievements.json")).unwrap(), [0xff]);
        assert_eq!(
            fs::read_to_string(dir.join("loom.json")).unwrap(),
            "untouched"
        );
    }
}
