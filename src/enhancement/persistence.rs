use super::types::EnhancementProgress;
use std::fs;
use std::io;
use std::path::PathBuf;

pub fn enhancement_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("enhancement.json"))
}

pub fn load_enhancement() -> EnhancementProgress {
    crate::core::save_file::load_json_or_default(enhancement_save_path())
}

pub fn save_enhancement(enhancement: &EnhancementProgress) -> io::Result<()> {
    let path = enhancement_save_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    crate::core::save_file::save_json(&path, enhancement)
}
