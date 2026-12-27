use crate::character::manager::CharacterInfo;
use crate::ui::character_panels::{
    delete_char, draw_character_details, draw_controls, draw_title, insert_char,
    render_input_field, render_validation,
};
use crate::ui::responsive::SizeTier;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::Paragraph,
    Frame,
};

pub struct CharacterRenameScreen {
    pub new_name_input: String,
    pub cursor_position: usize,
    pub validation_error: Option<String>,
}

impl CharacterRenameScreen {
    pub fn new() -> Self {
        Self {
            new_name_input: String::new(),
            cursor_position: 0,
            validation_error: None,
        }
    }

    pub fn draw(
        &self,
        f: &mut Frame,
        area: Rect,
        character: &CharacterInfo,
        ctx: &super::responsive::LayoutContext,
    ) {
        match ctx.tier {
            SizeTier::S | SizeTier::TooSmall => self.draw_small(f, area, character),
            SizeTier::M => self.draw_medium(f, area, character),
            _ => self.draw_large(f, area, character),
        }
    }

    fn draw_large(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3), // Title
                Constraint::Length(1), // Spacer
                Constraint::Min(0),    // Character details
                Constraint::Length(1), // Spacer
                Constraint::Length(4), // Input label + field
                Constraint::Length(1), // Spacer
                Constraint::Length(4), // Rules
                Constraint::Length(2), // Validation
                Constraint::Length(1), // Spacer
                Constraint::Length(3), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Rename Character", Color::Cyan);

        // Character details
        draw_character_details(f, chunks[2], "Character to Rename", character);

        // Input label
        let label = Paragraph::new(format!(
            "New name (currently: {}):",
            character.character_name
        ))
        .alignment(Alignment::Center);
        f.render_widget(label, chunks[4]);

        // Input field with cursor
        let input_area = Rect {
            x: chunks[4].x + (chunks[4].width.saturating_sub(50)) / 2,
            y: chunks[4].y + 1,
            width: 50.min(chunks[4].width),
            height: 3,
        };

        render_input_field(
            f,
            input_area,
            &self.new_name_input,
            self.cursor_position,
            Alignment::Center,
        );

        // Rules
        let rules = vec![
            Line::from("• 1-16 characters"),
            Line::from("• Letters, numbers, spaces, hyphens, underscores"),
            Line::from("• Must be unique"),
        ];
        let rules_widget = Paragraph::new(rules)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(rules_widget, chunks[6]);

        // Validation feedback
        self.render_validation(f, chunks[7]);

        // Controls
        draw_controls(f, chunks[9], "[Enter] Rename Character    [Esc] Cancel");
    }

    fn draw_medium(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(2), // Title
                Constraint::Min(0),    // Character details
                Constraint::Length(4), // Input label + field
                Constraint::Length(2), // Rules
                Constraint::Length(1), // Validation
                Constraint::Length(2), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Rename Character", Color::Cyan);

        // Character details
        draw_character_details(f, chunks[1], "Character to Rename", character);

        // Input label
        let label = Paragraph::new(format!(
            "New name (currently: {}):",
            character.character_name
        ))
        .alignment(Alignment::Center);
        f.render_widget(label, chunks[2]);

        // Input field
        let input_area = Rect {
            x: chunks[2].x + (chunks[2].width.saturating_sub(50)) / 2,
            y: chunks[2].y + 1,
            width: 50.min(chunks[2].width),
            height: 3,
        };

        render_input_field(
            f,
            input_area,
            &self.new_name_input,
            self.cursor_position,
            Alignment::Center,
        );

        // Rules (compact)
        let rules = vec![
            Line::from("• 1-16 chars, letters/numbers/spaces/-/_"),
            Line::from("• Must be unique"),
        ];
        let rules_widget = Paragraph::new(rules)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(rules_widget, chunks[3]);

        // Validation
        self.render_validation(f, chunks[4]);

        // Controls
        draw_controls(f, chunks[5], "[Enter] Rename    [Esc] Cancel");
    }

    fn draw_small(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .horizontal_margin(1)
            .vertical_margin(0)
            .constraints([
                Constraint::Length(1), // Title
                Constraint::Length(1), // Current name
                Constraint::Length(1), // Label
                Constraint::Length(3), // Input field
                Constraint::Length(1), // Validation
                Constraint::Length(1), // Rules hint
                Constraint::Min(0),    // Filler
                Constraint::Length(1), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Rename Character", Color::Cyan);

        // Current name
        let name = &character.character_name;
        let mut current = format!("Current: {name}");
        if super::scene_fx::display_width(&current) > chunks[1].width as usize {
            current = name.clone(); // 16 wide letters take 32 columns.
        }
        let current = Paragraph::new(current)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(current, chunks[1]);

        // Label
        let label = Paragraph::new("New name:");
        f.render_widget(label, chunks[2]);

        // Input field
        render_input_field(
            f,
            chunks[3],
            &self.new_name_input,
            self.cursor_position,
            Alignment::Center,
        );

        // Validation
        self.render_validation(f, chunks[4]);

        // Rules hint
        let rules =
            Paragraph::new("1-16 chars, unique").style(Style::default().fg(Color::DarkGray));
        f.render_widget(rules, chunks[5]);

        // Controls
        draw_controls(f, chunks[7], "[Enter] Rename  [Esc] Cancel");
    }

    fn render_validation(&self, f: &mut Frame, area: Rect) {
        let error = self.validation_error.as_deref();
        render_validation(f, area, &self.new_name_input, error, Alignment::Center);
    }

    pub fn handle_char_input(&mut self, c: char) {
        insert_char(&mut self.new_name_input, &mut self.cursor_position, c);
        self.validate();
    }

    pub fn handle_backspace(&mut self) {
        if delete_char(&mut self.new_name_input, &mut self.cursor_position) {
            self.validate();
        }
    }

    pub fn validate(&mut self) {
        self.validation_error =
            crate::character::manager::validate_name(&self.new_name_input).err();
    }

    pub fn is_valid(&self) -> bool {
        self.validation_error.is_none() && !self.new_name_input.trim().is_empty()
    }

    pub fn get_name(&self) -> String {
        self.new_name_input.trim().to_string()
    }
}
