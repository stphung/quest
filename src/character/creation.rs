//! Character creation screen input handling.

use crate::character::manager::CharacterManager;
use crate::core::clock;
use crate::ui::character_creation::CharacterCreationScreen;

/// Input events for character creation screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreationInput {
    /// Character typed
    Char(char),
    /// Backspace pressed
    Backspace,
    /// Enter pressed to create character
    Submit,
    /// Escape pressed to cancel
    Cancel,
    /// Any other key
    Other,
}

/// Result of processing character creation input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreationResult {
    /// Stay on creation screen
    Continue,
    /// Character created successfully, go to select screen
    Created,
    /// Cancelled, go back to select screen
    Cancelled,
    /// Save failed with error message
    SaveFailed(String),
}

/// Process input for the character creation screen.
///
/// Returns the result of the input processing.
pub fn process_creation_input(
    screen: &mut CharacterCreationScreen,
    input: CreationInput,
    manager: &CharacterManager,
) -> CreationResult {
    match input {
        CreationInput::Char(_) | CreationInput::Backspace => {
            if let CreationInput::Char(c) = input {
                screen.handle_char_input(c);
            } else {
                screen.handle_backspace();
            }
            if screen.is_valid() {
                screen.validation_error = manager
                    .check_file_is_free(&screen.get_name())
                    .err()
                    .map(|error| error.to_string());
            }
            CreationResult::Continue
        }
        CreationInput::Submit => {
            if screen.is_valid() {
                let new_name = screen.get_name();
                let new_state =
                    crate::core::game_state::GameState::new(new_name, clock::now_secs());
                match manager.create_character(&new_state) {
                    Ok(()) => CreationResult::Created,
                    Err(e) => {
                        screen.validation_error = Some(format!("Save failed: {}", e));
                        CreationResult::SaveFailed(format!("Save failed: {}", e))
                    }
                }
            } else {
                CreationResult::Continue
            }
        }
        CreationInput::Cancel => CreationResult::Cancelled,
        CreationInput::Other => CreationResult::Continue,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_manager() -> (CharacterManager, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("Failed to create temp dir");
        let manager =
            CharacterManager::with_dir(dir.path().to_path_buf()).expect("Failed to create manager");
        (manager, dir)
    }

    #[test]
    fn test_creation_char_input_adds_character() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        let result = process_creation_input(&mut screen, CreationInput::Char('H'), &manager);

        assert_eq!(result, CreationResult::Continue);
        assert_eq!(screen.name_input, "H");
        assert_eq!(screen.cursor_position, 1);
    }

    #[test]
    fn test_creation_multiple_chars() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        process_creation_input(&mut screen, CreationInput::Char('H'), &manager);
        process_creation_input(&mut screen, CreationInput::Char('e'), &manager);
        process_creation_input(&mut screen, CreationInput::Char('r'), &manager);
        process_creation_input(&mut screen, CreationInput::Char('o'), &manager);

        assert_eq!(screen.name_input, "Hero");
        assert_eq!(screen.cursor_position, 4);
    }

    #[test]
    fn test_creation_backspace_removes_character() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        process_creation_input(&mut screen, CreationInput::Char('A'), &manager);
        process_creation_input(&mut screen, CreationInput::Char('B'), &manager);
        let result = process_creation_input(&mut screen, CreationInput::Backspace, &manager);

        assert_eq!(result, CreationResult::Continue);
        assert_eq!(screen.name_input, "A");
        assert_eq!(screen.cursor_position, 1);
    }

    #[test]
    fn test_creation_backspace_on_empty_does_nothing() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        let result = process_creation_input(&mut screen, CreationInput::Backspace, &manager);

        assert_eq!(result, CreationResult::Continue);
        assert_eq!(screen.name_input, "");
        assert_eq!(screen.cursor_position, 0);
    }

    #[test]
    fn test_creation_cancel_returns_cancelled() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        let result = process_creation_input(&mut screen, CreationInput::Cancel, &manager);

        assert_eq!(result, CreationResult::Cancelled);
    }

    #[test]
    fn test_creation_submit_with_empty_name_continues() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        let result = process_creation_input(&mut screen, CreationInput::Submit, &manager);

        assert_eq!(result, CreationResult::Continue);
    }

    #[test]
    fn test_creation_other_input_continues() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        let result = process_creation_input(&mut screen, CreationInput::Other, &manager);

        assert_eq!(result, CreationResult::Continue);
    }

    #[test]
    fn test_creation_submit_valid_name_creates_character() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        for c in "Hero".chars() {
            process_creation_input(&mut screen, CreationInput::Char(c), &manager);
        }

        let result = process_creation_input(&mut screen, CreationInput::Submit, &manager);

        assert_eq!(result, CreationResult::Created);
        assert!(manager.quest_dir.join("hero.json").exists());
    }

    #[test]
    fn test_creation_submit_save_failure_returns_save_failed() {
        let mut screen = CharacterCreationScreen::new();
        let (manager, _dir) = temp_manager();

        for c in "Hero".chars() {
            process_creation_input(&mut screen, CreationInput::Char(c), &manager);
        }

        // The path can become occupied after the last keystroke.
        assert!(screen.is_valid());
        std::fs::create_dir(manager.quest_dir.join("hero.json")).unwrap();
        let result = process_creation_input(&mut screen, CreationInput::Submit, &manager);

        match result {
            CreationResult::SaveFailed(msg) => assert!(msg.contains("Save failed")),
            other => panic!("expected SaveFailed, got {:?}", other),
        }
        assert!(screen.validation_error.is_some());
    }

    #[test]
    fn test_creation_with_a_taken_name_stays_and_explains() {
        let (manager, _dir) = temp_manager();
        for (name, created) in [("My Hero", true), ("my_hero", false)] {
            let mut screen = CharacterCreationScreen::new();
            for c in name.chars() {
                process_creation_input(&mut screen, CreationInput::Char(c), &manager);
            }
            assert_eq!(
                screen.validation_error.is_none(),
                created,
                "{name} before Enter"
            );
            let result = process_creation_input(&mut screen, CreationInput::Submit, &manager);
            assert_eq!(result == CreationResult::Created, created, "{name}");
            assert_eq!(screen.validation_error.is_none(), created, "{name}");
        }
    }

    #[test]
    fn malformed_account_files_are_not_deletable_heroes() {
        let (manager, dir) = temp_manager();
        for name in [
            "haven.json",
            "deep.json",
            "achievements.json",
            ".cloud.json",
            "hero.json",
        ] {
            std::fs::write(dir.path().join(name), "{").unwrap();
        }
        let heroes = manager.list_characters().unwrap();
        assert_eq!(heroes.len(), 1);
        assert_eq!(heroes[0].filename, "hero.json");
        assert!(heroes[0].is_corrupted);
    }
}
