//! The bottom of the main view: which key opens what, and the update status.
//!
//! Every layout builds its hints here. A hint is shown whole or not at all:
//! where the space is short, first the gaps shrink, then the wording, and then
//! whole hints go, least important first (see [`fit`]).

use super::scene_fx::display_width;
use super::stats_panel::DeepIndicatorStatus;
use crate::character::prestige::{can_prestige, get_next_prestige_tier};
use crate::core::game_state::GameState;
use crate::utils::build_info::BUILD_COMMIT;
use crate::utils::updater::UpdateInfo;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

const QUIET: Color = Color::DarkGray;

/// What the hints have to know besides the hero.
#[derive(Clone, Copy)]
pub(super) struct HintContext<'a> {
    pub haven_discovered: bool,
    pub soulforge_discovered: bool,
    pub stormglass_discovered: bool,
    pub deep: DeepIndicatorStatus,
    pub loom_discovered: bool,
    pub show_ascend: bool,
    pub pending_achievements: usize,
    pub update_info: Option<&'a UpdateInfo>,
    pub update_check_completed: bool,
    pub update_check_failed: bool,
}

/// How much a hint matters. The lowest ones go first when space is short.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Weight {
    /// Nothing to act on: a running check, or the latest build.
    Status,
    Help,
    Achievements,
    Prestige,
    Ascend,
    System,
    /// Something waits for the player behind this key.
    Waiting,
    Update,
}

struct Hint {
    /// Full wording, short wording, and short wording without the space.
    forms: [String; 3],
    style: Style,
    weight: Weight,
    /// The hint opens the second group: the keys that are not game systems.
    starts_group: bool,
}

impl Hint {
    fn new(key: char, full: &str, short: &str, tight: &str, style: Style, weight: Weight) -> Self {
        Self {
            forms: [
                format!("[{key}] {full}"),
                format!("[{key}] {short}"),
                tight.to_string(),
            ],
            style,
            weight,
            starts_group: false,
        }
    }
}

fn update_color() -> Color {
    // Sine-wave pulse, about 3.2 seconds per breath. The dim end (150,125,0)
    // still reads well on a dark terminal
    let phase = (super::clock::now_millis() % 3200) as f64 / 3200.0 * std::f64::consts::TAU;
    let t = (phase.sin() + 1.0) / 2.0;
    Color::Rgb((150.0 + t * 105.0) as u8, (125.0 + t * 90.0) as u8, 0)
}

/// The update status with its color, or nothing after a failed check.
fn update_status(ctx: &HintContext) -> Option<(String, Style)> {
    if let Some(info) = ctx.update_info {
        let commit: String = info.new_commit.chars().take(7).collect();
        return Some((
            format!("\u{2191} Update: {commit}"),
            Style::default()
                .fg(update_color())
                .add_modifier(Modifier::BOLD),
        ));
    }
    if !ctx.update_check_completed {
        let spinner = super::throbber::spinner_char();
        return Some((format!("{spinner} Checking..."), Style::default().fg(QUIET)));
    }
    (!ctx.update_check_failed).then(|| {
        (
            "\u{2713} Latest".to_string(),
            Style::default().fg(Color::Green),
        )
    })
}

/// The hint that an update waits, for the layouts that show no other status.
fn waiting_update(ctx: &HintContext) -> Option<Hint> {
    ctx.update_info?;
    let (text, style) = update_status(ctx)?;
    Some(Hint {
        forms: [text, "\u{2191} Update".into(), "\u{2191}Update".into()],
        style,
        weight: Weight::Update,
        starts_group: false,
    })
}

/// All hints in the order they are shown, without Esc and the update.
fn key_hints(game_state: &GameState, ctx: &HintContext) -> Vec<Hint> {
    let plain = |color| Style::default().fg(color);
    let mut hints = Vec::with_capacity(12);

    hints.push(if can_prestige(game_state) {
        Hint::new(
            'P',
            "Prestige (Available!)",
            "Prestige!",
            "[P]Prestige!",
            plain(Color::Green).add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK),
            Weight::Waiting,
        )
    } else {
        let level = get_next_prestige_tier(game_state.prestige_rank).required_level;
        Hint::new(
            'P',
            &format!("Prestige (Need Lv.{level})"),
            "Prestige",
            "[P]Prestige",
            plain(QUIET),
            Weight::Prestige,
        )
    });
    let system = Weight::System;
    if ctx.haven_discovered {
        let style = plain(Color::Cyan);
        hints.push(Hint::new('H', "Haven", "Haven", "[H]Haven", style, system));
    }
    if ctx.soulforge_discovered {
        let style = plain(Color::Yellow);
        hints.push(Hint::new(
            'S',
            "Soulforge",
            "Soulforge",
            "[S]oulforge",
            style,
            system,
        ));
    }
    if ctx.stormglass_discovered {
        let style = plain(Color::Rgb(100, 180, 255));
        hints.push(Hint::new(
            'G',
            "Stormglass Exchange",
            "Stormglass",
            "[G]lass",
            style,
            system,
        ));
    }
    let deep = match ctx.deep {
        DeepIndicatorStatus::Hidden => None,
        DeepIndicatorStatus::Idle => Some(("", plain(QUIET), system)),
        DeepIndicatorStatus::Running => Some(("\u{25cf}", plain(Color::Rgb(80, 160, 220)), system)),
        DeepIndicatorStatus::EventPending => Some((
            "\u{26a1}",
            plain(Color::Yellow).add_modifier(Modifier::BOLD),
            Weight::Waiting,
        )),
        DeepIndicatorStatus::Completed => Some(("\u{2713}", plain(Color::Green), Weight::Waiting)),
    };
    if let Some((mark, style, weight)) = deep {
        hints.push(Hint::new(
            'D',
            format!("The Deep {mark}").trim_end(),
            format!("Deep {mark}").trim_end(),
            &format!("[D]eep{mark}"),
            style,
            weight,
        ));
    }
    if ctx.loom_discovered {
        let style = plain(Color::Rgb(180, 120, 220));
        hints.push(Hint::new('L', "Loom", "Loom", "[L]Loom", style, system));
    }
    if game_state.vessel_signal_discovered {
        let style = plain(super::vessel_scene::VESSEL_VIOLET);
        hints.push(Hint::new(
            'V', "Vessel", "Vessel", "[V]essel", style, system,
        ));
    }
    if ctx.show_ascend {
        let style = plain(Color::Rgb(255, 215, 0));
        hints.push(Hint::new(
            'U',
            "Ascend",
            "Ascend",
            "[U]Ascend",
            style,
            Weight::Ascend,
        ));
    }

    let pending = ctx.pending_achievements;
    let mut achievements = if pending > 0 {
        Hint::new(
            'A',
            &format!("Achievements (\u{1f3c6} {pending} new!)"),
            &format!("Achievements ({pending})"),
            &format!("[A]Ach({pending})"),
            plain(Color::Yellow).add_modifier(Modifier::BOLD),
            Weight::Waiting,
        )
    } else {
        Hint::new(
            'A',
            "Achievements",
            "Achievements",
            "[A]Ach",
            plain(Color::Magenta),
            Weight::Achievements,
        )
    };
    achievements.starts_group = true;
    hints.push(achievements);
    for (key, name, tight) in [('W', "Wiki", "[W]Wiki"), ('!', "Bug", "[!]Bug")] {
        hints.push(Hint::new(
            key,
            name,
            name,
            tight,
            plain(QUIET),
            Weight::Help,
        ));
    }
    hints
}

/// Fits the hints into `rows` lines of `width` columns.
///
/// Tries the widest wording first. When not even the tightest one has room for
/// all hints, the least important ones go, one by one.
fn fit(mut hints: Vec<Hint>, width: usize, rows: usize) -> Vec<Line<'static>> {
    // (wording, gap between hints)
    const STYLES: [(usize, usize); 4] = [(0, 4), (0, 2), (1, 2), (2, 1)];

    loop {
        // What nobody has to act on goes before the wording gets tight
        let has_status = hints.iter().any(|h| h.weight == Weight::Status);
        let styles = &STYLES[..if has_status { 3 } else { 4 }];
        for &(form, gap) in styles {
            if let Some(split) = split_rows(&hints, form, gap, width, rows) {
                let (first, second) = hints.split_at(split);
                return [first, second]
                    .into_iter()
                    .take(rows)
                    .map(|row| to_line(row, form, gap))
                    .collect();
            }
        }
        // Of two hints that matter the same, the later one goes
        let Some(least) = (0..hints.len()).rev().min_by_key(|&i| hints[i].weight) else {
            return Vec::new();
        };
        hints.remove(least);
    }
}

/// The number of hints on the first of `rows` (one or two) lines, or nothing
/// if they don't fit. The two groups keep a line each where they can.
fn split_rows(hints: &[Hint], form: usize, gap: usize, width: usize, rows: usize) -> Option<usize> {
    let row_width = |row: &[Hint]| {
        row.iter()
            .map(|h| display_width(&h.forms[form]))
            .sum::<usize>()
            + gap * row.len().saturating_sub(1)
    };
    if rows < 2 {
        return (row_width(hints) <= width).then_some(hints.len());
    }
    let widest = |split: usize| row_width(&hints[..split]).max(row_width(&hints[split..]));
    let group = hints.iter().position(|h| h.starts_group);
    group.filter(|&split| widest(split) <= width).or_else(|| {
        (0..=hints.len())
            .min_by_key(|&split| widest(split))
            .filter(|&split| widest(split) <= width)
    })
}

fn to_line(row: &[Hint], form: usize, gap: usize) -> Line<'static> {
    let mut spans = Vec::with_capacity(row.len() * 2);
    for (i, hint) in row.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(" ".repeat(gap)));
        }
        spans.push(Span::styled(hint.forms[form].clone(), hint.style));
    }
    Line::from(spans)
}

/// Draws Esc at the left and the hints centered in the rest.
fn draw_hints(frame: &mut Frame, area: Rect, hints: Vec<Hint>) {
    const ESC: &str = "[Esc] Quit";
    let esc_width = ESC.len() as u16;
    let rest = Rect {
        x: area.x + (esc_width + 1).min(area.width),
        width: area.width.saturating_sub(esc_width + 1),
        ..area
    };
    let lines = fit(hints, rest.width as usize, area.height.min(2) as usize);
    let esc = Span::styled(ESC, Style::default().fg(Color::Red));
    frame.render_widget(Paragraph::new(esc), area);
    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), rest);
}

/// Draws the hints on the one or two lines of the area. With `with_status`,
/// also the running build and the result of the update check. A waiting update
/// always shows.
pub(super) fn draw(
    frame: &mut Frame,
    area: Rect,
    game_state: &GameState,
    ctx: &HintContext,
    with_status: bool,
) {
    if game_state.challenge_menu.is_open {
        return;
    }
    let mut hints = key_hints(game_state, ctx);
    if with_status {
        hints.push(Hint {
            forms: [
                format!("Build {BUILD_COMMIT}"),
                BUILD_COMMIT.into(),
                BUILD_COMMIT.into(),
            ],
            style: Style::default().fg(QUIET),
            weight: Weight::Status,
            starts_group: false,
        });
    }
    if let Some(update) = waiting_update(ctx) {
        hints.push(update);
    } else if with_status {
        if let Some((text, style)) = update_status(ctx) {
            hints.push(Hint {
                forms: [text.clone(), text.clone(), text],
                style,
                weight: Weight::Status,
                starts_group: false,
            });
        }
    }
    draw_hints(frame, area, hints);
}

/// The one line of the small layout: Esc, P, !, and a waiting update.
pub(super) fn draw_minimal(
    frame: &mut Frame,
    area: Rect,
    game_state: &GameState,
    ctx: &HintContext,
) {
    if game_state.challenge_menu.is_open {
        return;
    }
    let prestige = if can_prestige(game_state) {
        Span::styled(
            "P:Prestige!",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled("P:Prestige", Style::default().fg(QUIET))
    };
    let mut spans = vec![prestige, Span::styled(" !:Bug", Style::default().fg(QUIET))];
    if let Some(update) = waiting_update(ctx) {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(update.forms[2].clone(), update.style));
    }

    const ESC: &str = "Esc:Quit";
    let used = ESC.len() as u16 + 1;
    let rest = Rect {
        x: area.x + used.min(area.width),
        width: area.width.saturating_sub(used),
        ..area
    };
    let esc = Span::styled(ESC, Style::default().fg(Color::Red));
    frame.render_widget(Paragraph::new(esc), area);
    frame.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        rest,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hints of a hero who has discovered everything.
    fn all_hints() -> Vec<Hint> {
        let state = GameState::new("Hero".into(), 0);
        let ctx = HintContext {
            haven_discovered: true,
            soulforge_discovered: true,
            stormglass_discovered: true,
            deep: DeepIndicatorStatus::EventPending,
            loom_discovered: true,
            show_ascend: true,
            pending_achievements: 0,
            update_info: None,
            update_check_completed: true,
            update_check_failed: false,
        };
        key_hints(&state, &ctx)
    }

    fn fitted(width: usize, rows: usize) -> Vec<String> {
        fit(all_hints(), width, rows)
            .iter()
            .map(|line| line.to_string())
            .collect()
    }

    fn keys(lines: &[String]) -> String {
        let mut rest = lines.join(" ");
        let mut keys = String::new();
        while let Some(at) = rest.find('[') {
            keys.push(rest[at + 1..].chars().next().unwrap());
            rest = rest[at + 2..].to_string();
        }
        keys
    }

    #[test]
    fn hints_never_run_past_their_line() {
        for rows in 1..=2 {
            for width in 0..200 {
                for line in fitted(width, rows) {
                    assert!(display_width(&line) <= width, "{width}: {line}");
                }
            }
        }
    }

    #[test]
    fn a_wider_line_never_shows_fewer_keys() {
        for rows in 1..=2 {
            let counts: Vec<usize> = (0..200).map(|w| keys(&fitted(w, rows)).len()).collect();
            assert!(counts.windows(2).all(|w| w[0] <= w[1]), "{counts:?}");
            assert_eq!(counts.last(), Some(&10));
        }
    }

    #[test]
    fn least_important_keys_go_first() {
        assert_eq!(keys(&fitted(89, 1)), "PHSGDLUAW!");
        assert_eq!(keys(&fitted(88, 1)), "PHSGDLUAW");
        assert_eq!(keys(&fitted(70, 1)), "PHSGDLU");
        // The Deep has news, so its key outlasts the others
        assert_eq!(keys(&fitted(8, 1)), "D");
    }

    /// The Vessel has a key from the signal on, between the Loom and Ascension.
    #[test]
    fn the_vessel_gets_a_key_once_its_signal_is_found() {
        let ctx = HintContext {
            haven_discovered: false,
            soulforge_discovered: false,
            stormglass_discovered: false,
            deep: DeepIndicatorStatus::Hidden,
            loom_discovered: true,
            show_ascend: true,
            pending_achievements: 0,
            update_info: None,
            update_check_completed: true,
            update_check_failed: false,
        };
        let shown = |state: &GameState, width| {
            let lines = fit(key_hints(state, &ctx), width, 1);
            lines
                .iter()
                .map(|line| line.to_string())
                .collect::<Vec<_>>()
        };
        let mut state = GameState::new("Hero".into(), 0);
        assert_eq!(keys(&shown(&state, 120)), "PLUAW!");

        state.vessel_signal_discovered = true;
        assert_eq!(keys(&shown(&state, 120)), "PLVUAW!");
        assert!(shown(&state, 120)[0].contains("[V] Vessel"));
        // The smallest terminal still names the key.
        assert!(
            shown(&state, 40)[0].contains("[V]essel"),
            "{:?}",
            shown(&state, 40)
        );
    }

    #[test]
    fn game_systems_and_the_rest_get_a_line_each() {
        let lines = fitted(180, 2);
        assert_eq!(keys(&lines[..1]), "PHSGDLU");
        assert_eq!(keys(&lines[1..]), "AW!");
    }
}
