use crate::character::prestige::{get_next_prestige_tier, get_prestige_tier};
use crate::core::game_state::GameState;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

/// Draws the prestige confirmation dialog as an overlay
pub fn draw_prestige_confirm(
    frame: &mut Frame,
    game_state: &GameState,
    vault_slots: usize,
    _ctx: &super::responsive::LayoutContext,
) {
    let size = frame.area();

    // Calculate dialog size and position (centered)
    let dialog_width = 50.min(size.width.saturating_sub(4));
    let base_height: u16 = 18;
    let dialog_height = base_height.min(size.height.saturating_sub(4));

    let x = (size.width.saturating_sub(dialog_width)) / 2;
    let y = (size.height.saturating_sub(dialog_height)) / 2;

    let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

    // Clear the area behind the dialog
    frame.render_widget(Clear, dialog_area);

    // Get current and next prestige info
    let current_tier = get_prestige_tier(game_state.prestige_rank);
    let next_tier = get_next_prestige_tier(game_state.prestige_rank);
    let current_cap = game_state.get_attribute_cap();
    let next_cap = current_cap + 5;

    // Build the dialog content
    let title = Line::from(vec![Span::styled(
        " Confirm Prestige ",
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )]);

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Prestiging will reset:",
            Style::default().fg(Color::Red),
        )),
        Line::from("  - Level, XP and attributes"),
        Line::from("  - Zone 1, all bosses reset"),
        Line::from("  - Dungeon and fishing end"),
        Line::from(if vault_slots == 0 {
            "  - All equipment lost".into()
        } else {
            format!("  - Vault keeps up to {vault_slots} items")
        }),
        Line::from(""),
        Line::from(Span::styled(
            "You will gain:",
            Style::default().fg(Color::Green),
        )),
        Line::from(vec![
            Span::raw("  - Prestige: "),
            Span::styled(current_tier.name, Style::default().fg(Color::Cyan)),
            Span::raw(" -> "),
            Span::styled(
                next_tier.name,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  - Base XP: "),
            Span::styled(
                format!("{:.2}x", current_tier.multiplier),
                Style::default().fg(Color::Cyan),
            ),
            Span::raw(" -> "),
            Span::styled(
                format!("{:.2}x", next_tier.multiplier),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  - Attribute Cap: "),
            Span::styled(format!("{}", current_cap), Style::default().fg(Color::Cyan)),
            Span::raw(" -> "),
            Span::styled(
                format!("{}", next_cap),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
    ];

    lines.push(Line::from(""));

    // Add button hints
    lines.push(Line::from(vec![
        Span::raw(if dialog_width < 40 { " " } else { "      " }),
        Span::styled(
            "[Y] Yes, Prestige",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("    "),
        Span::styled(
            "[N] Cancel",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
    ]));

    let block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(Color::Yellow)));
    let inner = super::render_themed_block(
        frame,
        dialog_area,
        block,
        Color::Yellow,
        super::BorderFxContext,
    );
    if lines.len() > inner.height as usize {
        lines.retain(|line| line.width() > 0);
    }
    let paragraph = Paragraph::new(lines).alignment(Alignment::Left);

    frame.render_widget(paragraph, inner);
}

#[test]
fn smallest_prestige_prompt_explains_the_reset_and_the_choice() {
    let state = crate::fixtures::fresh("Hero", 0);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, 16)).unwrap();
    for (slots, equipment) in [(0, "All equipment lost"), (5, "Vault keeps up to 5 items")] {
        terminal
            .draw(|frame| {
                let ctx = super::responsive::LayoutContext::from_frame(frame);
                draw_prestige_confirm(frame, &state, slots, &ctx);
            })
            .unwrap();
        let text = terminal.backend().to_string();
        for expected in [
            "Zone 1, all bosses reset",
            "Dungeon and fishing end",
            equipment,
            "[Y]",
            "[N] Cancel",
        ] {
            assert!(text.contains(expected), "{expected}\n{text}");
        }
    }
}
