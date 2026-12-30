use crate::character::manager::CharacterInfo;

pub struct CharacterSelectScreen {
    pub selected_index: usize,
    /// The files of the heroes that `selected_index` counts, in list order.
    listed: Vec<String>,
    /// True on first launch, until a hero is listed or hero creation has opened.
    pub first_hero_pending: bool,
}

impl CharacterSelectScreen {
    pub fn new() -> Self {
        Self {
            selected_index: 0,
            listed: Vec::new(),
            first_hero_pending: true,
        }
    }

    /// Highlight the first hero of the list, whoever that will be.
    pub fn select_first(&mut self) {
        self.selected_index = 0;
        self.listed.clear();
    }

    /// Keep the highlight on its hero when the order of the list has changed,
    /// for example because that hero was played. Call this with every new list.
    pub fn follow_hero(&mut self, heroes: &[CharacterInfo]) {
        if self.listed.iter().eq(heroes.iter().map(|h| &h.filename)) {
            return;
        }
        let file = self.listed.get(self.selected_index);
        let row = file.and_then(|file| heroes.iter().position(|h| h.filename == *file));
        self.selected_index = row.unwrap_or(self.selected_index).min(heroes.len());
        self.listed = heroes.iter().map(|h| h.filename.clone()).collect();
    }

    pub fn move_up(&mut self, _characters: &[CharacterInfo]) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self, characters: &[CharacterInfo]) {
        // Allow selecting up to characters.len() when < 3 (the "+ Create" slot)
        let max_index = if characters.len() < 3 {
            characters.len()
        } else {
            characters.len() - 1
        };
        if self.selected_index < max_index {
            self.selected_index += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Frame, Terminal};

    fn heroes(names: &[&str]) -> Vec<CharacterInfo> {
        let hero = |name: &&str| CharacterInfo {
            character_id: name.to_string(),
            character_name: name.to_string(),
            filename: format!("{name}.json"),
            character_level: 1,
            prestige_rank: 0,
            play_time_seconds: 0,
            last_save_time: 0,
            ascension_level: 0,
            is_corrupted: false,
        };
        names.iter().map(hero).collect()
    }

    #[test]
    fn the_highlight_stays_on_the_hero() {
        let mut select = CharacterSelectScreen::new();
        select.follow_hero(&heroes(&["astrid", "bjorn"]));
        assert_eq!(select.selected_index, 0, "the first one at the start");
        select.move_down(&heroes(&["astrid", "bjorn"]));

        // Playing Bjorn puts him first.
        select.follow_hero(&heroes(&["bjorn", "astrid"]));
        assert_eq!(select.selected_index, 0);
        // A new hero appears first.
        select.follow_hero(&heroes(&["cnut", "bjorn", "astrid"]));
        assert_eq!(select.selected_index, 1);
        // A renamed hero keeps its place in the list.
        select.follow_hero(&heroes(&["cnut", "bo", "astrid"]));
        assert_eq!(select.selected_index, 1);

        // A new hero comes first and is highlighted.
        select.select_first();
        select.follow_hero(&heroes(&["dag", "cnut"]));
        assert_eq!(select.selected_index, 0);
        // The highlight never points past the end.
        select.selected_index = 2;
        select.follow_hero(&heroes(&[]));
        assert_eq!(select.selected_index, 0);
    }

    /// 16 letters that are two columns wide, in every supported window size.
    #[test]
    fn a_name_of_wide_letters_fits_on_every_screen() {
        use crate::ui::character_creation::CharacterCreationScreen;
        use crate::ui::character_delete::CharacterDeleteScreen;
        use crate::ui::character_rename::CharacterRenameScreen;
        use crate::ui::responsive::LayoutContext;

        let name = "日本語の勇者の名前は十六文字です";
        assert_eq!(name.chars().count(), 16);
        let hero = &heroes(&[name])[0];
        // The test screen prints a blank after each wide letter.
        let shown: String = name.chars().flat_map(|c| [c, ' ']).collect();
        let shown = shown.trim_end();
        for (width, height) in [(40, 16), (60, 24), (80, 30), (120, 40)] {
            let ctx = LayoutContext::from_size(width, height);
            let mut create = CharacterCreationScreen::new();
            let mut rename = CharacterRenameScreen::new();
            let mut delete = CharacterDeleteScreen::new();
            for letter in name.chars() {
                create.handle_char_input(letter);
                rename.handle_char_input(letter);
                delete.handle_char_input(letter);
            }
            assert!(create.is_valid() && rename.is_valid());
            let count = |draw: &dyn Fn(&mut Frame)| {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal.draw(|f| draw(f)).unwrap();
                let buffer = terminal.backend().buffer().clone();
                let rows = buffer.content.chunks(width as usize);
                rows.filter(|row| {
                    let row: String = row.iter().map(|cell| cell.symbol()).collect();
                    row.contains(shown)
                })
                .count()
            };
            assert_eq!(count(&|f| create.draw(f, f.area(), &ctx)), 1, "{width}");
            // Once in the details or as the current name, and once as typed.
            let renames = count(&|f| rename.draw(f, f.area(), hero, &ctx));
            assert!(renames >= 2, "{width}");
            let deletes = count(&|f| delete.draw(f, f.area(), hero, &ctx));
            assert!(deletes >= 2, "{width}");
        }
    }
}
