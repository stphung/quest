//! Time Vault overlay UI.
//!
//! Displays a two-panel overlay for browsing save branches
//! and their snapshots. Players can restore, fork, and manage saves.

use crate::core::clock::UtcTime;
use crate::history::cloud::HeroSummary;
use crate::history::types::{CommitInfo, TimelineInfo};
use crate::ui::responsive::LayoutContext;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use super::list_scroll::{put_scroll_arrows, scroll_offset};
use super::scene_fx::{
    current_millis, display_width, hash2d, lerp_rgb, paint_vertical_gradient, put_cell, put_text,
    render_buffer, SceneCell,
};

/// Temporal backdrop: dark navy top.
const VAULT_TOP_RGB: (u8, u8, u8) = (8, 12, 35);
/// Temporal backdrop: near-black bottom.
const VAULT_BOTTOM_RGB: (u8, u8, u8) = (3, 5, 15);
/// Dim cyan for timeline graph lines.
const TIMELINE_DIM: Color = Color::Rgb(40, 80, 120);
/// Number of drifting particles.
const PARTICLE_COUNT: usize = 5;
/// Particle drift speed (lower = slower).
const PARTICLE_SPEED: f64 = 0.8;

/// Usual width of the timeline list. Fits every name a player can type.
const BRANCH_PANEL_WIDTH: usize = 20;
/// Column in the timeline list where the names start.
const BRANCH_NAME_X: usize = 4;
/// Columns that a wider timeline list leaves for the snapshots: what they have
/// in an 80-column terminal, where the stats of a late-game hero just fit.
const SNAPSHOT_PANEL_WIDTH: usize = 53;
/// Columns that a long title leaves for the cloud status. Fits every status
/// but those that name the repo or explain an error.
const CLOUD_STATUS_WIDTH: usize = 17;
/// Rows that the panels keep when a message is shown below them: their titles
/// and the first timelines.
const MIN_PANEL_HEIGHT: usize = 4;
/// Width of the date and time that end the name of a backup, as in
/// `backup-main-20261224-1430`.
const BACKUP_TIME_WIDTH: usize = 13;

/// How long the conflict dialog ignores keys after it opens. A held key starts
/// to repeat after 660 ms on some systems, and must not count as a new press.
const CONFLICT_KEY_DELAY_MS: u128 = 750;

/// Which panel has keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelFocus {
    Left,
    Right,
}

/// The current interaction mode of the Time Vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserMode {
    /// Normal browsing — arrow keys navigate, Tab switches focus.
    Browse,
    /// Waiting for confirmation to restore the selected commit.
    ConfirmRestore,
    /// Waiting for confirmation to delete the selected branch (type name to confirm).
    ConfirmDelete { branch_name: String },
    /// Waiting for confirmation to switch to the selected branch.
    ConfirmSwitch,
    /// Typing a name for a new forked branch.
    NamingFork { commit_id: String },
    /// Typing a GitHub PAT to link the account.
    LinkingCloud,
    /// Selecting a repo after token validation.
    SelectingRepo,
    /// Waiting for confirmation to push to cloud.
    ConfirmPush,
    /// Waiting for confirmation to pull from cloud.
    ConfirmPull,
    /// Waiting for confirmation to unlink cloud.
    ConfirmUnlink,
    /// Typing a new PAT to replace the expired/current one.
    UpdatingToken,
    /// Divergence detected — player must choose resolution.
    DivergenceResolution,
    /// GitHub submenu — Push, Pull, Repo, Token, Unlink.
    GitHubMenu,
}

/// Context about the source commit when forking a new branch.
#[derive(Debug, Clone)]
pub struct ForkSource {
    /// Name of the branch being forked from.
    pub branch_name: String,
    /// The commit being forked from.
    pub commit: CommitInfo,
    /// True if forking from the branch tip (head), false if from a specific commit.
    pub is_branch_tip: bool,
}

/// UI state for the Time Vault overlay.
pub struct TimeVaultState {
    pub branches: Vec<TimelineInfo>,
    pub selected_branch: usize,
    pub commits: Vec<CommitInfo>,
    pub selected_commit: usize,
    pub focus: PanelFocus,
    pub mode: BrowserMode,
    pub fork_name_input: String,
    pub fork_name_error: Option<String>,
    pub fork_source: Option<ForkSource>,
    pub delete_confirm_input: String,
    pub cloud_status: crate::history::cloud::CloudStatus,
    pub cloud_username: Option<String>,
    pub cloud_token_input: String,
    pub cloud_repo_input: String,
    pub cloud_link_field: u8, // 0 = token, 1 = repo name
    pub cloud_token_error: Option<String>,
    /// Validated token stored while selecting a repo.
    pub cloud_validated_token: Option<String>,
    /// Existing repos fetched from GitHub for selection.
    pub cloud_repos: Vec<crate::history::cloud::RepoInfo>,
    /// Selected index in the repo list (last item = "create new").
    pub cloud_repo_selected: usize,
    /// Visibility toggle for new repo creation (default: private).
    pub cloud_new_repo_private: bool,
    /// The conflict that [`BrowserMode::DivergenceResolution`] asks about.
    pub cloud_divergence: Option<crate::history::cloud::BranchDivergence>,
    /// A conflict came up while another dialog was open. Ask once it is closed.
    pub conflict_waiting: bool,
    /// Why the last action failed. Shown until the next key.
    pub error: Option<String>,
    /// What happened to the snapshots without the player's doing. Shown until
    /// the vault is closed.
    pub news: Option<String>,
    /// Why the last snapshot failed. Shown until one succeeds.
    pub snapshot_error: Option<String>,
    /// A cloud operation is running. A conflict can't be settled meanwhile,
    /// because the versions may be about to change.
    pub cloud_busy: bool,
    /// When the conflict dialog last opened or ignored a key.
    pub conflict_keys_since: u128,
    /// Name of the currently linked repo (for highlighting in the picker).
    pub cloud_current_repo: Option<String>,
    /// Selected item in the GitHub submenu (0=Push, 1=Pull, 2=Repo, 3=Token, 4=Unlink).
    pub github_menu_selected: usize,
}

impl TimeVaultState {
    pub fn new(branches: Vec<TimelineInfo>, commits: Vec<CommitInfo>) -> Self {
        Self {
            branches,
            selected_branch: 0,
            commits,
            selected_commit: 0,
            focus: PanelFocus::Left,
            mode: BrowserMode::Browse,
            fork_name_input: String::new(),
            fork_name_error: None,
            fork_source: None,
            delete_confirm_input: String::new(),
            cloud_status: crate::history::cloud::CloudStatus::Offline,
            cloud_username: None,
            cloud_token_input: String::new(),
            cloud_repo_input: crate::history::cloud::DEFAULT_REPO_NAME.to_string(),
            cloud_link_field: 0,
            cloud_token_error: None,
            cloud_validated_token: None,
            cloud_repos: Vec::new(),
            cloud_repo_selected: 0,
            cloud_new_repo_private: true,
            cloud_divergence: None,
            conflict_waiting: false,
            error: None,
            news: None,
            snapshot_error: None,
            cloud_busy: false,
            conflict_keys_since: 0,
            cloud_current_repo: None,
            github_menu_selected: 0,
        }
    }

    /// Whether the player can link a cloud, because none is linked. The status
    /// alone doesn't tell: it is an error after a first link that failed.
    pub fn can_link_cloud(&self) -> bool {
        use crate::history::cloud::CloudStatus;
        match self.cloud_status {
            CloudStatus::Offline => true,
            CloudStatus::Error(_) | CloudStatus::TokenExpired => self.cloud_current_repo.is_none(),
            CloudStatus::Linked | CloudStatus::Syncing | CloudStatus::OutOfSync => false,
        }
    }

    /// Ask the player how to settle a conflict with the cloud.
    ///
    /// Sync results arrive at any time. While another dialog is open, the
    /// question waits: `cloud_ops::ask_about_waiting_conflict()` asks it later.
    pub fn ask_about(&mut self, divergence: crate::history::cloud::BranchDivergence) {
        if !matches!(
            self.mode,
            BrowserMode::Browse | BrowserMode::DivergenceResolution
        ) {
            self.conflict_waiting = true;
            return;
        }
        self.cloud_divergence = Some(divergence);
        self.mode = BrowserMode::DivergenceResolution;
        self.conflict_keys_since = current_millis();
    }

    /// No conflict is left, so take back the question if it is still open.
    pub fn conflict_settled(&mut self) {
        self.conflict_waiting = false;
        self.cloud_divergence = None;
        if self.mode == BrowserMode::DivergenceResolution {
            self.mode = BrowserMode::Browse;
        }
    }

    /// Whether the conflict dialog should ignore a key pressed now.
    ///
    /// A key pressed right after the dialog appeared was meant for whatever was
    /// on screen before, and one key can discard a timeline. Each ignored key
    /// starts the wait again, so typing on or holding a key answers nothing.
    pub fn ignores_conflict_key(&mut self) -> bool {
        let now = current_millis();
        let ignore = now.saturating_sub(self.conflict_keys_since) < CONFLICT_KEY_DELAY_MS;
        if ignore {
            self.conflict_keys_since = now;
        }
        ignore
    }

    /// Name of the currently selected branch, if any.
    pub fn selected_branch_name(&self) -> Option<&str> {
        self.branches
            .get(self.selected_branch)
            .map(|b| b.name.as_str())
    }

    /// Short SHA of the currently selected commit, if any.
    pub fn selected_commit_id(&self) -> Option<&str> {
        self.commits
            .get(self.selected_commit)
            .map(|c| c.id.as_str())
    }

    /// Whether the selected branch is "main".
    pub fn selected_branch_is_main(&self) -> bool {
        self.selected_branch_name() == Some("main")
    }

    /// Whether the selected branch is the currently active branch.
    pub fn selected_branch_is_active(&self) -> bool {
        self.branches
            .get(self.selected_branch)
            .is_some_and(|b| b.is_active)
    }
}

/// Paint the temporal vault backdrop: dark gradient with slow-drifting cyan particles.
fn paint_vault_backdrop(buffer: &mut [Vec<SceneCell>], millis: u128) {
    let height = buffer.len();
    if height == 0 {
        return;
    }
    let width = buffer[0].len();

    // 1. Background gradient (top to bottom)
    paint_vertical_gradient(buffer, VAULT_TOP_RGB, VAULT_BOTTOM_RGB);

    // 2. Subtle particles drifting downward
    let particle_chars: &[char] = &['\u{00b7}', '\u{2022}', '\u{2726}'];
    let particle_hot: (u8, u8, u8) = (80, 160, 220);
    let particle_cool: (u8, u8, u8) = (20, 40, 80);
    for i in 0..PARTICLE_COUNT {
        let seed = hash2d(i, 0);
        let col = (seed as usize) % width;
        let ch = particle_chars[(hash2d(i, 1) as usize) % particle_chars.len()];

        let phase_offset = (seed as f64) * 0.73;
        let pos = (phase_offset + millis as f64 * PARTICLE_SPEED / 1000.0) % height as f64;
        let row = pos as i32;

        let t = pos / height.max(1) as f64;
        let rgb = lerp_rgb(particle_hot, particle_cool, t);
        put_cell(buffer, row, col as i32, ch, Color::Rgb(rgb.0, rgb.1, rgb.2));
    }

    // 3. Faint temporal shimmer
    let flash_phase = (millis / 120) as usize;
    for i in 0..2 {
        let seed = hash2d(flash_phase.wrapping_add(i), 99);
        let row = (seed as usize) % height;
        let col = (hash2d(flash_phase.wrapping_add(i), 111) as usize) % width;
        let brightness = 40 + ((seed % 30) as u8);
        put_cell(
            buffer,
            row as i32,
            col as i32,
            '\u{00b7}',
            Color::Rgb(brightness, brightness + 30, brightness + 80),
        );
    }
}

/// Map a commit message to an event-type icon and color.
fn event_icon_color(message: &str) -> (&'static str, Color) {
    let desc = message.split(" | ").next().unwrap_or(message);
    if desc.starts_with("Defeated") {
        ("\u{2694}", Color::LightRed) // ⚔
    } else if desc.starts_with("Prestige") {
        ("\u{2605}", Color::Rgb(255, 215, 0)) // ★ gold
    } else if desc.starts_with("Won ") {
        ("\u{265f}", Color::Magenta) // ♟
    } else if desc.starts_with("Completed") {
        ("\u{25c6}", Color::Green) // ◆
    } else if desc.starts_with("Caught") || desc.starts_with("Fishing") {
        ("~", Color::Blue)
    } else if desc.starts_with("Built") || desc.starts_with("Upgraded") {
        ("\u{2302}", Color::Yellow) // ⌂
    } else if desc.starts_with("Enhanced") {
        ("\u{2692}", Color::Cyan) // ⚒
    } else if desc.starts_with("Achievement") {
        ("\u{2726}", Color::White) // ✦
    } else if desc.starts_with("Chrono Surge") {
        ("\u{23e9}", Color::Cyan) // ⏩
    } else {
        ("\u{00b7}", Color::DarkGray) // ·
    }
}

/// A snapshot's date and time, in the player's time zone.
fn local_datetime(secs: i64) -> String {
    match UtcTime::from_secs(secs) {
        Some(time) => time.format_local("%b %d, %Y  %l:%M %p"),
        None => "Unknown".to_string(),
    }
}

/// Shorten a timeline name to at most `max` columns by cutting out its middle.
///
/// The end stays, because that is where the names of two backups differ.
fn shorten_name(name: &str, max: usize) -> String {
    if display_width(name) <= max {
        return name.to_string();
    }
    let Some(room) = max.checked_sub(1) else {
        return String::new();
    };
    let tail = take_columns(name.chars().rev(), room.min(BACKUP_TIME_WIDTH));
    let head = take_columns(name.chars(), room - display_width(&tail));
    let tail: String = tail.chars().rev().collect();
    format!("{head}\u{2026}{tail}")
}

/// The leading characters that fit in `max` columns.
fn take_columns(chars: impl Iterator<Item = char>, max: usize) -> String {
    let mut text = String::new();
    for ch in chars {
        text.push(ch);
        if display_width(&text) > max {
            text.pop();
            break;
        }
    }
    text
}

/// Shorten a text to at most `max` columns by cutting off its end.
fn shorten_end(text: &str, max: usize) -> String {
    if display_width(text) <= max {
        return text.to_string();
    }
    match max.checked_sub(1) {
        Some(room) => take_columns(text.chars(), room) + "\u{2026}",
        None => String::new(),
    }
}

/// A GitHub token with only its last four characters readable.
pub fn mask_token(token: &str) -> String {
    // Counted in characters: players can type any letter, and cutting one in
    // the middle panics.
    let hidden = token.chars().count().saturating_sub(4);
    let end = token.chars().skip(hidden);
    std::iter::repeat_n('\u{2022}', hidden).chain(end).collect()
}

/// Break a timeline name into lines of at most `max` columns, after a separator
/// if possible.
fn wrap_name(name: &str, max: usize) -> Vec<String> {
    wrap_after(&['-', '_', '/'], name, max)
}

/// Break a text into lines of at most `max` columns, after one of the
/// separators if possible.
fn wrap_after(separators: &[char], text: &str, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for part in text.split_inclusive(separators) {
        if display_width(&line) + display_width(part) > max {
            lines.push(std::mem::take(&mut line));
        }
        for ch in part.chars() {
            line.push(ch);
            if display_width(&line) > max {
                line.pop();
                lines.push(std::mem::replace(&mut line, ch.to_string()));
            }
        }
    }
    lines.push(line);
    lines.retain(|line| !line.is_empty());
    lines
}

/// `before`, `name`, and `after` on one line, with the name shortened if the
/// line would be wider than `max` columns.
fn line_with_name(before: &str, name: &str, after: &str, max: usize) -> String {
    let room = max.saturating_sub(display_width(before) + display_width(after));
    format!("{before}{}{after}", shorten_name(name, room))
}

/// Render the Time Vault overlay.
pub fn draw_time_vault(
    frame: &mut Frame,
    area: Rect,
    state: &TimeVaultState,
    _layout_ctx: &LayoutContext,
) {
    // Full-screen overlay with padding
    let w = area.width.saturating_sub(4).min(90);
    let h = area.height.saturating_sub(4);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    let overlay_area = Rect::new(x, y, w, h);

    frame.render_widget(Clear, overlay_area);

    // Render bordered block first to get inner area
    let outer_block = Block::default()
        .title(
            Line::from(Span::styled(
                " TIME VAULT ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        )
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Double)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = outer_block.inner(overlay_area);
    frame.render_widget(outer_block, overlay_area);

    // Buffer dimensions (inner minus 1 row for controls bar)
    let buf_w = inner.width as usize;
    let buf_h = inner.height.saturating_sub(1) as usize;
    if buf_w < 10 || buf_h < 5 {
        return;
    }

    let mut buffer = vec![vec![SceneCell::default(); buf_w]; buf_h];
    let millis = current_millis();
    paint_vault_backdrop(&mut buffer, millis);

    // Layout: branch panel on the left, snapshot panel on the right
    let branch_width = branch_panel_width(state, buf_w);
    let snap_x = branch_width + 1; // 1 col gap
    let snap_w = buf_w.saturating_sub(snap_x);

    let notice = notice_lines(state, snap_w, buf_w, buf_h);
    let (panels, notice_rows) = buffer.split_at_mut(buf_h - notice.len());
    paint_branch_panel(panels, state, branch_width);
    paint_snapshot_panel(panels, state, snap_x, snap_w);
    paint_notice(notice_rows, &notice);

    // Overlay confirmation dialog when not browsing
    if state.mode != BrowserMode::Browse {
        paint_confirm_dialog(&mut buffer, state);
    }

    // Render the scene buffer into the inner area (above controls)
    let buffer_area = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(1),
    );
    render_buffer(frame, buffer_area, &buffer);

    // Controls bar at the bottom
    let controls_area = Rect::new(
        inner.x,
        inner.y + inner.height.saturating_sub(1),
        inner.width,
        1,
    );
    draw_controls(frame, controls_area, state);
}

/// What went wrong, for the rows below the panels. Those are the only place
/// with enough room for a whole message.
fn notice_lines(
    state: &TimeVaultState,
    snapshot_width: usize,
    width: usize,
    height: usize,
) -> Vec<String> {
    use crate::history::cloud::{explain_cloud_error, CloudStatus};
    let text = [&state.error, &state.news, &state.snapshot_error];
    let text = text.into_iter().flatten().next();
    let message = match (text, &state.cloud_status) {
        (Some(text), _) => text.clone(),
        // Nothing to add if the message fits next to the title.
        (None, CloudStatus::Error(_)) if cloud_status_fits(state, snapshot_width) => String::new(),
        (None, CloudStatus::Error(error)) => explain_cloud_error(error),
        _ => String::new(),
    };
    // One column is free on both sides. The space after the last word of a row
    // may be in it.
    let lines = wrap_after(&[' ', '/', '\\'], &message, width.saturating_sub(2));
    let room = height.saturating_sub(MIN_PANEL_HEIGHT);
    let cut = lines.len() > room;
    let mut lines: Vec<String> = lines.into_iter().take(room).collect();
    if let (true, Some(last)) = (cut, lines.last_mut()) {
        *last = shorten_end(&format!("{last}\u{2026}"), width.saturating_sub(1));
    }
    lines
}

/// Paint the rows below the panels. The backdrop must not show between words.
fn paint_notice(rows: &mut [Vec<SceneCell>], lines: &[String]) {
    for (row, line) in lines.iter().enumerate() {
        for cell in rows[row].iter_mut() {
            cell.ch = ' ';
        }
        put_text(rows, row as i32, 1, line, Color::Red);
    }
}

/// Width of the timeline list: wide enough for every name, as long as the
/// snapshots next to it keep enough room.
fn branch_panel_width(state: &TimeVaultState, buf_w: usize) -> usize {
    let names = state.branches.iter().map(|b| display_width(&b.name));
    let wanted = BRANCH_NAME_X + names.max().unwrap_or(0);
    let room = buf_w.saturating_sub(SNAPSHOT_PANEL_WIDTH + 1);
    wanted.min(room).max(BRANCH_PANEL_WIDTH.min(buf_w / 3))
}

/// Paint the branch list into the scene buffer.
fn paint_branch_panel(buffer: &mut [Vec<SceneCell>], state: &TimeVaultState, width: usize) {
    let height = buffer.len();
    let focused = state.focus == PanelFocus::Left;

    // Panel title
    let title_color = if focused { Color::Cyan } else { Color::White };
    put_text(buffer, 0, 1, "Branches", title_color);

    // Thin separator
    let sep_color = if focused {
        Color::Rgb(40, 80, 120)
    } else {
        Color::DarkGray
    };
    let sep: String = "\u{2500}".repeat(width.saturating_sub(1));
    put_text(buffer, 1, 0, &sep, sep_color);

    // Branch list
    let name_width = width.saturating_sub(BRANCH_NAME_X);
    let list_rows = height.saturating_sub(2);
    let spare_rows = list_rows.saturating_sub(state.branches.len());
    let offset = scroll_offset(state.branches.len(), list_rows, state.selected_branch);
    let mut next_row = 2;
    for (i, branch) in state.branches.iter().enumerate().skip(offset) {
        let row = next_row as i32;
        if next_row >= height {
            break;
        }

        let is_selected = i == state.selected_branch;

        // Show the whole name of the selected branch, on several rows if that
        // doesn't push another branch off the list.
        let mut name_lines = vec![shorten_name(&branch.name, name_width)];
        if is_selected && name_lines[0] != branch.name {
            let whole_name = wrap_name(&branch.name, name_width);
            if whole_name.len() <= 1 + spare_rows {
                name_lines = whole_name;
            }
        }
        next_row += name_lines.len();

        // Highlight background for selected rows
        if is_selected && focused {
            let highlight_bg = Color::Rgb(25, 40, 80);
            for row_cells in buffer.iter_mut().take(next_row).skip(row as usize) {
                for cell in row_cells.iter_mut().take(width) {
                    cell.bg = highlight_bg;
                }
            }
        }

        let marker = if branch.is_active {
            "\u{25cf}" // ● active
        } else {
            "\u{25cb}" // ○ inactive
        };

        let marker_color = if branch.is_active {
            Color::Green
        } else if is_selected {
            Color::Yellow
        } else {
            Color::DarkGray
        };
        let name_style = if is_selected {
            Color::Yellow
        } else if branch.is_active {
            Color::Green
        } else {
            Color::White
        };

        put_text(buffer, row, 1, marker, marker_color);
        for (line_row, line) in (row..).zip(&name_lines) {
            let line = format!(" {line}");
            put_text(
                buffer,
                line_row,
                BRANCH_NAME_X as i32 - 1,
                &line,
                name_style,
            );
        }
    }

    // The names can fill the panel, so the arrows are in the gap next to it.
    let more_below = offset + list_rows < state.branches.len();
    put_scroll_arrows(
        buffer,
        width as i32,
        2,
        height as i32,
        offset > 0,
        more_below,
    );
}

/// Title of the snapshot panel in at most `max` columns. It names the timeline
/// that the snapshots belong to, unless not even the time of a backup fits.
fn snapshot_title(state: &TimeVaultState, max: usize) -> String {
    let name = state.selected_branch_name().unwrap_or("?");
    if !state.selected_branch_is_active() {
        let title = format!("Snapshots (viewing: {name})");
        if display_width(&title) <= max {
            return title;
        }
    }
    let room = max.saturating_sub("Snapshots ()".len());
    if room < display_width(name).min(1 + BACKUP_TIME_WIDTH) {
        return "Snapshots".to_string();
    }
    line_with_name("Snapshots (", name, ")", max)
}

/// The title of the snapshot panel, and how many columns it leaves for the
/// cloud status.
fn title_and_status_room(state: &TimeVaultState, status: &str, width: usize) -> (String, usize) {
    let status_room = display_width(status).min(CLOUD_STATUS_WIDTH) + 2; // 1 col gap on both sides
    let title = snapshot_title(state, width.saturating_sub(1 + status_room));
    let room = width.saturating_sub(3 + display_width(&title));
    (title, room)
}

/// Whether the whole cloud status fits next to the title.
fn cloud_status_fits(state: &TimeVaultState, width: usize) -> bool {
    let (status, _) = cloud_status_label(state);
    display_width(&status) <= title_and_status_room(state, &status, width).1
}

/// The suffix describes one hero even though the snapshot holds the whole roster.
/// Initial and older snapshots may have no name.
fn snapshot_hero(message: &str) -> Option<&str> {
    let (_, suffix) = message.split_once(" | ")?;
    let (_, name) = suffix.split_once(" @")?;
    Some(name.trim()).filter(|name| !name.is_empty())
}

/// Keep the local time legible beside the name. The confirmation always
/// shows the full date, even when only the time fits on the card.
fn snapshot_detail(commit: &CommitInfo, width: usize) -> String {
    let mut date = local_datetime(commit.timestamp);
    let Some(name) = snapshot_hero(&commit.message) else {
        return date;
    };
    if display_width(name) + 3 + display_width(&date) > width {
        if let Some(time) = UtcTime::from_secs(commit.timestamp) {
            date = time.format_local(if width >= 24 { "%b %d %H:%M" } else { "%H:%M" });
        }
    }
    let name = shorten_end(name, width.saturating_sub(3 + display_width(&date)));
    format!("{name} · {date}")
}

/// Paint the snapshot timeline into the scene buffer.
fn paint_snapshot_panel(
    buffer: &mut [Vec<SceneCell>],
    state: &TimeVaultState,
    x_offset: usize,
    width: usize,
) {
    use crate::history::cloud::CloudStatus;
    let height = buffer.len();
    let focused = state.focus == PanelFocus::Right;

    // Panel title — shows which branch is being viewed
    let title_color = if focused { Color::Cyan } else { Color::White };
    let (mut status, status_color) = cloud_status_label(state);
    let (title, status_room) = title_and_status_room(state, &status, width);
    put_text(buffer, 0, x_offset as i32 + 1, &title, title_color);
    if matches!(state.cloud_status, CloudStatus::Error(_)) && !cloud_status_fits(state, width) {
        status = "\u{2601} \u{2717} cloud error".to_string(); // The rest is below the panels.
    }

    // Cloud status in the top-right corner, in what the title leaves
    let status = shorten_end(&status, status_room);
    let status_x = (x_offset + width).saturating_sub(display_width(&status) + 1);
    put_text(buffer, 0, status_x as i32, &status, status_color);

    // Thin separator
    let sep_color = if focused {
        Color::Rgb(40, 80, 120)
    } else {
        Color::DarkGray
    };
    let sep: String = "\u{2500}".repeat(width.saturating_sub(1));
    put_text(buffer, 1, x_offset as i32, &sep, sep_color);

    if state.commits.is_empty() {
        put_text(
            buffer,
            3,
            x_offset as i32 + 2,
            "No snapshots yet",
            Color::DarkGray,
        );
        return;
    }

    // Each card: 4 rows (description, date, stats, separator)
    let card_height = 4usize;
    let available_rows = height.saturating_sub(2); // below title+sep
    let visible_cards = (available_rows / card_height).max(1);

    // Scroll so selected commit is visible
    let scroll_offset = if state.selected_commit >= visible_cards {
        state.selected_commit - visible_cards + 1
    } else {
        0
    };

    let x = x_offset as i32;
    let mut row = 2i32; // start below title + separator
    let total_visible = state.commits.len().saturating_sub(scroll_offset);

    for (vi, (i, commit)) in state
        .commits
        .iter()
        .enumerate()
        .skip(scroll_offset)
        .enumerate()
    {
        if row + 3 > height as i32 {
            break;
        }

        let is_selected = i == state.selected_commit;
        let is_last = vi == total_visible - 1 || row + 4 + 3 > height as i32;
        let (icon, icon_color) = event_icon_color(&commit.message);

        // Highlight background for selected card
        if is_selected && focused {
            let highlight_bg = Color::Rgb(25, 40, 80);
            for r in row..row + 3 {
                let r = r as usize;
                if r < height {
                    for col in x_offset..x_offset + width {
                        if col < buffer[r].len() {
                            buffer[r][col].bg = highlight_bg;
                        }
                    }
                }
            }
        }

        // Timeline node (always open — we are never "on" a commit)
        let node_color = if is_selected {
            Color::Yellow
        } else {
            Color::Cyan
        };
        put_text(buffer, row, x + 2, "\u{25cb}", node_color); // ○ open circle

        // Icon
        put_text(buffer, row, x + 4, icon, icon_color);

        // Description
        let desc = commit
            .message
            .split(" | ")
            .next()
            .unwrap_or(&commit.message);
        let desc_color = if is_selected {
            Color::Yellow
        } else {
            Color::White
        };
        let icon_width = super::scene_fx::display_width(icon);
        put_text(buffer, row, x + 4 + icon_width as i32 + 1, desc, desc_color);

        // Timeline connector for rows below
        let dim = if is_selected {
            Color::Yellow
        } else {
            Color::DarkGray
        };

        // Date line
        let connector = if is_last { " " } else { "\u{2502}" }; // vertical line
        put_text(buffer, row + 1, x + 2, connector, TIMELINE_DIM);
        let detail = snapshot_detail(commit, width.saturating_sub(6));
        put_text(buffer, row + 1, x + 6, &detail, dim);

        // Stats line
        let connector2 = if is_last { " " } else { "\u{2502}" }; // vertical line
        put_text(buffer, row + 2, x + 2, connector2, TIMELINE_DIM);
        let hours = commit.playtime / 3600;
        let minutes = (commit.playtime % 3600) / 60;
        let stats = format!(
            "{} \u{00b7} Lv{} \u{00b7} P{} \u{00b7} Zone {} \u{00b7} {}h {:02}m",
            commit.id, commit.level, commit.prestige, commit.zone, hours, minutes
        );
        put_text(buffer, row + 2, x + 6, &stats, dim);

        // Separator line (thin line with connector)
        if !is_last {
            put_text(buffer, row + 3, x + 2, "\u{2502}", TIMELINE_DIM); // vertical line
            let card_sep: String = "\u{2500}".repeat(width.saturating_sub(8));
            put_text(buffer, row + 3, x + 4, &card_sep, Color::Rgb(30, 50, 80));
        }

        row += card_height as i32;
    }
}

/// Describe one side of a conflict, one row for each hero.
///
/// The player can discard this version, so leave none out: a new hero must not
/// hide the one they have played for weeks. If there are more than `max_rows`,
/// the last row says how many are missing.
fn describe_version(label: &str, heroes: &[HeroSummary], max_rows: usize) -> Vec<String> {
    if heroes.is_empty() {
        return vec![format!("{label}no heroes")];
    }
    let row = |hero: &HeroSummary| {
        format!(
            "{} \u{00b7} Lv{} \u{00b7} P{} \u{00b7} {}h {:02}m",
            hero.character_name,
            hero.character_level,
            hero.prestige_rank,
            hero.play_time_seconds / 3600,
            (hero.play_time_seconds % 3600) / 60,
        )
    };
    let mut rows: Vec<String> = heroes.iter().map(row).collect();
    if rows.len() > max_rows {
        rows.truncate(max_rows.saturating_sub(1));
        rows.push(match heroes.len() - rows.len() {
            all if all == heroes.len() => format!("{all} heroes"),
            missing => format!("+{missing} more"),
        });
    }
    let indent = " ".repeat(label.len());
    let labels = std::iter::once(label).chain(std::iter::repeat(indent.as_str()));
    labels
        .zip(rows)
        .map(|(l, row)| format!("{l}{row}"))
        .collect()
}

/// A row of a dialog: pieces of text, each with its color.
type DialogRow = Vec<(String, Color)>;

/// The rows inside the border of the conflict dialog.
///
/// Each row fits into `max_w` columns if its heroes' names do. Uses the first
/// layout that fits into a scene of `scene_h` rows. The answers are always
/// there, because one of them can discard a timeline.
fn conflict_rows(state: &TimeVaultState, max_w: usize, scene_h: usize) -> Vec<DialogRow> {
    let Some(conflict) = &state.cloud_divergence else {
        return Vec::new();
    };
    let row = |text: String, color| vec![(text, color)];
    let versions = |local_rows, cloud_rows| -> Vec<DialogRow> {
        let local = describe_version("Local:  ", &conflict.local, local_rows);
        let cloud = describe_version("Cloud:  ", &conflict.cloud, cloud_rows);
        let local = local.into_iter().map(|text| row(text, Color::White));
        let cloud = cloud.into_iter().map(|text| row(text, Color::Cyan));
        local.chain(cloud).collect()
    };
    // Only Esc works while something else runs.
    let answer = |key: &str, text: &str| {
        let color = if state.cloud_busy && key != "[Esc]" {
            Color::DarkGray
        } else {
            Color::Cyan
        };
        vec![
            (key.to_string(), color),
            (format!(" {text}"), Color::DarkGray),
        ]
    };
    let title = if state.cloud_busy {
        "Saves have diverged. Syncing, please wait."
    } else {
        "Saves have diverged from cloud"
    };
    let title = row(title.to_string(), Color::Yellow);
    let branch = line_with_name("Branch: ", &conflict.branch_name, "", max_w);
    let branch = row(branch, Color::White);
    let answers = [
        answer("[K]", "Keep my saves, upload to cloud"),
        answer("[C]", "Use cloud saves, discard mine"),
        answer("[B]", "Keep both (create backup branch)"),
        answer("[Esc]", "Cancel"),
    ];

    let all = versions(usize::MAX, usize::MAX);
    for gap in [&[Vec::new()][..], &[]] {
        let mut rows = vec![Vec::new(), title.clone()];
        rows.extend_from_slice(gap);
        rows.push(branch.clone());
        rows.extend_from_slice(&all);
        rows.extend_from_slice(gap);
        rows.extend_from_slice(&answers);
        if rows.len() + 4 <= scene_h {
            return rows; // with a border, and a row of the vault around it
        }
    }

    // A small window: short answers, side by side.
    let title = if state.cloud_busy {
        "Syncing, please wait."
    } else {
        "Keep which saves?"
    };
    let mut answers: Vec<DialogRow> = Vec::new();
    for (key, text) in [
        ("[K]", "Mine"),
        ("[C]", "Cloud"),
        ("[B]", "Both"),
        ("[Esc]", "Cancel"),
    ] {
        let next = answer(key, text);
        match answers.last_mut() {
            Some(last) if row_width(last) + 2 + row_width(&next) <= max_w => {
                last.push(("  ".to_string(), Color::DarkGray));
                last.extend(next);
            }
            _ => answers.push(next),
        }
    }
    let room = scene_h.saturating_sub(2 + 2 + answers.len());
    let local_rows = (room / 2).max(room.saturating_sub(conflict.cloud.len().max(1)));
    let local_rows = local_rows.min(conflict.local.len().max(1));
    let mut rows = vec![row(title.to_string(), Color::Yellow), branch];
    rows.extend(versions(local_rows, room - local_rows.min(room)));
    rows.truncate(2 + room);
    rows.extend(answers);
    rows
}

/// `text`, with an ellipsis if it is wider than `max_w`.
fn shorten(text: &str, max_w: usize) -> String {
    if display_width(text) <= max_w {
        return text.to_string();
    }
    let mut short = String::new();
    for ch in text.chars() {
        if display_width(&short) + display_width(&ch.to_string()) >= max_w {
            break;
        }
        short.push(ch);
    }
    if max_w > 0 {
        short.push('\u{2026}');
    }
    short
}

fn row_width(row: &DialogRow) -> usize {
    row.iter().map(|(text, _)| display_width(text)).sum()
}

/// Paint a centered confirmation dialog into the scene buffer.
fn paint_confirm_dialog(buffer: &mut [Vec<SceneCell>], state: &TimeVaultState) {
    let buf_h = buffer.len();
    if buf_h == 0 {
        return;
    }
    let buf_w = buffer[0].len();

    // Dialog dimensions vary by mode
    let is_fork = matches!(state.mode, BrowserMode::NamingFork { .. });
    let is_cloud_wide = matches!(
        state.mode,
        BrowserMode::LinkingCloud
            | BrowserMode::SelectingRepo
            | BrowserMode::UpdatingToken
            | BrowserMode::DivergenceResolution
            | BrowserMode::GitHubMenu
    );
    let base_w = if is_fork || is_cloud_wide {
        56usize
    } else {
        44usize
    };
    let max_w = buf_w.saturating_sub(4);
    let is_conflict = state.mode == BrowserMode::DivergenceResolution;
    let conflict = if is_conflict {
        conflict_rows(state, max_w.saturating_sub(6), buf_h)
    } else {
        Vec::new()
    };
    let conflict_w = conflict.iter().map(row_width).max();
    let base_w = base_w.max(conflict_w.unwrap_or(0) + 6); // border + padding

    // At 40×16 the restore warning and both keys need every available row.
    let full_height = is_conflict || state.mode == BrowserMode::ConfirmRestore;
    let max_h = buf_h.saturating_sub(if full_height { 0 } else { 2 });

    // The line that names a branch, as the text before, the name, and the text
    // after. The dialog grows to fit it, up to the width of the overlay.
    let (before, name, after) = match &state.mode {
        BrowserMode::ConfirmSwitch => {
            let name = state.selected_branch_name().unwrap_or("?");
            ("Switch to '", name, "'?")
        }
        BrowserMode::ConfirmDelete { branch_name } => {
            ("Type '", branch_name.as_str(), "' to confirm:")
        }
        BrowserMode::NamingFork { .. } => match &state.fork_source {
            Some(source) if source.is_branch_tip => {
                ("From HEAD of '", source.branch_name.as_str(), "':")
            }
            Some(source) => ("From commit on '", source.branch_name.as_str(), "':"),
            None => ("", "", ""),
        },
        _ => ("", "", ""),
    };
    let wanted_w = display_width(before) + display_width(name) + display_width(after);
    let dialog_w = base_w.max(wanted_w + 6).min(max_w);
    let text_w = dialog_w.saturating_sub(6); // inside border + padding
    let name_line = line_with_name(before, name, after, text_w);

    // To delete a branch, the player types its name, so show all of it.
    let delete_prompt = if wanted_w <= text_w {
        vec![name_line.clone()]
    } else {
        let mut lines = vec!["Type this name to confirm:".to_string()];
        lines.extend(wrap_name(name, text_w));
        lines
    };

    let dialog_h = match &state.mode {
        BrowserMode::ConfirmRestore => 13usize,
        BrowserMode::ConfirmSwitch => 10,
        BrowserMode::ConfirmDelete { .. } => 9 + delete_prompt.len(),
        BrowserMode::NamingFork { .. } => {
            if state.fork_name_error.is_some() {
                15
            } else {
                14
            }
        }
        BrowserMode::UpdatingToken => 11,
        BrowserMode::LinkingCloud => 12,
        BrowserMode::SelectingRepo => {
            // Content rows: title + subtitle + blank + repos + separator
            //   + create entry + (visibility if selected) + blank + controls
            //   + (blank + error if present).
            // dialog_h = content_rows + 3 (border + padding top/bottom).
            let repos = state.cloud_repos.len();
            let create_selected = state.cloud_repo_selected >= repos;
            let content = 3
                + repos
                + 1
                + 1
                + if create_selected { 1 } else { 0 }
                + 1
                + 1
                + if state.cloud_token_error.is_some() {
                    2
                } else {
                    0
                };
            (content + 3).min(24)
        }
        BrowserMode::ConfirmPush | BrowserMode::ConfirmPull | BrowserMode::ConfirmUnlink => 7,
        BrowserMode::GitHubMenu => 10,
        BrowserMode::DivergenceResolution => conflict.len() + 2,
        BrowserMode::Browse => return,
    }
    .min(max_h);

    // Center in buffer
    let dx = (buf_w.saturating_sub(dialog_w)) / 2;
    let dy = (buf_h.saturating_sub(dialog_h)) / 2;

    let bg = Color::Rgb(12, 16, 40);
    let border_color = Color::Cyan;

    // Fill background
    for row_cells in buffer.iter_mut().skip(dy).take(dialog_h) {
        for cell in row_cells.iter_mut().skip(dx).take(dialog_w) {
            *cell = SceneCell::new(' ', Color::Reset, bg);
        }
    }

    // Border (box-drawing characters)
    let top = dy as i32;
    let bottom = (dy + dialog_h - 1) as i32;
    let left = dx as i32;
    let right = (dx + dialog_w - 1) as i32;

    put_cell(buffer, top, left, '\u{250c}', border_color);
    put_cell(buffer, top, right, '\u{2510}', border_color);
    put_cell(buffer, bottom, left, '\u{2514}', border_color);
    put_cell(buffer, bottom, right, '\u{2518}', border_color);
    for col in (dx + 1)..(dx + dialog_w - 1) {
        put_cell(buffer, top, col as i32, '\u{2500}', border_color);
        put_cell(buffer, bottom, col as i32, '\u{2500}', border_color);
    }
    for row in (dy + 1)..(dy + dialog_h - 1) {
        put_cell(buffer, row as i32, left, '\u{2502}', border_color);
        put_cell(buffer, row as i32, right, '\u{2502}', border_color);
    }

    // Content area starts inside border + padding
    let cx = left + 3;
    let cy = top + 2;

    match &state.mode {
        BrowserMode::ConfirmRestore => {
            let padding = if dialog_h >= 11 { 2 } else { 1 };
            let prompt = top + padding;
            let details = prompt + 2 + i32::from(dialog_h >= 12);
            put_text(buffer, prompt, cx, "Replace all heroes and", Color::Yellow);
            put_text(buffer, prompt + 1, cx, "shared progress?", Color::Yellow);

            if let Some(commit) = state.commits.get(state.selected_commit) {
                let (icon, color) = event_icon_color(&commit.message);
                let desc = commit.message.split(" | ").next().unwrap_or_default();
                let offset = display_width(icon) + 1;
                put_text(buffer, details, cx, icon, color);
                put_text(
                    buffer,
                    details,
                    cx + offset as i32,
                    &shorten_end(desc, text_w.saturating_sub(offset)),
                    Color::White,
                );
                put_text(
                    buffer,
                    details + 1,
                    cx,
                    &local_datetime(commit.timestamp),
                    Color::DarkGray,
                );

                if let Some(name) = snapshot_hero(&commit.message) {
                    let label = shorten_end(&format!("Stats for {name}"), text_w);
                    put_text(buffer, details + 2, cx, &label, Color::White);
                }
                let hours = commit.playtime / 3600;
                let minutes = (commit.playtime % 3600) / 60;
                let stats = format!(
                    "Lv{} · P{} · Z{} · {hours}h{minutes:02}m",
                    commit.level, commit.prestige, commit.zone
                );
                put_text(
                    buffer,
                    details + 3,
                    cx,
                    &shorten_end(&stats, text_w),
                    Color::DarkGray,
                );
            }

            let keys = bottom - padding;
            let (confirm, cancel_x) = if text_w >= 30 {
                ("Confirm", 18)
            } else {
                ("Yes", 12)
            };
            put_text(buffer, keys, cx, "[Enter]", Color::Red);
            put_text(buffer, keys, cx + 8, confirm, Color::DarkGray);
            put_text(buffer, keys, cx + cancel_x, "[Esc]", Color::Green);
            put_text(buffer, keys, cx + cancel_x + 6, "Cancel", Color::DarkGray);
        }
        BrowserMode::ConfirmSwitch => {
            put_text(buffer, cy, cx, &name_line, Color::Yellow);

            if let Some(head) = state
                .branches
                .get(state.selected_branch)
                .and_then(|b| b.head_commit.as_ref())
            {
                let (icon, icon_color) = event_icon_color(&head.message);
                let desc = head.message.split(" | ").next().unwrap_or(&head.message);
                put_text(buffer, cy + 2, cx, icon, icon_color);
                let iw = super::scene_fx::display_width(icon);
                put_text(buffer, cy + 2, cx + iw as i32 + 1, desc, Color::Yellow);

                let datetime = local_datetime(head.timestamp);
                put_text(buffer, cy + 3, cx, &datetime, Color::DarkGray);

                let hours = head.playtime / 3600;
                let minutes = (head.playtime % 3600) / 60;
                let stats = format!(
                    "Lv{} \u{00b7} P{} \u{00b7} Zone {} \u{00b7} {}h {:02}m",
                    head.level, head.prestige, head.zone, hours, minutes
                );
                put_text(buffer, cy + 4, cx, &stats, Color::DarkGray);
            }

            put_text(buffer, cy + 6, cx, "[Enter]", Color::Red);
            put_text(buffer, cy + 6, cx + 8, "Confirm", Color::DarkGray);
            put_text(buffer, cy + 6, cx + 18, "[Esc]", Color::Green);
            put_text(buffer, cy + 6, cx + 24, "Cancel", Color::DarkGray);
        }
        BrowserMode::ConfirmDelete { branch_name } => {
            let title = line_with_name("Delete branch '", branch_name, "'?", text_w);
            put_text(buffer, cy, cx, &title, Color::Red);
            put_text(
                buffer,
                cy + 1,
                cx,
                "Local only. Cloud copies remain.",
                Color::DarkGray,
            );

            for (row, line) in (cy + 3..).zip(&delete_prompt) {
                put_text(buffer, row, cx, line, Color::DarkGray);
            }
            let input_row = cy + 3 + delete_prompt.len() as i32;
            let input_display = format!("{}_", state.delete_confirm_input);
            let input_display = shorten_name(&input_display, text_w);
            put_text(buffer, input_row, cx, &input_display, Color::Yellow);

            let ctrl_row = input_row + 2;
            put_text(buffer, ctrl_row, cx, "[Enter]", Color::Red);
            put_text(buffer, ctrl_row, cx + 8, "Delete", Color::DarkGray);
            put_text(buffer, ctrl_row, cx + 17, "[Esc]", Color::Green);
            put_text(buffer, ctrl_row, cx + 23, "Cancel", Color::DarkGray);
        }
        BrowserMode::NamingFork { .. } => {
            put_text(
                buffer,
                cy,
                cx,
                "Create branch and load snapshot",
                Color::White,
            );
            put_text(
                buffer,
                cy + 1,
                cx,
                "Old branch keeps its saves.",
                Color::DarkGray,
            );

            // Show fork source details
            if let Some(source) = &state.fork_source {
                put_text(buffer, cy + 2, cx, &name_line, Color::DarkGray);

                let (icon, icon_color) = event_icon_color(&source.commit.message);
                let desc = source
                    .commit
                    .message
                    .split(" | ")
                    .next()
                    .unwrap_or(&source.commit.message);
                put_text(buffer, cy + 3, cx, icon, icon_color);
                let iw = super::scene_fx::display_width(icon);
                put_text(buffer, cy + 3, cx + iw as i32 + 1, desc, Color::Yellow);

                let datetime = local_datetime(source.commit.timestamp);
                put_text(buffer, cy + 4, cx, &datetime, Color::DarkGray);

                let hours = source.commit.playtime / 3600;
                let minutes = (source.commit.playtime % 3600) / 60;
                let stats = format!(
                    "Lv{} \u{00b7} P{} \u{00b7} Zone {} \u{00b7} {}h {:02}m",
                    source.commit.level, source.commit.prestige, source.commit.zone, hours, minutes,
                );
                put_text(buffer, cy + 5, cx, &stats, Color::DarkGray);
            }

            let input_display = format!("Name: {}_", state.fork_name_input);
            put_text(buffer, cy + 7, cx, &input_display, Color::Yellow);

            let mut ctrl_row = cy + 9;
            if let Some(err) = &state.fork_name_error {
                put_text(buffer, cy + 8, cx, err, Color::Red);
                ctrl_row = cy + 10;
            }

            put_text(buffer, ctrl_row, cx, "[Enter]", Color::Cyan);
            put_text(buffer, ctrl_row, cx + 8, "Create", Color::DarkGray);
            put_text(buffer, ctrl_row, cx + 17, "[Esc]", Color::Cyan);
            put_text(buffer, ctrl_row, cx + 23, "Cancel", Color::DarkGray);
        }
        BrowserMode::UpdatingToken => {
            put_text(buffer, cy, cx, "Update Token", Color::White);
            put_text(
                buffer,
                cy + 2,
                cx,
                "Paste a new GitHub Personal Access Token:",
                Color::DarkGray,
            );

            put_text(buffer, cy + 4, cx, "Token:", Color::DarkGray);
            let masked = mask_token(&state.cloud_token_input) + "_";
            put_text(buffer, cy + 4, cx + 7, &masked, Color::Yellow);

            if let Some(ref err) = state.cloud_token_error {
                put_text(buffer, cy + 6, cx, err, Color::Red);
            }

            put_text(buffer, cy + 8, cx, "[Enter] Update", Color::Cyan);
            put_text(buffer, cy + 8, cx + 17, "[Esc] Cancel", Color::DarkGray);
        }
        BrowserMode::LinkingCloud => {
            put_text(buffer, cy, cx, "Link GitHub Account", Color::White);

            // PAT creation instructions.
            put_text(buffer, cy + 2, cx, "1.", Color::DarkGray);
            put_text(buffer, cy + 2, cx + 3, "Go to", Color::DarkGray);
            put_text(
                buffer,
                cy + 2,
                cx + 9,
                "github.com/settings/tokens",
                Color::Cyan,
            );
            put_text(
                buffer,
                cy + 3,
                cx + 3,
                "Tokens (classic) > Generate",
                Color::DarkGray,
            );
            put_text(buffer, cy + 4, cx, "2.", Color::DarkGray);
            put_text(buffer, cy + 4, cx + 3, "Select scope:", Color::DarkGray);
            put_text(buffer, cy + 4, cx + 17, "repo", Color::Yellow);
            put_text(buffer, cy + 5, cx, "3.", Color::DarkGray);
            put_text(buffer, cy + 5, cx + 3, "Paste token below", Color::DarkGray);

            // Token input.
            put_text(buffer, cy + 7, cx, "Token:", Color::DarkGray);
            let masked = mask_token(&state.cloud_token_input) + "_";
            put_text(buffer, cy + 7, cx + 7, &masked, Color::Yellow);

            let mut ctrl_row = cy + 9;
            if let Some(err) = &state.cloud_token_error {
                put_text(buffer, cy + 9, cx, err, Color::Red);
                ctrl_row = cy + 10;
            }

            put_text(buffer, ctrl_row, cx, "[Enter]", Color::Cyan);
            put_text(buffer, ctrl_row, cx + 8, "Next", Color::DarkGray);
            put_text(buffer, ctrl_row, cx + 15, "[Esc]", Color::Cyan);
            put_text(buffer, ctrl_row, cx + 21, "Cancel", Color::DarkGray);
        }
        BrowserMode::SelectingRepo => {
            put_text(buffer, cy, cx, "Select Repository", Color::White);
            put_text(
                buffer,
                cy + 1,
                cx,
                "Choose a repo or create new:",
                Color::DarkGray,
            );

            let mut row = cy + 3;
            for (i, repo) in state.cloud_repos.iter().enumerate() {
                let selected = i == state.cloud_repo_selected;
                let is_current = state
                    .cloud_current_repo
                    .as_ref()
                    .is_some_and(|c| c == &repo.name);
                let marker = if selected { "\u{25b8} " } else { "  " };
                let color = if selected {
                    Color::Yellow
                } else if is_current {
                    Color::Cyan
                } else {
                    Color::White
                };
                put_text(buffer, row, cx, marker, color);
                put_text(buffer, row, cx + 2, &repo.name, color);
                let badge_x = cx + 2 + repo.name.len() as i32 + 1;
                if repo.private {
                    put_text(buffer, row, badge_x, "\u{1f512} private", Color::DarkGray);
                } else {
                    put_text(buffer, row, badge_x, "\u{1f310} public", Color::Green);
                }
                if is_current {
                    let tag_x = badge_x + if repo.private { 10 } else { 9 };
                    put_text(buffer, row, tag_x, "(current)", Color::DarkGray);
                }
                row += 1;
            }

            // Blank separator before "Create new"
            row += 1;

            // "Create new" entry
            let create_idx = state.cloud_repos.len();
            let selected = state.cloud_repo_selected == create_idx;
            let marker = if selected { "\u{25b8} " } else { "  " };
            let color = if selected { Color::Yellow } else { Color::Cyan };
            put_text(buffer, row, cx, marker, color);
            if selected {
                put_text(buffer, row, cx + 2, "New: ", Color::Cyan);
                let val = format!("{}_", state.cloud_repo_input);
                put_text(buffer, row, cx + 7, &val, Color::Yellow);
                // Visibility tab switcher
                row += 1;
                put_text(buffer, row, cx + 4, "Visibility:", Color::DarkGray);
                if state.cloud_new_repo_private {
                    put_text(buffer, row, cx + 16, "[\u{1f512} Private]", Color::Yellow);
                    put_text(buffer, row, cx + 28, "\u{1f310} Public", Color::DarkGray);
                } else {
                    put_text(buffer, row, cx + 16, "\u{1f512} Private", Color::DarkGray);
                    put_text(buffer, row, cx + 27, "[\u{1f310} Public]", Color::Green);
                }
            } else {
                put_text(buffer, row, cx + 2, "Create new repo...", color);
            }

            if let Some(err) = &state.cloud_token_error {
                row += 1;
                put_text(buffer, row, cx, err, Color::Red);
            }

            row += 2;
            put_text(buffer, row, cx, "[Enter]", Color::Cyan);
            put_text(buffer, row, cx + 8, "Select", Color::DarkGray);
            if state.cloud_repo_selected == create_idx {
                put_text(buffer, row, cx + 17, "[Tab]", Color::Cyan);
                put_text(buffer, row, cx + 23, "Toggle", Color::DarkGray);
                put_text(buffer, row, cx + 32, "[Esc]", Color::Cyan);
                put_text(buffer, row, cx + 38, "Cancel", Color::DarkGray);
            } else {
                put_text(buffer, row, cx + 17, "[Esc]", Color::Cyan);
                put_text(buffer, row, cx + 23, "Cancel", Color::DarkGray);
            }
        }
        BrowserMode::ConfirmPush => {
            put_text(buffer, cy, cx, "Push to cloud?", Color::White);
            put_text(
                buffer,
                cy + 1,
                cx,
                "All branches will be uploaded.",
                Color::DarkGray,
            );

            put_text(buffer, cy + 3, cx, "[Enter]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 8, "Push", Color::DarkGray);
            put_text(buffer, cy + 3, cx + 15, "[Esc]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 21, "Cancel", Color::DarkGray);
        }
        BrowserMode::ConfirmPull => {
            put_text(buffer, cy, cx, "Pull from cloud?", Color::White);
            put_text(
                buffer,
                cy + 1,
                cx,
                "Conflicts need your choice.",
                Color::DarkGray,
            );

            put_text(buffer, cy + 3, cx, "[Enter]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 8, "Pull", Color::DarkGray);
            put_text(buffer, cy + 3, cx + 15, "[Esc]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 21, "Cancel", Color::DarkGray);
        }
        BrowserMode::ConfirmUnlink => {
            put_text(buffer, cy, cx, "Unlink GitHub?", Color::White);
            put_text(
                buffer,
                cy + 1,
                cx,
                "Cloud saves will not be deleted.",
                Color::DarkGray,
            );

            put_text(buffer, cy + 3, cx, "[Enter]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 8, "Unlink", Color::DarkGray);
            put_text(buffer, cy + 3, cx + 17, "[Esc]", Color::Cyan);
            put_text(buffer, cy + 3, cx + 23, "Cancel", Color::DarkGray);
        }
        BrowserMode::DivergenceResolution => {
            for (y, row) in (top + 1..bottom).zip(&conflict) {
                let mut x = cx;
                for (text, color) in row {
                    // Don't write over the border.
                    let room = (right - 1 - x).max(0) as usize;
                    put_text(buffer, y, x, &shorten(text, room), *color);
                    x += display_width(text) as i32;
                }
            }
        }
        BrowserMode::GitHubMenu => {
            put_text(buffer, cy, cx, "GitHub", Color::White);

            let items = ["Push", "Pull", "Change Repo", "Update Token", "Unlink"];
            for (i, label) in items.iter().enumerate() {
                let row = cy + 2 + i as i32;
                if i == state.github_menu_selected {
                    put_text(buffer, row, cx, "\u{25b6}", Color::Cyan);
                    put_text(buffer, row, cx + 3, label, Color::White);
                } else {
                    put_text(buffer, row, cx + 3, label, Color::DarkGray);
                }
            }
        }
        BrowserMode::Browse => {}
    }
}

/// Text and color of the cloud status indicator.
fn cloud_status_label(state: &TimeVaultState) -> (String, Color) {
    use crate::history::cloud::CloudStatus;

    match &state.cloud_status {
        CloudStatus::Offline => ("\u{2298} offline".to_string(), Color::DarkGray),
        CloudStatus::Linked => {
            let label = match (&state.cloud_username, &state.cloud_current_repo) {
                (Some(user), Some(repo)) => format!("\u{2601} linked @ {user}/{repo}"),
                (Some(user), None) => format!("\u{2601} linked @ {user}"),
                _ => "\u{2601} linked".to_string(),
            };
            (label, Color::Cyan)
        }
        CloudStatus::Syncing => {
            let spinner = super::throbber::spinner_char();
            let label = match (&state.cloud_username, &state.cloud_current_repo) {
                (Some(user), Some(repo)) => format!("{spinner} syncing @ {user}/{repo}"),
                (Some(user), None) => format!("{spinner} syncing @ {user}"),
                _ => format!("{spinner} syncing..."),
            };
            (label, Color::Cyan)
        }
        CloudStatus::OutOfSync => ("\u{2601} \u{26a0} out of sync".to_string(), Color::Yellow),
        CloudStatus::TokenExpired => ("\u{2601} \u{2717} token expired".to_string(), Color::Red),
        CloudStatus::Error(msg) => {
            let friendly = crate::history::cloud::explain_cloud_error(msg);
            let label = format!("\u{2601} \u{2717} {friendly}");
            (label, Color::Red)
        }
    }
}

/// Render the bottom controls bar.
fn draw_controls(frame: &mut Frame, area: Rect, state: &TimeVaultState) {
    // Non-Browse modes show the dialog overlay — no footer controls needed.
    let controls = match &state.mode {
        BrowserMode::ConfirmRestore
        | BrowserMode::ConfirmSwitch
        | BrowserMode::ConfirmDelete { .. }
        | BrowserMode::NamingFork { .. }
        | BrowserMode::LinkingCloud
        | BrowserMode::SelectingRepo
        | BrowserMode::UpdatingToken
        | BrowserMode::ConfirmPush
        | BrowserMode::ConfirmPull
        | BrowserMode::ConfirmUnlink
        | BrowserMode::DivergenceResolution
        | BrowserMode::GitHubMenu => return,
        BrowserMode::Browse => {
            let dot = Span::styled("  \u{00b7}  ", Style::default().fg(Color::Rgb(40, 80, 120)));
            match state.focus {
                PanelFocus::Left => {
                    let mut spans = Vec::new();
                    if !state.selected_branch_is_active() {
                        spans.extend([
                            Span::styled(" [Enter] ", Style::default().fg(Color::Cyan)),
                            Span::styled("Switch", Style::default().fg(Color::DarkGray)),
                            dot.clone(),
                        ]);
                    }
                    spans.extend([
                        Span::styled("[B] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Branch", Style::default().fg(Color::DarkGray)),
                    ]);
                    if !state.selected_branch_is_main() && !state.selected_branch_is_active() {
                        spans.push(dot.clone());
                        spans.push(Span::styled("[D] ", Style::default().fg(Color::Cyan)));
                        spans.push(Span::styled("Delete", Style::default().fg(Color::DarkGray)));
                    }
                    // Cloud controls
                    {
                        use crate::history::cloud::CloudStatus;
                        match &state.cloud_status {
                            _ if state.can_link_cloud() => {
                                spans.push(dot.clone());
                                spans.push(Span::styled("[C] ", Style::default().fg(Color::Cyan)));
                                spans.push(Span::styled(
                                    "Link",
                                    Style::default().fg(Color::DarkGray),
                                ));
                            }
                            CloudStatus::Linked
                            | CloudStatus::OutOfSync
                            | CloudStatus::TokenExpired
                            | CloudStatus::Error(_) => {
                                spans.push(dot.clone());
                                spans.push(Span::styled("[G] ", Style::default().fg(Color::Cyan)));
                                spans.push(Span::styled(
                                    "GitHub",
                                    Style::default().fg(Color::DarkGray),
                                ));
                            }
                            // No controls while syncing.
                            CloudStatus::Offline | CloudStatus::Syncing => {}
                        }
                    }
                    spans.push(dot.clone());
                    spans.push(Span::styled("[Tab] ", Style::default().fg(Color::Cyan)));
                    spans.push(Span::styled("Saves", Style::default().fg(Color::DarkGray)));
                    spans.push(dot);
                    spans.push(Span::styled("[Esc] ", Style::default().fg(Color::Cyan)));
                    spans.push(Span::styled("Close", Style::default().fg(Color::DarkGray)));
                    Line::from(spans)
                }
                PanelFocus::Right => {
                    let enter_label = if state.selected_branch_is_active() {
                        "Restore"
                    } else {
                        "Switch to branch"
                    };
                    Line::from(vec![
                        Span::styled(" [Enter] ", Style::default().fg(Color::Cyan)),
                        Span::styled(enter_label, Style::default().fg(Color::DarkGray)),
                        dot.clone(),
                        Span::styled("[B] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Branch", Style::default().fg(Color::DarkGray)),
                        dot.clone(),
                        Span::styled("[Tab] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Branches", Style::default().fg(Color::DarkGray)),
                        dot,
                        Span::styled("[Esc] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Close", Style::default().fg(Color::DarkGray)),
                    ])
                }
            }
        }
    };

    let paragraph = Paragraph::new(controls).alignment(Alignment::Center);
    frame.render_widget(paragraph, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    fn sample_commit() -> CommitInfo {
        CommitInfo {
            id: "abc1234".to_string(),
            message: "Manual save | Lv12 P3 Z4-1 1h00m @Hero".to_string(),
            timestamp: 0,
            level: 12,
            prestige: 3,
            zone: 4,
            playtime: 3600,
        }
    }

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn time_vault_state_selection_helpers_follow_indices() {
        let commit = sample_commit();
        let branches = vec![
            TimelineInfo {
                name: "main".to_string(),
                is_active: true,
                head_commit: Some(commit.clone()),
            },
            TimelineInfo {
                name: "fork".to_string(),
                is_active: false,
                head_commit: None,
            },
        ];
        let mut state = TimeVaultState::new(branches, vec![commit]);

        assert_eq!(state.selected_branch_name(), Some("main"));
        assert_eq!(state.selected_commit_id(), Some("abc1234"));
        assert!(state.selected_branch_is_main());
        assert!(state.selected_branch_is_active());

        state.selected_branch = 1;
        assert_eq!(state.selected_branch_name(), Some("fork"));
        assert!(!state.selected_branch_is_main());
        assert!(!state.selected_branch_is_active());
    }

    #[test]
    fn draw_time_vault_renders_core_labels_and_branch_data() {
        let commit = sample_commit();
        let branches = vec![TimelineInfo {
            name: "main".to_string(),
            is_active: true,
            head_commit: Some(commit.clone()),
        }];
        let state = TimeVaultState::new(branches, vec![commit]);
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();

        terminal
            .draw(|frame| {
                let layout_ctx = LayoutContext::from_frame(frame);
                draw_time_vault(frame, frame.area(), &state, &layout_ctx)
            })
            .unwrap();

        let rendered = buffer_text(&terminal);
        assert!(rendered.contains("TIME VAULT"));
        assert!(rendered.contains("Branches"));
        assert!(rendered.contains("main"));
        assert!(rendered.contains("abc1234"));
    }

    /// Backups of the same timeline, made a minute and a year apart.
    const BACKUPS: [&str; 3] = [
        "backup-main-20261224-1430",
        "backup-main-20261224-1431",
        "backup-main-20251224-1430",
    ];

    /// Names from short to long, some with wide characters. The game only
    /// accepts ASCII, but a cloud pull adds any branch that the repo has.
    const NAMES: [&str; 8] = [
        "main",
        "before-ascension",
        BACKUPS[0],
        "backup-before-ascension-20261224-1430",
        "backup-backup-main-20261224-1430-20261225-0900",
        "backup-backup-before-ascension-20261224-1430-20261225-0900",
        "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{3068}\u{3066}\u{3082}\u{9577}\u{3044}\u{540d}\u{524d}\u{3067}\u{3059}",
        "feature/averyveryveryveryveryveryverylongnamewithoutanyseparatorsinitatallsothatitneedsmanylines",
    ];

    fn vault_with(names: &[&str], selected: usize) -> TimeVaultState {
        let branch = |(i, name): (usize, &&str)| TimelineInfo {
            name: name.to_string(),
            is_active: i == 0,
            head_commit: Some(sample_commit()),
        };
        let branches = names.iter().enumerate().map(branch).collect();
        let mut state = TimeVaultState::new(branches, vec![sample_commit()]);
        state.selected_branch = selected;
        state
    }

    fn blank_buffer(width: usize, height: usize) -> Vec<Vec<SceneCell>> {
        vec![vec![SceneCell::default(); width]; height]
    }

    /// The text in the given columns of a row.
    fn row_text(row: &[SceneCell], columns: std::ops::Range<usize>) -> String {
        let cells = row[columns].iter().filter(|cell| !cell.wide_cont);
        cells.map(|cell| cell.ch).collect()
    }

    #[test]
    fn a_shortened_name_fits_and_keeps_the_time_of_a_backup() {
        for name in NAMES {
            for max in 0..80 {
                let short = shorten_name(name, max);
                assert!(display_width(&short) <= max, "{short:?} in {max} columns");
                assert_eq!(short == name, display_width(name) <= max, "{short:?}");
            }
        }
        for max in 1 + BACKUP_TIME_WIDTH..30 {
            let short = BACKUPS.map(|name| shorten_name(name, max));
            assert!(short[0].ends_with("20261224-1430"), "{short:?}");
            assert_ne!(short[0], short[1]);
            assert_ne!(short[0], short[2]);
        }
        assert_eq!(shorten_name(BACKUPS[0], 16), "ba\u{2026}20261224-1430");
    }

    #[test]
    fn a_wrapped_name_is_complete_and_breaks_after_separators() {
        for name in NAMES {
            for max in 2..80 {
                let lines = wrap_name(name, max);
                assert_eq!(lines.concat(), name);
                assert!(lines.iter().all(|line| display_width(line) <= max));
            }
        }
        assert_eq!(wrap_name(BACKUPS[0], 16), ["backup-main-", "20261224-1430"]);
    }

    #[test]
    fn names_stay_inside_the_timeline_list() {
        // The width of the overlay in terminals of 40, 60, 80, and 94+ columns.
        for buf_w in [34, 54, 74, 88] {
            for selected in 0..NAMES.len() {
                let state = vault_with(&NAMES, selected);
                let width = branch_panel_width(&state, buf_w);
                let mut buffer = blank_buffer(buf_w, 30);
                paint_branch_panel(&mut buffer, &state, width);

                for row in &buffer {
                    assert_eq!(row_text(row, width..buf_w).trim(), "");
                }
                // The selected name is shown in full.
                let names = buffer[2..].iter().map(|row| row_text(row, 4..width));
                let names: String = names.map(|line| line.trim_end().to_string()).collect();
                assert!(names.contains(NAMES[selected]), "{names}");
            }
        }
    }

    #[test]
    fn a_long_name_pushes_no_other_timeline_off_the_list() {
        let mut names = vec!["main"; 15];
        names[1] = BACKUPS[0];
        names[14] = "last";
        for (height, rows) in [(17, 1), (18, 2)] {
            let state = vault_with(&names, 1);
            let mut buffer = blank_buffer(74, height);
            paint_branch_panel(&mut buffer, &state, 20);
            assert_eq!(row_text(&buffer[height - 1], 4..20).trim(), "last");
            assert_eq!(row_text(&buffer[3 + rows], 4..20).trim(), "main");
        }
    }

    #[test]
    fn the_list_grows_only_while_the_snapshots_keep_their_room() {
        let short = vault_with(&NAMES[..2], 0);
        let long = vault_with(&NAMES[..3], 0);
        assert_eq!(branch_panel_width(&short, 88), 20);
        assert_eq!(branch_panel_width(&long, 88), 4 + NAMES[2].len());
        assert_eq!(branch_panel_width(&long, 74), 20);
    }

    #[test]
    fn the_title_and_the_cloud_status_do_not_overlap() {
        use crate::history::cloud::CloudStatus;
        for buf_w in [34, 54, 74, 88] {
            for selected in 0..NAMES.len() {
                for status in [
                    CloudStatus::Offline,
                    CloudStatus::Linked,
                    CloudStatus::OutOfSync,
                    CloudStatus::TokenExpired,
                    CloudStatus::Error("connection refused".to_string()),
                ] {
                    let mut state = vault_with(&NAMES, selected);
                    state.cloud_status = status;
                    state.cloud_username = Some("somebody".to_string());
                    state.cloud_current_repo = Some("quest-saves".to_string());
                    let x = branch_panel_width(&state, buf_w) + 1;
                    let mut buffer = blank_buffer(buf_w, 10);
                    paint_snapshot_panel(&mut buffer, &state, x, buf_w - x);

                    let row = row_text(&buffer[0], x..buf_w);
                    let (title, status) = row
                        .split_once(" \u{2601}")
                        .or_else(|| row.split_once(" \u{2298}"))
                        .unwrap_or_else(|| panic!("no gap before the status: {row:?}"));
                    let title = title.trim();
                    assert!(title == "Snapshots" || title.ends_with(')'), "{row:?}");
                    assert!(status.ends_with(' '), "{row:?}");
                }
            }
        }
    }

    /// Paint a dialog, check that nothing covers its border or lies outside of
    /// it, and return the text inside.
    fn dialog_lines(state: &TimeVaultState, width: usize, height: usize) -> Vec<String> {
        let mut buffer = blank_buffer(width, height);
        paint_confirm_dialog(&mut buffer, state);
        let find = |row: &Vec<SceneCell>, ch| row.iter().position(|cell| cell.ch == ch);
        let top = buffer
            .iter()
            .position(|row| find(row, '\u{250c}').is_some());
        let top = top.expect("a dialog");
        let left = find(&buffer[top], '\u{250c}').unwrap();
        let right = find(&buffer[top], '\u{2510}').unwrap();

        let mut lines = Vec::new();
        for row in &buffer[top + 1..] {
            assert_eq!(row_text(row, 0..left).trim(), "");
            assert_eq!(row_text(row, right + 1..width).trim(), "");
            if row[left].ch != '\u{2502}' {
                break;
            }
            assert_eq!(row[right].ch, '\u{2502}', "{}", row_text(row, 0..width));
            lines.push(row_text(row, left + 1..right).trim().to_string());
        }
        lines
    }

    #[test]
    fn names_stay_inside_the_dialogs() {
        let commit_id = "abc1234".to_string();
        for (width, height) in [(74, 17), (88, 38)] {
            for name in NAMES {
                let mut state = vault_with(&["main", name], 1);

                state.mode = BrowserMode::ConfirmSwitch;
                let lines = dialog_lines(&state, width, height);
                assert!(lines.iter().any(|line| line.starts_with("Switch to '")));

                for is_branch_tip in [true, false] {
                    state.mode = BrowserMode::NamingFork {
                        commit_id: commit_id.clone(),
                    };
                    state.fork_source = Some(ForkSource {
                        branch_name: name.to_string(),
                        commit: sample_commit(),
                        is_branch_tip,
                    });
                    let lines = dialog_lines(&state, width, height);
                    assert!(lines.iter().any(|line| line.contains("load snapshot")));
                    assert!(lines.iter().any(|line| line.contains("keeps its saves")));
                    assert!(lines.iter().any(|line| line.ends_with("':")));
                }

                state.mode = BrowserMode::Browse;
                state.ask_about(crate::history::cloud::BranchDivergence {
                    branch_name: name.to_string(),
                    local: vec![],
                    cloud: vec![],
                });
                let lines = dialog_lines(&state, width, height);
                assert!(lines.iter().any(|line| line.starts_with("Branch: ")));
            }
        }
    }

    #[test]
    fn the_delete_dialog_shows_the_whole_name() {
        for (width, height) in [(74, 17), (88, 38)] {
            for name in NAMES {
                let mut state = vault_with(&["main", name], 1);
                state.mode = BrowserMode::ConfirmDelete {
                    branch_name: name.to_string(),
                };
                let lines = dialog_lines(&state, width, height);
                assert!(lines.concat().contains("Cloud copies remain"));
                assert!(lines.concat().contains(name), "{lines:#?}");
                assert!(lines
                    .iter()
                    .any(|line| line == "[Enter] Delete   [Esc] Cancel"));

                // Typing it, and more than that, stays inside as well.
                state.delete_confirm_input = name.to_string();
                dialog_lines(&state, width, height);
                state.delete_confirm_input = "wrong".repeat(50);
                let lines = dialog_lines(&state, width, height);
                assert!(lines.iter().any(|line| line.ends_with("wrong_")));
            }
        }
    }

    /// What the whole Time Vault looks like, one string for each row.
    fn screen_rows(state: &TimeVaultState, width: u16, height: u16) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                let layout_ctx = LayoutContext::from_frame(frame);
                draw_time_vault(frame, frame.area(), state, &layout_ctx)
            })
            .unwrap();
        buffer_text(&terminal).lines().map(str::to_string).collect()
    }

    /// The words inside the border, without the line breaks.
    fn words(rows: &[String]) -> String {
        let rows = rows.iter().map(|row| row.trim().trim_matches('\u{2551}'));
        let words: Vec<&str> = rows.flat_map(str::split_whitespace).collect();
        words.join(" ")
    }

    #[test]
    fn restore_names_the_hero_but_warns_about_the_whole_save() {
        let mut state = vault_with(&["main"], 0);
        state.focus = PanelFocus::Right;
        state.commits[0].message = "Manual save | Lv12 P3 Z4-1 1h00m @Ada Vale".into();
        for (width, height) in [(40, 16), (60, 20), (80, 24), (120, 40)] {
            state.mode = BrowserMode::Browse;
            let card = words(&screen_rows(&state, width, height));
            state.mode = BrowserMode::ConfirmRestore;
            let rows = screen_rows(&state, width, height);
            let shown = rows.join("\n");
            for text in [
                "Replace all heroes and",
                "shared progress?",
                "Stats for Ada Vale",
                "Lv12",
                "[Enter]",
                "[Esc]",
                "Cancel",
            ] {
                assert!(
                    shown.contains(text),
                    "missing {text} at {width}×{height}\n{shown}"
                );
            }
            assert!(card.contains("Ada Vale"), "{card}");
            if width <= 60 {
                let time = UtcTime::from_secs(0).unwrap().format_local("%H:%M");
                assert!(card.contains(&time), "{card}");
            }
            dialog_lines(&state, width as usize - 6, height as usize - 7);
        }
    }

    #[test]
    fn restore_also_warns_for_snapshots_without_a_hero_name() {
        let mut state = vault_with(&["main"], 0);
        state.mode = BrowserMode::ConfirmRestore;
        for label in [
            "Initialize save history",
            "Manual save | Lv12 P3 Z4-1 1h00m",
        ] {
            state.commits[0].message = label.into();
            let dialog = words(&dialog_lines(&state, 34, 9));
            assert!(
                dialog.contains("Replace all heroes and shared progress?"),
                "{dialog}"
            );
            assert!(!dialog.contains("Stats for"), "{dialog}");
        }
    }

    #[test]
    fn a_link_does_not_promise_sync_or_switch_to_the_active_branch() {
        let mut state = vault_with(&["main", "other"], 0);
        state.focus = PanelFocus::Left;
        state.cloud_status = crate::history::cloud::CloudStatus::Linked;
        let text = words(&screen_rows(&state, 120, 40));
        assert!(
            text.contains("linked") && !text.contains("Switch"),
            "{text}"
        );
        state.selected_branch = 1;
        assert!(words(&screen_rows(&state, 120, 40)).contains("Switch"));
    }

    /// The path is no use if a part of it is missing.
    #[test]
    fn the_file_to_delete_can_be_read_in_full() {
        let path = "/Users/somebody/.quest/.git/refs/heads/before-ascension.lock";
        let error = format!("failed to lock file '{path}' for writing");
        let note = crate::history::git::locked_note(&error).unwrap();
        for (width, height) in [(120, 40), (80, 24), (40, 16)] {
            let mut state = vault_with(&["main"], 0);
            state.snapshot_error = Some(format!("The last snapshot failed. {note}"));
            let shown = words(&screen_rows(&state, width, height));
            let shown = shown.replace("/ ", "/"); // Broken into rows.
            assert!(shown.contains(path), "{width}x{height}: {shown}");
        }
    }

    #[test]
    fn the_news_can_be_read_in_full_before_a_cloud_error() {
        use crate::history::cloud::{replaced_note, CloudStatus};
        let news = replaced_note(&["main".to_string()]);
        for (width, height) in [(120, 40), (80, 24), (40, 16)] {
            let mut state = vault_with(&["main"], 0);
            state.cloud_status = CloudStatus::Error("status code 503".to_string());
            state.news = Some(news.clone());
            let shown = words(&screen_rows(&state, width, height));
            assert!(shown.contains(&news), "{width}x{height}: {shown}");
        }
    }

    /// #879: only a part of a message fits next to the title.
    #[test]
    fn every_cloud_error_can_be_read_in_full() {
        use crate::history::cloud::{explain_cloud_error, CloudStatus};
        for raw in [
            "API rate limit exceeded",
            "status code 503",
            "connection refused",
            "dns error",
            "operation timed out",
            "status code 401: Bad credentials",
            "an error that git has never reported before, with a long explanation",
        ] {
            for (width, height) in [(160, 45), (120, 40), (80, 24), (60, 20), (40, 16)] {
                for selected in [0, 3] {
                    let mut state = vault_with(&NAMES[..4], selected);
                    state.cloud_status = CloudStatus::Error(raw.to_string());
                    let message = explain_cloud_error(raw);
                    let shown = words(&screen_rows(&state, width, height));
                    assert!(shown.contains(&message), "{width}x{height}: {shown}");
                }
            }
        }
    }
}
