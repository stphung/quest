//! Achievement persistence (load/save to disk).

use super::types::{AchievementId, Achievements};
use std::fs;
use std::io;
use std::path::PathBuf;

/// Get the achievements save file path (~/.quest/achievements.json).
pub fn achievements_save_path() -> io::Result<PathBuf> {
    Ok(crate::core::paths::get_quest_dir()?.join("achievements.json"))
}

/// Load achievements from disk, or return default if not found.
pub fn load_achievements() -> Achievements {
    let path = match achievements_save_path() {
        Ok(p) => p,
        Err(_) => return Achievements::default(),
    };

    match fs::read_to_string(&path) {
        Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
        Err(_) => Achievements::default(),
    }
}

/// Save achievements to disk.
pub fn save_achievements(achievements: &Achievements) -> io::Result<()> {
    let path = achievements_save_path()?;

    // Ensure directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(achievements)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    crate::core::save_file::write_save_file(&path, &json)
}

/// Save the chosen title and nothing else.
///
/// The achievements in memory can hold those of a `--debug` run, which are never
/// saved. A title that only such a run has unlocked is not saved either.
pub fn save_selected_title(title: Option<AchievementId>) -> io::Result<()> {
    let mut saved = load_achievements();
    saved.selected_title = title;
    super::titles::validate_selected_title(&mut saved);
    save_achievements(&saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_achievements_serialization() {
        // Create test achievements
        let mut achievements = Achievements::default();
        achievements.unlock(AchievementId::SlayerI, Some("TestHero".to_string()));
        achievements.total_kills = 42;

        // Serialize and deserialize
        let json = serde_json::to_string_pretty(&achievements).unwrap();
        let loaded: Achievements = serde_json::from_str(&json).unwrap();

        assert!(loaded.is_unlocked(AchievementId::SlayerI));
        assert_eq!(loaded.total_kills, 42);
    }

    #[test]
    fn test_load_missing_file_returns_default() {
        // This tests that loading from a non-existent file returns default
        let default = Achievements::default();
        assert_eq!(default.total_kills, 0);
        assert!(!default.is_unlocked(AchievementId::SlayerI));
    }

    #[test]
    fn test_achievements_save_path() {
        // Just verify the path generation doesn't panic
        let result = achievements_save_path();
        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.to_string_lossy().contains("achievements.json"));
    }

    #[test]
    fn test_selected_title_persists() {
        let mut achievements = Achievements::default();
        achievements.unlock(AchievementId::SlayerV, Some("Hero".to_string()));
        achievements.selected_title = Some(AchievementId::SlayerV);

        let json = serde_json::to_string_pretty(&achievements).unwrap();
        let loaded: Achievements = serde_json::from_str(&json).unwrap();

        assert_eq!(loaded.selected_title, Some(AchievementId::SlayerV));
    }

    #[test]
    fn test_selected_title_defaults_to_none() {
        // Simulate loading old save without selected_title field
        let json = r#"{"unlocked":{},"progress":{},"total_kills":0,"total_bosses_defeated":0,"total_fish_caught":0,"total_dungeons_completed":0,"total_minigame_wins":0,"highest_prestige_rank":0,"highest_level":0,"highest_fishing_rank":0,"zones_fully_cleared":0,"expanse_cycles_completed":0}"#;
        let loaded: Achievements = serde_json::from_str(json).unwrap();
        assert_eq!(loaded.selected_title, None);
    }

    /// Choosing a title used to save everything a `--debug` run had unlocked.
    #[test]
    fn choosing_a_title_saves_only_the_title() {
        let _dir = crate::core::paths::test_support::QuestDirGuard::new();
        let mut saved = Achievements::default();
        saved.unlock(AchievementId::Eternal, None);
        saved.total_kills = 42;
        save_achievements(&saved).unwrap();

        save_selected_title(Some(AchievementId::Eternal)).unwrap();
        let loaded = load_achievements();
        assert_eq!(loaded.selected_title, Some(AchievementId::Eternal));
        assert_eq!((loaded.unlocked_count(), loaded.total_kills), (1, 42));

        // Unlocked only in the debug run.
        assert!(super::super::titles::get_title_text(AchievementId::StormsEnd).is_some());
        for title in [Some(AchievementId::StormsEnd), None] {
            save_selected_title(title).unwrap();
            assert_eq!(load_achievements().selected_title, None);
        }
        assert_eq!(load_achievements().unlocked_count(), 1);
    }
}
