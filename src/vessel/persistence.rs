//! Save files of the Voyage: one crossing and one colony for each hero.
//!
//! The files are named after the hero's ID, not the name, so a rename doesn't
//! move them and two heroes never share one (#888). Older versions had a single
//! `voyage.json` and `colony.json` for all heroes. The ID stamped in such a file
//! says whose it is. It is read for that hero only, and replaced by the hero's
//! own file at the next save.

use super::colony::ColonyState;
use super::voyage::VoyageState;
use serde::{de::DeserializeOwned, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Something that each hero has at most one of, in a file of its own.
trait HeroFile: Serialize + DeserializeOwned {
    const KIND: &'static str;
    fn character_id(&self) -> &str;
}

impl HeroFile for VoyageState {
    const KIND: &'static str = "voyage";
    fn character_id(&self) -> &str {
        &self.character_id
    }
}

impl HeroFile for ColonyState {
    const KIND: &'static str = "colony";
    fn character_id(&self) -> &str {
        &self.character_id
    }
}

/// The hero's own file, such as `voyage-<id>.json`.
///
/// An ID is a UUID unless somebody edited the save. Anything that isn't safe in
/// a file name everywhere is written as its code, so that two IDs never meet.
fn own_file<T: HeroFile>(quest_dir: &Path, character_id: &str) -> PathBuf {
    let mut name = format!("{}-", T::KIND);
    for byte in character_id.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' => name.push(byte as char),
            _ => name.push_str(&format!("%{byte:02x}")),
        }
    }
    quest_dir.join(name + ".json")
}

/// The one file that all heroes shared in older versions.
fn shared_file<T: HeroFile>(quest_dir: &Path) -> PathBuf {
    quest_dir.join(format!("{}.json", T::KIND))
}

fn load<T: HeroFile>(quest_dir: &Path, character_id: &str) -> Option<T> {
    read(&own_file::<T>(quest_dir, character_id), character_id)
        .or_else(|| read(&shared_file::<T>(quest_dir), character_id))
}

fn save<T: HeroFile>(quest_dir: &Path, state: &T) -> io::Result<()> {
    write(&own_file::<T>(quest_dir, state.character_id()), state)?;
    remove_shared::<T>(quest_dir, state.character_id());
    Ok(())
}

/// Remove the shared file if it is this hero's. One that can't be read stays.
fn remove_shared<T: HeroFile>(quest_dir: &Path, character_id: &str) {
    let shared = shared_file::<T>(quest_dir);
    if read::<T>(&shared, character_id).is_some() {
        let _ = fs::remove_file(shared);
    }
}

fn read<T: HeroFile>(path: &Path, character_id: &str) -> Option<T> {
    let json = fs::read_to_string(path).ok()?;
    let state: T = serde_json::from_str(&json).ok()?;
    (state.character_id() == character_id).then_some(state)
}

fn write<T: HeroFile>(path: &Path, state: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    crate::core::save_file::write_save_file(path, &json)
}

/// Remove the crossing and the colony of a deleted hero.
pub fn delete_hero_files(quest_dir: &Path, character_id: &str) {
    fn delete<T: HeroFile>(quest_dir: &Path, character_id: &str) {
        let _ = fs::remove_file(own_file::<T>(quest_dir, character_id));
        remove_shared::<T>(quest_dir, character_id);
    }
    delete::<VoyageState>(quest_dir, character_id);
    delete::<ColonyState>(quest_dir, character_id);
}

/// Load the voyage for `character_id`, if one is underway. A missing file,
/// unreadable JSON, or another character's voyage all return `None` — the
/// caller treats that as "no crossing started".
pub fn load_voyage(character_id: &str) -> Option<VoyageState> {
    load_voyage_in(&crate::core::paths::get_quest_dir().ok()?, character_id)
}

pub fn load_voyage_in(quest_dir: &Path, character_id: &str) -> Option<VoyageState> {
    load(quest_dir, character_id)
}

#[allow(dead_code)] // Only tests read or write a file by its path.
pub fn load_voyage_from_path(path: &Path, character_id: &str) -> Option<VoyageState> {
    read(path, character_id)
}

pub fn save_voyage(voyage: &VoyageState) -> io::Result<()> {
    save_voyage_in(&crate::core::paths::get_quest_dir()?, voyage)
}

pub fn save_voyage_in(quest_dir: &Path, voyage: &VoyageState) -> io::Result<()> {
    save(quest_dir, voyage)
}

#[allow(dead_code)] // Only tests read or write a file by its path.
pub fn save_voyage_to_path(voyage: &VoyageState, path: &Path) -> io::Result<()> {
    write(path, voyage)
}

/// Load the colony for `character_id`. A missing file, unreadable JSON,
/// or another character's colony all return `None` — the caller founds a
/// fresh one when the first crossing arrives.
pub fn load_colony(character_id: &str) -> Option<ColonyState> {
    load_colony_in(&crate::core::paths::get_quest_dir().ok()?, character_id)
}

pub fn load_colony_in(quest_dir: &Path, character_id: &str) -> Option<ColonyState> {
    load(quest_dir, character_id)
}

#[allow(dead_code)] // Only tests read or write a file by its path.
pub fn load_colony_from_path(path: &Path, character_id: &str) -> Option<ColonyState> {
    read(path, character_id)
}

pub fn save_colony(colony: &ColonyState) -> io::Result<()> {
    save_colony_in(&crate::core::paths::get_quest_dir()?, colony)
}

pub fn save_colony_in(quest_dir: &Path, colony: &ColonyState) -> io::Result<()> {
    save(quest_dir, colony)
}

#[allow(dead_code)] // Only tests read or write a file by its path.
pub fn save_colony_to_path(colony: &ColonyState, path: &Path) -> io::Result<()> {
    write(path, colony)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::{SignedDuration, UtcTime};
    use crate::vessel::route::{self, ROUTE_START};
    use crate::vessel::voyage::{Trim, VoyagePhase};

    fn t0() -> UtcTime {
        "2026-07-03T12:00:00Z".parse().unwrap()
    }

    #[test]
    fn roundtrip_preserves_the_crossing_exactly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("voyage.json");

        let mut v = VoyageState::begin("char-1".to_string(), 42, t0());
        v.play_arrival_scene();
        v.set_trim(Trim::Quiet);
        v.depart(route::roads_from(ROUTE_START).next().unwrap().id)
            .unwrap();
        v.tick(t0() + SignedDuration::from_hours(9));

        save_voyage_to_path(&v, &path).unwrap();
        let loaded = load_voyage_from_path(&path, "char-1").unwrap();

        assert_eq!(loaded.phase, v.phase);
        assert_eq!(loaded.trim, v.trim);
        // Bitwise: offline equivalence depends on exact f64 roundtrips.
        assert_eq!(loaded.provisions.to_bits(), v.provisions.to_bits());
        assert_eq!(loaded.processed_minutes, v.processed_minutes);
        assert_eq!(loaded.voyage_seed, v.voyage_seed);
        assert_eq!(loaded.visited, v.visited);
    }

    fn voyage(id: &str, seed: u64) -> VoyageState {
        VoyageState::begin(id.into(), seed, t0())
    }

    fn colony(id: &str, souls_delivered: u64) -> ColonyState {
        ColonyState {
            souls_delivered,
            ..ColonyState::found(id.into())
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// #888: there used to be one file for all heroes.
    #[test]
    fn two_heroes_keep_their_own_crossings_and_colonies() {
        let _dir = crate::core::paths::test_support::QuestDirGuard::new();
        for (id, n) in [("hero-a", 1), ("hero-b", 2)] {
            save_voyage(&voyage(id, n)).unwrap();
            save_colony(&colony(id, n)).unwrap();
        }
        for (id, n) in [("hero-a", 1), ("hero-b", 2)] {
            assert_eq!(load_voyage(id).expect(id).voyage_seed, n);
            assert_eq!(load_colony(id).expect(id).souls_delivered, n);
        }
    }

    /// The crossing in the shared file can be one hero's, and the colony another's.
    #[test]
    fn a_shared_file_goes_to_the_hero_it_is_stamped_with() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        save_voyage_to_path(&voyage("b", 2), &dir.join("voyage.json")).unwrap();
        save_colony_to_path(&colony("a", 1), &dir.join("colony.json")).unwrap();

        assert!(load_voyage_in(dir, "a").is_none());
        assert!(load_colony_in(dir, "b").is_none());
        assert_eq!(load_voyage_in(dir, "b").unwrap().voyage_seed, 2);
        assert_eq!(load_colony_in(dir, "a").unwrap().souls_delivered, 1);
        assert_eq!(
            names(dir),
            ["colony.json", "voyage.json"],
            "loading changes nothing"
        );

        // The other hero launches, and arrives. The shared files stay.
        save_voyage_in(dir, &voyage("a", 3)).unwrap();
        save_colony_in(dir, &colony("b", 4)).unwrap();
        assert_eq!(load_voyage_in(dir, "b").unwrap().voyage_seed, 2);
        assert_eq!(load_colony_in(dir, "a").unwrap().souls_delivered, 1);

        // The owners save. Their own files take the place of the shared ones.
        save_voyage_in(dir, &voyage("b", 5)).unwrap();
        save_colony_in(dir, &colony("a", 6)).unwrap();
        assert_eq!(
            names(dir),
            [
                "colony-a.json",
                "colony-b.json",
                "voyage-a.json",
                "voyage-b.json"
            ]
        );
        assert_eq!(load_voyage_in(dir, "a").unwrap().voyage_seed, 3);
        assert_eq!(load_voyage_in(dir, "b").unwrap().voyage_seed, 5);
        assert_eq!(load_colony_in(dir, "a").unwrap().souls_delivered, 6);
        assert_eq!(load_colony_in(dir, "b").unwrap().souls_delivered, 4);
    }

    /// A game that was killed between the two steps of a save leaves both.
    #[test]
    fn the_own_file_counts_when_both_are_there() {
        let dir = tempfile::tempdir().unwrap();
        save_voyage_in(dir.path(), &voyage("a", 2)).unwrap();
        save_voyage_to_path(&voyage("a", 1), &dir.path().join("voyage.json")).unwrap();
        assert_eq!(load_voyage_in(dir.path(), "a").unwrap().voyage_seed, 2);
    }

    #[test]
    fn a_shared_file_stays_until_the_own_one_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("voyage.json");
        save_voyage_to_path(&voyage("a", 1), &shared).unwrap();
        // A folder in the way makes the write fail.
        fs::create_dir(dir.path().join("voyage-a.json")).unwrap();
        save_voyage_in(dir.path(), &voyage("a", 2)).unwrap_err();
        assert_eq!(load_voyage_in(dir.path(), "a").unwrap().voyage_seed, 1);

        // Nobody can tell whose a damaged file is, so nobody replaces it.
        fs::write(&shared, "{{not json").unwrap();
        save_voyage_in(dir.path(), &voyage("b", 3)).unwrap();
        delete_hero_files(dir.path(), "b");
        assert_eq!(fs::read_to_string(&shared).unwrap(), "{{not json");
    }

    #[test]
    fn no_two_ids_share_a_file_or_leave_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let ids = ["", "a", "A", "a b", "a_b", "a%20b", "../a", "é"];
        for (n, id) in ids.into_iter().enumerate() {
            save_voyage_in(dir.path(), &voyage(id, n as u64)).unwrap();
        }
        let files = names(dir.path());
        let mut lower: Vec<_> = files.iter().map(|name| name.to_lowercase()).collect();
        lower.dedup();
        assert_eq!(lower.len(), ids.len(), "{files:?}");
        for (n, id) in ids.into_iter().enumerate() {
            let loaded = load_voyage_in(dir.path(), id).expect(id);
            assert_eq!(loaded.voyage_seed, n as u64);
        }
    }

    /// See `a_save_never_writes_over_the_last_good_version` for the other files.
    #[cfg(unix)]
    #[test]
    fn a_save_never_writes_over_the_last_good_version() {
        use std::io::Read;
        let dir = tempfile::tempdir().unwrap();
        for file in ["voyage.json", "colony.json"] {
            let path = dir.path().join(file);
            let save = |id: &str| match file {
                "voyage.json" => {
                    save_voyage_to_path(&VoyageState::begin(id.into(), 42, t0()), &path)
                }
                _ => save_colony_to_path(&ColonyState::found(id.into()), &path),
            };
            save("first").unwrap();
            let before = fs::read_to_string(&path).unwrap();
            let mut old = fs::File::open(&path).unwrap();
            save("second").unwrap();

            let mut still_there = String::new();
            old.read_to_string(&mut still_there).unwrap();
            assert_eq!(still_there, before, "{file} was written in place");
            assert!(fs::read_to_string(&path).unwrap().contains("second"));
        }
    }

    #[test]
    fn another_characters_voyage_does_not_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("voyage.json");
        let v = VoyageState::begin("char-1".to_string(), 42, t0());
        save_voyage_to_path(&v, &path).unwrap();
        assert!(load_voyage_from_path(&path, "char-2").is_none());
    }

    #[test]
    fn missing_or_corrupt_file_means_no_crossing() {
        assert!(load_voyage_from_path(Path::new("/nonexistent/voyage.json"), "c").is_none());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("voyage.json");
        fs::write(&path, "{{not json").unwrap();
        assert!(load_voyage_from_path(&path, "c").is_none());
    }

    #[test]
    fn colony_roundtrip_preserves_the_dock_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("colony.json");

        let mut c = crate::vessel::colony::ColonyState::found("char-1".to_string());
        c.dock(t0());
        save_colony_to_path(&c, &path).unwrap();
        let loaded = load_colony_from_path(&path, "char-1").unwrap();

        assert_eq!(loaded.dock, c.dock);
        assert_eq!(
            loaded.riftglass_charge(t0() + SignedDuration::from_hours(24)),
            1.0,
            "the loaded dock anchor still charges Riftglass correctly"
        );
    }

    #[test]
    fn old_colony_saves_have_no_dock_field() {
        // A pre-Dock/Wormhole colony.json has no `dock` key at all.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("colony.json");
        let c = crate::vessel::colony::ColonyState::found("char-1".to_string());
        let mut json: serde_json::Value = serde_json::to_value(&c).unwrap();
        json.as_object_mut().unwrap().remove("dock");
        fs::write(&path, serde_json::to_string(&json).unwrap()).unwrap();

        let loaded = load_colony_from_path(&path, "char-1").unwrap();
        assert!(loaded.dock.is_none());
    }

    #[test]
    fn loaded_voyage_keeps_ticking_from_where_it_stood() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("voyage.json");

        let mut v = VoyageState::begin("char-1".to_string(), 42, t0());
        v.play_arrival_scene();
        v.depart(route::roads_from(ROUTE_START).next().unwrap().id)
            .unwrap();
        v.tick(t0() + SignedDuration::from_hours(6));
        save_voyage_to_path(&v, &path).unwrap();

        // "Come back the next day": load and lazy-tick across the gap.
        let mut loaded = load_voyage_from_path(&path, "char-1").unwrap();
        loaded.tick(t0() + SignedDuration::from_hours(30));
        assert!(
            matches!(loaded.phase, VoyagePhase::HoldingStation { .. }),
            "the 1-day leg completed offline"
        );
    }
}
