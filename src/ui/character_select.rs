use crate::character::manager::CharacterInfo;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub struct CharacterSelectScreen {
    pub selected_index: usize,
    /// Whether the first-launch cloud restore prompt is showing.
    pub cloud_restore_showing: bool,
    /// PAT input for the cloud restore prompt.
    pub cloud_restore_input: String,
    /// Repo name input for the cloud restore prompt.
    pub cloud_restore_repo: String,
    /// Which field is focused: 0 = token, 1 = repo name.
    pub cloud_restore_field: u8,
    /// Error message from a failed cloud restore attempt.
    pub cloud_restore_error: Option<String>,
    /// True while a link-and-pull operation is in flight.
    pub cloud_restore_in_flight: bool,
    /// Set to true once the user has dismissed the prompt (so it doesn't reappear).
    pub cloud_restore_dismissed: bool,
    /// True on first launch, until a hero is listed or hero creation has opened.
    pub first_hero_pending: bool,
}

impl CharacterSelectScreen {
    pub fn new() -> Self {
        Self {
            selected_index: 0,
            cloud_restore_showing: false,
            cloud_restore_input: String::new(),
            cloud_restore_repo: crate::history::cloud::DEFAULT_REPO_NAME.to_string(),
            cloud_restore_field: 0,
            cloud_restore_error: None,
            cloud_restore_in_flight: false,
            cloud_restore_dismissed: false,
            first_hero_pending: true,
        }
    }

    /// Close the cloud restore prompt for the rest of the session.
    pub fn skip_cloud_restore(&mut self) {
        *self = Self {
            selected_index: self.selected_index,
            first_hero_pending: self.first_hero_pending,
            cloud_restore_dismissed: true,
            ..Self::new()
        };
    }

    /// Draw the first-launch cloud restore prompt overlay.
    pub fn draw_cloud_restore_prompt(&self, f: &mut Frame, area: Rect) {
        let dialog_w = 56u16.min(area.width.saturating_sub(4));
        // Network errors can be too long for one row.
        let text_w = dialog_w.saturating_sub(2).max(1);
        let error_h = self.cloud_restore_error.as_ref().map_or(0, |error| {
            let blank_line = 1;
            blank_line + error.chars().count() as u16 / text_w + 1
        });
        let full_h = 16 + error_h;
        let dialog_h = full_h.min(area.height.saturating_sub(2));

        let x = area.x + (area.width.saturating_sub(dialog_w)) / 2;
        let y = area.y + (area.height.saturating_sub(dialog_h)) / 2;
        let dialog_area = Rect::new(x, y, dialog_w, dialog_h);

        f.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(Color::Cyan));
        let inner = block.inner(dialog_area);
        f.render_widget(block, dialog_area);

        let mut lines: Vec<Line<'_>> = Vec::new();

        lines.push(Line::from(Span::styled(
            "Restore saves from GitHub?",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        if self.cloud_restore_in_flight {
            lines.push(Line::from(Span::styled(
                "Linking...",
                Style::default().fg(Color::Cyan),
            )));
        } else {
            // Most players on a new computer have nothing to restore.
            lines.push(Line::from(vec![
                Span::styled("New to Quest? Press ", Style::default().fg(Color::White)),
                Span::styled(
                    "[Esc]",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" to skip.", Style::default().fg(Color::White)),
            ]));
            lines.push(Line::from(""));

            // PAT creation instructions.
            lines.push(Line::from(vec![
                Span::styled("1. ", Style::default().fg(Color::DarkGray)),
                Span::styled("Go to ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    "github.com/settings/tokens",
                    Style::default().fg(Color::Cyan),
                ),
            ]));
            lines.push(Line::from(Span::styled(
                "   Tokens (classic) > Generate",
                Style::default().fg(Color::DarkGray),
            )));
            lines.push(Line::from(vec![
                Span::styled("2. ", Style::default().fg(Color::DarkGray)),
                Span::styled("Select scope: ", Style::default().fg(Color::DarkGray)),
                Span::styled("repo", Style::default().fg(Color::Yellow)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("3. ", Style::default().fg(Color::DarkGray)),
                Span::styled("Fill in fields below", Style::default().fg(Color::DarkGray)),
            ]));
            lines.push(Line::from(""));

            // Token input.
            let token_color = if self.cloud_restore_field == 0 {
                Color::Yellow
            } else {
                Color::DarkGray
            };
            let mut token_val = super::time_vault_scene::mask_token(&self.cloud_restore_input);
            if self.cloud_restore_field == 0 {
                token_val.push('_');
            }
            lines.push(Line::from(vec![
                Span::styled("Token: ", Style::default().fg(token_color)),
                Span::styled(token_val, Style::default().fg(token_color)),
            ]));

            // Repo name input.
            let repo_color = if self.cloud_restore_field == 1 {
                Color::Yellow
            } else {
                Color::DarkGray
            };
            let repo_val = if self.cloud_restore_field == 1 {
                format!("{}_", self.cloud_restore_repo)
            } else {
                self.cloud_restore_repo.clone()
            };
            lines.push(Line::from(vec![
                Span::styled("Repo:  ", Style::default().fg(repo_color)),
                Span::styled(repo_val, Style::default().fg(repo_color)),
            ]));

            if let Some(ref err) = self.cloud_restore_error {
                lines.push(Line::from(""));
                lines.push(Line::from(Span::styled(
                    crate::history::cloud::sanitize_cloud_error(err),
                    Style::default().fg(Color::Red),
                )));
            }

            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("[Enter]", Style::default().fg(Color::Cyan)),
                Span::styled(" Link  ", Style::default().fg(Color::DarkGray)),
                Span::styled("[Tab]", Style::default().fg(Color::Cyan)),
                Span::styled(" Switch  ", Style::default().fg(Color::DarkGray)),
                Span::styled("[Esc]", Style::default().fg(Color::Cyan)),
                Span::styled(" Skip", Style::default().fg(Color::DarkGray)),
            ]));
        }

        // On small terminals, make room for the error and the keys.
        if dialog_h < full_h {
            lines.retain(|line| line.width() > 0);
        }

        let paragraph = Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false });
        f.render_widget(paragraph, inner);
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

/// Draw the note shown while the start screen waits for the cloud, before a
/// hero starts or the game closes.
pub fn draw_sync_wait(f: &mut Frame, area: Rect, quitting: bool) {
    // Neither key may be one that led here. A second press or a held key would
    // use it at once.
    let (what, back) = if quitting {
        ("Uploading your latest saves...", "  [Enter]")
    } else {
        ("Getting your latest saves...", "  [Esc]")
    };
    let width = 40u16.min(area.width);
    let height = 6u16.min(area.height);
    let x = area.x + (area.width - width) / 2;
    let y = area.y + (area.height - height) / 2;
    let area = Rect::new(x, y, width, height);
    f.render_widget(Clear, area);

    let key = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::BOLD);
    let label = Style::default().fg(Color::Gray);
    let spinner = crate::ui::throbber::spinner_char();
    let lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("  {spinner} "), Style::default().fg(Color::Cyan)),
            Span::styled(what, Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [S]", key),
            Span::styled(" Don't wait", label),
            Span::styled(back, key),
            Span::styled(" Back", label),
        ]),
    ];
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(lines).block(block), area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn any_letter_can_be_typed_into_the_restore_prompt() {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        for field in [0, 1] {
            for (token, shown) in [
                ("é", "é"),
                ("abcé", "abcé"),
                ("éabcé", "•abcé"),
                ("aéééé", "•éééé"),
                ("ghp_1234é", "•••••234é"),
            ] {
                let mut select = CharacterSelectScreen::new();
                select.cloud_restore_field = field;
                select.cloud_restore_input = token.to_string();
                terminal
                    .draw(|f| select.draw_cloud_restore_prompt(f, f.area()))
                    .unwrap();
                let screen = terminal.backend().to_string();
                assert!(screen.contains(&format!("Token: {shown}")), "{screen}");
            }
        }
    }
}
