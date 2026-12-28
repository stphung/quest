//! Carries out what an [`InputResult`] asks for: saves, Time Vault actions, and
//! leaving the game loop.

use crate::core::clock::{self, UtcTime};
use std::path::Path;
use std::time::Instant;

use crate::achievements::Achievements;
use crate::character::manager::{sanitize_name, CharacterManager};
use crate::core::game_state::GameState;
use crate::deep::DeepState;
use crate::enhancement::EnhancementProgress;
use crate::haven::Haven;
use crate::history::{HistoryError, HistoryRepo, SaveEvent};
use crate::input::{GameOverlay, InputResult};
use crate::loom::LoomState;
use crate::main_helpers::cloud_sync::CloudSyncState;
use crate::main_helpers::game_context::GameContext;
use crate::stormglass::types::ChronoSurgeState;

use super::cloud_ops::{refresh_vault_browser, vault_error};
use super::persistence::{save_all, save_files, snapshot_current};

/// What the game loop should do after processing an input result.
pub enum InputAction {
    /// Continue the game loop normally.
    Continue,
    /// Save completed; commit deferred to next tick for sequential indicator.
    DeferCommit(SaveEvent),
    /// Player quit to character select — break the game loop.
    QuitToSelect,
}

/// Process the result of `handle_game_input()` and save if it asks for it.
///
/// Returns an [`InputAction`] telling the caller whether to continue or
/// exit the game loop.
pub fn route_game_input(
    result: InputResult,
    ctx: &mut GameContext<'_>,
    character_manager: &CharacterManager,
    last_save_instant: &mut Option<Instant>,
    last_save_time: &mut Option<UtcTime>,
) -> InputAction {
    let state = &mut *ctx.state;
    let global_achievements = &*ctx.achievements;
    let haven = &*ctx.haven;
    let enhancement = &*ctx.enhancement;
    let deep = &*ctx.deep_state;
    let loom_state = &*ctx.loom_state;
    let debug_mode = ctx.debug_mode;

    match result {
        InputResult::Continue => InputAction::Continue,
        InputResult::QuitToSelect => {
            if !debug_mode {
                let saved = save_all(
                    character_manager,
                    state,
                    global_achievements,
                    haven,
                    enhancement,
                    deep,
                    loom_state,
                    None,
                    None,
                );
                if !super::persistence::record_save(saved, state, last_save_instant, last_save_time)
                {
                    // Leaving the game loop would snapshot the partial write.
                    // Dismiss any pending-challenge prompt so Esc can retry.
                    *ctx.overlay = GameOverlay::None;
                    return InputAction::Continue;
                }
            }
            InputAction::QuitToSelect
        }
        InputResult::NeedsSave
        | InputResult::NeedsSaveAll
        | InputResult::NeedsSaveWithEvent(_)
        | InputResult::NeedsSaveAllWithEvent(_) => {
            if debug_mode {
                return InputAction::Continue;
            }
            let saved = save_files(
                character_manager,
                state,
                global_achievements,
                haven,
                enhancement,
                deep,
                loom_state,
            );
            if !super::persistence::record_save(saved, state, last_save_instant, last_save_time) {
                return InputAction::Continue;
            }
            match result {
                InputResult::NeedsSaveWithEvent(event)
                | InputResult::NeedsSaveAllWithEvent(event) => InputAction::DeferCommit(event),
                _ => InputAction::Continue,
            }
        }
        // StartChronoSurge is handled by dispatch_chrono_surge() before reaching
        // route_game_input, but must be matched for exhaustiveness.
        InputResult::StartChronoSurge { .. } => InputAction::Continue,
        // Time Vault actions are handled by dispatch_time_vault_action() before
        // reaching route_game_input, but must be matched for exhaustiveness.
        InputResult::OpenTimeVault
        | InputResult::RestoreSave { .. }
        | InputResult::RefreshSaveHistoryCommits { .. }
        | InputResult::ForkSave { .. }
        | InputResult::SwitchSaveBranch { .. }
        | InputResult::DeleteSaveBranch { .. } => InputAction::Continue,
        // Cloud actions are handled by dispatch_cloud_action() / apply_cloud_resolve()
        // before reaching route_game_input, but must be matched for exhaustiveness.
        InputResult::ValidateToken { .. }
        | InputResult::ChangeRepo
        | InputResult::LinkCloud { .. }
        | InputResult::PushCloud
        | InputResult::PullCloud
        | InputResult::UnlinkCloud
        | InputResult::ResolveConflict { .. }
        | InputResult::UpdateToken { .. } => InputAction::Continue,
    }
}

// ---------------------------------------------------------------------------
// Chrono Surge dispatch
// ---------------------------------------------------------------------------

/// Handle a `StartChronoSurge` input result by computing the overcharge proc
/// and creating a [`ChronoSurgeState`].
///
/// Returns `Some(ChronoSurgeState)` if `result` is `StartChronoSurge`,
/// `None` otherwise.  The caller must set `state.chrono_surge_active = true`
/// and store the returned surge state.
pub fn dispatch_chrono_surge(
    result: &InputResult,
    state: &mut GameState,
) -> Option<ChronoSurgeState> {
    let InputResult::StartChronoSurge { ticks } = *result else {
        return None;
    };

    use crate::stormglass::types::OVERCHARGE_BONUS_PERCENT;

    // Roll for overcharge proc from sigil bonus
    let overcharge_chance = crate::stormglass::sigils::SigilBonuses::compute(&state.storm_sigils)
        .chrono_overcharge_percent;
    let mut rng = rand::rng();
    let overcharged = if state.debug_force_overcharge {
        state.debug_force_overcharge = false;
        true
    } else {
        use rand::RngExt;
        overcharge_chance > 0.0 && rng.random::<f64>() * 100.0 < overcharge_chance
    };
    let actual_ticks = if overcharged {
        ticks + ticks * OVERCHARGE_BONUS_PERCENT / 100
    } else {
        ticks
    };

    Some(ChronoSurgeState::new(actual_ticks, overcharged))
}

// ---------------------------------------------------------------------------
// Time Vault dispatch
// ---------------------------------------------------------------------------

/// Outcome of [`dispatch_time_vault_action`].
pub enum TimeVaultAction {
    /// The input result was not a Time Vault action.
    NotHandled,
    /// The action was handled; no further processing needed.
    Handled,
    /// Game state was reloaded from disk (restore / fork / switch).
    /// The caller must replace its `state` with the contained value.
    StateReloaded(Box<GameState>),
    /// The save files were replaced, but the hero in play is not in them (the
    /// snapshot is older than the hero). The caller must reload the account
    /// state and leave for character select without saving: a save would bring
    /// the hero back and overwrite the restored files.
    HeroMissing,
}

/// Dispatch Time Vault `InputResult` variants.
///
/// Handles: `OpenTimeVault`, `RefreshSaveHistoryCommits`, `RestoreSave`,
/// `ForkSave`, `SwitchSaveBranch`, `DeleteSaveBranch`.
///
/// Returns a [`TimeVaultAction`] telling the caller what happened.
#[allow(clippy::too_many_arguments)]
pub fn dispatch_time_vault_action(
    result: &InputResult,
    state: &GameState,
    overlay: &mut GameOverlay,
    history_repo: Option<&HistoryRepo>,
    cloud: &mut CloudSyncState,
    quest_dir: &Path,
    character_manager: &CharacterManager,
    global_achievements: &Achievements,
    haven: &Haven,
    enhancement: &EnhancementProgress,
    deep: &DeepState,
    loom_state: &LoomState,
    debug_mode: bool,
    last_save_instant: &mut Option<Instant>,
    last_save_time: &mut Option<UtcTime>,
    last_commit_instant: &mut Option<Instant>,
    last_commit_time: &mut Option<UtcTime>,
) -> TimeVaultAction {
    // A manual upload includes changes since the last milestone. Unlike a
    // switch, it must also push an existing snapshot when nothing changed.
    if matches!(result, InputResult::PushCloud) {
        if debug_mode || cloud.op_in_flight || cloud.config.is_none() {
            return TimeVaultAction::Handled;
        }
        let Some(repo) = history_repo else {
            return TimeVaultAction::Handled;
        };
        let snapshot = save_and_commit(
            state,
            character_manager,
            global_achievements,
            haven,
            enhancement,
            deep,
            loom_state,
            repo,
            last_save_time,
            last_commit_instant,
            last_commit_time,
        );
        if let Err(error) = snapshot {
            let message = vault_error(&error);
            cloud.status = crate::history::cloud::CloudStatus::Error(message.clone());
            if let GameOverlay::TimeVault { browser } = overlay {
                browser.error = Some(message);
                browser.cloud_status = cloud.status.clone();
            }
            return TimeVaultAction::Handled;
        }
        if let GameOverlay::TimeVault { browser } = overlay {
            super::cloud_ops::refresh_after_sync(repo, browser);
        }
        super::cloud_sync::start_upload(cloud, overlay, quest_dir);
        return TimeVaultAction::Handled;
    }

    // Snapshot the current progress, let `replace` change the save files, and
    // reload the hero. The browser then selects the branch `select`, if any.
    let mut replace_saves = |replace: &dyn Fn(&HistoryRepo) -> Result<(), HistoryError>,
                             select: Option<&str>| {
        let Some(repo) = history_repo else {
            return TimeVaultAction::Handled;
        };
        let snapshot = save_and_commit(
            state,
            character_manager,
            global_achievements,
            haven,
            enhancement,
            deep,
            loom_state,
            repo,
            last_save_time,
            last_commit_instant,
            last_commit_time,
        );
        if matches!(snapshot, Ok(true)) {
            super::cloud_sync::start_upload(cloud, overlay, quest_dir);
        }
        if let Err(error) = snapshot.and_then(|_| replace(repo)) {
            if let GameOverlay::TimeVault { ref mut browser } = overlay {
                browser.error = Some(vault_error(&error));
            }
            return TimeVaultAction::Handled;
        }
        let reloaded = reload_game_state(state, character_manager, enhancement);
        if let GameOverlay::TimeVault { ref mut browser } = overlay {
            refresh_vault_browser(repo, browser, select);
        }
        if !debug_mode {
            *last_save_instant = Some(Instant::now());
            *last_save_time = Some(UtcTime::now());
        }
        match reloaded {
            Some(reloaded) => TimeVaultAction::StateReloaded(Box::new(reloaded)),
            None => TimeVaultAction::HeroMissing,
        }
    };

    match result {
        InputResult::OpenTimeVault => {
            let browser = history_repo.and_then(|repo| {
                super::cloud_ops::open_vault(
                    repo,
                    quest_dir,
                    cloud.config.as_ref(),
                    &cloud.status,
                    cloud.username.as_ref(),
                )
            });
            if let Some(browser) = browser {
                *overlay = GameOverlay::TimeVault {
                    browser: Box::new(browser),
                };
            }
            TimeVaultAction::Handled
        }

        InputResult::RefreshSaveHistoryCommits { ref branch_name } => {
            if let Some(repo) = history_repo {
                if let Ok(commits) = repo.list_commits(branch_name) {
                    if let GameOverlay::TimeVault { ref mut browser } = overlay {
                        browser.commits = commits;
                    }
                }
            }
            TimeVaultAction::Handled
        }

        InputResult::RestoreSave { ref commit_id } => {
            replace_saves(&|repo| repo.restore_to(commit_id), None)
        }

        InputResult::ForkSave {
            ref commit_id,
            ref branch_name,
        } => replace_saves(&|repo| repo.fork_timeline(branch_name, commit_id), None),

        InputResult::SwitchSaveBranch { ref branch_name } => {
            replace_saves(&|repo| repo.switch_timeline(branch_name), Some(branch_name))
        }

        InputResult::DeleteSaveBranch { ref branch_name } => {
            if let Some(repo) = history_repo {
                let deleted = repo.delete_timeline(branch_name);
                if let GameOverlay::TimeVault { ref mut browser } = overlay {
                    match deleted {
                        Ok(()) => refresh_vault_browser(repo, browser, None),
                        Err(error) => browser.error = Some(vault_error(&error)),
                    }
                }
            }
            TimeVaultAction::Handled
        }

        _ => TimeVaultAction::NotHandled,
    }
}

/// Return whether the save created a new snapshot. Restores upload only a
/// new snapshot. A manual push also sends any older outstanding snapshots.
#[allow(clippy::too_many_arguments)]
fn save_and_commit(
    state: &GameState,
    character_manager: &CharacterManager,
    global_achievements: &Achievements,
    haven: &Haven,
    enhancement: &EnhancementProgress,
    deep: &DeepState,
    loom_state: &crate::loom::LoomState,
    repo: &HistoryRepo,
    last_save_time: &mut Option<UtcTime>,
    last_commit_instant: &mut Option<Instant>,
    last_commit_time: &mut Option<UtcTime>,
) -> Result<bool, HistoryError> {
    let before = repo.head_id();
    snapshot_current(
        character_manager,
        state,
        global_achievements,
        haven,
        enhancement,
        deep,
        loom_state,
        repo,
    )?;
    *last_save_time = Some(UtcTime::now());
    let created = repo.head_id() != before;
    if created {
        *last_commit_instant = Some(Instant::now());
        *last_commit_time = Some(UtcTime::now());
    }
    Ok(created)
}

/// Reload the character from disk after a Time Vault operation (restore, fork,
/// or switch). Returns the reloaded `GameState` if successful.
///
/// The caller in main.rs reloads the account state.
fn reload_game_state(
    state: &GameState,
    character_manager: &CharacterManager,
    enhancement: &EnhancementProgress,
) -> Option<GameState> {
    let filename = format!("{}.json", sanitize_name(&state.character_name));
    if let Ok(mut reloaded) = character_manager.load_character(&filename) {
        reloaded.recalculate_derived_stats(&enhancement.levels);
        reloaded.recalculate_prestige_bonuses();
        // Suppress offline XP on the reloaded save
        reloaded.last_save_time = clock::now_secs();
        Some(reloaded)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::AchievementId;
    use crate::challenges::{create_challenge, ActiveMinigame, ChallengeType, ChessResult};
    use crate::core::paths::test_support::QuestDirGuard;
    use crate::fixtures;
    use crate::haven::HavenRoomId;
    use crate::input::harness::InputHarness;
    use crate::main_helpers::persistence::commit_save;
    use crate::stormglass::sigils::{Sigil, SigilEffectType, SigilGrade};
    use crate::stormglass::types::CHRONO_SURGE_OPTIONS;
    use crate::ui::clock::freeze_at_millis;
    use crate::ui::time_vault_scene::{BrowserMode, TimeVaultState};
    use rand::SeedableRng;
    use std::time::Duration;

    /// The character's save file, `sanitize_name("My Hero")` plus the extension.
    const HERO: &str = "my_hero.json";

    const ALL_FILES: [&str; 6] = [
        "achievements.json",
        "deep.json",
        "enhancement.json",
        "haven.json",
        "loom.json",
        HERO,
    ];

    /// A game session over a temp quest dir. Keys go through the real input
    /// dispatcher and then the real routing, in the order `main.rs` uses.
    struct Session {
        h: InputHarness,
        manager: CharacterManager,
        repo: Option<HistoryRepo>,
        cloud: CloudSyncState,
        last_save_instant: Option<Instant>,
        last_save_time: Option<UtcTime>,
        last_commit_instant: Option<Instant>,
        last_commit_time: Option<UtcTime>,
        dir: QuestDirGuard,
    }

    /// What one key press led to.
    enum Routed {
        Game(InputAction),
        Vault(TimeVaultAction),
    }

    impl Session {
        /// Every account system discovered, so every file is due on a save.
        fn new() -> Self {
            let dir = QuestDirGuard::new();
            let mut h = InputHarness::new(fixtures::fresh("My Hero", 0));
            h.haven.discovered = true;
            h.enhancement.discovered = true;
            h.deep_state.persistent.discovered = true;
            h.loom_state.persistent.discovered = true;
            Self {
                h,
                manager: CharacterManager::with_dir(dir.path().into()).unwrap(),
                repo: None,
                cloud: CloudSyncState::new(dir.path()),
                last_save_instant: None,
                last_save_time: None,
                last_commit_instant: None,
                last_commit_time: None,
                dir,
            }
        }

        /// A session with history: the hero was committed at level 10, then
        /// again at level 20, and has reached level 30 without saving. The
        /// Time Vault is open, focused on the branch list.
        fn with_history() -> Self {
            let mut s = Self::new();
            s.repo = Some(HistoryRepo::init(s.dir.path()).unwrap());
            for level in [10, 20] {
                s.h.state.character_level = level;
                assert!(matches!(
                    s.route(InputResult::NeedsSave),
                    InputAction::Continue
                ));
                let event = SaveEvent::LevelUp(level);
                assert!(commit_save(&s.h.state, &event, s.repo.as_ref().unwrap()));
            }
            s.h.state.character_level = 30;
            s.last_save_instant = None;
            s.last_save_time = None;
            assert!(matches!(
                s.press("t"),
                Routed::Vault(TimeVaultAction::Handled)
            ));
            s
        }

        fn route(&mut self, result: InputResult) -> InputAction {
            route_game_input(
                result,
                &mut self.h.ctx(),
                &self.manager,
                &mut self.last_save_instant,
                &mut self.last_save_time,
            )
        }

        fn dispatch_vault(&mut self, result: &InputResult) -> TimeVaultAction {
            dispatch_time_vault_action(
                result,
                &self.h.state,
                &mut self.h.overlay,
                self.repo.as_ref(),
                &mut self.cloud,
                self.dir.path(),
                &self.manager,
                &self.h.achievements,
                &self.h.haven,
                &self.h.enhancement,
                &self.h.deep_state,
                &self.h.loom_state,
                self.h.debug_mode,
                &mut self.last_save_instant,
                &mut self.last_save_time,
                &mut self.last_commit_instant,
                &mut self.last_commit_time,
            )
        }

        /// Replay a key script, routing every key; returns the last outcome.
        fn press(&mut self, script: &str) -> Routed {
            let mut last = None;
            for key in script.split_whitespace() {
                let result = self.h.replay(key);
                last = Some(match self.dispatch_vault(&result) {
                    TimeVaultAction::NotHandled => Routed::Game(self.route(result)),
                    handled => Routed::Vault(handled),
                });
            }
            last.unwrap()
        }

        /// Press keys whose last one must reload the character, and return it.
        fn press_and_reload(&mut self, script: &str) -> GameState {
            match self.press(script) {
                Routed::Vault(TimeVaultAction::StateReloaded(state)) => *state,
                _ => panic!("`{script}` did not reload the character"),
            }
        }

        /// Press keys whose last one must save and hand back a commit event.
        fn press_and_defer(&mut self, script: &str) -> SaveEvent {
            match self.press(script) {
                Routed::Game(InputAction::DeferCommit(event)) => event,
                _ => panic!("`{script}` did not save with an event"),
            }
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<_> = std::fs::read_dir(self.dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| n.ends_with(".json"))
                .collect();
            names.sort();
            names
        }

        fn on_disk(&self) -> GameState {
            self.manager.load_character(HERO).unwrap()
        }

        fn save_is_stamped(&self) -> bool {
            assert_eq!(
                self.last_save_instant.is_some(),
                self.last_save_time.is_some()
            );
            self.last_save_instant.is_some()
        }

        fn browser(&mut self) -> &mut TimeVaultState {
            match &mut self.h.overlay {
                GameOverlay::TimeVault { browser } => browser,
                _ => panic!("the Time Vault is not open"),
            }
        }

        fn branches(&self) -> Vec<(String, bool)> {
            let branches = self.repo.as_ref().unwrap().list_branches().unwrap();
            branches
                .into_iter()
                .map(|b| (b.name, b.is_active))
                .collect()
        }

        /// Levels recorded on a branch, newest first.
        fn levels(&self, branch: &str) -> Vec<u32> {
            let commits = self.repo.as_ref().unwrap().list_commits(branch).unwrap();
            commits.into_iter().map(|c| c.level).collect()
        }
    }

    fn active(names: &[(&str, bool)]) -> Vec<(String, bool)> {
        names.iter().map(|(n, a)| (n.to_string(), *a)).collect()
    }

    // ── route_game_input ────────────────────────────────────────────

    #[test]
    fn every_save_variant_writes_all_files_and_only_events_defer_a_commit() {
        let event = SaveEvent::PrestigeRank(3);
        for (result, deferred) in [
            (InputResult::NeedsSave, None),
            (InputResult::NeedsSaveAll, None),
            (
                InputResult::NeedsSaveWithEvent(event.clone()),
                Some(event.clone()),
            ),
            (
                InputResult::NeedsSaveAllWithEvent(event.clone()),
                Some(event.clone()),
            ),
        ] {
            let mut s = Session::new();
            s.h.state.character_level = 42;
            let action = match s.route(result.clone()) {
                InputAction::Continue => None,
                InputAction::DeferCommit(e) => Some(e),
                InputAction::QuitToSelect => panic!("{result:?} quit the game"),
            };
            assert_eq!(action, deferred, "{result:?}");
            assert_eq!(s.files(), ALL_FILES, "{result:?}");
            assert_eq!(s.on_disk().character_level, 42, "{result:?}");
            assert!(s.save_is_stamped(), "{result:?}");
        }
    }

    #[test]
    fn a_failed_save_does_not_advance_the_clock_or_schedule_a_snapshot() {
        for file in ALL_FILES {
            let mut s = Session::new();
            std::fs::create_dir(s.dir.path().join(file)).unwrap();
            for action in [
                InputResult::NeedsSave,
                InputResult::NeedsSaveWithEvent(SaveEvent::ManualSave),
            ] {
                let result = s.route(action);
                assert!(!s.save_is_stamped(), "{file}");
                assert!(!matches!(result, InputAction::DeferCommit(_)));
            }
            assert!(!s.h.state.ticker.is_empty());
        }
    }

    #[test]
    fn quitting_saves_before_leaving() {
        let mut s = Session::new();
        s.h.state.character_level = 42;
        assert!(matches!(
            s.press("Esc"),
            Routed::Game(InputAction::QuitToSelect)
        ));
        assert_eq!(s.files(), ALL_FILES);
        assert_eq!(s.on_disk().character_level, 42);
    }

    #[test]
    fn failed_quit_keeps_progress_until_a_complete_retry() {
        for file in ALL_FILES {
            let mut s = Session::new();
            s.repo = Some(HistoryRepo::init(s.dir.path()).unwrap());
            s.h.state.character_level = 42;
            s.h.achievements.total_kills = 123;
            let blocked = s.dir.path().join(file);
            std::fs::create_dir(&blocked).unwrap();

            assert!(
                matches!(s.press("Esc"), Routed::Game(InputAction::Continue)),
                "{file}"
            );
            assert_eq!(s.levels("main"), [0]);
            assert!(!s.save_is_stamped());
            assert_eq!(s.h.state.character_level, 42);
            assert_eq!(s.h.achievements.total_kills, 123);
            s.h.state.ticker.tick();
            assert!(s
                .h
                .state
                .ticker
                .visible_entries(80)
                .iter()
                .any(|(entry, _)| entry.text.contains("Save failed")));

            std::fs::remove_dir(blocked).unwrap();
            s.h.state.character_level += 1;
            assert!(matches!(
                s.press("Esc"),
                Routed::Game(InputAction::QuitToSelect)
            ));
            assert_eq!(s.on_disk().character_level, 43);
            assert_eq!(crate::achievements::load_achievements().total_kills, 123);
            assert_eq!(s.files(), ALL_FILES);
            assert!(commit_save(
                &s.h.state,
                &SaveEvent::AutoSave,
                s.repo.as_ref().unwrap()
            ));
            assert_eq!(s.levels("main"), [43, 0]);
            let git = git2::Repository::open(s.dir.path()).unwrap();
            let tree = git.head().unwrap().peel_to_tree().unwrap();
            for path in ALL_FILES {
                assert!(
                    tree.get_name(path).is_some(),
                    "missing {path} after retrying {file}"
                );
            }
        }
    }

    #[test]
    fn a_failed_quit_holds_a_queued_milestone_and_keeps_waiting_challenges() {
        let mut s = Session::new();
        s.repo = Some(HistoryRepo::init(s.dir.path()).unwrap());
        let InputAction::DeferCommit(event) =
            s.route(InputResult::NeedsSaveWithEvent(SaveEvent::DungeonCompleted))
        else {
            panic!("a milestone should be waiting");
        };
        let saved_at = s.last_save_time;
        let blocked = s.dir.path().join("achievements.json");
        std::fs::remove_file(&blocked).unwrap();
        std::fs::create_dir(&blocked).unwrap();
        s.h.state
            .challenge_menu
            .add_challenge(create_challenge(&ChallengeType::Chess));
        s.h.achievements.total_kills = 456;
        let result = s.press("Esc Enter");
        assert!(matches!(result, Routed::Game(InputAction::Continue)));
        assert!(matches!(s.h.overlay, GameOverlay::None));
        assert_eq!(s.h.state.challenge_menu.challenges.len(), 1);
        assert_eq!(s.last_save_time, saved_at);
        assert!(s.last_save_instant.is_none());
        assert!(!crate::main_helpers::persistence::commit_is_due(
            s.last_save_instant,
            false
        ));
        assert_eq!(s.levels("main"), [0]);

        std::fs::remove_dir(blocked).unwrap();
        assert!(matches!(
            s.press("Esc"),
            Routed::Game(InputAction::Continue)
        ));
        assert!(matches!(s.h.overlay, GameOverlay::QuitConfirm));
        assert!(matches!(
            s.press("Enter"),
            Routed::Game(InputAction::QuitToSelect)
        ));
        assert_eq!(crate::achievements::load_achievements().total_kills, 456);
        let repo = s.repo.as_ref().unwrap();
        assert!(commit_save(&s.h.state, &event, repo));
        assert!(repo.list_commits("main").unwrap()[0]
            .message
            .starts_with("Completed a dungeon"));
    }

    #[test]
    fn debug_mode_never_writes_a_save_or_defers_a_commit() {
        for result in [
            InputResult::NeedsSave,
            InputResult::NeedsSaveAll,
            InputResult::NeedsSaveWithEvent(SaveEvent::ManualSave),
            InputResult::NeedsSaveAllWithEvent(SaveEvent::ManualSave),
        ] {
            let mut s = Session::new();
            s.h.debug_mode = true;
            assert!(
                matches!(s.route(result.clone()), InputAction::Continue),
                "{result:?}"
            );
            assert!(s.files().is_empty(), "{result:?}");
            assert!(!s.save_is_stamped(), "{result:?}");
        }
        let mut s = Session::new();
        s.h.debug_mode = true;
        assert!(matches!(
            s.route(InputResult::QuitToSelect),
            InputAction::QuitToSelect
        ));
        assert!(s.files().is_empty());
    }

    #[test]
    fn results_owned_by_other_dispatchers_do_not_save() {
        for result in [
            InputResult::Continue,
            InputResult::StartChronoSurge { ticks: 1 },
            InputResult::OpenTimeVault,
            InputResult::PushCloud,
        ] {
            let mut s = Session::new();
            assert!(
                matches!(s.route(result.clone()), InputAction::Continue),
                "{result:?}"
            );
            assert!(s.files().is_empty(), "{result:?}");
            assert!(!s.save_is_stamped(), "{result:?}");
        }
    }

    // ── Key press to save file ──────────────────────────────────────

    #[test]
    fn prestiging_reaches_the_save_file_and_the_history() {
        let mut s = Session::new();
        let repo = HistoryRepo::init(s.dir.path()).unwrap();
        s.h.state.character_level = 999;
        let event = s.press_and_defer("p y");
        assert_eq!(event, SaveEvent::PrestigeRank(1));
        let saved = s.on_disk();
        assert_eq!((saved.prestige_rank, saved.character_level), (1, 1));

        // `main.rs` commits the deferred event on a later tick.
        assert!(commit_save(&s.h.state, &event, &repo));
        let newest = &repo.list_commits("main").unwrap()[0];
        assert!(newest.message.starts_with("Prestige to rank 1 | "));
        assert_eq!(newest.prestige, 1);
    }

    #[test]
    fn building_a_haven_room_saves_the_room_and_the_prestige_spent() {
        let mut s = Session::new();
        s.h.state.prestige_rank = 10;
        assert_eq!(
            s.press_and_defer("h Enter Enter"),
            SaveEvent::HavenRoomBuilt("Hearthstone".into())
        );
        let haven = crate::haven::load_haven();
        assert_eq!(haven.room_tier(HavenRoomId::Hearthstone), 1);
        assert_eq!(s.on_disk().prestige_rank, s.h.state.prestige_rank);
        assert!(s.on_disk().prestige_rank < 10);
    }

    #[test]
    fn forging_stormbreaker_saves_the_unlock_and_the_prestige_spent() {
        let mut s = Session::new();
        s.h.state.prestige_rank = 30;
        s.h.haven.rooms.insert(HavenRoomId::StormForge, 1);
        s.h.achievements.unlock(AchievementId::StormLeviathan, None);
        s.press("h");
        let forge = HavenRoomId::ALL
            .iter()
            .position(|r| *r == HavenRoomId::StormForge);
        s.h.haven_ui.selected_room = forge.unwrap();
        assert!(matches!(
            s.press("Enter Enter"),
            Routed::Game(InputAction::Continue)
        ));
        let achievements = crate::achievements::load_achievements();
        assert!(achievements.is_unlocked(AchievementId::TheStormbreaker));
        assert_eq!(s.on_disk().prestige_rank, 5);
    }

    #[test]
    fn choosing_a_title_saves_it() {
        let mut s = Session::new();
        s.h.achievements.unlock(AchievementId::Level100, None);
        s.press("a t Enter");
        assert_eq!(
            crate::achievements::load_achievements().selected_title,
            Some(AchievementId::Level100)
        );
    }

    #[test]
    fn winning_a_challenge_saves_the_reward() {
        let mut s = Session::new();
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(7);
        let chess =
            fixtures::all_challenges(&mut rng)
                .into_iter()
                .find_map(|(_, game)| match game {
                    ActiveMinigame::Chess(mut g) => {
                        g.game_result = Some(ChessResult::Win);
                        Some(ActiveMinigame::Chess(g))
                    }
                    _ => None,
                });
        s.h.state.active_minigame = chess;
        s.h.state.game_over_shown_at = Instant::now().checked_sub(Duration::from_secs(60));
        assert!(matches!(
            s.press_and_defer("Enter"),
            SaveEvent::ChallengeWon(..)
        ));
        let saved = s.on_disk();
        assert!(saved.prestige_rank > 0, "chess pays out prestige ranks");
        assert_eq!(saved.prestige_rank, s.h.state.prestige_rank);
    }

    #[test]
    fn cancelled_actions_write_nothing() {
        let mut s = Session::new();
        s.h.state.character_level = 999;
        s.h.state.prestige_rank = 10;
        s.h.state
            .challenge_menu
            .add_challenge(create_challenge(&ChallengeType::Chess));
        // Prestige, a Haven build, and quitting, each backed out of.
        s.press("p n h Enter Esc Esc Esc x");
        assert!(s.files().is_empty());
        assert!(!s.save_is_stamped());
    }

    // ── Stormglass purchases ────────────────────────────────────────

    /// Closing the game right after paying must not bring the Stormglass back,
    /// or let a player see a roll and undo it.
    #[test]
    fn a_stormglass_purchase_is_on_disk_as_soon_as_it_is_paid_for() {
        type Kept = fn(&GameState) -> bool;
        let cases: [(&str, u64, Kept); 5] = [
            // Invoke Challenge: only the cost is kept, challenges never are.
            ("g Enter y", 3_000, |_| true),
            ("g Down Down Enter Down Enter y", 50_000, |s| {
                s.storm_sigils.slots_unlocked == 2
            }),
            // Rerolling the etched slot destroys its sigil at once.
            ("g Down Down Enter Enter y", 25_000, |s| {
                s.storm_sigils.sigils[0].is_none()
            }),
            ("g Down Down Down Enter y", 50_000, |s| {
                s.fishing.storm_lure_active
            }),
            // Backing out keeps everything.
            ("g Down Down Enter Enter n", 0, |s| {
                s.storm_sigils.sigils[0].is_some()
            }),
        ];
        for (script, cost, kept) in cases {
            let mut s = Session::new();
            s.h.state.stormglass_discovered = true;
            s.h.state.stormglass = 60_000;
            s.h.state.fishing.rank = 40;
            s.h.state.storm_sigils.slots_unlocked = 1;
            s.h.state.storm_sigils.sigils[0] = Some(Sigil {
                effect: SigilEffectType::DamagePercent,
                value: 5.0,
                grade: SigilGrade::from_percentile(0.5),
            });
            s.route(InputResult::NeedsSave);
            s.press(script);
            let saved = s.on_disk();
            assert_eq!(saved.stormglass, 60_000 - cost, "{script}");
            assert!(kept(&saved), "{script}");
        }
    }

    #[test]
    fn picking_a_sigil_saves_it_and_records_a_snapshot() {
        const NOW: u64 = 1_700_000_000_000;
        let mut s = Session::new();
        s.h.state.stormglass_discovered = true;
        s.h.state.stormglass = 25_000;
        s.h.state.storm_sigils.slots_unlocked = 1;
        {
            let _clock = freeze_at_millis(NOW);
            s.press("g Down Down Enter Enter y");
        }
        // Paid for, still empty.
        assert_eq!(s.on_disk().stormglass, 0);
        assert!(s.on_disk().storm_sigils.sigils[0].is_none());

        {
            let _clock = freeze_at_millis(NOW + 1_000);
            s.press("Space");
        }
        let event = s.press_and_defer("Enter");
        assert!(event.description().starts_with("Activated Storm Sigil: "));
        let picked = s.h.state.storm_sigils.sigils[0].as_ref().unwrap();
        let saved = s.on_disk();
        let saved = saved.storm_sigils.sigils[0].as_ref().unwrap();
        assert_eq!((saved.effect, saved.grade), (picked.effect, picked.grade));
    }

    // ── dispatch_chrono_surge ───────────────────────────────────────

    #[test]
    fn chrono_surge_runs_for_the_ticks_bought() {
        let (ticks, cost, _) = CHRONO_SURGE_OPTIONS[0];
        let mut s = Session::new();
        s.h.state.stormglass_discovered = true;
        s.h.state.stormglass = cost;
        let result = s.h.replay("g Down Enter Enter");
        let surge = dispatch_chrono_surge(&result, &mut s.h.state).unwrap();
        assert_eq!((surge.ticks_total, surge.ticks_remaining), (ticks, ticks));
        assert!(!surge.overcharged);

        assert!(dispatch_chrono_surge(&InputResult::Continue, &mut s.h.state).is_none());
    }

    #[test]
    fn overcharge_extends_a_chrono_surge_by_half() {
        let result = InputResult::StartChronoSurge { ticks: 1000 };

        let mut state = fixtures::fresh("My Hero", 0);
        state.debug_force_overcharge = true;
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1500, true));
        // The debug flag forces only one surge.
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1000, false));

        // A 100% sigil always procs, whatever the thread RNG rolls.
        state.storm_sigils.slots_unlocked = 1;
        state.storm_sigils.sigils[0] = Some(Sigil {
            effect: SigilEffectType::ChronoOverchargePercent,
            value: 100.0,
            grade: SigilGrade::from_percentile(1.0),
        });
        let surge = dispatch_chrono_surge(&result, &mut state).unwrap();
        assert_eq!((surge.ticks_total, surge.overcharged), (1500, true));
    }

    // ── Time Vault ──────────────────────────────────────────────────

    #[test]
    fn opening_the_vault_lists_the_active_branch() {
        let mut s = Session::with_history();
        let browser = s.browser();
        assert_eq!(browser.branches.len(), 1);
        assert!(browser.selected_branch_is_active());
        let levels: Vec<_> = browser.commits.iter().map(|c| c.level).collect();
        assert_eq!(levels[..2], [20, 10]);
        assert!(!s.save_is_stamped(), "opening the vault is not a save");
    }

    #[test]
    fn vault_actions_without_a_history_repo_change_nothing() {
        let (commit_id, branch_name) = (String::from("abc1234"), String::from("alt"));
        for result in [
            InputResult::OpenTimeVault,
            InputResult::RefreshSaveHistoryCommits {
                branch_name: branch_name.clone(),
            },
            InputResult::RestoreSave {
                commit_id: commit_id.clone(),
            },
            InputResult::ForkSave {
                commit_id,
                branch_name: branch_name.clone(),
            },
            InputResult::SwitchSaveBranch {
                branch_name: branch_name.clone(),
            },
            InputResult::DeleteSaveBranch { branch_name },
        ] {
            let mut s = Session::new();
            assert!(
                matches!(s.dispatch_vault(&result), TimeVaultAction::Handled),
                "{result:?}"
            );
            assert!(s.h.overlay_is_none(), "{result:?}");
            assert!(s.files().is_empty(), "{result:?}");
        }
    }

    #[test]
    fn restoring_reloads_the_chosen_save_from_disk() {
        let mut s = Session::with_history();
        let before = clock::now_secs();
        // Right panel, second-newest commit, confirm.
        let restored = s.press_and_reload("Tab Down Enter Enter");

        assert_eq!(restored.character_level, 10);
        assert_eq!(s.on_disk().character_level, 10);
        assert!(
            restored.last_save_time >= before,
            "a restored save must not earn offline XP for its age"
        );
        assert!(s.save_is_stamped());
        assert!(s.last_commit_instant.is_some() && s.last_commit_time.is_some());
        assert_eq!(s.levels("main")[0], 10);
        let browser = s.browser();
        assert!(matches!(browser.mode, BrowserMode::Browse));
        assert_eq!((browser.commits[0].level, browser.selected_commit), (10, 0));
    }

    #[test]
    fn a_failed_restore_still_saves_and_commits_current_progress() {
        let mut s = Session::with_history();
        let commit_id = "0000000000000000000000000000000000000000".into();
        assert!(matches!(
            s.dispatch_vault(&InputResult::RestoreSave { commit_id }),
            TimeVaultAction::Handled
        ));
        assert_eq!(s.on_disk().character_level, 30);
        assert_eq!(s.levels("main")[..3], [30, 20, 10]);
    }

    /// The progress since the last snapshot would be lost.
    #[test]
    fn nothing_is_replaced_while_the_history_is_locked() {
        // The first two locks also stop the snapshot.
        for lock in ["index.lock", "refs/heads/main.lock", "HEAD.lock"] {
            for (change, keys) in [
                ("restore", "Tab Down Enter Enter"),
                ("fork", "Tab Down b n e w Enter"),
                ("switch", "Down Enter Enter"),
            ] {
                let what = format!("{change}, {lock}");
                let mut s = Session::with_history();
                let first = s.browser().commits[1].id.clone();
                let repo = s.repo.as_ref().unwrap();
                repo.fork_timeline("old", &first).unwrap();
                repo.switch_timeline("main").unwrap();
                s.press("Esc t");
                let lock_file = s.dir.path().join(".git").join(lock);
                std::fs::write(&lock_file, "").unwrap();

                assert!(
                    matches!(s.press(keys), Routed::Vault(TimeVaultAction::Handled)),
                    "{what}"
                );
                assert_eq!(s.on_disk().character_level, 30, "{what}");
                let branches = active(&[("main", true), ("old", false)]);
                assert_eq!(s.branches(), branches, "{what}");
                let error = s.browser().error.clone().unwrap();
                let file = format!("/.git/{lock}");
                assert!(error.contains(&file), "{what}: {error}");
                assert!(error.contains("delete this file"), "{what}: {error}");
                // The next key hides the message.
                s.press("Tab");
                assert!(s.browser().error.is_none(), "{what}");
                let has_snapshot = s.levels("main")[0] == 30;
                assert_eq!(has_snapshot, lock == "HEAD.lock", "{what}");
                assert_eq!(s.last_commit_time.is_some(), has_snapshot, "{what}");
                // The player finds out also after closing the vault.
                let attention = |s: &Session| s.repo.as_ref().unwrap().needs_attention();
                assert_eq!(attention(&s), !has_snapshot, "{what}");
                s.press("Esc t");
                let told = s.browser().snapshot_error.clone();
                assert_eq!(told.is_some(), !has_snapshot, "{what}");
                assert!(told.is_none_or(|told| told.contains(&file)), "{what}");

                // It works without the lock.
                std::fs::remove_file(&lock_file).unwrap();
                s.press("Esc t");
                s.press_and_reload(keys);
                assert!(s.levels("main").contains(&30), "{what}");
                assert!(!attention(&s), "{what}");
            }
        }
    }

    /// Nothing happened, and nothing said why.
    #[test]
    fn a_timeline_that_cannot_be_deleted_says_why() {
        let mut s = Session::with_history();
        let first = s.browser().commits[1].id.clone();
        let repo = s.repo.as_ref().unwrap();
        repo.fork_timeline("old", &first).unwrap();
        repo.switch_timeline("main").unwrap();
        let lock_file = s.dir.path().join(".git/refs/heads/old.lock");
        std::fs::write(&lock_file, "").unwrap();
        s.press("Esc t");
        s.press("Down d o l d Enter");
        let error = s.browser().error.clone().unwrap();
        assert!(error.contains("/.git/refs/heads/old.lock"), "{error}");
        std::fs::remove_file(&lock_file).unwrap();
        s.press("d o l d Enter");
        assert_eq!(s.branches(), active(&[("main", true)]));
    }

    #[test]
    fn branching_keeps_current_progress_on_the_old_branch() {
        let mut s = Session::with_history();
        let forked = s.press_and_reload("Tab Down b a l t Enter");

        assert_eq!(forked.character_level, 10);
        assert_eq!(s.on_disk().character_level, 10);
        assert_eq!(s.branches(), active(&[("alt", true), ("main", false)]));
        assert_eq!(s.levels("alt")[0], 10);
        assert_eq!(s.levels("main")[..3], [30, 20, 10]);
        assert!(s.save_is_stamped());
        let browser = s.browser();
        assert_eq!(browser.branches.len(), 2);
        assert_eq!(browser.commits[0].level, 10);
    }

    #[test]
    fn switching_saves_the_branch_left_behind_and_loads_the_other() {
        let mut s = Session::with_history();
        s.h.state = s.press_and_reload("Tab Down b a l t Enter");
        s.h.state.character_level = 15;
        s.last_save_instant = None;
        s.last_save_time = None;

        // Back to the branch list, down to main, confirm the switch.
        let switched = s.press_and_reload("Tab Down Enter Enter");

        assert_eq!(switched.character_level, 30);
        assert_eq!(s.on_disk().character_level, 30);
        assert_eq!(s.levels("alt")[..2], [15, 10]);
        assert_eq!(s.branches(), active(&[("main", true), ("alt", false)]));
        assert!(s.save_is_stamped());
        // main moved to the top of the list; the selection follows it.
        let browser = s.browser();
        assert_eq!(browser.selected_branch_name(), Some("main"));
        assert_eq!(browser.commits[0].level, 30);
    }

    #[test]
    fn browsing_another_branch_loads_its_commits_and_leaves_the_game_alone() {
        let mut s = Session::with_history();
        s.h.state = s.press_and_reload("Tab Down b a l t Enter");
        s.last_save_instant = None;
        s.last_save_time = None;
        assert!(matches!(
            s.press("Tab Down"),
            Routed::Vault(TimeVaultAction::Handled)
        ));
        assert_eq!(s.browser().commits[0].level, 30);
        assert_eq!(s.on_disk().character_level, 10);
        assert!(!s.save_is_stamped());
    }

    #[test]
    fn deleting_a_branch_removes_only_that_branch() {
        let mut s = Session::with_history();
        s.h.state = s.press_and_reload("Tab Down b a l t Enter");
        // Switch to main; "alt" is then inactive and can be deleted.
        s.h.state = s.press_and_reload("Tab Down Enter Enter");
        assert!(matches!(
            s.press("Down d a l t Enter"),
            Routed::Vault(TimeVaultAction::Handled)
        ));
        assert_eq!(s.branches(), active(&[("main", true)]));
        assert_eq!(s.on_disk().character_level, 30);
        let browser = s.browser();
        assert_eq!(browser.selected_branch_name(), Some("main"));
        assert_eq!(browser.commits[0].level, 30);
    }

    #[test]
    fn refused_branch_operations_do_not_reload() {
        let mut s = Session::with_history();
        let head = s.browser().commits[0].id.clone();
        for result in [
            // Not a valid name, no such branch, and the active branch.
            InputResult::ForkSave {
                commit_id: head,
                branch_name: "main".into(),
            },
            InputResult::SwitchSaveBranch {
                branch_name: "nope".into(),
            },
            InputResult::DeleteSaveBranch {
                branch_name: "main".into(),
            },
        ] {
            assert!(
                matches!(s.dispatch_vault(&result), TimeVaultAction::Handled),
                "{result:?}"
            );
            assert_eq!(s.branches(), active(&[("main", true)]), "{result:?}");
        }
        assert_eq!(s.on_disk().character_level, 30);
    }
}
