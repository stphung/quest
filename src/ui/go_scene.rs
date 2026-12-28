//! Go game UI rendering.

use super::game_common::{
    create_game_layout, render_forfeit_status_bar, render_game_over_banner,
    render_info_panel_frame, render_minigame_too_small, render_status_bar,
    render_thinking_status_bar, GameLayout, GameResultType, RewardTerms,
};
use crate::challenges::go::logic::{score_line, scoring_rules, short_scoring_rules};
use crate::challenges::go::{GoGame, GoMove, GoResult, Stone, BOARD_SIZE};
use crate::challenges::menu::DifficultyInfo;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

const BOARD_HEIGHT: u16 = BOARD_SIZE as u16;
const BOARD_WIDTH: u16 = (BOARD_SIZE * 3 - 2) as u16; // "●──" format
const INFO_WIDTH: u16 = 26;

/// The layout, with the info panel only where it covers neither the board nor
/// its own text.
fn go_layout(frame: &mut Frame, area: Rect, ctx: &super::responsive::LayoutContext) -> GameLayout {
    let room_for_panel = area.width >= BOARD_WIDTH + INFO_WIDTH + 2;
    let info_width = if room_for_panel { INFO_WIDTH } else { 0 };
    create_game_layout(frame, area, " Go ", Color::Green, 11, info_width, ctx)
}

/// The scoring rules, and the rest of the info panel where there is one.
fn render_rules(frame: &mut Frame, layout: &GameLayout, game: &GoGame) {
    if layout.info_panel.width > 0 {
        render_info_panel(frame, layout.info_panel, game);
        return;
    }
    // Without a panel, below the board, as many as fit.
    let content = layout.content;
    let below_board = board_top(content, false) + BOARD_HEIGHT;
    let rules = short_scoring_rules().map(|text| Line::from(text).fg(Color::Gray));
    frame.render_widget(
        Paragraph::new(rules.to_vec()).centered(),
        Rect {
            y: below_board,
            height: content.bottom().saturating_sub(below_board),
            ..content
        },
    );
}

/// The first row of the board. It leaves room below for the rules if they
/// have no panel.
fn board_top(content: Rect, has_panel: bool) -> u16 {
    let rules_height = if has_panel { 0 } else { 3 };
    content.y + content.height.saturating_sub(BOARD_HEIGHT + rules_height) / 2
}

/// Render the Go game scene.
pub fn render_go_scene(
    frame: &mut Frame,
    area: Rect,
    game: &GoGame,
    ctx: &super::responsive::LayoutContext,
    show_dismiss_hint: bool,
    terms: RewardTerms,
) {
    // Game over overlay
    if game.game_result.is_some() {
        render_go_game_over(frame, area, game, ctx, show_dismiss_hint, terms);
        return;
    }

    const MIN_WIDTH: u16 = 27;
    const MIN_HEIGHT: u16 = 14;
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_minigame_too_small(
            frame,
            area,
            "Go",
            MIN_WIDTH,
            MIN_HEIGHT,
            game.forfeit_pending,
        );
        return;
    }

    let layout = go_layout(frame, area, ctx);

    render_board(frame, &layout, game);
    render_status_bar_content(frame, layout.status_bar, game);
    render_rules(frame, &layout, game);
}

fn render_board(frame: &mut Frame, layout: &GameLayout, game: &GoGame) {
    let area = layout.content;
    let y_offset = board_top(area, layout.info_panel.width > 0);
    let x_offset = area.x + (area.width.saturating_sub(BOARD_WIDTH)) / 2;

    let human_color = Color::White;
    let ai_color = Color::LightRed;
    let cursor_color = Color::Yellow;
    let last_move_color = Color::Green;
    let grid_color = Color::DarkGray;

    for row in 0..BOARD_SIZE {
        let mut spans = Vec::new();
        for col in 0..BOARD_SIZE {
            let is_cursor = game.cursor == (row, col);
            let is_last_move = game.last_move == Some(GoMove::Place(row, col));
            let is_ko = game.ko_point == Some((row, col));

            // Determine the intersection character
            let (symbol, style) = match game.board[row][col] {
                Some(Stone::Black) => {
                    let base_style = Style::default()
                        .fg(human_color)
                        .add_modifier(Modifier::BOLD);
                    if is_cursor {
                        ("●", base_style.bg(Color::DarkGray))
                    } else if is_last_move {
                        ("●", base_style.fg(last_move_color))
                    } else {
                        ("●", base_style)
                    }
                }
                Some(Stone::White) => {
                    let base_style = Style::default().fg(ai_color).add_modifier(Modifier::BOLD);
                    if is_cursor {
                        ("○", base_style.bg(Color::DarkGray))
                    } else if is_last_move {
                        ("○", base_style.fg(last_move_color))
                    } else {
                        ("○", base_style)
                    }
                }
                None => {
                    if is_cursor {
                        (
                            "□",
                            Style::default()
                                .fg(cursor_color)
                                .add_modifier(Modifier::BOLD),
                        )
                    } else if is_ko {
                        ("×", Style::default().fg(Color::Red))
                    } else {
                        // Grid intersection
                        let ch = get_intersection_char(row, col);
                        (ch, Style::default().fg(grid_color))
                    }
                }
            };

            spans.push(Span::styled(symbol, style));

            // Add horizontal line between intersections
            if col < BOARD_SIZE - 1 {
                spans.push(Span::styled("──", Style::default().fg(grid_color)));
            }
        }

        let line = Paragraph::new(Line::from(spans));
        frame.render_widget(
            line,
            Rect::new(x_offset, y_offset + row as u16, BOARD_WIDTH, 1),
        );
    }
}

/// Get the appropriate intersection character based on position.
fn get_intersection_char(row: usize, col: usize) -> &'static str {
    let is_top = row == 0;
    let is_bottom = row == BOARD_SIZE - 1;
    let is_left = col == 0;
    let is_right = col == BOARD_SIZE - 1;

    match (is_top, is_bottom, is_left, is_right) {
        (true, _, true, _) => "┌",
        (true, _, _, true) => "┐",
        (_, true, true, _) => "└",
        (_, true, _, true) => "┘",
        (true, _, _, _) => "┬",
        (_, true, _, _) => "┴",
        (_, _, true, _) => "├",
        (_, _, _, true) => "┤",
        _ => "┼",
    }
}

fn render_status_bar_content(frame: &mut Frame, area: Rect, game: &GoGame) {
    if game.ai_thinking {
        render_thinking_status_bar(frame, area, "Opponent is thinking...");
        return;
    }

    if render_forfeit_status_bar(frame, area, game.forfeit_pending) {
        return;
    }

    // Show pass feedback when opponent passed
    let (status_text, status_color) =
        if game.last_move == Some(GoMove::Pass) && game.current_player == Stone::Black {
            ("Foe passed - [P] ends the game", Color::Yellow)
        } else {
            ("Your turn", Color::White)
        };

    render_status_bar(
        frame,
        area,
        status_text,
        status_color,
        &[
            ("[Arrows]", "Move"),
            ("[Enter]", "Place"),
            ("[P]", "Pass"),
            ("[Esc]", "Forfeit"),
        ],
    );
}

fn render_info_panel(frame: &mut Frame, area: Rect, game: &GoGame) {
    let inner = render_info_panel_frame(frame, area);

    let rule = |text: String| Line::from(Span::styled(text, Style::default().fg(Color::Gray)));

    let mut lines: Vec<Line> = vec![rule("Surround to capture".to_string())];
    lines.extend(scoring_rules().map(rule));
    lines.extend([
        Line::from(""),
        // Players
        Line::from(vec![
            Span::styled(
                "● ",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("You  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                "○ ",
                Style::default()
                    .fg(Color::LightRed)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Opponent", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(""),
        // Captures (split for clarity)
        Line::from(vec![Span::styled(
            "Captured:",
            Style::default().fg(Color::DarkGray),
        )]),
        Line::from(vec![
            Span::styled(" You: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", game.captured_by_black),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::styled(" Foe: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", game.captured_by_white),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        // Difficulty
        Line::from(vec![Span::styled(
            game.difficulty.name(),
            Style::default().fg(Color::Cyan),
        )]),
    ]);

    // Show pass indicator when opponent passed
    if game.last_move == Some(GoMove::Pass) && game.current_player == Stone::Black {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            ">> Foe passed! <<",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
    }

    let para = Paragraph::new(lines);
    frame.render_widget(para, inner);
}

fn render_go_game_over(
    frame: &mut Frame,
    area: Rect,
    game: &GoGame,
    ctx: &super::responsive::LayoutContext,
    show_dismiss_hint: bool,
    terms: RewardTerms,
) {
    // First render the board showing final territory
    let layout = go_layout(frame, area, ctx);

    // Render board and info panel (territory will be visible)
    render_board(frame, &layout, game);
    render_rules(frame, &layout, game);

    let result = game.game_result.as_ref().unwrap();

    // Get final scores for message (human=Black, AI=White)
    let score_msg = score_line(&game.board);

    let (result_type, title, message) = match result {
        GoResult::Win => (GameResultType::Win, "VICTORY!", score_msg),
        GoResult::Loss if game.forfeit_pending => (
            GameResultType::Forfeit,
            "FORFEIT",
            "You conceded the game".to_string(),
        ),
        GoResult::Loss => (GameResultType::Loss, "DEFEAT", score_msg),
        GoResult::Draw => (GameResultType::Draw, "DRAW", score_msg),
    };

    let reward = match result {
        GoResult::Win => terms
            .describe(game.difficulty.reward())
            .replace("Win: ", ""),
        _ => String::new(),
    };

    // Render banner at bottom of content area
    render_game_over_banner(
        frame,
        layout.content,
        result_type,
        title,
        &message,
        &reward,
        show_dismiss_hint,
    );
}
