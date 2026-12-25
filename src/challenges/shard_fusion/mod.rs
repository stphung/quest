//! Shard Fusion challenge — 2048-style tile-merging puzzle.

mod logic;
mod types;

pub use logic::{process_input, start_shard_fusion_game, tick_shard_fusion, ShardFusionInput};
pub use types::{
    ShardFusionAnimState, ShardFusionDifficulty, ShardFusionGame, ShardFusionResult, SLIDE_TICKS,
};

impl_apply_game_result! {
    fn apply_shard_fusion_result;
    variant: ShardFusion;
    result_body: |result, _state, _reward| { matches!(result, ShardFusionResult::Win) }
    game_type: crate::achievements::MinigameType::ShardFusion;
}
