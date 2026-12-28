//! The Deep — Mission complete results modal.

use crate::deep::{DeepState, MercStatus, Mercenary, Mission, MissionOutcome};
use ratatui::{
    layout::Alignment,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use super::responsive::{LayoutContext, SizeTier};

pub(super) fn render_mission_results(
    frame: &mut Frame,
    area: Rect,
    mission: &Mission,
    deep: &DeepState,
    ctx: &LayoutContext,
) {
    let Some(result) = &mission.result else {
        return;
    };

    // Center the modal with responsive sizing by terminal tier.
    let target_width = match ctx.tier {
        SizeTier::XL => 84u16,
        SizeTier::L => 72u16,
        SizeTier::M => 64u16,
        SizeTier::S | SizeTier::TooSmall => 56u16,
    };
    let modal_width = target_width.min(area.width.saturating_sub(4));
    // Extra rows needed for per-merc progress bars (1 bar line per surviving squad member)
    let squad_bar_rows = mission.squad.len() as u16;
    let modal_height = (24 + squad_bar_rows).min(area.height.saturating_sub(2));
    let x = area.x + (area.width.saturating_sub(modal_width)) / 2;
    let y = area.y + (area.height.saturating_sub(modal_height)) / 2;
    let modal_area = Rect::new(x, y, modal_width, modal_height);

    frame.render_widget(Clear, modal_area);

    let (outcome_str, outcome_color) = match result.outcome {
        MissionOutcome::Success => ("SUCCESS", Color::Green),
        MissionOutcome::PartialSuccess => ("PARTIAL SUCCESS", Color::Yellow),
        MissionOutcome::Failure => ("FAILURE", Color::Red),
    };

    let block = Block::default()
        .title(" Mission Complete ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::themed_border_color(outcome_color)));
    let inner = super::render_themed_block(
        frame,
        modal_area,
        block,
        outcome_color,
        super::BorderFxContext,
    );

    let mut lines: Vec<Line> = Vec::new();

    // Mission header
    lines.push(Line::from(""));
    let mut heading = format!(
        "{} — Layer {}",
        mission.mission_type.display_name(),
        mission.layer
    );
    let tier = crate::deep::LayerTier::from_layer(mission.layer).display_name();
    if heading.chars().count() + 3 + tier.len() <= inner.width as usize {
        heading.push_str(" — ");
        heading.push_str(tier);
    }
    lines.push(Line::styled(heading, Style::default().fg(Color::White)));

    // Outcome
    lines.push(Line::from(vec![
        Span::styled("Result: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            outcome_str,
            Style::default()
                .fg(outcome_color)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(""));

    // Rewards section
    lines.push(Line::from(Span::styled(
        "Rewards:",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));

    if let crate::deep::MissionType::Construction(building) = mission.mission_type {
        if result.outcome == MissionOutcome::Success {
            lines.push(Line::from(format!("  Built {}", building.display_name())));
        }
    }
    if let Some(layer) = deep.persistent.layer_record(mission.layer) {
        lines.push(Line::from(format!(
            "  Layer {} familiarity: {}%",
            mission.layer, layer.familiarity
        )));
    }
    if result.marks_earned > 0 {
        lines.push(Line::from(Span::styled(
            format!("  + {} Warband Marks", result.marks_earned),
            Style::default().fg(Color::Rgb(220, 180, 60)),
        )));
    }
    if result.xp_earned > 0 {
        lines.push(Line::from(Span::styled(
            format!("  + {} XP", result.xp_earned),
            Style::default().fg(Color::Cyan),
        )));
    }
    if let Some(ilvl) = result.item_ilvl {
        lines.push(Line::from(Span::styled(
            format!("  + Item (ilvl {})", ilvl),
            Style::default().fg(Color::Magenta),
        )));
    }

    lines.push(Line::from(""));

    // Squad status section
    lines.push(Line::from(Span::styled(
        "Squad:",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));

    // Leave room for each mercenary and the collection key before adding bars.
    let body_rows = inner.height.saturating_sub(1) as usize;
    let header_rows = lines.iter().filter(|line| line.width() > 0).count();
    let show_bars = header_rows + 2 * mission.squad.len() <= body_rows;
    for merc_id in &mission.squad {
        if let Some(merc) = deep.session.find_merc(*merc_id) {
            let level_up = result
                .merc_level_ups
                .iter()
                .find(|(id, _)| *id == *merc_id)
                .map(|(_, gained)| *gained);

            let (icon, label, color) = if result.lost_mercs.contains(merc_id) {
                ("\u{2717}", "lost".to_string(), Color::Red)
            } else if result.injured_mercs.contains(merc_id) {
                ("!", "injured".to_string(), Color::Yellow)
            } else if let Some(gained) = level_up {
                let old_level = merc.level.saturating_sub(gained);
                (
                    "\u{2605}",
                    format!("L{} \u{2192} L{}!", old_level, merc.level),
                    Color::Rgb(255, 215, 0),
                )
            } else {
                ("\u{2713}", "safe".to_string(), Color::Green)
            };

            // Build merc header line
            let level_display = if level_up.is_some() && !result.injured_mercs.contains(merc_id) {
                String::new() // level info is in the label
            } else {
                format!(" L{}", merc.level)
            };
            let status = Line::from(vec![
                Span::styled(format!("  {icon} "), Style::default().fg(color)),
                Span::styled(
                    format!(
                        "{} ({}{level_display})",
                        merc.name,
                        merc.archetype.display_name()
                    ),
                    Style::default().fg(Color::White),
                ),
                Span::styled(format!(" — {label}"), Style::default().fg(color)),
            ]);
            // The longest generated name still fits with a level and "injured"
            // when we omit the class and icon in a 40-column terminal.
            lines.push(if status.width() <= inner.width as usize {
                status
            } else {
                Line::styled(
                    format!("{}{level_display} {label}", merc.name),
                    Style::default().fg(color),
                )
            });

            // Progress bar toward next level (skip for lost mercs and max level)
            if show_bars && !result.lost_mercs.contains(merc_id) && merc.level < 20 {
                let needed = Mercenary::missions_to_next_level(merc.level);
                let progress = if needed > 0 {
                    merc.missions_completed % needed
                } else {
                    0
                };
                let bar_width = 10usize;
                let ratio = if needed > 0 {
                    progress as f64 / needed as f64
                } else {
                    0.0
                };
                let filled = ((ratio * bar_width as f64).round() as usize).min(bar_width);
                let bar: String =
                    "\u{2588}".repeat(filled) + &"\u{2591}".repeat(bar_width - filled);
                let bar_color = if level_up.is_some() && !result.injured_mercs.contains(merc_id) {
                    Color::Rgb(255, 215, 0)
                } else {
                    Color::Cyan
                };
                lines.push(Line::from(vec![
                    Span::styled("    ", Style::default()),
                    Span::styled(bar, Style::default().fg(bar_color)),
                    Span::styled(
                        format!(" {}/{} to L{}", progress, needed, merc.level + 1),
                        Style::default().fg(Color::DarkGray),
                    ),
                ]));
            }
        }
    }

    // Post-mission totals snapshot
    let ready_count = deep
        .session
        .roster
        .values()
        .filter(|m| matches!(m.status, MercStatus::Available))
        .count();
    let injured_count = deep
        .session
        .roster
        .values()
        .filter(|m| matches!(m.status, MercStatus::Injured { .. }))
        .count();
    let lost_count = deep
        .session
        .roster
        .values()
        .filter(|m| matches!(m.status, MercStatus::Lost))
        .count();

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Warband Now:",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(vec![
        Span::styled(
            "  \u{25c6} Warband Marks on hand: ",
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled(
            deep.session.warband_marks.to_string(),
            Style::default().fg(Color::Rgb(220, 180, 60)),
        ),
    ]));
    lines.push(Line::from(Span::styled(
        format!(
            "{}{ready_count} ready  {injured_count} injured  {lost_count} lost",
            if inner.width < 40 { "" } else { "  Roster: " }
        ),
        Style::default().fg(Color::DarkGray),
    )));

    // Debrief narrative — per-layer, per-mission-type unique text
    let narrative = crate::deep::narratives::layer_narrative(mission.layer, &mission.mission_type);
    if result.outcome == MissionOutcome::Success && !narrative.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            narrative,
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
        )));
    }

    lines.push(Line::from(""));
    // Enter is the only key accepted while a result is open.
    if lines.len() > body_rows {
        lines.retain(|line| line.width() > 0);
        lines.truncate(body_rows);
    }
    lines.push(Line::from(Span::styled(
        "[Enter] Collect and Close",
        Style::default().fg(Color::DarkGray),
    )));

    let alignment = if ctx.tier >= SizeTier::L {
        Alignment::Left
    } else {
        Alignment::Center
    };
    let text = Paragraph::new(lines).alignment(alignment);
    frame.render_widget(text, inner);
}
