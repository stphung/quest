use crate::character::manager::CharacterInfo;
use crate::character::prestige::get_prestige_tier;
use crate::ui::responsive::SizeTier;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

#[allow(dead_code)]
pub struct CharacterRenameScreen {
    pub new_name_input: String,
    pub cursor_position: usize,
    pub validation_error: Option<String>,
}

#[allow(dead_code)]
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
        let title = Paragraph::new("Rename Character")
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Character details
        self.draw_character_details(f, chunks[2], character);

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

        self.render_input_field(f, input_area);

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
        let controls = Paragraph::new("[Enter] Rename Character    [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[9]);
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
        let title = Paragraph::new("Rename Character")
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Character details
        self.draw_character_details(f, chunks[1], character);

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

        self.render_input_field(f, input_area);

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
        let controls = Paragraph::new("[Enter] Rename    [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[5]);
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
        let title = Paragraph::new("Rename Character")
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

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
        self.render_input_field(f, chunks[3]);

        // Validation
        self.render_validation(f, chunks[4]);

        // Rules hint
        let rules =
            Paragraph::new("1-16 chars, unique").style(Style::default().fg(Color::DarkGray));
        f.render_widget(rules, chunks[5]);

        // Controls
        let controls = Paragraph::new("[Enter] Rename  [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[7]);
    }

    fn render_input_field(&self, f: &mut Frame, area: Rect) {
        let input_text = {
            let char_count = self.new_name_input.chars().count();
            if self.cursor_position < char_count {
                let byte_pos = self
                    .new_name_input
                    .char_indices()
                    .nth(self.cursor_position)
                    .map(|(i, _)| i)
                    .unwrap_or(self.new_name_input.len());
                let before = &self.new_name_input[..byte_pos];
                let after = &self.new_name_input[byte_pos..];
                format!("{}{}{}", before, "_", after)
            } else {
                format!("{}_", self.new_name_input)
            }
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(super::themed_border_color(Color::DarkGray)));
        let inner =
            super::render_themed_block(f, area, block, Color::DarkGray, super::BorderFxContext);
        let input_widget = Paragraph::new(input_text)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center);
        f.render_widget(input_widget, inner);
    }

    fn render_validation(&self, f: &mut Frame, area: Rect) {
        let validation_text = if let Some(error) = &self.validation_error {
            Line::from(Span::styled(
                format!("✗ {}", error),
                Style::default().fg(Color::Red),
            ))
        } else if !self.new_name_input.trim().is_empty() {
            Line::from(Span::styled(
                "✓ Name is valid",
                Style::default().fg(Color::Green),
            ))
        } else {
            Line::from("")
        };
        let validation_widget = Paragraph::new(validation_text).alignment(Alignment::Center);
        f.render_widget(validation_widget, area);
    }

    fn draw_character_details(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title("Character to Rename")
            .border_style(Style::default().fg(super::themed_border_color(Color::DarkGray)));
        let inner_area =
            super::render_themed_block(f, area, block, Color::DarkGray, super::BorderFxContext);

        let prestige_name = get_prestige_tier(character.prestige_rank).name;

        // Format playtime
        let hours = character.play_time_seconds / 3600;
        let minutes = (character.play_time_seconds % 3600) / 60;
        let playtime_str = if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}m", minutes)
        };

        let lines = vec![
            Line::from(Span::styled(
                &character.character_name,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(format!("Level: {}", character.character_level)),
            Line::from(format!("Prestige: {}", prestige_name)),
            Line::from(format!("Playtime: {}", playtime_str)),
        ];

        let details_widget = Paragraph::new(lines).alignment(Alignment::Center);
        f.render_widget(details_widget, inner_area);
    }

    pub fn handle_char_input(&mut self, c: char) {
        let byte_pos = self
            .new_name_input
            .char_indices()
            .nth(self.cursor_position)
            .map(|(i, _)| i)
            .unwrap_or(self.new_name_input.len());
        self.new_name_input.insert(byte_pos, c);
        self.cursor_position += 1;
        self.validate();
    }

    pub fn handle_backspace(&mut self) {
        if self.cursor_position > 0 {
            let byte_pos = self
                .new_name_input
                .char_indices()
                .nth(self.cursor_position - 1)
                .map(|(i, _)| i)
                .unwrap_or(self.new_name_input.len());
            self.new_name_input.remove(byte_pos);
            self.cursor_position -= 1;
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
