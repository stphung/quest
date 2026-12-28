//! Shared UI components for minigames.

use crate::core::constants::MAX_OFFLINE_SECONDS;
use crate::core::game_logic::OfflineReport;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub use crate::challenges::menu::RewardTerms;

use super::responsive::{LayoutContext, SizeTier};

/// Layout areas returned by `create_game_layout`.
pub struct GameLayout {
    /// Main content area (board/grid) - top left, inside outer border
    pub content: Rect,
    /// Status bar area (2 lines), spanning both columns when controls need the space.
    pub status_bar: Rect,
    /// Info panel area - right side, with its own border
    pub info_panel: Rect,
}

/// Create a standardized game layout with outer border.
///
/// Layout structure (matches Morris/Chess pattern):
/// ```text
/// ┌─ Title ─────────────────────────┬─ Info ──────┐
/// │                                 │             │
/// │   [content area]                │  [info]     │
/// │                                 │             │
/// │ [status bar - 2 lines]          │             │
/// └─────────────────────────────────┴─────────────┘
/// ```
///
/// # Arguments
/// * `frame` - The frame to render to
/// * `area` - The full area to use
/// * `title` - Title for the outer border (e.g., " Gomoku ")
/// * `border_color` - Color for the outer border
/// * `content_min_height` - Minimum height for the content area
/// * `info_panel_width` - Width of the info panel where it is shown; it is hidden
///   when the width tier is below L
///
/// # Returns
/// A `GameLayout` struct containing the areas for content, status bar, and info panel.
pub fn create_game_layout(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    border_color: Color,
    content_min_height: u16,
    info_panel_width: u16,
    ctx: &LayoutContext,
) -> GameLayout {
    frame.render_widget(Clear, area);

    // Outer border around entire game area
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(border_color)));
    let inner =
        super::render_themed_block(frame, area, block, border_color, super::BorderFxContext);

    // Hide info panel when width tier is below L to give the board full width
    let effective_info_width = if ctx.width_tier >= SizeTier::L {
        info_panel_width
    } else {
        0
    };

    // Horizontal split: content area (left) | info panel (right)
    let h_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(20),
            Constraint::Length(effective_info_width),
        ])
        .split(inner);

    // Left side: content (top) + status bar (bottom 2 lines)
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(content_min_height), Constraint::Length(2)])
        .split(h_chunks[0]);

    let mut status_bar = v_chunks[1];
    let mut info_panel = h_chunks[1];
    // The hint for building a wall in Containment needs 59 columns. On
    // narrower boards give controls the two rows below both panels.
    if status_bar.width < 59 {
        status_bar.width = inner.width;
        info_panel.height = v_chunks[0].height;
    }
    GameLayout {
        content: v_chunks[0],
        status_bar,
        info_panel,
    }
}

/// Render the "Press Space to Start" prompt centered on the play field.
pub fn render_start_prompt(frame: &mut Frame, area: Rect) {
    render_start_prompt_on_row(frame, area, area.y + area.height / 2);
}

/// [`render_start_prompt`] on row `y`, for games with something to see in the middle.
pub fn render_start_prompt_on_row(frame: &mut Frame, area: Rect, y: u16) {
    if area.height < 5 || area.width < 20 {
        return;
    }

    let prompt = "[ Press Space to Start ]";
    let x = area.x + area.width.saturating_sub(prompt.len() as u16) / 2;

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            prompt,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ))),
        Rect::new(x, y, prompt.len() as u16, 1),
    );
}

/// Render a standardized status bar (2 lines: status message + controls).
///
/// # Arguments
/// * `frame` - The frame to render to
/// * `area` - A 2-line area at the bottom of the game panel
/// * `status_text` - The status message to display (line 1)
/// * `status_color` - Color for the status message
/// * `controls` - Slice of (key, action) pairs, e.g., `[("[Enter]", "Select"), ("[Esc]", "Quit")]`
pub fn render_status_bar(
    frame: &mut Frame,
    area: Rect,
    status_text: &str,
    status_color: Color,
    controls: &[(&str, &str)],
) {
    if area.height < 1 {
        return;
    }

    // Line 1: Status message (centered)
    let status = Paragraph::new(status_text)
        .style(Style::default().fg(status_color))
        .alignment(Alignment::Center);
    frame.render_widget(status, Rect { height: 1, ..area });

    // Line 2: Controls (centered)
    if area.height >= 2 && !controls.is_empty() {
        let mut spans = Vec::new();
        for (i, (key, action)) in controls.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled("  ", Style::default()));
            }
            spans.push(Span::styled(*key, Style::default().fg(Color::White)));
            spans.push(Span::styled(
                format!(" {}", action),
                Style::default().fg(Color::DarkGray),
            ));
        }

        let controls_line = Paragraph::new(Line::from(spans)).alignment(Alignment::Center);
        frame.render_widget(
            controls_line,
            Rect {
                y: area.y + 1,
                height: 1,
                ..area
            },
        );
    }
}

/// Render a standardized status bar with a spinner for AI thinking state.
///
/// Uses a braille spinner animation (100ms per frame).
pub fn render_thinking_status_bar(frame: &mut Frame, area: Rect, message: &str) {
    const SPINNER: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let millis = super::clock::now_millis();
    let frame_idx = ((millis / 100) % 10) as usize;
    let spinner = SPINNER[frame_idx];

    let status_text = format!("{} {}", spinner, message);
    render_status_bar(frame, area, &status_text, Color::Yellow, &[]);
}

/// Game result type for the shared overlay.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameResultType {
    Win,
    Loss,
    Draw,
    Forfeit,
}

impl GameResultType {
    /// Get the color for this result type.
    pub fn color(self) -> Color {
        match self {
            GameResultType::Win => Color::Green,
            GameResultType::Loss => Color::Red,
            GameResultType::Draw => Color::Yellow,
            GameResultType::Forfeit => Color::Gray,
        }
    }
}

/// Render a full-screen game over overlay (Chess/Morris style).
///
/// Fills the entire area with a bordered overlay containing:
/// - Title (bold, colored by result)
/// - Message describing the outcome
/// - Reward text
/// - "[Press any key]"
pub fn render_game_over_overlay(
    frame: &mut Frame,
    area: Rect,
    result_type: GameResultType,
    title: &str,
    message: &str,
    reward: &str,
    show_dismiss_hint: bool,
) {
    frame.render_widget(Clear, area);

    let title_color = result_type.color();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(title_color)));
    let inner = super::render_themed_block(frame, area, block, title_color, super::BorderFxContext);

    let content_height: u16 = 7;
    let y_offset = inner.y + (inner.height.saturating_sub(content_height)) / 2;

    let mut lines = vec![
        Line::from(Span::styled(
            title,
            Style::default()
                .fg(title_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(message, Style::default().fg(Color::White))),
        Line::from(""),
        Line::from(Span::styled(reward, Style::default().fg(Color::Cyan))),
        Line::from(""),
    ];

    if show_dismiss_hint {
        lines.push(Line::from(Span::styled(
            "[Press any key]",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        lines.push(Line::from(""));
    }

    let text = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(
        text,
        Rect::new(inner.x, y_offset, inner.width, content_height),
    );
}

/// Render a compact game-over banner at the bottom of an area.
///
/// Unlike `render_game_over_overlay`, this does NOT clear the area,
/// allowing the board to remain visible behind it. The banner is 5 lines tall
/// and appears at the bottom of the given area.
///
/// # Arguments
/// * `frame` - The frame to render to
/// * `area` - The area where the banner should appear (banner at bottom)
/// * `result_type` - Win/Loss/Draw/Forfeit for coloring
/// * `title` - Main result text (e.g., "VICTORY!" or "DEFEAT")
/// * `message` - Explanation of how the game ended
/// * `reward` - Reward text (empty string if no reward)
pub fn render_game_over_banner(
    frame: &mut Frame,
    area: Rect,
    result_type: GameResultType,
    title: &str,
    message: &str,
    reward: &str,
    show_dismiss_hint: bool,
) {
    let banner_height: u16 = if reward.is_empty() { 4 } else { 5 };
    let banner_y = area.y + area.height.saturating_sub(banner_height);

    let banner_area = Rect {
        x: area.x,
        y: banner_y,
        width: area.width,
        height: banner_height,
    };

    // Clear just the banner area
    frame.render_widget(Clear, banner_area);

    let title_color = result_type.color();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(title_color)));
    let inner = super::render_themed_block(
        frame,
        banner_area,
        block,
        title_color,
        super::BorderFxContext,
    );

    let mut lines = vec![Line::from(vec![
        Span::styled(
            title,
            Style::default()
                .fg(title_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" - "),
        Span::styled(message, Style::default().fg(Color::White)),
    ])];

    if !reward.is_empty() {
        lines.push(Line::from(Span::styled(
            reward,
            Style::default().fg(Color::Cyan),
        )));
    }

    if show_dismiss_hint {
        lines.push(Line::from(Span::styled(
            "[Press any key]",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        lines.push(Line::from(""));
    }

    let text = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(text, inner);
}

/// Render an info panel frame with standard " Info " title and DarkGray border.
///
/// Returns the inner Rect for content rendering.
pub fn render_info_panel_frame(frame: &mut Frame, area: Rect) -> Rect {
    let block = Block::default()
        .title(" Info ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(Color::DarkGray)));
    super::render_themed_block(frame, area, block, Color::DarkGray, super::BorderFxContext)
}

/// Render the "Welcome Back" overlay for offline progression.
pub fn render_offline_welcome(
    frame: &mut Frame,
    area: Rect,
    report: &OfflineReport,
    _ctx: &super::responsive::LayoutContext,
) {
    // Centered modal box
    let modal_width = 44u16;
    let has_levels = report.level_before < report.level_after;
    let has_power_cores = report.power_core_pr > 0;
    let has_bonus = report.haven_bonus_percent > 0.0;
    let modal_height =
        9 + u16::from(has_bonus) + u16::from(has_levels) + u16::from(has_power_cores);
    let x = area.x + (area.width.saturating_sub(modal_width)) / 2;
    let y = area.y + (area.height.saturating_sub(modal_height)) / 2;
    let modal_area = Rect::new(x, y, modal_width, modal_height);

    frame.render_widget(Clear, modal_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(
            Style::default()
                .fg(super::themed_border_color(Color::Yellow))
                .add_modifier(Modifier::BOLD),
        )
        .title(" Your quest continues... ");
    let inner = super::render_themed_block(
        frame,
        modal_area,
        block,
        Color::Yellow,
        super::BorderFxContext,
    );

    // Format time away
    let hours = report.elapsed_seconds / 3600;
    let minutes = (report.elapsed_seconds % 3600) / 60;
    let away_str = if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    };

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("  Away for: {}", away_str),
            Style::default().fg(Color::White),
        )),
        if report.elapsed_seconds > MAX_OFFLINE_SECONDS {
            Line::styled(
                format!("Offline XP capped at {} days", MAX_OFFLINE_SECONDS / 86_400),
                Style::default().fg(Color::Yellow),
            )
        } else {
            Line::default()
        },
        Line::from(Span::styled(
            format!(
                "  ⚔️  XP Gained:  {:>10}",
                format_number_short(report.xp_gained)
            ),
            Style::default().fg(Color::Cyan),
        )),
    ];

    if has_bonus {
        lines.push(Line::from(Span::styled(
            format!("  Offline XP bonus: +{:.0}%", report.haven_bonus_percent),
            Style::default().fg(Color::DarkGray),
        )));
    }

    if report.level_before < report.level_after {
        lines.push(Line::from(Span::styled(
            format!(
                "  📈 Levels:      {:>10}",
                format!(
                    "+{} ({} → {})",
                    report.level_after - report.level_before,
                    report.level_before,
                    report.level_after
                )
            ),
            Style::default().fg(Color::Green),
        )));
    }

    if report.power_core_pr > 0 {
        lines.push(Line::from(Span::styled(
            format!(
                "  \u{25c6}  Power Cores: {:>10}",
                format!("+{} PR", report.power_core_pr)
            ),
            Style::default().fg(Color::Rgb(255, 191, 0)),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Press any key to continue",
        Style::default().fg(Color::DarkGray),
    )));

    let text = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(text, inner);
}

/// Format a number with abbreviated suffixes (K, M, B, T, Q).
pub fn format_number_short(n: u64) -> String {
    // (threshold, divisor, suffix)
    const TIERS: &[(u64, f64, &str)] = &[
        (1_000_000_000_000_000, 1e15, "Q"),
        (1_000_000_000_000, 1e12, "T"),
        (1_000_000_000, 1e9, "B"),
        (1_000_000, 1e6, "M"),
        (10_000, 1e3, "K"),
    ];

    for &(threshold, divisor, suffix) in TIERS {
        if n >= threshold {
            return format!("{:.1}{}", n as f64 / divisor, suffix);
        }
    }
    n.to_string()
}

/// Forfeit confirmation status text.
pub const FORFEIT_STATUS_TEXT: &str = "Forfeit game?";

/// Forfeit confirmation status color.
pub const FORFEIT_STATUS_COLOR: Color = Color::Red;

/// Forfeit confirmation controls.
pub const FORFEIT_CONTROLS: &[(&str, &str)] = &[("[Esc]", "Confirm"), ("[Any]", "Cancel")];

/// Render the forfeit confirmation status bar.
///
/// Call this when `forfeit_pending` is true. Returns `true` if rendered.
/// Use this at the start of your status bar function for consistent forfeit UI.
///
/// # Example
/// ```text
/// fn render_status_bar_content(frame: &mut Frame, area: Rect, game: &MyGame) {
///     if render_forfeit_status_bar(frame, area, game.forfeit_pending) {
///         return;
///     }
///     // ... normal status bar logic
/// }
/// ```
pub fn render_forfeit_status_bar(frame: &mut Frame, area: Rect, forfeit_pending: bool) -> bool {
    if !forfeit_pending {
        return false;
    }
    render_status_bar(
        frame,
        area,
        FORFEIT_STATUS_TEXT,
        FORFEIT_STATUS_COLOR,
        FORFEIT_CONTROLS,
    );
    true
}

/// Render a "terminal too small" message for a minigame that cannot fit.
///
/// Shows the game name, required vs actual dimensions, and a forfeit hint.
pub fn render_minigame_too_small(
    frame: &mut Frame,
    area: Rect,
    game_name: &str,
    min_width: u16,
    min_height: u16,
    forfeit_pending: bool,
) {
    frame.render_widget(Clear, area);
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("{} in progress", game_name),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Terminal too small to display board.",
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            format!(
                "Need: {}x{}   Have: {}x{}",
                min_width, min_height, area.width, area.height
            ),
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Please resize your terminal.",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(Span::styled(
            if forfeit_pending {
                "Forfeit game? [Esc] Confirm  [Any] Cancel"
            } else {
                "[Esc] Forfeit"
            },
            Style::default().fg(Color::DarkGray),
        )),
    ];
    let text = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(text, area);
}
