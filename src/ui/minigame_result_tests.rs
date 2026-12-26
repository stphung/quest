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
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|f| {
            let ctx = LayoutContext::from_frame(f);
            super::draw_right_content(f, f.area(), &state, &Achievements::default(), &ctx);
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
