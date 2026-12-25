use super::types::LoomState;
use crate::character::manager::CharacterManager;
use crate::core::clock::UtcTime;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn loom_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("loom.json"))
}

pub fn load_loom() -> LoomState {
    let path = match loom_save_path() {
        Ok(p) => p,
        Err(_) => return LoomState::new(),
    };
    load_loom_from_path(&path)
}

pub fn load_loom_from_path(path: &Path) -> LoomState {
    match fs::read_to_string(path) {
        Ok(json) => {
            let mut state: LoomState = serde_json::from_str(&json).unwrap_or_default();
            // Reset outdated saves — pattern definitions and features have changed.
            if state.persistent.version < super::types::LOOM_SAVE_VERSION {
                return LoomState::new();
            }
            repair_numbers(&mut state);
            repair_links(&mut state);
            if state.persistent.discovered && state.persistent.advanced_to_ms == 0 {
                state.persistent.advanced_to_ms = last_saved_ms(path);
            }
            state
        }
        Err(_) => LoomState::new(),
    }
}

/// When an older version saved this Loom, in milliseconds. Zero if nothing tells.
///
/// Those versions did not write down how far the Loom had been simulated, but
/// they saved it together with the hero in play, so the latest save of any hero
/// is that moment. Heroes that were created but never played don't count: the
/// Loom was not saved with them. Renaming a hero also counted as saving it then,
/// but left the Loom alone, so the file's own time is the limit.
fn last_saved_ms(path: &Path) -> i64 {
    let last_played = path
        .parent()
        .map(|quest_dir| CharacterManager::with_dir(quest_dir.to_path_buf()))
        .and_then(|manager| manager.ok()?.list_characters().ok())
        .unwrap_or_default()
        .iter()
        .filter(|hero| hero.play_time_seconds > 0)
        .map(|hero| hero.last_save_time * 1000)
        .max()
        .unwrap_or(0);
    let written = fs::metadata(path).and_then(|file| file.modified()).ok();
    let written = written.and_then(UtcTime::from_system);
    written.map_or(last_played, |time| last_played.min(time.as_millis()))
}

/// Give every saved number that is not finite a safe default. JSON cannot hold
/// such a number, so this runs before a save as well as after a load.
fn repair_numbers(state: &mut LoomState) {
    for node in &mut state.persistent.nodes {
        if !node.buffer.is_finite() {
            node.buffer = 0.0;
        }
        if !node.base_rate.is_finite() {
            node.base_rate = 25.0;
        }
        if !node.buffer_capacity.is_finite() {
            node.buffer_capacity = node.base_rate * 10.0;
        }
        if !node.unlock_progress.is_finite() {
            node.unlock_progress = 0.0;
        }
        if !node.upgrade_remaining_secs.is_finite() {
            node.upgrade_remaining_secs = 0.0;
        }
    }
    for shuttle in &mut state.persistent.shuttles {
        if !shuttle.buffer.is_finite() {
            shuttle.buffer = 0.0;
        }
        if !shuttle.buffer_capacity.is_finite() {
            shuttle.buffer_capacity = 100.0;
        }
        if !shuttle.amount.is_finite() {
            shuttle.amount = 1.0;
        }
        if !shuttle.construction_secs_remaining.is_finite() {
            shuttle.construction_secs_remaining = 0.0;
        }
    }
    for pattern in &mut state.persistent.patterns {
        for req in &mut pattern.requirements {
            if !req.sustained_secs.is_finite() {
                req.sustained_secs = 0.0;
            }
            if !req.required_rate.is_finite() {
                req.required_rate = 0.0;
            }
            if !req.sustain_duration_secs.is_finite() {
                req.sustain_duration_secs = 0.0;
            }
            if !req.amount.is_finite() {
                req.amount = 0.0;
            }
            if !req.accumulated.is_finite() {
                req.accumulated = 0.0;
            }
        }
    }
    for entry in &mut state.persistent.codex {
        if !entry.output_amount.is_finite() {
            entry.output_amount = 1.0;
        }
    }
    let elapsed = &mut state.persistent.second_node_unlock_elapsed;
    *elapsed = elapsed.filter(|secs| secs.is_finite());
}

/// Repair references to a pattern or a Shuttle that does not exist.
fn repair_links(state: &mut LoomState) {
    // Clamp active_pattern to valid range.
    if !state.persistent.patterns.is_empty()
        && state.persistent.active_pattern >= state.persistent.patterns.len()
    {
        state.persistent.active_pattern = 0;
    }

    // Remove stale shuttle source references (idx >= shuttles.len()).
    let num_shuttles = state.persistent.shuttles.len();
    for shuttle in &mut state.persistent.shuttles {
        shuttle.sources_a.retain(
            |src| !matches!(src, super::types::LoomNodeRef::Shuttle(idx) if *idx >= num_shuttles),
        );
        shuttle.sources_b.retain(
            |src| !matches!(src, super::types::LoomNodeRef::Shuttle(idx) if *idx >= num_shuttles),
        );
    }
}

pub fn save_loom(loom: &LoomState) -> io::Result<()> {
    let path = loom_save_path()?;
    save_loom_to_path(loom, &path)
}

pub fn save_loom_to_path(loom: &LoomState, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut loom = loom.clone();
    repair_numbers(&mut loom);
    let json = serde_json::to_string_pretty(&loom)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    crate::core::save_file::write_save_file(path, &json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loom::types::LoomArchetype;

    #[test]
    fn test_loom_save_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");

        let mut state = LoomState::new();
        state.persistent.discovered = true;
        state.persistent.archetype = Some(LoomArchetype::BurnBright);

        save_loom_to_path(&state, &path).unwrap();
        let loaded = load_loom_from_path(&path);

        assert!(loaded.persistent.discovered);
        assert_eq!(loaded.persistent.archetype, Some(LoomArchetype::BurnBright));
        assert_eq!(loaded.persistent.nodes.len(), 6);
    }

    /// A Loom with something in every part that is saved.
    fn full_loom() -> LoomState {
        use crate::loom::types::{CodexEntry, NodeNature, Resource};
        let mut state = crate::fixtures::loom_state_with_shuttle();
        state.persistent.discovered = false; // or the patterns stay empty
        crate::loom::discovery::complete_discovery(&mut state);
        state.persistent.second_node_unlock_elapsed = Some(12.5);
        state.persistent.codex.push(CodexEntry {
            inputs: vec![Resource::Ember],
            node_nature: NodeNature::Heat,
            output: Resource::ForgedLight,
            output_amount: 2.0,
            discovered: true,
        });
        state
    }

    /// The path of every decimal number in `json`.
    fn decimals(json: &serde_json::Value, path: String, found: &mut Vec<String>) {
        use serde_json::Value;
        match json {
            Value::Number(n) if n.is_f64() => found.push(path),
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    decimals(item, format!("{path}/{i}"), found);
                }
            }
            Value::Object(fields) => {
                for (name, value) in fields {
                    decimals(value, format!("{path}/{name}"), found);
                }
            }
            _ => {}
        }
    }

    /// Older versions of the game wrote a number that is not finite as `null`.
    #[test]
    fn a_null_in_place_of_a_number_costs_only_that_number() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        let saved = serde_json::to_value(full_loom()).unwrap();
        let mut numbers = Vec::new();
        decimals(&saved, String::new(), &mut numbers);
        for part in ["nodes", "shuttles", "patterns", "codex", "second_node"] {
            assert!(numbers.iter().any(|n| n.contains(part)), "no {part}");
        }

        for number in numbers {
            let mut broken = saved.clone();
            *broken.pointer_mut(&number).unwrap() = serde_json::Value::Null;
            fs::write(&path, broken.to_string()).unwrap();

            let mut loaded = serde_json::to_value(load_loom_from_path(&path)).unwrap();
            let repaired = loaded.pointer_mut(&number).unwrap().take();
            let optional = number.ends_with("second_node_unlock_elapsed");
            assert_eq!(repaired.is_f64(), !optional, "{number}: {repaired}");
            assert_eq!(loaded, broken, "{number}: more than the number changed");
        }
    }

    #[test]
    fn a_number_that_is_not_finite_is_repaired_before_it_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let mut state = full_loom();
            state.persistent.nodes[1].buffer = bad;
            state.persistent.nodes[1].base_rate = bad;
            state.persistent.nodes[1].buffer_capacity = bad;
            state.persistent.shuttles[0].amount = bad;
            state.persistent.codex[0].output_amount = bad;
            let requirement = &mut state.persistent.patterns[0].requirements[0];
            requirement.sustained_secs = bad;
            requirement.amount = bad;
            requirement.accumulated = bad;
            save_loom_to_path(&state, &path).unwrap();

            let json: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let count = |json: &serde_json::Value| {
                let mut found = Vec::new();
                decimals(json, String::new(), &mut found);
                found.len()
            };
            let healthy = serde_json::to_value(full_loom()).unwrap();
            assert_eq!(count(&json), count(&healthy), "a number is missing");
            assert_eq!(json["persistent"]["nodes"][1]["buffer_capacity"], 250.0);
        }
    }

    #[test]
    fn test_loom_load_missing_file_returns_default() {
        let loaded = load_loom_from_path(Path::new("/nonexistent/loom.json"));
        assert!(!loaded.persistent.discovered);
    }

    #[test]
    fn test_loom_load_corrupt_json_returns_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        fs::write(&path, "{{not valid json").unwrap();

        let loaded = load_loom_from_path(&path);
        assert!(!loaded.persistent.discovered);
        assert_eq!(loaded.persistent.nodes.len(), 6);
    }

    #[test]
    fn test_sanitize_clamps_nan_node_fields() {
        let mut state = LoomState::new();
        state.persistent.nodes[0].buffer = f64::NAN;
        state.persistent.nodes[1].buffer = f64::INFINITY;
        state.persistent.nodes[2].buffer_capacity = f64::NAN;
        state.persistent.nodes[3].unlock_progress = f64::NAN;
        state.persistent.nodes[4].upgrade_remaining_secs = f64::INFINITY;
        state.persistent.nodes[5].base_rate = f64::NAN;

        repair_numbers(&mut state);

        assert_eq!(state.persistent.nodes[0].buffer, 0.0);
        assert_eq!(state.persistent.nodes[1].buffer, 0.0);
        assert!(state.persistent.nodes[2].buffer_capacity.is_finite());
        assert_eq!(state.persistent.nodes[3].unlock_progress, 0.0);
        assert_eq!(state.persistent.nodes[4].upgrade_remaining_secs, 0.0);
        assert_eq!(state.persistent.nodes[5].base_rate, 25.0);
    }

    #[test]
    fn test_sanitize_clamps_nan_shuttle_fields() {
        let mut state = LoomState::new();
        use crate::loom::types::*;
        let mut shuttle = Shuttle::new(
            Resource::Ember,
            Resource::VoidEssence,
            NodeNature::Heat,
            Resource::ForgedLight,
            1.0,
            1,
            vec![],
            vec![],
        );
        shuttle.amount = f64::NAN;
        shuttle.construction_secs_remaining = f64::INFINITY;
        shuttle.buffer = f64::NAN;
        shuttle.buffer_capacity = f64::NAN;
        state.persistent.shuttles.push(shuttle);

        repair_numbers(&mut state);

        assert_eq!(state.persistent.shuttles[0].amount, 1.0);
        assert_eq!(
            state.persistent.shuttles[0].construction_secs_remaining,
            0.0
        );
        assert_eq!(state.persistent.shuttles[0].buffer, 0.0);
        assert_eq!(state.persistent.shuttles[0].buffer_capacity, 100.0);
    }

    #[test]
    fn test_sanitize_clamps_nan_pattern_requirements() {
        let mut state = LoomState::new();
        crate::loom::discovery::complete_discovery(&mut state);

        state.persistent.patterns[0].requirements[0].sustained_secs = f64::NAN;
        state.persistent.patterns[0].requirements[0].required_rate = f64::INFINITY;
        state.persistent.patterns[0].requirements[0].sustain_duration_secs = f64::NAN;

        repair_numbers(&mut state);

        let req = &state.persistent.patterns[0].requirements[0];
        assert_eq!(req.sustained_secs, 0.0);
        assert_eq!(req.required_rate, 0.0);
        assert_eq!(req.sustain_duration_secs, 0.0);
    }

    #[test]
    fn test_sanitize_clamps_active_pattern_out_of_bounds() {
        let mut state = LoomState::new();
        crate::loom::discovery::complete_discovery(&mut state);
        state.persistent.active_pattern = 999;

        repair_links(&mut state);

        assert_eq!(state.persistent.active_pattern, 0);
    }

    #[test]
    fn test_sanitize_removes_stale_shuttle_source_refs() {
        let mut state = LoomState::new();
        use crate::loom::types::*;
        // One shuttle referencing Shuttle(5) which doesn't exist
        let mut shuttle = Shuttle::new(
            Resource::Ember,
            Resource::VoidEssence,
            NodeNature::Heat,
            Resource::ForgedLight,
            1.0,
            1,
            vec![
                LoomNodeRef::Extractor(NodeId::EmberSpindle),
                LoomNodeRef::Shuttle(5),
            ],
            vec![LoomNodeRef::Shuttle(99)],
        );
        shuttle.under_construction = false;
        state.persistent.shuttles.push(shuttle);

        repair_links(&mut state);

        // Stale Shuttle refs should be removed, Extractor refs kept
        assert_eq!(
            state.persistent.shuttles[0].sources_a,
            vec![LoomNodeRef::Extractor(NodeId::EmberSpindle)]
        );
        assert!(state.persistent.shuttles[0].sources_b.is_empty());
    }

    #[test]
    fn test_old_save_without_version_resets_to_fresh() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");

        // Simulate an old save: discovered, has patterns, no version field.
        // JSON without "version" → deserializes as version 0.
        fs::write(
            &path,
            r#"{"persistent":{"discovered":true,"patterns":[{"index":0,"name":"Old","requirements":[],"completed":true}]}}"#,
        )
        .unwrap();

        let loaded = load_loom_from_path(&path);

        // Old save should be reset — discovered is false, no patterns.
        assert!(!loaded.persistent.discovered, "Old save should reset");
        assert!(
            loaded.persistent.patterns.is_empty(),
            "Patterns should be empty after reset"
        );
        assert_eq!(
            loaded.persistent.version,
            crate::loom::types::LOOM_SAVE_VERSION
        );
    }

    #[test]
    fn test_current_version_save_loads_normally() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");

        let mut state = LoomState::new();
        state.persistent.discovered = true;

        save_loom_to_path(&state, &path).unwrap();
        let loaded = load_loom_from_path(&path);

        assert!(
            loaded.persistent.discovered,
            "Current version save should load normally"
        );
        assert_eq!(
            loaded.persistent.version,
            crate::loom::types::LOOM_SAVE_VERSION
        );
    }

    #[test]
    fn test_loom_save_path_ends_with_loom_json() {
        // Doesn't touch QUEST_DIR itself (no env var mutation), so it's safe to
        // run alongside other tests that do. Whatever directory get_quest_dir()
        // resolves to, the joined path must end with "loom.json".
        let path = loom_save_path().unwrap();
        assert_eq!(path.file_name().and_then(|f| f.to_str()), Some("loom.json"));
    }

    // ── The clock of a file from before it was saved ─────────────────────────

    fn write_hero(dir: &Path, name: &str, last_save_time: i64, play_time_seconds: u64) {
        let manager = CharacterManager::with_dir(dir.to_path_buf()).unwrap();
        let mut hero = crate::fixtures::fresh(name, 0);
        hero.play_time_seconds = play_time_seconds;
        manager.save_character(&hero).unwrap();
        let path = dir.join(format!("{name}.json"));
        let mut json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        json["last_save_time"] = last_save_time.into();
        fs::write(&path, json.to_string()).unwrap();
    }

    /// Write a finished Loom the way the last version without a clock did.
    fn write_old_loom(path: &Path) {
        let mut json = serde_json::to_value(crate::fixtures::loom_finished(7)).unwrap();
        let fields = json["persistent"].as_object_mut().unwrap();
        fields.remove("advanced_to_ms").expect("the field is saved");
        fs::write(path, json.to_string()).unwrap();
    }

    #[test]
    fn a_file_without_a_clock_takes_the_time_a_hero_was_last_in_play() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        write_old_loom(&path);
        write_hero(dir.path(), "week", 1_000_000, 500);
        write_hero(dir.path(), "yesterday", 1_600_000, 500);
        write_hero(dir.path(), "never_played", 1_700_000, 0);
        let loaded = load_loom_from_path(&path);
        assert_eq!(loaded.persistent.advanced_to_ms, 1_600_000_000);

        // Once it has a clock, the heroes no longer matter.
        save_loom_to_path(&loaded, &path).unwrap();
        write_hero(dir.path(), "week", 1_900_000, 500);
        let again = load_loom_from_path(&path);
        assert_eq!(again.persistent.advanced_to_ms, 1_600_000_000);
    }

    /// Renaming a hero counted as saving it, but the Loom stayed behind.
    #[test]
    fn a_file_without_a_clock_is_not_newer_than_the_file_itself() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        write_old_loom(&path);
        let written = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(written).unwrap();
        write_hero(dir.path(), "renamed", 1_600_000, 500);
        let loaded = load_loom_from_path(&path);
        assert_eq!(loaded.persistent.advanced_to_ms, 1_500_000_000);
    }

    #[test]
    fn a_file_without_a_clock_and_without_heroes_starts_with_the_next_tick() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        write_old_loom(&path);
        assert_eq!(load_loom_from_path(&path).persistent.advanced_to_ms, 0);
    }

    /// The player can go back to an older version, so a field this version does
    /// not know must not cost the Loom. The same held before the clock.
    #[test]
    fn a_field_from_another_version_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loom.json");
        let mut json = serde_json::to_value(full_loom()).unwrap();
        json["persistent"]["from_the_future"] = 1.into();
        fs::write(&path, json.to_string()).unwrap();
        assert!(load_loom_from_path(&path).persistent.discovered);
    }
}
