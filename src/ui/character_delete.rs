use crate::character::manager::CharacterInfo;
use crate::character::prestige::get_prestige_tier;
use crate::ui::character_panels::{draw_character_details, render_input_field};
use crate::ui::responsive::SizeTier;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct CharacterDeleteScreen {
    pub confirmation_input: String,
    pub cursor_position: usize,
}

impl CharacterDeleteScreen {
    pub fn new() -> Self {
        Self {
            confirmation_input: String::new(),
            cursor_position: 0,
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
                Constraint::Length(5), // Warning box
                Constraint::Length(1), // Spacer
                Constraint::Length(4), // Input label + field
                Constraint::Length(1), // Spacer
                Constraint::Length(3), // Controls
            ])
            .split(area);

        // Title
        let title = Paragraph::new("Delete Character")
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Character details
        draw_character_details(f, chunks[2], "Character to Delete", character);

        // Warning box
        self.render_warning_box(f, chunks[4]);

        // Input label
        let label = Paragraph::new(format!(
            "Type the character name '{}' to confirm deletion:",
            character.character_name
        ))
        .alignment(Alignment::Center);
        f.render_widget(label, chunks[6]);

        // Input field with cursor
        let input_area = Rect {
            x: chunks[6].x + (chunks[6].width.saturating_sub(50)) / 2,
            y: chunks[6].y + 1,
            width: 50.min(chunks[6].width),
            height: 3,
        };

        render_input_field(
            f,
            input_area,
            &self.confirmation_input,
            self.cursor_position,
        );

        // Controls
        let controls = Paragraph::new("[Enter] Confirm Delete    [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[8]);
    }

    fn draw_medium(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(2), // Title
                Constraint::Min(0),    // Character details
                Constraint::Length(4), // Warning
                Constraint::Length(4), // Input label + field
                Constraint::Length(2), // Controls
            ])
            .split(area);

        // Title
        let title = Paragraph::new("Delete Character")
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Character details
        draw_character_details(f, chunks[1], "Character to Delete", character);

        // Warning (compact)
        self.render_warning_box(f, chunks[2]);

        // Input label
        let label = Paragraph::new(format!("Type '{}' to confirm:", character.character_name))
            .alignment(Alignment::Center);
        f.render_widget(label, chunks[3]);

        // Input field
        let input_area = Rect {
            x: chunks[3].x + (chunks[3].width.saturating_sub(50)) / 2,
            y: chunks[3].y + 1,
            width: 50.min(chunks[3].width),
            height: 3,
        };

        render_input_field(
            f,
            input_area,
            &self.confirmation_input,
            self.cursor_position,
        );

        // Controls
        let controls = Paragraph::new("[Enter] Delete    [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[4]);
    }

    fn draw_small(&self, f: &mut Frame, area: Rect, character: &CharacterInfo) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .horizontal_margin(1)
            .vertical_margin(0)
            .constraints([
                Constraint::Length(1), // Title
                Constraint::Length(2), // Character info (compact)
                Constraint::Length(1), // Warning
                Constraint::Length(1), // Input label
                Constraint::Length(3), // Input field
                Constraint::Min(0),    // Filler
                Constraint::Length(1), // Controls
            ])
            .split(area);

        // Title
        let title = Paragraph::new("Delete Character")
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        f.render_widget(title, chunks[0]);

        // Compact character info (no border)
        let prestige_name = get_prestige_tier(character.prestige_rank).name;
        let info_lines = vec![
            Line::from(Span::styled(
                &character.character_name,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(format!("Lv{} {}", character.character_level, prestige_name)),
        ];
        let info_widget = Paragraph::new(info_lines).alignment(Alignment::Center);
        f.render_widget(info_widget, chunks[1]);

        // Warning (single line)
        let warning = Paragraph::new(Span::styled(
            "PERMANENT! All progress lost.",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center);
        f.render_widget(warning, chunks[2]);

        // Input label
        let mut label = format!("Type '{}' to confirm:", character.character_name);
        if super::scene_fx::display_width(&label) > chunks[3].width as usize {
            // 16 wide letters take 32 columns. The name is shown above, too.
            label = "Type the name to confirm:".to_string();
        }
        let label = Paragraph::new(label).alignment(Alignment::Center);
        f.render_widget(label, chunks[3]);

        // Input field
        render_input_field(f, chunks[4], &self.confirmation_input, self.cursor_position);

        // Controls
        let controls = Paragraph::new("[Enter] Delete  [Esc] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray));
        f.render_widget(controls, chunks[6]);
    }

    fn render_warning_box(&self, f: &mut Frame, area: Rect) {
        let warning_lines = vec![
            Line::from(Span::styled(
                "⚠ WARNING ⚠",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from("This action is PERMANENT and IRREVERSIBLE."),
            Line::from("All progress will be lost forever."),
        ];
        let block = Block::default().borders(Borders::ALL).border_style(
            Style::default()
                .fg(super::themed_border_color(Color::Red))
                .add_modifier(Modifier::BOLD),
        );
        let inner = super::render_themed_block(f, area, block, Color::Red, super::BorderFxContext);
        let warning_widget = Paragraph::new(warning_lines).alignment(Alignment::Center);
        f.render_widget(warning_widget, inner);
    }

    pub fn handle_char_input(&mut self, c: char) {
        let byte_pos = self
            .confirmation_input
            .char_indices()
            .nth(self.cursor_position)
            .map(|(i, _)| i)
            .unwrap_or(self.confirmation_input.len());
        self.confirmation_input.insert(byte_pos, c);
        self.cursor_position += 1;
    }

    pub fn handle_backspace(&mut self) {
        if self.cursor_position > 0 {
            let byte_pos = self
                .confirmation_input
                .char_indices()
                .nth(self.cursor_position - 1)
                .map(|(i, _)| i)
                .unwrap_or(self.confirmation_input.len());
            self.confirmation_input.remove(byte_pos);
            self.cursor_position -= 1;
        }
    }

    pub fn is_confirmed(&self, character_name: &str) -> bool {
        self.confirmation_input == character_name
    }
}
