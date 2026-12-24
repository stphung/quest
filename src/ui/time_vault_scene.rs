//! Time Vault overlay UI.
//!
//! Displays a two-panel overlay for browsing save branches
//! and their snapshots. Players can restore, fork, and manage saves.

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

use super::scene_fx::{
    current_millis, display_width, hash2d, lerp_rgb, put_cell, put_text, render_buffer, SceneCell,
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
            cloud_busy: false,
            conflict_keys_since: 0,
            cloud_current_repo: None,
            github_menu_selected: 0,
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
    for (row, row_cells) in buffer.iter_mut().enumerate() {
        let t = if height <= 1 {
            0.0
        } else {
            row as f64 / (height - 1) as f64
        };
        let rgb = lerp_rgb(VAULT_TOP_RGB, VAULT_BOTTOM_RGB, t);
        let bg = Color::Rgb(rgb.0, rgb.1, rgb.2);
        for cell in row_cells.iter_mut() {
            cell.bg = bg;
        }
    }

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
    paint_cloud_status(&mut buffer, state);

    // Layout: branch panel on the left, snapshot panel on the right
    let branch_width = 20usize.min(buf_w / 3);
    let snap_x = branch_width + 1; // 1 col gap
    let snap_w = buf_w.saturating_sub(snap_x);

    paint_branch_panel(&mut buffer, state, branch_width);
    paint_snapshot_panel(&mut buffer, state, snap_x, snap_w);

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
    for (i, branch) in state.branches.iter().enumerate() {
        let row = 2 + i as i32;
        if row >= height as i32 {
            break;
        }

        let is_selected = i == state.selected_branch;

        // Highlight background for selected row
        if is_selected && focused {
            let r = row as usize;
            if r < height {
                let highlight_bg = Color::Rgb(25, 40, 80);
                for col in 0..width {
                    if col < buffer[r].len() {
                        buffer[r][col].bg = highlight_bg;
                    }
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
        let label = format!(" {}", branch.name);
        put_text(buffer, row, 3, &label, name_style);
    }
}

/// Paint the snapshot timeline into the scene buffer.
fn paint_snapshot_panel(
    buffer: &mut [Vec<SceneCell>],
    state: &TimeVaultState,
    x_offset: usize,
    width: usize,
) {
    let height = buffer.len();
    let focused = state.focus == PanelFocus::Right;

    // Panel title — shows which branch is being viewed
    let title_color = if focused { Color::Cyan } else { Color::White };
    let branch_name = state.selected_branch_name().unwrap_or("?");
    let title = if state.selected_branch_is_active() {
        format!("Snapshots ({})", branch_name)
    } else {
        format!("Snapshots (viewing: {})", branch_name)
    };
    put_text(buffer, 0, x_offset as i32 + 1, &title, title_color);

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
        let datetime = chrono::DateTime::from_timestamp(commit.timestamp, 0)
            .map(|dt| {
                dt.with_timezone(&chrono::Local)
                    .format("%b %d, %Y  %l:%M %p")
                    .to_string()
            })
            .unwrap_or_else(|| "Unknown".to_string());
        put_text(buffer, row + 1, x + 6, &datetime, dim);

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
/// Uses the first layout that fits into a scene of `scene_h` rows. The answers
/// are always there, because one of them can discard a timeline.
fn conflict_rows(state: &TimeVaultState, text_w: usize, scene_h: usize) -> Vec<DialogRow> {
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
    let branch = row(format!("Branch: {}", conflict.branch_name), Color::White);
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
            Some(last) if row_width(last) + 2 + row_width(&next) <= text_w => {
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
        conflict_rows(state, base_w.min(max_w).saturating_sub(6), buf_h)
    } else {
        Vec::new()
    };
    let conflict_w = conflict.iter().map(row_width).max();
    let base_w = base_w.max(conflict_w.unwrap_or(0) + 6); // border + padding
    let dialog_w = base_w.min(max_w);
    let max_h = buf_h.saturating_sub(if is_conflict { 0 } else { 2 });
    let dialog_h = match &state.mode {
        BrowserMode::ConfirmRestore => 10usize,
        BrowserMode::ConfirmSwitch => 10,
        BrowserMode::ConfirmDelete { .. } => 10,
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
            put_text(buffer, cy, cx, "Restore to this save?", Color::White);

            if let Some(commit) = state.commits.get(state.selected_commit) {
                let (icon, icon_color) = event_icon_color(&commit.message);
                let desc = commit
                    .message
                    .split(" | ")
                    .next()
                    .unwrap_or(&commit.message);

                put_text(buffer, cy + 2, cx, icon, icon_color);
                let iw = super::scene_fx::display_width(icon);
                put_text(buffer, cy + 2, cx + iw as i32 + 1, desc, Color::Yellow);

                let datetime = chrono::DateTime::from_timestamp(commit.timestamp, 0)
                    .map(|dt| {
                        dt.with_timezone(&chrono::Local)
                            .format("%b %d, %Y  %l:%M %p")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Unknown".to_string());
                put_text(buffer, cy + 3, cx, &datetime, Color::DarkGray);

                let hours = commit.playtime / 3600;
                let minutes = (commit.playtime % 3600) / 60;
                let stats = format!(
                    "Lv{} \u{00b7} P{} \u{00b7} Zone {} \u{00b7} {}h {:02}m",
                    commit.level, commit.prestige, commit.zone, hours, minutes
                );
                put_text(buffer, cy + 4, cx, &stats, Color::DarkGray);
            }

            put_text(buffer, cy + 6, cx, "[Enter]", Color::Red);
            put_text(buffer, cy + 6, cx + 8, "Confirm", Color::DarkGray);
            put_text(buffer, cy + 6, cx + 18, "[Esc]", Color::Green);
            put_text(buffer, cy + 6, cx + 24, "Cancel", Color::DarkGray);
        }
        BrowserMode::ConfirmSwitch => {
            let name = state.selected_branch_name().unwrap_or("?");
            let title = format!("Switch to '{}'?", name);
            put_text(buffer, cy, cx, &title, Color::Yellow);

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

                let datetime = chrono::DateTime::from_timestamp(head.timestamp, 0)
                    .map(|dt| {
                        dt.with_timezone(&chrono::Local)
                            .format("%b %d, %Y  %l:%M %p")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Unknown".to_string());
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
            let title = format!("Delete branch '{}'?", branch_name);
            put_text(buffer, cy, cx, &title, Color::Red);
            put_text(
                buffer,
                cy + 1,
                cx,
                "This cannot be undone.",
                Color::DarkGray,
            );

            let prompt = format!("Type '{}' to confirm:", branch_name);
            put_text(buffer, cy + 3, cx, &prompt, Color::DarkGray);
            let input_display = format!("{}_", state.delete_confirm_input);
            put_text(buffer, cy + 4, cx, &input_display, Color::Yellow);

            put_text(buffer, cy + 6, cx, "[Enter]", Color::Red);
            put_text(buffer, cy + 6, cx + 8, "Delete", Color::DarkGray);
            put_text(buffer, cy + 6, cx + 17, "[Esc]", Color::Green);
            put_text(buffer, cy + 6, cx + 23, "Cancel", Color::DarkGray);
        }
        BrowserMode::NamingFork { .. } => {
            put_text(buffer, cy, cx, "Create new branch", Color::White);

            // Show fork source details
            if let Some(source) = &state.fork_source {
                let label = if source.is_branch_tip {
                    format!("From HEAD of '{}':", source.branch_name)
                } else {
                    format!("From commit on '{}':", source.branch_name)
                };
                put_text(buffer, cy + 2, cx, &label, Color::DarkGray);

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

                let datetime = chrono::DateTime::from_timestamp(source.commit.timestamp, 0)
                    .map(|dt| {
                        dt.with_timezone(&chrono::Local)
                            .format("%b %d, %Y  %l:%M %p")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Unknown".to_string());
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
            let raw = &state.cloud_token_input;
            let masked = if raw.len() <= 4 {
                format!("{}_", raw)
            } else {
                let dots: String = "\u{2022}".repeat(raw.len() - 4);
                format!("{}{}_", dots, &raw[raw.len() - 4..])
            };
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
            let raw = &state.cloud_token_input;
            let masked = if raw.len() <= 4 {
                format!("{}_", raw)
            } else {
                let dots: String = "\u{2022}".repeat(raw.len() - 4);
                format!("{}{}_", dots, &raw[raw.len() - 4..])
            };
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
                "Local saves will be updated.",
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

/// Paint a cloud status indicator in the top-right corner of the buffer.
fn paint_cloud_status(buffer: &mut [Vec<SceneCell>], state: &TimeVaultState) {
    use crate::history::cloud::CloudStatus;

    let buf_w = if buffer.is_empty() {
        return;
    } else {
        buffer[0].len()
    };

    let (text, color) = match &state.cloud_status {
        CloudStatus::Offline => ("\u{2298} offline".to_string(), Color::DarkGray),
        CloudStatus::Linked => {
            let label = match (&state.cloud_username, &state.cloud_current_repo) {
                (Some(user), Some(repo)) => format!("\u{2601} synced @ {user}/{repo}"),
                (Some(user), None) => format!("\u{2601} synced @ {user}"),
                _ => "\u{2601} synced".to_string(),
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
            let friendly = crate::history::cloud::sanitize_cloud_error(msg);
            let label = format!("\u{2601} \u{2717} {friendly}");
            (label, Color::Red)
        }
    };

    let text_len = super::scene_fx::display_width(&text);
    let x = (buf_w as i32).saturating_sub(text_len as i32 + 1);
    put_text(buffer, 0, x, &text, color);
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
                    let mut spans = vec![
                        Span::styled(" [Enter] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Switch", Style::default().fg(Color::DarkGray)),
                        dot.clone(),
                        Span::styled("[B] ", Style::default().fg(Color::Cyan)),
                        Span::styled("Branch", Style::default().fg(Color::DarkGray)),
                    ];
                    if !state.selected_branch_is_main() && !state.selected_branch_is_active() {
                        spans.push(dot.clone());
                        spans.push(Span::styled("[D] ", Style::default().fg(Color::Cyan)));
                        spans.push(Span::styled("Delete", Style::default().fg(Color::DarkGray)));
                    }
                    // Cloud controls
                    {
                        use crate::history::cloud::CloudStatus;
                        match &state.cloud_status {
                            CloudStatus::Offline => {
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
                            CloudStatus::Syncing => {} // no controls while syncing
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
}
