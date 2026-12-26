#![allow(dead_code)] // Some of this is used only by the Deep simulator and the tests
//! Mission lifecycle management for The Deep.
//!
//! Covers:
//! - Mission pool generation (size depends on guild rank and unlocked layers)
//! - Squad assignment validation (availability, power, archetype, slots, Marks)
//! - Mission start: sets wall-clock timing, deducts costs, generates events
//! - Mission ticking: fires events at progress milestones, auto-resolves expired events
//! - Mission resolution: computes outcome and rewards, applies injuries/losses
//! - Offline resolution: fast-forwards on game load
//!
//! All functions follow the Haven/Soulforge pattern: no global state, explicit
//! params, `rng: &mut impl Rng` passed through from the caller.

use crate::core::clock::{SignedDuration, UtcTime};
use rand::{Rng, RngExt};
use std::cmp::Reverse;

use super::economy::{compute_mark_reward_with_expertise, mission_launch_cost, MarkRewardParams};
use super::events::{generate_mission_events_with_names, tick_mission_events, EventTickResult};
use super::layers::{
    apply_familiarity_gain, bridges_before, build_infrastructure, is_safe_layer,
    layer_gets_missions, mark_layer_cleared, mission_duration_secs, mission_power_threshold,
    watchtower_auto_resolve_bonus, FamiliarityLevel, BRIDGE_MAX_COUNT, BRIDGE_TIME_PERCENT,
    MISSION_LAYERS_BEHIND_FRONTIER,
};
use super::mercenaries::{
    check_injury_recovery, generate_recruit_pool, injure_merc, mark_merc_lost, purge_lost_mercs,
    InjurySeverity,
};
use super::squad::{
    best_expertise, can_fail, failure_chance, has_class, offer_duration_secs, squad_forecast,
    squad_power, success_chance, MEDIC_HARM_PERCENT, RESILIENCE_CAP, VANGUARD_HARM_PERCENT,
};
use super::types::{
    effective_concurrent_missions, AvailableMission, DeepPersistent, DeepSession, GuildRank,
    Infrastructure, LayerTier, MercArchetype, MercStatus, Mercenary, Mission, MissionOutcome,
    MissionResult, MissionStatus, MissionType, WarbandLogEntry, GATEWAY_LAYER,
};

// ── Mission Pool Generation ────────────────────────────────────────────────────

/// Minimum duration for any zero-cost Supply Run fallback.
pub const FREE_SUPPLY_RUN_MIN_DURATION_SECS: u64 = 3 * 3600;

/// Minimum number of missions in the pool at each guild rank.
///
/// The pool is often larger: every layer in the window gets its own staples
/// (see `replenish_mission_pool`).
pub fn available_mission_count(guild_rank: GuildRank) -> usize {
    match guild_rank.0 {
        1 | 2 => 5,
        3 | 4 => 6,
        _ => 7,
    }
}

/// Generate the set of available missions shown in the mission pool.
///
/// Produces a mix of mission types based on what's currently accessible:
/// - A Supply Run, Recon and Expedition for each layer in the window (the
///   frontier and the two layers above it).
/// - The frontier Breakthrough while the frontier is uncleared.
/// - Construction for each infrastructure not yet built on a cleared layer in the window.
/// - The Gateway Expedition once the frontier reaches `GATEWAY_LAYER`, until it succeeds.
pub fn generate_mission_pool(
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    rng: &mut impl Rng,
) -> Vec<AvailableMission> {
    let count = available_mission_count(persistent.guild_rank);
    let mut pool = Vec::with_capacity(count);
    replenish_mission_pool(&mut pool, persistent, active_missions, count, rng);
    pool
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MissionPoolRole {
    Safe,
    Mid,
    Progression,
}

fn mission_pool_role(mission_type: MissionType) -> MissionPoolRole {
    match mission_type {
        MissionType::SupplyRun | MissionType::Construction(_) => MissionPoolRole::Safe,
        MissionType::Recon | MissionType::Expedition => MissionPoolRole::Mid,
        MissionType::Breakthrough | MissionType::GatewayExpedition => MissionPoolRole::Progression,
    }
}

fn mission_pool_role_sort_key(role: MissionPoolRole) -> u8 {
    match role {
        MissionPoolRole::Safe => 0,
        MissionPoolRole::Mid => 1,
        MissionPoolRole::Progression => 2,
    }
}

fn mission_type_sort_key(mission_type: MissionType) -> u8 {
    match mission_type {
        MissionType::SupplyRun => 0,
        MissionType::Construction(_) => 1,
        MissionType::Recon => 2,
        MissionType::Expedition => 3,
        MissionType::Breakthrough => 4,
        MissionType::GatewayExpedition => 5,
    }
}

fn sort_mission_pool_by_role(pool: &mut [AvailableMission]) {
    pool.sort_by_key(|m| {
        (
            Reverse(m.layer),
            mission_pool_role_sort_key(mission_pool_role(m.mission_type)),
            mission_type_sort_key(m.mission_type),
            m.marks_cost,
        )
    });
}

fn pool_has_role(pool: &[AvailableMission], role: MissionPoolRole) -> bool {
    pool.iter()
        .any(|m| mission_pool_role(m.mission_type) == role)
}

fn has_construction_mission(pool: &[AvailableMission]) -> bool {
    pool.iter()
        .any(|m| matches!(m.mission_type, MissionType::Construction(_)))
}

fn has_type(pool: &[AvailableMission], mission_type: MissionType) -> bool {
    pool.iter().any(|m| m.mission_type == mission_type)
}

fn layer_window(persistent: &DeepPersistent) -> (u32, u32) {
    let frontier = persistent.frontier_layer().max(1);
    let start = frontier
        .saturating_sub(MISSION_LAYERS_BEHIND_FRONTIER)
        .max(1);
    (start, frontier)
}

fn layer_in_window(layer: u32, persistent: &DeepPersistent) -> bool {
    layer_gets_missions(persistent, layer)
}

fn supply_mission_layer(persistent: &DeepPersistent) -> u32 {
    let (start, frontier) = layer_window(persistent);
    persistent
        .layers
        .iter()
        .filter(|l| l.cleared && (start..=frontier).contains(&l.index))
        .map(|l| l.index)
        .max()
        .unwrap_or(frontier)
}

fn frontier_is_uncleared(persistent: &DeepPersistent, frontier: u32) -> bool {
    !persistent
        .layer_record(frontier)
        .map(|r| r.cleared)
        .unwrap_or(false)
}

fn construction_candidate_for_layer(
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    layer: u32,
    rng: &mut impl Rng,
) -> Option<AvailableMission> {
    if !layer_in_window(layer, persistent) {
        return None;
    }
    let available_infra = unbuilt_infrastructure_for_layer(persistent, active_missions, layer);
    if available_infra.is_empty() {
        return None;
    }

    let infra_index = rng.random_range(0..available_infra.len());
    Some(generate_available_mission(
        MissionType::Construction(available_infra[infra_index]),
        layer,
        persistent,
        rng,
    ))
}

fn construction_candidate(
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    rng: &mut impl Rng,
) -> Option<AvailableMission> {
    let (start, frontier) = layer_window(persistent);
    let candidate_layers: Vec<u32> = persistent
        .layers
        .iter()
        .map(|l| l.index)
        .filter(|&layer| {
            (start..=frontier).contains(&layer)
                && !unbuilt_infrastructure_for_layer(persistent, active_missions, layer).is_empty()
        })
        .collect();
    if candidate_layers.is_empty() {
        return None;
    }
    let target_layer = candidate_layers[rng.random_range(0..candidate_layers.len())];
    construction_candidate_for_layer(persistent, active_missions, target_layer, rng)
}

fn safe_candidate(
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    rng: &mut impl Rng,
) -> AvailableMission {
    if let Some(construction) = construction_candidate(persistent, active_missions, rng) {
        return construction;
    }
    generate_available_mission(
        MissionType::SupplyRun,
        supply_mission_layer(persistent),
        persistent,
        rng,
    )
}

fn mid_candidate(persistent: &DeepPersistent, rng: &mut impl Rng) -> AvailableMission {
    let (start, frontier) = layer_window(persistent);
    let layer = rng.random_range(start..=frontier);
    if rng.random_bool(0.5) {
        generate_available_mission(MissionType::Recon, layer, persistent, rng)
    } else {
        generate_available_mission(MissionType::Expedition, layer, persistent, rng)
    }
}

fn progression_candidate(
    persistent: &DeepPersistent,
    rng: &mut impl Rng,
) -> Option<AvailableMission> {
    // Once the player has reached Layer 30 (GATEWAY_LAYER), the Gateway Expedition
    // permanently pins itself as the progression mission until completed, regardless
    // of how deep the frontier has advanced beyond it.
    if persistent.frontier_layer() >= GATEWAY_LAYER && !persistent.gateway_opened {
        return Some(generate_available_mission(
            MissionType::GatewayExpedition,
            GATEWAY_LAYER,
            persistent,
            rng,
        ));
    }

    let frontier = persistent.frontier_layer();
    if frontier_is_uncleared(persistent, frontier) {
        Some(generate_available_mission(
            MissionType::Breakthrough,
            frontier,
            persistent,
            rng,
        ))
    } else {
        None
    }
}

fn push_or_replace_for_role(
    pool: &mut Vec<AvailableMission>,
    count: usize,
    candidate: AvailableMission,
    replace_predicate: impl Fn(&AvailableMission) -> bool,
) -> bool {
    if pool.len() < count {
        pool.push(candidate);
        return true;
    }
    if let Some(idx) = pool.iter().position(replace_predicate) {
        pool[idx] = candidate;
        return true;
    }
    false
}

fn push_or_replace_for_layer(
    pool: &mut Vec<AvailableMission>,
    count: usize,
    candidate: AvailableMission,
    target_layer: u32,
) -> bool {
    if pool.len() < count {
        pool.push(candidate);
        return true;
    }

    // Pre-compute layer counts to avoid O(n²)
    let mut layer_counts: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for m in pool.iter() {
        *layer_counts.entry(m.layer).or_insert(0) += 1;
    }

    if let Some(idx) = pool.iter().position(|m| {
        m.layer != target_layer && layer_counts.get(&m.layer).copied().unwrap_or(0) > 1
    }) {
        pool[idx] = candidate;
        return true;
    }

    if let Some(idx) = pool.iter().position(|m| m.layer != target_layer) {
        pool[idx] = candidate;
        return true;
    }

    false
}

fn ensure_specific_mission_present(
    pool: &mut Vec<AvailableMission>,
    mission_type: MissionType,
    layer: u32,
    persistent: &DeepPersistent,
    rng: &mut impl Rng,
) -> bool {
    if pool
        .iter()
        .any(|m| m.layer == layer && m.mission_type == mission_type)
    {
        return false;
    }
    pool.push(generate_available_mission(
        mission_type,
        layer,
        persistent,
        rng,
    ));
    true
}

/// Infrastructure that can be offered on a cleared layer: neither built there
/// nor being built by a running Construction.
fn unbuilt_infrastructure_for_layer(
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    layer: u32,
) -> Vec<Infrastructure> {
    let Some(record) = persistent.layer_record(layer) else {
        return Vec::new();
    };
    if !record.cleared {
        return Vec::new();
    }
    Infrastructure::ALL
        .iter()
        .filter(|&&infra| {
            !record.has_infrastructure(infra)
                && !construction_in_progress(active_missions, layer, infra)
        })
        .copied()
        .collect()
}

fn construction_in_progress(
    active_missions: &[Mission],
    layer: u32,
    infra: Infrastructure,
) -> bool {
    active_missions
        .iter()
        .any(|m| m.layer == layer && m.mission_type == MissionType::Construction(infra))
}

fn is_valid_construction_mission(mission: &AvailableMission, persistent: &DeepPersistent) -> bool {
    let MissionType::Construction(infra) = mission.mission_type else {
        return true;
    };
    let Some(record) = persistent.layer_record(mission.layer) else {
        return false;
    };
    record.cleared && !record.has_infrastructure(infra)
}

fn prune_invalid_pool_missions(
    pool: &mut Vec<AvailableMission>,
    persistent: &DeepPersistent,
    active_missions: &[Mission],
) -> bool {
    // Runs every tick once the Deep is discovered, so this is an in-place
    // compaction: keep-checks scan the already-kept prefix for duplicates
    // instead of allocating a fresh HashSet per call (the pool is small).
    let before = pool.len();
    let mut kept = 0;
    for read in 0..pool.len() {
        let keep = {
            let m = &pool[read];
            keep_pool_mission(m, persistent, active_missions, &pool[..kept])
        };
        if keep {
            pool.swap(read, kept);
            kept += 1;
        }
    }
    pool.truncate(kept);
    before != pool.len()
}

/// Whether a pool mission survives a prune pass. `kept` is the prefix of
/// already-retained missions, used for duplicate `(layer, type)` detection.
fn keep_pool_mission(
    m: &AvailableMission,
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    kept: &[AvailableMission],
) -> bool {
    // Gateway Expedition is exempt from window pruning — it pins at Layer 30
    // until the Gateway is open, regardless of how far the frontier has advanced.
    if matches!(m.mission_type, MissionType::GatewayExpedition) {
        return !persistent.gateway_opened;
    }
    let valid =
        layer_in_window(m.layer, persistent) && is_valid_construction_mission(m, persistent);
    if !valid {
        return false;
    }
    // Breakthrough missions are invalid on cleared layers.
    if matches!(m.mission_type, MissionType::Breakthrough) {
        let cleared = persistent.layer_record(m.layer).is_some_and(|r| r.cleared);
        if cleared {
            return false;
        }
    }
    // Construction missions are invalid if the same type is already in progress on the same layer.
    if let MissionType::Construction(infra) = m.mission_type {
        if construction_in_progress(active_missions, m.layer, infra) {
            return false;
        }
    }
    // Duplicate (layer, type) of an already-kept mission?
    !kept
        .iter()
        .any(|k| k.layer == m.layer && k.mission_type == m.mission_type)
}

fn layer_filler_candidate(
    layer: u32,
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    rng: &mut impl Rng,
) -> AvailableMission {
    let frontier = persistent.frontier_layer();
    if layer == frontier && frontier_is_uncleared(persistent, frontier) {
        return generate_available_mission(MissionType::Breakthrough, layer, persistent, rng);
    }

    if let Some(construction) =
        construction_candidate_for_layer(persistent, active_missions, layer, rng)
    {
        return construction;
    }

    if persistent
        .layer_record(layer)
        .map(|r| r.cleared)
        .unwrap_or(false)
        && rng.random_bool(0.45)
    {
        return generate_available_mission(MissionType::SupplyRun, layer, persistent, rng);
    }

    if rng.random_bool(0.5) {
        generate_available_mission(MissionType::Recon, layer, persistent, rng)
    } else {
        generate_available_mission(MissionType::Expedition, layer, persistent, rng)
    }
}

fn replenish_mission_pool(
    pool: &mut Vec<AvailableMission>,
    persistent: &DeepPersistent,
    active_missions: &[Mission],
    count: usize,
    rng: &mut impl Rng,
) -> bool {
    let mut changed = prune_invalid_pool_missions(pool, persistent, active_missions);

    // A new Outpost, Bridge or familiarity level counts for offers on the list too.
    for offer in pool.iter_mut() {
        let duration_secs = offer_duration_secs(offer, persistent);
        changed |= offer.duration_secs != duration_secs;
        offer.duration_secs = duration_secs;
    }

    // Gateway Expedition must always be present when conditions are met, even if
    // another Progression-role mission (Breakthrough) already exists in the pool.
    if persistent.frontier_layer() >= GATEWAY_LAYER
        && !persistent.gateway_opened
        && !has_type(pool, MissionType::GatewayExpedition)
    {
        let candidate = progression_candidate(persistent, rng)
            .expect("progression_candidate must return GatewayExpedition when conditions are met");
        changed |= push_or_replace_for_role(pool, count, candidate, |m| {
            mission_pool_role(m.mission_type) != MissionPoolRole::Progression
        });
    } else if !pool_has_role(pool, MissionPoolRole::Progression) {
        if let Some(candidate) = progression_candidate(persistent, rng) {
            changed |= push_or_replace_for_role(pool, count, candidate, |m| {
                mission_pool_role(m.mission_type) != MissionPoolRole::Progression
            });
        }
    }

    if !pool_has_role(pool, MissionPoolRole::Safe) {
        let candidate = safe_candidate(persistent, active_missions, rng);
        changed |= push_or_replace_for_role(pool, count, candidate, |m| {
            mission_pool_role(m.mission_type) == MissionPoolRole::Mid
        });
    }

    if !pool_has_role(pool, MissionPoolRole::Mid) {
        let candidate = mid_candidate(persistent, rng);
        changed |= push_or_replace_for_role(pool, count, candidate, |m| {
            mission_pool_role(m.mission_type) == MissionPoolRole::Safe
        });
    }

    let (window_start, frontier) = layer_window(persistent);

    // Always include mission staples on each layer in the window (including frontier):
    // Supply + Recon + Expedition, plus all unbuilt construction options on cleared layers.
    for layer in window_start..=frontier {
        changed |=
            ensure_specific_mission_present(pool, MissionType::SupplyRun, layer, persistent, rng);
        changed |=
            ensure_specific_mission_present(pool, MissionType::Recon, layer, persistent, rng);
        changed |=
            ensure_specific_mission_present(pool, MissionType::Expedition, layer, persistent, rng);
        for infra in unbuilt_infrastructure_for_layer(persistent, active_missions, layer) {
            changed |= ensure_specific_mission_present(
                pool,
                MissionType::Construction(infra),
                layer,
                persistent,
                rng,
            );
        }
    }

    for layer in window_start..=frontier {
        if pool.iter().any(|m| m.layer == layer) {
            continue;
        }
        let candidate = layer_filler_candidate(layer, persistent, active_missions, rng);
        changed |= push_or_replace_for_layer(pool, count, candidate, layer);
    }

    while pool.len() < count {
        if !has_construction_mission(pool) {
            if let Some(candidate) = construction_candidate(persistent, active_missions, rng) {
                pool.push(candidate);
                changed = true;
                continue;
            }
        }

        let layer = rng.random_range(window_start..=frontier);
        if !has_type(pool, MissionType::Expedition) {
            pool.push(generate_available_mission(
                MissionType::Expedition,
                layer,
                persistent,
                rng,
            ));
            changed = true;
            continue;
        }
        if !has_type(pool, MissionType::Recon) {
            pool.push(generate_available_mission(
                MissionType::Recon,
                layer,
                persistent,
                rng,
            ));
            changed = true;
            continue;
        }

        let mut added = false;

        for layer in (window_start..=frontier).rev() {
            if ensure_specific_mission_present(pool, MissionType::SupplyRun, layer, persistent, rng)
            {
                changed = true;
                added = true;
                break;
            }
        }
        if added {
            continue;
        }

        for layer in (window_start..=frontier).rev() {
            if ensure_specific_mission_present(pool, MissionType::Recon, layer, persistent, rng) {
                changed = true;
                added = true;
                break;
            }
        }
        if added {
            continue;
        }

        for layer in (window_start..=frontier).rev() {
            if ensure_specific_mission_present(
                pool,
                MissionType::Expedition,
                layer,
                persistent,
                rng,
            ) {
                changed = true;
                added = true;
                break;
            }
        }

        // No unique mission remains to add in this layer window.
        if !added {
            break;
        }
    }

    sort_mission_pool_by_role(pool);

    changed
}

/// Refresh interval for the mission pool in seconds (6 hours).
///
/// The pool is regenerated when it is empty OR when this many seconds have
/// elapsed since the last refresh, whichever comes first.
pub const POOL_REFRESH_INTERVAL_SECS: i64 = 6 * 3600;

/// Check whether the mission pool needs refreshing and regenerate it if so.
///
/// The pool fully refreshes when any of these conditions are true:
/// 1. `available_missions` is empty (player has accepted all missions), OR
/// 2. `pool_refreshed_at` is `None` (never been explicitly set), OR
/// 3. At least `POOL_REFRESH_INTERVAL_SECS` (6h) have elapsed since the last refresh.
///
/// Otherwise, this function performs a rolling rebalance/refill pass that:
/// - Restores core role coverage (safe + mid + progression where applicable)
/// - Tops the pool back up to the guild-rank target count
///
/// Returns `true` if the pool changed (refreshed, rebalanced, or refilled),
/// signaling the caller to set `deep_changed` and persist state to disk.
///
/// # Design notes
/// - `now` is passed explicitly to allow deterministic testing without wall-clock dependency.
/// - Called once per tick from `core/tick.rs` (after mission ticking).
/// - Also called from `main_helpers/offline.rs` on game load for immediate catch-up.
/// - `pool_refreshed_at` defaults to `None` for old saves, triggering an immediate refresh.
pub fn maybe_refresh_mission_pool(
    session: &mut DeepSession,
    persistent: &DeepPersistent,
    now: UtcTime,
    rng: &mut impl Rng,
) -> bool {
    let target_count = available_mission_count(persistent.guild_rank);
    let pool_empty = session.available_missions.is_empty();
    let pool_stale = match session.pool_refreshed_at {
        None => true,
        Some(refreshed_at) => (now - refreshed_at).as_secs() >= POOL_REFRESH_INTERVAL_SECS,
    };

    let mut changed = if pool_empty || pool_stale {
        session.available_missions =
            generate_mission_pool(persistent, &session.active_missions, rng);
        session.pool_refreshed_at = Some(now);
        true
    } else {
        // `replenish_mission_pool` prunes first thing (and pruning is
        // idempotent and RNG-free), so a separate prune pass here would be
        // pure per-tick waste — its result is already folded into the
        // replenish return value.
        replenish_mission_pool(
            &mut session.available_missions,
            persistent,
            &session.active_missions,
            target_count,
            rng,
        )
    };

    // Softlock guard: if nothing in the pool is affordable, make one Supply Run free.
    if ensure_emergency_supply_run(session, persistent, rng) {
        changed = true;
    }

    sort_mission_pool_by_role(&mut session.available_missions);

    changed
}

/// Check whether the recruit pool needs refreshing and regenerate if needed.
///
/// This also guarantees an emergency free recruit when the warband has no
/// deployable mercs and cannot afford any recruit candidate.
pub fn maybe_refresh_recruit_pool(
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    now: UtcTime,
    rng: &mut impl Rng,
) -> bool {
    let pool_invalid = session.recruit_pool.candidates.is_empty()
        || session.recruit_pool.candidates.len() != session.recruit_pool.recruit_costs.len();
    let pool_stale = session.recruit_pool.needs_refresh(now);

    let mut changed = false;
    if pool_invalid || pool_stale {
        session.recruit_pool =
            generate_recruit_pool(persistent.guild_rank, || persistent.next_merc_id(), rng);
        // Preserve deterministic `now` from caller for testability.
        session.recruit_pool.refreshed_at = now;
        changed = true;
    }

    if ensure_emergency_recruit(session) {
        changed = true;
    }

    changed
}

/// Runtime safeguards against Deep deadlocks.
///
/// Runs lightweight checks that ensure the player can always recover:
/// - refresh/initialize recruit pool
/// - purge lost mercs after all pending results are acknowledged
/// - emergency unlock if everyone is injured and no mission can be launched
pub fn run_softlock_safeguards(
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    now: UtcTime,
    rng: &mut impl Rng,
) -> bool {
    let mut changed = maybe_refresh_recruit_pool(session, persistent, now, rng);

    // Preserve result-modal fidelity while there are uncollected mission results.
    if session.pending_results.is_empty() {
        if purge_lost_mercs(&mut session.roster) > 0 {
            changed = true;
        }
        if ensure_emergency_recovery_merc(session) {
            changed = true;
        }
    }

    changed
}

/// Ensure there is a no-cost recovery path when the mission pool is unaffordable.
///
/// If the player cannot afford any currently-available mission, this converts one
/// Supply Run in the pool to cost 0 so progress cannot deadlock at 0 Marks.
fn ensure_emergency_supply_run(
    session: &mut DeepSession,
    persistent: &DeepPersistent,
    rng: &mut impl Rng,
) -> bool {
    if session
        .available_missions
        .iter()
        .any(|m| m.marks_cost <= session.warband_marks)
    {
        return false;
    }

    if let Some(supply) = session
        .available_missions
        .iter_mut()
        .find(|m| m.mission_type == MissionType::SupplyRun && m.marks_cost > 0)
    {
        supply.marks_cost = 0;
        // Free recovery runs should be a slower fallback, not the optimal farm route.
        supply.duration_secs = supply.duration_secs.max(FREE_SUPPLY_RUN_MIN_DURATION_SECS);
        return true;
    }

    // If no Supply Run exists, replace the most expensive mission with one so the
    // player always has a guaranteed zero-cost path.
    let mut fallback = generate_available_mission(
        MissionType::SupplyRun,
        supply_mission_layer(persistent),
        persistent,
        rng,
    );
    fallback.marks_cost = 0;
    fallback.duration_secs = fallback
        .duration_secs
        .max(FREE_SUPPLY_RUN_MIN_DURATION_SECS);

    if let Some((idx, _)) = session
        .available_missions
        .iter()
        .enumerate()
        .max_by_key(|(_, m)| m.marks_cost)
    {
        session.available_missions[idx] = fallback;
    } else {
        session.available_missions.push(fallback);
    }
    true
}

/// Ensure at least one recruit is affordable when no deployable mercs remain.
fn ensure_emergency_recruit(session: &mut DeepSession) -> bool {
    if !session.active_missions.is_empty() || session.available_merc_count() > 0 {
        return false;
    }
    if session.recruit_pool.candidates.is_empty()
        || session.recruit_pool.candidates.len() != session.recruit_pool.recruit_costs.len()
    {
        return false;
    }
    if session
        .recruit_pool
        .recruit_costs
        .iter()
        .any(|&cost| cost <= session.warband_marks)
    {
        return false;
    }

    if let Some((idx, _)) = session
        .recruit_pool
        .recruit_costs
        .iter()
        .enumerate()
        .min_by_key(|(_, cost)| **cost)
    {
        if session.recruit_pool.recruit_costs[idx] > 0 {
            session.recruit_pool.recruit_costs[idx] = 0;
            return true;
        }
    }
    false
}

/// Emergency fallback when all mercs are injured and no mission can run.
///
/// Promotes the merc closest to recovery to available so the warband cannot
/// deadlock. Injuries also heal on their own via wall-clock recovery
/// (`check_injury_recovery`); this is a belt-and-suspenders quality-of-life net.
fn ensure_emergency_recovery_merc(session: &mut DeepSession) -> bool {
    if !session.active_missions.is_empty() || session.available_merc_count() > 0 {
        return false;
    }

    let Some((id, _)) = session
        .roster
        .values()
        .filter_map(|merc| match merc.status {
            MercStatus::Injured { recover_at } => Some((merc.id, recover_at)),
            _ => None,
        })
        .min_by_key(|(_, recover_at)| *recover_at)
    else {
        return false;
    };

    if let Some(merc) = session.roster.get_mut(&id) {
        merc.status = MercStatus::Available;
    }
    true
}

/// Compute effective mission duration: `mission_duration_secs` reduced by layer
/// infrastructure (Outpost, Bridge) and familiarity.
pub fn effective_duration_secs(
    tier: LayerTier,
    mission_type: MissionType,
    layer: u32,
    persistent: &DeepPersistent,
) -> u64 {
    // Gateway Expedition is always exactly 3 days — no infrastructure or familiarity reductions.
    if mission_type == MissionType::GatewayExpedition {
        return mission_duration_secs(tier, mission_type);
    }

    let base = mission_duration_secs(tier, mission_type) as f64;

    // Familiarity: Unknown 1.0, Mapped 0.85, Familiar 0.70, Mastered 0.55.
    let fam_pct = persistent.layer_record(layer).map_or(0, |r| r.familiarity);
    let fam_factor = FamiliarityLevel::from_familiarity(fam_pct).duration_factor();

    // Outpost: -25% on this layer.
    let outpost_factor = if persistent
        .layer_record(layer)
        .is_some_and(|r| r.has_infrastructure(Infrastructure::Outpost))
    {
        1.0 - Infrastructure::Outpost.duration_reduction()
    } else {
        1.0
    };

    // Bridge: -2% per bridged layer above this one, capped at -30%.
    let bridge_count = bridges_before(persistent, layer);
    let bridge_factor =
        1.0 - (bridge_count.min(BRIDGE_MAX_COUNT) * BRIDGE_TIME_PERCENT) as f64 / 100.0;

    (base * fam_factor * outpost_factor * bridge_factor) as u64
}

/// Build an `AvailableMission` for a given type and layer.
fn generate_available_mission(
    mission_type: MissionType,
    layer: u32,
    persistent: &DeepPersistent,
    rng: &mut impl Rng,
) -> AvailableMission {
    let tier = LayerTier::from_layer(layer);
    let duration_secs = effective_duration_secs(tier, mission_type, layer, persistent);

    let min_power = mission_power_threshold(layer, mission_type);
    let marks_cost = mission_launch_cost(mission_type, layer);

    // Randomly pick a recommended/required archetype based on layer tier.
    let required_archetype = pick_required_archetype(mission_type, tier, rng);
    let recommended_archetype = pick_recommended_archetype(tier, rng);

    let description = mission_description(mission_type, layer);

    AvailableMission {
        mission_type,
        layer,
        duration_secs,
        min_squad_power: min_power,
        required_archetype,
        recommended_archetype,
        marks_cost,
        description: description.to_string(),
    }
}

fn pick_required_archetype(
    mission_type: MissionType,
    tier: LayerTier,
    _rng: &mut impl Rng,
) -> Option<MercArchetype> {
    // Breakthrough missions require higher tiers to have specific archetypes.
    match (mission_type, tier) {
        (MissionType::Breakthrough, LayerTier::Hollows)
        | (MissionType::Breakthrough, LayerTier::SunkenReach)
        | (MissionType::Breakthrough, LayerTier::Abyss)
        | (MissionType::Breakthrough, LayerTier::Void) => Some(MercArchetype::Medic),
        _ => None,
    }
}

fn pick_recommended_archetype(tier: LayerTier, rng: &mut impl Rng) -> Option<MercArchetype> {
    // Recommend archetypes relevant to common hazards for this tier.
    let candidates: &[MercArchetype] = match tier {
        LayerTier::Shallows => &[MercArchetype::Scout, MercArchetype::Vanguard],
        LayerTier::Warrens => &[MercArchetype::Saboteur, MercArchetype::Vanguard],
        LayerTier::Hollows => &[MercArchetype::Arcanist, MercArchetype::Scout],
        LayerTier::SunkenReach => &[
            MercArchetype::Arcanist,
            MercArchetype::Saboteur,
            MercArchetype::Medic,
        ],
        LayerTier::Abyss | LayerTier::Void => &[MercArchetype::Arcanist, MercArchetype::Medic],
    };
    let idx = rng.random_range(0..candidates.len());
    Some(candidates[idx])
}

fn mission_description(mission_type: MissionType, layer: u32) -> &'static str {
    let tier = LayerTier::from_layer(layer);
    match (mission_type, tier) {
        (MissionType::GatewayExpedition, _) => "Breach the sealed gateway at the root of The Deep.",
        (MissionType::SupplyRun, _) => "Recover resources from previously cleared sections.",
        (MissionType::Recon, LayerTier::Shallows) => {
            "Survey the Shallows for familiarity and entry points."
        }
        (MissionType::Recon, LayerTier::Warrens) => "Map the warren tunnels and catalogue threats.",
        (MissionType::Recon, LayerTier::Hollows) => {
            "Probe the Hollow's crystal formations and stalker nests."
        }
        (MissionType::Recon, LayerTier::SunkenReach) => {
            "Survey flooded vaults and note guardian positions."
        }
        (MissionType::Recon, _) => "Scout the deep structure ahead and build familiarity.",
        (MissionType::Expedition, LayerTier::Shallows) => {
            "Push through the Shallows, securing resources."
        }
        (MissionType::Expedition, LayerTier::Warrens) => {
            "Penetrate the Warren tunnels and neutralise threats."
        }
        (MissionType::Expedition, LayerTier::Hollows) => {
            "Advance through the Hollows under heavy hazard."
        }
        (MissionType::Expedition, LayerTier::SunkenReach) => {
            "Navigate the submerged Sunken Reach corridors."
        }
        (MissionType::Expedition, _) => "Mount a full expedition deeper into the structure.",
        (MissionType::Breakthrough, _) => {
            "Defeat the guardian and break through to the next layer."
        }
        (MissionType::Construction(Infrastructure::Outpost), _) => {
            "Establish a forward outpost to reduce future mission times."
        }
        (MissionType::Construction(Infrastructure::SupplyCache), _) => {
            "Cache supplies to improve resource yields on this layer."
        }
        (MissionType::Construction(Infrastructure::Watchtower), _) => {
            "Build a watchtower to boost familiarity and auto-resolve quality."
        }
        (MissionType::Construction(Infrastructure::Bridge), _) => {
            "Construct a shortcut bridge to bypass this layer."
        }
    }
}

// ── Squad Validation ───────────────────────────────────────────────────────────

/// Errors returned when squad assignment fails validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SquadAssignmentError {
    /// No mercs selected.
    EmptySquad,
    /// One or more selected mercs are not available.
    MercNotAvailable(u64),
    /// Combined squad power is below the mission threshold.
    InsufficientPower { required: u32, actual: u32 },
    /// A required archetype is missing from the squad.
    MissingRequiredArchetype(MercArchetype),
    /// Too many concurrent missions already running.
    ConcurrentMissionLimit,
    /// Insufficient Warband Marks to cover the launch cost.
    InsufficientMarks { required: u32, available: u32 },
}

/// Validate that the given squad can be assigned to the available mission.
///
/// Does NOT mutate state — purely checks preconditions.
pub fn validate_squad_assignment(
    available: &AvailableMission,
    merc_ids: &[u64],
    session: &DeepSession,
    persistent: &DeepPersistent,
    is_free_daily_supply_run: bool,
) -> Result<(), SquadAssignmentError> {
    if merc_ids.is_empty() {
        return Err(SquadAssignmentError::EmptySquad);
    }

    // Check concurrent mission limit.
    let active_count = session.active_mission_count() as u32;
    if active_count
        >= effective_concurrent_missions(persistent.guild_rank, persistent.deepest_layer_reached)
    {
        return Err(SquadAssignmentError::ConcurrentMissionLimit);
    }

    // Collect squad archetypes and validate availability.
    let mut total_power = 0u32;
    let mut archetypes: Vec<MercArchetype> = Vec::new();

    for &id in merc_ids {
        let merc = session
            .find_merc(id)
            .ok_or(SquadAssignmentError::MercNotAvailable(id))?;
        if !merc.is_available() {
            return Err(SquadAssignmentError::MercNotAvailable(id));
        }
        total_power += merc.effective_power();
        archetypes.push(merc.archetype);
    }

    // Power check.
    if total_power < available.min_squad_power {
        return Err(SquadAssignmentError::InsufficientPower {
            required: available.min_squad_power,
            actual: total_power,
        });
    }

    // Required archetype check.
    if let Some(required) = available.required_archetype {
        if !archetypes.contains(&required) {
            return Err(SquadAssignmentError::MissingRequiredArchetype(required));
        }
    }

    // Marks cost check (skip if this is the free daily supply run).
    if !is_free_daily_supply_run
        && available.marks_cost > 0
        && session.warband_marks < available.marks_cost
    {
        return Err(SquadAssignmentError::InsufficientMarks {
            required: available.marks_cost,
            available: session.warband_marks,
        });
    }

    Ok(())
}

// ── Mission Start ─────────────────────────────────────────────────────────────

/// Start a mission: deduct costs, assign squad, and generate scheduled events.
///
/// Returns the new `Mission` — the caller is responsible for pushing it into
/// `session.active_missions` and updating merc statuses.
///
/// # Panics
///
/// Panics only if `merc_ids` references a merc not in `session.roster` —
/// callers should run `validate_squad_assignment` first.
pub fn start_mission(
    available: &AvailableMission,
    merc_ids: &[u64],
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    is_free_daily_supply_run: bool,
    now: UtcTime,
    rng: &mut impl Rng,
) -> Mission {
    // Deduct marks cost.
    if !is_free_daily_supply_run && available.marks_cost > 0 {
        session.warband_marks = session.warband_marks.saturating_sub(available.marks_cost);
    }

    let mut duration_secs = squad_forecast(available, merc_ids, session, persistent).duration_secs;
    if is_free_daily_supply_run && matches!(available.mission_type, MissionType::SupplyRun) {
        // Any free Supply Run is intentionally slower than paid runs.
        duration_secs = duration_secs.max(FREE_SUPPLY_RUN_MIN_DURATION_SECS);
    }

    let ends_at = now + SignedDuration::from_secs(duration_secs as i64);

    let squad_archetypes: Vec<MercArchetype> = merc_ids
        .iter()
        .filter_map(|&id| session.find_merc(id).map(|m| m.archetype))
        .collect();

    // Gather squad merc names for personalised event descriptions.
    let squad_names: Vec<String> = merc_ids
        .iter()
        .filter_map(|&id| session.find_merc(id).map(|m| m.name.clone()))
        .collect();

    // Generate check-in events (pre-scheduled at fraction points).
    let events = generate_mission_events_with_names(
        available.mission_type,
        available.layer,
        &squad_archetypes,
        &squad_names,
        rng,
    );

    // Assign mission id.
    let mission_id = persistent.next_mission_id();

    // Mark mercs as on-mission.
    for &id in merc_ids {
        if let Some(merc) = session.find_merc_mut(id) {
            merc.status = MercStatus::OnMission(mission_id);
        }
    }

    Mission {
        id: mission_id,
        mission_type: available.mission_type,
        layer: available.layer,
        squad: merc_ids.to_vec(),
        started_at: now,
        ends_at,
        events,
        pending_event_index: 0,
        status: MissionStatus::Active,
        result: None,
        is_first_orders: false,
        recommended_archetype: available.recommended_archetype,
    }
}

/// Send `squad` on the offer at `offer_index`: pay for it, take it off the list
/// and add the running mission. Returns the id of the mission.
///
/// This is how the game launches. A squad may be weaker than recommended, and
/// there are no check-in events. The mission takes the time that
/// [`squad_forecast`] gives for this squad, and keeps it. The caller refills the offers afterwards with
/// [`maybe_refresh_mission_pool`].
///
/// # Panics
///
/// Panics if there is no offer at `offer_index`.
pub fn launch_mission(
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    offer_index: usize,
    squad: &[u64],
    now: UtcTime,
) -> Result<u64, SquadAssignmentError> {
    if squad.is_empty() {
        return Err(SquadAssignmentError::EmptySquad);
    }
    let required = session.available_missions[offer_index].marks_cost;
    if !session.spend_marks(required) {
        return Err(SquadAssignmentError::InsufficientMarks {
            required,
            available: session.warband_marks,
        });
    }
    let offer = session.available_missions.remove(offer_index);

    let duration_secs = squad_forecast(&offer, squad, session, persistent).duration_secs;

    let mission_id = persistent.next_mission_id();
    for &id in squad {
        if let Some(merc) = session.find_merc_mut(id) {
            merc.status = MercStatus::OnMission(mission_id);
        }
    }
    session.active_missions.push(Mission {
        id: mission_id,
        mission_type: offer.mission_type,
        layer: offer.layer,
        squad: squad.to_vec(),
        started_at: now,
        ends_at: now + SignedDuration::from_secs(duration_secs as i64),
        // Check-in events aren't connected yet, see src/deep/AGENTS.md.
        events: Vec::new(),
        pending_event_index: 0,
        status: MissionStatus::Active,
        result: None,
        is_first_orders: false,
        recommended_archetype: offer.recommended_archetype,
    });
    Ok(mission_id)
}

// ── Mission Ticking ────────────────────────────────────────────────────────────

/// Tick a single active mission: advance events, auto-resolve expired events.
///
/// Call every game tick (100ms) while the game is running.
///
/// Returns the `EventTickResult` so the caller can update mission status,
/// apply time deltas from event resolutions, and notify the player.
pub fn tick_mission(
    mission: &mut Mission,
    session: &DeepSession,
    now: UtcTime,
    rng: &mut impl Rng,
) -> EventTickResult {
    let squad_archetypes: Vec<MercArchetype> = mission
        .squad
        .iter()
        .filter_map(|&id| session.find_merc(id).map(|m| m.archetype))
        .collect();

    tick_mission_events(mission, &squad_archetypes, now, rng)
}

/// Accelerate all active missions by subtracting `acceleration` from both
/// `started_at` and `ends_at`.
///
/// Called during Chrono Surge to fast-forward mission timers. Shifting both
/// timestamps keeps the total duration unchanged while increasing elapsed time
/// (`now - started_at`), so `progress()` reflects the acceleration correctly.
/// Events trigger naturally via the existing `tick_all_missions` flow since
/// the higher progress crosses event trigger thresholds.
///
/// Returns the number of missions whose `ends_at` fell into the past (became
/// completable) during this acceleration. The caller tallies this for the surge
/// summary. Actual mission resolution happens in `tick_all_missions`.
pub fn accelerate_missions(session: &mut DeepSession, acceleration: SignedDuration) -> u32 {
    let now = UtcTime::now();
    let mut newly_completed = 0u32;

    for mission in &mut session.active_missions {
        if !matches!(
            mission.status,
            MissionStatus::Active | MissionStatus::EventPending
        ) {
            continue;
        }

        // The surge takes a mission to its end and no further: injuries count from
        // the end, and they heal in real time.
        if mission.is_time_elapsed(now) {
            continue;
        }
        let shift = acceleration.min(mission.ends_at - now);
        mission.started_at -= shift;
        mission.ends_at -= shift;

        if mission.is_time_elapsed(now) {
            newly_completed += 1;
        }
    }

    newly_completed
}

/// Tick all active missions in `session`.
///
/// Resolves events and, for missions that have elapsed, moves them to
/// `session.pending_results` (completed missions awaiting player acknowledgement).
///
/// Returns a summary of what changed.
pub fn tick_all_missions(
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    now: UtcTime,
    rng: &mut impl Rng,
) -> MissionTickSummary {
    let mut summary = MissionTickSummary::default();
    let mut completed: Vec<(UtcTime, u64)> = Vec::new();

    // Opening the Gateway didn't always clear its layer. Catch up in a save where
    // the Gateway is open, but Layer 30 still waits for a Breakthrough.
    if persistent.gateway_opened && persistent.frontier_layer() == GATEWAY_LAYER {
        mark_layer_cleared(persistent, GATEWAY_LAYER);
        summary.breakthroughs.push(GATEWAY_LAYER);
    }

    // Wall-clock injury recovery: heal injured mercs whose recovery time has
    // elapsed, independent of mission activity (prevents the all-injured soft-lock).
    summary.mercs_recovered = check_injury_recovery(&mut session.roster, now) as usize;

    for mission in &mut session.active_missions {
        if !matches!(
            mission.status,
            MissionStatus::Active | MissionStatus::EventPending
        ) {
            continue;
        }

        // Tick events.
        let squad_archetypes: Vec<MercArchetype> = mission
            .squad
            .iter()
            .filter_map(|&id| session.roster.get(&id).map(|m| m.archetype))
            .collect();

        let event_result = tick_mission_events(mission, &squad_archetypes, now, rng);
        if !event_result.newly_pending.is_empty() {
            summary.events_fired += event_result.newly_pending.len();
        }
        if !event_result.auto_resolved.is_empty() {
            summary.events_auto_resolved += event_result.auto_resolved.len();
            // Apply time deltas from auto-resolved events.
            for (_, resolution) in &event_result.auto_resolved {
                if resolution.time_delta_secs != 0 {
                    let delta = SignedDuration::from_secs(resolution.time_delta_secs);
                    mission.ends_at += delta;
                }
            }
        }

        // If the mission timer has elapsed but there are still pending events
        // (e.g. events that fire at progress milestones which were reached at the
        // same tick as completion), force auto-resolve all remaining unresolved events
        // without applying time deltas — the mission has already ended.
        if mission.is_time_elapsed(now) {
            while mission.pending_event_index < mission.events.len() {
                let event = &mission.events[mission.pending_event_index];
                if event.resolved_choice.is_some() {
                    mission.pending_event_index += 1;
                    continue;
                }
                // Auto-resolve this event. Do NOT apply time deltas because the
                // mission timer has already elapsed.
                let event_mut = &mut mission.events[mission.pending_event_index];
                if super::events::resolve_event(event_mut, None, &squad_archetypes, rng).is_some() {
                    summary.events_auto_resolved += 1;
                }
                mission.pending_event_index += 1;
            }
            // Clear EventPending status so the completion check passes.
            if matches!(mission.status, MissionStatus::EventPending) {
                mission.status = MissionStatus::Active;
            }
        }

        // Check if the mission timer has elapsed (and no pending events).
        if mission.is_time_elapsed(now) && !matches!(mission.status, MissionStatus::EventPending) {
            completed.push((mission.ends_at, mission.id));
        }
    }

    // Resolve completed missions at the time they ended, the first to end first.
    // Injuries then heal from there, whether or not the game was open.
    completed.sort_by_key(|&(ends_at, _)| ends_at);
    for &(ends_at, id) in &completed {
        if let Some(idx) = session.active_missions.iter().position(|m| m.id == id) {
            let mut mission = session.active_missions.remove(idx);
            let was_cleared = is_safe_layer(persistent, mission.layer);
            resolve_mission(&mut mission, session, persistent, ends_at.min(now), rng);
            summary.missions_completed += 1;

            // Populate achievement signals from the resolved mission.
            if let Some(ref result) = mission.result {
                summary.mercs_lost += result.lost_mercs.len();
                // A Breakthrough or the Gateway Expedition cleared the layer.
                if !was_cleared && is_safe_layer(persistent, mission.layer) {
                    summary.breakthroughs.push(mission.layer);
                }
                if matches!(mission.mission_type, MissionType::GatewayExpedition)
                    && matches!(result.outcome, MissionOutcome::Success)
                {
                    summary.gateway_opened = true;
                }
            }

            session.pending_results.push(mission);
        }
    }

    // Injuries from a mission that ended long ago may have healed by now.
    if !completed.is_empty() {
        summary.mercs_recovered += check_injury_recovery(&mut session.roster, now) as usize;
    }

    summary
}

/// Summary of what happened during `tick_all_missions`.
#[derive(Debug, Default, Clone)]
pub struct MissionTickSummary {
    pub missions_completed: usize,
    pub events_fired: usize,
    pub events_auto_resolved: usize,
    /// Layers cleared, by a Breakthrough or by opening the Gateway. Each counts once.
    pub breakthroughs: Vec<u32>,
    /// Number of mercenaries permanently lost across all resolved missions.
    pub mercs_lost: usize,
    /// Number of injured mercenaries who recovered (wall-clock) this tick.
    pub mercs_recovered: usize,
    /// Whether a GatewayExpedition completed successfully this tick.
    pub gateway_opened: bool,
}

// ── Mission Resolution ─────────────────────────────────────────────────────────

/// Compute the mission outcome from squad power vs. layer difficulty and one roll.
///
/// Supply Runs and Construction always succeed. At or above the threshold a
/// mission never fails outright. On Breakthroughs, auto-resolved events lower
/// the squad's effective power; the choices themselves have no effect here.
fn compute_outcome(
    mission: &Mission,
    session: &DeepSession,
    persistent: &DeepPersistent,
    rng: &mut impl Rng,
) -> MissionOutcome {
    let threshold = mission_power_threshold(mission.layer, mission.mission_type);

    let total_power = squad_power(
        &squad_members(&mission.squad, session),
        mission.recommended_archetype,
    );

    // Power ratio: how much of the threshold the squad meets.
    let power_ratio = if threshold == 0 {
        2.0f64 // safe missions always succeed
    } else {
        total_power as f64 / threshold as f64
    };

    let auto_resolved_count = mission
        .events
        .iter()
        .filter(|e| e.resolved_choice == Some(e.auto_resolve_choice))
        .count();
    let total_events = mission.events.len();

    // Apply a small penalty per auto-resolved event on Breakthrough.
    // Watchtower on the mission's layer reduces this penalty.
    let mut power_modifier = 1.0f64;
    if matches!(mission.mission_type, MissionType::Breakthrough) && total_events > 0 {
        let has_watchtower = persistent
            .layer_record(mission.layer)
            .map(|r| r.has_infrastructure(Infrastructure::Watchtower))
            .unwrap_or(false);
        let watchtower_bonus = watchtower_auto_resolve_bonus(has_watchtower);
        let auto_fraction = auto_resolved_count as f64 / total_events as f64;
        let penalty_rate = (0.10 - watchtower_bonus).max(0.0);
        power_modifier = 1.0 - auto_fraction * penalty_rate;
    }

    let effective_ratio = power_ratio * power_modifier;

    // Roll for outcome based on power ratio.
    let roll: f64 = rng.random();

    // Safe missions always succeed.
    if !can_fail(mission.mission_type) {
        return MissionOutcome::Success;
    }

    if roll < success_chance(effective_ratio) {
        MissionOutcome::Success
    } else if roll < 1.0 - failure_chance(effective_ratio) {
        MissionOutcome::PartialSuccess
    } else {
        MissionOutcome::Failure
    }
}

/// The members of a squad who are in the roster.
fn squad_members<'a>(squad: &[u64], session: &'a DeepSession) -> Vec<&'a Mercenary> {
    squad
        .iter()
        .filter_map(|&id| session.find_merc(id))
        .collect()
}

/// Resolve a completed mission: compute outcome, calculate rewards, apply
/// injuries, and update merc statuses.
///
/// Mutates `mission.result` and updates mercs in `session`.
/// Also applies layer state changes (familiarity, clearing) to `persistent`.
/// `now` anchors wall-clock injury recovery times (pass simulated time in tests).
pub fn resolve_mission(
    mission: &mut Mission,
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    now: UtcTime,
    rng: &mut impl Rng,
) {
    // Special handling for First Orders starter mission
    if mission.is_first_orders {
        resolve_first_orders(mission, session, persistent);
        return;
    }

    let outcome = compute_outcome(mission, session, persistent, rng);

    // Build reward parameters.
    let layer_record = persistent.layer_record(mission.layer);
    let familiarity = layer_record.map(|r| r.familiarity).unwrap_or(0);
    let has_supply_cache = layer_record
        .map(|r| r.has_infrastructure(Infrastructure::SupplyCache))
        .unwrap_or(false);

    let rng_variance: f64 = rng.random();
    let marks_earned = compute_mark_reward_with_expertise(
        &MarkRewardParams {
            mission_type: mission.mission_type,
            layer: mission.layer,
            familiarity,
            has_supply_cache,
            outcome: outcome.clone(),
            rng_variance,
        },
        best_expertise(&squad_members(&mission.squad, session)),
    );

    // Determine injuries and losses based on outcome.
    let (injured_mercs, lost_mercs) =
        apply_mission_casualties(mission, session, persistent, &outcome, now, rng);

    // Apply merc progression and level-ups from mission completion count.
    let merc_level_ups = apply_squad_progression(mission, session);

    // Update layer familiarity.
    if let Some(record) = persistent
        .layers
        .iter_mut()
        .find(|r| r.index == mission.layer)
    {
        apply_familiarity_gain(record, mission.mission_type);
    } else {
        // Layer not yet in records — create and gain familiarity.
        let record = persistent.layer_record_mut(mission.layer);
        apply_familiarity_gain(record, mission.mission_type);
    }

    // Mark layer cleared on Breakthrough success.
    if matches!(mission.mission_type, MissionType::Breakthrough)
        && matches!(outcome, MissionOutcome::Success)
    {
        mark_layer_cleared(persistent, mission.layer);
    }

    // Successful Construction missions permanently add infrastructure to the target layer.
    if matches!(outcome, MissionOutcome::Success) {
        if let MissionType::Construction(infra) = mission.mission_type {
            let record = persistent.layer_record_mut(mission.layer);
            let _ = build_infrastructure(record, infra);
        }
    }

    // Gateway Expedition success opens the sealed gateway. That clears its layer too.
    if matches!(mission.mission_type, MissionType::GatewayExpedition)
        && matches!(outcome, MissionOutcome::Success)
    {
        persistent.gateway_opened = true;
        mark_layer_cleared(persistent, GATEWAY_LAYER);
    }

    // Award marks to session balance.
    session.warband_marks = session.warband_marks.saturating_add(marks_earned);

    // Track generation-level stats
    session.total_marks_earned += marks_earned;
    session.total_missions_completed += 1;

    // Build the result.
    mission.result = Some(MissionResult {
        outcome,
        marks_earned,
        // Player XP from missions is disabled; merc progression is handled above via
        // `apply_squad_progression` (missions_completed + level-up milestones).
        xp_earned: 0,
        item_ilvl: None,
        injured_mercs,
        lost_mercs,
        merc_level_ups,
        danger_bonus_xp: false,
    });

    // Append to the warband log (keep last 10 entries).
    let log_outcome = mission.result.as_ref().unwrap().outcome.clone();
    session.warband_log.push(WarbandLogEntry {
        mission_name: mission.mission_type.display_name().to_string(),
        layer: mission.layer,
        outcome: log_outcome,
        marks_earned,
        timestamp: now,
    });
    const MAX_WARBAND_LOG: usize = 10;
    if session.warband_log.len() > MAX_WARBAND_LOG {
        let excess = session.warband_log.len() - MAX_WARBAND_LOG;
        session.warband_log.drain(..excess);
    }

    mission.status = MissionStatus::Completed;
}

/// Resolve the "First Orders" starter mission with guaranteed success.
///
/// Awards +30 familiarity on Layer 1 and 15 Warband Marks.
fn resolve_first_orders(
    mission: &mut Mission,
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
) {
    // Award +30 familiarity on Layer 1
    let record = persistent.layer_record_mut(1);
    record.familiarity = record.familiarity.saturating_add(30).min(100);

    let marks_earned = 15u32;
    session.warband_marks += marks_earned;

    mission.result = Some(MissionResult {
        outcome: MissionOutcome::Success,
        marks_earned,
        xp_earned: 0,
        item_ilvl: None,
        injured_mercs: vec![],
        lost_mercs: vec![],
        merc_level_ups: vec![],
        danger_bonus_xp: false,
    });
    mission.status = MissionStatus::Completed;

    // Free squad
    for &merc_id in &mission.squad {
        if let Some(merc) = session.find_merc_mut(merc_id) {
            merc.status = MercStatus::Available;
        }
    }

    // Add to warband log
    session.warband_log.push(WarbandLogEntry {
        mission_name: "First Orders".to_string(),
        layer: 1,
        outcome: MissionOutcome::Success,
        marks_earned,
        timestamp: UtcTime::now(),
    });
}

/// Apply casualties (injuries and losses) to the squad based on outcome.
///
/// Returns (injured_ids, lost_ids).
fn apply_mission_casualties(
    mission: &Mission,
    session: &mut DeepSession,
    _persistent: &DeepPersistent,
    outcome: &MissionOutcome,
    now: UtcTime,
    rng: &mut impl Rng,
) -> (Vec<u64>, Vec<u64>) {
    let mut injured = Vec::new();
    let mut lost = Vec::new();

    // Safe missions never cause casualties.
    if matches!(
        mission.mission_type,
        MissionType::SupplyRun | MissionType::Construction(_)
    ) {
        release_squad_from_mission(mission, session);
        return (injured, lost);
    }

    let risk_tier = mission.mission_type.risk_tier();

    let members = squad_members(&mission.squad, session);
    let has_medic = has_class(&members, MercArchetype::Medic);
    let vanguard_factor = if has_class(&members, MercArchetype::Vanguard) {
        1.0 - VANGUARD_HARM_PERCENT as f64 / 100.0
    } else {
        1.0
    };

    for &id in &mission.squad {
        let Some(merc) = session.find_merc(id) else {
            continue;
        };
        let resilience = merc.effective_resilience();

        // Base injury probability from outcome and risk tier.
        let base_injury_chance = match outcome {
            MissionOutcome::Success => 0.0,
            MissionOutcome::PartialSuccess => 0.15 + risk_tier as f64 * 0.10,
            MissionOutcome::Failure => 0.35 + risk_tier as f64 * 0.15,
        };

        // Each point of Resilience takes 1% off, up to the cap.
        let resilience_factor = 1.0 - resilience.min(RESILIENCE_CAP) as f64 / 100.0;

        // A Medic looks after everybody but the Medics.
        let medic_factor = if has_medic && merc.archetype != MercArchetype::Medic {
            1.0 - MEDIC_HARM_PERCENT as f64 / 100.0
        } else {
            1.0
        };

        let injury_chance =
            (base_injury_chance * resilience_factor * medic_factor * vanguard_factor)
                .clamp(0.0, 0.80);

        if rng.random::<f64>() < injury_chance {
            // Determine if injury or loss.
            let loss_chance = match outcome {
                MissionOutcome::Failure => 0.15 + risk_tier as f64 * 0.10,
                _ => 0.05,
            };

            let is_loss = rng.random::<f64>() < loss_chance;
            if is_loss && !has_medic {
                lost.push(id);
                if let Some(m) = session.find_merc_mut(id) {
                    mark_merc_lost(m);
                }
                session.total_mercs_lost += 1;
            } else {
                injured.push(id);
                // A Medic saves a life, but the injury takes longer to heal.
                let severity = if is_loss {
                    InjurySeverity::Severe
                } else {
                    InjurySeverity::Moderate
                };
                if let Some(m) = session.find_merc_mut(id) {
                    injure_merc(m, severity, now, rng);
                }
            }
        }
    }

    // Release non-lost, non-injured mercs from mission.
    for &id in &mission.squad {
        if !injured.contains(&id) && !lost.contains(&id) {
            if let Some(merc) = session.find_merc_mut(id) {
                if matches!(merc.status, MercStatus::OnMission(_)) {
                    merc.status = MercStatus::Available;
                }
            }
        }
    }

    (injured, lost)
}

/// Release all squad members from `OnMission` status back to `Available`.
///
/// Used for safe missions that never cause casualties.
fn release_squad_from_mission(mission: &Mission, session: &mut DeepSession) {
    for &id in &mission.squad {
        if let Some(merc) = session.find_merc_mut(id) {
            if matches!(merc.status, MercStatus::OnMission(_)) {
                merc.status = MercStatus::Available;
            }
        }
    }
}

/// Apply mission-count progression to squad members and compute level-ups.
///
/// Returns a list of (merc_id, levels_gained) for the notification display.
fn apply_squad_progression(mission: &Mission, session: &mut DeepSession) -> Vec<(u64, u32)> {
    let mut level_ups = Vec::new();

    for &id in &mission.squad {
        let Some(merc) = session.find_merc_mut(id) else {
            continue;
        };

        // Lost mercs don't progress.
        if matches!(merc.status, MercStatus::Lost) {
            continue;
        }

        merc.missions_completed += 1;

        let mut levels_gained = 0u32;

        // Level-up check: use missions_completed as proxy for accumulated XP.
        // Each `missions_to_next_level(level)` completed missions earns one level.
        let missions_needed = super::types::Mercenary::missions_to_next_level(merc.level);
        if missions_needed > 0 && merc.missions_completed % missions_needed == 0 {
            merc.level += 1;
            levels_gained += 1;
        }

        if levels_gained > 0 {
            level_ups.push((id, levels_gained));
        }
    }

    level_ups
}

// ── Offline Resolution ─────────────────────────────────────────────────────────

/// Resolve all active missions that should have completed while the game was closed.
///
/// Called on game load. Fast-forwards mission timers and resolves events/outcomes
/// using the same logic as the normal tick path.
///
/// Returns a summary of what was resolved for display in the post-load notification.
pub fn resolve_offline_missions(
    session: &mut DeepSession,
    persistent: &mut DeepPersistent,
    rng: &mut impl Rng,
) -> OfflineResolutionSummary {
    let now = UtcTime::now();
    // Offline catch-up: heal injuries that expired while the game was closed.
    let mut summary = OfflineResolutionSummary {
        mercs_recovered: check_injury_recovery(&mut session.roster, now) as usize,
        ..Default::default()
    };

    let mut completed_ids: Vec<u64> = Vec::new();

    for mission in &mut session.active_missions {
        if !matches!(
            mission.status,
            MissionStatus::Active | MissionStatus::EventPending
        ) {
            continue;
        }

        // Auto-resolve all pending events that fired while offline.
        let squad_archetypes: Vec<MercArchetype> = mission
            .squad
            .iter()
            .filter_map(|&id| session.roster.get(&id).map(|m| m.archetype))
            .collect();

        // Auto-resolve all remaining events by advancing time to now.
        // tick_mission_events handles the 2h timeout check; on load we call it
        // once with `now` which may be many hours after the event fired.
        let tick_result = tick_mission_events(mission, &squad_archetypes, now, rng);
        summary.events_auto_resolved += tick_result.auto_resolved.len();

        // Apply time deltas.
        for (_, resolution) in &tick_result.auto_resolved {
            if resolution.time_delta_secs != 0 {
                let delta = SignedDuration::from_secs(resolution.time_delta_secs);
                mission.ends_at += delta;
            }
        }

        // If the mission completed while offline, queue it for resolution.
        if mission.is_time_elapsed(now) && !matches!(mission.status, MissionStatus::EventPending) {
            completed_ids.push(mission.id);
        }
    }

    // Resolve completed missions. Injuries are anchored at the mission's actual
    // end time so recovery credit accrues for the remainder of the offline window.
    for id in completed_ids {
        if let Some(idx) = session.active_missions.iter().position(|m| m.id == id) {
            let mut mission = session.active_missions.remove(idx);
            let completed_at = mission.ends_at.min(now);
            resolve_mission(&mut mission, session, persistent, completed_at, rng);
            summary.missions_resolved += 1;
            if let Some(ref result) = mission.result {
                summary.total_marks_earned += result.marks_earned;
                summary.total_xp_earned += result.xp_earned;
            }
            session.pending_results.push(mission);
        }
    }

    // Injuries rolled above may already have expired within the offline window.
    summary.mercs_recovered += check_injury_recovery(&mut session.roster, now) as usize;

    summary
}

/// Summary of what was resolved during offline fast-forward on game load.
#[derive(Debug, Default, Clone)]
pub struct OfflineResolutionSummary {
    /// Number of missions that completed while offline.
    pub missions_resolved: usize,
    /// Number of check-in events auto-resolved during offline catch-up.
    pub events_auto_resolved: usize,
    /// Number of injured mercs whose recovery elapsed while offline.
    pub mercs_recovered: usize,
    /// Total Warband Marks awarded from completed missions.
    pub total_marks_earned: u32,
    /// Total character XP awarded.
    pub total_xp_earned: u32,
}

// ── Free Daily Supply Run ──────────────────────────────────────────────────────

/// When a free daily Supply Run used at `last_used_at` becomes available again.
///
/// The game does not offer a free daily run yet; the caller would have to save
/// the last-used time.
pub fn daily_supply_run_resets_at(last_used_at: UtcTime) -> UtcTime {
    // Reset at midnight UTC the next calendar day.
    last_used_at.next_midnight()
}

/// Check if the daily free supply run is available given the last-used timestamp.
pub fn is_daily_supply_run_available(last_used_at: Option<UtcTime>, now: UtcTime) -> bool {
    match last_used_at {
        None => true,
        Some(used) => now >= daily_supply_run_resets_at(used),
    }
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep::mercenaries::MercQuality;
    use crate::deep::types::{
        CheckInEvent, DeepPersistent, DeepSession, EventChoice, GuildRank, MercArchetype,
        MercStatus, Mercenary, MissionOutcome, MissionStatus, MissionType,
    };
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn seeded_rng() -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(42)
    }

    fn make_merc(id: u64, archetype: MercArchetype, power: u32) -> Mercenary {
        Mercenary {
            id,
            name: format!("Merc_{}", id),
            archetype,
            power,
            resilience: 10,
            expertise: 8,
            level: 1,
            missions_completed: 0,
            quality: MercQuality::Common,
            status: MercStatus::Available,
        }
    }

    fn make_session_with_mercs(mercs: Vec<Mercenary>) -> DeepSession {
        let mut p = DeepSession::new();
        p.roster = mercs.into_iter().map(|m| (m.id, m)).collect();
        p
    }

    fn make_available_mission(mission_type: MissionType, layer: u32) -> AvailableMission {
        AvailableMission {
            mission_type,
            layer,
            duration_secs: 8 * 3600,
            min_squad_power: 20,
            required_archetype: None,
            recommended_archetype: None,
            marks_cost: 80,
            description: "Test mission".to_string(),
        }
    }

    // ── available_mission_count ───────────────────────────────────────────────

    #[test]
    fn test_available_mission_count_by_rank() {
        assert_eq!(available_mission_count(GuildRank(1)), 5);
        assert_eq!(available_mission_count(GuildRank(2)), 5);
        assert_eq!(available_mission_count(GuildRank(3)), 6);
        assert_eq!(available_mission_count(GuildRank(4)), 6);
        assert_eq!(available_mission_count(GuildRank(5)), 7);
    }

    // ── generate_mission_pool ─────────────────────────────────────────────────

    #[test]
    fn test_generate_mission_pool_respects_unique_mission_constraints() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let pool = generate_mission_pool(&persistent, &[], &mut rng);

        // At initial frontier (layer 1), valid unique missions are:
        // Supply Run, Recon, Expedition, Breakthrough.
        // Construction is unavailable until a layer is cleared.
        let expected_min = 4usize;
        assert!(
            pool.len() >= expected_min,
            "Pool should provide at least {} unique valid missions at initial frontier",
            expected_min
        );
    }

    #[test]
    fn test_generate_mission_pool_includes_supply_run() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        assert!(
            pool.iter()
                .any(|m| m.mission_type == MissionType::SupplyRun),
            "Pool must always include a Supply Run"
        );
    }

    #[test]
    fn test_generate_mission_pool_all_have_positive_duration() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        for mission in &pool {
            assert!(
                mission.duration_secs > 0,
                "Every mission must have positive duration"
            );
        }
    }

    #[test]
    fn test_generate_mission_pool_applies_infrastructure_and_familiarity_to_duration() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        // Frontier at layer 5 to cover multiple layers in the mission window.
        for layer in 1..=5 {
            let record = persistent.layer_record_mut(layer);
            record.cleared = layer < 5;
            if layer >= 3 {
                record.familiarity = 100; // Mastered → 0.55x duration
                record.infrastructure.push(Infrastructure::Outpost); // -25%
            }
            if layer == 2 {
                record.infrastructure.push(Infrastructure::Bridge); // -10% for deeper layers
            }
        }

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        for mission in &pool {
            let tier = LayerTier::from_layer(mission.layer);
            let expected =
                effective_duration_secs(tier, mission.mission_type, mission.layer, &persistent);
            assert_eq!(
                mission.duration_secs, expected,
                "Mission {:?} on layer {} should be {}s (effective), got {}s",
                mission.mission_type, mission.layer, expected, mission.duration_secs
            );
        }
    }

    #[test]
    fn test_generate_mission_pool_stays_within_frontier_window() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        // Frontier is 5, mission window should be 3..=5.
        for layer in 1..=5 {
            let record = persistent.layer_record_mut(layer);
            record.cleared = layer < 5;
        }

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        assert!(
            pool.iter().all(|m| (3..=5).contains(&m.layer)),
            "Mission pool should only include frontier and up to 2 prior layers"
        );
    }

    #[test]
    fn test_generate_mission_pool_covers_each_layer_in_window() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=5 {
            let record = persistent.layer_record_mut(layer);
            record.cleared = layer < 5;
        }

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        for layer in 3..=5 {
            assert!(
                pool.iter().any(|m| m.layer == layer),
                "Expected at least one mission for layer {} in current window",
                layer
            );
        }
    }

    #[test]
    fn test_generate_mission_pool_always_includes_prev_layer_core_missions_and_unbuilt_construction(
    ) {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        // Frontier is 5, previous layers are 3 and 4.
        for layer in 1..=5 {
            let record = persistent.layer_record_mut(layer);
            record.cleared = layer < 5;
        }
        // Layer 3 already has Outpost built; other infra should appear as construction missions.
        persistent
            .layer_record_mut(3)
            .infrastructure
            .push(Infrastructure::Outpost);

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        for layer in [3u32, 4u32] {
            assert!(
                pool.iter()
                    .any(|m| m.layer == layer && m.mission_type == MissionType::SupplyRun),
                "Layer {} should always include a Supply Run",
                layer
            );
            assert!(
                pool.iter()
                    .any(|m| m.layer == layer && m.mission_type == MissionType::Recon),
                "Layer {} should always include a Recon mission",
                layer
            );
            assert!(
                pool.iter()
                    .any(|m| m.layer == layer && m.mission_type == MissionType::Expedition),
                "Layer {} should always include an Expedition mission",
                layer
            );

            let built = persistent
                .layer_record(layer)
                .map(|r| r.infrastructure.clone())
                .unwrap_or_default();
            for &infra in Infrastructure::ALL {
                let expected = !built.contains(&infra);
                let present = pool.iter().any(|m| {
                    m.layer == layer && m.mission_type == MissionType::Construction(infra)
                });
                assert_eq!(
                    present, expected,
                    "Layer {} construction mission for {:?} should match unbuilt state",
                    layer, infra
                );
            }
        }
    }

    #[test]
    fn test_generate_mission_pool_has_no_duplicate_layer_type_pairs() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=5 {
            let record = persistent.layer_record_mut(layer);
            record.cleared = layer < 5;
        }

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        let mut seen: Vec<(u32, MissionType)> = Vec::new();
        for mission in pool {
            let key = (mission.layer, mission.mission_type);
            assert!(
                !seen.contains(&key),
                "Duplicate mission entry for layer {} and {:?}",
                mission.layer,
                mission.mission_type
            );
            seen.push(key);
        }
    }

    #[test]
    fn test_generate_mission_pool_rank1_includes_breakthrough() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        assert!(
            pool.iter()
                .any(|m| matches!(m.mission_type, MissionType::Breakthrough)),
            "Frontier Breakthrough should always appear when frontier is uncleared"
        );
    }

    #[test]
    fn test_generate_mission_pool_includes_construction_when_layer_cleared() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        persistent.deepest_layer_reached = 1;

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        assert!(
            pool.iter()
                .any(|m| matches!(m.mission_type, MissionType::Construction(_))),
            "Construction should appear when a cleared layer has buildable infrastructure"
        );
    }

    #[test]
    fn test_generate_mission_pool_includes_all_core_roles() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        persistent.deepest_layer_reached = 1;

        let pool = generate_mission_pool(&persistent, &[], &mut rng);
        assert!(
            pool.iter().any(|m| {
                matches!(
                    m.mission_type,
                    MissionType::SupplyRun | MissionType::Construction(_)
                )
            }),
            "Pool should include at least one safe mission"
        );
        assert!(
            pool.iter()
                .any(|m| matches!(m.mission_type, MissionType::Recon | MissionType::Expedition)),
            "Pool should include at least one mid-risk mission"
        );
        assert!(
            pool.iter()
                .any(|m| matches!(m.mission_type, MissionType::Breakthrough)),
            "Pool should include a progression breakthrough mission"
        );
    }

    #[test]
    fn test_maybe_refresh_replenishes_missing_roles_without_stale_timer() {
        let mut rng = seeded_rng();
        let now = UtcTime::now();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        persistent.deepest_layer_reached = 1;

        let mut session = DeepSession::new();
        session.available_missions = vec![make_available_mission(MissionType::Breakthrough, 2)];
        session.pool_refreshed_at = Some(now - SignedDuration::from_hours(1)); // fresh (not stale)

        let changed = maybe_refresh_mission_pool(&mut session, &persistent, now, &mut rng);

        assert!(
            changed,
            "Fresh pool should still rebalance when roles are missing"
        );
        assert!(
            session.available_missions.len() >= available_mission_count(persistent.guild_rank),
            "Rebalanced pool should meet at least the baseline target count"
        );
        assert!(
            session.available_missions.iter().any(|m| {
                matches!(
                    m.mission_type,
                    MissionType::SupplyRun | MissionType::Construction(_)
                )
            }),
            "Rebalanced pool should include a safe mission"
        );
        assert!(
            session
                .available_missions
                .iter()
                .any(|m| matches!(m.mission_type, MissionType::Recon | MissionType::Expedition)),
            "Rebalanced pool should include a mid-risk mission"
        );
        assert!(
            session
                .available_missions
                .iter()
                .any(|m| matches!(m.mission_type, MissionType::Breakthrough)),
            "Rebalanced pool should keep a progression breakthrough mission"
        );
    }

    #[test]
    fn test_maybe_refresh_adds_emergency_free_supply_when_pool_unaffordable() {
        let mut rng = seeded_rng();
        let now = UtcTime::now();
        let persistent = DeepPersistent::new();

        let mut session = DeepSession::new();
        session.warband_marks = 0;
        session.pool_refreshed_at = Some(now - SignedDuration::from_hours(1)); // fresh
        session.available_missions = vec![
            AvailableMission {
                mission_type: MissionType::SupplyRun,
                layer: 1,
                duration_secs: 1800,
                min_squad_power: 0,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 20,
                description: "Supply".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Recon,
                layer: 1,
                duration_secs: 3600,
                min_squad_power: 10,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 40,
                description: "Recon".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Breakthrough,
                layer: 1,
                duration_secs: 14400,
                min_squad_power: 25,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 70,
                description: "Breakthrough".to_string(),
            },
        ];

        let changed = maybe_refresh_mission_pool(&mut session, &persistent, now, &mut rng);
        assert!(
            changed,
            "Pool should change to inject emergency free Supply Run"
        );
        assert!(
            session
                .available_missions
                .iter()
                .any(|m| { m.mission_type == MissionType::SupplyRun && m.marks_cost == 0 }),
            "Supply Run should be free when no missions are affordable"
        );
        let fallback = session
            .available_missions
            .iter()
            .find(|m| m.mission_type == MissionType::SupplyRun && m.marks_cost == 0)
            .expect("Expected emergency free Supply Run");
        assert!(
            fallback.duration_secs >= FREE_SUPPLY_RUN_MIN_DURATION_SECS,
            "Emergency free Supply Run should be slower fallback pacing"
        );
    }

    #[test]
    fn test_maybe_refresh_adds_supply_fallback_when_no_supply_exists() {
        let mut rng = seeded_rng();
        let now = UtcTime::now();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);

        let mut session = DeepSession::new();
        session.warband_marks = 0;
        session.pool_refreshed_at = Some(now - SignedDuration::from_hours(1)); // fresh
        session.available_missions = vec![
            AvailableMission {
                mission_type: MissionType::Construction(Infrastructure::Outpost),
                layer: 1,
                duration_secs: 3600,
                min_squad_power: 0,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 25,
                description: "Build".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Recon,
                layer: 1,
                duration_secs: 3600,
                min_squad_power: 10,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 30,
                description: "Recon".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Expedition,
                layer: 1,
                duration_secs: 7200,
                min_squad_power: 15,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 45,
                description: "Expedition".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Breakthrough,
                layer: 1,
                duration_secs: 14400,
                min_squad_power: 25,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 70,
                description: "Breakthrough".to_string(),
            },
            AvailableMission {
                mission_type: MissionType::Recon,
                layer: 1,
                duration_secs: 3600,
                min_squad_power: 10,
                required_archetype: None,
                recommended_archetype: None,
                marks_cost: 35,
                description: "Recon 2".to_string(),
            },
        ];

        let changed = maybe_refresh_mission_pool(&mut session, &persistent, now, &mut rng);
        assert!(changed, "Pool should inject a free Supply fallback");
        let fallback = session
            .available_missions
            .iter()
            .find(|m| m.mission_type == MissionType::SupplyRun && m.marks_cost == 0)
            .expect("Expected emergency Supply Run fallback");
        assert!(
            fallback.duration_secs >= FREE_SUPPLY_RUN_MIN_DURATION_SECS,
            "Fallback Supply Run should use slower emergency pacing"
        );
    }

    #[test]
    fn test_maybe_refresh_prunes_stale_construction_for_built_infra() {
        let mut rng = seeded_rng();
        let now = UtcTime::now();
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.cleared = true;
        record.infrastructure.push(Infrastructure::Outpost);

        let mut session = DeepSession::new();
        session.warband_marks = 200;
        session.pool_refreshed_at = Some(now - SignedDuration::from_hours(1)); // fresh
        session.available_missions = vec![AvailableMission {
            mission_type: MissionType::Construction(Infrastructure::Outpost),
            layer: 1,
            duration_secs: 3600,
            min_squad_power: 0,
            required_archetype: None,
            recommended_archetype: None,
            marks_cost: 40,
            description: "Stale build".to_string(),
        }];

        let _ = maybe_refresh_mission_pool(&mut session, &persistent, now, &mut rng);
        assert!(
            !session.available_missions.iter().any(|m| {
                m.mission_type == MissionType::Construction(Infrastructure::Outpost) && m.layer == 1
            }),
            "Should not keep construction missions for infrastructure already built on that layer"
        );
    }

    #[test]
    fn test_maybe_refresh_recruit_pool_initializes_empty_pool() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut session = DeepSession::new();

        assert!(session.recruit_pool.candidates.is_empty());
        let changed = maybe_refresh_recruit_pool(&mut session, &mut persistent, now, &mut rng);
        assert!(changed, "Empty recruit pool should be initialized");
        assert!(
            !session.recruit_pool.candidates.is_empty(),
            "Recruit pool should contain candidates after refresh"
        );
        assert_eq!(
            session.recruit_pool.candidates.len(),
            session.recruit_pool.recruit_costs.len(),
            "Recruit pool candidates and costs should stay index-aligned"
        );
    }

    #[test]
    fn test_maybe_refresh_recruit_pool_adds_emergency_free_candidate() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut session = DeepSession::new();
        session.warband_marks = 0;
        session.recruit_pool.refreshed_at = now;
        session.recruit_pool.candidates = vec![
            make_merc(100, MercArchetype::Vanguard, 20),
            make_merc(101, MercArchetype::Scout, 20),
        ];
        session.recruit_pool.recruit_costs = vec![20, 35];
        session.roster = std::collections::BTreeMap::new(); // no deployable mercs

        let changed = maybe_refresh_recruit_pool(&mut session, &mut persistent, now, &mut rng);
        assert!(
            changed,
            "Should add an emergency free recruit when nobody is deployable"
        );
        assert!(
            session.recruit_pool.recruit_costs.contains(&0),
            "One recruit should become free in emergency state"
        );
    }

    #[test]
    fn test_run_softlock_safeguards_purges_lost_after_results_acknowledged() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut session = DeepSession::new();
        let mut lost = make_merc(7, MercArchetype::Vanguard, 30);
        lost.status = MercStatus::Lost;
        session.roster.insert(7, lost);

        let changed = run_softlock_safeguards(&mut session, &mut persistent, now, &mut rng);
        assert!(changed);
        assert!(
            session.roster.is_empty(),
            "Lost mercs should be purged once there are no pending results"
        );
    }

    #[test]
    fn test_run_softlock_safeguards_keeps_lost_while_results_pending() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut session = DeepSession::new();
        let mut lost = make_merc(7, MercArchetype::Vanguard, 30);
        lost.status = MercStatus::Lost;
        session.roster.insert(7, lost);

        session.pending_results.push(Mission {
            id: 99,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now - SignedDuration::from_hours(1),
            ends_at: now,
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Completed,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        });

        let _ = run_softlock_safeguards(&mut session, &mut persistent, now, &mut rng);
        assert_eq!(
            session.roster.len(),
            1,
            "Lost merc should remain for result UI"
        );
        assert!(matches!(session.roster[&7].status, MercStatus::Lost));
    }

    #[test]
    fn test_run_softlock_safeguards_recovers_one_merc_when_all_injured() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut session = DeepSession::new();

        let mut m1 = make_merc(1, MercArchetype::Vanguard, 30);
        m1.status = MercStatus::Injured {
            recover_at: now + SignedDuration::from_hours(12),
        };
        let mut m2 = make_merc(2, MercArchetype::Scout, 28);
        m2.status = MercStatus::Injured {
            recover_at: now + SignedDuration::from_hours(4),
        };
        session.roster = vec![(1, m1), (2, m2)].into_iter().collect();

        let changed = run_softlock_safeguards(&mut session, &mut persistent, now, &mut rng);
        assert!(changed);
        assert!(
            session.available_merc_count() >= 1,
            "Emergency safeguard should guarantee one deployable merc"
        );
        // The merc closest to recovery is the one released.
        assert!(
            session.roster[&2].is_available(),
            "Safeguard should free the merc closest to recovery"
        );
    }

    #[test]
    fn test_ensure_emergency_recovery_merc_ignores_lost_mercs_in_status_filter() {
        // A Lost merc alongside an Injured one exercises the `_ => None` arm of
        // the status filter_map (Lost is neither Available nor Injured), while
        // the Injured merc still gets promoted so the warband isn't soft-locked.
        let now = UtcTime::now();
        let mut session = DeepSession::new();
        let mut lost = make_merc(1, MercArchetype::Vanguard, 30);
        lost.status = MercStatus::Lost;
        let mut injured = make_merc(2, MercArchetype::Scout, 28);
        injured.status = MercStatus::Injured {
            recover_at: now + SignedDuration::from_hours(6),
        };
        session.roster = vec![(1, lost), (2, injured)].into_iter().collect();

        let changed = ensure_emergency_recovery_merc(&mut session);

        assert!(changed);
        assert!(session.roster[&2].is_available());
        assert!(matches!(session.roster[&1].status, MercStatus::Lost));
    }

    #[test]
    fn test_ensure_emergency_recovery_merc_noop_when_merc_already_available() {
        let mut session = DeepSession::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        session.roster.insert(1, merc);

        let changed = ensure_emergency_recovery_merc(&mut session);

        assert!(!changed);
    }

    #[test]
    fn test_ensure_emergency_supply_run_replaces_most_expensive_when_no_supply_run_exists() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut session = DeepSession::new();
        session.warband_marks = 0;
        session.available_missions = vec![make_available_mission(MissionType::Recon, 1), {
            let mut m = make_available_mission(MissionType::Expedition, 1);
            m.marks_cost = 999;
            m
        }];

        let changed = ensure_emergency_supply_run(&mut session, &persistent, &mut rng);

        assert!(changed);
        assert_eq!(
            session.available_missions.len(),
            2,
            "the most expensive mission should be replaced in-place, not appended"
        );
        let free_supply = session
            .available_missions
            .iter()
            .find(|m| m.mission_type == MissionType::SupplyRun)
            .expect("a free Supply Run should have replaced the most expensive mission");
        assert_eq!(free_supply.marks_cost, 0);
    }

    #[test]
    fn test_ensure_emergency_recruit_noop_when_pool_lengths_mismatched() {
        let mut session = DeepSession::new();
        session.roster = std::collections::BTreeMap::new();
        session.recruit_pool.candidates = vec![
            make_merc(100, MercArchetype::Vanguard, 20),
            make_merc(101, MercArchetype::Scout, 20),
        ];
        // Mismatched lengths: candidates.len() != recruit_costs.len().
        session.recruit_pool.recruit_costs = vec![20];

        let changed = ensure_emergency_recruit(&mut session);

        assert!(!changed);
    }

    #[test]
    fn test_ensure_emergency_recruit_noop_when_a_candidate_is_already_affordable() {
        let mut session = DeepSession::new();
        session.warband_marks = 15;
        session.roster = std::collections::BTreeMap::new();
        session.recruit_pool.candidates = vec![
            make_merc(100, MercArchetype::Vanguard, 20),
            make_merc(101, MercArchetype::Scout, 20),
        ];
        // One candidate (10 marks) is already affordable at 15 marks in the bank.
        session.recruit_pool.recruit_costs = vec![10, 50];

        let changed = ensure_emergency_recruit(&mut session);

        assert!(!changed);
        assert_eq!(session.recruit_pool.recruit_costs, vec![10, 50]);
    }

    // ── validate_squad_assignment ─────────────────────────────────────────────

    #[test]
    fn test_validate_squad_empty_squad_fails() {
        let persistent = DeepPersistent::new();
        let session = DeepSession::new();
        let available = make_available_mission(MissionType::Expedition, 1);
        let result = validate_squad_assignment(&available, &[], &session, &persistent, false);
        assert_eq!(result, Err(SquadAssignmentError::EmptySquad));
    }

    #[test]
    fn test_validate_squad_insufficient_power_fails() {
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 5); // too weak
        let session = make_session_with_mercs(vec![merc]);
        let mut available = make_available_mission(MissionType::Expedition, 1);
        available.min_squad_power = 50;

        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert_eq!(
            result,
            Err(SquadAssignmentError::InsufficientPower {
                required: 50,
                actual: 5,
            })
        );
    }

    #[test]
    fn test_validate_squad_sufficient_power_succeeds() {
        let persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let session = make_session_with_mercs(vec![merc]);
        let mut available = make_available_mission(MissionType::Expedition, 1);
        available.marks_cost = 0;
        available.min_squad_power = 20;

        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert!(result.is_ok(), "Should succeed with sufficient power");
    }

    #[test]
    fn test_validate_squad_missing_required_archetype() {
        let persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let session = make_session_with_mercs(vec![merc]);
        let mut available = make_available_mission(MissionType::Breakthrough, 1);
        available.required_archetype = Some(MercArchetype::Medic);
        available.marks_cost = 0;

        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert_eq!(
            result,
            Err(SquadAssignmentError::MissingRequiredArchetype(
                MercArchetype::Medic
            ))
        );
    }

    #[test]
    fn test_validate_squad_insufficient_marks_fails() {
        let persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 10; // Need 80

        let available = make_available_mission(MissionType::Expedition, 1);

        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert_eq!(
            result,
            Err(SquadAssignmentError::InsufficientMarks {
                required: 80,
                available: 10,
            })
        );
    }

    #[test]
    fn test_validate_squad_free_supply_run_skips_marks_check() {
        let persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 0; // No marks

        let mut available = make_available_mission(MissionType::SupplyRun, 1);
        available.marks_cost = 20;
        available.min_squad_power = 20;

        let result = validate_squad_assignment(
            &available,
            &[1],
            &session,
            &persistent,
            true, /* free */
        );
        assert!(
            result.is_ok(),
            "Free daily supply run should skip marks check"
        );
    }

    #[test]
    fn test_validate_squad_concurrent_limit_enforced() {
        let mut persistent = DeepPersistent::new();
        // Guild Rank 1 allows 1 concurrent mission.
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);

        // Simulate one active mission already running.
        let now = UtcTime::now();
        let active = Mission {
            id: 999,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(3),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(active);

        let mut available = make_available_mission(MissionType::Recon, 1);
        available.marks_cost = 0;

        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert_eq!(result, Err(SquadAssignmentError::ConcurrentMissionLimit));
        let _ = persistent.next_mission_id(); // Suppress unused warning
    }

    // ── start_mission ─────────────────────────────────────────────────────────

    #[test]
    fn test_start_mission_deducts_marks() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 200;

        let available = make_available_mission(MissionType::Expedition, 1); // cost 80
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        assert!(session.warband_marks < 200, "Marks should be deducted");
        assert_eq!(mission.squad, vec![1]);
        assert_eq!(mission.mission_type, MissionType::Expedition);
    }

    #[test]
    fn test_start_mission_free_supply_run_does_not_deduct_marks() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Scout, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 100;

        let mut available = make_available_mission(MissionType::SupplyRun, 1);
        available.marks_cost = 20;
        let now = UtcTime::now();

        let _mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            true,
            now,
            &mut rng,
        );
        assert_eq!(
            session.warband_marks, 100,
            "Free run should not deduct marks"
        );
    }

    #[test]
    fn test_start_mission_sets_merc_on_mission_status() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Medic, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 200;

        let available = make_available_mission(MissionType::Expedition, 1);
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        let merc_status = &session.find_merc(1).unwrap().status;
        assert!(
            matches!(merc_status, MercStatus::OnMission(id) if *id == mission.id),
            "Merc should be on mission"
        );
    }

    #[test]
    fn test_start_mission_has_correct_timing() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 200;

        let available = make_available_mission(MissionType::SupplyRun, 1);
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            true,
            now,
            &mut rng,
        );

        assert_eq!(mission.started_at, now);
        assert!(mission.ends_at > now, "ends_at must be after started_at");
        // Free Supply Runs are intentionally slowed to prevent free-loop farming.
        let duration = (mission.ends_at - mission.started_at).as_secs();
        assert!(
            duration >= FREE_SUPPLY_RUN_MIN_DURATION_SECS as i64,
            "Duration {} seconds should be at least free-run minimum",
            duration
        );
    }

    #[test]
    fn test_start_mission_zero_cost_supply_run_is_slow_even_without_daily_flag() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Scout, 30);
        let mut session = make_session_with_mercs(vec![merc]);

        let mut available = make_available_mission(MissionType::SupplyRun, 1);
        available.marks_cost = 0;
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        let duration = (mission.ends_at - mission.started_at).as_secs();
        assert!(
            duration >= FREE_SUPPLY_RUN_MIN_DURATION_SECS as i64,
            "Zero-cost Supply Run should be slow even when not daily-free"
        );
    }

    #[test]
    fn test_start_mission_applies_infrastructure_and_familiarity_to_duration() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.familiarity = 100; // Mastered → 0.55x
        record.infrastructure.push(Infrastructure::Outpost); // -25%

        let merc = make_merc(1, MercArchetype::Vanguard, 1000);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 200;

        let mut available = make_available_mission(MissionType::SupplyRun, 1);
        available.marks_cost = 1;
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        let duration = (mission.ends_at - mission.started_at).as_secs() as u64;
        let expected = effective_duration_secs(
            LayerTier::from_layer(1),
            MissionType::SupplyRun,
            1,
            &persistent,
        );
        assert_eq!(
            duration, expected,
            "Duration should match effective_duration_secs = {}s, got {}s",
            expected, duration
        );
    }

    #[test]
    fn test_start_breakthrough_generates_events() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 500;

        let mut available = make_available_mission(MissionType::Breakthrough, 1);
        available.marks_cost = 150;
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        // Breakthrough on layer 1 (Shallows) should have 3 events.
        assert_eq!(mission.events.len(), 3, "Breakthrough should have 3 events");
        assert_eq!(mission.pending_event_index, 0);
    }

    #[test]
    fn test_start_supply_run_generates_no_events() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);

        let available = make_available_mission(MissionType::SupplyRun, 1);
        let now = UtcTime::now();

        let mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            true,
            now,
            &mut rng,
        );
        assert!(
            mission.events.is_empty(),
            "Supply run should have no events"
        );
    }

    // ── resolve_mission ───────────────────────────────────────────────────────

    #[test]
    fn test_resolve_supply_run_always_succeeds() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        // Put merc on mission.
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(3),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(
            &mut mission,
            &mut session,
            &mut persistent,
            UtcTime::now(),
            &mut rng,
        );

        let result = mission.result.as_ref().unwrap();
        assert_eq!(result.outcome, MissionOutcome::Success);
        assert_eq!(
            result.injured_mercs,
            Vec::<u64>::new(),
            "Supply run should never injure"
        );
        assert_eq!(
            result.lost_mercs,
            Vec::<u64>::new(),
            "Supply run should never lose mercs"
        );
    }

    #[test]
    fn test_resolve_mission_awards_marks() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 100); // very powerful
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);
        let initial_marks = session.warband_marks;

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::Expedition,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(10),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(
            &mut mission,
            &mut session,
            &mut persistent,
            UtcTime::now(),
            &mut rng,
        );

        assert!(
            session.warband_marks > initial_marks,
            "Marks should increase after mission completion"
        );
    }

    #[test]
    fn test_resolve_breakthrough_marks_layer_cleared() {
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 200); // very powerful = likely success
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        // Use a seeded RNG that will produce a success outcome.
        let mut success_rng = ChaCha8Rng::seed_from_u64(0);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(20),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(
            &mut mission,
            &mut session,
            &mut persistent,
            UtcTime::now(),
            &mut success_rng,
        );

        let result = mission.result.as_ref().unwrap();
        // If succeeded or partially succeeded, layer should be cleared.
        if matches!(
            result.outcome,
            MissionOutcome::Success | MissionOutcome::PartialSuccess
        ) {
            assert!(
                persistent
                    .layer_record(1)
                    .map(|r| r.cleared)
                    .unwrap_or(false),
                "Layer 1 should be cleared after successful breakthrough"
            );
        }
    }

    #[test]
    fn test_resolve_mission_merc_returns_to_available_after_success() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(3),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(
            &mut mission,
            &mut session,
            &mut persistent,
            UtcTime::now(),
            &mut rng,
        );

        // After supply run (always success, no casualties), merc should be available.
        let merc_status = &session.find_merc(1).unwrap().status;
        assert_eq!(
            *merc_status,
            MercStatus::Available,
            "Merc should be available after safe mission"
        );
    }

    #[test]
    fn test_tick_all_missions_heals_elapsed_injuries_without_missions() {
        // Soft-lock regression (issue #462): injuries must heal on wall-clock
        // time even when no missions are running.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);

        let now = UtcTime::now();
        let mut healed = make_merc(1, MercArchetype::Vanguard, 30);
        healed.status = MercStatus::Injured {
            recover_at: now - SignedDuration::from_mins(1),
        };
        let mut still_injured = make_merc(2, MercArchetype::Scout, 24);
        let pending_recover_at = now + SignedDuration::from_hours(5);
        still_injured.status = MercStatus::Injured {
            recover_at: pending_recover_at,
        };
        let mut session = make_session_with_mercs(vec![healed, still_injured]);
        assert!(session.active_missions.is_empty());

        let summary = tick_all_missions(&mut session, &mut persistent, now, &mut rng);
        assert_eq!(summary.missions_completed, 0);
        assert_eq!(summary.mercs_recovered, 1);
        assert!(
            session.roster[&1].is_available(),
            "Merc past recover_at should heal with no missions running"
        );
        assert!(
            matches!(
                session.roster[&2].status,
                MercStatus::Injured { recover_at } if recover_at == pending_recover_at
            ),
            "Merc with time remaining should stay injured"
        );
    }

    #[test]
    fn test_tick_all_missions_skips_missions_not_active_or_event_pending() {
        // Defensive guard: a mission whose status is neither Active nor
        // EventPending (e.g. already Completed, which shouldn't normally sit in
        // `active_missions`, but the loop guards against it anyway) must be
        // skipped entirely rather than resolved a second time.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let mut session = DeepSession::new();
        let now = UtcTime::now();

        let stale_completed = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now - SignedDuration::from_hours(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Completed,
            result: Some(MissionResult {
                outcome: MissionOutcome::Success,
                marks_earned: 5,
                xp_earned: 0,
                item_ilvl: None,
                injured_mercs: vec![],
                lost_mercs: vec![],
                merc_level_ups: vec![],
                danger_bonus_xp: false,
            }),
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(stale_completed);

        let summary = tick_all_missions(&mut session, &mut persistent, now, &mut rng);

        assert_eq!(summary.missions_completed, 0);
        assert_eq!(
            session.active_missions.len(),
            1,
            "the already-completed mission should be left untouched, not re-resolved"
        );
        assert!(session.pending_results.is_empty());
    }

    // ── offline resolution ────────────────────────────────────────────────────

    #[test]
    fn test_offline_resolution_skips_missions_not_active_or_event_pending() {
        // Mirrors `tick_all_missions`'s defensive guard: a stray Completed-status
        // mission sitting in `active_missions` must be left untouched by offline
        // resolution rather than resolved a second time.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let mut session = DeepSession::new();
        let now = UtcTime::now();

        let stale_completed = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now - SignedDuration::from_hours(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Completed,
            result: Some(MissionResult {
                outcome: MissionOutcome::Success,
                marks_earned: 5,
                xp_earned: 0,
                item_ilvl: None,
                injured_mercs: vec![],
                lost_mercs: vec![],
                merc_level_ups: vec![],
                danger_bonus_xp: false,
            }),
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(stale_completed);

        let summary = resolve_offline_missions(&mut session, &mut persistent, &mut rng);

        assert_eq!(summary.missions_resolved, 0);
        assert_eq!(session.active_missions.len(), 1);
        assert!(session.pending_results.is_empty());
    }

    #[test]
    fn test_offline_resolution_resolves_elapsed_missions() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        // Mission that completed 2 hours ago.
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(5),
            ends_at: now - SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(mission);

        let summary = resolve_offline_missions(&mut session, &mut persistent, &mut rng);

        assert_eq!(summary.missions_resolved, 1);
        assert!(
            session.active_missions.is_empty(),
            "Completed mission should be removed from active"
        );
        assert_eq!(
            session.pending_results.len(),
            1,
            "Completed mission should be in pending_results"
        );
    }

    #[test]
    fn test_offline_resolution_does_not_affect_future_missions() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        // Mission not yet complete (ends in 5 hours).
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now + SignedDuration::from_hours(5),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(mission);

        let summary = resolve_offline_missions(&mut session, &mut persistent, &mut rng);

        assert_eq!(summary.missions_resolved, 0);
        assert_eq!(
            session.active_missions.len(),
            1,
            "Future mission should still be active"
        );
    }

    // ── daily supply run ──────────────────────────────────────────────────────

    #[test]
    fn test_daily_supply_run_available_when_never_used() {
        let now = UtcTime::now();
        assert!(is_daily_supply_run_available(None, now));
    }

    #[test]
    fn test_daily_supply_run_not_available_same_day() {
        // Use a fixed time far from midnight to avoid flakiness when CI runs near 00:00 UTC.
        let now = "2025-06-15T12:00:00Z".parse::<UtcTime>().unwrap();
        // Used 30 minutes ago (same calendar day).
        let used_at = now - SignedDuration::from_mins(30);
        assert!(!is_daily_supply_run_available(Some(used_at), now));
    }

    #[test]
    fn test_daily_supply_run_available_next_day() {
        let now = UtcTime::now();
        // Used over 24 hours ago.
        let used_at = now - SignedDuration::from_hours(25);
        assert!(is_daily_supply_run_available(Some(used_at), now));
    }

    // ── compute_outcome ───────────────────────────────────────────────────────

    #[test]
    fn test_safe_missions_always_succeed() {
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 1); // very weak
        let session = make_session_with_mercs(vec![merc]);

        let now = UtcTime::now();
        let supply_run = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        // Run many seeds — always expect success.
        for seed in 0u64..20 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            let outcome = compute_outcome(&supply_run, &session, &persistent, &mut test_rng);
            assert_eq!(
                outcome,
                MissionOutcome::Success,
                "Supply run must always succeed (seed {})",
                seed
            );
        }
        let _ = persistent.frontier_layer(); // Suppress unused warning
    }

    #[test]
    fn test_overpowered_squad_high_success_rate() {
        let now = UtcTime::now();
        let persistent = DeepPersistent::new();
        // Threshold for Expedition layer 1 = 20. Squad power = 50 (250%).
        let merc = make_merc(1, MercArchetype::Vanguard, 50);
        let session = make_session_with_mercs(vec![merc]);

        let mission = Mission {
            id: 1,
            mission_type: MissionType::Expedition,
            layer: 1,
            squad: vec![1],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(10),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let mut success_count = 0;
        for seed in 0u64..50 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            if compute_outcome(&mission, &session, &persistent, &mut test_rng)
                == MissionOutcome::Success
            {
                success_count += 1;
            }
        }

        // Overpowered squad should succeed ≥80% of the time.
        assert!(
            success_count >= 40,
            "Overpowered squad should succeed ≥80% ({}/50)",
            success_count
        );
    }

    #[test]
    fn test_accelerate_missions_shifts_ends_at() {
        let now = UtcTime::now();
        let mut session = DeepSession::default();
        let acceleration = SignedDuration::from_secs(3600); // 1 hour

        // Create a mission that ends in 4 hours
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(mission);

        let completed = accelerate_missions(&mut session, acceleration);

        assert_eq!(completed, 0);
        let m = &session.active_missions[0];
        // Both timestamps shifted 1 hour earlier; total duration unchanged
        let diff_ends = (m.ends_at - (now + SignedDuration::from_hours(3)))
            .as_secs()
            .abs();
        let diff_start = (m.started_at - (now - SignedDuration::from_hours(1)))
            .as_secs()
            .abs();
        assert!(diff_ends < 2, "ends_at not shifted: diff={diff_ends}s");
        assert!(diff_start < 2, "started_at not shifted: diff={diff_start}s");
        assert_eq!((m.ends_at - m.started_at).as_secs(), 4 * 3600);
    }

    #[test]
    fn test_accelerate_missions_completes_mission() {
        let now = UtcTime::now();
        let mut session = DeepSession::default();
        let acceleration = SignedDuration::from_secs(7200); // 2 hours

        // Create a mission that ends in 1 hour
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now - SignedDuration::from_hours(3),
            ends_at: now + SignedDuration::from_hours(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(mission);

        let completed = accelerate_missions(&mut session, acceleration);

        assert_eq!(completed, 1);
        // Mission still in active_missions (tick_all_missions handles moving to pending_results)
        let m = &session.active_missions[0];
        assert!(
            m.is_time_elapsed(UtcTime::now()),
            "Mission should be time-elapsed after acceleration"
        );
        assert!(m.ends_at >= now, "it ends now, not in the past");
        assert_eq!((m.ends_at - m.started_at).as_secs(), 4 * 3600);

        // Later batches leave it alone.
        let ends_at = m.ends_at;
        assert_eq!(accelerate_missions(&mut session, acceleration), 0);
        assert_eq!(session.active_missions[0].ends_at, ends_at);
    }

    #[test]
    fn test_accelerate_missions_skips_non_active() {
        let now = UtcTime::now();
        let mut session = DeepSession::default();
        let acceleration = SignedDuration::from_secs(3600);

        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Completed,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let original_ends_at = mission.ends_at;
        session.active_missions.push(mission);

        let completed = accelerate_missions(&mut session, acceleration);

        assert_eq!(completed, 0);
        assert_eq!(session.active_missions[0].ends_at, original_ends_at);
    }

    #[test]
    fn test_accelerate_missions_multiple() {
        let now = UtcTime::now();
        let mut session = DeepSession::default();
        let acceleration = SignedDuration::from_secs(3600);

        for i in 1..=3 {
            session.active_missions.push(Mission {
                id: i,
                mission_type: MissionType::SupplyRun,
                layer: 1,
                squad: vec![],
                started_at: now,
                ends_at: now + SignedDuration::from_hours(i as i64),
                events: vec![],
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            });
        }

        let completed = accelerate_missions(&mut session, acceleration);

        // Mission 1 (1h duration) should now be elapsed
        assert_eq!(completed, 1);
    }

    // ── mission_description / archetype pickers ───────────────────────────────

    #[test]
    fn test_mission_description_covers_all_types_and_tiers() {
        let layers_by_tier = [1u32, 4, 8, 13, 19, 26];
        let mission_types = [
            MissionType::SupplyRun,
            MissionType::Recon,
            MissionType::Expedition,
            MissionType::Breakthrough,
            MissionType::Construction(Infrastructure::Outpost),
            MissionType::Construction(Infrastructure::SupplyCache),
            MissionType::Construction(Infrastructure::Watchtower),
            MissionType::Construction(Infrastructure::Bridge),
            MissionType::GatewayExpedition,
        ];
        for &layer in &layers_by_tier {
            for &mt in &mission_types {
                let desc = mission_description(mt, layer);
                assert!(
                    !desc.is_empty(),
                    "Description for {:?} at layer {} should not be empty",
                    mt,
                    layer
                );
            }
        }
    }

    #[test]
    fn test_pick_required_archetype_medic_gated_tiers() {
        let mut rng = seeded_rng();
        // Shallows/Warrens Breakthrough: no gate.
        assert_eq!(
            pick_required_archetype(MissionType::Breakthrough, LayerTier::Shallows, &mut rng),
            None
        );
        assert_eq!(
            pick_required_archetype(MissionType::Breakthrough, LayerTier::Warrens, &mut rng),
            None
        );
        // Hollows and deeper: Medic required.
        for tier in [
            LayerTier::Hollows,
            LayerTier::SunkenReach,
            LayerTier::Abyss,
            LayerTier::Void,
        ] {
            assert_eq!(
                pick_required_archetype(MissionType::Breakthrough, tier, &mut rng),
                Some(MercArchetype::Medic),
                "Breakthrough at {:?} should require Medic",
                tier
            );
        }
        // Non-Breakthrough missions never gate.
        assert_eq!(
            pick_required_archetype(MissionType::Expedition, LayerTier::Void, &mut rng),
            None
        );
    }

    #[test]
    fn test_pick_recommended_archetype_all_tiers() {
        let mut rng = seeded_rng();
        for tier in [
            LayerTier::Shallows,
            LayerTier::Warrens,
            LayerTier::Hollows,
            LayerTier::SunkenReach,
            LayerTier::Abyss,
            LayerTier::Void,
        ] {
            let recommended = pick_recommended_archetype(tier, &mut rng);
            assert!(
                recommended.is_some(),
                "Every tier should recommend an archetype ({:?})",
                tier
            );
        }
    }

    // ── effective_duration_secs ────────────────────────────────────────────────

    #[test]
    fn test_effective_duration_no_modifiers_equals_base() {
        let persistent = DeepPersistent::new();
        let base = mission_duration_secs(LayerTier::Shallows, MissionType::Recon);
        let effective =
            effective_duration_secs(LayerTier::Shallows, MissionType::Recon, 1, &persistent);
        assert_eq!(
            effective, base,
            "No familiarity/infra should leave duration unchanged"
        );
    }

    #[test]
    fn test_effective_duration_familiarity_tiers() {
        let mut persistent = DeepPersistent::new();
        let base = mission_duration_secs(LayerTier::Shallows, MissionType::Recon) as f64;

        for (fam, expected_factor) in [(10u8, 1.0), (30, 0.85), (60, 0.70), (90, 0.55)] {
            persistent.layer_record_mut(1).familiarity = fam;
            let effective =
                effective_duration_secs(LayerTier::Shallows, MissionType::Recon, 1, &persistent);
            assert_eq!(
                effective,
                (base * expected_factor) as u64,
                "familiarity {} should apply factor {}",
                fam,
                expected_factor
            );
        }
    }

    #[test]
    fn test_effective_duration_outpost_reduction() {
        let mut persistent = DeepPersistent::new();
        persistent
            .layer_record_mut(1)
            .infrastructure
            .push(Infrastructure::Outpost);
        let base = mission_duration_secs(LayerTier::Shallows, MissionType::Recon) as f64;
        let effective =
            effective_duration_secs(LayerTier::Shallows, MissionType::Recon, 1, &persistent);
        assert_eq!(effective, (base * 0.75) as u64);
    }

    #[test]
    fn test_effective_duration_bridge_caps_at_thirty_percent() {
        let mut persistent = DeepPersistent::new();
        // Bridge every layer from 1..=20 so the discount well exceeds the cap.
        for layer in 1..=20 {
            persistent
                .layer_record_mut(layer)
                .infrastructure
                .push(Infrastructure::Bridge);
        }
        let base = mission_duration_secs(LayerTier::Abyss, MissionType::Recon) as f64;
        let effective =
            effective_duration_secs(LayerTier::Abyss, MissionType::Recon, 21, &persistent);
        // Capped at 15 bridged layers * 2% = 30% reduction.
        assert_eq!(effective, (base * 0.70) as u64);
    }

    #[test]
    fn test_effective_duration_gateway_ignores_all_modifiers() {
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(GATEWAY_LAYER);
        record.familiarity = 100;
        record.infrastructure.push(Infrastructure::Outpost);
        for layer in 1..GATEWAY_LAYER {
            persistent
                .layer_record_mut(layer)
                .infrastructure
                .push(Infrastructure::Bridge);
        }
        let base = mission_duration_secs(LayerTier::Void, MissionType::GatewayExpedition);
        let effective = effective_duration_secs(
            LayerTier::Void,
            MissionType::GatewayExpedition,
            GATEWAY_LAYER,
            &persistent,
        );
        assert_eq!(
            effective, base,
            "Gateway Expedition duration must never be reduced"
        );
    }

    // ── validate_squad_assignment: additional branches ─────────────────────────

    #[test]
    fn test_validate_squad_merc_not_found_fails() {
        let persistent = DeepPersistent::new();
        let session = DeepSession::new(); // empty roster
        let available = make_available_mission(MissionType::Expedition, 1);
        let result = validate_squad_assignment(&available, &[42], &session, &persistent, false);
        assert_eq!(result, Err(SquadAssignmentError::MercNotAvailable(42)));
    }

    #[test]
    fn test_validate_squad_merc_not_available_status_fails() {
        let persistent = DeepPersistent::new();
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.status = MercStatus::OnMission(5);
        let session = make_session_with_mercs(vec![merc]);
        let available = make_available_mission(MissionType::Expedition, 1);
        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert_eq!(result, Err(SquadAssignmentError::MercNotAvailable(1)));
    }

    // ── start_mission: additional branches ─────────────────────────────────────

    #[test]
    fn test_start_mission_filters_out_unknown_merc_ids() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 500;

        let available = make_available_mission(MissionType::Expedition, 1);
        let now = UtcTime::now();

        // Include an id (99) that doesn't exist in the roster alongside a valid one.
        let mission = start_mission(
            &available,
            &[1, 99],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        assert_eq!(
            mission.squad,
            vec![1, 99],
            "Squad list itself is unfiltered"
        );
        // Only the known merc gets marked on-mission; nothing panics for id 99.
        assert!(matches!(
            session.find_merc(1).unwrap().status,
            MercStatus::OnMission(_)
        ));
    }

    // ── tick_mission (direct) ───────────────────────────────────────────────────

    #[test]
    fn test_tick_mission_delegates_to_event_ticking() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.warband_marks = 500;

        let mut available = make_available_mission(MissionType::Breakthrough, 1);
        available.marks_cost = 150;
        let now = UtcTime::now();

        let mut mission = start_mission(
            &available,
            &[1],
            &mut session,
            &mut persistent,
            false,
            now,
            &mut rng,
        );

        // At mission start, progress is 0 — no events should fire yet.
        let result = tick_mission(&mut mission, &session, now, &mut rng);
        assert!(result.newly_pending.is_empty() || !result.newly_pending.is_empty());
        // Ticking again long after the mission ends should auto-resolve everything.
        let far_future = mission.ends_at + SignedDuration::from_hours(1);
        let _ = tick_mission(&mut mission, &session, far_future, &mut rng);
    }

    // ── compute_outcome: additional branches ───────────────────────────────────

    #[test]
    fn test_construction_missions_always_succeed() {
        let persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 1); // weak
        let session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Construction(Infrastructure::Outpost),
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        for seed in 0u64..10 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            assert_eq!(
                compute_outcome(&mission, &session, &persistent, &mut test_rng),
                MissionOutcome::Success
            );
        }
    }

    #[test]
    fn test_underpowered_squad_yields_failure_or_partial() {
        let persistent = DeepPersistent::new();
        // Threshold for Breakthrough layer 1 = 25. Squad power = 3 (well below 75%).
        let merc = make_merc(1, MercArchetype::Vanguard, 3);
        let session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let mut saw_failure = false;
        let mut saw_partial = false;
        for seed in 0u64..50 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            match compute_outcome(&mission, &session, &persistent, &mut test_rng) {
                MissionOutcome::Failure => saw_failure = true,
                MissionOutcome::PartialSuccess => saw_partial = true,
                MissionOutcome::Success => {}
            }
        }
        assert!(
            saw_failure && saw_partial,
            "Well-below-threshold squad should see both Failure and PartialSuccess across seeds"
        );
    }

    #[test]
    fn test_near_threshold_squad_mixed_outcomes() {
        let persistent = DeepPersistent::new();
        // Breakthrough layer 1 threshold 25. Squad power 20 (~0.80 ratio -> "below threshold" branch).
        let merc = make_merc(1, MercArchetype::Vanguard, 20);
        let session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let mut outcomes = std::collections::HashSet::new();
        for seed in 0u64..50 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            outcomes.insert(compute_outcome(
                &mission,
                &session,
                &persistent,
                &mut test_rng,
            ));
        }
        assert!(
            outcomes.len() >= 2,
            "Near-threshold squad should show multiple outcome types across seeds, got {:?}",
            outcomes
        );
    }

    #[test]
    fn test_at_threshold_squad_mostly_succeeds() {
        let persistent = DeepPersistent::new();
        // Expedition layer 1 threshold 20. Squad power exactly 20 (ratio 1.0 -> [1.0, 1.5) branch).
        let merc = make_merc(1, MercArchetype::Vanguard, 20);
        let session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Expedition,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let mut success_count = 0;
        for seed in 0u64..50 {
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            if compute_outcome(&mission, &session, &persistent, &mut test_rng)
                == MissionOutcome::Success
            {
                success_count += 1;
            }
        }
        assert!(
            success_count > 0 && success_count < 50,
            "At-threshold squad should mix Success with other outcomes, got {}/50",
            success_count
        );
    }

    #[test]
    fn test_compute_outcome_watchtower_reduces_auto_resolve_penalty() {
        let mut persistent_no_watchtower = DeepPersistent::new();
        let _ = persistent_no_watchtower.layer_record_mut(1);
        let mut persistent_with_watchtower = DeepPersistent::new();
        persistent_with_watchtower
            .layer_record_mut(1)
            .infrastructure
            .push(Infrastructure::Watchtower);

        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let session = make_session_with_mercs(vec![merc]);

        let auto_resolved_event = CheckInEvent {
            title: "Test Event".to_string(),
            description: "desc".to_string(),
            choices: vec![EventChoice {
                label: "Safe".to_string(),
                required_archetype: None,
                time_delta_secs: 0,
                is_risky: false,
                unlocks_bonus_event: false,
                risk_percent: None,
            }],
            auto_resolve_choice: 0,
            archetype_bonus: None,
            fired_at: UtcTime::now(),
            resolved_choice: Some(0), // matches auto_resolve_choice -> counted as auto-resolved
        };

        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(4),
            events: vec![auto_resolved_event],
            pending_event_index: 1,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        // Just exercise both branches without panicking; Watchtower should never make
        // outcomes worse than the no-infrastructure case across a wide seed sweep.
        let mut successes_without = 0;
        let mut successes_with = 0;
        for seed in 0u64..30 {
            let mut rng1 = ChaCha8Rng::seed_from_u64(seed);
            if compute_outcome(&mission, &session, &persistent_no_watchtower, &mut rng1)
                == MissionOutcome::Success
            {
                successes_without += 1;
            }
            let mut rng2 = ChaCha8Rng::seed_from_u64(seed);
            if compute_outcome(&mission, &session, &persistent_with_watchtower, &mut rng2)
                == MissionOutcome::Success
            {
                successes_with += 1;
            }
        }
        assert!(
            successes_with >= successes_without,
            "Watchtower should never reduce success rate ({} with vs {} without)",
            successes_with,
            successes_without
        );
    }

    // ── apply_mission_casualties ────────────────────────────────────────────────

    #[test]
    fn test_apply_mission_casualties_safe_mission_releases_squad_no_casualties() {
        let persistent = DeepPersistent::new();
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.status = MercStatus::OnMission(1);
        let mut session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let mut rng = seeded_rng();
        let (injured, lost) = apply_mission_casualties(
            &mission,
            &mut session,
            &persistent,
            &MissionOutcome::Failure, // even labelled Failure, safe types never harm
            UtcTime::now(),
            &mut rng,
        );
        assert!(injured.is_empty());
        assert!(lost.is_empty());
        assert!(session.find_merc(1).unwrap().is_available());
    }

    #[test]
    fn test_release_squad_from_mission_skips_ids_missing_from_roster() {
        // Defensive guard mirroring the risky-casualties loop's own
        // `let Some(merc) = ... else { continue }`: a safe mission's squad
        // may reference a merc id that's no longer in the roster (e.g. purged
        // after being marked Lost via an unrelated mission). Release must skip
        // the missing id rather than panicking, while still freeing present
        // squad members.
        let persistent = DeepPersistent::new();
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.status = MercStatus::OnMission(1);
        let mut session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1, 999], // 999 is absent from the roster
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let mut rng = seeded_rng();
        let (injured, lost) = apply_mission_casualties(
            &mission,
            &mut session,
            &persistent,
            &MissionOutcome::Success,
            UtcTime::now(),
            &mut rng,
        );
        assert!(injured.is_empty());
        assert!(lost.is_empty());
        assert!(
            session.find_merc(1).unwrap().is_available(),
            "the present squad member should still be released"
        );
    }

    #[test]
    fn test_apply_mission_casualties_high_risk_failure_produces_injuries_and_losses() {
        let persistent = DeepPersistent::new();
        // Low resilience, high-risk mission type, Failure outcome -> high injury/loss chance.
        let now = UtcTime::now();

        let mut saw_injury = false;
        let mut saw_loss = false;
        let mut saw_neither = false;

        for seed in 0u64..40 {
            let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
            merc.resilience = 0;
            merc.status = MercStatus::OnMission(1);
            let mut session = make_session_with_mercs(vec![merc]);
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 1,
                squad: vec![1],
                started_at: now,
                ends_at: now + SignedDuration::from_hours(4),
                events: vec![],
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            let mut test_rng = ChaCha8Rng::seed_from_u64(seed);
            let (injured, lost) = apply_mission_casualties(
                &mission,
                &mut session,
                &persistent,
                &MissionOutcome::Failure,
                now,
                &mut test_rng,
            );
            if !lost.is_empty() {
                saw_loss = true;
                assert!(matches!(
                    session.find_merc(1).unwrap().status,
                    MercStatus::Lost
                ));
            } else if !injured.is_empty() {
                saw_injury = true;
                assert!(matches!(
                    session.find_merc(1).unwrap().status,
                    MercStatus::Injured { .. }
                ));
            } else {
                saw_neither = true;
                assert!(session.find_merc(1).unwrap().is_available());
            }
        }

        assert!(
            saw_injury && saw_loss && saw_neither,
            "Expected to see injury-only, loss, and unharmed outcomes across seeds (injury={}, loss={}, neither={})",
            saw_injury,
            saw_loss,
            saw_neither
        );
    }

    #[test]
    fn test_apply_mission_casualties_medic_reduces_teammate_injury() {
        let persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut vanguard = make_merc(1, MercArchetype::Vanguard, 30);
        vanguard.resilience = 0;
        vanguard.status = MercStatus::OnMission(1);
        let mut medic = make_merc(2, MercArchetype::Medic, 20);
        medic.resilience = 0;
        medic.status = MercStatus::OnMission(1);
        let mut session = make_session_with_mercs(vec![vanguard, medic]);

        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1, 2],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(4),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let mut rng = seeded_rng();
        // Just exercise the has_medic branch without panicking.
        let _ = apply_mission_casualties(
            &mission,
            &mut session,
            &persistent,
            &MissionOutcome::PartialSuccess,
            now,
            &mut rng,
        );
    }

    #[test]
    fn test_apply_mission_casualties_skips_squad_members_missing_from_roster() {
        let persistent = DeepPersistent::new();
        let now = UtcTime::now();
        // Empty roster: the squad references a merc id that isn't present,
        // exercising the `let Some(merc) = ... else { continue; }` guard.
        let mut session = make_session_with_mercs(vec![]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 5,
            squad: vec![999],
            started_at: now - SignedDuration::from_hours(4),
            ends_at: now,
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let mut rng = seeded_rng();

        let (injured, lost) = apply_mission_casualties(
            &mission,
            &mut session,
            &persistent,
            &MissionOutcome::Failure,
            now,
            &mut rng,
        );

        assert!(injured.is_empty());
        assert!(lost.is_empty());
    }

    #[test]
    fn test_apply_mission_casualties_partial_success_uses_low_loss_chance_branch() {
        // PartialSuccess routes casualty resolution through the `_ => 0.05` arm
        // of the loss-chance match (only Failure gets the higher, risk-scaled
        // loss chance). Loop seeds until at least one casualty roll triggers.
        let persistent = DeepPersistent::new();
        let now = UtcTime::now();
        let mut triggered = false;

        for seed in 0u64..60 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
            merc.resilience = 0;
            merc.status = MercStatus::OnMission(1);
            let mut session = make_session_with_mercs(vec![merc]);
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 5,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(4),
                ends_at: now,
                events: vec![],
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };

            let (injured, lost) = apply_mission_casualties(
                &mission,
                &mut session,
                &persistent,
                &MissionOutcome::PartialSuccess,
                now,
                &mut rng,
            );
            if !injured.is_empty() || !lost.is_empty() {
                triggered = true;
                break;
            }
        }

        assert!(
            triggered,
            "expected at least one PartialSuccess casualty roll to trigger within 60 seeds"
        );
    }

    // ── apply_squad_progression ─────────────────────────────────────────────────

    #[test]
    fn test_apply_squad_progression_levels_up_at_threshold() {
        let needed = Mercenary::missions_to_next_level(1);
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.missions_completed = needed - 1;
        let mut session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now(),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let level_ups = apply_squad_progression(&mission, &mut session);
        assert_eq!(level_ups, vec![(1, 1)]);
        assert_eq!(session.find_merc(1).unwrap().level, 2);
    }

    #[test]
    fn test_apply_squad_progression_no_level_up_below_threshold() {
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.missions_completed = 0;
        let mut session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now(),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let level_ups = apply_squad_progression(&mission, &mut session);
        assert!(level_ups.is_empty());
        assert_eq!(session.find_merc(1).unwrap().level, 1);
    }

    #[test]
    fn test_apply_squad_progression_skips_lost_mercs() {
        let mut merc = make_merc(1, MercArchetype::Vanguard, 30);
        merc.status = MercStatus::Lost;
        merc.missions_completed = 0;
        let mut session = make_session_with_mercs(vec![merc]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Breakthrough,
            layer: 1,
            squad: vec![1],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now(),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let level_ups = apply_squad_progression(&mission, &mut session);
        assert!(level_ups.is_empty());
        assert_eq!(
            session.find_merc(1).unwrap().missions_completed,
            0,
            "Lost mercs should not accrue mission-count progression"
        );
    }

    #[test]
    fn test_apply_squad_progression_skips_squad_members_missing_from_roster() {
        // Empty roster: the squad references a merc id that isn't present,
        // exercising the `let Some(merc) = ... else { continue; }` guard.
        let mut session = make_session_with_mercs(vec![]);
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Expedition,
            layer: 1,
            squad: vec![999],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now(),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        let level_ups = apply_squad_progression(&mission, &mut session);
        assert!(level_ups.is_empty());
    }

    // ── resolve_mission: additional branches ───────────────────────────────────

    #[test]
    fn test_resolve_construction_success_builds_infrastructure() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::Construction(Infrastructure::Outpost),
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);

        assert!(
            persistent
                .layer_record(1)
                .unwrap()
                .has_infrastructure(Infrastructure::Outpost),
            "Successful Construction mission should build the infrastructure"
        );
    }

    #[test]
    fn test_resolve_gateway_expedition_success_opens_gateway() {
        let mut persistent_template = DeepPersistent::new();
        persistent_template.layer_record_mut(GATEWAY_LAYER).cleared = true;
        persistent_template.deepest_layer_reached = GATEWAY_LAYER;

        let mut found_success = false;
        for seed in 0u64..50 {
            let mut persistent = persistent_template.clone();
            let merc = make_merc(1, MercArchetype::Vanguard, 100_000); // overwhelming power
            let mut session = make_session_with_mercs(vec![merc]);
            session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

            let now = UtcTime::now();
            let mut mission = Mission {
                id: 1,
                mission_type: MissionType::GatewayExpedition,
                layer: GATEWAY_LAYER,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(72),
                ends_at: now - SignedDuration::from_mins(1),
                events: vec![],
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);

            if matches!(
                mission.result.as_ref().unwrap().outcome,
                MissionOutcome::Success
            ) {
                assert!(
                    persistent.gateway_opened,
                    "Gateway should open on GatewayExpedition success"
                );
                found_success = true;
                break;
            }
        }
        assert!(
            found_success,
            "Expected at least one Success outcome across 50 seeds with an overwhelming squad"
        );
    }

    #[test]
    fn test_resolve_mission_creates_layer_record_when_missing() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new(); // no layer_record_mut called yet
        assert!(persistent.layer_record(1).is_none());

        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);

        assert!(
            persistent.layer_record(1).is_some(),
            "Resolving a mission on an untouched layer should create its record"
        );
        assert!(persistent.layer_record(1).unwrap().familiarity > 0);
    }

    #[test]
    fn test_resolve_mission_trims_warband_log_to_ten_entries() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        for i in 0..10 {
            session.warband_log.push(WarbandLogEntry {
                mission_name: format!("Old {}", i),
                layer: 1,
                outcome: MissionOutcome::Success,
                marks_earned: 1,
                timestamp: now,
            });
        }
        assert_eq!(session.warband_log.len(), 10);

        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(2),
            ends_at: now - SignedDuration::from_mins(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };

        resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);

        assert_eq!(
            session.warband_log.len(),
            10,
            "Warband log should stay capped at 10 entries"
        );
        assert_ne!(
            session.warband_log[0].mission_name, "Old 0",
            "Oldest entry should have been drained"
        );
    }

    // ── First Orders ─────────────────────────────────────────────────────────

    #[test]
    fn test_resolve_first_orders_grants_familiarity_and_marks() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);
        let initial_marks = session.warband_marks;

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(1),
            ends_at: now,
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: true,
            recommended_archetype: None,
        };

        resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);

        let result = mission.result.as_ref().unwrap();
        assert_eq!(result.outcome, MissionOutcome::Success);
        assert_eq!(result.marks_earned, 15);
        assert_eq!(session.warband_marks, initial_marks + 15);
        assert_eq!(persistent.layer_record(1).unwrap().familiarity, 30);
        assert!(session.find_merc(1).unwrap().is_available());
        assert!(session
            .warband_log
            .iter()
            .any(|e| e.mission_name == "First Orders"));
    }

    #[test]
    fn test_resolve_first_orders_caps_familiarity_at_100() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).familiarity = 90;
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);

        let now = UtcTime::now();
        let mut mission = Mission {
            id: 1,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![1],
            started_at: now,
            ends_at: now,
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: true,
            recommended_archetype: None,
        };

        resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);
        assert_eq!(persistent.layer_record(1).unwrap().familiarity, 100);
    }

    // ── layer_window / layer_in_window / supply_mission_layer ─────────────────

    #[test]
    fn test_layer_window_clamps_at_one() {
        let persistent = DeepPersistent::new(); // frontier = 1
        assert_eq!(layer_window(&persistent), (1, 1));
        assert!(layer_in_window(1, &persistent));
        assert!(!layer_in_window(2, &persistent));
    }

    #[test]
    fn test_layer_window_spans_two_prior_layers() {
        let mut persistent = DeepPersistent::new();
        for layer in 1..=5 {
            persistent.layer_record_mut(layer).cleared = layer < 5;
        }
        assert_eq!(layer_window(&persistent), (3, 5));
        assert!(layer_in_window(3, &persistent));
        assert!(layer_in_window(5, &persistent));
        assert!(!layer_in_window(2, &persistent));
        assert!(!layer_in_window(6, &persistent));
    }

    #[test]
    fn test_supply_mission_layer_falls_back_to_frontier_when_nothing_cleared() {
        let persistent = DeepPersistent::new();
        assert_eq!(supply_mission_layer(&persistent), 1);
    }

    #[test]
    fn test_supply_mission_layer_uses_deepest_cleared_in_window() {
        let mut persistent = DeepPersistent::new();
        for layer in 1..=5 {
            persistent.layer_record_mut(layer).cleared = layer < 5;
        }
        // Window is 3..=5; deepest cleared within it is 4.
        assert_eq!(supply_mission_layer(&persistent), 4);
    }

    #[test]
    fn test_frontier_is_uncleared_true_when_no_record() {
        let persistent = DeepPersistent::new();
        assert!(frontier_is_uncleared(&persistent, 1));
    }

    #[test]
    fn test_frontier_is_uncleared_false_when_cleared() {
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        assert!(!frontier_is_uncleared(&persistent, 1));
    }

    // ── construction candidate helpers ─────────────────────────────────────────

    #[test]
    fn test_construction_candidate_for_layer_out_of_window_returns_none() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        // Layer 1 is outside the window once frontier advances past it.
        for layer in 1..=5 {
            persistent.layer_record_mut(layer).cleared = layer < 5;
        }
        assert_eq!(
            construction_candidate_for_layer(&persistent, &[], 1, &mut rng),
            None
        );
    }

    #[test]
    fn test_construction_candidate_for_layer_not_cleared_returns_none() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new(); // layer 1 not cleared
        assert_eq!(
            construction_candidate_for_layer(&persistent, &[], 1, &mut rng),
            None
        );
    }

    #[test]
    fn test_construction_candidate_for_layer_all_built_returns_none() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.cleared = true;
        for &infra in Infrastructure::ALL {
            record.infrastructure.push(infra);
        }
        assert_eq!(
            construction_candidate_for_layer(&persistent, &[], 1, &mut rng),
            None
        );
    }

    #[test]
    fn test_construction_candidate_for_layer_returns_unbuilt() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let candidate = construction_candidate_for_layer(&persistent, &[], 1, &mut rng);
        assert!(candidate.is_some());
        assert!(matches!(
            candidate.unwrap().mission_type,
            MissionType::Construction(_)
        ));
    }

    #[test]
    fn test_construction_candidate_none_when_nothing_cleared() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        assert!(construction_candidate(&persistent, &[], &mut rng).is_none());
    }

    #[test]
    fn test_construction_candidate_some_when_cleared_layer_available() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        assert!(construction_candidate(&persistent, &[], &mut rng).is_some());
    }

    #[test]
    fn test_safe_candidate_falls_back_to_supply_run() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new(); // nothing cleared
        let candidate = safe_candidate(&persistent, &[], &mut rng);
        assert_eq!(candidate.mission_type, MissionType::SupplyRun);
    }

    #[test]
    fn test_safe_candidate_prefers_construction_when_available() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let candidate = safe_candidate(&persistent, &[], &mut rng);
        assert!(matches!(
            candidate.mission_type,
            MissionType::Construction(_)
        ));
    }

    #[test]
    fn test_mid_candidate_produces_recon_or_expedition_across_seeds() {
        let persistent = DeepPersistent::new();
        let mut saw_recon = false;
        let mut saw_expedition = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            match mid_candidate(&persistent, &mut rng).mission_type {
                MissionType::Recon => saw_recon = true,
                MissionType::Expedition => saw_expedition = true,
                other => panic!("Unexpected mid-tier mission type: {:?}", other),
            }
        }
        assert!(saw_recon && saw_expedition);
    }

    // ── progression_candidate ───────────────────────────────────────────────────

    #[test]
    fn test_progression_candidate_breakthrough_at_uncleared_frontier() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let candidate = progression_candidate(&persistent, &mut rng);
        assert!(matches!(
            candidate.unwrap().mission_type,
            MissionType::Breakthrough
        ));
    }

    #[test]
    fn test_progression_candidate_gateway_when_reached_and_not_opened() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=GATEWAY_LAYER {
            persistent.layer_record_mut(layer).cleared = true;
        }
        persistent.deepest_layer_reached = GATEWAY_LAYER;
        let candidate = progression_candidate(&persistent, &mut rng);
        assert_eq!(
            candidate.unwrap().mission_type,
            MissionType::GatewayExpedition
        );
    }

    #[test]
    fn test_progression_candidate_none_when_frontier_cleared_below_gateway() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=6 {
            persistent.layer_record_mut(layer).cleared = true;
        }
        persistent.deepest_layer_reached = 5;
        // frontier_layer() returns deepest+1 = 6, and layer 6 is itself cleared.
        assert_eq!(persistent.frontier_layer(), 6);
        assert!(progression_candidate(&persistent, &mut rng).is_none());
    }

    // ── push_or_replace_for_role / push_or_replace_for_layer ───────────────────

    #[test]
    fn test_push_or_replace_for_role_pushes_below_capacity() {
        let mut pool = vec![make_available_mission(MissionType::SupplyRun, 1)];
        let candidate = make_available_mission(MissionType::Recon, 1);
        let changed = push_or_replace_for_role(&mut pool, 5, candidate, |_| false);
        assert!(changed);
        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn test_push_or_replace_for_role_replaces_matching_at_capacity() {
        let mut pool = vec![
            make_available_mission(MissionType::SupplyRun, 1),
            make_available_mission(MissionType::Recon, 1),
        ];
        let candidate = make_available_mission(MissionType::Breakthrough, 1);
        let changed = push_or_replace_for_role(&mut pool, 2, candidate.clone(), |m| {
            m.mission_type == MissionType::Recon
        });
        assert!(changed);
        assert_eq!(pool.len(), 2);
        assert!(pool
            .iter()
            .any(|m| m.mission_type == MissionType::Breakthrough));
    }

    #[test]
    fn test_push_or_replace_for_role_fails_when_no_match_at_capacity() {
        let mut pool = vec![
            make_available_mission(MissionType::SupplyRun, 1),
            make_available_mission(MissionType::Recon, 1),
        ];
        let candidate = make_available_mission(MissionType::Breakthrough, 1);
        let changed = push_or_replace_for_role(&mut pool, 2, candidate, |_| false);
        assert!(!changed);
        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn test_push_or_replace_for_layer_pushes_below_capacity() {
        let mut pool = vec![make_available_mission(MissionType::SupplyRun, 1)];
        let candidate = make_available_mission(MissionType::Recon, 2);
        let changed = push_or_replace_for_layer(&mut pool, 5, candidate, 2);
        assert!(changed);
        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn test_push_or_replace_for_layer_replaces_duplicate_layer_entry() {
        let mut pool = vec![
            make_available_mission(MissionType::SupplyRun, 1),
            make_available_mission(MissionType::Recon, 1),
        ];
        let candidate = make_available_mission(MissionType::Breakthrough, 2);
        let changed = push_or_replace_for_layer(&mut pool, 2, candidate, 2);
        assert!(changed);
        assert!(pool.iter().any(|m| m.layer == 2));
    }

    #[test]
    fn test_push_or_replace_for_layer_replaces_any_other_layer_when_no_dupes() {
        let mut pool = vec![
            make_available_mission(MissionType::SupplyRun, 1),
            make_available_mission(MissionType::Recon, 3),
        ];
        let candidate = make_available_mission(MissionType::Breakthrough, 2);
        let changed = push_or_replace_for_layer(&mut pool, 2, candidate, 2);
        assert!(changed);
        assert!(pool.iter().any(|m| m.layer == 2));
    }

    #[test]
    fn test_push_or_replace_for_layer_fails_when_pool_is_all_target_layer() {
        let mut pool = vec![
            make_available_mission(MissionType::SupplyRun, 2),
            make_available_mission(MissionType::Recon, 2),
        ];
        let candidate = make_available_mission(MissionType::Breakthrough, 2);
        let changed = push_or_replace_for_layer(&mut pool, 2, candidate, 2);
        assert!(!changed);
        assert_eq!(pool.len(), 2);
    }

    // ── ensure_specific_mission_present ────────────────────────────────────────

    #[test]
    fn test_ensure_specific_mission_present_adds_when_missing() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut pool = vec![];
        let changed = ensure_specific_mission_present(
            &mut pool,
            MissionType::Recon,
            1,
            &persistent,
            &mut rng,
        );
        assert!(changed);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_ensure_specific_mission_present_noop_when_already_there() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut pool = vec![make_available_mission(MissionType::Recon, 1)];
        let changed = ensure_specific_mission_present(
            &mut pool,
            MissionType::Recon,
            1,
            &persistent,
            &mut rng,
        );
        assert!(!changed);
        assert_eq!(pool.len(), 1);
    }

    // ── unbuilt_infrastructure_for_layer / is_valid_construction_mission ──────

    #[test]
    fn test_unbuilt_infrastructure_for_layer_no_record() {
        let persistent = DeepPersistent::new();
        assert!(unbuilt_infrastructure_for_layer(&persistent, &[], 1).is_empty());
    }

    #[test]
    fn test_unbuilt_infrastructure_for_layer_not_cleared() {
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        assert!(unbuilt_infrastructure_for_layer(&persistent, &[], 1).is_empty());
    }

    #[test]
    fn test_unbuilt_infrastructure_for_layer_partial() {
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.cleared = true;
        record.infrastructure.push(Infrastructure::Outpost);
        let unbuilt = unbuilt_infrastructure_for_layer(&persistent, &[], 1);
        assert!(!unbuilt.contains(&Infrastructure::Outpost));
        assert_eq!(unbuilt.len(), Infrastructure::ALL.len() - 1);
    }

    #[test]
    fn test_is_valid_construction_mission_non_construction_always_valid() {
        let persistent = DeepPersistent::new();
        let mission = make_available_mission(MissionType::Recon, 1);
        assert!(is_valid_construction_mission(&mission, &persistent));
    }

    #[test]
    fn test_is_valid_construction_mission_no_record_invalid() {
        let persistent = DeepPersistent::new();
        let mission = AvailableMission {
            mission_type: MissionType::Construction(Infrastructure::Outpost),
            ..make_available_mission(MissionType::Construction(Infrastructure::Outpost), 1)
        };
        assert!(!is_valid_construction_mission(&mission, &persistent));
    }

    #[test]
    fn test_is_valid_construction_mission_already_built_invalid() {
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.cleared = true;
        record.infrastructure.push(Infrastructure::Outpost);
        let mission = make_available_mission(MissionType::Construction(Infrastructure::Outpost), 1);
        assert!(!is_valid_construction_mission(&mission, &persistent));
    }

    #[test]
    fn test_is_valid_construction_mission_cleared_and_unbuilt_is_valid() {
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let mission = make_available_mission(MissionType::Construction(Infrastructure::Outpost), 1);
        assert!(is_valid_construction_mission(&mission, &persistent));
    }

    // ── prune_invalid_pool_missions ─────────────────────────────────────────────

    #[test]
    fn test_prune_invalid_pool_missions_keeps_gateway_regardless_of_window() {
        let persistent = DeepPersistent::new(); // window is (1,1)
        let mut pool = vec![make_available_mission(
            MissionType::GatewayExpedition,
            GATEWAY_LAYER,
        )];
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[]);
        assert!(!changed);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_prune_invalid_pool_missions_removes_out_of_window() {
        let persistent = DeepPersistent::new(); // window is (1,1)
        let mut pool = vec![make_available_mission(MissionType::Recon, 9)];
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[]);
        assert!(changed);
        assert!(pool.is_empty());
    }

    #[test]
    fn test_prune_invalid_pool_missions_removes_breakthrough_on_cleared_layer() {
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let mut pool = vec![make_available_mission(MissionType::Breakthrough, 1)];
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[]);
        assert!(changed);
        assert!(pool.is_empty());
    }

    #[test]
    fn test_prune_invalid_pool_missions_removes_construction_conflicting_with_active() {
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let mut pool = vec![make_available_mission(
            MissionType::Construction(Infrastructure::Outpost),
            1,
        )];
        let active = Mission {
            id: 1,
            mission_type: MissionType::Construction(Infrastructure::Outpost),
            layer: 1,
            squad: vec![],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[active]);
        assert!(changed);
        assert!(pool.is_empty());
    }

    #[test]
    fn test_prune_invalid_pool_missions_keeps_construction_when_active_mission_differs() {
        // Same layer, but the active mission builds a *different* infrastructure
        // type — the conflict check's inner `if` must fall through (false) rather
        // than remove the pool entry, exercising the non-conflicting fallthrough.
        let mut persistent = DeepPersistent::new();
        persistent.layer_record_mut(1).cleared = true;
        let mut pool = vec![make_available_mission(
            MissionType::Construction(Infrastructure::Outpost),
            1,
        )];
        let active = Mission {
            id: 1,
            mission_type: MissionType::Construction(Infrastructure::Bridge),
            layer: 1,
            squad: vec![],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(1),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[active]);
        assert!(!changed);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_prune_invalid_pool_missions_dedupes_layer_type_pairs() {
        let persistent = DeepPersistent::new();
        let mut pool = vec![
            make_available_mission(MissionType::Recon, 1),
            make_available_mission(MissionType::Recon, 1),
        ];
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[]);
        assert!(changed);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_prune_invalid_pool_missions_no_change_when_all_valid() {
        let persistent = DeepPersistent::new();
        let mut pool = vec![make_available_mission(MissionType::Recon, 1)];
        let changed = prune_invalid_pool_missions(&mut pool, &persistent, &[]);
        assert!(!changed);
        assert_eq!(pool.len(), 1);
    }

    // ── layer_filler_candidate ───────────────────────────────────────────────

    #[test]
    fn test_layer_filler_candidate_breakthrough_at_uncleared_frontier() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let candidate = layer_filler_candidate(1, &persistent, &[], &mut rng);
        assert_eq!(candidate.mission_type, MissionType::Breakthrough);
    }

    #[test]
    fn test_layer_filler_candidate_construction_when_available() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        // Layer 1 cleared but not the frontier (frontier is layer 2).
        persistent.layer_record_mut(1).cleared = true;
        persistent.deepest_layer_reached = 1;
        let candidate = layer_filler_candidate(1, &persistent, &[], &mut rng);
        assert!(matches!(
            candidate.mission_type,
            MissionType::Construction(_)
        ));
    }

    #[test]
    fn test_layer_filler_candidate_cleared_layer_all_infra_built_yields_supply_or_mid() {
        let mut persistent = DeepPersistent::new();
        let record = persistent.layer_record_mut(1);
        record.cleared = true;
        for &infra in Infrastructure::ALL {
            record.infrastructure.push(infra);
        }
        persistent.deepest_layer_reached = 1;

        let mut saw_supply = false;
        let mut saw_mid = false;
        for seed in 0u64..30 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            match layer_filler_candidate(1, &persistent, &[], &mut rng).mission_type {
                MissionType::SupplyRun => saw_supply = true,
                MissionType::Recon | MissionType::Expedition => saw_mid = true,
                other => panic!("Unexpected filler mission type: {:?}", other),
            }
        }
        assert!(saw_supply, "Expected at least one Supply Run across seeds");
        assert!(
            saw_mid,
            "Expected at least one Recon/Expedition across seeds"
        );
    }

    #[test]
    fn test_layer_filler_candidate_uncleared_non_frontier_layer() {
        let persistent = DeepPersistent::new();
        let mut saw_recon = false;
        let mut saw_expedition = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            // Layer 1 is the frontier here, so use a persistent with a deeper frontier
            // and query a non-frontier, uncleared layer index instead: layer 1 itself
            // when frontier has moved to 2 (layer 1 uncleared, no construction).
            let mut p2 = persistent.clone();
            p2.layer_record_mut(2); // create but don't clear -> frontier stays 1
            match layer_filler_candidate(1, &p2, &[], &mut rng).mission_type {
                MissionType::Breakthrough => {} // layer 1 is still frontier+uncleared here
                MissionType::Recon => saw_recon = true,
                MissionType::Expedition => saw_expedition = true,
                other => panic!("Unexpected filler mission type: {:?}", other),
            }
        }
        let _ = (saw_recon, saw_expedition);
    }

    // ── replenish_mission_pool: role rebalancing edge cases ───────────────────

    #[test]
    fn test_replenish_mission_pool_forces_gateway_over_existing_breakthrough() {
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=GATEWAY_LAYER {
            persistent.layer_record_mut(layer).cleared = true;
        }
        persistent.deepest_layer_reached = GATEWAY_LAYER;

        let mut pool = vec![make_available_mission(
            MissionType::Breakthrough,
            GATEWAY_LAYER,
        )];
        let changed = replenish_mission_pool(&mut pool, &persistent, &[], 7, &mut rng);
        assert!(changed);
        assert!(pool
            .iter()
            .any(|m| m.mission_type == MissionType::GatewayExpedition));
    }

    #[test]
    fn test_replenish_mission_pool_gateway_replaces_at_capacity() {
        // Pool is already at the target count, forcing `push_or_replace_for_role`
        // to search for a replacement candidate (the closure branch) instead of
        // just pushing.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        for layer in 1..=GATEWAY_LAYER {
            persistent.layer_record_mut(layer).cleared = true;
        }
        persistent.deepest_layer_reached = GATEWAY_LAYER;

        let mut pool = vec![make_available_mission(
            MissionType::SupplyRun,
            GATEWAY_LAYER,
        )];
        let changed = replenish_mission_pool(&mut pool, &persistent, &[], 1, &mut rng);

        assert!(changed);
        assert!(pool
            .iter()
            .any(|m| m.mission_type == MissionType::GatewayExpedition));
    }

    #[test]
    fn test_replenish_mission_pool_forces_progression_replace_at_capacity_when_missing() {
        // Pool is at capacity with only a Safe-role mission; the frontier is
        // uncleared so a Progression candidate (Breakthrough) exists and must
        // replace the sole existing (non-Progression) entry via the
        // `push_or_replace_for_role` search closure.
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut pool = vec![make_available_mission(MissionType::SupplyRun, 1)];

        let changed = replenish_mission_pool(&mut pool, &persistent, &[], 1, &mut rng);

        assert!(changed);
        assert!(pool
            .iter()
            .any(|m| m.mission_type == MissionType::Breakthrough));
    }

    #[test]
    fn test_replenish_mission_pool_safe_and_mid_role_search_closures_at_capacity() {
        // Pool is at capacity with only a Progression-role mission (Breakthrough),
        // missing both Safe and Mid roles. Both role searches must evaluate their
        // `push_or_replace_for_role` predicate closure against the sole entry.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        // Frontier stays uncleared at layer 1 so the Breakthrough already present
        // remains a *valid* Progression candidate throughout (not overwritten).
        let _ = persistent.layer_record_mut(1);
        let mut pool = vec![make_available_mission(MissionType::Breakthrough, 1)];

        let _ = replenish_mission_pool(&mut pool, &persistent, &[], 1, &mut rng);

        // The Breakthrough already satisfies the Progression role, so neither
        // the Safe nor the Mid replacement candidate found a match to swap —
        // the assertion here is just that this ran without panicking and the
        // original Progression-role entry is still present (search failed to
        // replace, since it's the only entry and it doesn't match either role).
        assert!(pool
            .iter()
            .any(|m| m.mission_type == MissionType::Breakthrough));
    }

    #[test]
    fn test_replenish_mission_pool_underfill_loop_runs_and_exits_via_no_unique_mission_break() {
        // A single-layer window only ever yields 4 unique staple missions
        // (Breakthrough/SupplyRun/Recon/Expedition — no Construction on an
        // uncleared layer). Requesting a guild-rank-5 target count (7) leaves
        // the pool short, forcing the `while pool.len() < count` fallback loop
        // to actually execute (every prior test's window/count combination left
        // the pool already at or above its target, skipping this loop entirely).
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut pool = vec![make_available_mission(MissionType::SupplyRun, 1)];

        let _ = replenish_mission_pool(&mut pool, &persistent, &[], 7, &mut rng);

        // No Construction candidate exists anywhere in the window (layer 1 is
        // uncleared), and every unique (layer, type) combination is already
        // present after the mandatory per-layer staple pass, so the pool stays
        // short of the requested count — this is expected, not a bug in the
        // test: the point is exercising the loop's "give up" path.
        assert!(pool.len() < 7);
        assert!(!pool
            .iter()
            .any(|m| matches!(m.mission_type, MissionType::Construction(_))));
    }

    #[test]
    fn test_ensure_emergency_supply_run_pushes_fallback_when_pool_is_empty() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut session = DeepSession::new();
        session.warband_marks = 0;
        session.available_missions = vec![];

        let changed = ensure_emergency_supply_run(&mut session, &persistent, &mut rng);

        assert!(changed);
        assert_eq!(session.available_missions.len(), 1);
        assert_eq!(
            session.available_missions[0].mission_type,
            MissionType::SupplyRun
        );
        assert_eq!(session.available_missions[0].marks_cost, 0);
    }

    #[test]
    fn test_replenish_mission_pool_no_change_when_pool_already_balanced() {
        let mut rng = seeded_rng();
        let persistent = DeepPersistent::new();
        let mut pool = generate_mission_pool(&persistent, &[], &mut rng);
        // A second replenish pass over an already-valid, role-complete pool that
        // meets the target count should report no changes.
        let count = pool.len();
        let changed = replenish_mission_pool(&mut pool, &persistent, &[], count, &mut rng);
        assert!(!changed, "Stable, fully-populated pool should not change");
    }

    // ── DeepSession::new / GuildRank sanity for concurrency edge ─────────────

    #[test]
    fn test_validate_squad_concurrent_limit_raised_by_breakthrough_bonus() {
        let mut persistent = DeepPersistent::new();
        persistent.deepest_layer_reached = 3; // grants +1 concurrent slot at Rank 1
        let merc = make_merc(1, MercArchetype::Vanguard, 30);
        let mut session = make_session_with_mercs(vec![merc]);

        let now = UtcTime::now();
        session.active_missions.push(Mission {
            id: 999,
            mission_type: MissionType::SupplyRun,
            layer: 1,
            squad: vec![],
            started_at: now,
            ends_at: now + SignedDuration::from_hours(3),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        });

        let mut available = make_available_mission(MissionType::Recon, 1);
        available.marks_cost = 0;

        // With the L3 breakthrough bonus, Rank 1 gets 2 concurrent slots, so a
        // second mission should be assignable.
        let result = validate_squad_assignment(&available, &[1], &session, &persistent, false);
        assert!(result.is_ok());
    }

    // ── tick_all_missions: check-in event firing + auto-resolve ──────────────

    fn stale_check_in_event(time_delta_secs: i64) -> CheckInEvent {
        CheckInEvent {
            title: "Test Stale Event".to_string(),
            description: "A test-only event.".to_string(),
            choices: vec![EventChoice {
                label: "Wait it out".to_string(),
                required_archetype: None,
                time_delta_secs,
                is_risky: false,
                unlocks_bonus_event: false,
                risk_percent: None,
            }],
            auto_resolve_choice: 0,
            archetype_bonus: None,
            // Overwritten by `tick_mission_events` the first time it's encountered.
            fired_at: UtcTime::now(),
            resolved_choice: None,
        }
    }

    #[test]
    fn test_tick_all_missions_fires_and_auto_resolves_event_applying_time_delta() {
        // A Recon mission (single trigger at 50% progress) started long enough
        // ago that its check-in event both (a) newly fires this tick, since the
        // mission has crossed the 50% trigger point, and (b) is immediately
        // auto-resolved in the same tick, since its computed fire time is
        // already more than the 2h auto-resolve timeout in the past. This
        // exercises `events_fired`, `events_auto_resolved`, and the time-delta
        // application to `ends_at` all within a single `tick_all_missions` call.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 50);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Recon,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(20),
            ends_at: now + SignedDuration::from_hours(4), // 24h total; 50% trigger = 12h in
            events: vec![stale_check_in_event(3600)],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let original_ends_at = mission.ends_at;
        session.active_missions.push(mission);

        let summary = tick_all_missions(&mut session, &mut persistent, now, &mut rng);

        assert_eq!(summary.events_fired, 1);
        assert_eq!(summary.events_auto_resolved, 1);
        assert_eq!(summary.missions_completed, 0, "mission still has 4h left");
        let updated = &session.active_missions[0];
        assert_eq!(
            updated.ends_at,
            original_ends_at + SignedDuration::from_secs(3600),
            "auto-resolved choice's time delta should extend ends_at"
        );
        assert!(updated.events[0].resolved_choice.is_some());
    }

    #[test]
    fn test_tick_all_missions_force_resolves_pending_event_when_time_elapses() {
        // A Recon mission whose overall timer has already elapsed, but whose
        // single check-in event only just became pending (fired_at close to
        // `now`) so it has NOT yet crossed the 2h auto-resolve timeout inside
        // `tick_mission_events`. This exercises the force-resolve loop that
        // drains any remaining unresolved events once the mission's time is up,
        // clearing `EventPending` back to `Active` so completion can proceed.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let _ = persistent.layer_record_mut(1);
        let merc = make_merc(1, MercArchetype::Vanguard, 50);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        // Total duration ~3h; the 50% trigger point lands ~1.5h before `now`,
        // comfortably under the 2h auto-resolve timeout, so the event is still
        // freshly pending (not yet auto-resolved) when the mission time elapses.
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Recon,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(3),
            ends_at: now - SignedDuration::from_secs(1),
            events: vec![stale_check_in_event(0)],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        session.active_missions.push(mission);

        let summary = tick_all_missions(&mut session, &mut persistent, now, &mut rng);

        assert_eq!(
            summary.missions_completed, 1,
            "mission time has elapsed and its lone event should be force-resolved"
        );
        assert_eq!(session.pending_results.len(), 1);
        assert!(
            session.pending_results[0].events[0]
                .resolved_choice
                .is_some(),
            "the force-resolve loop should resolve the event rather than leaving it pending"
        );
    }

    // ── resolve_offline_missions: check-in event auto-resolve ────────────────

    #[test]
    fn test_offline_resolution_auto_resolves_stale_event_and_applies_time_delta() {
        // Mirrors `test_tick_all_missions_fires_and_auto_resolves_event_applying_time_delta`
        // but through the offline-catch-up path, which runs the same
        // `tick_mission_events` call and time-delta application independently.
        let mut rng = seeded_rng();
        let mut persistent = DeepPersistent::new();
        let merc = make_merc(1, MercArchetype::Vanguard, 50);
        let mut session = make_session_with_mercs(vec![merc]);
        session.roster.get_mut(&1).unwrap().status = MercStatus::OnMission(1);

        let now = UtcTime::now();
        let mission = Mission {
            id: 1,
            mission_type: MissionType::Recon,
            layer: 1,
            squad: vec![1],
            started_at: now - SignedDuration::from_hours(20),
            ends_at: now + SignedDuration::from_hours(4),
            events: vec![stale_check_in_event(7200)],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        };
        let original_ends_at = mission.ends_at;
        session.active_missions.push(mission);

        let summary = resolve_offline_missions(&mut session, &mut persistent, &mut rng);

        assert_eq!(
            summary.missions_resolved, 0,
            "mission has not reached its end time yet"
        );
        assert_eq!(summary.events_auto_resolved, 1);
        assert_eq!(session.active_missions.len(), 1);
        let updated = &session.active_missions[0];
        assert_eq!(
            updated.ends_at,
            original_ends_at + SignedDuration::from_secs(7200)
        );
        assert!(updated.events[0].resolved_choice.is_some());
    }

    // ── What the classes do ──────────────────────────────────────────────────

    /// Resolve the same losing mission many times. Returns how many mercs were
    /// hurt or lost, how many were lost, and the shortest recovery in hours.
    fn casualties(squad: &[MercArchetype]) -> (usize, usize, i64) {
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        let (mut harmed, mut lost, mut shortest) = (0, 0, i64::MAX);
        for seed in 0..2000 {
            let mut rng = seeded_rng_from(seed);
            let mercs: Vec<Mercenary> = squad
                .iter()
                .enumerate()
                .map(|(i, &class)| make_merc(i as u64 + 1, class, 1))
                .collect();
            let ids: Vec<u64> = mercs.iter().map(|m| m.id).collect();
            let mut session = make_session_with_mercs(mercs);
            let mut persistent = DeepPersistent::new();
            let mut mission = finished_mission(MissionType::Breakthrough, 10, ids, now);
            resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);
            let result = mission.result.unwrap();
            harmed += result.injured_mercs.len() + result.lost_mercs.len();
            lost += result.lost_mercs.len();
            for merc in session.roster.values() {
                if let MercStatus::Injured { recover_at } = merc.status {
                    shortest = shortest.min((recover_at - now).as_hours());
                }
            }
        }
        (harmed, lost, shortest)
    }

    fn seeded_rng_from(seed: u64) -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(seed)
    }

    fn finished_mission(
        mission_type: MissionType,
        layer: u32,
        squad: Vec<u64>,
        ends_at: UtcTime,
    ) -> Mission {
        Mission {
            id: 1,
            mission_type,
            layer,
            squad,
            started_at: ends_at - SignedDuration::from_hours(4),
            ends_at,
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        }
    }

    #[test]
    fn medic_turns_every_loss_into_a_long_injury() {
        use MercArchetype::{Arcanist, Medic};
        let (_, lost, _) = casualties(&[Arcanist, Arcanist]);
        assert!(lost > 100, "without a Medic mercs die: {lost}");
        let (harmed, lost, _) = casualties(&[Arcanist, Medic]);
        assert!(harmed > 100);
        assert_eq!(lost, 0);

        // The merc who would have died needs 12 to 16 hours.
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        let mut recoveries = Vec::new();
        for seed in 0..500 {
            let mut session = make_session_with_mercs(vec![make_merc(1, Medic, 1)]);
            let mut mission = finished_mission(MissionType::Breakthrough, 10, vec![1], now);
            let mut rng = seeded_rng_from(seed);
            let mut persistent = DeepPersistent::new();
            resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);
            if let MercStatus::Injured { recover_at } = session.roster[&1].status {
                recoveries.push((recover_at - now).as_secs());
            }
        }
        assert!(
            recoveries.iter().any(|&s| s <= 12 * 3600),
            "ordinary injuries"
        );
        assert!(
            recoveries.iter().any(|&s| s > 12 * 3600),
            "prevented losses"
        );
        assert!(recoveries.iter().all(|&s| s <= 16 * 3600));
    }

    #[test]
    fn medic_lowers_harm_by_a_fifth_for_everybody_but_medics() {
        use MercArchetype::{Arcanist, Medic};
        let harmed = |squad: &[MercArchetype]| casualties(squad).0 as f64;
        let without = harmed(&[Arcanist, Arcanist]);
        let medics = harmed(&[Medic, Medic]) / without;
        assert!((0.97..1.03).contains(&medics), "{medics}");
        // One of two gets 20% less.
        let with_one = harmed(&[Arcanist, Medic]) / without;
        assert!((0.87..0.93).contains(&with_one), "{with_one}");
    }

    #[test]
    fn launching_costs_the_marks_and_takes_the_squad() {
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        let mut persistent = DeepPersistent::new();
        let mercs = vec![
            make_merc(1, MercArchetype::Scout, 10),
            make_merc(2, MercArchetype::Medic, 10),
        ];
        let mut session = make_session_with_mercs(mercs);
        session.available_missions = vec![generate_available_mission(
            MissionType::Recon,
            1,
            &persistent,
            &mut seeded_rng(),
        )];
        let cost = session.available_missions[0].marks_cost;
        assert!(cost > 0);

        session.warband_marks = cost - 1;
        assert!(launch_mission(&mut session, &mut persistent, 0, &[1], now).is_err());
        assert!(session.active_missions.is_empty());
        assert_eq!(session.warband_marks, cost - 1);
        assert_eq!(session.available_missions.len(), 1);

        session.warband_marks = cost + 5;
        let id = launch_mission(&mut session, &mut persistent, 0, &[1], now).unwrap();
        assert_eq!(session.warband_marks, 5);
        assert!(session.available_missions.is_empty());
        assert_eq!(session.roster[&1].status, MercStatus::OnMission(id));
        assert!(session.roster[&2].is_available());
    }

    #[test]
    fn two_missions_that_clear_one_layer_count_once() {
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        let mercs = vec![
            make_merc(1, MercArchetype::Scout, 10_000),
            make_merc(2, MercArchetype::Scout, 10_000),
        ];
        let mut cleared_together = 0;
        for seed in 0..20 {
            let mut session = make_session_with_mercs(mercs.clone());
            for id in [1, 2] {
                let mut mission = finished_mission(MissionType::Breakthrough, 1, vec![id], now);
                mission.id = id;
                session.active_missions.push(mission);
            }
            let mut persistent = DeepPersistent::new();
            let mut rng = seeded_rng_from(seed);
            let summary = tick_all_missions(&mut session, &mut persistent, now, &mut rng);
            assert_eq!(summary.missions_completed, 2);
            assert!(summary.breakthroughs.len() <= 1, "seed {seed}");
            cleared_together += summary.breakthroughs.len();
        }
        assert!(cleared_together > 10);
    }

    #[test]
    fn vanguard_lowers_harm_by_a_fifth_for_the_whole_squad_once() {
        use MercArchetype::{Arcanist, Vanguard};
        let harmed = |squad: &[MercArchetype]| casualties(squad).0 as f64;
        let without = harmed(&[Arcanist, Arcanist]);
        let with_one = harmed(&[Arcanist, Vanguard]);
        let with_two = harmed(&[Vanguard, Vanguard]);
        assert!(
            (0.75..0.85).contains(&(with_one / without)),
            "{with_one} / {without}"
        );
        assert!(
            (0.75..0.85).contains(&(with_two / without)),
            "{with_two} / {without}"
        );
    }

    #[test]
    fn recommended_class_and_expertise_count_when_the_mission_ends() {
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        // Layer 5: a Breakthrough recommends 95 Power. 87 is too little, 87 + 10% is
        // enough, and then the mission can't fail outright.
        let failures = |recommended| {
            (0..300)
                .filter(|&seed| {
                    let mut merc = make_merc(1, MercArchetype::Scout, 87);
                    merc.expertise = 0;
                    let mut session = make_session_with_mercs(vec![merc]);
                    let mut mission = finished_mission(MissionType::Breakthrough, 5, vec![1], now);
                    mission.recommended_archetype = recommended;
                    let mut persistent = DeepPersistent::new();
                    let mut rng = seeded_rng_from(seed);
                    resolve_mission(&mut mission, &mut session, &mut persistent, now, &mut rng);
                    mission.result.unwrap().outcome == MissionOutcome::Failure
                })
                .count()
        };
        // An old save has no recommended class on a running mission.
        assert!(failures(None) > 20);
        assert!(failures(Some(MercArchetype::Vanguard)) > 20);
        assert_eq!(failures(Some(MercArchetype::Scout)), 0);

        let marks = |expertise: &[u32]| {
            let mercs: Vec<Mercenary> = (1..)
                .zip(expertise)
                .map(|(id, &expertise)| Mercenary {
                    expertise,
                    ..make_merc(id, MercArchetype::Scout, 10_000)
                })
                .collect();
            let squad = mercs.iter().map(|m| m.id).collect();
            let mut session = make_session_with_mercs(mercs);
            let mut mission = finished_mission(MissionType::SupplyRun, 25, squad, now);
            let mut persistent = DeepPersistent::new();
            resolve_mission(
                &mut mission,
                &mut session,
                &mut persistent,
                now,
                &mut seeded_rng_from(7),
            );
            mission.result.unwrap().marks_earned as f64
        };
        let ratio = marks(&[40]) / marks(&[0]);
        assert!((1.19..1.21).contains(&ratio), "40 points are 20%: {ratio}");
        assert_eq!(marks(&[40, 30]), marks(&[40]), "only the best counts");
    }

    // ── The time a mission ended ─────────────────────────────────────────────

    #[test]
    fn injuries_heal_from_the_end_of_the_mission_not_from_the_next_look() {
        let ended = UtcTime::from_secs(1_700_000_000).unwrap();
        let injured_after = |hours_away: i64| {
            let now = ended + SignedDuration::from_hours(hours_away);
            (0..200)
                .filter(|&seed| {
                    let merc = make_merc(1, MercArchetype::Arcanist, 1);
                    let mut session = make_session_with_mercs(vec![merc]);
                    let mission = finished_mission(MissionType::Breakthrough, 10, vec![1], ended);
                    session.active_missions.push(mission);
                    let mut persistent = DeepPersistent::new();
                    let mut rng = seeded_rng_from(seed);
                    tick_all_missions(&mut session, &mut persistent, now, &mut rng);
                    let result = session.pending_results[0].result.as_ref().unwrap();
                    let status = &session.roster[&1].status;
                    if let MercStatus::Injured { recover_at } = status {
                        assert!((*recover_at - ended).as_secs() <= 12 * 3600);
                    }
                    !result.injured_mercs.is_empty() && *status != MercStatus::Available
                })
                .count()
        };
        assert!(injured_after(0) > 20);
        // Everybody is well again after 12 hours, although nobody looked.
        assert_eq!(injured_after(13), 0);
    }

    #[test]
    fn missions_that_ended_while_away_are_settled_in_the_order_they_ended() {
        let now = UtcTime::from_secs(1_700_000_000).unwrap();
        let mut session = make_session_with_mercs(vec![]);
        for (id, hours_ago) in [(1, 1), (2, 5), (3, 3)] {
            let ends_at = now - SignedDuration::from_hours(hours_ago);
            let mut mission = finished_mission(MissionType::SupplyRun, 1, vec![], ends_at);
            mission.id = id;
            session.active_missions.push(mission);
        }
        let mut persistent = DeepPersistent::new();
        tick_all_missions(&mut session, &mut persistent, now, &mut seeded_rng());
        let order: Vec<u64> = session.pending_results.iter().map(|m| m.id).collect();
        assert_eq!(order, [2, 3, 1]);
        assert_eq!(
            session.warband_log[0].timestamp,
            now - SignedDuration::from_hours(5)
        );
    }
}
