//! The start screen, update checks and loading a hero for play.

use crate::achievements;
use crate::character::input::{process_select_input, SelectInput, SelectResult};
use crate::character::manager::CharacterManager;
use crate::core::clock;
use crate::core::constants::{UPDATE_CHECK_INTERVAL_SECONDS, UPDATE_CHECK_JITTER_SECONDS};
use crate::core::game_state::GameState;
use crate::enhancement;
use crate::haven;
use crate::ui;
use crate::ui::achievement_browser_scene::AchievementBrowserState;
use crate::ui::character_select::CharacterSelectScreen;
use crate::ui::title_browser_scene::TitleBrowserState;
use crate::utils::updater::UpdateInfoStatus;
use rand::RngExt;
use ratatui::crossterm::event::{self, KeyCode, KeyEvent, KeyEventKind};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::thread::JoinHandle;
use std::time::Duration;

use super::achievements::clear_synced_achievements;
use super::offline::apply_offline_xp;
use super::splash_text::build_startup_splash_text;

/// Returns the update check interval with random jitter applied.
/// Jitter spreads checks across [base - jitter, base + jitter] to avoid
/// simultaneous API requests from many clients.
pub fn jittered_update_interval() -> Duration {
    let mut rng = rand::rng();
    let jitter = rng.random_range(0..=2 * UPDATE_CHECK_JITTER_SECONDS);
    let interval = UPDATE_CHECK_INTERVAL_SECONDS - UPDATE_CHECK_JITTER_SECONDS + jitter;
    Duration::from_secs(interval)
}

enum StartupKeyAction {
    Up,
    Down,
    Select,
    New,
    Delete,
    Rename,
    Achievements,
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
    Quit,
}

/// Show the unified startup splash + character select screen.
#[allow(clippy::too_many_arguments)]
pub fn show_startup_splash_screen(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    update_check_handle: &mut Option<JoinHandle<UpdateInfoStatus>>,
    update_status: &mut Option<UpdateInfoStatus>,
    haven: &mut haven::Haven,
    enhancement: &mut enhancement::EnhancementProgress,
    global_achievements: &mut achievements::Achievements,
    character_manager: &CharacterManager,
    select_screen: &mut CharacterSelectScreen,
    achievement_browser: &mut AchievementBrowserState,
    title_browser: &mut TitleBrowserState,
    deep_state: &mut crate::deep::DeepState,
) -> io::Result<StartupSplashResult> {
    let mut browser_link_url: Option<String> = None;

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

        crate::utils::perf_log::mark("splash_update");
        // Refresh character list
        let characters = character_manager.list_characters()?;
        select_screen.follow_hero(&characters);
        crate::utils::perf_log::mark("splash_list");

        if lead_to_first_hero(select_screen, characters.is_empty()) {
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
            haven,
            enhancement,
            deep_state,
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
            if let Some(ref url) = browser_link_url {
                ui::bug_report_scene::draw_browser_link_modal(f, url, &layout_ctx);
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

                // Browser link modal blocks all other input
                if browser_link_url.is_some() {
                    if matches!(key_event.code, KeyCode::Esc) {
                        browser_link_url = None;
                    }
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
                            break StartupSplashResult::GoToCreation;
                        }
                        let input = SelectInput::Select;
                        let result = process_select_input(select_screen, input, &characters);
                        match result {
                            SelectResult::NoCharacters => break StartupSplashResult::GoToCreation,
                            SelectResult::LoadCharacter(filename) => {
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
                    StartupKeyAction::Up => {
                        select_screen.move_up(&characters);
                    }
                    StartupKeyAction::Down => {
                        select_screen.move_down(&characters);
                    }
                    StartupKeyAction::New => {
                        if characters.len() < 3 {
                            break StartupSplashResult::GoToCreation;
                        }
                    }
                    StartupKeyAction::Delete => {
                        if characters.get(select_screen.selected_index).is_some() {
                            break StartupSplashResult::GoToDelete;
                        }
                    }
                    StartupKeyAction::Rename => {
                        if characters
                            .get(select_screen.selected_index)
                            .is_some_and(|hero| !hero.is_corrupted)
                        {
                            break StartupSplashResult::GoToRename;
                        }
                    }
                    StartupKeyAction::Achievements => {
                        global_achievements.clear_pending_notifications();
                        achievement_browser.open();
                    }
                    StartupKeyAction::Quit => break StartupSplashResult::Quit,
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
                    StartupKeyAction::Ignore => {}
                }
            }
        }
    };

    Ok(action)
}

/// Offer creation on the first empty startup, never on cancel or deletion.
fn lead_to_first_hero(screen: &mut CharacterSelectScreen, empty: bool) -> bool {
    std::mem::take(&mut screen.first_hero_pending) && empty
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

            clear_synced_achievements(global_achievements);

            // Act 1 stands still for a hero on the Voyage: no time away. The
            // Loom goes by the report, so it gets none either.
            if crate::vessel::on_voyage(&state) {
                state.last_save_time = clock::now_secs();
                return Some((Box::new(state), None));
            }

            // Process offline progression
            let current_time = clock::now_secs();
            let elapsed_seconds = current_time - state.last_save_time;

            let mut offline_report = if elapsed_seconds > 60 {
                apply_offline_xp(&mut state, haven, global_achievements)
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
            state.last_save_time = clock::now_secs();

            Some((Box::new(state), offline_report))
        }
        Err(e) => {
            eprintln!("Failed to load character: {}", e);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::KeyModifiers;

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
    fn roster_ignores_t() {
        let key = KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE);
        assert!(matches!(startup_key_action(key), StartupKeyAction::Ignore));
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
        let now = clock::now_secs();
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
    #[test]
    fn first_launch_offers_creation_once() {
        let mut screen = CharacterSelectScreen::new();
        assert!(lead_to_first_hero(&mut screen, true));
        assert!(!lead_to_first_hero(&mut screen, true));
    }
    #[test]
    fn deleting_the_last_hero_returns_to_the_roster() {
        let mut screen = CharacterSelectScreen::new();
        assert!(!lead_to_first_hero(&mut screen, false));
        assert!(!lead_to_first_hero(&mut screen, true));
    }
}
