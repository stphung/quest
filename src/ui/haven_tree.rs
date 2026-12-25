//! Haven skill tree panel rendering.
#![allow(dead_code)]

use crate::haven::{Haven, HavenRoomId};
use ratatui::style::Color;

use super::list_scroll::{put_scroll_arrows, scroll_offset};
use super::scene_fx::{put_cell, put_text, put_text_until, SceneCell};

/// How far below the Hearthstone a room is in the tree.
fn room_depth(room: HavenRoomId) -> usize {
    match room {
        HavenRoomId::Hearthstone => 0,
        HavenRoomId::Armory | HavenRoomId::Bedroom => 1,
        HavenRoomId::TrainingYard
        | HavenRoomId::TrophyHall
        | HavenRoomId::Garden
        | HavenRoomId::Library => 2,
        HavenRoomId::Watchtower
        | HavenRoomId::AlchemyLab
        | HavenRoomId::FishingDock
        | HavenRoomId::Workshop => 3,
        HavenRoomId::WarRoom | HavenRoomId::Vault => 4,
        HavenRoomId::StormForge => 5,
    }
}

/// Columns before the indent: the cursor, a star for each tier, and a space.
fn stars_width(room: HavenRoomId) -> usize {
    2 + room.max_tier() as usize + 1
}

/// Columns the rows need so that no name is cut: those of a locked room without
/// an indent, and one for the arrows of a list that scrolls.
pub(super) fn width_for_names() -> usize {
    let widths = HavenRoomId::ALL.iter();
    let widths = widths.map(|room| stars_width(*room) + 2 + room.name().len());
    widths.max().unwrap_or(0) + 1
}

/// Columns to indent each level of the tree. A narrow panel gives them up
/// before it cuts names.
fn indent_step(haven: &Haven, width: usize) -> usize {
    let fits = |step: usize| {
        HavenRoomId::ALL.iter().all(|room| {
            let lock = if haven.is_room_unlocked(*room) { 0 } else { 2 };
            stars_width(*room) + step * room_depth(*room) + lock + room.name().len() <= width
        })
    };
    [2, 1].into_iter().find(|step| fits(*step)).unwrap_or(0)
}

/// Render the skill tree panel into a scene buffer.
pub(super) fn render_skill_tree(
    buffer: &mut [Vec<SceneCell>],
    left: i32,
    top: i32,
    panel_width: usize,
    panel_height: usize,
    haven: &Haven,
    selected_room: usize,
) {
    let border_fg = Color::DarkGray;
    let glyphs = super::panel_border_chars();
    let right = left + panel_width as i32 - 1;
    let bottom = top + panel_height as i32 - 1;

    // Draw border
    put_cell(buffer, top, left, glyphs.tl, border_fg);
    put_cell(buffer, top, right, glyphs.tr, border_fg);
    put_cell(buffer, bottom, left, glyphs.bl, border_fg);
    put_cell(buffer, bottom, right, glyphs.br, border_fg);
    for c in (left + 1)..right {
        put_cell(buffer, top, c, glyphs.h, border_fg);
        put_cell(buffer, bottom, c, glyphs.h, border_fg);
    }
    for r in (top + 1)..bottom {
        put_cell(buffer, r, left, glyphs.v, border_fg);
        put_cell(buffer, r, right, glyphs.v, border_fg);
    }
    put_text(buffer, top, left + 1, " Buildings ", border_fg);

    let inner_left = left + 1;
    let content_top = top + 1;

    let total = HavenRoomId::ALL.len();
    let visible = (bottom - content_top).max(0) as usize;
    let offset = scroll_offset(total, visible, selected_room);
    // The arrows of a list that scrolls take the last column.
    let text_right = if visible < total { right - 1 } else { right };
    let step = indent_step(haven, (text_right - inner_left).max(0) as usize);

    let rooms = HavenRoomId::ALL.iter().enumerate();
    for (row, (i, room)) in (content_top..bottom).zip(rooms.skip(offset)) {
        let tier = haven.room_tier(*room);
        let unlocked = haven.is_room_unlocked(*room);
        let is_selected = i == selected_room;

        let max_t = room.max_tier();
        let tier_str: String = (1..=max_t)
            .map(|t| if tier >= t { "\u{2605}" } else { "\u{00b7}" })
            .collect::<Vec<_>>()
            .join("");

        let prefix = if is_selected { "\u{25b6} " } else { "  " };

        let style_fg = if !unlocked {
            Color::DarkGray
        } else if is_selected {
            Color::Cyan
        } else if tier > 0 {
            Color::Green
        } else {
            Color::White
        };

        let tier_fg = if tier > 0 {
            Color::Yellow
        } else {
            Color::DarkGray
        };

        let lock_indicator = if !unlocked { "\u{2716} " } else { "" };

        let mut col = inner_left;
        put_text(buffer, row, col, prefix, style_fg);
        col += prefix.chars().count() as i32;
        put_text(buffer, row, col, &tier_str, tier_fg);
        col += tier_str.chars().count() as i32;
        put_text(buffer, row, col, " ", style_fg);
        col += 1;
        let indent = " ".repeat(step * room_depth(*room));
        put_text(buffer, row, col, &indent, style_fg);
        col += indent.len() as i32;
        put_text(buffer, row, col, lock_indicator, Color::DarkGray);
        col += lock_indicator.chars().count() as i32;
        put_text_until(buffer, row, col, text_right, room.name(), style_fg);

        // Highlight selected row background
        if is_selected {
            let highlight_bg = Color::Rgb(30, 22, 12);
            let row_usize = row as usize;
            if row_usize < buffer.len() {
                for c in (inner_left as usize)..((right) as usize) {
                    if c < buffer[row_usize].len() {
                        buffer[row_usize][c].bg = highlight_bg;
                    }
                }
            }
        }
    }
    let more_below = offset + visible < total;
    put_scroll_arrows(
        buffer,
        right - 1,
        content_top,
        bottom,
        offset > 0,
        more_below,
    );
}

/// Simple word-wrap: break text into lines that fit within `max_width` characters.
pub(super) fn word_wrap(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();
    for word in text.split_whitespace() {
        if current_line.is_empty() {
            current_line = word.to_string();
        } else if current_line.chars().count() + 1 + word.chars().count() <= max_width {
            current_line.push(' ');
            current_line.push_str(word);
        } else {
            lines.push(current_line);
            current_line = word.to_string();
        }
    }
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    lines
}
