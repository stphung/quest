//! The Crossing — Act 2's main screen (spec 2).
//!
//! Left: the living chart (route graph on a virtual canvas, viewport
//! following the Vessel, the Tree on the horizon). Right: the Vessel panel
//! (two gauges, trim, phase) and whichever surface is open (junction cards,
//! trim panel, rumor ledger). Everything renders read-only from
//! `VoyageState` + `VoyageUiState`; animation time comes from `ui::clock`.

use crate::vessel::junction::{current_junction_cards, RoadCard};
use crate::vessel::route::{self, WaypointId};
use crate::vessel::scenes::with_commas;
use crate::vessel::voyage::{
    RumorOffer, SceneState, Trim, VoyagePhase, VoyageState, DRIFT_RECOVERY_HOURS, MINUTES_PER_DAY,
    RUMOR_PRICE,
};
use crate::vessel::{SceneModal, VoyageUiState, VoyageView};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap},
    Frame,
};

use super::responsive::{LayoutContext, SizeTier};
use super::vessel_scene::VESSEL_VIOLET;

const VIOLET_DIM: Color = Color::Rgb(120, 90, 160);
const SEA_DIM: Color = Color::Rgb(70, 80, 110);
const GOLD: Color = Color::Rgb(255, 215, 0);
/// A port whose lights have gone out — the old world dimming behind the
/// Vessel as the era wears on (spec 9). Colder and darker than anything the
/// living chart uses, so a snuffed harbor reads at a glance.
const DARK_PORT: Color = Color::Rgb(56, 58, 78);
/// A road running into the dark: fainter still than the unknown sea.
const DARK_ROAD: Color = Color::Rgb(44, 48, 66);
/// The glyph for a port gone dark: a lantern put out.
const DARK_GLYPH: char = '\u{2298}'; // ⊘

/// Entry point: the whole Act 2 frame.
pub fn render_voyage(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    ui: &VoyageUiState,
    ctx: &LayoutContext,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    frame.render_widget(Clear, area);

    if voyage.intro_pending {
        render_intro(frame, area);
        return;
    }

    // The harbor's rooms (arrived only) take the whole frame at any tier.
    match ui.view {
        VoyageView::Manifest { scroll } => render_manifest(frame, area, voyage, scroll),
        VoyageView::Keepsake { x, y } => render_keepsake_chart(frame, area, voyage, x, y),
        VoyageView::Record { scroll } => render_record(frame, area, voyage, colony, scroll),
        VoyageView::Reckoning { scroll } => {
            render_reckoning(frame, area, colony, voyage.colony_lost, scroll)
        }
        VoyageView::Dock { confirm_pending } => {
            render_dock(frame, area, voyage, colony, confirm_pending)
        }
        _ => match ctx.tier {
            SizeTier::XL | SizeTier::L => render_full(frame, area, voyage, ui, colony),
            // Small tiers have no side column: an open panel takes the
            // whole frame (the harbor rooms' pattern), otherwise the strip.
            // Without this, a 60×24 player charts courses blind — the view
            // state advances but only the strip ever renders.
            _ => match ui.view {
                VoyageView::Junction { selected } => {
                    render_junction_panel(frame, area, voyage, selected)
                }
                VoyageView::Trim { selected } => render_trim_panel(frame, area, voyage, selected),
                VoyageView::Rumors { scroll } => render_rumor_panel(frame, area, voyage, scroll),
                VoyageView::Souls { selected } => render_souls_panel(frame, area, voyage, selected),
                VoyageView::Watch { selected } => render_watch_panel(frame, area, voyage, selected),
                VoyageView::Farewell { selected } => {
                    render_farewell_panel(frame, area, voyage, selected)
                }
                _ => render_strip(frame, area, voyage, ui, colony),
            },
        },
    }

    let scene_waiting = matches!(
        voyage.phase,
        VoyagePhase::HoldingStation {
            scene_state: SceneState::Waiting,
            ..
        }
    );
    if let Some(play) = &voyage.pages.scene {
        render_scene_play(frame, area, play);
    } else if let Some(modal) = &voyage.pages.message {
        render_scene_modal(frame, area, modal);
    } else if !scene_waiting && !matches!(ui.view, VoyageView::Farewell { .. }) {
        // Doors wait their turn: the arrival scene reads first.
        if let Some(asking) = voyage.pending_ask {
            render_ask_modal(frame, area, voyage, asking);
        } else if let Some(pair) = voyage.pending_refit_pair() {
            render_refit_modal(frame, area, pair, voyage.hull_wear);
        }
    }
}

// ── Pages that have to fit ──────────────────────────────────────────────────

/// Panels narrower than this get shorter wording. The smallest terminal leaves 38
/// columns within the border, and the side column of the large layouts 40.
const NARROW: u16 = 40;

/// What to show of a page that is too long for the terminal.
enum Show {
    /// The rows from this one on. The player scrolls.
    From(u16),
    /// The part with these lines, such as the selected entry of a list.
    Lines(std::ops::Range<usize>),
}

/// How many rows the lines take when they are wrapped to `width`.
fn wrapped_height(lines: &[Line<'static>], width: u16) -> u16 {
    // Let ratatui wrap them, so that the count is never off.
    let rows = |line: &Line<'static>| {
        let most = (line.width() as u16 / width.max(1) + 1) * 2;
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, most));
        let area = buffer.area;
        Paragraph::new(line.clone())
            .wrap(Wrap { trim: false })
            .render(area, &mut buffer);
        let is_used = |y: &u16| (0..width).any(|x| buffer[(x, *y)].symbol() != " ");
        (0..most).rev().find(is_used).map_or(1, |y| y + 1)
    };
    lines.iter().map(rows).sum()
}

/// What stands between two key hints on a line.
const HINT_GAP: &str = "  \u{00b7}  ";

/// Break lines of key hints that are wider than `width`, but only between two
/// hints, so that no key is parted from its label.
fn wrap_hints(keys: Vec<Line<'static>>, width: u16) -> Vec<Line<'static>> {
    let mut wrapped = Vec::new();
    for line in keys {
        let [hints] = line.spans.as_slice() else {
            wrapped.push(line);
            continue;
        };
        let mut row = String::new();
        for hint in hints.content.split(HINT_GAP) {
            let longer = format!("{row}{HINT_GAP}{hint}");
            if row.is_empty() {
                row = hint.to_string();
            } else if Line::raw(longer.as_str()).width() <= width as usize {
                row = longer;
            } else {
                wrapped.push(Line::from(Span::styled(row, hints.style)));
                row = hint.to_string();
            }
        }
        wrapped.push(Line::from(Span::styled(row, hints.style)));
    }
    wrapped
}

/// Draw a page into `inner`, the space within a border: the text, and below it
/// the keys.
///
/// If a list or a message is too long, its blank lines go first. If that is not
/// enough, the keys stay at the bottom, the text above them shows the part that
/// `show` asks for, and arrows on the border say where there is more.
fn render_page(
    frame: &mut Frame,
    inner: Rect,
    mut text: Vec<Line<'static>>,
    keys: Vec<Line<'static>>,
    show: Show,
    alignment: Alignment,
) {
    let page = |lines: Vec<Line<'static>>| {
        Paragraph::new(lines)
            .alignment(alignment)
            .wrap(Wrap { trim: false })
    };
    let keys = wrap_hints(keys, inner.width);
    let height = |lines: &[Line<'static>]| wrapped_height(lines, inner.width);
    let room = inner.height.saturating_sub(height(&keys));

    let from = match show {
        Show::From(row) => row,
        Show::Lines(mut lines) => {
            while height(&text) > room {
                let Some(blank) = text.iter().position(|line| line.width() == 0) else {
                    break;
                };
                text.remove(blank);
                lines.start -= usize::from(blank < lines.start);
                lines.end -= usize::from(blank < lines.end);
            }
            // Its first row, if there is no room for all of it.
            let end = height(&text[..lines.end]);
            end.saturating_sub(room).min(height(&text[..lines.start]))
        }
    };
    let total = height(&text);
    if total <= room {
        text.extend(keys);
        frame.render_widget(page(text), inner);
        return;
    }

    let from = from.min(total - room);
    let text_area = Rect {
        height: room,
        ..inner
    };
    let keys_area = Rect {
        y: inner.y + room,
        height: inner.height - room,
        ..inner
    };
    frame.render_widget(page(text).scroll((from, 0)), text_area);
    frame.render_widget(page(keys), keys_area);
    let mut arrow = |symbol: &'static str, y: u16| {
        if let Some(cell) = frame.buffer_mut().cell_mut((inner.right(), y)) {
            cell.set_symbol(symbol).set_fg(Color::White);
        }
    };
    if from > 0 {
        arrow("\u{25b2}", text_area.y);
    }
    if from + room < total {
        arrow("\u{25bc}", keys_area.y.saturating_sub(1));
    }
}

/// Draw a window over the middle of the screen. It grows with its text, up to
/// the whole screen. A title too long for the border is the first text inside.
#[allow(clippy::too_many_arguments)]
fn render_window(
    frame: &mut Frame,
    area: Rect,
    title: String,
    max_width: u16,
    min_height: u16,
    mut text: Vec<Line<'static>>,
    keys: Vec<Line<'static>>,
) {
    let width = area.width.min(max_width);
    let inner_width = width.saturating_sub(2);
    let mut border_title = Line::from(format!(" {title} "));
    if border_title.width() > inner_width as usize {
        border_title = Line::default();
        text.insert(0, Line::styled(title, Style::default().fg(GOLD)));
    }
    let keys = wrap_hints(keys, inner_width);
    let needed = wrapped_height(&text, inner_width) + wrapped_height(&keys, inner_width) + 2;
    let height = needed.max(min_height).min(area.height);
    let x = area.x + (area.width - width) / 2;
    let y = area.y + (area.height - height) / 2;
    let rect = Rect::new(x, y, width, height);
    frame.render_widget(Clear, rect);

    let block = Block::default()
        .title(border_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    render_page(
        frame,
        inner,
        text,
        keys,
        Show::Lines(0..0),
        Alignment::Center,
    );
}

// ── Scene playback (spec 4: beats, one page at a time) ─────────────────────

fn render_scene_play(frame: &mut Frame, area: Rect, play: &crate::vessel::ScenePlay) {
    let total = play.playback.paragraphs.len();
    let index = play.index.min(total.saturating_sub(1));
    let last_page = index + 1 >= total;

    let mut lines = vec![Line::from("")];
    lines.push(Line::from(Span::styled(
        play.playback.paragraphs[index].clone(),
        Style::default().fg(Color::White),
    )));
    lines.push(Line::from(""));
    if last_page && !play.playback.payout_note.is_empty() {
        lines.push(Line::from(Span::styled(
            play.playback.payout_note.clone(),
            Style::default().fg(VIOLET_DIM),
        )));
        lines.push(Line::from(""));
    }
    let progress: String = (0..total)
        .map(|i| if i == index { '\u{25cf}' } else { '\u{00b7}' })
        .collect();
    let keys = vec![Line::from(Span::styled(
        format!(
            "{progress}   {}",
            if last_page {
                "[Enter] Close"
            } else {
                "[Enter] More"
            }
        ),
        Style::default().fg(Color::DarkGray),
    ))];
    // As tall as the terminal allows, up to 16 rows, so that the pages of a
    // scene don't jump.
    let title = play.playback.title.clone();
    render_window(frame, area, title, 76, 16, lines, keys);
}

// ── The yard's refit door ───────────────────────────────────────────────────

fn render_refit_modal(
    frame: &mut Frame,
    area: Rect,
    pair: crate::vessel::refits::RefitPair,
    wear: u8,
) {
    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "One refit, while she's in the slip. The other never fits her.",
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[A] ", Style::default().fg(GOLD)),
            Span::styled(
                pair.a.display_name().to_string(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" \u{2014} {}", pair.a.blurb()),
                Style::default().fg(Color::Gray),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("[B] ", Style::default().fg(GOLD)),
            Span::styled(
                pair.b.display_name().to_string(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" \u{2014} {}", pair.b.blurb()),
                Style::default().fg(Color::Gray),
            ),
        ]),
        Line::from(""),
    ];
    let keys = vec![Line::from(Span::styled(
        "Permanent. The doors close behind the choice.",
        Style::default().fg(Color::DarkGray),
    ))];
    // The third door (spec 8): a scarred hull can be mended instead —
    // and that yard's refits go unbuilt forever.
    if wear > 0 {
        lines.push(Line::from(vec![
            Span::styled("[M] ", Style::default().fg(GOLD)),
            Span::styled(
                "Mend her",
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    " \u{2014} plane away {wear} scar{}; both refits stay on the shelf",
                    if wear == 1 { "" } else { "s" }
                ),
                Style::default().fg(Color::Gray),
            ),
        ]));
        lines.push(Line::from(""));
    }
    let title = "\u{2692} The yard makes an offer".to_string();
    render_window(frame, area, title, 66, 12, lines, keys);
}

// ── Intro (placeholder for the 5-beat transition, spec 4) ──────────────────

fn render_intro(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(" \u{2726} The Crossing \u{2726} ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();
    for _ in 0..inner.height.saturating_sub(12) / 2 {
        lines.push(Line::from(""));
    }
    for text in [
        "The Loom stills. A quarter million lives of glory, spent as fuel.",
        "",
        "The hull that was your fate lifts from the world that made it.",
        "",
        "Below: everything you were. Ahead: a living branch of Yggdrasil,",
        "and the long dark between.",
        "",
        "Three souls stand at the rail and do not look back.",
    ] {
        lines.push(Line::from(Span::styled(
            text,
            Style::default().fg(VESSEL_VIOLET),
        )));
    }
    lines.push(Line::from(""));
    let keys = vec![Line::from(Span::styled(
        "[Enter] Cast off",
        Style::default().fg(GOLD),
    ))];
    let all = Show::Lines(0..0);
    render_page(frame, inner, lines, keys, all, Alignment::Center);
}

// ── Full layout (XL/L) ──────────────────────────────────────────────────────

fn render_full(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    ui: &VoyageUiState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(50), Constraint::Length(42)])
        .split(area);

    render_chart_panel(frame, cols[0], voyage, colony);

    match ui.view {
        VoyageView::Junction { selected } => {
            render_junction_panel(frame, cols[1], voyage, selected)
        }
        VoyageView::Trim { selected } => render_trim_panel(frame, cols[1], voyage, selected),
        VoyageView::Rumors { scroll } => render_rumor_panel(frame, cols[1], voyage, scroll),
        VoyageView::Souls { selected } => render_souls_panel(frame, cols[1], voyage, selected),
        VoyageView::Watch { selected } => render_watch_panel(frame, cols[1], voyage, selected),
        VoyageView::Farewell { selected } => {
            render_farewell_panel(frame, cols[1], voyage, selected)
        }
        VoyageView::Chart => render_vessel_panel(frame, cols[1], voyage, colony),
        // Full-frame rooms are intercepted in `render_voyage`.
        VoyageView::Manifest { .. }
        | VoyageView::Keepsake { .. }
        | VoyageView::Record { .. }
        | VoyageView::Reckoning { .. }
        | VoyageView::Dock { .. } => render_vessel_panel(frame, cols[1], voyage, colony),
    }
}

// ── The chart ───────────────────────────────────────────────────────────────

fn render_chart_panel(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    // Ports the old world has already lost (spec 9): the dark rolls outward
    // from home as the era wears on. The set only ever grows, one crossing
    // to the next — so the chart empties beneath the ferry.
    let dimmed: std::collections::HashSet<WaypointId> = colony
        .map(|c| c.dimmed_ports.iter().copied().collect())
        .unwrap_or_default();
    let chapter = current_chapter(voyage);
    let title = format!(
        " \u{2726} The Crossing \u{2014} Chapter {} \u{00b7} {} ",
        chapter.numeral(),
        chapter.display_name()
    );
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // The Tree on the horizon, above the canvas.
    let stage = route::tree_stage_index(last_position(voyage));
    let tree_art = route::TREE_STAGES[stage];
    let tree_height = tree_art.lines().count() as u16 + 1;
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(tree_height),
            Constraint::Min(4),
            Constraint::Length(1),
        ])
        .split(inner);

    let mut tree_lines: Vec<Line> = tree_art
        .lines()
        .map(|l| Line::from(Span::styled(l.to_string(), Style::default().fg(GOLD))))
        .collect();
    tree_lines.push(Line::from(Span::styled(
        "\u{00b7} \u{00b7} \u{00b7}",
        Style::default().fg(SEA_DIM),
    )));
    frame.render_widget(
        Paragraph::new(tree_lines).alignment(Alignment::Center),
        rows[0],
    );

    let lines = chart_lines(voyage, rows[1].width, rows[1].height, &dimmed);
    frame.render_widget(Paragraph::new(lines), rows[1]);

    frame.render_widget(
        Paragraph::new(legend_line(rows[2].width, !dimmed.is_empty())).alignment(Alignment::Center),
        rows[2],
    );
}

/// One-line chart legend. The journey reads bottom-to-top, so the legend
/// also anchors the direction of travel. Compact wording under narrow
/// panels (the L tier gives the chart ~38 columns).
fn legend_line(width: u16, has_dark: bool) -> Line<'static> {
    let mut entries: Vec<(&str, Color, &str)> = if width >= 70 {
        vec![
            ("\u{25c6}", GOLD, " you"),
            ("\u{25c9}", VESSEL_VIOLET, " visited"),
            ("\u{25cb}", Color::Gray, " known ahead"),
            ("\u{25cc}", SEA_DIM, " unknown"),
            ("\u{2715}", Color::DarkGray, " passed by"),
        ]
    } else {
        vec![
            ("\u{25c6}", GOLD, " you"),
            ("\u{25c9}", VESSEL_VIOLET, " past"),
            ("\u{25cb}", Color::Gray, " ahead"),
            ("\u{2715}", Color::DarkGray, " shut"),
        ]
    };
    // Once the old world starts going dark, name what the snuffed ports are.
    if has_dark {
        entries.push(("\u{2298}", DARK_PORT, " gone dark"));
    }
    let mut spans = Vec::new();
    for (i, (glyph, color, label)) in entries.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(
                "  \u{00b7}  ",
                Style::default().fg(Color::DarkGray),
            ));
        }
        spans.push(Span::styled(glyph.to_string(), Style::default().fg(*color)));
        spans.push(Span::styled(
            label.to_string(),
            Style::default().fg(Color::DarkGray),
        ));
    }
    if width >= 100 && !has_dark {
        spans.push(Span::styled(
            "  \u{00b7}  the Tree lies north",
            Style::default().fg(Color::DarkGray),
        ));
    }
    Line::from(spans)
}

/// The route canvas dimensions (chart coordinates live in this space).
pub const CANVAS_W: i32 = 120;
pub const CANVAS_H: i32 = 90;

/// Pure chart rendering: the viewport around the Vessel as styled lines.
/// Exposed for snapshot tests.
pub fn chart_lines(
    voyage: &VoyageState,
    width: u16,
    height: u16,
    dimmed: &std::collections::HashSet<WaypointId>,
) -> Vec<Line<'static>> {
    let (ship_x, ship_y) = ship_position(voyage);
    chart_lines_centered(voyage, width, height, ship_x, ship_y, dimmed)
}

/// The chart viewport centered on an arbitrary canvas point (the keepsake
/// chart pans this). Fog rules are identical everywhere: visited bright,
/// untaken crossed out, unvisited nameless — panning reveals nothing.
pub fn chart_lines_centered(
    voyage: &VoyageState,
    width: u16,
    height: u16,
    center_x: u16,
    center_y: u16,
    dimmed: &std::collections::HashSet<WaypointId>,
) -> Vec<Line<'static>> {
    let (ship_x, ship_y) = ship_position(voyage);
    let w = width.max(10) as i32;
    let h = height.max(4) as i32;
    // Viewport top-left in canvas space, clamped.
    let vx = (center_x as i32 - w / 2).clamp(0, (CANVAS_W - w).max(0));
    let vy = (center_y as i32 - h / 2).clamp(0, (CANVAS_H - h).max(0));

    let sea = if voyage.gone_dark {
        Color::Rgb(45, 52, 74) // after the Going-Dark, even the water dims
    } else {
        SEA_DIM
    };
    let mut grid: Vec<Vec<(char, Color)>> = vec![vec![(' ', sea); w as usize]; h as usize];
    let put = |x: i32, y: i32, c: char, color: Color, grid: &mut Vec<Vec<(char, Color)>>| {
        let (gx, gy) = (x - vx, y - vy);
        if gx >= 0 && gx < w && gy >= 0 && gy < h {
            grid[gy as usize][gx as usize] = (c, color);
        }
    };

    let known = known_waypoints(voyage);
    let visited: std::collections::HashSet<WaypointId> = voyage.visited.iter().copied().collect();

    // Roads first (waypoints and labels draw over them).
    for road in &route::ROADS {
        let from = route::waypoint(road.from).chart_pos;
        let to = route::waypoint(road.to).chart_pos;
        let taken = voyage
            .visited
            .windows(2)
            .any(|p| p[0] == road.from && p[1] == road.to)
            || voyage.current_road().is_some_and(|r| r.id == road.id);
        // A road running into a snuffed port fades with it — the dark
        // reaches back along the lanes that used to lead home.
        let color = if dimmed.contains(&road.from) || dimmed.contains(&road.to) {
            DARK_ROAD
        } else if taken {
            VIOLET_DIM
        } else if voyage.untaken.contains(&road.id) {
            Color::DarkGray
        } else {
            SEA_DIM
        };
        for (x, y) in line_points(from, to) {
            put(x, y, '\u{00b7}', color, &mut grid);
        }
    }

    // Waypoints.
    for wp in &route::WAYPOINTS {
        let (x, y) = (wp.chart_pos.0 as i32, wp.chart_pos.1 as i32);
        let untaken_dest = voyage
            .untaken
            .iter()
            .any(|rid| route::road(*rid).to == wp.id && !visited.contains(&wp.id));
        let dark = dimmed.contains(&wp.id);
        let (glyph, color) = if dark {
            (DARK_GLYPH, DARK_PORT) // ⊘ a port gone dark — the world emptying
        } else if visited.contains(&wp.id) {
            ('\u{25c9}', VESSEL_VIOLET) // ◉ visited
        } else if untaken_dest {
            ('\u{2715}', Color::DarkGray) // ✕ untaken, named forever
        } else if known.contains(&wp.id) {
            ('\u{25cb}', Color::Gray) // ○ known ahead
        } else {
            ('\u{25cc}', SEA_DIM) // ◌ beyond the horizon
        };
        put(x, y, glyph, color, &mut grid);

        // Labels: a snuffed port keeps its name (dimmed) if the fog ever
        // showed it — you remember the places that went dark. Otherwise:
        // only what the fog allows — visited, known, untaken names.
        let named = visited.contains(&wp.id) || known.contains(&wp.id) || untaken_dest;
        if named {
            let label_color = if dark {
                DARK_PORT
            } else if untaken_dest {
                Color::DarkGray
            } else if known.contains(&wp.id) && !visited.contains(&wp.id) {
                Color::Gray
            } else {
                VIOLET_DIM
            };
            for (i, ch) in wp.name.chars().enumerate() {
                put(x + 2 + i as i32, y, ch, label_color, &mut grid);
            }
        }
    }

    // The harbor is calm: no weather, no roaming lights — only the Sister
    // Verity's lamp, moored beside the Tree for whatever comes after.
    let arrived = matches!(voyage.phase, VoyagePhase::Arrived { .. });
    if arrived {
        let (sx, sy) = route::waypoint(route::ROUTE_SINK).chart_pos;
        put(
            sx as i32 - 2,
            sy as i32,
            '\u{2600}', // ☀ — her glyph on the chart all crossing long
            Color::LightYellow,
            &mut grid,
        );
    }

    // The void's weather, on road midpoints (spec 5): currents cyan,
    // silence a cold gray, squalls a stormy blue.
    for wx in voyage.weather_visible().into_iter().filter(|_| !arrived) {
        let r = route::road(wx.road);
        let a = route::waypoint(r.from).chart_pos;
        let b = route::waypoint(r.to).chart_pos;
        let (mx, my) = ((a.0 as i32 + b.0 as i32) / 2, (a.1 as i32 + b.1 as i32) / 2);
        let color = match wx.kind {
            crate::vessel::weather::WeatherKind::Current => Color::Cyan,
            crate::vessel::weather::WeatherKind::SilenceBank => Color::Rgb(110, 110, 125),
            crate::vessel::weather::WeatherKind::Squall => Color::Rgb(90, 130, 190),
        };
        for dx in -1..=1 {
            put(mx + dx, my, wx.kind.glyph(), color, &mut grid);
        }
    }

    // Other pilgrims: moving lights on their roads.
    for (ship, road) in voyage.pilgrims_today().into_iter().filter(|_| !arrived) {
        let r = route::road(road);
        let a = route::waypoint(r.from).chart_pos;
        let b = route::waypoint(r.to).chart_pos;
        let (mx, my) = (
            (a.0 as i32 + b.0 as i32) / 2,
            (a.1 as i32 + b.1 as i32) / 2 + 1,
        );
        put(mx, my, ship.glyph, Color::LightYellow, &mut grid);
    }

    // The Vessel, pulsing.
    let pulse = (super::clock::now_millis() / 600).is_multiple_of(2);
    let ship_glyph = if pulse { '\u{25c6}' } else { '\u{25c7}' }; // ◆ / ◇
    put(ship_x as i32, ship_y as i32, ship_glyph, GOLD, &mut grid);

    grid.into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|(c, color)| Span::styled(c.to_string(), Style::default().fg(color)))
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

/// The Vessel's position on the canvas: the held waypoint, or a point along
/// the current road proportional to progress.
fn ship_position(voyage: &VoyageState) -> (u16, u16) {
    match voyage.phase {
        VoyagePhase::HoldingStation { waypoint, .. } => route::waypoint(waypoint).chart_pos,
        VoyagePhase::Arrived { .. } => route::waypoint(route::ROUTE_SINK).chart_pos,
        VoyagePhase::Traveling {
            road,
            progress_days,
            ..
        }
        | VoyagePhase::Drifting {
            road,
            progress_days,
            ..
        } => {
            let r = route::road(road);
            let from = route::waypoint(r.from).chart_pos;
            let to = route::waypoint(r.to).chart_pos;
            let t = (progress_days / f64::from(r.base_days)).clamp(0.0, 1.0);
            (
                (f64::from(from.0) + (f64::from(to.0) - f64::from(from.0)) * t).round() as u16,
                (f64::from(from.1) + (f64::from(to.1) - f64::from(from.1)) * t).round() as u16,
            )
        }
    }
}

/// Waypoints inside the visibility horizon: the current road's destination
/// and card-visible stops; at a junction, every outgoing road's card. The
/// Lantern Mast sees one road further. Ports of earlier crossings stay known.
fn known_waypoints(voyage: &VoyageState) -> std::collections::HashSet<WaypointId> {
    let mut known = std::collections::HashSet::new();
    match voyage.phase {
        VoyagePhase::Traveling { road, .. } | VoyagePhase::Drifting { road, .. } => {
            let r = route::road(road);
            known.insert(r.to);
            known.extend(r.known_stops.iter().copied());
        }
        VoyagePhase::HoldingStation { waypoint, .. } => {
            for r in route::roads_from(waypoint) {
                known.insert(r.to);
                known.extend(r.known_stops.iter().copied());
            }
            // Rumor-revealed stops are known too.
            for learned in &voyage.rumors {
                if let Some(stop) = route::rumor(learned.rumor).reveals_stop {
                    known.insert(stop);
                }
            }
        }
        VoyagePhase::Arrived { .. } => {}
    }
    if voyage.has_refit(crate::vessel::refits::RefitId::LanternMast) {
        let further: Vec<WaypointId> = known
            .iter()
            .flat_map(|port| route::roads_from(*port).map(|r| r.to))
            .collect();
        known.extend(further);
    }
    known.extend(voyage.charted.iter().copied());
    known
}

/// Bresenham between two canvas points, endpoints excluded.
fn line_points(from: (u16, u16), to: (u16, u16)) -> Vec<(i32, i32)> {
    let (mut x0, mut y0) = (from.0 as i32, from.1 as i32);
    let (x1, y1) = (to.0 as i32, to.1 as i32);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut points = Vec::new();
    loop {
        if (x0, y0) == (x1, y1) {
            break;
        }
        if (x0, y0) != (from.0 as i32, from.1 as i32) {
            points.push((x0, y0));
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    points
}

// ── The Vessel panel (right column, chart view) ─────────────────────────────

fn render_vessel_panel(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    // Moored at the Tree, the panel becomes the harbor: the gauges retire
    // (they were the crossing), and the rooms open.
    if matches!(voyage.phase, VoyagePhase::Arrived { .. }) {
        render_harbor_panel(frame, area, voyage, colony);
        return;
    }

    let block = Block::default()
        .title(" \u{25c6} The Vessel ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VIOLET_DIM));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));
    lines.extend(gauge_lines(voyage, inner.width, colony));
    lines.push(Line::from(""));
    lines.extend(phase_lines(voyage));
    // The sky over this leg, and the night ahead (spec 5).
    for wx in voyage.weather_on_leg() {
        lines.push(Line::from(Span::styled(
            format!(
                "{} {} ({}) \u{2014} {}",
                wx.kind.glyph(),
                wx.name,
                wx.kind.display_name(),
                weather_hint(&wx, voyage)
            ),
            Style::default().fg(Color::Cyan),
        )));
    }
    if matches!(voyage.phase, VoyagePhase::Traveling { .. }) {
        if let Some((day, kind, stander)) = voyage.night_forecast().into_iter().next() {
            let _ = day;
            let who = stander
                .map(|id| crate::vessel::souls::soul(id).name)
                .unwrap_or("no one");
            lines.push(Line::from(Span::styled(
                if kind.needs_watch() {
                    format!("Tonight: {} \u{00b7} watch: {}", kind.display_name(), who)
                } else {
                    "Tonight: quiet".to_string()
                },
                Style::default().fg(Color::Gray),
            )));
        }
        if let Some(ship) = voyage.hailable() {
            lines.push(Line::from(Span::styled(
                format!("[H] Hail {}", ship.name),
                Style::default().fg(GOLD),
            )));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(
            "Crew: {} of {}",
            voyage.aboard_count(),
            crate::vessel::souls::CREW
        ),
        Style::default().fg(Color::Gray),
    )));
    let carved = voyage.carved_names();
    if !carved.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("Carved into the hull: {}", carved.join(", ")),
            Style::default().fg(Color::DarkGray),
        )));
    }
    lines.push(Line::from(Span::styled(
        format!("Rumors held: {}", voyage.rumors.len()),
        Style::default().fg(Color::Gray),
    )));
    lines.push(Line::from(""));
    for key_line in footer_keys(voyage, inner.width) {
        lines.push(key_line);
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn gauge_lines(
    voyage: &VoyageState,
    width: u16,
    colony: Option<&crate::vessel::colony::ColonyState>,
) -> Vec<Line<'static>> {
    let bar_width = (width.saturating_sub(20)).clamp(10, 20) as usize;
    let cap = voyage.provisions_cap.max(1.0);
    let filled = ((voyage.provisions / cap) * bar_width as f64).round() as usize;
    let filled = filled.min(bar_width);
    let bar: String = "\u{2588}".repeat(filled) + &"\u{2591}".repeat(bar_width - filled);
    let prov_color = if voyage.provisions < 20.0 {
        Color::LightRed
    } else if voyage.provisions < 40.0 {
        Color::Yellow
    } else {
        Color::Green
    };
    let mut lines = vec![
        Line::from(vec![
            Span::styled("Provisions ", Style::default().fg(Color::Gray)),
            Span::styled(bar, Style::default().fg(prov_color)),
            Span::styled(
                format!(" {}", voyage.provisions_display()),
                Style::default().fg(prov_color),
            ),
        ]),
        Line::from(vec![
            Span::styled("Pace       ", Style::default().fg(Color::Gray)),
            Span::styled(
                voyage.trim.display_name().to_string(),
                Style::default().fg(Color::White),
            ),
            Span::styled(
                format!("   Day {}", voyage.day_index() + 1),
                Style::default().fg(Color::Gray),
            ),
        ]),
    ];
    // Ferry runs carry a counted hold toward the Tree (the maiden voyage
    // carries the named cast instead, so `passengers` is 0 and this hides).
    if voyage.passengers > 0 {
        lines.push(Line::from(vec![
            Span::styled("Carrying   ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{} souls", with_commas(u64::from(voyage.passengers))),
                Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                if width < NARROW {
                    ""
                } else {
                    " \u{2014} bound for the Tree"
                },
                Style::default().fg(Color::DarkGray),
            ),
        ]));
        // Pair the hold with what the old world still holds. `souls_remaining`
        // still counts the in-transit hold until it lands, so subtract it to
        // show who is truly still ashore behind us.
        if let Some(c) = colony {
            let still_waiting = c
                .souls_remaining
                .saturating_sub(u64::from(voyage.passengers));
            lines.push(Line::from(Span::styled(
                format!(
                    "{}{} still wait in the old world",
                    " ".repeat(if width < NARROW { 3 } else { 11 }),
                    with_commas(still_waiting)
                ),
                Style::default().fg(Color::DarkGray),
            )));
        }
    }
    // The hull (spec 8): scars eat into the hold.
    if voyage.hull_wear > 0 {
        lines.push(Line::from(Span::styled(
            format!(
                "Hull       scarred \u{00d7}{} \u{2014} burns {}% more",
                voyage.hull_wear,
                u32::from(voyage.hull_wear) * 5
            ),
            Style::default().fg(Color::LightRed),
        )));
    }
    lines
}

fn phase_lines(voyage: &VoyageState) -> Vec<Line<'static>> {
    match voyage.phase {
        VoyagePhase::Traveling { road, .. } => {
            let r = route::road(road);
            let to = route::waypoint(r.to);
            let eta = voyage.eta_minutes().unwrap_or(0);
            let mut lines = vec![
                Line::from(Span::styled(
                    format!("Underway \u{2014} toward {}", to.name),
                    Style::default().fg(Color::White),
                )),
                Line::from(Span::styled(
                    format!("Arrives in {}", format_minutes(eta)),
                    Style::default().fg(Color::Gray),
                )),
            ];
            if !r.character.is_empty() {
                let tags: Vec<&str> = r.character.iter().map(|t| t.display_name()).collect();
                lines.push(Line::from(Span::styled(
                    format!("A {} road", tags.join(", ")),
                    Style::default().fg(VIOLET_DIM),
                )));
            }
            lines
        }
        VoyagePhase::Drifting { since_min, .. } => {
            let elapsed = voyage.processed_minutes.saturating_sub(since_min);
            let remaining = (DRIFT_RECOVERY_HOURS * 60).saturating_sub(elapsed);
            vec![
                Line::from(Span::styled(
                    "ADRIFT \u{2014} the hold is empty",
                    Style::default()
                        .fg(Color::LightRed)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    "The crew fishes, mends, and waits.",
                    Style::default().fg(Color::Gray),
                )),
                Line::from(Span::styled(
                    format!("Underway again in {}", format_minutes(remaining)),
                    Style::default().fg(Color::Gray),
                )),
            ]
        }
        VoyagePhase::HoldingStation {
            waypoint,
            scene_state,
            ..
        } => {
            let wp = route::waypoint(waypoint);
            let mut lines = vec![Line::from(Span::styled(
                format!("Holding station \u{2014} {}", wp.name),
                Style::default().fg(Color::White),
            ))];
            match scene_state {
                SceneState::Waiting => {
                    lines.push(Line::from(Span::styled(
                        "[Enter] Go ashore",
                        Style::default().fg(GOLD),
                    )));
                }
                SceneState::Played => {
                    let n = route::roads_from(waypoint).count();
                    lines.push(Line::from(Span::styled(
                        if n > 1 {
                            format!("[Enter] Chart a course \u{2014} {n} roads out")
                        } else {
                            "[Enter] Chart a course".to_string()
                        },
                        Style::default().fg(GOLD),
                    )));
                    if let Some(offer) = voyage.rumor_for_sale() {
                        let price = RUMOR_PRICE as u32;
                        let text = match offer {
                            RumorOffer::ForSale(_) => {
                                format!("[B] Buy a rumor ({price} provisions)")
                            }
                            RumorOffer::TooDear => {
                                format!("A rumor costs {price}: too few provisions")
                            }
                        };
                        lines.push(Line::styled(text, Style::default().fg(Color::Gray)));
                    }
                }
            }
            lines
        }
        VoyagePhase::Arrived { at_min } => vec![
            Line::from(Span::styled(
                "The Roots of Light.",
                Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!(
                    "Moored in the root-harbor \u{2014} the crossing took {} days.",
                    at_min / MINUTES_PER_DAY
                ),
                Style::default().fg(Color::Gray),
            )),
            Line::from(Span::styled(
                "The Sister Verity lies alongside.",
                Style::default().fg(Color::Gray),
            )),
        ],
    }
}

/// The keys that work on the chart, for a panel this wide inside.
fn footer_keys(voyage: &VoyageState, width: u16) -> Vec<Line<'static>> {
    let pages = &voyage.pages;
    if !pages.waiting.is_empty() && pages.message.is_none() && pages.scene.is_none() {
        // Until they are read, every key opens the next message.
        let text = match pages.waiting.len() {
            1 => format!("1 message waiting{HINT_GAP}any key reads it"),
            n => format!("{n} messages waiting{HINT_GAP}any key reads them"),
        };
        let line = Line::from(Span::styled(text, Style::default().fg(GOLD)));
        return wrap_hints(vec![line], width);
    }

    let mut keys = if matches!(voyage.phase, VoyagePhase::Arrived { .. }) {
        vec![
            "[N] Dock",
            "[M] Manifest",
            "[K] Chart",
            "[R] Record",
            "[L] Reckoning",
        ]
    } else {
        vec![
            "[S] Souls",
            "[W] Watch",
            "[T] Pace",
            "[R] Log",
            "[L] Reckoning",
        ]
    };
    if matches!(
        voyage.phase,
        VoyagePhase::HoldingStation {
            scene_state: SceneState::Played,
            ..
        }
    ) {
        keys.insert(0, "[Enter] Course");
    }
    keys.push("[Q] Quit");
    let line = Line::from(Span::styled(
        keys.join(HINT_GAP),
        Style::default().fg(Color::DarkGray),
    ));
    wrap_hints(vec![line], width)
}

// ── Junction cards ──────────────────────────────────────────────────────────

fn render_junction_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, selected: usize) {
    let mut cards = current_junction_cards(voyage);
    let block = Block::default()
        .title(" \u{2725} Chart a course ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let keys = if inner.width < NARROW {
        [
            "\u{2191}\u{2193} \u{00b7} [Enter] commit \u{00b7} [Esc] back",
            "Closes the other roads for good.",
        ]
    } else {
        [
            "\u{2191}\u{2193} choose  \u{00b7}  [Enter] commit  \u{00b7}  [Esc] back",
            "Committing closes the other roads for good.",
        ]
    }
    .map(|text| Line::from(Span::styled(text, Style::default().fg(Color::DarkGray))))
    .to_vec();
    let keys = wrap_hints(keys, inner.width);
    let room = inner
        .height
        .saturating_sub(wrapped_height(&keys, inner.width));

    let selected = selected.min(cards.len().saturating_sub(1));
    let mut lines: Vec<Line> = Vec::new();
    let mut chosen = 0..0;
    for (i, card) in cards.iter_mut().enumerate() {
        let mut text = card_lines(card, i == selected);
        // One card can be taller than the smallest terminals. The crew's advice
        // comes last, so leave out as much of that as it takes.
        while wrapped_height(&text, inner.width) > room && card.counsel.pop().is_some() {
            text = card_lines(card, i == selected);
            text.push(Line::from(Span::styled(
                "    (more in a larger window)",
                Style::default().fg(Color::DarkGray),
            )));
        }
        if i == selected {
            chosen = lines.len()..lines.len() + text.len();
        }
        lines.extend(text);
        lines.push(Line::from(""));
    }
    let chosen = Show::Lines(chosen);
    render_page(frame, inner, lines, keys, chosen, Alignment::Left);
}

fn card_lines(card: &RoadCard, selected: bool) -> Vec<Line<'static>> {
    let marker = if selected { "\u{25b8} " } else { "  " };
    let title_style = if !card.selectable {
        Style::default().fg(Color::DarkGray)
    } else if selected {
        Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let mut lines = vec![Line::from(Span::styled(
        format!("{marker}{}", card.title),
        title_style,
    ))];

    let price_color = if card.affordable {
        Color::Green
    } else {
        Color::LightRed
    };
    let mut price_spans = vec![
        Span::styled(
            format!("    {} \u{00b7} ", card.days_label),
            Style::default().fg(Color::Gray),
        ),
        Span::styled(
            format!("{} provisions", card.provisions_price),
            Style::default().fg(price_color),
        ),
    ];
    if !card.character.is_empty() {
        price_spans.push(Span::styled(
            format!(" \u{00b7} {}", card.character.join(", ")),
            Style::default().fg(VIOLET_DIM),
        ));
    }
    if !card.selectable {
        price_spans.push(Span::styled(
            " \u{00b7} locked",
            Style::default().fg(Color::LightRed),
        ));
    }
    lines.push(Line::from(price_spans));

    lines.push(Line::from(Span::styled(
        format!("    {}", card.blurb),
        Style::default().fg(Color::Gray),
    )));
    if !card.stops.is_empty() {
        let stops: Vec<String> = card
            .stops
            .iter()
            .map(|s| {
                if s.revealed_by_rumor {
                    format!("{}*", s.name)
                } else {
                    s.name.to_string()
                }
            })
            .collect();
        lines.push(Line::from(Span::styled(
            format!("    via {}", stops.join(", ")),
            Style::default().fg(Color::Gray),
        )));
    }
    if let Some(threat) = card.threat {
        lines.push(Line::from(Span::styled(
            format!("    \u{26a0} {threat}"),
            Style::default().fg(Color::LightRed),
        )));
    }
    for note in &card.annotations {
        lines.push(Line::from(Span::styled(
            format!("    \u{201c}{note}\u{201d}"),
            Style::default().fg(VESSEL_VIOLET),
        )));
    }
    for (name, line) in &card.counsel {
        lines.push(Line::from(vec![
            Span::styled(format!("    {name}: "), Style::default().fg(GOLD)),
            Span::styled(
                format!("\u{201c}{line}\u{201d}"),
                Style::default().fg(Color::Gray),
            ),
        ]));
    }
    lines
}

// ── Trim panel ──────────────────────────────────────────────────────────────

fn render_trim_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, selected: usize) {
    let block = Block::default()
        .title(" \u{2261} Pace ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![Line::from("")];
    let selected = selected.min(Trim::ALL.len() - 1);
    let mut chosen = 0..0;
    for (i, trim) in Trim::ALL.iter().enumerate() {
        let is_selected = i == selected;
        let is_current = *trim == voyage.trim;
        let marker = if is_selected { "\u{25b8} " } else { "  " };
        let name_style = if is_current {
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
        } else if is_selected {
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{marker}{}", trim.display_name()), name_style),
            Span::styled(
                if is_current { "  (set)" } else { "" }.to_string(),
                Style::default().fg(Color::Gray),
            ),
        ]));
        lines.push(Line::from(Span::styled(
            format!("    {}", trim_effect_line(voyage, *trim)),
            Style::default().fg(Color::Gray),
        )));
        if is_selected {
            chosen = lines.len() - 2..lines.len();
        }
        lines.push(Line::from(""));
    }
    let keys = vec![Line::from(Span::styled(
        "\u{2191}\u{2193} choose  \u{00b7}  [Enter] set  \u{00b7}  [Esc] back",
        Style::default().fg(Color::DarkGray),
    ))];
    let chosen = Show::Lines(chosen);
    render_page(frame, inner, lines, keys, chosen, Alignment::Left);
}

/// Final computed prices, never multipliers (Underway's rule): what this
/// pace does to the rest of the current leg, or its standing character.
fn trim_effect_line(voyage: &VoyageState, trim: Trim) -> String {
    if let VoyagePhase::Traveling {
        road,
        progress_days,
        ..
    } = voyage.phase
    {
        let r = route::road(road);
        let remaining = (f64::from(r.base_days) - progress_days).max(0.0);
        // Stations compose in — the panel shows what would actually
        // happen, not the trim's raw dial.
        let hours = (remaining * voyage.time_mult_with(trim) * 24.0).round() as u64;
        let provisions = (remaining * f64::from(r.base_provisions) / f64::from(r.base_days)
            * voyage.provisions_mult_with(trim))
        .round() as u64;
        let extra = match trim {
            Trim::Mourn => " \u{00b7} the thriftiest hold",
            Trim::Quiet => " \u{00b7} hears the dark",
            Trim::Run => " \u{00b7} scars the hull",
            Trim::Cruise => "",
        };
        format!(
            "arrives in {} \u{00b7} {provisions} provisions{extra}",
            format_minutes(hours * 60)
        )
    } else {
        match trim {
            Trim::Run => "fastest \u{2014} the hold empties and she scars".to_string(),
            Trim::Cruise => "the honest middle; never wrong, never best".to_string(),
            Trim::Quiet => "slower, sparing \u{2014} quiet enough to hear the dark".to_string(),
            Trim::Mourn => "slowest \u{2014} the thriftiest hold there is".to_string(),
        }
    }
}

// ── Rumor ledger ────────────────────────────────────────────────────────────

fn render_rumor_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, scroll: u16) {
    let block = Block::default()
        .title(" \u{2042} The Log ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![Line::from("")];

    let letters_kept = voyage.letter_events.len().max(
        voyage
            .log
            .iter()
            .filter(|l| l.text.starts_with("A letter from"))
            .count(),
    );
    if letters_kept > 0 || voyage.gone_dark {
        lines.push(Line::from(Span::styled(
            if voyage.gone_dark {
                format!("Letters kept: {letters_kept} \u{00b7} the mail has stopped")
            } else {
                format!("Letters kept: {letters_kept}")
            },
            Style::default().fg(Color::Gray),
        )));
        lines.push(Line::from(""));
    }
    // The story so far: the most recent scene titles, oldest first.
    if !voyage.log.is_empty() {
        lines.push(Line::from(Span::styled(
            "The story so far",
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::BOLD),
        )));
        let recent = voyage.log.len().saturating_sub(8);
        for entry in &voyage.log[recent..] {
            lines.push(Line::from(Span::styled(
                format!("  \u{00b7} {}", log_entry_line(entry)),
                Style::default().fg(Color::Gray),
            )));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Rumors held",
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::BOLD),
        )));
    }
    if voyage.rumors.is_empty() {
        lines.push(Line::from(Span::styled(
            "Nothing heard yet. Way-stations sell what they hear.",
            Style::default().fg(Color::Gray),
        )));
    }
    for learned in &voyage.rumors {
        let def = route::rumor(learned.rumor);
        lines.push(Line::from(Span::styled(
            format!("\u{201c}{}\u{201d}", def.text),
            Style::default().fg(VESSEL_VIOLET),
        )));
        lines.push(Line::from(Span::styled(
            format!(
                "  \u{2014} heard at {}",
                route::waypoint(learned.learned_at).name
            ),
            Style::default().fg(Color::DarkGray),
        )));
        lines.push(Line::from(""));
    }
    let keys = vec![Line::from(Span::styled(
        "\u{2191}\u{2193} scroll  \u{00b7}  [Esc] back",
        Style::default().fg(Color::DarkGray),
    ))];
    let shown = Show::From(scroll);
    render_page(frame, inner, lines, keys, shown, Alignment::Left);
}

// ── The Souls panel ─────────────────────────────────────────────────────────

fn render_souls_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, selected: usize) {
    use crate::vessel::souls::{self, ARC_BEAT_REST_DAYS};
    use crate::vessel::voyage::{SoulStatus, MINUTES_PER_DAY};

    let block = Block::default()
        .title(" \u{263c} The Souls ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let selected = selected.min(voyage.souls.len().saturating_sub(1));
    let mut lines: Vec<Line> = vec![Line::from("")];
    let mut chosen = 0..0;
    for (i, s) in voyage.souls.iter().enumerate() {
        let start = lines.len();
        let def = souls::soul(s.soul);
        let is_selected = i == selected;
        let marker = if is_selected { "\u{25b8} " } else { "  " };
        let (status_note, name_color) = match s.status {
            SoulStatus::Aboard => {
                let base = match s.station {
                    Some(post) => format!("at the {}", post.display_name()),
                    None => "resting".to_string(),
                };
                match s.strain {
                    2 => (format!("{base} \u{00b7} worn"), Color::LightRed),
                    1 => (format!("{base} \u{00b7} strained"), Color::Yellow),
                    _ => (base, Color::White),
                }
            }
            SoulStatus::Declined => ("stayed behind".to_string(), Color::DarkGray),
            SoulStatus::Ashore => ("ashore".to_string(), Color::DarkGray),
            SoulStatus::Lost => ("carved into the hull".to_string(), Color::LightRed),
        };
        let name_style = if is_selected {
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(name_color)
        };
        let mut spans = vec![
            Span::styled(format!("{marker}{}", def.name), name_style),
            Span::styled(
                format!("  \u{00b7}  {status_note}"),
                Style::default().fg(Color::Gray),
            ),
        ];
        if let Some(affinity) = def.affinity {
            spans.push(Span::styled(
                format!("  ({})", affinity.display_name().to_lowercase()),
                Style::default().fg(VIOLET_DIM),
            ));
        }
        lines.push(Line::from(spans));

        // Arc status: the price of coverage is always visible.
        if s.status == SoulStatus::Aboard {
            let arc_line = if (s.arc_beat as usize) >= def.arc.len() {
                "story told".to_string()
            } else if s.station.is_some() {
                "arc paused (on post)".to_string()
            } else {
                let need = ARC_BEAT_REST_DAYS * MINUTES_PER_DAY;
                let done_days = s.rest_minutes as f64 / MINUTES_PER_DAY as f64;
                format!(
                    "next beat: rested {:.0} of {} days",
                    done_days.floor(),
                    need / MINUTES_PER_DAY
                )
            };
            lines.push(Line::from(Span::styled(
                format!("      {arc_line}"),
                Style::default().fg(Color::DarkGray),
            )));
        }
        if is_selected {
            chosen = start..lines.len();
        }
    }

    // Dossier for the selected soul.
    if let Some(s) = voyage.souls.get(selected) {
        let def = souls::soul(s.soul);
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("\u{201c}{}\u{201d}", def.voice),
            Style::default().fg(VESSEL_VIOLET),
        )));
        lines.push(Line::from(Span::styled(
            format!("\u{2014} {}, {}", def.name, def.origin),
            Style::default().fg(Color::DarkGray),
        )));
    }

    lines.push(Line::from(""));
    if selected + 1 == voyage.souls.len() {
        // Below the last one is what the selected soul says.
        chosen.end = lines.len();
    }
    let keys = if inner.width < NARROW {
        [
            "\u{2191}\u{2193} \u{00b7} [Enter] cycle post \u{00b7} [Esc] back",
            "Arcs only move while a soul rests.",
        ]
    } else {
        [
            "\u{2191}\u{2193} choose  \u{00b7}  [Enter] cycle post  \u{00b7}  [Esc] back",
            "A soul on post is not resting; arcs move on rest days.",
        ]
    }
    .map(|text| Line::from(Span::styled(text, Style::default().fg(Color::DarkGray))))
    .to_vec();
    let chosen = Show::Lines(chosen);
    render_page(frame, inner, lines, keys, chosen, Alignment::Left);
}

// ── Farewell (a full ship is a chosen ship) ─────────────────────────────────

fn render_farewell_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, selected: usize) {
    use crate::vessel::souls;

    let block = Block::default()
        .title(" \u{2693} Who steps ashore? ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::LightRed));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let aboard: Vec<_> = voyage.aboard().collect();
    let selected = selected.min(aboard.len().saturating_sub(1));
    let mut lines: Vec<Line> = vec![Line::from("")];
    if let Some(asking) = voyage.pending_ask {
        lines.push(Line::from(Span::styled(
            format!(
                "The crew is full, and {} is asking.",
                souls::soul(asking).name
            ),
            Style::default().fg(Color::White),
        )));
        lines.push(Line::from(""));
    }
    let chosen = lines.len() + selected;
    for (i, s) in aboard.iter().enumerate() {
        let def = souls::soul(s.soul);
        let marker = if i == selected { "\u{25b8} " } else { "  " };
        let style = if i == selected {
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(
            format!("{marker}{}", def.name),
            style,
        )));
    }
    lines.push(Line::from(""));
    let keys = [
        "\u{2191}\u{2193} choose  \u{00b7}  [Enter] farewell  \u{00b7}  [Esc] back to the ask",
        "A farewell is permanent. The manifest remembers.",
    ]
    .map(|text| Line::from(Span::styled(text, Style::default().fg(Color::DarkGray))))
    .to_vec();
    let chosen = Show::Lines(chosen..chosen + usize::from(!aboard.is_empty()));
    render_page(frame, inner, lines, keys, chosen, Alignment::Left);
}

// ── Boarding ask modal ──────────────────────────────────────────────────────

fn render_ask_modal(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    asking: crate::vessel::souls::SoulId,
) {
    use crate::vessel::souls::{self, CREW};

    let def = souls::soul(asking);
    let full = voyage.aboard_count() >= CREW;
    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("\u{201c}{}\u{201d}", def.voice),
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            format!("\u{2014} {}", def.origin),
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
    ];
    if full {
        lines.push(Line::from(Span::styled(
            "The crew is full. Taking them aboard means a farewell.",
            Style::default().fg(Color::LightRed),
        )));
    }
    let keys = vec![Line::from(Span::styled(
        "[A] Take aboard    [D] Decline",
        Style::default().fg(GOLD),
    ))];
    let title = format!("{} asks to board", def.name);
    render_window(frame, area, title, 64, 11, lines, keys);
}

// ── The watch forecast ──────────────────────────────────────────────────────

fn render_watch_panel(frame: &mut Frame, area: Rect, voyage: &VoyageState, selected: usize) {
    use crate::vessel::souls;

    let block = Block::default()
        .title(" \u{263e} The Watch ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let forecast = voyage.night_forecast();
    let selected = selected.min(forecast.len().saturating_sub(1));
    let mut lines: Vec<Line> = vec![Line::from("")];
    let labels = ["Tonight", "Tomorrow", "The night after"];
    let mut chosen = 0..0;
    for (i, (_day, kind, stander)) in forecast.iter().enumerate() {
        let marker = if i == selected { "\u{25b8} " } else { "  " };
        let style = if i == selected {
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(
            format!(
                "{marker}{} \u{2014} a {} night",
                labels[i],
                kind.display_name()
            ),
            style,
        )));
        let note = if !kind.needs_watch() {
            "needs no watch".to_string()
        } else if let Some(id) = stander {
            let def = souls::soul(*id);
            let state = voyage.soul_state(*id);
            let affine =
                def.affinity == Some(souls::Station::Watch) && state.is_none_or(|s| s.strain == 0);
            let fatigue = state.map(|s| s.consecutive_watches).unwrap_or(0);
            format!(
                "stood by {}{}{}",
                def.name,
                if affine { " (kind hands)" } else { "" },
                if fatigue >= 2 {
                    " \u{2014} a third night running will wear on them"
                } else {
                    ""
                }
            )
        } else {
            "unstood \u{2014} it will cost what it costs".to_string()
        };
        lines.push(Line::from(Span::styled(
            format!("      {note}"),
            Style::default().fg(Color::Gray),
        )));
        if i == selected {
            chosen = lines.len() - 2..lines.len();
        }
    }
    lines.push(Line::from(""));
    let keys = [
        "A soul standing a night is not resting that night.",
        "\u{2191}\u{2193} choose night  \u{00b7}  [Enter] cycle stander  \u{00b7}  [Esc] back",
    ]
    .map(|text| Line::from(Span::styled(text, Style::default().fg(Color::DarkGray))))
    .to_vec();
    let chosen = Show::Lines(chosen);
    render_page(frame, inner, lines, keys, chosen, Alignment::Left);
}

/// One line of standing advice for a weather object, phrased as prices.
fn weather_hint(wx: &crate::vessel::weather::WeatherObj, voyage: &VoyageState) -> String {
    use crate::vessel::weather::WeatherKind;
    match wx.kind {
        WeatherKind::Current => {
            if voyage.trim == Trim::Run {
                if wx.with_bearing {
                    "riding it; the miles come cheap".to_string()
                } else {
                    "driving against it; the hold pays".to_string()
                }
            } else if wx.with_bearing {
                "a following set \u{2014} Grueling would ride it".to_string()
            } else {
                "set against the road".to_string()
            }
        }
        WeatherKind::SilenceBank => {
            if voyage.trim == Trim::Quiet {
                "at Easy through it; listening".to_string()
            } else {
                "sail it at Easy to hear what it hides".to_string()
            }
        }
        WeatherKind::Squall => match voyage.trim {
            Trim::Run => "driving it doubles the tax".to_string(),
            Trim::Quiet | Trim::Mourn => "sheltered through; half tax".to_string(),
            Trim::Cruise => "taxing the hold \u{2014} shelter at Easy/Restful".to_string(),
        },
    }
}

// ── Scene modal (placeholder arrival text until spec 4) ─────────────────────

fn render_scene_modal(frame: &mut Frame, area: Rect, modal: &SceneModal) {
    let paragraphs = modal.body.split('\n').map(str::to_string);
    let mut lines = vec![Line::from("")];
    lines.extend(paragraphs.map(|text| Line::styled(text, Style::default().fg(Color::White))));
    lines.push(Line::from(""));
    let keys = vec![Line::from(Span::styled(
        "[Esc] Close",
        Style::default().fg(Color::DarkGray),
    ))];
    let title = modal.title.clone();
    render_window(frame, area, title, 64, 9, lines, keys);
}

// ── The harbor (spec 7: the Arrived state's home) ───────────────────────────

/// What the harbor says, in every layout. The colony has already settled this
/// crossing, so whoever still waits there is not aboard.
fn harbor_lines(
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) -> Vec<Line<'static>> {
    let mut lines = phase_lines(voyage);
    lines.push(Line::from(""));
    let ashore = u64::from(voyage.delivered());
    // Nobody knows how many it was once the voyage file is lost.
    if ashore > 0 {
        lines.push(Line::from(Span::styled(
            format!(
                "{} soul{} came ashore.",
                with_commas(ashore),
                if ashore == 1 { "" } else { "s" }
            ),
            Style::default().fg(Color::White),
        )));
    }
    if let Some(c) = colony {
        lines.push(Line::from(Span::styled(
            match c.souls_remaining {
                0 => "No one is left in the old world.".to_string(),
                1 => "1 still waits in the old world.".to_string(),
                n => format!("{} still wait in the old world.", with_commas(n)),
            },
            Style::default().fg(Color::Gray),
        )));
    }
    let carved = voyage.carved_names();
    if !carved.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("Carved into the hull: {}", carved.join(", ")),
            Style::default().fg(Color::DarkGray),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Nothing ticks here. The rooms keep.",
        Style::default().fg(Color::DarkGray),
    )));
    lines
}

fn render_harbor_panel(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    let block = Block::default()
        .title(" \u{2693} The Root-Harbor ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![Line::from("")];
    lines.extend(harbor_lines(voyage, colony));
    lines.push(Line::from(""));
    for key_line in footer_keys(voyage, inner.width) {
        lines.push(key_line);
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

/// The manifest: a ship's document, not a report card. Facts a captain
/// would know; no totals, no ranks, no score.
fn render_manifest(frame: &mut Frame, area: Rect, voyage: &VoyageState, scroll: u16) {
    use crate::vessel::refits::REFIT_PAIRS;
    use crate::vessel::souls;
    use crate::vessel::voyage::SoulStatus;

    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" \u{2693} The Manifest ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let header = |text: &str| {
        Line::from(Span::styled(
            text.to_string(),
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        ))
    };
    let entry = |text: String| {
        Line::from(Span::styled(
            format!("  {text}"),
            Style::default().fg(Color::White),
        ))
    };
    let note = |text: String| {
        Line::from(Span::styled(
            format!("    {text}"),
            Style::default().fg(Color::Gray),
        ))
    };

    let mut lines: Vec<Line> = vec![Line::from("")];

    // The crossing.
    lines.push(header("The crossing"));
    let days = match voyage.phase {
        VoyagePhase::Arrived { at_min } => at_min / MINUTES_PER_DAY,
        _ => voyage.day_index(),
    };
    lines.push(entry(format!(
        "The Vessel \u{2014} out of {} for {}",
        route::waypoint(route::ROUTE_START).name,
        route::waypoint(route::ROUTE_SINK).name
    )));
    lines.push(note(format!(
        "{days} days at sea \u{00b7} {} ports of call",
        voyage.visited.len()
    )));
    lines.push(Line::from(""));

    // The souls, grouped by how their stories ended. Souls never met are
    // not listed: the manifest records the crossing that happened.
    lines.push(header("The souls"));
    let aboard: Vec<_> = voyage
        .souls
        .iter()
        .filter(|s| s.status == SoulStatus::Aboard)
        .collect();
    if !aboard.is_empty() {
        lines.push(note("Came ashore".to_string()));
        for s in aboard {
            let def = souls::soul(s.soul);
            let post = match s.station {
                Some(p) => format!("last stood the {}", p.display_name().to_lowercase()),
                None => "rested the last leg".to_string(),
            };
            let resolution = def
                .arc
                .last()
                .map(|b| format!(" \u{00b7} \u{201c}{}\u{201d}", b.title))
                .unwrap_or_default();
            lines.push(entry(format!("{} \u{2014} {post}{resolution}", def.name)));
        }
    }
    let away: Vec<_> = voyage
        .souls
        .iter()
        .filter(|s| matches!(s.status, SoulStatus::Ashore | SoulStatus::Declined))
        .collect();
    if !away.is_empty() {
        lines.push(note("Went their own way".to_string()));
        for s in away {
            let def = souls::soul(s.soul);
            let where_ = s
                .left_at
                .map(|w| route::waypoint(w).name)
                .unwrap_or("along the road");
            let verb = if s.status == SoulStatus::Ashore {
                "stepped ashore at"
            } else {
                "stayed behind at"
            };
            lines.push(entry(format!("{} \u{2014} {verb} {where_}", def.name)));
        }
    }
    let carved = voyage.carved_names();
    if !carved.is_empty() {
        lines.push(note("Carved into the hull".to_string()));
        for name in carved {
            lines.push(entry(format!(
                "{name} \u{2014} the hull carries the name the rest of the way"
            )));
        }
    }
    lines.push(Line::from(""));

    // The hold.
    lines.push(header("The hold"));
    if voyage.keepsakes.is_empty() {
        lines.push(note(
            "No keepsakes. The crossing itself will have to do.".to_string(),
        ));
    }
    for keepsake in &voyage.keepsakes {
        lines.push(entry(keepsake.clone()));
    }
    let letters = voyage.letters_held();
    if !letters.is_empty() {
        let mut senders: Vec<&'static str> = Vec::new();
        for l in &letters {
            if !senders.contains(&l.sender) {
                senders.push(l.sender);
            }
        }
        lines.push(entry(format!("Letters kept: {}", letters.len())));
        lines.push(note(format!("from {}", senders.join(", "))));
    }
    lines.push(Line::from(""));

    // The wake.
    lines.push(header("The wake"));
    lines.push(entry(format!("Rumors heard: {}", voyage.rumors.len())));
    for refit in &voyage.refits {
        // The one place the manifest admits a road not taken: the refit
        // door the player closed, chosen looking at both.
        let closed = REFIT_PAIRS
            .iter()
            .find_map(|p| {
                if p.a == *refit {
                    Some(p.b)
                } else if p.b == *refit {
                    Some(p.a)
                } else {
                    None
                }
            })
            .map(|other| format!(" \u{2014} the {} stayed on the shelf", other.display_name()))
            .unwrap_or_default();
        lines.push(entry(format!("Refit: {}{closed}", refit.display_name())));
    }
    if voyage.gone_dark {
        lines.push(note(
            "The mail stopped past the Last Lantern. It did not resume.".to_string(),
        ));
    }

    lines.push(Line::from(""));
    let keys = vec![Line::from(Span::styled(
        "\u{2191}\u{2193} scroll  \u{00b7}  [Esc] the harbor",
        Style::default().fg(Color::DarkGray),
    ))];
    let shown = Show::From(scroll);
    render_page(frame, inner, lines, keys, shown, Alignment::Left);
}

/// The keepsake chart: the whole canvas, pannable. Untaken roads keep
/// their cross, unvisited waypoints keep their fog and their namelessness
/// — this is a map of *your crossing*, never of the world.
fn render_keepsake_chart(frame: &mut Frame, area: Rect, voyage: &VoyageState, x: u16, y: u16) {
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" \u{2726} The Keepsake Chart ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(4), Constraint::Length(1)])
        .split(inner);

    // The keepsake is a memento of *this* crossing, not a live map of the
    // world — it never dims, no matter how dark the era has grown.
    let lines = chart_lines_centered(
        voyage,
        rows[0].width,
        rows[0].height,
        x,
        y,
        &std::collections::HashSet::new(),
    );
    frame.render_widget(Paragraph::new(lines), rows[0]);

    let legend = "\u{2190}\u{2191}\u{2193}\u{2192} pan  \u{00b7}  \u{2715} roads not taken \
         \u{00b7}  \u{25cc} what the fog kept  \u{00b7}  [Esc] the harbor";
    let mut keys = Line::from(legend);
    if keys.width() > rows[1].width as usize {
        // The keys matter more than the signs.
        keys = Line::from("\u{2190}\u{2191}\u{2193}\u{2192} pan  \u{00b7}  [Esc] the harbor");
    }
    frame.render_widget(
        Paragraph::new(keys.style(Style::default().fg(Color::DarkGray)))
            .alignment(Alignment::Center),
        rows[1],
    );
}

/// The record: the complete Log, oldest first, with the letters bound in
/// at full length. The act's paper trail, kept.
fn render_record(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
    scroll: u16,
) {
    use crate::vessel::letters::MAIL_FAILS_LOG;
    use crate::vessel::voyage::SoulStatus;

    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" \u{2042} The Record ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![Line::from("")];

    // The era's settled account — permanent once the Last Crossing lands.
    if let Some(c) = colony.filter(|c| c.era_over()) {
        let taken = crate::vessel::colony::INITIAL_SOULS.saturating_sub(c.souls_delivered);
        lines.push(Line::from(Span::styled(
            "The era, closed",
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            format!(
                "  {} souls carried across in {} crossings, over {} days at sea.",
                with_commas(c.souls_delivered),
                c.crossings_completed,
                with_commas(c.records.total_nights),
            ),
            Style::default().fg(Color::White),
        )));
        lines.push(Line::from(Span::styled(
            format!(
                "  {} the dark took. {} districts stand. The door in the root-wall is ajar.",
                with_commas(taken),
                c.districts().len(),
            ),
            Style::default().fg(Color::Gray),
        )));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "The crossing, in order",
        Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
    )));
    for entry in &voyage.log {
        lines.push(Line::from(Span::styled(
            format!("  \u{00b7} {}", log_entry_line(entry)),
            Style::default().fg(Color::Gray),
        )));
    }

    let letters = voyage.letters_held();
    if !letters.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "The letters, kept",
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        )));
        for letter in letters {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                format!("From {}:", letter.sender),
                Style::default().fg(Color::White),
            )));
            lines.push(Line::from(Span::styled(
                format!("  {}", letter.text),
                Style::default().fg(Color::Gray),
            )));
            if let Some((soul, ps)) = letter.postscript {
                let aboard = voyage
                    .soul_state(soul)
                    .is_some_and(|s| s.status == SoulStatus::Aboard);
                if aboard {
                    lines.push(Line::from(Span::styled(
                        format!("  {ps}"),
                        Style::default().fg(VESSEL_VIOLET),
                    )));
                }
            }
        }
        if voyage.gone_dark {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                MAIL_FAILS_LOG.to_string(),
                Style::default().fg(Color::DarkGray),
            )));
        }
    }

    lines.push(Line::from(""));
    let keys = vec![Line::from(Span::styled(
        "\u{2191}\u{2193} scroll  \u{00b7}  [Esc] the harbor",
        Style::default().fg(Color::DarkGray),
    ))];
    let shown = Show::From(scroll);
    render_page(frame, inner, lines, keys, shown, Alignment::Left);
}

// ── The Reckoning (spec 9: the numbers pane) ────────────────────────────────

/// One yard's header line: `  [K] Name Lv N — role`, name violet, role gray.
fn yard_header(lines: &mut Vec<Line<'static>>, key: &str, level: u32, role: &str) {
    let name = match key {
        "D" => "Drive",
        "C" => "Shipwright",
        _ => "Ward",
    };
    lines.push(Line::from(vec![
        Span::styled(
            format!("  [{key}] {name} Lv {level}"),
            Style::default()
                .fg(VESSEL_VIOLET)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  \u{2014} {role}"),
            Style::default().fg(Color::Gray),
        ),
    ]));
}

/// One yard's effect line: `        <now → next · effect>   ·  N Salvage`,
/// gold when affordable now, dim (with "not yet") when not. `cost: None`
/// means the yard is maxed — nothing left to spend Salvage on here, so no
/// price or "(not yet)" is shown (there is no "yet").
fn yard_effect(lines: &mut Vec<Line<'static>>, detail: String, cost: Option<u64>, afford: bool) {
    let line = match cost {
        Some(cost) => format!(
            "        {detail}    {} Salvage{}",
            with_commas(cost),
            if afford { "" } else { "  (not yet)" }
        ),
        None => format!("        {detail}"),
    };
    lines.push(Line::from(Span::styled(
        line,
        Style::default().fg(if afford { GOLD } else { Color::DarkGray }),
    )));
}

/// The yards while there are crossings to come: where Salvage is spent.
fn open_yards(c: &crate::vessel::colony::ColonyState) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            "THE YARDS",
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("   \u{2726} {} Salvage in hand", with_commas(c.salvage)),
            Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
        ),
    ]));
    // A crossing like the last one — the horizon every projection uses.
    let pdays = if c.days_last_crossing == 0 {
        10
    } else {
        c.days_last_crossing
    };
    // The baseline: what a crossing costs and carries as she stands now. The
    // dark eats per *day*; the per-crossing figure is that rate summed over a
    // crossing like the last (~pdays days).
    lines.push(Line::from(Span::styled(
        format!(
            "  As she stands: carries {} home  \u{00b7}  the dark takes {:.3}%/day of the {} \
             still waiting (~{} over a crossing)",
            with_commas(u64::from(c.expedition_size())),
            c.dark_daily_rate() * 100.0,
            with_commas(c.souls_remaining),
            with_commas(c.dark_toll_projected()),
        ),
        Style::default().fg(Color::DarkGray),
    )));
    lines.push(Line::from(""));

    // ── [D] Drive — the engine ──────────────────────────────────────────────
    let drive_maxed = c.drive_maxed();
    let drive_afford = !drive_maxed && c.salvage >= c.drive_cost();
    yard_header(
        &mut lines,
        "D",
        c.drive_level,
        "the engine: how fast she crosses",
    );
    let drive_detail = if drive_maxed {
        format!(
            "{:.1}\u{00d7} speed  \u{00b7}  already at her limit \u{2014} no more Salvage to spend here",
            c.drive_speed_factor()
        )
    } else {
        use crate::vessel::colony::{DRIVE_DECAY, DRIVE_FLOOR};
        let cur = c.drive_time_mult();
        let next = DRIVE_DECAY
            .powi((c.drive_level + 1) as i32)
            .max(DRIVE_FLOOR);
        let shorter = ((1.0 - next / cur) * 100.0).round() as i64;
        format!(
            "{:.1}\u{00d7} \u{2192} {:.1}\u{00d7} speed  \u{00b7}  ~{}% shorter, fewer days lost",
            c.drive_speed_factor(),
            1.0 / next,
            shorter
        )
    };
    let drive_cost = if drive_maxed {
        None
    } else {
        Some(c.drive_cost())
    };
    yard_effect(&mut lines, drive_detail, drive_cost, drive_afford);
    // ── [C] Shipwright — the hold ───────────────────────────────────────────
    let cap_afford = c.salvage >= c.cap_cost();
    yard_header(
        &mut lines,
        "C",
        c.cap_level,
        "the hold: how many souls she carries",
    );
    let cap_detail = {
        use crate::vessel::colony::{BASE_CAPACITY, CAP_GROWTH};
        let hold_now = c.expedition_size();
        let base_now = (f64::from(BASE_CAPACITY) * CAP_GROWTH.powi(c.cap_level as i32)).round();
        let districts = f64::from(hold_now) - base_now;
        let hold_next = ((f64::from(BASE_CAPACITY) * CAP_GROWTH.powi((c.cap_level + 1) as i32))
            + districts)
            .round() as u64;
        let delta = hold_next.saturating_sub(u64::from(hold_now));
        format!(
            "{} \u{2192} {} aboard  \u{00b7}  +{} carried home",
            with_commas(u64::from(hold_now)),
            with_commas(hold_next),
            with_commas(delta)
        )
    };
    yard_effect(&mut lines, cap_detail, Some(c.cap_cost()), cap_afford);

    // ── [W] Ward — the lantern ──────────────────────────────────────────────
    let ward_maxed = c.ward_maxed();
    let ward_afford = !ward_maxed && c.salvage >= c.ward_cost();
    yard_header(
        &mut lines,
        "W",
        c.ward_level,
        "the lantern: how deep the dark cuts each day",
    );
    let ward_detail = if ward_maxed {
        format!(
            "{:.3}%/day  \u{00b7}  already at her floor \u{2014} no more Salvage to spend here",
            c.dark_daily_rate() * 100.0
        )
    } else {
        use crate::vessel::colony::{DARK_TAKES_PER_DAY, WARD_DECAY, WARD_TOLL_FLOOR};
        let next_mult = WARD_DECAY
            .powi((c.ward_level + 1) as i32)
            .max(WARD_TOLL_FLOOR);
        let next_rate = DARK_TAKES_PER_DAY * next_mult;
        let now_toll = c.dark_toll_projected();
        let next_toll = (c.souls_remaining as f64 * (1.0 - (1.0 - next_rate).powf(pdays as f64)))
            .round() as u64;
        let spared = now_toll.saturating_sub(next_toll);
        format!(
            "{:.3}%/day \u{2192} {:.3}%/day  \u{00b7}  ~{} fewer lost over a crossing",
            c.dark_daily_rate() * 100.0,
            next_rate * 100.0,
            with_commas(spared)
        )
    };
    let ward_cost = if ward_maxed {
        None
    } else {
        Some(c.ward_cost())
    };
    yard_effect(&mut lines, ward_detail, ward_cost, ward_afford);
    lines
}

/// The yards after the Last Crossing, as they were built. Nothing is for sale.
fn closed_yards(c: &crate::vessel::colony::ColonyState) -> Vec<Line<'static>> {
    let yard = |name: &str, level: u32, built: String| {
        Line::from(vec![
            Span::styled(
                format!("  {name} Lv {level}"),
                Style::default().fg(VESSEL_VIOLET),
            ),
            Span::styled(
                format!("  \u{2014} {built}"),
                Style::default().fg(Color::Gray),
            ),
        ])
    };
    vec![
        Line::from(vec![
            Span::styled(
                "THE YARDS",
                Style::default()
                    .fg(Color::Gray)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "   closed: she sails no more",
                Style::default().fg(Color::DarkGray),
            ),
        ]),
        yard(
            "Drive",
            c.drive_level,
            format!("{:.1}\u{00d7} speed", c.drive_speed_factor()),
        ),
        yard(
            "Shipwright",
            c.cap_level,
            format!("room for {}", with_commas(u64::from(c.expedition_size()))),
        ),
        yard(
            "Ward",
            c.ward_level,
            format!("{:.3}%/day", c.dark_daily_rate() * 100.0),
        ),
        Line::from(Span::styled(
            format!("  {} Salvage left over", with_commas(c.salvage)),
            Style::default().fg(Color::DarkGray),
        )),
    ]
}

fn render_reckoning(
    frame: &mut Frame,
    area: Rect,
    colony: Option<&crate::vessel::colony::ColonyState>,
    colony_lost: bool,
    scroll: u16,
) {
    use crate::vessel::colony::District;
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" \u{263c} The Reckoning ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GOLD));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(c) = colony else {
        // Before the first arrival, there is nothing yet to reckon. After the
        // ending, a damaged save file can have taken the numbers.
        let (what, why) = if colony_lost {
            (
                "The colony's numbers are lost.",
                "Its save file was damaged or missing. The era stays over.",
            )
        } else {
            (
                "The colony is not yet founded.",
                "Carry your first souls to the Tree, and the count begins.",
            )
        };
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(what, Style::default().fg(Color::White))),
            Line::from(""),
            Line::from(Span::styled(why, Style::default().fg(Color::Gray))),
            Line::from(""),
            Line::from(Span::styled(
                "[L] / [Esc] back",
                Style::default().fg(Color::DarkGray),
            )),
        ];
        frame.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: false }),
            inner,
        );
        return;
    };

    let mut lines: Vec<Line> = vec![Line::from("")];
    // The headline number, big and gold.
    lines.push(Line::from(Span::styled(
        "SOULS CARRIED OUT OF THE DARK",
        Style::default()
            .fg(Color::Gray)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        spaced_number(c.souls_delivered),
        Style::default().fg(GOLD).add_modifier(Modifier::BOLD),
    )));
    if c.era_over() {
        lines.push(Line::from(Span::styled(
            "the old world is empty \u{2014} the era is closed",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            format!(
                "{} still wait in the old world",
                with_commas(c.souls_remaining)
            ),
            Style::default().fg(Color::DarkGray),
        )));
    }
    lines.push(Line::from(""));

    if c.era_over() {
        lines.extend(closed_yards(c));
    } else {
        lines.extend(open_yards(c));
    }
    lines.push(Line::from(Span::styled(
        format!(
            "  {} crossings made \u{00b7} {} carried at most in one",
            c.crossings_completed,
            with_commas(u64::from(c.records.most_carried))
        ),
        Style::default().fg(Color::DarkGray),
    )));
    lines.push(Line::from(""));

    // The colony.
    lines.push(Line::from(Span::styled(
        format!("THE COLONY \u{2014} pop. {}", with_commas(c.population())),
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )));
    for d in District::ALL {
        let founded = c.has_district(d);
        let (mark, style) = if founded {
            ("\u{2713} ", Style::default().fg(Color::Green))
        } else {
            ("\u{25cc} ", Style::default().fg(Color::DarkGray))
        };
        let detail = if founded {
            format!("{} \u{2014} {}", d.name(), d.bonus())
        } else {
            format!("{} at pop. {}", d.name(), with_commas(d.founded_at()))
        };
        lines.push(Line::from(vec![
            Span::styled(format!("  {mark}"), style),
            Span::styled(
                detail,
                if founded {
                    Style::default().fg(Color::White)
                } else {
                    Style::default().fg(Color::DarkGray)
                },
            ),
        ]));
    }
    lines.push(Line::from(""));

    // The trophy shelf.
    lines.push(Line::from(Span::styled(
        "RECORDS",
        Style::default()
            .fg(Color::Gray)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        format!(
            "  fastest crossing {}d \u{00b7} {} lightyears sailed \u{00b7} {} nights stood",
            c.records.fastest_days,
            with_commas(c.records.total_lightyears),
            with_commas(c.records.total_nights)
        ),
        Style::default().fg(Color::Gray),
    )));
    lines.push(Line::from(""));
    let keys = vec![Line::from(Span::styled(
        "\u{2191}\u{2193} scroll  \u{00b7}  [L] / [Esc] back",
        Style::default().fg(Color::DarkGray),
    ))];
    let shown = Show::From(scroll);
    render_page(frame, inner, lines, keys, shown, Alignment::Left);
}

/// The Dock — between crossings, waiting on a wormhole jump. Riftglass
/// charges purely from real time spent here (a Drive-scaled rate); a jump
/// at full charge is the safe, standard crossing start, a jump committed
/// early trades Dock time now for a deficit on the crossing to come.
fn render_dock(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    colony: Option<&crate::vessel::colony::ColonyState>,
    confirm_pending: bool,
) {
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" \u{25c9} The Dock ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(c) = colony.filter(|c| !c.era_over()) else {
        // The quiet harbor: after the Last Crossing there is no charge to
        // watch and no jump to offer — rendering either would promise a
        // crossing that can never come. The colony is missing only if its file
        // was lost after that.
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(
                "THE QUIET HARBOR",
                Style::default()
                    .fg(Color::Gray)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "The rift is quiet. There is no one left to carry.",
                Style::default().fg(Color::White),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "The Vessel lies at her mooring, hold swept, drive cold.",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "Up the quay, the door in the root-wall stands ajar.",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "The manifest, the keepsake, and the record keep the era.",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
        ];
        let keys = vec![Line::from(Span::styled(
            "[M] Manifest  \u{00b7}  [K] Keepsake  \u{00b7}  [R] Record  \u{00b7}  \
             [L] Reckoning  \u{00b7}  [Esc] Back",
            Style::default().fg(Color::DarkGray),
        ))];
        let all = Show::Lines(0..0);
        render_page(frame, inner, lines, keys, all, Alignment::Center);
        return;
    };

    let now = super::clock::now_utc();
    let charge = c.riftglass_charge(now);
    let pct = (charge * 100.0).round() as u32;

    let mut lines: Vec<Line> = vec![Line::from("")];
    lines.push(Line::from(Span::styled(
        "RIFTGLASS",
        Style::default()
            .fg(Color::Gray)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        riftglass_bar(charge, inner.width.saturating_sub(4).max(10) as usize),
        Style::default().fg(GOLD),
    )));
    lines.push(Line::from(Span::styled(
        format!(
            "{pct}% charged  \u{00b7}  {:.1}\u{00d7} charge rate (the Drive yard's speed, reused)",
            c.riftglass_rate_mult()
        ),
        Style::default().fg(Color::DarkGray),
    )));
    lines.push(Line::from(""));

    if charge >= 1.0 {
        lines.push(Line::from(Span::styled(
            "Fully charged \u{2014} the wormhole holds steady.",
            Style::default().fg(Color::White),
        )));
        lines.push(Line::from(Span::styled(
            "A jump now begins the crossing exactly as she stands.",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        let full_provisions = voyage.jump_start(c, 1.0).provisions;
        let now = voyage.jump_start(c, charge);
        let (now_provisions, now_wear) = (now.provisions, now.hull_wear);
        let now_wear_word = if now_wear == 1 { "scar" } else { "scars" };
        lines.push(Line::from(Span::styled(
            "A jump before full charge is a shorter wait, at a cost:",
            Style::default().fg(Color::White),
        )));
        lines.push(Line::from(Span::styled(
            format!(
                "if you jump now: {now_provisions:.0} provisions, {now_wear} hull {now_wear_word}  \u{00b7}  \
                 at 100% charge: {full_provisions:.0} provisions, 0 hull scars",
            ),
            Style::default().fg(Color::DarkGray),
        )));
    }
    lines.push(Line::from(""));

    let mut keys = Vec::new();
    if confirm_pending {
        keys.push(Line::from(Span::styled(
            "Jump through the wormhole? This cannot be undone.",
            Style::default()
                .fg(Color::LightRed)
                .add_modifier(Modifier::BOLD),
        )));
    }
    keys.push(Line::from(Span::styled(
        if confirm_pending {
            "[J] / [Enter] confirm  \u{00b7}  any other key backs off"
        } else {
            "[J] / [Enter] Jump  \u{00b7}  [L] Reckoning  \u{00b7}  [R] Record  \u{00b7}  [Esc] Chart"
        },
        Style::default().fg(Color::DarkGray),
    )));
    let all = Show::Lines(0..0);
    render_page(frame, inner, lines, keys, all, Alignment::Center);
}

/// A simple `[####------]` bar for the Riftglass charge, sized to the panel.
fn riftglass_bar(charge: f64, width: usize) -> String {
    let width = width.max(4);
    let filled = ((charge.clamp(0.0, 1.0)) * width as f64).round() as usize;
    format!(
        "[{}{}]",
        "#".repeat(filled),
        "-".repeat(width.saturating_sub(filled))
    )
}

/// A big headline number spaced out for weight: 1 , 2 4 7.
fn spaced_number(n: u64) -> String {
    with_commas(n)
        .chars()
        .flat_map(|ch| [ch, ' '])
        .collect::<String>()
        .trim_end()
        .to_string()
}

// ── Strip layout (S/M) ──────────────────────────────────────────────────────

fn render_strip(
    frame: &mut Frame,
    area: Rect,
    voyage: &VoyageState,
    _ui: &VoyageUiState,
    colony: Option<&crate::vessel::colony::ColonyState>,
) {
    let block = Block::default()
        .title(" \u{2726} The Crossing ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(VESSEL_VIOLET));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![Line::from("")];
    let stage = route::tree_stage_index(last_position(voyage));
    lines.push(Line::from(Span::styled(
        format!(
            "Chapter {} \u{00b7} the Tree grows ({}/{})",
            current_chapter(voyage).numeral(),
            stage + 1,
            route::TREE_STAGES.len()
        ),
        Style::default().fg(GOLD),
    )));
    lines.push(Line::from(""));
    if voyage.arrived() {
        lines.extend(harbor_lines(voyage, colony));
    } else {
        lines.extend(phase_lines(voyage));
        lines.push(Line::from(""));
        lines.extend(gauge_lines(voyage, inner.width, colony));
    }
    lines.push(Line::from(""));
    let keys = footer_keys(voyage, inner.width);
    let all = Show::Lines(0..0);
    render_page(frame, inner, lines, keys, all, Alignment::Left);
}

// ── Shared helpers ──────────────────────────────────────────────────────────

fn current_chapter(voyage: &VoyageState) -> route::Chapter {
    route::waypoint(last_position(voyage)).chapter
}

/// The most recently reached waypoint (for chapter/tree-stage display).
fn last_position(voyage: &VoyageState) -> WaypointId {
    voyage.visited.last().copied().unwrap_or(route::ROUTE_START)
}

/// A log line as the record shows it, day first (1-based, matching the
/// vessel panel's day counter).
fn log_entry_line(entry: &crate::vessel::voyage::LogEntry) -> String {
    format!("Day {} \u{2014} {}", entry.day + 1, entry.text)
}

fn format_minutes(minutes: u64) -> String {
    let days = minutes / MINUTES_PER_DAY;
    let hours = (minutes % MINUTES_PER_DAY) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h")
    } else {
        "under an hour".to_string()
    }
}
