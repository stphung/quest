//! Voyage persistence — `voyage.json` in the quest dir (Deep/Loom pattern),
//! keyed by character id so a different character never inherits a crossing.

use super::voyage::VoyageState;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn voyage_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("voyage.json"))
}

/// Load the voyage for `character_id`, if one is underway. A missing file,
/// unreadable JSON, or another character's voyage all return `None` — the
/// caller treats that as "no crossing started".
pub fn load_voyage(character_id: &str) -> Option<VoyageState> {
    let path = voyage_save_path().ok()?;
    load_voyage_from_path(&path, character_id)
}

pub fn load_voyage_from_path(path: &Path, character_id: &str) -> Option<VoyageState> {
    let json = fs::read_to_string(path).ok()?;
    let state: VoyageState = serde_json::from_str(&json).ok()?;
    (state.character_id == character_id).then_some(state)
}

pub fn save_voyage(voyage: &VoyageState) -> io::Result<()> {
    let path = voyage_save_path()?;
    save_voyage_to_path(voyage, &path)
}

pub fn save_voyage_to_path(voyage: &VoyageState, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(voyage)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    crate::core::save_file::write_save_file(path, &json)
}

// ── The Colony (spec 9) — persists across crossings, keyed like the voyage.

use super::colony::ColonyState;

pub fn colony_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("colony.json"))
}

/// Load the colony for `character_id`. A missing file, unreadable JSON,
/// or another character's colony all return `None` — the caller founds a
/// fresh one when the first crossing arrives.
pub fn load_colony(character_id: &str) -> Option<ColonyState> {
    let path = colony_save_path().ok()?;
    load_colony_from_path(&path, character_id)
}

pub fn load_colony_from_path(path: &Path, character_id: &str) -> Option<ColonyState> {
    let json = fs::read_to_string(path).ok()?;
    let state: ColonyState = serde_json::from_str(&json).ok()?;
    (state.character_id == character_id).then_some(state)
}

pub fn save_colony(colony: &ColonyState) -> io::Result<()> {
    let path = colony_save_path()?;
    save_colony_to_path(colony, &path)
}

pub fn save_colony_to_path(colony: &ColonyState, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(colony)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    crate::core::save_file::write_save_file(path, &json)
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
