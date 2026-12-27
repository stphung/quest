//! Parts that the screens to create, rename and delete a hero share.

use crate::character::manager::CharacterInfo;
use crate::character::prestige::get_prestige_tier;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

/// The name of the screen.
pub(super) fn draw_title(f: &mut Frame, area: Rect, title: &str, color: Color) {
    let title = Paragraph::new(title)
        .style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    f.render_widget(title, area);
}

/// The key hints at the bottom.
pub(super) fn draw_controls(f: &mut Frame, area: Rect, hints: &str) {
    let controls = Paragraph::new(hints)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray));
    f.render_widget(controls, area);
}

/// A panel with the hero that is about to change: name, level, prestige, playtime.
pub(super) fn draw_character_details(
    f: &mut Frame,
    area: Rect,
    title: &str,
    character: &CharacterInfo,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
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

/// A text field with a cursor before the character at `cursor`.
pub(super) fn render_input_field(
    f: &mut Frame,
    area: Rect,
    text: &str,
    cursor: usize,
    alignment: Alignment,
) {
    let input_text = {
        let char_count = text.chars().count();
        if cursor < char_count {
            let byte_pos = byte_position(text, cursor);
            let before = &text[..byte_pos];
            let after = &text[byte_pos..];
            format!("{}{}{}", before, "_", after)
        } else {
            format!("{}_", text)
        }
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(Color::DarkGray)));
    let inner = super::render_themed_block(f, area, block, Color::DarkGray, super::BorderFxContext);
    let input_widget = Paragraph::new(input_text)
        .style(Style::default().fg(Color::White))
        .alignment(alignment);
    f.render_widget(input_widget, inner);
}

/// Whether the typed name can be used, and if not, why. Empty until something
/// is typed.
pub(super) fn render_validation(
    f: &mut Frame,
    area: Rect,
    name: &str,
    error: Option<&str>,
    alignment: Alignment,
) {
    let validation_text = if let Some(error) = error {
        Line::from(Span::styled(
            format!("✗ {}", error),
            Style::default().fg(Color::Red),
        ))
    } else if !name.trim().is_empty() {
        Line::from(Span::styled(
            "✓ Name is valid",
            Style::default().fg(Color::Green),
        ))
    } else {
        Line::from("")
    };
    f.render_widget(Paragraph::new(validation_text).alignment(alignment), area);
}

/// Where the character at `index` starts in `text`, or the end of `text`.
fn byte_position(text: &str, index: usize) -> usize {
    let start = text.char_indices().nth(index);
    start.map_or(text.len(), |(byte_pos, _)| byte_pos)
}

/// Type `c` at the cursor.
pub(super) fn insert_char(text: &mut String, cursor: &mut usize, c: char) {
    text.insert(byte_position(text, *cursor), c);
    *cursor += 1;
}

/// Delete the character before the cursor. Returns whether there was one.
pub(super) fn delete_char(text: &mut String, cursor: &mut usize) -> bool {
    if *cursor == 0 {
        return false;
    }
    text.remove(byte_position(text, *cursor - 1));
    *cursor -= 1;
    true
}
