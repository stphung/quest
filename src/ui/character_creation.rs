use crate::ui::character_panels::{
    delete_char, draw_controls, draw_title, insert_char, render_input_field, render_validation,
};
use crate::ui::responsive::SizeTier;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::Paragraph,
    Frame,
};

pub struct CharacterCreationScreen {
    pub name_input: String,
    pub cursor_position: usize,
    pub validation_error: Option<String>,
}

impl CharacterCreationScreen {
    pub fn new() -> Self {
        Self {
            name_input: String::new(),
            cursor_position: 0,
            validation_error: None,
        }
    }

    pub fn draw(&self, f: &mut Frame, area: Rect, ctx: &super::responsive::LayoutContext) {
        match ctx.tier {
            SizeTier::S | SizeTier::TooSmall => self.draw_small(f, area),
            SizeTier::M => self.draw_medium(f, area),
            _ => self.draw_large(f, area),
        }
    }

    fn draw_large(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3), // Title
                Constraint::Length(1), // Spacer
                Constraint::Length(4), // Input label + field
                Constraint::Length(1), // Spacer
                Constraint::Length(4), // Rules
                Constraint::Length(2), // Validation
                Constraint::Min(0),    // Filler
                Constraint::Length(3), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Create Your Hero", Color::Cyan);

        // Input label
        let label = Paragraph::new("Character Name:");
        f.render_widget(label, chunks[2]);

        // Input field with cursor
        let input_area = Rect {
            x: chunks[2].x,
            y: chunks[2].y + 1,
            width: chunks[2].width,
            height: 3,
        };

        self.render_input_field(f, input_area);

        // Rules
        let rules = vec![
            Line::from("• 1-16 characters"),
            Line::from("• Letters, numbers, spaces, hyphens, underscores"),
            Line::from("• Must be unique"),
        ];
        let rules_widget = Paragraph::new(rules).style(Style::default().fg(Color::Gray));
        f.render_widget(rules_widget, chunks[4]);

        // Validation feedback
        self.render_validation(f, chunks[5]);

        // Controls
        draw_controls(f, chunks[7], "[Enter] Create Character    [Esc] Cancel");
    }

    fn draw_medium(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(2), // Title
                Constraint::Length(4), // Input label + field
                Constraint::Length(3), // Rules
                Constraint::Length(1), // Validation
                Constraint::Min(0),    // Filler
                Constraint::Length(2), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Create Your Hero", Color::Cyan);

        // Input label
        let label = Paragraph::new("Character Name:");
        f.render_widget(label, chunks[1]);

        // Input field with cursor
        let input_area = Rect {
            x: chunks[1].x,
            y: chunks[1].y + 1,
            width: chunks[1].width,
            height: 3,
        };

        self.render_input_field(f, input_area);

        // Rules
        let rules = vec![
            Line::from("• 1-16 chars, letters/numbers/spaces/-/_"),
            Line::from("• Must be unique"),
        ];
        let rules_widget = Paragraph::new(rules).style(Style::default().fg(Color::Gray));
        f.render_widget(rules_widget, chunks[2]);

        // Validation
        self.render_validation(f, chunks[3]);

        // Controls
        draw_controls(f, chunks[5], "[Enter] Create    [Esc] Cancel");
    }

    fn draw_small(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .horizontal_margin(1)
            .vertical_margin(0)
            .constraints([
                Constraint::Length(1), // Title
                Constraint::Length(1), // Label
                Constraint::Length(3), // Input field
                Constraint::Length(1), // Validation
                Constraint::Length(1), // Rules hint
                Constraint::Min(0),    // Filler
                Constraint::Length(1), // Controls
            ])
            .split(area);

        // Title
        draw_title(f, chunks[0], "Create Your Hero", Color::Cyan);

        // Input label
        let label = Paragraph::new("Name:");
        f.render_widget(label, chunks[1]);

        // Input field
        self.render_input_field(f, chunks[2]);

        // Validation
        self.render_validation(f, chunks[3]);

        // Rules hint
        let rules =
            Paragraph::new("1-16 chars, unique").style(Style::default().fg(Color::DarkGray));
        f.render_widget(rules, chunks[4]);

        // Controls
        draw_controls(f, chunks[6], "[Enter] Create  [Esc] Cancel");
    }

    fn render_input_field(&self, f: &mut Frame, area: Rect) {
        let (text, cursor) = (&self.name_input, self.cursor_position);
        render_input_field(f, area, text, cursor, Alignment::Left);
    }

    fn render_validation(&self, f: &mut Frame, area: Rect) {
        let error = self.validation_error.as_deref();
        render_validation(f, area, &self.name_input, error, Alignment::Left);
    }

    pub fn handle_char_input(&mut self, c: char) {
        insert_char(&mut self.name_input, &mut self.cursor_position, c);
        self.validate();
    }

    pub fn handle_backspace(&mut self) {
        if delete_char(&mut self.name_input, &mut self.cursor_position) {
            self.validate();
        }
    }

    pub fn validate(&mut self) {
        self.validation_error = crate::character::manager::validate_name(&self.name_input).err();
    }

    pub fn is_valid(&self) -> bool {
        self.validation_error.is_none() && !self.name_input.trim().is_empty()
    }

    pub fn get_name(&self) -> String {
        self.name_input.trim().to_string()
    }
}
