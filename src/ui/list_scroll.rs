//! Scrolling for lists that can be longer than their panel. The highlighted
//! entry stays in sight, near the middle, and arrows at the right edge say
//! that there is more above or below.

use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use super::scene_fx::{put_cell, SceneCell};

const UP: char = '\u{25b2}';
const DOWN: char = '\u{25bc}';

/// How many rows of the list to leave out at the top.
pub(super) fn scroll_offset(total: usize, visible: usize, selected: usize) -> usize {
    selected
        .saturating_sub(visible / 2)
        .min(total.saturating_sub(visible))
}

/// Draw the arrows of a list that fills `area` with one entry per row.
pub(super) fn render_scroll_arrows(frame: &mut Frame, area: Rect, total: usize, offset: usize) {
    let visible = area.height as usize;
    if visible == 0 {
        return;
    }
    let arrow = |ch: char| {
        let style = Style::default().fg(Color::DarkGray);
        Paragraph::new(Line::from(Span::styled(format!(" {ch}"), style)))
            .alignment(Alignment::Right)
    };
    if offset > 0 {
        frame.render_widget(arrow(UP), Rect { height: 1, ..area });
    }
    if offset + visible < total {
        let y = area.y + area.height - 1;
        frame.render_widget(
            arrow(DOWN),
            Rect {
                y,
                height: 1,
                ..area
            },
        );
    }
}

/// Draw the arrows of a list in a scene buffer into column `col`. The list
/// has the rows from `top` up to `bottom`, without `bottom` itself.
pub(super) fn put_scroll_arrows(
    buffer: &mut [Vec<SceneCell>],
    col: i32,
    top: i32,
    bottom: i32,
    more_above: bool,
    more_below: bool,
) {
    if more_above {
        put_cell(buffer, top, col, UP, Color::DarkGray);
    }
    if more_below {
        put_cell(buffer, bottom - 1, col, DOWN, Color::DarkGray);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_that_fits_does_not_scroll() {
        assert_eq!(scroll_offset(5, 10, 0), 0);
        assert_eq!(scroll_offset(5, 10, 4), 0);
        assert_eq!(scroll_offset(10, 10, 9), 0);
    }

    #[test]
    fn the_selected_row_is_always_in_sight() {
        for total in 1..40 {
            for visible in 1..20 {
                for selected in 0..total {
                    let offset = scroll_offset(total, visible, selected);
                    assert!(
                        (offset..offset + visible).contains(&selected),
                        "{selected} of {total} in {visible} rows"
                    );
                }
            }
        }
    }

    #[test]
    fn the_selected_row_is_in_the_middle_except_at_the_ends() {
        assert_eq!(scroll_offset(64, 10, 5), 0);
        assert_eq!(scroll_offset(64, 10, 20), 15);
        assert_eq!(scroll_offset(64, 10, 60), 54);
        assert_eq!(scroll_offset(64, 10, 63), 54);
    }

    #[test]
    fn a_panel_without_rows_does_not_panic() {
        assert_eq!(scroll_offset(64, 0, 63), 63);
    }
}
