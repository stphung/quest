use super::types::DeepState;
use std::fs;
use std::io;
use std::path::PathBuf;

pub fn deep_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("deep.json"))
}

pub fn load_deep() -> DeepState {
    crate::core::save_file::load_json_or_default(deep_save_path())
}

pub fn save_deep(deep: &DeepState) -> io::Result<()> {
    let path = deep_save_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    crate::core::save_file::save_json(&path, deep)
}
