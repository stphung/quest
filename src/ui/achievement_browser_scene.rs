//! Achievement browser overlay UI.
//!
//! Displays a browsable list of achievements organized by category,
//! with a detail panel showing description and unlock status.

use crate::achievements::{get_achievement_def, AchievementCategory, AchievementId, Achievements};
use crate::enhancement::EnhancementProgress;
use crate::utils::format::format_number;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

/// UI state for the achievement browser overlay.
pub struct AchievementBrowserState {
    pub showing: bool,
    pub selected_category: AchievementCategory,
    pub selected_index: usize,
    /// Set on category switches; `main.rs` consumes it to force a full
    /// terminal repaint (the wide-scene pattern) — emoji-heavy views like
    /// Stats can desync the terminal's cells from ratatui's diff model,
    /// leaving orphan glyphs when the next view paints fewer rows.
    pub needs_full_repaint: bool,
}

impl AchievementBrowserState {
    pub fn new() -> Self {
        Self {
            showing: false,
            selected_category: AchievementCategory::Combat,
            selected_index: 0,
            needs_full_repaint: false,
        }
    }

    /// Consume the full-repaint request (see field docs).
    pub fn take_full_repaint(&mut self) -> bool {
        std::mem::take(&mut self.needs_full_repaint)
    }

    pub fn open(&mut self) {
        self.showing = true;
        self.selected_index = 0;
    }

    pub fn close(&mut self) {
        self.showing = false;
    }

    /// Cycle through the categories (wrapping).
    fn cycle_category(&mut self, delta: isize) {
        let categories = AchievementCategory::ALL;
        let current = categories
            .iter()
            .position(|cat| *cat == self.selected_category)
            .unwrap_or(0);
        let next = (current as isize + delta).rem_euclid(categories.len() as isize) as usize;
        self.selected_category = categories[next];
        self.selected_index = 0;
        self.needs_full_repaint = true;
    }

    pub fn next_category(&mut self) {
        self.cycle_category(1);
    }

    pub fn prev_category(&mut self) {
        self.cycle_category(-1);
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self, max_items: usize) {
        if self.selected_index + 1 < max_items {
            self.selected_index += 1;
        }
    }
}

impl Default for AchievementBrowserState {
    fn default() -> Self {
        Self::new()
    }
}

/// Render the achievement browser overlay.
pub fn render_achievement_browser(
    frame: &mut Frame,
    area: Rect,
    achievements: &Achievements,
    ui_state: &mut AchievementBrowserState,
    enhancement: &EnhancementProgress,
    _ctx: &super::responsive::LayoutContext,
) {
    frame.render_widget(Clear, area);

    let score = achievements.achievement_score();
    let max_score = Achievements::max_achievement_score();
    let score_pct = if max_score > 0 {
        (score as f32 / max_score as f32) * 100.0
    } else {
        0.0
    };
    let block = Block::default()
        .title(format!(
            " Achievements ({}/{} pts, {:.1}%) ",
            format_number(score as u64),
            format_number(max_score as u64),
            score_pct
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(Color::Yellow)));
    let inner =
        super::render_themed_block(frame, area, block, Color::Yellow, super::BorderFxContext);

    // Layout: category tabs, list+detail, help
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // Category tabs
            Constraint::Min(0),    // Content
            Constraint::Length(1), // Help
        ])
        .split(inner);

    super::achievement_tabs::render_category_tabs(frame, chunks[0], achievements, ui_state);

    // Content area: stats view or list+detail
    if ui_state.selected_category == AchievementCategory::Stats {
        // Persist the renderer's clamped scroll: the input layer doesn't
        // know the viewport, so without this a held Down runs the offset
        // invisibly past the content and [Up] has to unwind the excess
        // before anything moves again.
        ui_state.selected_index = super::achievement_details::render_stats_view(
            frame,
            chunks[1],
            achievements,
            enhancement,
            ui_state.selected_index,
        );
    } else {
        let content_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(chunks[1]);

        super::achievement_list::render_achievement_list(
            frame,
            content_chunks[0],
            achievements,
            ui_state,
        );
        super::achievement_details::render_achievement_detail(
            frame,
            content_chunks[1],
            achievements,
            ui_state,
        );
    }

    let help = Paragraph::new("[</>] Category  [Up/Down] Select  [T] Titles  [Esc] Close")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(help, chunks[2]);
}

/// Render the achievement unlocked celebration modal.
pub fn render_achievement_unlocked_modal(
    frame: &mut Frame,
    area: Rect,
    achievements: &[AchievementId],
    _ctx: &super::responsive::LayoutContext,
) {
    if achievements.is_empty() {
        return;
    }

    const MAX_NAMES: usize = 12;
    let is_single = achievements.len() == 1;
    let modal_height = if is_single {
        9u16.min(area.height.saturating_sub(4))
    } else {
        // Two borders, count, points, spacer and keys, plus names and any overflow row.
        let list_rows = achievements.len().min(MAX_NAMES + 1);
        (6 + list_rows as u16).min(area.height.saturating_sub(4))
    };
    let modal_width = 50u16.min(area.width.saturating_sub(4));

    // Center the modal
    let x = area.x + (area.width.saturating_sub(modal_width)) / 2;
    let y = area.y + (area.height.saturating_sub(modal_height)) / 2;
    let modal_area = Rect::new(x, y, modal_width, modal_height);

    frame.render_widget(Clear, modal_area);

    let title = if is_single {
        " Achievement Unlocked! "
    } else {
        " Achievements Unlocked! "
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(Color::Yellow)));
    let inner = super::render_themed_block(
        frame,
        modal_area,
        block,
        Color::Yellow,
        super::BorderFxContext,
    );

    let mut lines = Vec::new();

    if is_single {
        lines.push(Line::from(""));
        // Single achievement: show icon, name, and description
        if let Some(def) = get_achievement_def(achievements[0]) {
            lines.push(Line::from(Span::styled(
                format!("{}  {}", def.icon, def.name),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                def.description,
                Style::default().fg(Color::White),
            )));
            lines.push(Line::from(Span::styled(
                format!("+{} pts", def.points),
                Style::default().fg(Color::Cyan),
            )));
        }
    } else {
        // Multiple achievements: show count and list
        lines.push(Line::from(Span::styled(
            format!("🏆  {} achievements!", achievements.len()),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
        let list_rows = usize::from(inner.height.saturating_sub(4));
        let shown = if achievements.len() > list_rows {
            list_rows.saturating_sub(1) // reserve a row for the remaining count
        } else {
            achievements.len().min(MAX_NAMES)
        };
        for id in achievements.iter().take(shown) {
            if let Some(def) = get_achievement_def(*id) {
                lines.push(Line::from(Span::styled(
                    format!("  {}  {}", def.icon, def.name),
                    Style::default().fg(Color::White),
                )));
            }
        }

        if achievements.len() > shown {
            lines.push(Line::from(Span::styled(
                format!("  ...and {} more", achievements.len() - shown),
                Style::default().fg(Color::DarkGray),
            )));
        }

        let total_pts: u32 = achievements
            .iter()
            .filter_map(|id| get_achievement_def(*id))
            .map(|def| def.points)
            .sum();
        lines.push(Line::from(Span::styled(
            format!("+{} pts", total_pts),
            Style::default().fg(Color::Cyan),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[Enter] Continue  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[A] Achievements", Style::default().fg(Color::Magenta)),
    ]));

    let para = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(para, inner);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_achievement_browser_state_navigation() {
        let mut state = AchievementBrowserState::new();

        // Initial state
        assert!(!state.showing);
        assert_eq!(state.selected_category, AchievementCategory::Combat);
        assert_eq!(state.selected_index, 0);

        // Open
        state.open();
        assert!(state.showing);
        assert_eq!(state.selected_index, 0);

        // Navigate categories
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Level);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Prestige);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Progression);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Challenges);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Exploration);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Deep);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Loom);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Stats);
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Combat);

        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Stats);
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Loom);
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Deep);
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Exploration);

        // Navigate items
        state.move_down(10);
        assert_eq!(state.selected_index, 1);
        state.move_up();
        assert_eq!(state.selected_index, 0);
        state.move_up();
        assert_eq!(state.selected_index, 0); // Can't go below 0

        // Close
        state.close();
        assert!(!state.showing);
    }

    #[test]
    fn test_stats_tab_navigation() {
        let mut state = AchievementBrowserState::new();

        // Navigate to Stats tab
        state.next_category(); // Level
        state.next_category(); // Prestige
        state.next_category(); // Progression
        state.next_category(); // Challenges
        state.next_category(); // Exploration
        state.next_category(); // Deep
        state.next_category(); // Loom
        state.next_category(); // Stats
        assert_eq!(state.selected_category, AchievementCategory::Stats);

        // Stats wraps to Combat
        state.next_category();
        assert_eq!(state.selected_category, AchievementCategory::Combat);

        // Backward from Combat goes to Stats
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Stats);

        // Backward from Stats goes to Loom
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Loom);

        // Backward from Loom goes to Deep
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Deep);

        // Backward from Deep goes to Exploration
        state.prev_category();
        assert_eq!(state.selected_category, AchievementCategory::Exploration);
    }
}

#[cfg(test)]
mod stats_scroll_clamp_tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    fn render_at(ui: &mut AchievementBrowserState, w: u16, h: u16) {
        let ach = Achievements::default();
        let enh = crate::enhancement::EnhancementProgress::default();
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| {
            let area = f.area();
            let ctx = crate::ui::responsive::LayoutContext::from_size(area.width, area.height);
            render_achievement_browser(f, area, &ach, ui, &enh, &ctx);
        })
        .unwrap();
    }

    /// Regression (reported 2026-07-14): on the Stats tab a held Down ran
    /// the scroll offset far past the content — the view stopped moving
    /// but [Up] had to unwind the invisible excess before anything
    /// scrolled back. The renderer now persists its clamped offset.
    #[test]
    fn stats_overscroll_is_clamped_back_by_the_renderer() {
        let mut ui = AchievementBrowserState::new();
        ui.selected_category = AchievementCategory::Stats;

        // Way past any real content height (the input layer allows 100).
        ui.selected_index = 100;
        render_at(&mut ui, 120, 30);
        let max_scroll = ui.selected_index;
        assert!(
            max_scroll < 100,
            "the renderer must clamp the persisted offset ({max_scroll})"
        );

        // One Up from the clamp must move immediately — that's the bug.
        ui.move_up();
        assert_eq!(ui.selected_index, max_scroll.saturating_sub(1));

        // The clamp is a fixed point: re-rendering doesn't drift it.
        ui.selected_index = max_scroll;
        render_at(&mut ui, 120, 30);
        assert_eq!(ui.selected_index, max_scroll);

        // On a terminal tall enough to show everything, no scroll at all.
        ui.selected_index = 100;
        render_at(&mut ui, 120, 200);
        assert_eq!(
            ui.selected_index, 0,
            "content that fits entirely on screen has nothing to scroll"
        );
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    /// The symbol in every cell of the browser, row by row.
    fn render_cells(
        ui: &mut AchievementBrowserState,
        ach: &Achievements,
        width: u16,
    ) -> Vec<Vec<String>> {
        let enh = crate::enhancement::EnhancementProgress::default();
        let mut t = Terminal::new(TestBackend::new(width, 20)).unwrap();
        t.draw(|f| {
            let area = f.area();
            let ctx = crate::ui::responsive::LayoutContext::from_size(area.width, area.height);
            render_achievement_browser(f, area, ach, ui, &enh, &ctx);
        })
        .unwrap();
        let buf = t.backend().buffer();
        (0..20u16)
            .map(|y| {
                (0..width)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect()
            })
            .collect()
    }

    /// The title carries the account's points, the categories sit directly
    /// under it, and the last row names the keys that do something.
    #[test]
    fn the_browser_shows_one_row_of_categories_under_the_title() {
        let mut ach = Achievements::default();
        ach.unlock(AchievementId::SlayerI, None);
        let score = ach.achievement_score();
        let max = format_number(Achievements::max_achievement_score() as u64);

        for width in [160, 120, 80] {
            let cells = render_cells(&mut AchievementBrowserState::new(), &ach, width);
            let rows: Vec<String> = cells.iter().map(|row| row.concat()).collect();
            let title = format!("Achievements ({score}/{max} pts");
            assert!(rows[0].contains(&title), "{:?}", rows[0]);
            assert!(rows[1].contains("Combat (1/"), "{:?}", rows[1]);
            let keys = "[</>] Category  [Up/Down] Select  [T] Titles  [Esc] Close";
            assert!(rows[18].contains(keys), "{:?}", rows[18]);
            assert!(rows.iter().all(|row| !row.contains("ACT")), "{rows:#?}");
        }
    }

    /// Every content row keeps the borders of the two panels in the same
    /// columns of the screen.
    #[test]
    fn the_list_and_detail_panels_stay_aligned() {
        let cells = render_cells(
            &mut AchievementBrowserState::new(),
            &Achievements::default(),
            120,
        );
        let borders = |row: &[String]| -> Vec<usize> {
            let columns = row.iter().enumerate();
            let borders = columns.filter(|(_, cell)| cell.as_str() == "\u{2502}");
            borders.map(|(x, _)| x).collect()
        };
        let corners = ["\u{250c}", "\u{2514}"];
        let body = cells[3..17]
            .iter()
            .filter(|row| !row.iter().any(|cell| corners.contains(&cell.as_str())));
        let expected = borders(&cells[4]);
        assert!(expected.len() >= 4, "{:?}", cells[4].concat());
        for row in body {
            assert_eq!(borders(row), expected, "{}", row.concat());
        }
    }
}
