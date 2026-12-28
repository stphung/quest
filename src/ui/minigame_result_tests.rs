//! What the result screens and status bars of the minigames say.

use super::responsive::LayoutContext;
use crate::achievements::Achievements;
use crate::challenges::{
    chess::ChessResult, flappy::FlappyBirdResult, go::GoResult, gomoku::GomokuResult,
    minesweeper::MinesweeperResult, runic_lights::RunicLightsResult, snake::SnakeResult,
    vault_warden::VaultWardenResult, ActiveMinigame,
};
use crate::core::game_state::GameState;
use crate::fixtures;
use rand::SeedableRng;
use ratatui::{backend::TestBackend, Terminal};

fn started(name: &str) -> ActiveMinigame {
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    fixtures::all_challenges(&mut rng)
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap()
        .1
}

fn screen(game: ActiveMinigame, stormglass_discovered: bool) -> String {
    let mut state = GameState::new("Hero".to_string(), 0);
    state.active_minigame = Some(game);
    state.stormglass_discovered = stormglass_discovered;
    screen_of(&state, 30)
}

fn screen_of(state: &GameState, max_fishing_rank: u32) -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|f| {
            let ctx = LayoutContext::from_frame(f);
            super::draw_right_content(
                f,
                f.area(),
                state,
                &Achievements::default(),
                &ctx,
                max_fishing_rank,
            );
        })
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect()
}

macro_rules! lose {
    ($name:literal, $variant:ident, $loss:expr, $forfeit:expr) => {{
        let mut game = started($name);
        let ActiveMinigame::$variant(g) = &mut game else {
            panic!($name)
        };
        g.game_result = Some($loss);
        g.forfeit_pending = $forfeit;
        screen(game, true)
    }};
}

#[test]
fn a_forfeit_is_not_told_as_another_kind_of_loss() {
    let vault = lose!("vault_warden", VaultWarden, VaultWardenResult::Loss, true);
    assert!(vault.contains("You walked away from the vault."));
    assert!(!vault.contains("Out of restart attempts!"));

    let lights = lose!("runic_lights", RunicLights, RunicLightsResult::Loss, true);
    assert!(lights.contains("You left the runes burning."));
    assert!(!lights.contains("Exceeded move limit"));

    let mines = lose!("minesweeper", Minesweeper, MinesweeperResult::Loss, true);
    assert!(mines.contains("You left the traps where they are."));
    assert!(!mines.contains("You stepped on a hidden trap."));

    let gomoku = lose!("gomoku", Gomoku, GomokuResult::Loss, true);
    assert!(gomoku.contains("You conceded the game"));
    assert!(!gomoku.contains("five in a row"));

    let go = lose!("go", Go, GoResult::Loss, true);
    assert!(go.contains("You conceded the game"));
}

#[test]
fn a_crash_without_a_point_is_not_a_forfeit() {
    let flappy = lose!("flappy", FlappyBird, FlappyBirdResult::Loss, false);
    assert!(flappy.contains("Crashed after 0 pipes"));
    let flappy = lose!("flappy", FlappyBird, FlappyBirdResult::Loss, true);
    assert!(flappy.contains("You walked away"));

    let snake = lose!("snake", Snake, SnakeResult::Loss, false);
    assert!(snake.contains("The serpent falls after 0 food"));
    let snake = lose!("snake", Snake, SnakeResult::Loss, true);
    assert!(snake.contains("You abandoned"));
}

#[test]
fn a_win_names_the_reward_the_hero_gets() {
    let mut vault = started("vault_warden");
    let mut lights = started("runic_lights");
    let mut chess = started("chess");
    match (&mut vault, &mut lights, &mut chess) {
        (
            ActiveMinigame::VaultWarden(v),
            ActiveMinigame::RunicLights(l),
            ActiveMinigame::Chess(c),
        ) => {
            v.game_result = Some(VaultWardenResult::Win);
            l.game_result = Some(RunicLightsResult::Win);
            c.game_result = Some(ChessResult::Win);
        }
        _ => unreachable!(),
    }
    for game in [vault, lights, chess] {
        let before = screen(game.clone(), false);
        assert!(!before.contains("Stormglass"));
        assert!(before.contains("XP"));
        assert!(screen(game, true).contains("Stormglass"));
    }
}

/// The menu and the result screen announce what the payment really is.
#[test]
fn a_fishing_rank_over_the_limit_is_announced_as_stormglass() {
    use crate::challenges::menu::{create_challenge, ChallengeType};
    use crate::challenges::{MorrisDifficulty, MorrisResult};

    let mut state = GameState::new("Hero".to_string(), 0);
    state.stormglass_discovered = true;

    let mut game = started("morris");
    let ActiveMinigame::Morris(g) = &mut game else {
        panic!()
    };
    g.difficulty = MorrisDifficulty::Master;
    g.game_result = Some(MorrisResult::Win);
    for (rank, limit, reward) in [
        (29, 30, "+1 Fish Rank, \u{1F48E}+10,000 Stormglass"),
        (30, 30, "\u{1F48E}+11,000 Stormglass"),
        (30, 40, "+1 Fish Rank, \u{1F48E}+10,000 Stormglass"),
    ] {
        state.fishing.rank = rank;
        let words = |screen: String| screen.split_whitespace().collect::<Vec<_>>().join(" ");
        let shown = |text: &str| {
            // The gem takes two cells, so a space follows it on the screen.
            let reward = reward.replace("\u{1F48E}+", "\u{1F48E} +");
            assert!(
                words(text.to_string()).contains(&reward),
                "{rank} of {limit}"
            );
            assert_eq!(text.contains("Fish Rank"), rank < limit);
        };

        state.active_minigame = Some(game.clone());
        shown(&screen_of(&state, limit));

        state.active_minigame = None;
        state.challenge_menu.challenges = vec![create_challenge(&ChallengeType::Morris)];
        state.challenge_menu.open();
        state.challenge_menu.open_detail();
        shown(&screen_of(&state, limit));
    }
}

#[test]
fn go_shows_the_head_start_apart_from_the_score() {
    let mut game = started("go");
    let ActiveMinigame::Go(g) = &mut game else {
        panic!()
    };
    // The whole board is one side's when only its stones stand on it.
    g.board = Default::default();
    g.board[4][4] = Some(crate::challenges::Stone::White);
    g.game_result = Some(GoResult::Loss);
    assert!(screen(game, true).contains("You: 0 vs AI: 81 + 6"));
}

#[test]
fn the_forfeit_question_is_shown_over_a_rejected_guess() {
    let mut game = started("rune");
    let ActiveMinigame::Rune(g) = &mut game else {
        panic!()
    };
    g.reject_message = Some("No duplicate runes!".to_string());
    assert!(screen(game.clone(), true).contains("No duplicate runes!"));
    let ActiveMinigame::Rune(g) = &mut game else {
        panic!()
    };
    g.forfeit_pending = true;
    assert!(screen(game, true).contains(super::game_common::FORFEIT_STATUS_TEXT));
}

#[test]
fn morris_says_when_a_piece_can_fly() {
    let mut game = started("morris");
    let ActiveMinigame::Morris(g) = &mut game else {
        panic!()
    };
    g.phase = crate::challenges::MorrisPhase::Moving;
    g.pieces_to_place = (0, 0);
    g.pieces_on_board = (4, 4);
    assert!(!screen(game.clone(), true).contains("(flying!)"));
    let ActiveMinigame::Morris(g) = &mut game else {
        panic!()
    };
    g.pieces_on_board = (3, 4);
    assert!(screen(game, true).contains("(flying!)"));
}

#[test]
fn challenge_prompts_follow_the_actual_state() {
    let mut game = started("vault_warden");
    let ActiveMinigame::VaultWarden(g) = &mut game else {
        unreachable!()
    };
    g.attempts_remaining = 0;
    assert!(screen(game, true).contains("[R] loses the game"));
    let mut game = started("go");
    let ActiveMinigame::Go(g) = &mut game else {
        unreachable!()
    };
    g.current_player = crate::challenges::go::Stone::White;
    g.last_move = Some(crate::challenges::go::GoMove::Pass);
    g.ai_thinking = true;
    assert!(!screen(game, true).contains("Foe passed"));
    let draw = lose!("chess", Chess, ChessResult::Draw, false);
    assert!(!draw.contains("Stalemate"));
    let mut game = started("rune");
    let ActiveMinigame::Rune(g) = &mut game else {
        unreachable!()
    };
    g.secret_code.clear();
    g.forfeit_pending = true;
    g.game_result = Some(crate::challenges::rune::RuneResult::Loss);
    assert!(screen(game, true).contains("No code was drawn."));
}
