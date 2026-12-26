//! Parts that the screens to rename and to delete a hero share.

use crate::character::manager::CharacterInfo;
use crate::character::prestige::get_prestige_tier;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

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
pub(super) fn render_input_field(f: &mut Frame, area: Rect, text: &str, cursor: usize) {
    let input_text = {
        let char_count = text.chars().count();
        if cursor < char_count {
            let byte_pos = text
                .char_indices()
                .nth(cursor)
                .map(|(i, _)| i)
                .unwrap_or(text.len());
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
        .alignment(Alignment::Center);
    f.render_widget(input_widget, inner);
}
