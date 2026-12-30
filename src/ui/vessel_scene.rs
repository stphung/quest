//! The Vessel: the signal modal, the Vessel screen and the departure.
//!
//! Specified in `openspec/specs/vessel/spec.md`.

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::core::game_state::GameState;
use crate::loom::LoomState;
use crate::ui::responsive::LayoutContext;
use crate::utils::format::format_number;
use crate::vessel;
use crate::vessel::departure::Departure;

use super::scene_fx::{display_width, wrap_text};

/// The Vessel signal violet — matches the ticker whisper color.
pub(super) const VESSEL_VIOLET: Color = Color::Rgb(150, 120, 200);
pub(super) const VESSEL_VIOLET_DIM: Color = Color::Rgb(120, 90, 160);
pub(super) const GOLD: Color = Color::Rgb(255, 215, 0);

/// The message shown once, when the Zone 50 boss reveals the signal.
pub fn render_vessel_discovery_modal(frame: &mut Frame, area: Rect, _ctx: &LayoutContext) {
    let title = " \u{2726} A Signal From Beyond \u{2726} ";
    let inner = super::open_modal(frame, area, 58, 14, title, VESSEL_VIOLET);

    // A window too small for the whole message keeps its news and its keys.
    let mut lines = discovery_lines(inner.width, false);
    if lines.len() > usize::from(inner.height) {
        lines = discovery_lines(inner.width, true);
        let spare = inner.height.saturating_sub(lines.len() as u16);
        for _ in 0..spare / 2 {
            lines.insert(0, Line::from(""));
        }
    }
    let text = Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(text, inner);
}

fn discovery_lines(width: u16, compact: bool) -> Vec<Line<'static>> {
    let white = Style::default().fg(Color::White);
    let violet = Style::default().fg(VESSEL_VIOLET);
    let mut lines: Vec<Line> = Vec::new();

    if !compact {
        lines.push(Line::from(""));
    }
    let quiet = "The Origin Thread lies quiet.";
    prose(&mut lines, quiet, width, white.add_modifier(Modifier::BOLD));
    if !compact {
        lines.push(Line::from(""));
    }
    for sentence in [
        "In the silence, something answers \u{2014} a living branch",
        "of Yggdrasil, impossibly far away, is calling.",
    ] {
        prose(
            &mut lines,
            sentence,
            width,
            white.add_modifier(Modifier::ITALIC),
        );
    }
    lines.push(Line::from(""));
    if !compact {
        for sentence in [
            "The Loom resonates. It has always been answering.",
            "The 28 patterns were never only sustaining this world.",
        ] {
            prose(&mut lines, sentence, width, violet);
        }
        lines.push(Line::from(""));
    }
    lines.push(key_line(if compact {
        "[V] The Vessel  [Enter] Dismiss"
    } else {
        "Press [V] to behold the Vessel.  [Enter] to dismiss."
    }));
    lines
}

/// The departure: five full-screen scenes, moved on with Enter and left with
/// Esc. It covers the whole area, so nothing of the game beneath shows.
///
/// The time since `departure.beat_started_ms` on the UI clock drives each
/// scene's animation, which `vessel_departure_fx` draws.
pub fn render_departure(frame: &mut Frame, area: Rect, departure: &Departure) {
    frame.render_widget(Clear, area);
    let elapsed_ms = super::clock::now_millis().saturating_sub(departure.beat_started_ms);
    super::vessel_departure_fx::render(frame, area, departure.beat, elapsed_ms);
}

/// The Vessel screen opened with [V]: what the Vessel still waits for, and
/// the departure once it is ready.
pub fn render_vessel_overlay(
    frame: &mut Frame,
    area: Rect,
    state: &GameState,
    loom: &LoomState,
    _ctx: &LayoutContext,
) {
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(" \u{2726} The Vessel \u{2726} ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(VESSEL_VIOLET)));
    let inner =
        super::render_themed_block(frame, area, block, VESSEL_VIOLET, super::BorderFxContext);

    // The roomy screen has the ship and a line of story. A window too small
    // for it keeps every fact and every key.
    let mut lines = vessel_lines(state, loom, inner.width, false);
    if !fits(&lines, inner) {
        lines = vessel_lines(state, loom, inner.width, true);
    }
    let spare = inner.height.saturating_sub(lines.len() as u16);
    for _ in 0..spare / 2 {
        lines.insert(0, Line::from(""));
    }

    let text = Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(text, inner);
}

fn fits(lines: &[Line<'_>], inner: Rect) -> bool {
    lines.len() <= usize::from(inner.height)
        && lines.iter().all(|l| l.width() <= usize::from(inner.width))
}

fn vessel_lines(
    state: &GameState,
    loom: &LoomState,
    width: u16,
    compact: bool,
) -> Vec<Line<'static>> {
    let completed_patterns = loom.persistent.completed_pattern_count();
    let ready = vessel::can_launch(state, completed_patterns);
    let done = vessel::departure_done(state);
    let mut lines: Vec<Line> = Vec::new();

    if !compact {
        lines.push(Line::from(""));
        // Every row is as wide as the widest, so that centering the rows
        // keeps the drawing in one piece.
        let art = ship_art(ready || done);
        let art_width = art.iter().map(|row| display_width(row)).max().unwrap_or(0);
        for row in art {
            let pad = " ".repeat(art_width - display_width(row));
            lines.push(Line::from(Span::styled(
                format!("{row}{pad}"),
                Style::default().fg(VESSEL_VIOLET),
            )));
        }
        lines.push(Line::from(""));
    }

    if done {
        departed_lines(&mut lines, width);
    } else {
        waiting_lines(&mut lines, state, loom, completed_patterns, width, compact);
    }
    lines
}

fn ship_art(woven: bool) -> Vec<&'static str> {
    if woven {
        vec![
            "\u{00b7}   \u{00b7}       \u{00b7}     \u{00b7}",
            "   \u{2571}\u{2550}\u{2550}\u{2550}\u{2572}      \u{00b7}",
            "  \u{2571} \u{25c6}\u{25c6}\u{25c6} \u{2572}   \u{00b7}",
            " \u{2571}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2572}",
            "\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}",
            "    \u{2551}\u{2551}\u{2551}\u{2551}",
        ]
    } else {
        vec![
            "   \u{2571}\u{2550}\u{2550}\u{2550}\u{2572}",
            "  \u{2571} \u{25c6}\u{25c6}\u{25c6} \u{2572}   \u{2504} \u{2504} \u{2504}",
            " \u{2571}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2572}  (unwoven)",
            "\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}",
        ]
    }
}

/// Adds a sentence, wrapped so that no word is cut off and none touches the
/// border.
fn prose(lines: &mut Vec<Line<'static>>, text: &str, width: u16, style: Style) {
    for line in wrap_text(text, usize::from(width.saturating_sub(2))) {
        lines.push(Line::from(Span::styled(line, style)));
    }
}

/// The key that plays the departure, pulsing gold on the UI clock.
fn watch_line(text: &'static str) -> Line<'static> {
    let bright = super::clock::now_millis() % 1600 < 800;
    let style = if bright {
        Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Rgb(160, 130, 30))
    };
    Line::from(Span::styled(text, style))
}

fn key_line(text: &'static str) -> Line<'static> {
    Line::from(Span::styled(text, Style::default().fg(Color::DarkGray)))
}

/// The Vessel before its departure was watched: the four conditions, how far
/// the ranks are, and the departure once all four hold.
fn waiting_lines(
    lines: &mut Vec<Line<'static>>,
    state: &GameState,
    loom: &LoomState,
    completed_patterns: usize,
    width: u16,
    compact: bool,
) {
    let ready = vessel::can_launch(state, completed_patterns);
    let gray = Style::default().fg(Color::Gray);

    if !compact {
        prose(
            lines,
            "The Loom's woven fate strains toward the beacon.",
            width,
            gray,
        );
        let promise = if ready {
            "All four hold. The Vessel can leave this dying branch."
        } else {
            "When all four hold, the Vessel can leave this dying branch."
        };
        prose(lines, promise, width, gray);
        lines.push(Line::from(""));
    }

    let ascension = format!(
        "Ascension {}",
        crate::ui::stats_prestige::to_roman(state.ascension_level.max(1))
    );
    let ranks = format!(
        "P{} / {}",
        format_number(state.prestige_rank),
        format_number(vessel::LAUNCH_PR_COST)
    );
    let requirements = [
        (
            completed_patterns >= vessel::LAUNCH_REQUIRED_PATTERNS,
            "The Loom is complete",
            format!(
                "{completed_patterns} / {} Woven Patterns",
                vessel::LAUNCH_REQUIRED_PATTERNS
            ),
        ),
        (
            state.ascension_level >= vessel::LAUNCH_REQUIRED_ASCENSION,
            "The champion is ready",
            ascension,
        ),
        // The screen only opens after the signal, so Zone 50 is cleared.
        (
            true,
            "The Origin Thread has spoken",
            "Zone 50 conquered".to_string(),
        ),
        (
            state.prestige_rank >= vessel::LAUNCH_PR_COST,
            "The weave is strong enough",
            ranks,
        ),
    ];
    for (met, label, detail) in requirements {
        lines.push(if compact {
            requirement_line(met, &detail, "")
        } else {
            requirement_line(met, label, &detail)
        });
    }
    lines.push(Line::from(""));

    let bar_width = if compact {
        usize::from(width).saturating_sub(10).min(FULL_BAR_WIDTH)
    } else {
        FULL_BAR_WIDTH
    };
    lines.push(progress_bar_line(state.prestige_rank, bar_width));

    if ready {
        lines.push(Line::from(""));
        lines.push(watch_line("[Enter] Watch the departure"));
        prose(lines, NOTHING_IS_SPENT, width, gray);
        lines.push(key_line("[Esc] Not yet"));
    } else {
        if !compact {
            lines.push(Line::from(""));
        }
        lines.push(income_line(state, loom, compact));
        lines.push(Line::from(""));
        lines.push(key_line("[Esc] Return to the dying branch"));
    }
}

const NOTHING_IS_SPENT: &str = "Nothing is spent. Your hero stays here and plays on.";

/// The Vessel after its departure was watched.
fn departed_lines(lines: &mut Vec<Line<'static>>, width: u16) {
    let gold = Style::default().fg(GOLD);
    let gray = Style::default().fg(Color::Gray);

    prose(
        lines,
        "You have watched the Vessel leave this dying branch.",
        width,
        gold,
    );
    lines.push(Line::from(""));
    lines.push(watch_line("[Enter] Watch the departure again"));
    prose(lines, NOTHING_IS_SPENT, width, gray);
    lines.push(key_line("[Esc] Close"));
}

fn requirement_line(met: bool, label: &str, detail: &str) -> Line<'static> {
    let (mark, mark_color) = if met {
        ("\u{2713}", Color::Green)
    } else {
        ("\u{2717}", Color::Red)
    };
    Line::from(vec![
        Span::styled(format!("{mark} "), Style::default().fg(mark_color)),
        Span::styled(format!("{label}  "), Style::default().fg(Color::White)),
        Span::styled(
            detail.to_string(),
            Style::default().fg(if met { Color::DarkGray } else { GOLD }),
        ),
    ])
}

const FULL_BAR_WIDTH: usize = 46;

fn progress_bar_line(prestige_rank: u64, bar_width: usize) -> Line<'static> {
    let ratio = (prestige_rank as f64 / vessel::LAUNCH_PR_COST as f64).min(1.0);
    let filled = (ratio * bar_width as f64).round() as usize;
    let ready = prestige_rank >= vessel::LAUNCH_PR_COST;
    let bar_color = if ready { GOLD } else { VESSEL_VIOLET };
    let mut spans = vec![
        Span::styled("\u{2588}".repeat(filled), Style::default().fg(bar_color)),
        Span::styled(
            "\u{2591}".repeat(bar_width - filled),
            Style::default().fg(Color::Rgb(60, 50, 80)),
        ),
    ];
    spans.push(Span::styled(
        if ready {
            "  READY".to_string()
        } else {
            format!("  {}%", (ratio * 100.0) as u32)
        },
        Style::default().fg(bar_color).add_modifier(Modifier::BOLD),
    ));
    Line::from(spans)
}

fn income_line(state: &GameState, loom: &LoomState, compact: bool) -> Line<'static> {
    let wr_rate = loom
        .rate_trackers
        .get(&crate::loom::Resource::WovenReality)
        .map(|t| t.rate_per_hour())
        .unwrap_or(0.0);
    let pr_per_hour = crate::loom::wr_pr_paid_per_hour(wr_rate);
    let pr_per_day = pr_per_hour * 24;
    let remaining = vessel::LAUNCH_PR_COST.saturating_sub(state.prestige_rank);

    let text = if remaining == 0 {
        if compact {
            "The weave is ready.".to_string()
        } else {
            "The weave is ready. The beacon holds steady.".to_string()
        }
    } else if pr_per_day == 0 {
        format!(
            "{} PR remain \u{00b7} the Loom is quiet",
            format_number(remaining)
        )
    } else {
        let days = remaining.div_ceil(pr_per_day);
        let plural = if days == 1 { "" } else { "s" };
        if compact {
            format!(
                "~{} PR/day \u{00b7} ready in ~{days} day{plural}",
                format_number(pr_per_day)
            )
        } else {
            format!(
                "Income ~{} PR/day \u{00b7} the weave will be ready in ~{days} day{plural}",
                format_number(pr_per_day)
            )
        }
    };
    Line::from(Span::styled(text, Style::default().fg(VESSEL_VIOLET_DIM)))
}
