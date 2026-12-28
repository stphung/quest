//! The text of the start screen.

use crate::achievements;
use crate::character::manager::CharacterInfo;
use crate::core::clock::UtcTime;
use crate::enhancement;
use crate::haven;
use crate::history::cloud::{CloudConfig, CloudStatus};
use crate::ui;
use crate::ui::stats_prestige::to_roman;
use crate::ui::throbber::block_spinner_char;
use crate::utils::updater::UpdateInfoStatus;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

fn parse_timestamp_utc(timestamp: &str) -> Option<UtcTime> {
    timestamp
        .parse()
        .ok()
        .or_else(|| UtcTime::from_date(timestamp))
}

fn compact_relative_label(timestamp: &str, sign: char, now: UtcTime) -> Option<String> {
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    const WEEK: i64 = 7 * DAY;
    const MONTH: i64 = 30 * DAY;
    const YEAR: i64 = 365 * DAY;

    let then = parse_timestamp_utc(timestamp)?;
    let seconds = (now - then).as_secs().abs();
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

fn with_relative_prefix(item: &str, timestamp: Option<&str>, sign: char, now: UtcTime) -> String {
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
pub(super) fn build_startup_splash_text(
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
                    Some(r) => format!("linked @ {}", r),
                    None => "linked".to_string(),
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
    // A manual import can leave more than three files in the folder.
    let first = selected_index.saturating_sub(2);
    for i in first..first + 3 {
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
    } else if characters
        .get(selected_index)
        .is_some_and(|hero| hero.is_corrupted)
    {
        vec![
            Span::styled("  ╰ ", hero_border),
            Span::styled("[D]", key_style),
            Span::styled(" Delete", label_style),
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
                        now,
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
                        now,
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
                        now,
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

#[cfg(test)]
mod tests {
    use super::*;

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
        use crate::core::clock::SignedDuration;
        use crate::utils::updater::UpdateInfo;
        let release = "2025-06-10T12:00:00Z".parse::<UtcTime>().unwrap();
        let draw = |age: SignedDuration| {
            let now = (release + age).as_millis() as u64;
            let _clock = ui::clock::freeze_at_millis(now);
            let update = UpdateInfoStatus::UpdateAvailable(UpdateInfo {
                current_version: "2025-06-01".to_string(),
                current_commit: "aaaaaaa".to_string(),
                new_version: "2025-06-10".to_string(),
                new_commit: "bbbbbbb".to_string(),
                changelog: vec!["Fix a bug".to_string()],
                changelog_times: vec![Some(release.to_string())],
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
        let days = |days: i64| SignedDuration::from_hours(24 * days);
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
        let mut heroes: Vec<CharacterInfo> = ["Astrid", "Bjorn", "Sigrid", "extra"]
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
        heroes[3].filename = "broken.json".into();
        heroes[3].is_corrupted = true;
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
        let damaged = draw(4, 3, 15);
        assert!(
            damaged.contains("broken.json") && damaged.contains("[D] Delete"),
            "{damaged}"
        );
        assert!(!damaged.contains("[Enter] Play") && !damaged.contains("[R] Rename"));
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
}
