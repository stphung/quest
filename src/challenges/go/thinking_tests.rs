//! Hold back a reply until the test releases it, independent of worker speed.
use super::*;
use crate::challenges::ActiveMinigame;
use crate::core::{tick::game_tick_with_context, tick_context::TickContext, GameState};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::sync::{Arc, OnceLock};

fn thinking(difficulty: GoDifficulty) -> (GoGame, Arc<OnceLock<GoMove>>) {
    let mut game = GoGame::new(difficulty);
    assert!(process_input(&mut game, GoInput::PlaceStone));
    let reply = Arc::new(OnceLock::new());
    game.reply = Some(reply.clone());
    (game, reply)
}

#[test]
fn play_continues_past_the_delay_and_the_reply_is_applied_once() {
    let (game, reply) = thinking(GoDifficulty::Novice);
    let mut state = GameState::new("Test".into(), 0);
    state.active_minigame = Some(ActiveMinigame::Go(game));
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let mut ctx = TickContext {
        state: &mut state,
        tick_counter: &mut 0,
        haven: &mut Default::default(),
        enhancement: &mut crate::enhancement::EnhancementProgress::new(),
        deep: &mut crate::deep::DeepState::new(),
        achievements: &mut Default::default(),
        loom: &mut crate::loom::LoomState::new(),
        debug_mode: false,
    };
    for _ in 0..20 {
        game_tick_with_context(&mut ctx, &mut rng);
    }
    assert_eq!(ctx.state.play_time_seconds, 2);
    let Some(ActiveMinigame::Go(game)) = &mut ctx.state.active_minigame else {
        panic!()
    };
    assert!(game.ai_thinking);
    assert_eq!(game.current_player, Stone::White);
    assert!(!process_input(game, GoInput::Forfeit));
    assert!(!game.forfeit_pending);
    let save = serde_json::to_string(ctx.state).unwrap();
    assert!(serde_json::from_str::<GameState>(&save)
        .unwrap()
        .active_minigame
        .is_none());

    reply.set(GoMove::Pass).unwrap();
    for _ in 0..3 {
        game_tick_with_context(&mut ctx, &mut rng);
    }
    let Some(ActiveMinigame::Go(game)) = &ctx.state.active_minigame else {
        panic!()
    };
    assert_eq!(game.consecutive_passes, 1);
    assert_eq!(game.current_player, Stone::Black);
    assert_eq!(game.game_result, None);
    assert!(!game.ai_thinking);
    assert!(game.reply.is_none());
}

#[test]
fn ready_moves_still_wait_for_each_difficulty() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    for (difficulty, ticks) in GoDifficulty::ALL.into_iter().zip([5, 8, 10, 15]) {
        let (mut game, reply) = thinking(difficulty);
        reply.set(GoMove::Place(2, 3)).unwrap();
        for _ in 1..ticks {
            process_ai_thinking(&mut game, &mut rng);
            assert!(game.ai_thinking);
            assert!(game.is_empty(2, 3));
        }
        process_ai_thinking(&mut game, &mut rng);
        assert_eq!(game.board[2][3], Some(Stone::White));
        assert_eq!(game.current_player, Stone::Black);
        assert!(!game.ai_thinking);
    }
}

#[test]
fn cancelled_and_finished_turns_drop_their_reply() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    for finished in [false, true] {
        let (mut game, reply) = thinking(GoDifficulty::Novice);
        game.ai_think_ticks = 5;
        if finished {
            game.game_result = Some(GoResult::Loss);
        } else {
            game.ai_thinking = false;
        }
        reply.set(GoMove::Place(2, 3)).unwrap();
        process_ai_thinking(&mut game, &mut rng);
        assert!(game.reply.is_none());
        assert!(game.is_empty(2, 3));
        assert_eq!(Arc::strong_count(&reply), 1);
    }
}

#[test]
fn a_late_move_cannot_cross_a_forfeit_into_an_identical_new_game() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let (mut game, old) = thinking(GoDifficulty::Novice);
    // Esc is ignored during thought. Cancel the turn before forfeiting.
    game.ai_thinking = false;
    process_input(&mut game, GoInput::Forfeit);
    process_input(&mut game, GoInput::Forfeit);
    assert_eq!(game.game_result, Some(GoResult::Loss));
    process_ai_thinking(&mut game, &mut rng);
    assert!(game.reply.is_none());
    drop(game);
    let (mut game, new) = thinking(GoDifficulty::Novice);
    old.set(GoMove::Place(1, 1)).unwrap();
    for _ in 0..6 {
        process_ai_thinking(&mut game, &mut rng);
    }
    assert!(game.ai_thinking);
    new.set(GoMove::Place(2, 3)).unwrap();
    process_ai_thinking(&mut game, &mut rng);
    assert!(game.is_empty(1, 1));
    assert_eq!(game.board[2][3], Some(Stone::White));
}

#[test]
fn changing_turn_discards_a_ready_reply_and_a_missing_worker_is_retried() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let (mut game, reply) = thinking(GoDifficulty::Novice);
    reply.set(GoMove::Place(2, 3)).unwrap();
    assert!(logic::make_move(&mut game, GoMove::Pass));
    assert!(game.reply.is_none());
    assert!(game.is_empty(2, 3));

    let (mut game, worker) = thinking(GoDifficulty::Novice);
    drop(worker);
    game.ai_think_ticks = 5;
    process_ai_thinking(&mut game, &mut rng);
    assert!(game.reply.is_none());
    process_ai_thinking(&mut game, &mut rng);
    assert!(game.reply.is_some());
    assert!(game.ai_thinking);
}

#[test]
fn a_search_starts_once_and_uses_one_seed_from_the_tick_rng() {
    let mut game = GoGame::new(GoDifficulty::Novice);
    process_input(&mut game, GoInput::Pass);
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let mut expected = rng.clone();
    let _ = ChaCha8Rng::from_rng(&mut expected);
    process_ai_thinking(&mut game, &mut rng);
    let reply = game.reply.as_ref().unwrap().clone();
    for _ in 0..3 {
        process_ai_thinking(&mut game, &mut rng);
        assert!(Arc::ptr_eq(&reply, game.reply.as_ref().unwrap()));
    }
    assert_eq!(rng, expected);
}
