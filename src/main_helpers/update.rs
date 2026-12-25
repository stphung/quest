//! Update check helpers.

use crate::achievements;
use crate::character::input::{process_select_input, SelectInput, SelectResult};
use crate::character::manager::{CharacterInfo, CharacterManager};
use crate::core::constants::{UPDATE_CHECK_INTERVAL_SECONDS, UPDATE_CHECK_JITTER_SECONDS};
use crate::core::game_state::GameState;
use crate::enhancement;
use crate::haven;
use crate::history::cloud::{CloudConfig, CloudOpResult, CloudStatus};
use crate::history::HistoryRepo;
use crate::input::time_vault_input::{handle_time_vault_input, TimeVaultAction};
use crate::ui;
use crate::ui::achievement_browser_scene::AchievementBrowserState;
use crate::ui::character_select::CharacterSelectScreen;
use crate::ui::stats_prestige::to_roman;
use crate::ui::throbber::block_spinner_char;
use crate::ui::time_vault_scene::{BrowserMode, TimeVaultState};
use crate::ui::title_browser_scene::TitleBrowserState;
use crate::utils::updater::UpdateInfoStatus;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rand::RngExt;
use ratatui::crossterm::event::{self, KeyCode, KeyEvent, KeyEventKind};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::thread::JoinHandle;
use std::time::Duration;

use super::achievements::log_synced_achievements;
use super::cloud_ops::{
    ask_about_waiting_conflict, finish_pull, open_vault, refresh_after_sync, reload_account_state,
    report_replaced, resolve_conflict, spawn_cloud_pull, spawn_cloud_push, status_after_upload,
    vault_error,
};
use super::offline::apply_offline_xp;
use super::persistence::snapshot_files;
use super::start_sync::{unsent_note, NextStep, Ready, StartSync};

/// Returns the update check interval with random jitter applied.
/// Jitter spreads checks across [base - jitter, base + jitter] to avoid
/// simultaneous API requests from many clients.
pub fn jittered_update_interval() -> Duration {
    let mut rng = rand::rng();
    let jitter = rng.random_range(0..=2 * UPDATE_CHECK_JITTER_SECONDS);
    let interval = UPDATE_CHECK_INTERVAL_SECONDS - UPDATE_CHECK_JITTER_SECONDS + jitter;
    Duration::from_secs(interval)
}

fn parse_timestamp_utc(timestamp: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(timestamp) {
        return Some(dt.with_timezone(&Utc));
    }

    let date = NaiveDate::parse_from_str(timestamp, "%Y-%m-%d").ok()?;
    let naive = date.and_hms_opt(0, 0, 0)?;
    Some(Utc.from_utc_datetime(&naive))
}

fn compact_relative_label(timestamp: &str, sign: char, now: &DateTime<Utc>) -> Option<String> {
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    const WEEK: i64 = 7 * DAY;
    const MONTH: i64 = 30 * DAY;
    const YEAR: i64 = 365 * DAY;

    let then = parse_timestamp_utc(timestamp)?;
    let seconds = now.signed_duration_since(then).num_seconds().abs();
    let (value, unit) = if seconds >= YEAR {
        (seconds / YEAR, "y")
    } else if seconds >= MONTH {
        (seconds / MONTH, "m")
    } else if seconds >= WEEK {
        (seconds / WEEK, "w")
    } else if seconds >= DAY {
        (seconds / DAY, "d")
    } else if seconds >= HOUR {
        (seconds / HOUR, "h")
    } else {
        (seconds / MINUTE, "min")
    };

    Some(format!("[{}{}{}]", sign, value, unit))
}

fn with_relative_prefix(
    item: &str,
    timestamp: Option<&str>,
    sign: char,
    now: &DateTime<Utc>,
) -> String {
    if let Some(label) = timestamp.and_then(|ts| compact_relative_label(ts, sign, now)) {
        format!("{} {}", label, item)
    } else {
        item.to_string()
    }
}

/// Lines of the start screen with the name of the game in big letters.
const SPLASH_LOGO: std::ops::Range<usize> = 1..8;
/// Lines of the start screen with the greeting.
const SPLASH_GREETING: std::ops::Range<usize> = 8..12;

/// The text of the start screen. When the area has only a few `rows`, it leaves
/// out decoration so that the heroes are in sight.
#[allow(clippy::too_many_arguments)]
fn build_startup_splash_text(
    update_status: Option<&UpdateInfoStatus>,
    update_loading: bool,
    characters: &[CharacterInfo],
    selected_index: usize,
    achievements: &achievements::Achievements,
    cloud_status: &CloudStatus,
    cloud_config: Option<&CloudConfig>,
    haven: &haven::Haven,
    enhancement: &enhancement::EnhancementProgress,
    deep_state: &crate::deep::DeepState,
    vault_needs_attention: bool,
    rows: usize,
) -> Vec<Line<'static>> {
    use crate::utils::build_info::{BUILD_COMMIT, BUILD_DATE};
    let now = ui::clock::now_utc();

    let q = Style::default()
        .fg(Color::Rgb(78, 217, 255))
        .add_modifier(Modifier::BOLD);
    let u = Style::default()
        .fg(Color::Rgb(102, 170, 255))
        .add_modifier(Modifier::BOLD);
    let e = Style::default()
        .fg(Color::Rgb(196, 132, 255))
        .add_modifier(Modifier::BOLD);
    let s = Style::default()
        .fg(Color::Rgb(255, 170, 102))
        .add_modifier(Modifier::BOLD);
    let t = Style::default()
        .fg(Color::Rgb(255, 222, 102))
        .add_modifier(Modifier::BOLD);

    let accent = Style::default().fg(Color::DarkGray);
    let mut text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  █████   ", q),
            Span::styled("██   ██  ", u),
            Span::styled("███████  ", e),
            Span::styled(" ██████  ", s),
            Span::styled("███████", t),
        ]),
        Line::from(vec![
            Span::styled(" ██   ██  ", q),
            Span::styled("██   ██  ", u),
            Span::styled("██       ", e),
            Span::styled("██       ", s),
            Span::styled("  ██   ", t),
        ]),
        Line::from(vec![
            Span::styled(" ██   ██  ", q),
            Span::styled("██   ██  ", u),
            Span::styled("█████    ", e),
            Span::styled(" █████   ", s),
            Span::styled("  ██   ", t),
        ]),
        Line::from(vec![
            Span::styled(" ██  ███  ", q),
            Span::styled("██   ██  ", u),
            Span::styled("██       ", e),
            Span::styled("     ██  ", s),
            Span::styled("  ██   ", t),
        ]),
        Line::from(vec![
            Span::styled("  ████ ██  ", q),
            Span::styled(" █████   ", u),
            Span::styled("███████  ", e),
            Span::styled("██████   ", s),
            Span::styled("  ██   ", t),
        ]),
        Line::from(vec![
            Span::styled("  ▀▀▀▀▀▀▀  ", q),
            Span::styled("▀▀▀▀▀▀▀  ", u),
            Span::styled("▀▀▀▀▀▀▀  ", e),
            Span::styled("▀▀▀▀▀▀  ", s),
            Span::styled("▀▀▀▀▀▀ ", t),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  ", accent),
            Span::styled("▀▄", Style::default().fg(Color::Rgb(78, 217, 255))),
            Span::styled(
                "  Welcome back, adventurer.  ",
                Style::default().fg(Color::White),
            ),
            Span::styled("▄▀", Style::default().fg(Color::Rgb(255, 170, 102))),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Sharpen your blade. Loot awaits.",
            Style::default().fg(Color::Gray),
        )]),
        Line::from(""),
    ];

    // Account journey badges (only show discovered systems)
    let mut badges: Vec<Span<'static>> = Vec::new();
    let score = achievements.achievement_score();
    if score > 0 {
        badges.push(Span::styled(
            "\u{2606} ",
            Style::default().fg(Color::Yellow),
        ));
        badges.push(Span::styled(
            format!("{} pts", score),
            Style::default().fg(Color::Gray),
        ));
    }
    if enhancement.discovered {
        if !badges.is_empty() {
            badges.push(Span::styled("   ", Style::default()));
        }
        badges.push(Span::styled("\u{2692} ", Style::default().fg(Color::Cyan)));
        let levels: Vec<String> = enhancement
            .levels
            .iter()
            .map(|l| format!("+{}", l))
            .collect();
        badges.push(Span::styled(
            levels.join("/"),
            Style::default().fg(Color::Gray),
        ));
    }
    if haven.discovered {
        if !badges.is_empty() {
            badges.push(Span::styled("   ", Style::default()));
        }
        badges.push(Span::styled("\u{2302} ", Style::default().fg(Color::Green)));
        badges.push(Span::styled(
            format!("{}/{}", haven.rooms_built(), haven.total_rooms()),
            Style::default().fg(Color::Gray),
        ));
    }
    if deep_state.persistent.discovered {
        if !badges.is_empty() {
            badges.push(Span::styled("   ", Style::default()));
        }
        badges.push(Span::styled(
            "\u{26cf} ",
            Style::default().fg(Color::Rgb(204, 153, 0)),
        ));
        badges.push(Span::styled(
            format!("L{}", deep_state.persistent.deepest_layer_reached),
            Style::default().fg(Color::Gray),
        ));
    }
    // Cloud sync badge with dot throbber
    {
        let cloud_badge_color = Color::Cyan;
        if !badges.is_empty() {
            badges.push(Span::styled("   ", Style::default()));
        }
        let spinner = crate::ui::throbber::spinner_char();
        let spinner_str = String::from(spinner);
        // Extract "user/repo" from cloud config repo_url
        let repo_label: Option<String> = cloud_config.map(|c| {
            let url = c.repo_url.trim_end_matches(".git");
            url.rsplit('/')
                .take(2)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("/")
        });
        let (icon, label) = match cloud_status {
            CloudStatus::Linked => (
                "\u{2601}",
                match &repo_label {
                    Some(r) => format!("synced @ {}", r),
                    None => "synced".to_string(),
                },
            ),
            CloudStatus::Syncing => (
                spinner_str.as_str(),
                match &repo_label {
                    Some(r) => format!("syncing @ {}", r),
                    None => "syncing...".to_string(),
                },
            ),
            CloudStatus::OutOfSync => ("\u{26a0}", "out of sync".to_string()),
            CloudStatus::TokenExpired => ("\u{26a0}", "token expired".to_string()),
            CloudStatus::Error(msg) => {
                ("\u{26a0}", crate::history::cloud::sanitize_cloud_error(msg))
            }
            CloudStatus::Offline => ("\u{00b7}", "offline".to_string()),
        };
        badges.push(Span::styled(
            format!("{} ", icon),
            Style::default().fg(cloud_badge_color),
        ));
        badges.push(Span::styled(label, Style::default().fg(Color::Gray)));
    }
    if !badges.is_empty() {
        badges.insert(0, Span::styled("  ", Style::default()));
        text.push(Line::from(badges));
        if vault_needs_attention {
            text.push(Line::from(Span::styled(
                "  \u{26a0} Something happened to your snapshots. Press T to read about it.",
                Style::default().fg(Color::Red),
            )));
        }
        text.push(Line::from(""));
    }

    // Heroes section (left-rail style)
    let hero_border = Style::default().fg(Color::DarkGray);
    text.push(Line::from(vec![Span::styled(
        "  Heroes",
        Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    )]));

    let has_create_slot = characters.len() < 3;
    for i in 0..3 {
        if let Some(character) = characters.get(i) {
            let is_selected = i == selected_index;
            let marker = if is_selected { "\u{25b6} " } else { "  " };

            let display_name = {
                let title_suffix = achievements.selected_title.and_then(|id| {
                    if achievements.is_unlocked(id) {
                        crate::achievements::titles::get_title_text(id)
                    } else {
                        None
                    }
                });
                match title_suffix {
                    Some(title) => format!("{}, {}", character.character_name, title),
                    None => character.character_name.clone(),
                }
            };

            let asc_prefix = if character.ascension_level > 0 {
                format!("Asc {} \u{00b7} ", to_roman(character.ascension_level))
            } else {
                String::new()
            };
            let entry = if character.is_corrupted {
                format!("{}{} (CORRUPTED)", marker, character.filename)
            } else if character.prestige_rank > 0 {
                format!(
                    "{}{} ({}P{} Lv{})",
                    marker,
                    display_name,
                    asc_prefix,
                    character.prestige_rank,
                    character.character_level,
                )
            } else {
                format!(
                    "{}{} ({}Lv{})",
                    marker, display_name, asc_prefix, character.character_level,
                )
            };

            let style = if is_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            text.push(Line::from(vec![
                Span::styled("  \u{2502} ", hero_border),
                Span::styled(entry, style),
            ]));
        } else if has_create_slot && i == characters.len() {
            // First empty slot: selectable "+ Create new hero"
            let is_selected = i == selected_index;
            let marker = if is_selected { "\u{25b6} " } else { "  " };
            let style = if is_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            text.push(Line::from(vec![
                Span::styled("  \u{2502} ", hero_border),
                Span::styled(format!("{}+ Create new hero", marker), style),
            ]));
        } else {
            text.push(Line::from(vec![
                Span::styled("  \u{2502} ", hero_border),
                Span::styled("  \u{2500}", Style::default().fg(Color::DarkGray)),
            ]));
        }
    }

    // Rail-integrated hint line
    let on_create_slot =
        characters.is_empty() || (has_create_slot && selected_index == characters.len());
    let key_style = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::BOLD);
    let label_style = Style::default().fg(Color::Gray);
    let hint_spans = if on_create_slot {
        vec![
            Span::styled("  \u{2570} ", hero_border),
            Span::styled("[Enter]", Style::default().fg(Color::Green)),
            Span::styled(" Create", label_style),
        ]
    } else {
        vec![
            Span::styled("  \u{2570} ", hero_border),
            Span::styled("[Enter]", Style::default().fg(Color::Green)),
            Span::styled(" Play  ", label_style),
            Span::styled("[R]", key_style),
            Span::styled(" Rename  ", label_style),
            Span::styled("[D]", key_style),
            Span::styled(" Delete", label_style),
        ]
    };
    text.push(Line::from(hint_spans));

    // The heroes matter more than the decoration above them: a low window
    // gives up the greeting, and then the name of the game.
    for decoration in [SPLASH_GREETING, SPLASH_LOGO] {
        if text.len() > rows {
            text.drain(decoration);
        }
    }
    text.push(Line::from(""));

    // Version panel (left rail)
    let rail = Style::default().fg(Color::DarkGray);
    text.push(Line::from(vec![Span::styled(
        "  Version",
        Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    )]));

    // Upstream section
    let upstream_label = match update_status {
        Some(UpdateInfoStatus::UpdateAvailable(info)) => {
            format!("Upstream (v{} ({}))", info.new_version, info.new_commit)
        }
        _ => "Upstream".to_string(),
    };
    text.push(Line::from(vec![
        Span::styled("  \u{2502} ", rail),
        Span::styled(
            upstream_label,
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    if update_loading {
        text.push(Line::from(vec![
            Span::styled("  \u{2502} ", rail),
            Span::styled(
                format!("  {} Checking for update details...", block_spinner_char()),
                Style::default().fg(Color::DarkGray),
            ),
        ]));
    } else {
        match update_status {
            Some(UpdateInfoStatus::UpdateAvailable(info)) => {
                // Empty if the list could not be loaded.
                let max_upstream_items = 5;
                for (idx, item) in info.changelog.iter().take(max_upstream_items).enumerate() {
                    let item_text = with_relative_prefix(
                        item,
                        info.changelog_times.get(idx).and_then(|s| s.as_deref()),
                        '-',
                        &now,
                    );
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled("  \u{2022} ", Style::default().fg(Color::DarkGray)),
                        Span::styled(item_text, Style::default().fg(Color::White)),
                    ]));
                }
                if info.changelog_total > max_upstream_items {
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled("  ...and more", Style::default().fg(Color::DarkGray)),
                    ]));
                }

                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled(
                        "  Run 'quest update' when you're ready.",
                        Style::default().fg(Color::Green),
                    ),
                ]));
            }
            Some(UpdateInfoStatus::UpToDate { .. }) => {
                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled("  \u{2713} ", Style::default().fg(Color::Green)),
                    Span::styled(
                        "You're running the latest version.",
                        Style::default().fg(Color::Gray),
                    ),
                ]));
            }
            Some(UpdateInfoStatus::CheckFailed(err)) => {
                let error = err
                    .lines()
                    .next()
                    .unwrap_or("unknown error")
                    .chars()
                    .take(60)
                    .collect::<String>();
                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled(
                        format!("  Could not check: {}", error),
                        Style::default().fg(Color::DarkGray),
                    ),
                ]));
            }
            None => {
                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled(
                        "  Could not load update details right now.",
                        Style::default().fg(Color::Gray),
                    ),
                ]));
            }
        }
    }

    // Blank rail line between sections
    text.push(Line::from(vec![Span::styled("  \u{2502}", rail)]));

    // Installed section
    let installed_label = match update_status {
        Some(UpdateInfoStatus::UpdateAvailable(info)) => {
            format!(
                "Installed (v{} ({}))",
                info.current_version, info.current_commit
            )
        }
        _ => format!("Installed (v{} ({}))", BUILD_DATE, BUILD_COMMIT),
    };
    text.push(Line::from(vec![
        Span::styled("  \u{2502} ", rail),
        Span::styled(
            installed_label,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    if update_loading {
        text.push(Line::from(vec![
            Span::styled("  \u{2502} ", rail),
            Span::styled(
                format!("  {} Loading version history...", block_spinner_char()),
                Style::default().fg(Color::DarkGray),
            ),
        ]));
    } else {
        match update_status {
            Some(UpdateInfoStatus::UpdateAvailable(info)) => {
                for (idx, item) in info.current_and_previous.iter().enumerate() {
                    let item_text = with_relative_prefix(
                        item,
                        info.current_and_previous_times
                            .get(idx)
                            .and_then(|s| s.as_deref()),
                        '-',
                        &now,
                    );
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled("  \u{2022} ", Style::default().fg(Color::DarkGray)),
                        Span::styled(item_text, Style::default().fg(Color::White)),
                    ]));
                }
                if info.current_and_previous.is_empty() {
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled(
                            "  No version history available.",
                            Style::default().fg(Color::Gray),
                        ),
                    ]));
                }
            }
            Some(UpdateInfoStatus::UpToDate {
                current_and_previous,
                current_and_previous_times,
            }) => {
                for (idx, item) in current_and_previous.iter().enumerate() {
                    let item_text = with_relative_prefix(
                        item,
                        current_and_previous_times
                            .get(idx)
                            .and_then(|s| s.as_deref()),
                        '-',
                        &now,
                    );
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled("  \u{2022} ", Style::default().fg(Color::DarkGray)),
                        Span::styled(item_text, Style::default().fg(Color::White)),
                    ]));
                }
                if current_and_previous.is_empty() {
                    text.push(Line::from(vec![
                        Span::styled("  \u{2502} ", rail),
                        Span::styled(
                            "  No version history available.",
                            Style::default().fg(Color::Gray),
                        ),
                    ]));
                }
            }
            Some(UpdateInfoStatus::CheckFailed(_)) => {
                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled(
                        "  Current build loaded; upstream status unavailable.",
                        Style::default().fg(Color::Gray),
                    ),
                ]));
            }
            None => {
                text.push(Line::from(vec![
                    Span::styled("  \u{2502} ", rail),
                    Span::styled(
                        "  Version history unavailable.",
                        Style::default().fg(Color::Gray),
                    ),
                ]));
            }
        }
    }

    text.push(Line::from(""));
    text.push(Line::from(vec![
        Span::styled(
            "  [A]",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Achv    ", Style::default().fg(Color::Gray)),
        Span::styled(
            "[T]",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Time Vault    ", Style::default().fg(Color::Gray)),
        Span::styled(
            "[W]",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Wiki    ", Style::default().fg(Color::Gray)),
        Span::styled(
            "[!]",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" Bug", Style::default().fg(Color::Gray)),
    ]));

    text.push(Line::from(""));
    text.push(Line::from(vec![Span::styled(
        "  Contributors: @stphung \u{00b7} @dhsu",
        Style::default().fg(Color::DarkGray),
    )]));

    text
}

enum StartupKeyAction {
    Up,
    Down,
    Select,
    New,
    Delete,
    Rename,
    Achievements,
    OpenTimeVault,
    OpenWiki,
    OpenBugReport,
    Quit,
    Ignore,
}

fn startup_key_action(key_event: KeyEvent) -> StartupKeyAction {
    if key_event.kind != KeyEventKind::Press {
        return StartupKeyAction::Ignore;
    }

    match key_event.code {
        KeyCode::Up => StartupKeyAction::Up,
        KeyCode::Down => StartupKeyAction::Down,
        KeyCode::Enter => StartupKeyAction::Select,
        KeyCode::Char('n') | KeyCode::Char('N') => StartupKeyAction::New,
        KeyCode::Char('d') | KeyCode::Char('D') => StartupKeyAction::Delete,
        KeyCode::Char('r') | KeyCode::Char('R') => StartupKeyAction::Rename,
        KeyCode::Char('a') | KeyCode::Char('A') => StartupKeyAction::Achievements,
        KeyCode::Char('t') | KeyCode::Char('T') => StartupKeyAction::OpenTimeVault,
        KeyCode::Char('w') | KeyCode::Char('W') => StartupKeyAction::OpenWiki,
        KeyCode::Char('!') => StartupKeyAction::OpenBugReport,
        KeyCode::Esc => StartupKeyAction::Quit,
        _ => StartupKeyAction::Ignore,
    }
}

pub enum StartupSplashResult {
    /// Load a character and enter the game.
    LoadCharacter {
        state: Box<GameState>,
        offline_report: Option<crate::core::game_logic::OfflineReport>,
    },
    /// Go to character creation screen.
    GoToCreation,
    /// Go to character delete screen.
    GoToDelete,
    /// Go to character rename screen.
    GoToRename,
    /// Quit the application. The note says what isn't saved everywhere yet.
    Quit { note: Option<String> },
}

/// Show the unified startup splash + character select screen.
/// Handles update checking, character selection, overlays, and cloud sync.
#[allow(clippy::too_many_arguments)]
pub fn show_startup_splash_screen(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    update_check_handle: &mut Option<JoinHandle<UpdateInfoStatus>>,
    update_status: &mut Option<UpdateInfoStatus>,
    history_repo: Option<&HistoryRepo>,
    haven: &mut haven::Haven,
    enhancement: &mut enhancement::EnhancementProgress,
    global_achievements: &mut achievements::Achievements,
    cloud_status: &mut CloudStatus,
    cloud_username: &mut Option<String>,
    quest_dir: &std::path::Path,
    character_manager: &CharacterManager,
    select_screen: &mut CharacterSelectScreen,
    achievement_browser: &mut AchievementBrowserState,
    title_browser: &mut TitleBrowserState,
    cloud_config: &mut Option<CloudConfig>,
    cloud_tx: &std::sync::mpsc::Sender<CloudOpResult>,
    cloud_rx: &std::sync::mpsc::Receiver<CloudOpResult>,
    cloud_op_in_flight: &mut bool,
    deep_state: &mut crate::deep::DeepState,
    loom_state: &mut crate::loom::LoomState,
) -> io::Result<StartupSplashResult> {
    let mut time_vault_browser: Option<TimeVaultState> = None;
    let mut browser_link_url: Option<String> = None;

    let mut sync = StartSync::new();
    // Why the last snapshot failed, for when the game closes.
    let mut unsaved_note = None;

    let action = loop {
        // Poll update check handle
        if update_status.is_none() {
            let finished = update_check_handle
                .as_ref()
                .is_some_and(std::thread::JoinHandle::is_finished);
            if finished {
                if let Some(handle) = update_check_handle.take() {
                    *update_status = Some(handle.join().unwrap_or_else(|_| {
                        UpdateInfoStatus::CheckFailed("update check thread panicked".to_string())
                    }));
                }
            }
        }

        poll_cloud(
            cloud_rx,
            cloud_op_in_flight,
            select_screen,
            time_vault_browser.as_mut(),
            history_repo,
            character_manager,
            haven,
            enhancement,
            global_achievements,
            deep_state,
            loom_state,
            quest_dir,
            cloud_config,
            cloud_status,
            cloud_username,
        );
        sync.start_next(
            quest_dir,
            cloud_config.as_ref(),
            cloud_status,
            cloud_op_in_flight,
            cloud_tx,
        );

        crate::utils::perf_log::mark("splash_update");
        // Refresh character list
        let characters = character_manager.list_characters()?;
        select_screen.follow_hero(&characters);
        crate::utils::perf_log::mark("splash_list");

        if let Some(browser) = &time_vault_browser {
            if let (BrowserMode::DivergenceResolution, Some(conflict)) =
                (&browser.mode, &browser.cloud_divergence)
            {
                sync.conflict_shown(conflict);
            }
        }
        match sync.take_ready(quest_dir, *cloud_op_in_flight) {
            None => {}
            Some(Ready::SettleConflict) => {
                time_vault_browser = history_repo.and_then(|repo| {
                    open_vault(
                        repo,
                        quest_dir,
                        cloud_config.as_ref(),
                        cloud_status,
                        cloud_username.as_ref(),
                    )
                });
            }
            Some(Ready::Go(next)) => {
                // The download may have brought other heroes.
                let hero = match &next {
                    NextStep::Play(file) | NextStep::Delete(file) | NextStep::Rename(file) => {
                        characters.iter().position(|hero| hero.filename == *file)
                    }
                    NextStep::Create | NextStep::Quit => None,
                };
                select_screen.selected_index = hero.unwrap_or(select_screen.selected_index);
                match next {
                    NextStep::Quit => {
                        let linked = cloud_config.is_some();
                        let news = history_repo.and_then(|repo| repo.take_news());
                        let unsent = unsent_note(quest_dir, linked, cloud_status);
                        let notes = [news, unsaved_note.or(unsent)];
                        let notes: Vec<String> = notes.into_iter().flatten().collect();
                        let note = (!notes.is_empty()).then(|| notes.join("\n"));
                        break StartupSplashResult::Quit { note };
                    }
                    NextStep::Create if characters.len() < 3 => {
                        break StartupSplashResult::GoToCreation;
                    }
                    NextStep::Delete(_) if hero.is_some() => break StartupSplashResult::GoToDelete,
                    NextStep::Rename(_) if hero.is_some() => break StartupSplashResult::GoToRename,
                    NextStep::Play(filename) if hero.is_some() => {
                        if let Some((state, offline_report)) = load_character_for_game(
                            character_manager,
                            &filename,
                            enhancement,
                            global_achievements,
                            haven,
                            deep_state,
                        ) {
                            break StartupSplashResult::LoadCharacter {
                                state,
                                offline_report,
                            };
                        }
                    }
                    _ => {}
                }
            }
        }

        if time_vault_browser.is_none()
            && lead_to_first_hero(
                select_screen,
                characters.is_empty(),
                history_repo.is_some(),
                cloud_status,
            )
        {
            break StartupSplashResult::GoToCreation;
        }

        // Draw
        let update_loading = update_status.is_none() && update_check_handle.is_some();
        let text = build_startup_splash_text(
            update_status.as_ref(),
            update_loading,
            &characters,
            select_screen.selected_index,
            global_achievements,
            cloud_status,
            cloud_config.as_ref(),
            haven,
            enhancement,
            deep_state,
            history_repo.is_some_and(|repo| repo.needs_attention()),
            // Without the frame and the line at the bottom
            terminal.size()?.height.saturating_sub(3) as usize,
        );
        // Achievement browser act/section switches request a full repaint
        // (emoji-wide cells can desync the terminal from ratatui's diff
        // model, leaving orphan glyphs — see AchievementBrowserState).
        if achievement_browser.take_full_repaint() {
            terminal.clear()?;
        }
        terminal.draw(|f| {
            let area = f.area();
            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(" Quest ");
            let inner = block.inner(area);
            f.render_widget(block, area);

            // Split inner into content + bottom-left footer
            let inner_chunks = ratatui::layout::Layout::default()
                .direction(ratatui::layout::Direction::Vertical)
                .constraints([
                    ratatui::layout::Constraint::Min(0),
                    ratatui::layout::Constraint::Length(1),
                ])
                .split(inner);
            let paragraph = Paragraph::new(text).alignment(ratatui::layout::Alignment::Left);
            f.render_widget(paragraph, inner_chunks[0]);

            let footer_line = Line::from(vec![
                Span::styled(
                    "[Esc]",
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" Quit", Style::default().fg(Color::Gray)),
            ]);
            f.render_widget(
                Paragraph::new(footer_line).alignment(ratatui::layout::Alignment::Left),
                inner_chunks[1],
            );

            // Draw overlays
            let layout_ctx = ui::responsive::LayoutContext::from_frame(f);
            if achievement_browser.showing {
                if title_browser.showing {
                    ui::title_browser_scene::render_title_browser(
                        f,
                        area,
                        global_achievements,
                        title_browser,
                        "",
                        &layout_ctx,
                    );
                } else {
                    ui::achievement_browser_scene::render_achievement_browser(
                        f,
                        area,
                        global_achievements,
                        achievement_browser,
                        enhancement,
                        &layout_ctx,
                    );
                }
            }
            if let Some(ref browser) = time_vault_browser {
                ui::time_vault_scene::draw_time_vault(f, area, browser, &layout_ctx);
            }
            if select_screen.cloud_restore_showing {
                select_screen.draw_cloud_restore_prompt(f, area);
            }
            if let Some(ref url) = browser_link_url {
                ui::bug_report_scene::draw_browser_link_modal(f, url, &layout_ctx);
            }
            if let Some(next) = sync.waiting_for() {
                let quitting = matches!(next, NextStep::Quit);
                ui::character_select::draw_sync_wait(f, area, quitting);
            }
        })?;

        crate::utils::perf_log::mark("splash_draw");

        let event_ready = event::poll(Duration::from_millis(100))?;
        crate::utils::perf_log::mark("splash_wait");
        if event_ready {
            let ev = event::read()?;
            if let event::Event::Resize(_, _) = &ev {
                terminal.clear()?;
                continue;
            }
            if let event::Event::Key(key_event) = ev {
                if key_event.kind != KeyEventKind::Press {
                    continue;
                }

                // Waiting for the cloud blocks all other input
                if let Some(next) = sync.waiting_for() {
                    let quitting = matches!(next, NextStep::Quit);
                    match key_event.code {
                        KeyCode::Char('s' | 'S') => sync.skip_wait(),
                        KeyCode::Enter if quitting => sync.go_back(),
                        KeyCode::Esc if !quitting => sync.go_back(),
                        _ => {}
                    }
                    continue;
                }

                // Browser link modal blocks all other input
                if browser_link_url.is_some() {
                    if matches!(key_event.code, KeyCode::Esc) {
                        browser_link_url = None;
                    }
                    continue;
                }

                // Cloud restore prompt blocks all other input
                if select_screen.cloud_restore_showing {
                    if !select_screen.cloud_restore_in_flight {
                        match key_event.code {
                            KeyCode::Esc => select_screen.skip_cloud_restore(),
                            KeyCode::Tab | KeyCode::BackTab => {
                                select_screen.cloud_restore_field =
                                    1 - select_screen.cloud_restore_field;
                            }
                            KeyCode::Backspace => {
                                if select_screen.cloud_restore_field == 0 {
                                    select_screen.cloud_restore_input.pop();
                                } else {
                                    select_screen.cloud_restore_repo.pop();
                                }
                                select_screen.cloud_restore_error = None;
                            }
                            KeyCode::Enter => {
                                if select_screen.cloud_restore_input.is_empty() {
                                    select_screen.cloud_restore_error =
                                        Some("Token cannot be empty".to_string());
                                } else if select_screen.cloud_restore_repo.is_empty() {
                                    select_screen.cloud_restore_error =
                                        Some("Repo name cannot be empty".to_string());
                                } else if !*cloud_op_in_flight {
                                    let token = select_screen.cloud_restore_input.clone();
                                    let repo_name = select_screen.cloud_restore_repo.clone();
                                    select_screen.cloud_restore_input.clear();
                                    select_screen.cloud_restore_repo =
                                        crate::history::cloud::DEFAULT_REPO_NAME.to_string();
                                    select_screen.cloud_restore_field = 0;
                                    select_screen.cloud_restore_error = None;
                                    select_screen.cloud_restore_in_flight = true;
                                    *cloud_status = CloudStatus::Syncing;
                                    *cloud_op_in_flight = true;
                                    let tx = cloud_tx.clone();
                                    let dir = quest_dir.to_path_buf();
                                    std::thread::spawn(move || {
                                        let tx2 = tx.clone();
                                        let result = std::panic::catch_unwind(
                                            std::panic::AssertUnwindSafe(|| {
                                                let res = match crate::history::cloud::link_and_pull(
                                                    &dir, &token, &repo_name,
                                                ) {
                                                    Ok(config) => CloudOpResult::Linked(config),
                                                    Err(e) => CloudOpResult::Failed(e),
                                                };
                                                let _ = tx.send(res);
                                            }),
                                        );
                                        if result.is_err() {
                                            let _ = tx2.send(CloudOpResult::Failed(
                                                "Cloud operation failed unexpectedly".to_string(),
                                            ));
                                        }
                                    });
                                }
                            }
                            KeyCode::Char(c) => {
                                if select_screen.cloud_restore_field == 0 {
                                    if select_screen.cloud_restore_input.len() < 100 {
                                        select_screen.cloud_restore_input.push(c);
                                        select_screen.cloud_restore_error = None;
                                    }
                                } else {
                                    let c = c.to_ascii_lowercase();
                                    if (c.is_ascii_lowercase()
                                        || c.is_ascii_digit()
                                        || c == '-'
                                        || c == '_')
                                        && select_screen.cloud_restore_repo.len() < 30
                                    {
                                        select_screen.cloud_restore_repo.push(c);
                                        select_screen.cloud_restore_error = None;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    continue;
                }

                // Time Vault overlay blocks other input when open
                let mut close_vault = false;
                if let Some(ref mut browser) = time_vault_browser {
                    let vault_action = handle_time_vault_input(key_event, browser);
                    match vault_action {
                        TimeVaultAction::Close => {
                            close_vault = true;
                        }
                        TimeVaultAction::Continue => {}
                        other => {
                            sync.vault_used();
                            handle_time_vault_action(
                                other,
                                browser,
                                history_repo,
                                character_manager,
                                haven,
                                enhancement,
                                global_achievements,
                                deep_state,
                                loom_state,
                                quest_dir,
                                cloud_config,
                                cloud_status,
                                cloud_username,
                                cloud_tx,
                                cloud_op_in_flight,
                            );
                        }
                    }
                }
                if close_vault {
                    time_vault_browser = None;
                    continue;
                }
                if time_vault_browser.is_some() {
                    continue;
                }

                // Achievement browser blocks other input
                if achievement_browser.showing {
                    if title_browser.showing {
                        let unlocked =
                            crate::achievements::titles::get_unlocked_titles(global_achievements);
                        match key_event.code {
                            KeyCode::Esc => title_browser.close(),
                            KeyCode::Up => title_browser.move_up(),
                            KeyCode::Down => title_browser.move_down(unlocked.len()),
                            KeyCode::Enter => {
                                if let Some(title_def) = unlocked.get(title_browser.selected_index)
                                {
                                    global_achievements.selected_title =
                                        Some(title_def.achievement_id);
                                    title_browser.close();
                                    let title = global_achievements.selected_title;
                                    let _ = achievements::save_selected_title(title);
                                }
                            }
                            KeyCode::Backspace => {
                                global_achievements.selected_title = None;
                                title_browser.close();
                                let title = global_achievements.selected_title;
                                let _ = achievements::save_selected_title(title);
                            }
                            _ => {}
                        }
                    } else {
                        let category_achievements = achievements::get_achievements_by_category(
                            achievement_browser.selected_category,
                        );
                        match key_event.code {
                            KeyCode::Up => achievement_browser.move_up(),
                            KeyCode::Down => {
                                let count = if achievement_browser.selected_category
                                    == achievements::AchievementCategory::Stats
                                {
                                    // Stats view scrolls by offset; the renderer
                                    // clamps and persists the real maximum.
                                    100
                                } else {
                                    category_achievements.len()
                                };
                                achievement_browser.move_down(count)
                            }
                            KeyCode::Left | KeyCode::Char(',') | KeyCode::Char('<') => {
                                achievement_browser.prev_category()
                            }
                            KeyCode::Right | KeyCode::Char('.') | KeyCode::Char('>') => {
                                achievement_browser.next_category()
                            }
                            KeyCode::Tab => achievement_browser.toggle_act(),
                            KeyCode::Esc | KeyCode::Char('a') | KeyCode::Char('A') => {
                                global_achievements.clear_recently_unlocked();
                                achievement_browser.close();
                            }
                            KeyCode::Char('t') | KeyCode::Char('T') => {
                                title_browser.open();
                            }
                            _ => {}
                        }
                    }
                    continue;
                }

                // Normal key dispatch
                match startup_key_action(key_event) {
                    StartupKeyAction::Select => {
                        // If on the "+ Create new hero" slot, go to creation
                        if characters.len() < 3 && select_screen.selected_index == characters.len()
                        {
                            sync.choose(NextStep::Create);
                            continue;
                        }
                        let input = SelectInput::Select;
                        let result = process_select_input(select_screen, input, &characters);
                        match result {
                            SelectResult::NoCharacters => sync.choose(NextStep::Create),
                            SelectResult::LoadCharacter(filename) => {
                                sync.choose(NextStep::Play(filename));
                            }
                            _ => {}
                        }
                    }
                    StartupKeyAction::Up => {
                        select_screen.move_up(&characters);
                    }
                    StartupKeyAction::Down => {
                        select_screen.move_down(&characters);
                    }
                    StartupKeyAction::New => {
                        if characters.len() < 3 {
                            sync.choose(NextStep::Create);
                        }
                    }
                    StartupKeyAction::Delete => {
                        if let Some(hero) = characters.get(select_screen.selected_index) {
                            sync.choose(NextStep::Delete(hero.filename.clone()));
                        }
                    }
                    StartupKeyAction::Rename => {
                        if let Some(hero) = characters.get(select_screen.selected_index) {
                            sync.choose(NextStep::Rename(hero.filename.clone()));
                        }
                    }
                    StartupKeyAction::Achievements => {
                        global_achievements.clear_pending_notifications();
                        achievement_browser.open();
                    }
                    StartupKeyAction::Quit => {
                        // A hero made or deleted here is in no snapshot yet.
                        unsaved_note = match history_repo {
                            Some(repo) if !characters.is_empty() => {
                                let snapshot = snapshot_files(character_manager, repo);
                                snapshot.err().map(|error| {
                                    format!(
                                        "Your progress is saved, but not in the Time Vault. {}",
                                        error.explain()
                                    )
                                })
                            }
                            _ => None,
                        };
                        sync.choose(NextStep::Quit);
                    }
                    StartupKeyAction::OpenWiki => {
                        let url = crate::core::constants::wiki_url_for_browser();
                        if crate::utils::bug_report::open_browser(&url).is_err() {
                            browser_link_url = Some(url);
                        }
                    }
                    StartupKeyAction::OpenBugReport => {
                        let url = "https://github.com/stphung/quest/issues/new".to_string();
                        if crate::utils::bug_report::open_browser(&url).is_err() {
                            browser_link_url = Some(url);
                        }
                    }
                    StartupKeyAction::OpenTimeVault => {
                        time_vault_browser = history_repo.and_then(|repo| {
                            open_vault(
                                repo,
                                quest_dir,
                                cloud_config.as_ref(),
                                cloud_status,
                                cloud_username.as_ref(),
                            )
                        });
                    }
                    StartupKeyAction::Ignore => {}
                }
            }
        }
    };

    Ok(action)
}

/// While there are no heroes, offer the cloud restore once per session. On first
/// launch, hero creation follows, also once: returns whether to open it now.
/// `can_restore` is false without a save history, which `--debug` turns off.
fn lead_to_first_hero(
    select_screen: &mut CharacterSelectScreen,
    no_heroes: bool,
    can_restore: bool,
    cloud_status: &CloudStatus,
) -> bool {
    if !no_heroes {
        select_screen.first_hero_pending = false;
        return false;
    }
    let restore_done = select_screen.cloud_restore_dismissed;
    let no_heroes_to_wait_for = match cloud_status {
        CloudStatus::Offline if can_restore && !restore_done => {
            select_screen.cloud_restore_showing = true;
            false
        }
        CloudStatus::Offline => true,
        // The cloud that was just restored has no heroes.
        CloudStatus::Linked => restore_done,
        // Heroes may be on their way, or there is a problem to look at.
        _ => false,
    };
    no_heroes_to_wait_for && std::mem::take(&mut select_screen.first_hero_pending)
}

/// Apply a cloud operation once it has finished. Call this every frame of the
/// start screen. The game has `cloud_sync::poll_cloud_result()`.
#[allow(clippy::too_many_arguments)]
fn poll_cloud(
    cloud_rx: &std::sync::mpsc::Receiver<CloudOpResult>,
    cloud_op_in_flight: &mut bool,
    select_screen: &mut CharacterSelectScreen,
    mut browser: Option<&mut TimeVaultState>,
    history_repo: Option<&HistoryRepo>,
    character_manager: &CharacterManager,
    haven: &mut haven::Haven,
    enhancement: &mut enhancement::EnhancementProgress,
    global_achievements: &mut achievements::Achievements,
    deep_state: &mut crate::deep::DeepState,
    loom_state: &mut crate::loom::LoomState,
    quest_dir: &std::path::Path,
    cloud_config: &mut Option<CloudConfig>,
    cloud_status: &mut CloudStatus,
    cloud_username: &mut Option<String>,
) {
    if let Some(browser) = browser.as_deref_mut() {
        browser.cloud_busy = *cloud_op_in_flight;
        browser.snapshot_error = history_repo.and_then(|repo| repo.snapshot_error());
        ask_about_waiting_conflict(quest_dir, browser);
    }
    if !*cloud_op_in_flight {
        return;
    }
    let Ok(result) = cloud_rx.try_recv() else {
        return;
    };
    *cloud_op_in_flight = false;
    // The restore offered on first launch.
    let was_cloud_restore = select_screen.cloud_restore_in_flight;
    select_screen.cloud_restore_in_flight = false;
    let mut downloaded = false;
    match report_replaced(result, history_repo, browser.as_deref_mut()) {
        CloudOpResult::Replaced { .. } => {} // Reported above.
        CloudOpResult::TokenValidated {
            username,
            token,
            repos,
        } => {
            *cloud_status = if cloud_config.is_some() {
                CloudStatus::Linked
            } else {
                CloudStatus::Offline
            };
            *cloud_username = Some(username);
            if let Some(browser) = browser.as_deref_mut() {
                browser.cloud_validated_token = Some(token);
                browser.cloud_repos = repos;
                browser.cloud_repo_selected = 0;
                browser.cloud_repo_input.clear();
                browser.cloud_username = cloud_username.clone();
                browser.cloud_current_repo = cloud_config
                    .as_ref()
                    .map(|c| crate::history::cloud::repo_name_from_url(&c.repo_url));
                browser.mode = crate::ui::time_vault_scene::BrowserMode::SelectingRepo;
            }
        }
        CloudOpResult::Linked(config) => {
            *cloud_username = Some(config.username.clone());
            *cloud_config = Some(config);
            if was_cloud_restore {
                select_screen.cloud_restore_showing = false;
                select_screen.cloud_restore_dismissed = true;
            }
            // Linking has downloaded what the cloud holds.
            downloaded = true;
        }
        // The cloud was unlinked while this ran.
        CloudOpResult::Pushed | CloudOpResult::Fetched | CloudOpResult::LocalKept { .. }
            if cloud_config.is_none() => {}
        CloudOpResult::Pushed => *cloud_status = status_after_upload(quest_dir),
        CloudOpResult::Fetched | CloudOpResult::LocalKept { .. } => downloaded = true,
        CloudOpResult::Unlinked => {
            *cloud_config = None;
            *cloud_username = None;
            *cloud_status = CloudStatus::Offline;
        }
        CloudOpResult::TokenUpdated(new_config) => {
            *cloud_username = Some(new_config.username.clone());
            *cloud_status = CloudStatus::Linked;
            *cloud_config = Some(new_config);
        }
        CloudOpResult::Failed(msg) => {
            if was_cloud_restore {
                select_screen.cloud_restore_error = Some(msg);
                *cloud_status = CloudStatus::Offline;
            } else if crate::history::cloud::is_auth_error(&msg) {
                *cloud_status = CloudStatus::TokenExpired;
            } else {
                *cloud_status = CloudStatus::Error(msg);
            }
        }
    }
    // Without a history there is no cloud. See `main()`.
    if let (true, Some(repo)) = (downloaded, history_repo) {
        let snapshot = || snapshot_files(character_manager, repo);
        if finish_pull(quest_dir, snapshot, cloud_status, browser.as_deref_mut()) {
            reload_account_state(
                haven,
                enhancement,
                global_achievements,
                deep_state,
                loom_state,
            );
        }
        if let Some(browser) = browser.as_deref_mut() {
            refresh_after_sync(repo, browser);
        }
    }
    if let Some(browser) = browser {
        browser.cloud_status = cloud_status.clone();
        browser.cloud_username = cloud_username.clone();
        browser.cloud_current_repo = cloud_config
            .as_ref()
            .map(|c| crate::history::cloud::repo_name_from_url(&c.repo_url));
    }
}

/// Handle a Time Vault action, including all cloud operations.
/// The `Close` action is handled by the caller (not passed here).
#[allow(clippy::too_many_arguments)]
fn handle_time_vault_action(
    action: TimeVaultAction,
    browser: &mut TimeVaultState,
    history_repo: Option<&HistoryRepo>,
    character_manager: &CharacterManager,
    haven: &mut haven::Haven,
    enhancement: &mut enhancement::EnhancementProgress,
    global_achievements: &mut achievements::Achievements,
    deep_state: &mut crate::deep::DeepState,
    loom_state: &mut crate::loom::LoomState,
    quest_dir: &std::path::Path,
    cloud_config: &mut Option<CloudConfig>,
    cloud_status: &mut CloudStatus,
    cloud_username: &mut Option<String>,
    cloud_tx: &std::sync::mpsc::Sender<CloudOpResult>,
    cloud_op_in_flight: &mut bool,
) {
    match action {
        TimeVaultAction::Close => {} // Handled by caller
        TimeVaultAction::RefreshCommits { branch_name } => {
            if let Some(repo) = history_repo {
                if let Ok(commits) = repo.list_commits(&branch_name) {
                    browser.commits = commits;
                }
            }
        }
        TimeVaultAction::Restore { commit_id } => {
            if let Some(repo) = history_repo {
                let replaced = snapshot_files(character_manager, repo)
                    .and_then(|()| repo.restore_to(&commit_id));
                if let Err(error) = replaced {
                    browser.error = Some(vault_error(&error));
                } else {
                    reload_account_state(
                        haven,
                        enhancement,
                        global_achievements,
                        deep_state,
                        loom_state,
                    );
                    refresh_vault_browser(repo, browser, None);
                }
            }
        }
        TimeVaultAction::Fork {
            commit_id,
            branch_name,
        } => {
            if let Some(repo) = history_repo {
                let replaced = snapshot_files(character_manager, repo)
                    .and_then(|()| repo.fork_timeline(&branch_name, &commit_id));
                if let Err(error) = replaced {
                    browser.error = Some(vault_error(&error));
                } else {
                    reload_account_state(
                        haven,
                        enhancement,
                        global_achievements,
                        deep_state,
                        loom_state,
                    );
                    refresh_vault_browser(repo, browser, None);
                }
            }
        }
        TimeVaultAction::SwitchBranch { branch_name } => {
            if let Some(repo) = history_repo {
                let replaced = snapshot_files(character_manager, repo)
                    .and_then(|()| repo.switch_timeline(&branch_name));
                if let Err(error) = replaced {
                    browser.error = Some(vault_error(&error));
                } else {
                    reload_account_state(
                        haven,
                        enhancement,
                        global_achievements,
                        deep_state,
                        loom_state,
                    );
                    refresh_vault_browser(repo, browser, Some(&branch_name));
                }
            }
        }
        TimeVaultAction::DeleteBranch { branch_name } => {
            if let Some(repo) = history_repo {
                match repo.delete_timeline(&branch_name) {
                    Ok(()) => refresh_vault_browser(repo, browser, None),
                    Err(error) => browser.error = Some(vault_error(&error)),
                }
            }
        }
        TimeVaultAction::Continue => {}
        TimeVaultAction::ValidateToken { token } => {
            if !*cloud_op_in_flight {
                *cloud_op_in_flight = true;
                let tx = cloud_tx.clone();
                let tok = token;
                std::thread::spawn(move || {
                    let tx2 = tx.clone();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        match crate::history::cloud::github_get_username(&tok) {
                            Ok(username) => {
                                let repos = crate::history::cloud::github_list_repos(&tok)
                                    .unwrap_or_default();
                                let _ = tx.send(CloudOpResult::TokenValidated {
                                    username,
                                    token: tok,
                                    repos,
                                });
                            }
                            Err(e) => {
                                let _ = tx.send(CloudOpResult::Failed(e));
                            }
                        }
                    }));
                    if result.is_err() {
                        let _ = tx2.send(CloudOpResult::Failed(
                            "Cloud operation failed unexpectedly".to_string(),
                        ));
                    }
                });
                browser.cloud_status = CloudStatus::Syncing;
            }
        }
        TimeVaultAction::ChangeRepo => {
            if !*cloud_op_in_flight {
                if let Some(ref config) = cloud_config {
                    *cloud_op_in_flight = true;
                    let tx = cloud_tx.clone();
                    let tok = config.token.clone();
                    std::thread::spawn(move || {
                        let tx2 = tx.clone();
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            match crate::history::cloud::github_get_username(&tok) {
                                Ok(username) => {
                                    let repos = crate::history::cloud::github_list_repos(&tok)
                                        .unwrap_or_default();
                                    let _ = tx.send(CloudOpResult::TokenValidated {
                                        username,
                                        token: tok,
                                        repos,
                                    });
                                }
                                Err(e) => {
                                    let _ = tx.send(CloudOpResult::Failed(e));
                                }
                            }
                        }));
                        if result.is_err() {
                            let _ = tx2.send(CloudOpResult::Failed(
                                "Cloud operation failed unexpectedly".to_string(),
                            ));
                        }
                    });
                    browser.cloud_status = CloudStatus::Syncing;
                }
            }
        }
        TimeVaultAction::LinkCloud {
            token,
            repo_name,
            private,
        } => {
            if !*cloud_op_in_flight {
                *cloud_status = CloudStatus::Syncing;
                *cloud_op_in_flight = true;
                browser.cloud_status = cloud_status.clone();
                let tx = cloud_tx.clone();
                let dir = quest_dir.to_path_buf();
                let tok = token;
                let rname = repo_name;
                std::thread::spawn(move || {
                    let tx2 = tx.clone();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let res =
                            match crate::history::cloud::link_github(&dir, &tok, &rname, private) {
                                Ok(config) => CloudOpResult::Linked(config),
                                Err(e) => CloudOpResult::Failed(e),
                            };
                        let _ = tx.send(res);
                    }));
                    if result.is_err() {
                        let _ = tx2.send(CloudOpResult::Failed(
                            "Cloud operation failed unexpectedly".to_string(),
                        ));
                    }
                });
            }
        }
        TimeVaultAction::PushCloud => {
            if !*cloud_op_in_flight {
                if let Some(ref config) = cloud_config {
                    *cloud_status = CloudStatus::Syncing;
                    browser.cloud_status = cloud_status.clone();
                    spawn_cloud_push(cloud_op_in_flight, cloud_tx, quest_dir, &config.token);
                }
            }
        }
        TimeVaultAction::PullCloud => {
            if !*cloud_op_in_flight {
                if let Some(ref config) = cloud_config {
                    *cloud_status = CloudStatus::Syncing;
                    browser.cloud_status = cloud_status.clone();
                    spawn_cloud_pull(cloud_op_in_flight, cloud_tx, quest_dir, &config.token);
                }
            }
        }
        TimeVaultAction::UnlinkCloud => {
            let _ = crate::history::cloud::unlink(quest_dir);
            *cloud_config = None;
            *cloud_username = None;
            *cloud_status = CloudStatus::Offline;
            browser.cloud_status = cloud_status.clone();
            browser.cloud_username = None;
        }
        TimeVaultAction::ResolveConflict {
            choice,
            branch_name,
        } => {
            let (Some(repo), Some(config)) = (history_repo, &cloud_config) else {
                return;
            };
            // Files saved since the last snapshot are on disk only.
            match snapshot_files(character_manager, repo) {
                Ok(()) => {
                    if resolve_conflict(
                        choice,
                        &branch_name,
                        quest_dir,
                        &config.token,
                        cloud_status,
                        Some(&mut *browser),
                        cloud_op_in_flight,
                        cloud_tx,
                    ) {
                        reload_account_state(
                            haven,
                            enhancement,
                            global_achievements,
                            deep_state,
                            loom_state,
                        );
                    }
                }
                Err(e) => *cloud_status = CloudStatus::Error(format!("Failed to back up: {e}")),
            }
            browser.cloud_status = cloud_status.clone();
            browser.cloud_username = cloud_username.clone();
            refresh_after_sync(repo, browser);
        }
        TimeVaultAction::UpdateToken { token } => {
            if !*cloud_op_in_flight {
                if let Some(ref config) = cloud_config {
                    *cloud_op_in_flight = true;
                    *cloud_status = CloudStatus::Syncing;
                    browser.cloud_status = cloud_status.clone();
                    let tx = cloud_tx.clone();
                    let dir = quest_dir.to_path_buf();
                    let cfg = config.clone();
                    std::thread::spawn(move || {
                        let tx2 = tx.clone();
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let res = match crate::history::cloud::update_token(&dir, &token, &cfg)
                            {
                                Ok(new_config) => CloudOpResult::TokenUpdated(new_config),
                                Err(e) => {
                                    if crate::history::cloud::is_auth_error(&e) {
                                        CloudOpResult::Failed("invalid token".to_string())
                                    } else {
                                        CloudOpResult::Failed(e)
                                    }
                                }
                            };
                            let _ = tx.send(res);
                        }));
                        if result.is_err() {
                            let _ = tx2.send(CloudOpResult::Failed(
                                "Cloud operation failed unexpectedly".to_string(),
                            ));
                        }
                    });
                }
            }
        }
    }
}

/// Load a character file and prepare it for entering the game.
fn load_character_for_game(
    character_manager: &CharacterManager,
    filename: &str,
    enhancement: &mut enhancement::EnhancementProgress,
    global_achievements: &mut achievements::Achievements,
    haven: &mut haven::Haven,
    deep_state: &mut crate::deep::DeepState,
) -> Option<(
    Box<GameState>,
    Option<crate::core::game_logic::OfflineReport>,
)> {
    match character_manager.load_character(filename) {
        Ok(mut state) => {
            // Initialize cached derived stats and prestige bonuses
            state.recalculate_derived_stats(&enhancement.levels);
            state.recalculate_prestige_bonuses();

            // Sanity check: clear stale enemy if HP is impossibly high
            let derived = state.cached_derived_stats;
            if let Some(enemy) = &state.combat_state.current_enemy {
                if enemy.max_hp > (derived.max_hp as f64 * 2.5) as u64 {
                    state.combat_state.current_enemy = None;
                }
            }

            // Sync achievements from character state (retroactive unlocks)
            global_achievements.sync_from_game_state(
                state.character_level,
                state.prestige_rank,
                state.fishing.rank,
                state.fishing.total_fish_caught,
                &state.zone_progression.defeated_bosses,
                Some(&state.character_name),
            );
            global_achievements.sync_from_haven(
                haven.discovered,
                &haven.rooms,
                Some(&state.character_name),
            );
            global_achievements
                .sync_from_ascension(state.ascension_level, Some(&state.character_name));

            // Retroactive enhancement/soulforge achievement sync
            if enhancement.discovered {
                global_achievements.on_soulforge_discovered(Some(&state.character_name));
            }
            global_achievements.on_enhancement_upgraded(
                enhancement.highest_level_reached,
                &enhancement.levels,
                enhancement.total_attempts,
                Some(&state.character_name),
            );

            log_synced_achievements(&mut state, global_achievements);

            // Act 1 stands still for a hero on the Voyage: no time away. The
            // Loom goes by the report, so it gets none either.
            if crate::vessel::on_voyage(&state) {
                state.last_save_time = chrono::Utc::now().timestamp();
                return Some((Box::new(state), None));
            }

            // Process offline progression
            let current_time = chrono::Utc::now().timestamp();
            let elapsed_seconds = current_time - state.last_save_time;

            let mut offline_report = if elapsed_seconds > 60 {
                apply_offline_xp(&mut state, haven)
            } else {
                None
            };

            // Process Power Core offline catchup: grant accumulated PR for
            // any cores that completed fill cycles while the game was closed.
            let power_core_pr = crate::power_cores::apply_offline_power_cores(
                &mut state,
                deep_state,
                global_achievements,
            );
            if power_core_pr > 0 {
                if let Some(ref mut report) = offline_report {
                    report.power_core_pr = power_core_pr;
                }
                // This grant happens after sync_from_game_state, so report the
                // new rank to keep prestige achievement progress current (#597).
                global_achievements.on_prestige(state.prestige_rank, Some(&state.character_name));
            }

            // Always sync last_save_time on load
            state.last_save_time = chrono::Utc::now().timestamp();

            Some((Box::new(state), offline_report))
        }
        Err(e) => {
            eprintln!("Failed to load character: {}", e);
            None
        }
    }
}

/// Refresh the Time Vault browser after a branch operation.
/// If `select_branch` is provided, finds it by name; otherwise clamps selection.
fn refresh_vault_browser(
    repo: &HistoryRepo,
    browser: &mut TimeVaultState,
    select_branch: Option<&str>,
) {
    if let Ok(branches) = repo.list_branches() {
        if let Some(name) = select_branch {
            browser.selected_branch = branches.iter().position(|b| b.name == name).unwrap_or(0);
        }
        browser.branches = branches;
        if browser.selected_branch >= browser.branches.len() {
            browser.selected_branch = browser.branches.len().saturating_sub(1);
        }
        if let Some(b) = browser.branches.get(browser.selected_branch) {
            browser.commits = repo.list_commits(&b.name).unwrap_or_default();
            browser.selected_commit = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::cloud::{self, ConflictChoice};
    use ratatui::crossterm::event::KeyModifiers;

    /// It used to say "You're already up to date." above the line that tells how
    /// to install the update.
    #[test]
    fn an_update_without_its_list_of_changes_is_still_offered() {
        let update = UpdateInfoStatus::UpdateAvailable(crate::utils::updater::UpdateInfo {
            current_version: "2026-01-01".to_string(),
            current_commit: "1111111".to_string(),
            new_version: "2026-02-02".to_string(),
            new_commit: "2222222".to_string(),
            changelog: vec![],
            changelog_times: vec![],
            changelog_total: 0,
            current_and_previous: vec![],
            current_and_previous_times: vec![],
        });
        let text = build_startup_splash_text(
            Some(&update),
            false,
            &[],
            0,
            &Default::default(),
            &CloudStatus::Offline,
            None,
            &haven::Haven::new(),
            &enhancement::EnhancementProgress::new(),
            &crate::deep::DeepState::new(),
            false,
            60,
        );
        let rows: Vec<String> = text.iter().map(|line| line.to_string()).collect();
        let screen = rows.join("\n");
        assert!(screen.contains("2026-02-02 (2222222)"), "{screen}");
        assert!(screen.contains("Run 'quest update'"), "{screen}");
        assert!(!screen.contains("up to date"), "{screen}");
    }

    /// The ages and the spinner on the start screen follow the clock that
    /// tests can stop.
    #[test]
    fn start_screen_takes_the_time_from_the_ui_clock() {
        use crate::utils::updater::UpdateInfo;
        let release = Utc.with_ymd_and_hms(2025, 6, 10, 12, 0, 0).unwrap();
        let draw = |age: chrono::Duration| {
            let now = (release + age).timestamp_millis() as u64;
            let _clock = ui::clock::freeze_at_millis(now);
            let update = UpdateInfoStatus::UpdateAvailable(UpdateInfo {
                current_version: "2025-06-01".to_string(),
                current_commit: "aaaaaaa".to_string(),
                new_version: "2025-06-10".to_string(),
                new_commit: "bbbbbbb".to_string(),
                changelog: vec!["Fix a bug".to_string()],
                changelog_times: vec![Some(release.to_rfc3339())],
                changelog_total: 1,
                current_and_previous: Vec::new(),
                current_and_previous_times: Vec::new(),
            });
            let text = build_startup_splash_text(
                Some(&update),
                false,
                &[],
                0,
                &achievements::Achievements::default(),
                &CloudStatus::Syncing,
                None,
                &haven::Haven::new(),
                &enhancement::EnhancementProgress::default(),
                &crate::deep::DeepState::new(),
                false,
                60,
            );
            text.iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>()
        };
        let days = chrono::Duration::days;
        assert!(
            draw(days(3)).contains("[-3d] Fix a bug"),
            "{}",
            draw(days(3))
        );
        assert!(draw(days(400)).contains("[-1y] Fix a bug"));
        assert_eq!(draw(days(3)), draw(days(3)));
    }

    /// The game starts from 16 rows, of which the text has 13.
    #[test]
    fn heroes_are_in_sight_on_the_start_screen_of_a_low_window() {
        let heroes: Vec<CharacterInfo> = ["Astrid", "Bjorn", "Sigrid"]
            .iter()
            .map(|name| CharacterInfo {
                character_id: String::new(),
                character_name: name.to_string(),
                filename: String::new(),
                character_level: 100,
                prestige_rank: 25,
                play_time_seconds: 0,
                last_save_time: 0,
                ascension_level: 3,
                is_corrupted: false,
            })
            .collect();
        let draw = |saved: usize, selected: usize, rows: usize| -> String {
            let text = build_startup_splash_text(
                None,
                true,
                &heroes[..saved],
                selected,
                &achievements::Achievements::default(),
                &CloudStatus::Offline,
                None,
                &haven::Haven::new(),
                &enhancement::EnhancementProgress::default(),
                &crate::deep::DeepState::new(),
                true,
                rows,
            );
            let rows: Vec<String> = text.iter().take(rows).map(Line::to_string).collect();
            rows.join("\n")
        };
        for rows in 13..60 {
            let screen = draw(0, 0, rows);
            assert!(screen.contains("[Enter] Create"), "{rows} rows\n{screen}");
            for saved in 1..=3 {
                for (i, hero) in heroes[..saved].iter().enumerate() {
                    let screen = draw(saved, i, rows);
                    let selected = format!("\u{25b6} {}", hero.character_name);
                    assert!(screen.contains(&selected), "{rows} rows\n{screen}");
                    assert!(screen.contains("[Enter] Play"), "{rows} rows\n{screen}");
                }
            }
        }
        assert!(!draw(3, 0, 13).contains("███"));
        assert!(draw(3, 0, 19).contains("███"));
        let whole = draw(3, 0, 23);
        assert!(
            whole.contains("███") && whole.contains("Welcome back"),
            "{whole}"
        );
    }

    #[test]
    fn test_startup_key_action_select_on_enter() {
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert!(matches!(startup_key_action(key), StartupKeyAction::Select));
    }

    #[test]
    fn test_startup_key_action_open_wiki_on_w() {
        let key = KeyEvent::new(KeyCode::Char('w'), KeyModifiers::NONE);
        assert!(matches!(
            startup_key_action(key),
            StartupKeyAction::OpenWiki
        ));
    }

    #[test]
    fn test_startup_key_action_time_vault_on_t() {
        let key = KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE);
        assert!(matches!(
            startup_key_action(key),
            StartupKeyAction::OpenTimeVault
        ));
    }

    #[test]
    fn test_startup_key_action_quit_on_escape() {
        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        assert!(matches!(startup_key_action(key), StartupKeyAction::Quit));
    }

    #[test]
    fn test_startup_key_action_ignore_other_keys() {
        let key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        assert!(matches!(startup_key_action(key), StartupKeyAction::Ignore));
    }

    #[test]
    fn test_wiki_url_for_browser_has_scheme() {
        let url = crate::core::constants::wiki_url_for_browser();
        assert!(url.starts_with("https://") || url.starts_with("http://"));
        assert!(url.ends_with(crate::core::constants::WIKI_URL));
    }

    /// Open a hero that was away for a day, with the Power Cores running and
    /// the Deep open. Returns whether the hero gained experience, whether it
    /// gained Prestige Ranks, and whether the Deep moved on.
    fn a_day_away(launched: bool) -> (bool, bool, bool) {
        let dir = crate::core::paths::test_support::QuestDirGuard::new();
        let manager = CharacterManager::with_dir(dir.path().to_path_buf()).unwrap();
        let mut hero = crate::fixtures::fresh("Hero", 0);
        hero.vessel_launched = launched;
        manager.save_character(&hero).unwrap();
        let now = chrono::Utc::now().timestamp();
        let day_ago = now - 24 * 3600;
        let path = dir.path().join("hero.json");
        let mut json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        json["last_save_time"] = day_ago.into();
        std::fs::write(&path, json.to_string()).unwrap();

        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.deepest_layer_reached = 30;
        let mut achievements = achievements::Achievements::default();
        for core in crate::power_cores::ALL_POWER_CORES {
            achievements.unlock(core.achievement_id, None);
            deep.persistent
                .power_core_last_granted
                .insert(core.achievement_id, day_ago);
        }
        let (state, report) = load_character_for_game(
            &manager,
            "hero.json",
            &mut Default::default(),
            &mut achievements,
            &mut haven::Haven::new(),
            &mut deep,
        )
        .unwrap();
        assert!(state.last_save_time >= now, "the day is not paid later");
        crate::main_helpers::offline::resolve_deep_offline(&mut deep, &mut achievements, &state);
        (
            report.is_some() || state.character_xp > 0 || state.character_level > 1,
            state.prestige_rank > 0,
            !deep.session.available_missions.is_empty(),
        )
    }

    #[test]
    fn a_hero_opened_after_a_day_is_paid_for_the_time_away() {
        assert_eq!(a_day_away(false), (true, true, true));
    }

    /// While Act 2 is off, a launched hero plays Act 1 as usual. While it is on
    /// (the `QUEST_ACT2=1 cargo test flag_on` step), Act 1 stands still.
    #[test]
    fn flag_on_a_hero_on_the_voyage_gets_no_time_away() {
        let act1 = !crate::vessel::act2_enabled();
        assert_eq!(a_day_away(true), (act1, act1, act1));
    }

    /// The start screen over a real vault and a cloud in a temp folder.
    struct StartScreen {
        dir: crate::core::paths::test_support::QuestDirGuard,
        remote: tempfile::TempDir,
        manager: CharacterManager,
        repo: HistoryRepo,
        git: git2::Repository,
        select: CharacterSelectScreen,
        browser: TimeVaultState,
        haven: haven::Haven,
        enhancement: enhancement::EnhancementProgress,
        achievements: achievements::Achievements,
        deep: crate::deep::DeepState,
        loom: crate::loom::LoomState,
        config: Option<CloudConfig>,
        status: CloudStatus,
        in_flight: bool,
        tx: std::sync::mpsc::Sender<CloudOpResult>,
        rx: std::sync::mpsc::Receiver<CloudOpResult>,
    }

    impl StartScreen {
        /// Nothing is saved, here or in the cloud.
        fn empty() -> Self {
            let dir = crate::core::paths::test_support::QuestDirGuard::new();
            let remote = tempfile::tempdir().unwrap();
            git2::Repository::init_bare(remote.path()).unwrap();
            let git = {
                HistoryRepo::init(dir.path()).unwrap();
                git2::Repository::open(dir.path()).unwrap()
            };
            let url = remote.path().to_str().unwrap().to_string();
            git.remote(cloud::REMOTE_NAME, &url).unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            Self {
                manager: CharacterManager::with_dir(dir.path().to_path_buf()).unwrap(),
                repo: HistoryRepo::init(dir.path()).unwrap(),
                git,
                select: CharacterSelectScreen::new(),
                browser: TimeVaultState::new(vec![], vec![]),
                haven: haven::Haven::new(),
                enhancement: Default::default(),
                achievements: Default::default(),
                deep: crate::deep::DeepState::new(),
                loom: crate::loom::LoomState::new(),
                config: Some(CloudConfig {
                    token: "token".to_string(),
                    username: "user".to_string(),
                    repo_url: url,
                }),
                status: CloudStatus::OutOfSync,
                in_flight: false,
                tx,
                rx,
                dir,
                remote,
            }
        }

        /// The first launch on a new computer. `cloud` is the level of the hero
        /// in a cloud that isn't linked yet.
        fn first_launch(cloud: Option<u32>) -> (Self, CloudConfig) {
            let mut screen = Self::empty();
            screen.status = CloudStatus::Offline;
            let config = screen.config.take().unwrap();
            if let Some(level) = cloud {
                screen.play_elsewhere(level);
            }
            screen.git.remote_delete(cloud::REMOTE_NAME).unwrap();
            (screen, config)
        }

        /// `branch` is being played and has diverged: level 2 here, 9 in the
        /// cloud. The hero's last autosave, level 7, is in no snapshot.
        fn with_conflict_on(branch: &str) -> Self {
            let screen = Self::empty();
            screen.save(1);
            screen.repo.commit_raw("snapshot").unwrap();
            if branch != "main" {
                let base = screen.tip("main").to_string();
                screen.repo.fork_timeline(branch, &base).unwrap();
            }
            screen.play_elsewhere(9);
            screen.save(2);
            screen.repo.commit_raw("snapshot").unwrap();
            screen.save(7);
            screen
        }

        /// Another machine plays the active timeline on and uploads it.
        fn play_elsewhere(&self, level: u32) {
            let head = self.git.head().unwrap();
            let base = head.peel_to_commit().unwrap();
            self.save(level);
            self.repo.commit_raw("from another machine").unwrap();
            let branch = head.shorthand().unwrap();
            cloud::force_push_branch(self.dir.path(), branch, "token").unwrap();
            self.git
                .reset(base.as_object(), git2::ResetType::Hard, None)
                .unwrap();
        }

        fn save(&self, level: u32) {
            let mut hero = crate::fixtures::fresh("Hero", 0);
            hero.character_level = level;
            self.manager.save_character(&hero).unwrap();
            let mut soulforge = enhancement::EnhancementProgress::new();
            soulforge.discovered = true;
            soulforge.levels = [level as u8; 7];
            enhancement::save_enhancement(&soulforge).unwrap();
        }

        /// The next save writes this. It must match the files on disk.
        fn assert_playing(&self, level: u32) {
            assert_eq!(self.level(), level);
            assert_eq!(self.enhancement.levels, [level as u8; 7]);
        }

        fn level(&self) -> u32 {
            let hero = self.manager.load_character("hero.json").unwrap();
            hero.character_level
        }

        fn tip(&self, branch: &str) -> git2::Oid {
            let branch = format!("refs/heads/{branch}");
            self.git.refname_to_id(&branch).unwrap()
        }

        fn resolve(&mut self, choice: ConflictChoice, branch: &str) {
            let branch_name = branch.to_string();
            self.act(TimeVaultAction::ResolveConflict {
                choice,
                branch_name,
            });
        }

        fn act(&mut self, action: TimeVaultAction) {
            handle_time_vault_action(
                action,
                &mut self.browser,
                Some(&self.repo),
                &self.manager,
                &mut self.haven,
                &mut self.enhancement,
                &mut self.achievements,
                &mut self.deep,
                &mut self.loom,
                self.dir.path(),
                &mut self.config,
                &mut self.status,
                &mut None,
                &self.tx,
                &mut self.in_flight,
            );
        }

        /// Wait for the running cloud operation and apply it.
        fn finish(&mut self) {
            assert!(self.in_flight);
            let result = self.rx.recv().unwrap();
            self.tx.send(result).unwrap();
            self.frame();
            assert!(!self.in_flight);
        }

        /// One frame of the start screen.
        fn frame(&mut self) {
            poll_cloud(
                &self.rx,
                &mut self.in_flight,
                &mut self.select,
                Some(&mut self.browser),
                Some(&self.repo),
                &self.manager,
                &mut self.haven,
                &mut self.enhancement,
                &mut self.achievements,
                &mut self.deep,
                &mut self.loom,
                self.dir.path(),
                &mut self.config,
                &mut self.status,
                &mut None,
            );
        }

        /// Make every snapshot fail. Restores fail too, but only after they
        /// have moved the timeline.
        fn block_snapshots(&self) {
            std::fs::write(self.git.path().join("index.lock"), "").unwrap();
        }

        fn asked_about(&self) -> Option<&cloud::BranchDivergence> {
            self.browser.cloud_divergence.as_ref()
        }

        /// What the start screen shows next.
        fn shows(&mut self) -> Shown {
            let no_heroes = self.manager.list_characters().unwrap().is_empty();
            if lead_to_first_hero(&mut self.select, no_heroes, true, &self.status) {
                Shown::HeroCreation
            } else if self.select.cloud_restore_showing {
                Shown::RestorePrompt
            } else {
                Shown::StartScreen
            }
        }

        /// Submit the restore prompt and wait for `result`.
        fn restore(&mut self, result: Result<CloudConfig, String>) {
            self.select.cloud_restore_in_flight = true;
            self.status = CloudStatus::Syncing;
            self.in_flight = true;
            assert_eq!(self.shows(), Shown::RestorePrompt, "while linking");
            let result = result.map_or_else(CloudOpResult::Failed, CloudOpResult::Linked);
            self.tx.send(result).unwrap();
            self.finish();
            assert!(!self.select.cloud_restore_in_flight);
        }
    }

    #[derive(Debug, PartialEq)]
    enum Shown {
        RestorePrompt,
        HeroCreation,
        StartScreen,
    }

    /// #863. Cancelling hero creation must lead to the start screen, where the
    /// player can quit, not back to one of the two screens before it.
    #[test]
    fn first_launch_offers_the_restore_and_then_hero_creation_once() {
        let (mut screen, _config) = StartScreen::first_launch(None);
        assert_eq!(screen.shows(), Shown::RestorePrompt);
        assert_eq!(screen.shows(), Shown::RestorePrompt, "until it is skipped");
        screen.select.skip_cloud_restore();
        assert_eq!(screen.shows(), Shown::HeroCreation);
        assert_eq!(screen.shows(), Shown::StartScreen);

        screen.save(1);
        assert_eq!(screen.shows(), Shown::StartScreen);
        screen.manager.delete_character("hero.json").unwrap();
        assert_eq!(screen.shows(), Shown::StartScreen, "skipped before");
    }

    #[test]
    fn a_restore_on_first_launch_shows_the_heroes_it_brought() {
        let (mut screen, config) = StartScreen::first_launch(Some(9));
        assert_eq!(screen.shows(), Shown::RestorePrompt);
        cloud::link_and_fetch(screen.dir.path(), &config).unwrap();
        screen.restore(Ok(config));
        assert!(matches!(screen.status, CloudStatus::Linked));
        assert_eq!(screen.shows(), Shown::StartScreen);
        screen.assert_playing(9);
    }

    #[test]
    fn a_restore_from_a_cloud_without_heroes_leads_to_hero_creation() {
        let (mut screen, config) = StartScreen::first_launch(None);
        assert_eq!(screen.shows(), Shown::RestorePrompt);
        cloud::link_and_fetch(screen.dir.path(), &config).unwrap();
        screen.restore(Ok(config));
        assert!(matches!(screen.status, CloudStatus::Linked));
        assert_eq!(screen.shows(), Shown::HeroCreation);
        assert_eq!(screen.shows(), Shown::StartScreen);
    }

    #[test]
    fn a_failed_restore_can_be_tried_again_or_skipped() {
        let (mut screen, config) = StartScreen::first_launch(Some(9));
        assert_eq!(screen.shows(), Shown::RestorePrompt);
        for error in ["http status: 401", "Connection refused"] {
            screen.restore(Err(error.to_string()));
            assert_eq!(screen.select.cloud_restore_error.as_deref(), Some(error));
            assert_eq!(screen.shows(), Shown::RestorePrompt, "{error}");
        }

        let mut skipped = CharacterSelectScreen::new();
        skipped.cloud_restore_error = Some("http status: 401".to_string());
        skipped.skip_cloud_restore();
        assert!(!skipped.cloud_restore_showing && skipped.cloud_restore_error.is_none());
        let offline = &CloudStatus::Offline;
        assert!(lead_to_first_hero(&mut skipped, true, true, offline));

        cloud::link_and_fetch(screen.dir.path(), &config).unwrap();
        screen.restore(Ok(config));
        assert_eq!(screen.shows(), Shown::StartScreen);
        screen.assert_playing(9);
    }

    /// `--debug` turns the save history off.
    #[test]
    fn first_launch_without_a_save_history_goes_straight_to_hero_creation() {
        let mut select = CharacterSelectScreen::new();
        let offline = &CloudStatus::Offline;
        assert!(lead_to_first_hero(&mut select, true, false, offline));
        assert!(!lead_to_first_hero(&mut select, true, false, offline));
        assert!(!select.cloud_restore_showing);
    }

    /// The player can create a hero or wait there for the download.
    #[test]
    fn a_linked_cloud_without_heroes_here_stays_on_the_start_screen() {
        let (mut screen, _config) = StartScreen::first_launch(None);
        for status in [
            CloudStatus::Syncing,
            CloudStatus::Linked,
            CloudStatus::OutOfSync,
            CloudStatus::TokenExpired,
            CloudStatus::Error("no network".to_string()),
        ] {
            screen.status = status;
            assert_eq!(screen.shows(), Shown::StartScreen, "{:?}", screen.status);
        }
    }

    #[test]
    fn deleting_the_last_hero_offers_the_restore_but_not_hero_creation() {
        let (mut screen, _config) = StartScreen::first_launch(None);
        screen.save(1);
        assert_eq!(screen.shows(), Shown::StartScreen);
        screen.manager.delete_character("hero.json").unwrap();
        assert_eq!(screen.shows(), Shown::RestorePrompt);
        screen.select.skip_cloud_restore();
        assert_eq!(screen.shows(), Shown::StartScreen);
    }

    /// #840 and #856, on the start screen. The hero's last autosave is on disk
    /// but in no snapshot, and the timeline that conflicts may not be `main`.
    #[test]
    fn keep_both_on_the_start_screen_backs_up_the_last_autosave() {
        for branch in ["main", "side"] {
            let mut screen = StartScreen::with_conflict_on(branch);
            let main = screen.tip("main");
            screen.resolve(ConflictChoice::KeepBoth, branch);
            assert!(matches!(screen.status, CloudStatus::Linked), "{branch}");
            screen.assert_playing(9);
            if branch != "main" {
                assert_eq!(screen.tip("main"), main);
            }

            let mut names = screen.browser.branches.iter().map(|branch| &branch.name);
            let backup = names.find(|name| name.starts_with(&format!("backup-{branch}-")));
            let backup = backup.expect("a backup timeline");
            screen.repo.switch_timeline(backup).unwrap();
            assert_eq!(screen.level(), 7, "{branch}");
        }
    }

    /// The next conflict must be asked about, with what the hero really has.
    #[test]
    fn keep_local_on_the_start_screen_goes_on_with_the_pull() {
        let mut screen = StartScreen::with_conflict_on("side");
        snapshot_files(&screen.manager, &screen.repo).unwrap();
        screen.repo.switch_timeline("main").unwrap();
        cloud::force_push_branch(screen.dir.path(), "main", "token").unwrap();
        screen.play_elsewhere(8);
        assert_eq!(screen.level(), 1);

        screen.resolve(ConflictChoice::KeepLocal, "side");
        // The hero is played on while the upload runs.
        screen.save(5);
        screen.finish();
        assert!(matches!(screen.status, CloudStatus::OutOfSync));
        assert_eq!(screen.level(), 5);
        let asked = screen.asked_about().expect("a conflict");
        assert_eq!(asked.branch_name, "main");
        assert_eq!(asked.local[0].character_level, 5);
        let newest = &screen.browser.commits[0];
        assert_eq!(newest.level, 5, "the new snapshot is in the list");

        screen.resolve(ConflictChoice::UseCloud, "main");
        assert!(matches!(screen.status, CloudStatus::Linked));
        screen.assert_playing(8);
        let remote = git2::Repository::open(screen.remote.path()).unwrap();
        let uploaded = remote.refname_to_id("refs/heads/side").unwrap();
        assert_eq!(uploaded, screen.tip("side"));
    }

    #[test]
    fn a_pull_on_the_start_screen_reloads_the_account() {
        let mut screen = StartScreen::with_conflict_on("main");
        screen.resolve(ConflictChoice::UseCloud, "main");
        screen.play_elsewhere(12);
        screen.assert_playing(9);
        let (dir, tx) = (screen.dir.path(), &screen.tx);
        spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
        screen.finish();
        assert!(matches!(screen.status, CloudStatus::Linked));
        screen.assert_playing(12);
    }

    /// #861: the hero's last autosave was replaced without a word.
    #[test]
    fn a_pull_on_the_start_screen_asks_about_the_last_autosave() {
        let mut screen = StartScreen::with_conflict_on("main");
        screen.resolve(ConflictChoice::UseCloud, "main");
        screen.play_elsewhere(12);
        screen.save(10);
        let (dir, tx) = (screen.dir.path(), &screen.tx);
        spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
        screen.finish();
        assert!(matches!(screen.status, CloudStatus::OutOfSync));
        assert_eq!(screen.level(), 10);
        let asked = screen.asked_about().expect("a conflict");
        let level = |heroes: &[cloud::HeroSummary]| heroes[0].character_level;
        assert_eq!((level(&asked.local), level(&asked.cloud)), (10, 12));

        screen.resolve(ConflictChoice::KeepBoth, "main");
        screen.assert_playing(12);
    }

    /// A hero made a minute ago used to stand for the whole account, so
    /// discarding these saves looked safe.
    #[test]
    fn a_conflict_shows_every_hero() {
        let mut screen = StartScreen::with_conflict_on("main");
        screen.save(50);
        let mut newest = crate::fixtures::fresh("Newest", 0);
        newest.last_save_time += 3600;
        screen.manager.save_character(&newest).unwrap();
        snapshot_files(&screen.manager, &screen.repo).unwrap();

        let (dir, tx) = (screen.dir.path(), &screen.tx);
        spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
        screen.finish();
        let asked = screen.asked_about().expect("a conflict");
        let heroes = |heroes: &[cloud::HeroSummary]| -> Vec<(String, u32)> {
            let hero =
                |hero: &cloud::HeroSummary| (hero.character_name.clone(), hero.character_level);
            heroes.iter().map(hero).collect()
        };
        let (old, new) = (("Hero".to_string(), 50), ("Newest".to_string(), 1));
        assert_eq!(heroes(&asked.local), [old, new]);
        assert_eq!(heroes(&asked.cloud), [("Hero".to_string(), 9)]);
    }

    #[test]
    fn a_result_that_comes_after_unlinking_is_ignored_on_the_start_screen() {
        for late in [CloudOpResult::Pushed, CloudOpResult::Fetched] {
            let mut screen = StartScreen::with_conflict_on("main");
            screen.config = None;
            screen.status = CloudStatus::Offline;
            screen.in_flight = true;
            screen.tx.send(late).unwrap();
            screen.finish();
            assert!(matches!(screen.status, CloudStatus::Offline));
            assert!(screen.asked_about().is_none());
        }
    }

    /// From the restore prompt or the Time Vault. The download runs in the
    /// background, so it must not touch any file itself.
    #[test]
    fn linking_on_the_start_screen_asks_about_progress_in_no_snapshot() {
        for (played, from_prompt) in [(false, true), (true, true), (false, false), (true, false)] {
            let mut screen = StartScreen::with_conflict_on("main");
            screen.resolve(ConflictChoice::UseCloud, "main");
            screen.play_elsewhere(12);
            if played {
                screen.save(10);
            }
            let config = screen.config.take().unwrap();
            cloud::link_and_fetch(screen.dir.path(), &config).unwrap();
            assert_eq!(screen.level(), if played { 10 } else { 9 });

            screen.select.cloud_restore_in_flight = from_prompt;
            screen.select.cloud_restore_showing = from_prompt;
            screen.in_flight = true;
            screen.tx.send(CloudOpResult::Linked(config)).unwrap();
            screen.finish();
            assert!(!screen.select.cloud_restore_showing);
            assert!(screen.config.is_some());
            if played {
                assert!(matches!(screen.status, CloudStatus::OutOfSync));
                assert_eq!(screen.level(), 10);
            } else {
                assert!(matches!(screen.status, CloudStatus::Linked));
                screen.assert_playing(12);
            }
        }
    }

    /// `quest update` adds a backup folder. That alone used to count as
    /// progress, so newer saves in the cloud led to a conflict.
    #[test]
    fn only_progress_besides_a_new_backup_asks_about_newer_cloud_saves() {
        type Act = fn(&StartScreen);
        let ways: [(&str, bool, Act); 6] = [
            ("only updated", false, |_| {}),
            ("closed from the start screen", false, |screen| {
                snapshot_files(&screen.manager, &screen.repo).unwrap();
            }),
            ("played on", true, |screen| screen.save(10)),
            ("a new hero", true, |screen| {
                let hero = crate::fixtures::fresh("Newest", 0);
                screen.manager.save_character(&hero).unwrap();
            }),
            ("a hero deleted", true, |screen| {
                screen.manager.delete_character("hero.json").unwrap();
            }),
            ("an older backup changed", true, |screen| {
                std::fs::write(screen.dir.path().join("backups/old/hero.json"), "?").unwrap();
            }),
        ];
        for (way, asks, act) in ways {
            let mut screen = StartScreen::empty();
            let old = screen.dir.path().join("backups/old");
            std::fs::create_dir_all(&old).unwrap();
            std::fs::write(old.join("hero.json"), "{}").unwrap();
            screen.save(9);
            screen.repo.commit_raw("snapshot").unwrap();
            screen.play_elsewhere(12);
            let backup = crate::utils::updater::backup_saves().unwrap().unwrap();
            act(&screen);

            let (dir, tx) = (screen.dir.path(), &screen.tx);
            spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
            screen.finish();
            assert_eq!(screen.asked_about().is_some(), asks, "{way}");
            if !asks {
                screen.assert_playing(12);
            }
            assert!(backup.join("hero.json").exists(), "{way}");

            // The backup joins the next snapshot.
            screen.save(13);
            snapshot_files(&screen.manager, &screen.repo).unwrap();
            let tree = screen.git.head().unwrap().peel_to_tree().unwrap();
            let file = backup.join("hero.json");
            let file = file.strip_prefix(screen.dir.path()).unwrap();
            assert!(tree.get_path(file).is_ok(), "{way}");
        }
    }

    #[test]
    fn nothing_is_replaced_on_the_start_screen_without_a_snapshot() {
        let backup_failed =
            |status: &CloudStatus| matches!(status, CloudStatus::Error(e) if e.contains("back up"));
        for choice in [ConflictChoice::UseCloud, ConflictChoice::KeepBoth] {
            let mut screen = StartScreen::with_conflict_on("main");
            let main = screen.tip("main");
            screen.block_snapshots();
            screen.resolve(choice, "main");
            assert!(backup_failed(&screen.status), "{:?}", screen.status);
            assert_eq!(screen.tip("main"), main);
            assert_eq!(screen.level(), 7);
        }

        // The same for a pull, also the rest of one after "Keep local".
        for result in [
            CloudOpResult::Fetched,
            CloudOpResult::LocalKept { pushed: true },
        ] {
            let mut screen = StartScreen::with_conflict_on("main");
            screen.resolve(ConflictChoice::UseCloud, "main");
            screen.play_elsewhere(12);
            let main = screen.tip("main");
            screen.save(10);
            screen.block_snapshots();
            screen.in_flight = true;
            screen.tx.send(result).unwrap();
            screen.finish();
            assert!(backup_failed(&screen.status), "{:?}", screen.status);
            assert_eq!(screen.tip("main"), main);
            assert_eq!(screen.level(), 10);
        }
    }

    #[test]
    fn nothing_is_replaced_from_the_start_screen_while_the_history_is_locked() {
        let mut screen = StartScreen::with_conflict_on("main");
        let main = screen.tip("main");
        let first = screen.git.find_commit(main).unwrap().parent_id(0).unwrap();
        let first = first.to_string();
        screen.repo.fork_timeline("old", &first).unwrap();
        screen.repo.switch_timeline("main").unwrap();
        // In no snapshot yet.
        screen.save(9);
        screen.block_snapshots();
        for action in [
            TimeVaultAction::Restore {
                commit_id: first.clone(),
            },
            TimeVaultAction::Fork {
                commit_id: first.clone(),
                branch_name: "new".into(),
            },
            TimeVaultAction::SwitchBranch {
                branch_name: "old".into(),
            },
        ] {
            screen.browser.error = None;
            screen.act(action);
            let error = screen.browser.error.clone().unwrap();
            assert!(error.contains("/.git/index.lock"), "{error}");
            assert_eq!((screen.level(), screen.tip("main")), (9, main));
        }
    }

    /// What git reports when the server stops answering (#862).
    const NO_ANSWER: &str = "Failed to fetch from cloud: could not read from socket: \
                             timed out; class=Net (12); code=Timeout (-37)";

    #[test]
    fn a_cloud_that_stops_answering_can_be_tried_again_on_the_start_screen() {
        let mut screen = StartScreen::with_conflict_on("main");
        screen.resolve(ConflictChoice::UseCloud, "main");
        screen.status = CloudStatus::Syncing;
        screen.in_flight = true;
        let failed = CloudOpResult::Failed(NO_ANSWER.to_string());
        screen.tx.send(failed).unwrap();
        screen.finish();
        assert_eq!(screen.status, CloudStatus::Error(NO_ANSWER.to_string()));
        assert_eq!(screen.browser.cloud_status, screen.status);
        assert!(!screen.browser.can_link_cloud(), "it is still linked");

        screen.play_elsewhere(12);
        let (dir, tx) = (screen.dir.path(), &screen.tx);
        spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
        screen.finish();
        assert_eq!(screen.status, CloudStatus::Linked);
        screen.assert_playing(12);
    }

    /// The prompt ignores every key while a restore is running.
    #[test]
    fn a_restore_that_gets_no_answer_gives_the_prompt_back() {
        let mut screen = StartScreen::with_conflict_on("main");
        screen.config = None;
        screen.status = CloudStatus::Syncing;
        screen.in_flight = true;
        screen.select.cloud_restore_showing = true;
        screen.select.cloud_restore_in_flight = true;
        let failed = CloudOpResult::Failed(NO_ANSWER.to_string());
        screen.tx.send(failed).unwrap();
        screen.finish();
        assert!(!screen.select.cloud_restore_in_flight);
        assert_eq!(screen.status, CloudStatus::Offline);
        assert!(screen.browser.can_link_cloud());

        let backend = ratatui::backend::TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| screen.select.draw_cloud_restore_prompt(f, f.area()))
            .unwrap();
        let shown = terminal.backend().to_string();
        assert!(shown.contains("GitHub timed out — try again"), "{shown}");
        assert!(shown.contains("[Enter] Link"), "{shown}");
    }

    #[test]
    fn a_conflict_on_the_start_screen_waits_until_another_dialog_is_closed() {
        let mut screen = StartScreen::with_conflict_on("side");
        screen.browser.mode = BrowserMode::ConfirmPush;
        let (dir, tx) = (screen.dir.path(), &screen.tx);
        spawn_cloud_pull(&mut screen.in_flight, tx, dir, "token");
        screen.finish();
        screen.frame();
        assert!(screen.asked_about().is_none());

        screen.browser.mode = BrowserMode::Browse;
        screen.frame();
        assert_eq!(screen.asked_about().unwrap().branch_name, "side");
    }
}
