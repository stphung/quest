pub mod clock;
pub mod discovery;
pub mod graph;
pub mod layout;
pub mod logic;
pub mod milestones;
pub mod patterns;
pub mod persistence;
pub mod recipes;
pub mod types;

// The allows are for names that only the simulators and the integration tests import.
#[allow(unused_imports)]
pub use clock::{advance_to, catch_up, restart_at};
#[allow(unused_imports)]
pub use discovery::complete_discovery;
#[allow(unused_imports)]
pub use logic::{
    build_shuttle, demolish_shuttle, eligible_sources_for_tier, initialize_loom,
    loom_zone_cap_for_patterns, node_level_multiplier, node_upgrade_cost, select_archetype,
    shuttle_build_cost, shuttle_construction_secs, tick_base_production, tick_neighbor_unlocking,
    tick_node_upgrades, tick_shuttle_construction, tick_shuttle_pull, tick_shuttle_stall_detection,
    tick_stall_detection, try_upgrade_node, unlocked_tiers, wr_pr_grant_seconds, wr_pr_multiplier,
    wr_pr_paid_per_hour, wr_to_pr_per_hour, MAX_NODE_LEVEL,
};
pub use milestones::PatternMilestone;
#[allow(unused_imports)]
pub use patterns::{
    active_pattern_requirements_met, all_patterns_complete, rate_is_met, tick_pattern_sustain,
};
#[allow(unused_imports)]
pub use persistence::{load_loom, save_loom};
#[allow(unused_imports)]
pub use types::{
    BuildStep, LoomArchetype, LoomNodeRef, LoomState, LoomUiState, NodeId, NodeNature,
    PatternRequirement, RateTracker, Resource, Shuttle, WovenPattern,
};
