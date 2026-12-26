//! The Deep — Mercenary Expedition System.
//!
//! An endgame (P15+) system where players recruit and manage a mercenary company,
//! sending squads on long real-time missions (1 hour to 3 days, wall clock) that
//! push deeper into a vast underground structure.
//!
//! All of [`DeepState`] is saved to `~/.quest/deep.json` and survives prestige.

pub mod discovery;
pub mod economy;
pub mod events;
pub mod layers;
pub mod mercenaries;
pub mod missions;
pub mod narratives;
pub mod persistence;
pub mod squad;
pub mod texts;
pub mod types;

// Re-export the full public surface so callers use `deep::Foo` not `deep::types::Foo`.
// The allows are for names that only the simulators and the integration tests import.
#[allow(unused_imports)]
pub use types::{
    effective_concurrent_missions,
    // Structs
    AvailableMission,
    CheckInEvent,
    DeepPersistent,
    DeepSession,
    DeepState,
    DeepUiState,
    // Enums
    DeepView,
    EventChoice,
    GuildRank,
    Infrastructure,
    Layer,
    LayerRecord,
    LayerTier,
    MercArchetype,
    MercStatus,
    Mercenary,
    Mission,
    MissionOutcome,
    MissionResult,
    MissionStatus,
    MissionType,
    RecruitPool,
    WarbandLogEntry,
    DEEP_MIN_PRESTIGE_RANK,
    GATEWAY_LAYER,
};

pub use discovery::complete_discovery;

// Economy re-exports
#[allow(unused_imports)]
pub use economy::{
    base_marks_earned, compute_mark_reward, compute_mark_reward_with_expertise, guild_upgrade_cost,
    marks_variance_multiplier, merc_xp_per_mission, merc_xp_to_next_level, mission_launch_cost,
    outcome_mark_multiplier, recruit_quality_distribution, try_upgrade_guild_rank, xp_reward,
    GuildUpgradeError, MarkRewardParams, RecruitQuality,
};

// Layers re-exports
#[allow(unused_imports)]
pub use layers::{
    apply_familiarity_gain, build_infrastructure, clearing_mission, familiarity_gain,
    infrastructure_build_cost, is_frontier_layer, is_safe_layer, layer_gets_missions,
    layer_power_thresholds, mark_layer_cleared, mission_duration_secs, mission_power_threshold,
    waits_for_gateway, watchtower_auto_resolve_bonus, FamiliarityLevel, InfrastructureBuildError,
};
#[allow(unused_imports)]
pub use mercenaries::{
    apply_merc_xp, archetype_primary_flags, available_mercs, can_promote, check_injury_recovery,
    generate_merc_name, generate_mercenary, generate_recruit_pool, generate_starter_roster,
    injure_merc, mark_merc_lost, promote_merc_by_id, promotion_cost, promotion_cost_range,
    promotion_guild_rank_required, promotion_missions_required, purge_lost_mercs,
    recruit_pool_size, roll_recruit_cost, roll_recruit_quality, roster_has_capacity,
    stats_at_level, xp_to_next_level, InjurySeverity, MercQuality, PromotionError,
};
#[allow(unused_imports)]
pub use persistence::{deep_save_path, load_deep, save_deep};

// Events re-exports
#[allow(unused_imports)]
pub use events::{
    event_trigger_points, generate_mission_events, resolve_event, tick_mission_events,
    AUTO_RESOLVE_TIMEOUT_HOURS,
};

// Squad re-exports
#[allow(unused_imports)]
pub use squad::{can_fail, offer_duration_secs, squad_forecast, SquadForecast};

// Missions re-exports
#[allow(unused_imports)]
pub use missions::{
    available_mission_count, daily_supply_run_resets_at, effective_duration_secs,
    generate_mission_pool, is_daily_supply_run_available, launch_mission,
    maybe_refresh_mission_pool, resolve_mission, resolve_offline_missions, start_mission,
    tick_all_missions, tick_mission, validate_squad_assignment, SquadAssignmentError,
    POOL_REFRESH_INTERVAL_SECS,
};
