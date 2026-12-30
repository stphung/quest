//! Tick stage helper functions extracted from `game_tick()`.
//!
//! Each function implements one processing stage of the game tick loop,
//! keeping `game_tick()` in `tick.rs` readable as a high-level orchestrator.

use super::tick_types::{TickEvent, TickResult};
use crate::achievements::Achievements;
use crate::challenges::ActiveMinigame;
use crate::combat::events::CombatBonuses;
use crate::combat::logic::update_combat;
use crate::combat::CombatEvent;
use crate::core::clock::UtcTime;
use crate::core::constants::{
    FINAL_ZONE_ID, HAVEN_MIN_PRESTIGE_RANK, STORMGLASS_MIN_PRESTIGE_RANK, TICKS_PER_SECOND,
};
use crate::core::game_logic::{
    apply_tick_xp, process_level_ups_from_current_xp, try_discover_dungeon,
};
use crate::core::game_state::GameState;
use crate::dungeon::logic::{
    on_boss_defeated, on_elite_defeated, on_room_enemy_defeated, update_dungeon,
};
use crate::dungeon::rewards::{add_dungeon_xp, calculate_boss_xp_reward, on_treasure_room_entered};
use crate::fishing::{
    check_rank_up_with_max, get_max_fishing_rank, is_storm_leviathan,
    tick_fishing_with_haven_result, FishRarity, FishingMessage, FishingMessageKind,
    HavenFishingBonuses,
};
use crate::haven::{Haven, HavenBonuses};
use crate::items::drops::{try_drop_from_boss, try_drop_from_mob};
use crate::items::scoring::auto_equip_if_better;
use crate::items::types::Rarity;
use crate::stormglass::sigils::SigilBonuses;
use crate::zones::BossDefeatResult;
use rand::{Rng, RngExt};

/// Apply XP to the player and emit a LeveledUp event if the character leveled up.
/// Also notifies the achievement system about any new levels reached.
fn apply_xp_and_check_levelup<R: Rng>(
    rng: &mut R,
    state: &mut GameState,
    xp: f64,
    achievements: &mut Achievements,
    result: &mut TickResult,
) {
    let level_before = state.character_level;
    apply_tick_xp(rng, state, xp);
    if state.character_level > level_before {
        for lvl in (level_before + 1)..=state.character_level {
            achievements.on_level_up(lvl, Some(&state.character_name));
        }
        result.events.push(TickEvent::LeveledUp {
            new_level: state.character_level,
        });
    }
}

/// Stage 4: Process dungeon exploration events.
///
/// Calls `update_dungeon()` and maps `DungeonEvent` variants to `TickEvent`s.
/// Handles room entry narration, treasure rooms, keys, boss unlock, completion,
/// and failure.
pub fn process_dungeon_events<R: Rng>(
    state: &mut GameState,
    delta_time: f64,
    haven_bonuses: &HavenBonuses,
    result: &mut TickResult,
    rng: &mut R,
) {
    if state.active_dungeon.is_none() {
        return;
    }

    let god_item_dungeon_speed = state.cached_god_item_bonuses.dungeon_speed_percent;
    let dungeon_events = update_dungeon(state, delta_time, god_item_dungeon_speed);
    for event in dungeon_events {
        match event {
            crate::dungeon::logic::DungeonEvent::EnteredRoom { room_type, .. } => {
                let narration = room_type.narration();
                let line = narration[rng.random_range(0..narration.len())];
                let message = format!("\u{1f6aa} {}", line);
                result
                    .events
                    .push(TickEvent::DungeonRoomEntered { room_type, message });
            }
            // Sent only on the first visit, so a room pays once
            crate::dungeon::logic::DungeonEvent::TreasureFound => {
                if let Some((item, equipped)) =
                    on_treasure_room_entered(rng, state, haven_bonuses.item_rarity_percent)
                {
                    let power = item.power();
                    let treasure_rarity = item.rarity;
                    let treasure_name = item.display_name.clone();
                    result.events.push(TickEvent::DungeonTreasureFound {
                        item_name: item.display_name,
                        rarity: item.rarity,
                        tier: item.tier,
                        ilvl: item.ilvl,
                        power,
                        equipped,
                    });

                    if !equipped {
                        salvage_item(state, treasure_name, treasure_rarity, result);
                    }
                }

                // Stormglass: dungeon cache from treasure room
                if state.stormglass_discovered
                    || state.prestige_rank >= STORMGLASS_MIN_PRESTIGE_RANK
                {
                    if let Some(dungeon) = &state.active_dungeon {
                        let cache_amount = crate::stormglass::earning::dungeon_cache(dungeon.size);
                        state.stormglass += cache_amount;
                        result.events.push(TickEvent::StormglassDungeonCache {
                            amount: cache_amount,
                        });
                    }
                }
            }
            crate::dungeon::logic::DungeonEvent::FoundKey => {
                result.events.push(TickEvent::DungeonKeyFound);
            }
            crate::dungeon::logic::DungeonEvent::BossUnlocked => {
                result.events.push(TickEvent::DungeonBossUnlocked);
            }
            crate::dungeon::logic::DungeonEvent::DungeonComplete {
                xp_earned,
                items_collected,
            } => {
                result.events.push(TickEvent::DungeonCompleted {
                    xp_earned,
                    items_collected,
                });
            }
            crate::dungeon::logic::DungeonEvent::DungeonFailed => {
                result.events.push(TickEvent::DungeonFailed);
            }
            _ => {}
        }
    }
}

/// Stage 5: Process fishing tick.
///
/// Ticks the fishing session, handles catches/items/rank-ups/Leviathan,
/// updates play time, and collects achievements. Returns `true` if fishing
/// was active (caller should skip combat stages).
#[allow(clippy::too_many_arguments)]
pub fn process_fishing_tick<R: Rng>(
    state: &mut GameState,
    tick_counter: &mut u32,
    delta_time: f64,
    haven_bonuses: &HavenBonuses,
    achievements: &mut Achievements,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut R,
) -> bool {
    if state.active_fishing.is_none() {
        return false;
    }

    let haven_fishing = HavenFishingBonuses {
        timer_reduction_percent: haven_bonuses.fishing_timer_reduction,
        double_fish_chance_percent: haven_bonuses.double_fish_chance,
        max_fishing_rank_bonus: haven_bonuses.max_fishing_rank_bonus,
    };
    let god_item_fishing_reduction = state.cached_god_item_bonuses.fishing_reduction_percent;
    let fishing_result =
        tick_fishing_with_haven_result(state, rng, &haven_fishing, god_item_fishing_reduction);
    let level_before = state.character_level;

    for FishingMessage { text, kind } in fishing_result.messages {
        let message = format!("\u{1f3a3} {}", text);

        match kind {
            FishingMessageKind::Fish(fish) => {
                achievements.on_fish_caught(Some(&state.character_name));
                let rarity = match fish.rarity {
                    FishRarity::Common => Rarity::Common,
                    FishRarity::Uncommon => Rarity::Magic,
                    FishRarity::Rare => Rarity::Rare,
                    FishRarity::Epic => Rarity::Epic,
                    FishRarity::Legendary => Rarity::Legendary,
                };
                state.add_recent_drop(
                    fish.name.clone(),
                    rarity,
                    false,
                    "\u{1f41f}",
                    String::new(),
                    String::new(),
                );
                if is_storm_leviathan(&fish) {
                    state.fishing.leviathan_caught = true;
                    achievements.on_storm_leviathan_caught(Some(&state.character_name));
                    if !debug_mode {
                        result.achievements_changed = true;
                    }
                    result.events.push(TickEvent::StormLeviathanCaught);
                    result.events.push(TickEvent::FishingMessage { message });
                } else {
                    result.events.push(TickEvent::FishCaught {
                        fish_name: fish.name,
                        rarity,
                        message,
                    });
                }
            }
            FishingMessageKind::Item(item) => {
                let item_name = item.display_name.clone();
                let rarity = item.rarity;
                let slot = item.slot_name().to_string();
                let stats = item.stat_summary();
                let equipped = auto_equip_if_better(item, state);
                state.add_recent_drop(
                    item_name.clone(),
                    rarity,
                    equipped,
                    "\u{1f4e6}",
                    slot,
                    stats,
                );
                result.events.push(TickEvent::FishingItemFound {
                    item_name: item_name.clone(),
                    equipped,
                    message,
                });
                if !equipped {
                    salvage_item(state, item_name, rarity, result);
                }
            }
            FishingMessageKind::Info => {
                result.events.push(TickEvent::FishingMessage { message });
            }
        }
    }

    // Fishing awards XP directly; resolve any pending level-ups from that XP.
    let (level_ups, _) = process_level_ups_from_current_xp(rng, state);
    if level_ups > 0 {
        for lvl in (level_before + 1)..=state.character_level {
            achievements.on_level_up(lvl, Some(&state.character_name));
        }
        result.events.push(TickEvent::LeveledUp {
            new_level: state.character_level,
        });
    }

    // Check fishing rank up
    let max_rank = get_max_fishing_rank(haven_fishing.max_fishing_rank_bonus);
    let rank_before = state.fishing.rank;
    if let Some(rank_msg) = check_rank_up_with_max(&mut state.fishing, max_rank) {
        if state.fishing.rank > rank_before {
            achievements.on_fishing_rank_up(state.fishing.rank, Some(&state.character_name));
        }
        let prefixed = format!("\u{1f3a3} {}", rank_msg);
        result
            .events
            .push(TickEvent::FishingRankUp { message: prefixed });
    }

    // Leviathan encounter
    result.leviathan_encounter = fishing_result.leviathan_encounter;
    result.leviathan_lure_consumed = fishing_result.lure_consumed;
    result.leviathan_catch_miss = fishing_result.leviathan_catch_miss;

    // Update play time while fishing
    *tick_counter += 1;
    if *tick_counter >= TICKS_PER_SECOND {
        state.play_time_seconds += 1;
        state.xp_this_second = 0;
        *tick_counter = 0;
    }

    // Decay HUD flashes even while fishing
    state.combat_state.tick_hud(delta_time);

    true
}

/// Stage 6: Map combat events to tick events.
///
/// Processes the `Vec<CombatEvent>` from `update_combat()`, maps each to
/// the appropriate `TickEvent`, applies XP, handles kills/deaths, processes
/// item drops and discoveries.
#[allow(clippy::too_many_arguments)]
pub fn process_combat_events<R: Rng>(
    state: &mut GameState,
    combat_events: Vec<CombatEvent>,
    haven_bonuses: &HavenBonuses,
    achievements: &mut Achievements,
    deep: &mut crate::deep::DeepState,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut R,
) {
    for event in combat_events {
        match event {
            CombatEvent::PlayerAttackBlocked { weapon_needed } => {
                result
                    .events
                    .push(TickEvent::PlayerAttackBlocked { weapon_needed });
            }
            CombatEvent::PlayerAttack { damage, was_crit } => {
                result
                    .events
                    .push(TickEvent::PlayerAttack { damage, was_crit });
            }
            CombatEvent::EnemyAttack { damage } => {
                let enemy_name = state
                    .combat_state
                    .current_enemy
                    .as_ref()
                    .map(|e| e.name.clone())
                    .unwrap_or_default();
                result
                    .events
                    .push(TickEvent::EnemyAttack { damage, enemy_name });
            }
            CombatEvent::DamageReflected { damage } => {
                result.events.push(TickEvent::DamageReflected { damage });
            }
            CombatEvent::RegenComplete { healed } => {
                result.events.push(TickEvent::RegenComplete { healed });
            }
            CombatEvent::EnemyDied { xp_gained } => {
                let enemy_name = state
                    .combat_state
                    .current_enemy
                    .as_ref()
                    .map(|e| e.name.clone())
                    .unwrap_or_default();
                result.events.push(TickEvent::EnemyDefeated {
                    xp_gained,
                    enemy_name,
                });

                // Apply XP and check level up
                apply_xp_and_check_levelup(rng, state, xp_gained as f64, achievements, result);
                state.session_kills += 1;

                // Track XP in dungeon and mark room cleared
                add_dungeon_xp(state, xp_gained);
                if let Some(dungeon) = &mut state.active_dungeon {
                    on_room_enemy_defeated(dungeon);
                }

                // Item drops
                process_item_drop(state, None, haven_bonuses, result, rng);

                // Discovery: dungeon, then fishing
                process_discoveries(state, rng, result);
            }
            CombatEvent::EliteDefeated { xp_gained } => {
                let enemy_name = state
                    .combat_state
                    .current_enemy
                    .as_ref()
                    .map(|e| e.name.clone())
                    .unwrap_or_default();
                result.events.push(TickEvent::DungeonEliteDefeated {
                    xp_gained,
                    enemy_name,
                });

                apply_xp_and_check_levelup(rng, state, xp_gained as f64, achievements, result);
                add_dungeon_xp(state, xp_gained);

                // Give key
                if let Some(dungeon) = &mut state.active_dungeon {
                    let events = on_elite_defeated(dungeon);
                    for de in events {
                        if matches!(de, crate::dungeon::logic::DungeonEvent::FoundKey) {
                            result.events.push(TickEvent::DungeonKeyFound);
                        }
                    }
                }
            }
            CombatEvent::BossDefeated { xp_gained } => {
                let enemy_name = state
                    .combat_state
                    .current_enemy
                    .as_ref()
                    .map(|e| e.name.clone())
                    .unwrap_or_default();

                // Calculate boss bonus XP
                let (bonus_xp, total_xp, items) = if let Some(dungeon) = &state.active_dungeon {
                    let bonus = calculate_boss_xp_reward(rng, dungeon.size);
                    let total = dungeon.xp_earned + xp_gained + bonus;
                    let item_count = dungeon.collected_items.len();
                    (bonus, total, item_count)
                } else {
                    (0, xp_gained, 0)
                };

                apply_xp_and_check_levelup(
                    rng,
                    state,
                    (xp_gained + bonus_xp) as f64,
                    achievements,
                    result,
                );

                achievements.on_dungeon_completed(Some(&state.character_name));

                result.events.push(TickEvent::DungeonBossDefeated {
                    xp_gained,
                    bonus_xp,
                    total_xp,
                    items_collected: items,
                    enemy_name,
                });

                // Clear dungeon
                let _events = on_boss_defeated(state);
            }
            CombatEvent::BossEnrage {
                weapon_blocked,
                enemy_name,
            } => {
                let message = if weapon_blocked {
                    format!(
                        "\u{1f525} {} enrages! You lack the weapon to challenge this foe. Retreating to safety...",
                        enemy_name
                    )
                } else {
                    format!(
                        "\u{1f525} {} enrages, striking you down! Boss encounter reset.",
                        enemy_name
                    )
                };
                result.events.push(TickEvent::BossEnrage { message });
            }
            CombatEvent::PlayerDiedInDungeon => {
                result.events.push(TickEvent::PlayerDiedInDungeon);
            }
            CombatEvent::PlayerDied => {
                result.events.push(TickEvent::PlayerDied);
            }
            CombatEvent::SubzoneBossDefeated {
                xp_gained,
                result: defeat_result,
            } => {
                apply_xp_and_check_levelup(rng, state, xp_gained as f64, achievements, result);
                state.session_kills += 1;

                // Track zone achievements
                process_zone_achievements(&defeat_result, achievements, &state.character_name);

                // WeaponRequired is already handled by PlayerAttackBlocked
                if matches!(defeat_result, BossDefeatResult::WeaponRequired { .. }) {
                    continue;
                }

                // The defeat has already moved the hero on, but the item has the
                // level of the zone the boss was in.
                let boss_zone_id = match &defeat_result {
                    BossDefeatResult::ZoneComplete { old_zone_id, .. } => *old_zone_id,
                    BossDefeatResult::StormsEnd => FINAL_ZONE_ID,
                    _ => state.zone_progression.current_zone_id,
                };

                // Deep discovery: first Endless kill at P15+
                // Check before moving defeat_result into the event
                let is_expanse_cycle = matches!(defeat_result, BossDefeatResult::ExpanseCycle);
                // Vessel signal: first Zone 50 final boss kill (cap-zone cycle)
                let is_z50_cycle = matches!(
                    defeat_result,
                    BossDefeatResult::LoomZoneCycle { zone_id: 50 }
                );

                result.events.push(TickEvent::SubzoneBossDefeated {
                    xp_gained,
                    result: defeat_result,
                });

                process_item_drop(state, Some(boss_zone_id), haven_bonuses, result, rng);

                if is_expanse_cycle
                    && !deep.persistent.discovered
                    && state.prestige_rank >= crate::deep::DEEP_MIN_PRESTIGE_RANK
                {
                    crate::deep::complete_discovery(deep, rng);
                    result.events.push(TickEvent::DeepDiscovered);
                    result.deep_changed = true;
                    achievements.on_deep_discovered(Some(&state.character_name));
                    if !debug_mode {
                        result.achievements_changed = true;
                    }
                }

                if is_z50_cycle && !state.vessel_signal_discovered {
                    state.vessel_signal_discovered = true;
                    result.events.push(TickEvent::VesselSignalDiscovered);
                }
            }
            CombatEvent::CombatRetreat { zone_name, died } => {
                result
                    .events
                    .push(TickEvent::CombatRetreat { zone_name, died });
            }
            CombatEvent::DungeonRetreat => {
                result.events.push(TickEvent::DungeonFailed);
            }
        }
    }
}

/// Process the item drop of a defeated enemy.
///
/// `boss_zone_id` is the zone of the subzone boss that fell, or `None` for an
/// ordinary enemy. `zone_progression` can't tell: the tenth ordinary kill has
/// already marked the next boss as due, and a boss defeat has already moved the
/// hero on.
pub(super) fn process_item_drop<R: Rng>(
    state: &mut GameState,
    boss_zone_id: Option<u32>,
    haven_bonuses: &HavenBonuses,
    result: &mut TickResult,
    rng: &mut R,
) {
    let was_boss = boss_zone_id.is_some();
    let zone_id = boss_zone_id.unwrap_or(state.zone_progression.current_zone_id) as usize;
    let is_final_zone = zone_id == FINAL_ZONE_ID as usize;

    let dropped_item = if was_boss {
        Some(try_drop_from_boss(zone_id, is_final_zone, rng))
    } else {
        try_drop_from_mob(
            state,
            zone_id,
            haven_bonuses.drop_rate_percent,
            haven_bonuses.item_rarity_percent,
            rng,
        )
    };

    if let Some(item) = dropped_item {
        let item_name = item.display_name.clone();
        let rarity = item.rarity;
        let tier = item.tier;
        let ilvl = item.ilvl;
        let power = item.power();
        let slot = item.slot_name().to_string();
        let stats = item.stat_summary();
        let icon = if was_boss { "\u{1f451}" } else { "\u{1f381}" };
        let equipped = auto_equip_if_better(item, state);

        state.add_recent_drop(
            item_name.clone(),
            rarity,
            equipped,
            icon,
            slot.clone(),
            stats.clone(),
        );

        result.events.push(TickEvent::ItemDropped {
            item_name: item_name.clone(),
            rarity,
            tier,
            ilvl,
            power,
            equipped,
            slot,
            stats,
            from_boss: was_boss,
        });

        if !equipped {
            salvage_item(state, item_name, rarity, result);
        }
    }
}

/// Turns an item that wasn't equipped into Stormglass, if the hero can earn it.
///
/// The first salvage discovers Stormglass, which takes P15+. Once discovered,
/// salvage works at any rank.
fn salvage_item(state: &mut GameState, item_name: String, rarity: Rarity, result: &mut TickResult) {
    if !state.stormglass_discovered && state.prestige_rank < STORMGLASS_MIN_PRESTIGE_RANK {
        return;
    }

    let amount = crate::stormglass::earning::salvage_value(rarity);
    state.stormglass += amount;

    if !state.stormglass_discovered {
        state.stormglass_discovered = true;
        result.events.push(TickEvent::StormglassDiscovered);
    }

    result.events.push(TickEvent::StormglassSalvaged {
        item_name,
        rarity,
        amount,
    });
}

/// Try to discover dungeon or fishing spot after killing an enemy.
pub(super) fn process_discoveries<R: Rng>(
    state: &mut GameState,
    rng: &mut R,
    result: &mut TickResult,
) {
    // Try dungeon discovery (only outside dungeons)
    let discovered_dungeon = state.active_dungeon.is_none() && try_discover_dungeon(rng, state);
    if discovered_dungeon {
        result.events.push(TickEvent::DungeonDiscovered {
            message: "\u{1f300} You notice a dark passage leading underground...".to_string(),
        });
    }

    // Try fishing spot discovery (only if no dungeon or fishing active)
    if !discovered_dungeon && state.active_dungeon.is_none() && state.active_fishing.is_none() {
        if let Some(message) = crate::fishing::discovery::try_discover_fishing(state, rng) {
            result.events.push(TickEvent::FishingSpotDiscovered {
                message: format!("\u{1f3a3} {}", message),
            });
        }
    }
}

/// Track zone completion achievements based on boss defeat result.
pub(super) fn process_zone_achievements(
    defeat_result: &BossDefeatResult,
    achievements: &mut Achievements,
    character_name: &str,
) {
    match defeat_result {
        BossDefeatResult::ZoneComplete { old_zone_id, .. }
        | BossDefeatResult::ZoneCompleteButGated { old_zone_id, .. } => {
            achievements.on_zone_fully_cleared(*old_zone_id, Some(character_name));
        }
        BossDefeatResult::StormsEnd => {
            achievements.on_zone_fully_cleared(10, Some(character_name));
            achievements.on_storms_end(Some(character_name));
        }
        BossDefeatResult::ExpanseCycle => {
            achievements.on_zone_fully_cleared(11, Some(character_name));
        }
        BossDefeatResult::FractureCycle { zone_id }
        | BossDefeatResult::LoomZoneCycle { zone_id }
        | BossDefeatResult::FrontierBackoff { zone_id, .. } => {
            achievements.on_zone_fully_cleared(*zone_id, Some(character_name));
            // The hero can beat the last boss of Zone 10 and still stay there.
            if *zone_id == FINAL_ZONE_ID {
                achievements.on_storms_end(Some(character_name));
            }
        }
        _ => {}
    }
}

/// Track prestige rank gained passively during this tick (Power Cores,
/// WR→PR conversion). Manual prestige and challenge rewards are input-driven
/// and tracked by `main_helpers::achievements::track_input_achievements`.
pub(super) fn track_passive_prestige_gain(
    state: &GameState,
    achievements: &mut Achievements,
    prestige_before: u64,
) {
    if state.prestige_rank > prestige_before {
        achievements.on_prestige(state.prestige_rank, Some(&state.character_name));
    }
}

/// Emit an atmospheric Vessel whisper roughly every 60 seconds of play time
/// once the signal is discovered, until the departure has been watched.
/// Rotates through the whisper list deterministically (no RNG).
pub fn tick_vessel_whispers(state: &mut GameState, result: &mut TickResult) {
    if !state.vessel_signal_discovered || crate::vessel::departure_done(state) {
        return;
    }
    let elapsed = state
        .play_time_seconds
        .saturating_sub(state.vessel_last_whisper_at);
    if elapsed >= crate::vessel::WHISPER_INTERVAL_SECONDS {
        state.vessel_last_whisper_at = state.play_time_seconds;
        let index = state.play_time_seconds / crate::vessel::WHISPER_INTERVAL_SECONDS;
        result.events.push(TickEvent::VesselWhisper {
            message: crate::vessel::whisper_message(index),
        });
    }
}

/// Collect newly unlocked achievements into TickResult events.
pub(super) fn collect_achievement_events(achievements: &mut Achievements, result: &mut TickResult) {
    for id in achievements.take_newly_unlocked() {
        if let Some(def) = crate::achievements::get_achievement_def(id) {
            result.events.push(TickEvent::AchievementUnlocked {
                name: def.name.to_string(),
            });
            result.achievements_changed = true;
        }
    }
}

/// Stage 1: Tick AI thinking for any active challenge minigame.
pub(super) fn tick_challenge_ai<R: Rng>(state: &mut GameState, rng: &mut R) {
    match &mut state.active_minigame {
        Some(ActiveMinigame::Chess(game)) => {
            crate::challenges::chess::logic::process_ai_thinking(game, rng);
        }
        Some(ActiveMinigame::Morris(game)) => {
            crate::challenges::morris::logic::process_ai_thinking(game, rng);
        }
        Some(ActiveMinigame::Gomoku(game)) => {
            crate::challenges::gomoku::logic::process_ai_thinking(game, rng);
        }
        Some(ActiveMinigame::Go(game)) => {
            crate::challenges::go::process_ai_thinking(game, rng);
        }
        Some(ActiveMinigame::ShardFusion(game)) => {
            crate::challenges::shard_fusion::tick_shard_fusion(game, rng);
        }
        _ => {}
    }
}

/// Stage 2: Try to discover a new challenge minigame (skipped during Chrono Surge).
pub(super) fn tick_challenge_discovery<R: Rng>(
    state: &mut GameState,
    haven_bonuses: &HavenBonuses,
    rng: &mut R,
    result: &mut TickResult,
) {
    if state.chrono_surge_active {
        return;
    }
    let haven_discovery = haven_bonuses.challenge_discovery_percent;
    if let Some(challenge_type) =
        crate::challenges::menu::try_discover_challenge_with_haven(state, rng, haven_discovery)
    {
        let icon = challenge_type.icon();
        let flavor = challenge_type.discovery_flavor();
        result.events.push(TickEvent::ChallengeDiscovered {
            challenge_type,
            message: format!("{} {}", icon, flavor),
            follow_up: format!("{} Press [Tab] to view pending challenges", icon),
        });
    }
}

/// Stage 3: Recalculate derived stats if dirty, then sync max HP.
///
/// Applies ALL HP bonuses (flat prestige HP, ascension multiplier, sigil max HP%)
/// so that `player_max_hp` is always the fully-boosted value. This prevents
/// a snap-back where regen fills HP to boosted max, then the next tick briefly
/// resets max HP to base before Stage 6 re-applies bonuses.
pub(super) fn sync_derived_stats(
    state: &mut GameState,
    enhancement: &crate::enhancement::EnhancementProgress,
    sigil_bonuses: &SigilBonuses,
    ascension_mult: f64,
) {
    if state.derived_stats_dirty {
        state.recalculate_derived_stats(&enhancement.levels);
        state.recalculate_prestige_bonuses();
    }
    let max_hp = boosted_max_hp(
        state,
        state.cached_derived_stats.max_hp,
        sigil_bonuses,
        ascension_mult,
    );
    state.combat_state.update_max_hp(max_hp);
}

/// Max HP with every bonus on top of the `base` from attributes and equipment.
pub(crate) fn boosted_max_hp(
    state: &GameState,
    base: u64,
    sigil_bonuses: &SigilBonuses,
    ascension_mult: f64,
) -> u64 {
    let mut max_hp = base;

    // Apply flat HP bonus from prestige
    let prestige_combat = state.cached_prestige_bonuses;
    if prestige_combat.flat_hp > 0 {
        max_hp = max_hp.saturating_add(prestige_combat.flat_hp);
    }

    // Apply Ascension multiplier (computed once per tick in `game_tick_with_context`)
    if ascension_mult > 1.0 {
        max_hp = (max_hp as f64 * ascension_mult) as u64;
    }

    // Apply sigil max HP% bonus
    if sigil_bonuses.max_hp_percent > 0.0 {
        max_hp = (max_hp as f64 * (1.0 + sigil_bonuses.max_hp_percent / 100.0)) as u64;
    }

    max_hp
}

/// Compute merged Haven + Sigil bonuses for the current tick.
/// Returns cached values if bonuses_dirty is false; recomputes and caches when dirty.
pub(super) fn compute_merged_bonuses(
    haven: &Haven,
    state: &mut GameState,
) -> (HavenBonuses, SigilBonuses) {
    if !state.bonuses_dirty {
        return (state.cached_haven_bonuses, state.cached_sigil_bonuses);
    }

    let mut haven_bonuses = haven.compute_bonuses();
    let sigil_bonuses = SigilBonuses::compute(&state.storm_sigils);

    // Inject sigil bonuses into haven_bonuses for fields that flow through
    // process_item_drop (drop_rate) and process_fishing_tick (fishing speed)
    haven_bonuses.drop_rate_percent += sigil_bonuses.drop_rate_percent;
    haven_bonuses.fishing_timer_reduction += sigil_bonuses.fishing_speed_percent;

    state.cached_haven_bonuses = haven_bonuses;
    state.cached_sigil_bonuses = sigil_bonuses;
    state.bonuses_dirty = false;

    (haven_bonuses, sigil_bonuses)
}

/// The hero's bonuses in a fight, merged from every source.
pub(crate) fn combat_bonuses(
    state: &GameState,
    haven_bonuses: &HavenBonuses,
    sigil_bonuses: &SigilBonuses,
    ascension_mult: f64,
) -> CombatBonuses {
    let prestige_combat = state.cached_prestige_bonuses;
    CombatBonuses {
        // Haven bonuses
        hp_regen_percent: haven_bonuses.hp_regen_percent,
        hp_regen_delay_reduction: haven_bonuses.hp_regen_delay_reduction,
        damage_percent: haven_bonuses.damage_percent + sigil_bonuses.damage_percent,
        crit_chance_percent: haven_bonuses.crit_chance_percent
            + sigil_bonuses.crit_chance_percent
            + prestige_combat.crit_chance,
        double_strike_chance: haven_bonuses.double_strike_chance
            + sigil_bonuses.double_strike_percent,
        xp_gain_percent: haven_bonuses.xp_gain_percent + sigil_bonuses.xp_percent,
        // God item bonuses (cached, recomputed only when equipment changes)
        early_damage_percent: state.cached_god_item_bonuses.damage_percent,
        damage_reduction_percent: state.cached_god_item_bonuses.damage_reduction_percent
            + sigil_bonuses.damage_reduction_percent,
        attack_speed_percent: state.cached_god_item_bonuses.attack_speed_percent
            + sigil_bonuses.attack_speed_percent,
        regen_reduction_percent: state.cached_god_item_bonuses.regen_reduction_percent
            + sigil_bonuses.regen_delay_percent,
        // Prestige flat bonuses
        flat_damage: prestige_combat.flat_damage,
        flat_defense: prestige_combat.flat_defense,
        // Ascension multiplier from per-character Ascension level
        // (computed once per tick in `game_tick_with_context`)
        ascension_multiplier: ascension_mult,
    }
}

/// Stage 6: Build CombatBonuses, run combat, and process events.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_combat<R: Rng>(
    state: &mut GameState,
    delta_time: f64,
    haven_bonuses: &HavenBonuses,
    sigil_bonuses: &SigilBonuses,
    ascension_mult: f64,
    achievements: &mut Achievements,
    deep: &mut crate::deep::DeepState,
    _loom: &crate::loom::LoomState,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut R,
) {
    let derived = state.cached_derived_stats;
    let combat_bonuses = combat_bonuses(state, haven_bonuses, sigil_bonuses, ascension_mult);
    // NOTE: HP bonuses (flat_hp, ascension multiplier, sigil max HP%) are now
    // applied in sync_derived_stats (Stage 3) to prevent regen snap-back where
    // max HP is briefly reset to base between ticks.

    // Update cached power rating
    state.cached_power_rating = crate::core::power_rating::compute_power_rating(
        &derived,
        &combat_bonuses,
        state.combat_state.player_max_hp,
    );

    let loom_zone_cap = state.cached_loom_zone_cap;
    let combat_events = update_combat(
        rng,
        state,
        delta_time,
        &combat_bonuses,
        achievements,
        &derived,
        deep.persistent.fracture_zone_cap,
        loom_zone_cap,
    );

    process_combat_events(
        state,
        combat_events,
        haven_bonuses,
        achievements,
        deep,
        debug_mode,
        result,
        rng,
    );
}

/// Stage 8: Increment tick counter and update play time every second.
pub(super) fn update_play_time(state: &mut GameState, tick_counter: &mut u32) {
    *tick_counter += 1;
    if *tick_counter >= TICKS_PER_SECOND {
        state.play_time_seconds += 1;
        state.record_xp_sample();
        *tick_counter = 0;
    }
}

/// Stage 10: Roll for Haven discovery (P10+, no active content).
pub(super) fn tick_haven_discovery(
    state: &GameState,
    haven: &mut Haven,
    achievements: &mut Achievements,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut impl Rng,
) {
    if !haven.discovered
        && state.prestige_rank >= HAVEN_MIN_PRESTIGE_RANK
        && state.active_dungeon.is_none()
        && state.active_fishing.is_none()
        && state.active_minigame.is_none()
        && crate::haven::try_discover_haven(haven, state.prestige_rank, rng)
    {
        achievements.on_haven_discovered(Some(&state.character_name));
        result.events.push(TickEvent::HavenDiscovered);
        result.haven_changed = true;
        if !debug_mode {
            result.achievements_changed = true;
        }
    }
}

/// Stage 11: Roll for Soulforge discovery (P15+, no active content).
pub(super) fn tick_soulforge_discovery(
    state: &GameState,
    enhancement: &mut crate::enhancement::EnhancementProgress,
    achievements: &mut Achievements,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut impl Rng,
) {
    if !enhancement.discovered
        && state.prestige_rank >= crate::enhancement::SOULFORGE_MIN_PRESTIGE_RANK
        && state.active_dungeon.is_none()
        && state.active_fishing.is_none()
        && state.active_minigame.is_none()
        && crate::enhancement::try_discover_soulforge(enhancement, state.prestige_rank, rng)
    {
        achievements.on_soulforge_discovered(Some(&state.character_name));
        result.events.push(TickEvent::SoulforgeDiscovered);
        result.enhancement_changed = true;
        if !debug_mode {
            result.achievements_changed = true;
        }
    }
}

/// Count the missions of `summary` for the achievements, and open the Fracture
/// region that a breakthrough leads to.
pub(crate) fn credit_deep_missions(
    summary: &crate::deep::missions::MissionTickSummary,
    deep: &mut crate::deep::types::DeepPersistent,
    achievements: &mut Achievements,
    character_name: &str,
) {
    for _ in 0..summary.missions_completed {
        achievements.on_deep_mission_complete(Some(character_name));
    }
    for layer in &summary.breakthroughs {
        achievements.on_deep_breakthrough(*layer, Some(character_name));
        if let Some(region) = crate::zones::FractureRegion::from_layer(*layer) {
            let new_cap = region.end_zone_id();
            if new_cap > deep.fracture_zone_cap {
                deep.fracture_zone_cap = new_cap;
                deep.pending_fracture_region_unlock = Some(region);
            }
        }
    }
    for _ in 0..summary.mercs_lost {
        achievements.on_deep_merc_lost(Some(character_name));
    }
    if summary.gateway_opened {
        achievements.on_deep_gateway_opened(Some(character_name));
    }
}

/// Stage 11c: Tick active Deep missions, resolve completions, fire achievements.
pub(super) fn tick_deep_missions(
    state: &GameState,
    deep: &mut crate::deep::DeepState,
    achievements: &mut Achievements,
    debug_mode: bool,
    result: &mut TickResult,
    rng: &mut impl Rng,
) {
    if !deep.persistent.discovered {
        return;
    }

    let now = UtcTime::now();
    let pending_before = deep.session.pending_results.len();
    let summary =
        crate::deep::missions::tick_all_missions(&mut deep.session, &mut deep.persistent, now, rng);

    // Layers can be cleared without a mission, see `tick_all_missions`.
    let layers_cleared = !summary.breakthroughs.is_empty();
    if summary.missions_completed > 0
        || summary.events_fired > 0
        || summary.mercs_recovered > 0
        || layers_cleared
    {
        result.deep_changed = true;
    }

    credit_deep_missions(
        &summary,
        &mut deep.persistent,
        achievements,
        &state.character_name,
    );

    // Loom of Worlds discovery: triggers when Gateway at Layer 30 completes.
    // Handled in tick_loom() which runs after this stage.

    if (summary.missions_completed > 0 || summary.mercs_lost > 0 || layers_cleared) && !debug_mode {
        result.achievements_changed = true;
    }

    // Emit tick events for newly completed missions
    for pending in deep.session.pending_results.iter().skip(pending_before) {
        if let Some(ref res) = pending.result {
            let outcome_str = match res.outcome {
                crate::deep::MissionOutcome::Success => "Success",
                crate::deep::MissionOutcome::PartialSuccess => "Partial Success",
                crate::deep::MissionOutcome::Failure => "Failure",
            };
            result.events.push(TickEvent::DeepMissionComplete {
                message: format!(
                    "\u{1F4DC} Mission complete: {} ({})",
                    pending.mission_type.display_name(),
                    outcome_str
                ),
            });
        }
    }

    // Check whether the mission pool needs a 6-hour refresh.
    if crate::deep::missions::maybe_refresh_mission_pool(
        &mut deep.session,
        &deep.persistent,
        now,
        rng,
    ) {
        result.deep_changed = true;
    }

    if crate::deep::missions::run_softlock_safeguards(
        &mut deep.session,
        &mut deep.persistent,
        now,
        rng,
    ) {
        result.deep_changed = true;
    }
}

/// Stage 11e: Tick the Loom of Worlds.
///
/// Discovery: fires when the Gateway Expedition at Deep Layer 30 completes.
/// After discovery: ticks staggered unlock, base production, neighbor unlocking,
/// and pattern sustain tracking every game tick.
pub(super) fn tick_loom(
    deep: &crate::deep::DeepState,
    loom: &mut crate::loom::LoomState,
    state: &mut crate::core::game_state::GameState,
    achievements: &mut crate::achievements::Achievements,
    result: &mut TickResult,
) {
    // Discovery trigger: requires Deep discovered + Gateway opened.
    if !loom.persistent.discovered {
        if deep.persistent.discovered && deep.persistent.gateway_opened {
            crate::loom::complete_discovery(loom);
            achievements.on_loom_discovered(Some(&state.character_name));
            result.events.push(TickEvent::LoomDiscovered);
            result.loom_changed = true;
        }
        return;
    }

    // Loom runs on wall-clock time — skip during Chrono Surge bursts.
    if state.chrono_surge_active {
        return;
    }

    // The time since the last tick, or since the computer went to sleep.
    let now = UtcTime::now();
    result.loom_changed |= crate::loom::catch_up(loom, state, achievements, now.as_millis());

    // Tick WR→PR conversion (active after all 28 patterns complete).
    if crate::loom::all_patterns_complete(&loom.persistent) {
        // Reuse the wall-clock reading taken at the top of this stage — the
        // sub-tick skew is irrelevant to elapsed-seconds bookkeeping and it
        // saves a second clock read per tick.
        let now = now.as_secs();
        if loom.persistent.wr_pr_last_granted_at == 0 || loom.persistent.wr_pr_last_granted_at > now
        {
            loom.persistent.wr_pr_last_granted_at = now;
            result.loom_changed = true;
        } else {
            // The rate climbs for some seconds after a pause. Paying for the
            // pause at the first glimpse of a rate would pay almost nothing to
            // whoever has the game open, so the payment waits until the rate
            // is right. Time away has settled it before the first tick.
            let wr_rate = loom
                .rate_trackers
                .get(&crate::loom::Resource::WovenReality)
                .filter(|t| t.is_settled())
                .map(|t| t.rate_per_hour())
                .unwrap_or(0.0);
            let pr_per_hour = crate::loom::wr_to_pr_per_hour(wr_rate);
            if pr_per_hour > 0 {
                let fill_secs = crate::loom::wr_pr_grant_seconds(pr_per_hour);
                // Time beyond 7 days is forfeited here, not left for later ticks.
                let last = loom
                    .persistent
                    .wr_pr_last_granted_at
                    .max(now - crate::core::constants::MAX_OFFLINE_SECONDS);
                let elapsed = now - last;
                if elapsed >= fill_secs {
                    let completed_cycles = (elapsed / fill_secs) as u64;
                    state.prestige_rank = state.prestige_rank.saturating_add(completed_cycles);
                    state.recalculate_prestige_bonuses();
                    state.derived_stats_dirty = true;
                    loom.persistent.wr_pr_last_granted_at =
                        last + fill_secs * completed_cycles as i64;
                    // Coalesce into a single event with total PR
                    result.events.push(TickEvent::WovenRealityPRGranted {
                        pr_amount: completed_cycles,
                        wr_rate,
                    });
                    result.loom_changed = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achievements::AchievementId;
    use crate::combat::Enemy;
    use crate::core::clock::{self, SignedDuration};
    use crate::haven::Haven;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn apply_xp_and_check_levelup_emits_event_and_unlocks_level_milestone() {
        let mut rng = ChaCha8Rng::seed_from_u64(17);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        state.character_level = 9;
        state.character_xp = 0;

        apply_xp_and_check_levelup(
            &mut rng,
            &mut state,
            crate::core::xp::xp_for_next_level(9) as f64,
            &mut achievements,
            &mut result,
        );

        assert_eq!(state.character_level, 10);
        assert!(matches!(
            result.events.as_slice(),
            [TickEvent::LeveledUp { new_level: 10 }]
        ));
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::Level10));
    }

    #[test]
    fn apply_xp_and_check_levelup_no_level_emits_no_event() {
        let mut rng = ChaCha8Rng::seed_from_u64(18);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        apply_xp_and_check_levelup(
            &mut rng,
            &mut state,
            (crate::core::xp::xp_for_next_level(1) - 1) as f64,
            &mut achievements,
            &mut result,
        );

        assert_eq!(state.character_level, 1);
        assert!(result.events.is_empty());
        assert!(achievements.take_newly_unlocked().is_empty());
    }

    #[test]
    fn process_combat_events_maps_non_random_combat_events() {
        let mut rng = ChaCha8Rng::seed_from_u64(23);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Shade".to_string(), 40, 8));

        process_combat_events(
            &mut state,
            vec![
                CombatEvent::PlayerAttackBlocked {
                    weapon_needed: "Relic Blade".to_string(),
                },
                CombatEvent::PlayerAttack {
                    damage: 12,
                    was_crit: false,
                },
                CombatEvent::EnemyAttack { damage: 7 },
                CombatEvent::DamageReflected { damage: 3 },
                CombatEvent::RegenComplete { healed: 9 },
                CombatEvent::PlayerDiedInDungeon,
                CombatEvent::PlayerDied,
                CombatEvent::CombatRetreat {
                    zone_name: "Meadow".to_string(),
                    died: true,
                },
                CombatEvent::DungeonRetreat,
            ],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert_eq!(result.events.len(), 9);
        assert!(matches!(
            result.events[0],
            TickEvent::PlayerAttackBlocked { .. }
        ));
        assert!(matches!(
            result.events[1],
            TickEvent::PlayerAttack {
                damage: 12,
                was_crit: false,
                ..
            }
        ));
        assert!(matches!(
            result.events[2],
            TickEvent::EnemyAttack {
                damage: 7,
                ref enemy_name,
                ..
            } if enemy_name == "Shade"
        ));
        assert!(matches!(
            result.events[3],
            TickEvent::DamageReflected { damage: 3, .. }
        ));
        assert!(matches!(
            result.events[4],
            TickEvent::RegenComplete { healed: 9 }
        ));
        assert!(matches!(result.events[5], TickEvent::PlayerDiedInDungeon));
        assert!(matches!(result.events[6], TickEvent::PlayerDied));
        assert!(matches!(
            result.events[7],
            TickEvent::CombatRetreat {
                ref zone_name,
                died: true,
            } if zone_name == "Meadow"
        ));
        assert!(matches!(result.events[8], TickEvent::DungeonFailed));
    }

    #[test]
    fn collect_achievement_events_drains_queue_and_sets_dirty_flag() {
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let expected_name = crate::achievements::get_achievement_def(AchievementId::Level10)
            .unwrap()
            .name;

        achievements.unlock(AchievementId::Level10, Some("Hero".to_string()));

        collect_achievement_events(&mut achievements, &mut result);

        assert!(result.achievements_changed);
        assert!(matches!(
            result.events.as_slice(),
            [TickEvent::AchievementUnlocked { name }]
                if name == expected_name
        ));
        assert!(achievements.take_newly_unlocked().is_empty());
    }

    // ── process_dungeon_events ──────────────────────────────────────────────

    #[test]
    fn process_dungeon_events_noop_without_active_dungeon() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        process_dungeon_events(&mut state, 0.1, &haven_bonuses, &mut result, &mut rng);

        assert!(result.events.is_empty());
    }

    #[test]
    fn process_dungeon_events_treasure_room_entry_drops_item_and_salvages_stormglass() {
        use crate::dungeon::types::{Dungeon, DungeonSize, Room, RoomState, RoomType, DIR_RIGHT};
        use crate::items::generation::generate_item_with_rng;
        use crate::items::types::EquipmentSlot;

        let mut rng = ChaCha8Rng::seed_from_u64(99);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 20; // >= STORMGLASS_MIN_PRESTIGE_RANK
        state.zone_progression.current_zone_id = 5;

        // Pre-equip Mythic gear in every slot so the treasure item can never be
        // auto-equipped, forcing the Stormglass salvage branch deterministically
        // (auto_equip_if_better always refuses to replace a Mythic item).
        for slot in [
            EquipmentSlot::Weapon,
            EquipmentSlot::Armor,
            EquipmentSlot::Helmet,
            EquipmentSlot::Gloves,
            EquipmentSlot::Boots,
            EquipmentSlot::Amulet,
            EquipmentSlot::Ring,
        ] {
            let guard = generate_item_with_rng(slot, Rarity::Mythic, 999, &mut rng);
            state.equipment.set(slot, Some(guard));
        }

        let mut dungeon = Dungeon::new(DungeonSize::Small);
        dungeon.entrance_position = (0, 0);
        dungeon.boss_position = (4, 4);
        dungeon.player_position = (0, 0);
        dungeon.current_room_cleared = true;
        dungeon.move_timer = 10.0; // already well past ROOM_MOVE_INTERVAL

        let mut entrance = Room::new(RoomType::Entrance, (0, 0));
        entrance.state = RoomState::Current;
        entrance.connections[DIR_RIGHT] = true;
        dungeon.grid[0][0] = Some(entrance);

        let mut treasure = Room::new(RoomType::Treasure, (1, 0));
        treasure.state = RoomState::Revealed;
        dungeon.grid[0][1] = Some(treasure);

        state.active_dungeon = Some(dungeon);

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_dungeon_events(&mut state, 0.1, &haven_bonuses, &mut result, &mut rng);

        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::DungeonRoomEntered {
                room_type: RoomType::Treasure,
                ..
            }
        )));
        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::DungeonTreasureFound {
                equipped: false,
                ..
            }
        )));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassDiscovered)));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassSalvaged { .. })));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassDungeonCache { .. })));
        assert!(state.stormglass_discovered);
        assert!(state.stormglass > 0);
    }

    #[test]
    fn process_dungeon_events_treasure_room_equipped_item_skips_all_stormglass_branches() {
        use crate::dungeon::types::{Dungeon, DungeonSize, Room, RoomState, RoomType, DIR_RIGHT};

        let mut rng = ChaCha8Rng::seed_from_u64(100);
        let mut state = GameState::new("Hero".to_string(), 0);
        // Below the Stormglass gate and never discovered: both salvage branches
        // in process_dungeon_events must be skipped (false path of each `if`).
        state.prestige_rank = 0;
        state.zone_progression.current_zone_id = 5;
        // Fresh character has no equipment in any slot, so the treasure item
        // always auto-equips (better than nothing), forcing `equipped == true`.

        let mut dungeon = Dungeon::new(DungeonSize::Small);
        dungeon.entrance_position = (0, 0);
        dungeon.boss_position = (4, 4);
        dungeon.player_position = (0, 0);
        dungeon.current_room_cleared = true;
        dungeon.move_timer = 10.0;

        let mut entrance = Room::new(RoomType::Entrance, (0, 0));
        entrance.state = RoomState::Current;
        entrance.connections[DIR_RIGHT] = true;
        dungeon.grid[0][0] = Some(entrance);

        let mut treasure = Room::new(RoomType::Treasure, (1, 0));
        treasure.state = RoomState::Revealed;
        dungeon.grid[0][1] = Some(treasure);

        state.active_dungeon = Some(dungeon);

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_dungeon_events(&mut state, 0.1, &haven_bonuses, &mut result, &mut rng);

        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DungeonTreasureFound { equipped: true, .. })));
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassSalvaged { .. })));
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassDungeonCache { .. })));
        assert!(!state.stormglass_discovered);
        assert_eq!(state.stormglass, 0);
    }

    #[test]
    fn process_dungeon_events_treasure_room_prestige_rank_alone_unlocks_stormglass_cache() {
        use crate::dungeon::types::{Dungeon, DungeonSize, Room, RoomState, RoomType, DIR_RIGHT};

        let mut rng = ChaCha8Rng::seed_from_u64(101);
        let mut state = GameState::new("Hero".to_string(), 0);
        // Stormglass not yet discovered, but prestige rank alone clears the gate,
        // exercising the second disjunct of the `||` in the dungeon-cache check
        // (the equipped item skips the first, unequipped-item salvage check).
        state.prestige_rank = 20;
        state.zone_progression.current_zone_id = 5;

        let mut dungeon = Dungeon::new(DungeonSize::Small);
        dungeon.entrance_position = (0, 0);
        dungeon.boss_position = (4, 4);
        dungeon.player_position = (0, 0);
        dungeon.current_room_cleared = true;
        dungeon.move_timer = 10.0;

        let mut entrance = Room::new(RoomType::Entrance, (0, 0));
        entrance.state = RoomState::Current;
        entrance.connections[DIR_RIGHT] = true;
        dungeon.grid[0][0] = Some(entrance);

        let mut treasure = Room::new(RoomType::Treasure, (1, 0));
        treasure.state = RoomState::Revealed;
        dungeon.grid[0][1] = Some(treasure);

        state.active_dungeon = Some(dungeon);

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_dungeon_events(&mut state, 0.1, &haven_bonuses, &mut result, &mut rng);

        // Dungeon cache fires purely off the prestige-rank gate, independent of
        // whether the treasure item itself got salvaged.
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassDungeonCache { .. })));
        assert!(state.stormglass > 0);
    }

    // ── process_fishing_tick ─────────────────────────────────────────────────

    #[test]
    fn process_fishing_tick_returns_false_without_active_fishing() {
        let mut rng = ChaCha8Rng::seed_from_u64(2);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        let handled = process_fishing_tick(
            &mut state,
            &mut tick_counter,
            0.1,
            &haven_bonuses,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(!handled);
        assert_eq!(tick_counter, 0);
    }

    #[test]
    fn process_fishing_tick_casting_phase_emits_message_and_advances_to_waiting() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.active_fishing = Some(crate::fishing::FishingSession {
            spot_name: "Test Cove".to_string(),
            total_fish: 5,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: crate::fishing::FishingPhase::Casting,
        });
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        let handled = process_fishing_tick(
            &mut state,
            &mut tick_counter,
            0.1,
            &haven_bonuses,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(handled);
        assert_eq!(tick_counter, 1);
        assert!(matches!(
            state.active_fishing.as_ref().unwrap().phase,
            crate::fishing::FishingPhase::Waiting
        ));
        assert!(result.events.iter().any(
            |e| matches!(e, TickEvent::FishingMessage { message } if message.contains("waiting for a bite"))
        ));
    }

    #[test]
    fn process_fishing_tick_waiting_phase_emits_message_and_advances_to_reeling() {
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.active_fishing = Some(crate::fishing::FishingSession {
            spot_name: "Test Cove".to_string(),
            total_fish: 5,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: crate::fishing::FishingPhase::Waiting,
        });
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        process_fishing_tick(
            &mut state,
            &mut tick_counter,
            0.1,
            &haven_bonuses,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(matches!(
            state.active_fishing.as_ref().unwrap().phase,
            crate::fishing::FishingPhase::Reeling
        ));
        assert!(result.events.iter().any(
            |e| matches!(e, TickEvent::FishingMessage { message } if message.contains("Got a bite"))
        ));
    }

    #[test]
    fn process_fishing_tick_reeling_catches_fish_and_updates_play_time() {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.active_fishing = Some(crate::fishing::FishingSession {
            spot_name: "Test Cove".to_string(),
            total_fish: 100,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: crate::fishing::FishingPhase::Reeling,
        });
        let mut tick_counter = TICKS_PER_SECOND - 1;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();
        let play_time_before = state.play_time_seconds;

        let handled = process_fishing_tick(
            &mut state,
            &mut tick_counter,
            0.1,
            &haven_bonuses,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(handled);
        assert_eq!(tick_counter, 0);
        assert_eq!(state.play_time_seconds, play_time_before + 1);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::FishCaught { .. })));
    }

    #[test]
    fn process_fishing_tick_rank_up_fires_achievement_and_event() {
        let mut rng = ChaCha8Rng::seed_from_u64(11);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.fishing.rank = 1;
        state.fishing.fish_toward_next_rank =
            crate::fishing::types::FishingState::fish_required_for_rank(1) - 1;
        state.active_fishing = Some(crate::fishing::FishingSession {
            spot_name: "Rank Cove".to_string(),
            total_fish: 10,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: crate::fishing::FishingPhase::Reeling,
        });
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        process_fishing_tick(
            &mut state,
            &mut tick_counter,
            0.1,
            &haven_bonuses,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert_eq!(state.fishing.rank, 2);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::FishingRankUp { .. })));
    }

    #[test]
    fn process_fishing_tick_storm_leviathan_caught_sets_flag_and_achievement() {
        let mut rng = ChaCha8Rng::seed_from_u64(2024);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.fishing.rank = 40;
        state.fishing.leviathan_encounters = 10;
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        let mut caught = false;
        for _ in 0..5000 {
            state.active_fishing = Some(crate::fishing::FishingSession {
                spot_name: "Storm Cove".to_string(),
                total_fish: 1_000_000,
                fish_caught: Vec::new(),
                items_found: Vec::new(),
                ticks_remaining: 1,
                phase: crate::fishing::FishingPhase::Reeling,
            });
            let mut result = TickResult::default();
            process_fishing_tick(
                &mut state,
                &mut tick_counter,
                0.1,
                &haven_bonuses,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );
            if result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::StormLeviathanCaught))
            {
                caught = true;
                break;
            }
        }

        assert!(
            caught,
            "Storm Leviathan should be caught within 5000 attempts"
        );
        assert!(state.fishing.leviathan_caught);
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::StormLeviathan));
    }

    /// The account counts the same fish as the hero: one for each catch, and
    /// none for the message that ends the session.
    #[test]
    fn process_fishing_tick_end_of_session_counts_no_extra_fish() {
        for seed in 0..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let mut state = GameState::new("Hero".to_string(), 0);
            state.active_fishing = Some(crate::fishing::FishingSession {
                spot_name: "Last Cove".to_string(),
                total_fish: 1,
                fish_caught: Vec::new(),
                items_found: Vec::new(),
                ticks_remaining: 1,
                phase: crate::fishing::FishingPhase::Reeling,
            });
            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            process_fishing_tick(
                &mut state,
                &mut 0,
                0.1,
                &Haven::new().compute_bonuses(),
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            assert!(state.active_fishing.is_none(), "the session is over");
            assert_eq!(state.fishing.total_fish_caught, 1);
            assert_eq!(achievements.total_fish_caught, 1);
            let fish_events = result
                .events
                .iter()
                .filter(|e| matches!(e, TickEvent::FishCaught { .. }))
                .count();
            assert_eq!(fish_events, 1, "the end of a session is not a fish");
        }
    }

    /// Every catch counts, the Storm Leviathan and both fish of a double catch
    /// included.
    #[test]
    fn process_fishing_tick_counts_the_storm_leviathan() {
        let mut rng = ChaCha8Rng::seed_from_u64(2024);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.fishing.rank = 40;
        state.fishing.leviathan_encounters = 10;
        let mut achievements = Achievements::default();
        let mut haven_bonuses = Haven::new().compute_bonuses();
        haven_bonuses.double_fish_chance = 50.0;

        let mut leviathans = 0;
        for _ in 0..5000 {
            state.active_fishing = Some(crate::fishing::FishingSession {
                spot_name: "Storm Cove".to_string(),
                total_fish: 1_000_000,
                fish_caught: Vec::new(),
                items_found: Vec::new(),
                ticks_remaining: 1,
                phase: crate::fishing::FishingPhase::Reeling,
            });
            let mut result = TickResult::default();
            process_fishing_tick(
                &mut state,
                &mut 0,
                0.1,
                &haven_bonuses,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );
            leviathans += result
                .events
                .iter()
                .filter(|e| matches!(e, TickEvent::StormLeviathanCaught))
                .count();
        }

        assert!(leviathans > 0, "5000 catches must land the Leviathan");
        assert_eq!(
            achievements.total_fish_caught,
            state.fishing.total_fish_caught as u64
        );
    }

    /// Storm's End carries the name of the hero who earned it, also when the
    /// hero then stays in Zone 10 because the Expanse killed it before.
    #[test]
    fn storms_end_is_recorded_with_the_heros_name() {
        for cooldown in [0, 2] {
            let mut achievements = Achievements::default();
            achievements.unlock(AchievementId::TheStormbreaker, None);
            let mut state = GameState::new("Hero".to_string(), 0);
            let zones = &mut state.zone_progression;
            zones.current_zone_id = 10;
            zones.current_subzone_id = crate::zones::get_zone(10).unwrap().subzones.len() as u32;
            zones.fighting_boss = true;
            if cooldown > 0 {
                zones.death_retreat_zone = Some(11);
                zones.frontier_cooldown_cycles = cooldown;
            }

            let result = zones.on_boss_defeated_with_cap(20, &mut achievements, 11, 30, 0);
            assert_eq!(
                matches!(result, BossDefeatResult::FrontierBackoff { .. }),
                cooldown > 0
            );
            process_zone_achievements(&result, &mut achievements, "Hero");

            let record = &achievements.unlocked[&AchievementId::StormsEnd];
            assert_eq!(record.character_name.as_deref(), Some("Hero"));
        }
    }

    #[test]
    fn process_fishing_tick_can_find_item_while_catching() {
        let mut rng = ChaCha8Rng::seed_from_u64(55);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut tick_counter = 0u32;
        let mut achievements = Achievements::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        let mut found_item = false;
        for _ in 0..3000 {
            state.active_fishing = Some(crate::fishing::FishingSession {
                spot_name: "Item Cove".to_string(),
                total_fish: 1_000_000,
                fish_caught: Vec::new(),
                items_found: Vec::new(),
                ticks_remaining: 1,
                phase: crate::fishing::FishingPhase::Reeling,
            });
            let mut result = TickResult::default();
            process_fishing_tick(
                &mut state,
                &mut tick_counter,
                0.1,
                &haven_bonuses,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );
            if result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::FishingItemFound { .. }))
            {
                found_item = true;
                break;
            }
        }

        assert!(
            found_item,
            "Should find a fishing item within 3000 attempts"
        );
    }

    // ── process_combat_events ────────────────────────────────────────────────

    #[test]
    fn process_combat_events_enemy_died_awards_xp_and_processes_drops() {
        let mut rng = ChaCha8Rng::seed_from_u64(31);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Rat".to_string(), 10, 2));
        let kills_before = state.session_kills;

        process_combat_events(
            &mut state,
            vec![CombatEvent::EnemyDied { xp_gained: 250 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert_eq!(state.session_kills, kills_before + 1);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::EnemyDefeated { xp_gained: 250, .. })));
    }

    #[test]
    fn process_combat_events_enemy_died_in_dungeon_tracks_xp_and_clears_room() {
        let mut rng = ChaCha8Rng::seed_from_u64(32);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Rat".to_string(), 10, 2));
        let mut dungeon = crate::dungeon::generation::generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.xp_earned = 0;
        dungeon.current_room_cleared = false;
        state.active_dungeon = Some(dungeon);

        process_combat_events(
            &mut state,
            vec![CombatEvent::EnemyDied { xp_gained: 300 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        let dungeon = state.active_dungeon.as_ref().unwrap();
        assert_eq!(dungeon.xp_earned, 300);
        assert!(dungeon.current_room_cleared);
    }

    #[test]
    fn process_combat_events_elite_defeated_grants_key_in_dungeon() {
        let mut rng = ChaCha8Rng::seed_from_u64(33);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Guardian".to_string(), 100, 20));
        state.active_dungeon = Some(crate::dungeon::generation::generate_dungeon(
            10,
            0,
            1,
            &mut rand::rng(),
        ));

        process_combat_events(
            &mut state,
            vec![CombatEvent::EliteDefeated { xp_gained: 400 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(state.active_dungeon.as_ref().unwrap().has_key);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DungeonKeyFound)));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DungeonEliteDefeated { xp_gained: 400, .. })));
    }

    #[test]
    fn process_combat_events_elite_defeated_without_active_dungeon_awards_xp_only() {
        let mut rng = ChaCha8Rng::seed_from_u64(34);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Guardian".to_string(), 100, 20));
        // No active dungeon: the `if let Some(dungeon) = &mut state.active_dungeon`
        // guard in the EliteDefeated arm must take its false path.
        state.active_dungeon = None;

        process_combat_events(
            &mut state,
            vec![CombatEvent::EliteDefeated { xp_gained: 400 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(state.active_dungeon.is_none());
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DungeonKeyFound)));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DungeonEliteDefeated { xp_gained: 400, .. })));
    }

    #[test]
    fn process_combat_events_boss_enrage_maps_weapon_blocked_and_death_messages() {
        let mut rng = ChaCha8Rng::seed_from_u64(35);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        process_combat_events(
            &mut state,
            vec![
                CombatEvent::BossEnrage {
                    weapon_blocked: true,
                    enemy_name: "Storm Warden".to_string(),
                },
                CombatEvent::BossEnrage {
                    weapon_blocked: false,
                    enemy_name: "Storm Warden".to_string(),
                },
            ],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert_eq!(result.events.len(), 2);
        assert!(matches!(
            &result.events[0],
            TickEvent::BossEnrage { message } if message.contains("lack the weapon")
        ));
        assert!(matches!(
            &result.events[1],
            TickEvent::BossEnrage { message } if message.contains("Boss encounter reset")
        ));
    }

    #[test]
    fn process_combat_events_boss_defeated_in_dungeon_awards_bonus_xp_and_clears_dungeon() {
        let mut rng = ChaCha8Rng::seed_from_u64(41);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Dungeon Boss".to_string(), 500, 50));
        let mut dungeon = crate::dungeon::generation::generate_dungeon(10, 0, 1, &mut rand::rng());
        dungeon.xp_earned = 1000;
        state.active_dungeon = Some(dungeon);

        process_combat_events(
            &mut state,
            vec![CombatEvent::BossDefeated { xp_gained: 500 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(state.active_dungeon.is_none());
        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::DungeonBossDefeated {
                xp_gained: 500,
                total_xp,
                ..
            } if *total_xp > 2000
        )));
    }

    #[test]
    fn process_combat_events_boss_defeated_outside_dungeon_has_no_bonus_xp() {
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        state.combat_state.current_enemy = Some(Enemy::new("Field Boss".to_string(), 500, 50));

        process_combat_events(
            &mut state,
            vec![CombatEvent::BossDefeated { xp_gained: 777 }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::DungeonBossDefeated {
                xp_gained: 777,
                bonus_xp: 0,
                total_xp: 777,
                items_collected: 0,
                ..
            }
        )));
    }

    #[test]
    fn process_combat_events_subzone_boss_weapon_required_skips_event_but_still_awards_xp() {
        let mut rng = ChaCha8Rng::seed_from_u64(51);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        process_combat_events(
            &mut state,
            vec![CombatEvent::SubzoneBossDefeated {
                xp_gained: 300,
                result: BossDefeatResult::WeaponRequired {
                    weapon_name: "Stormbreaker",
                },
            }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::SubzoneBossDefeated { .. })));
        assert!(
            !result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::ItemDropped { .. })),
            "a boss that doesn't count as defeated gives no item"
        );
        assert_eq!(state.session_kills, 1);
    }

    #[test]
    fn process_combat_events_expanse_cycle_triggers_deep_discovery() {
        let mut rng = ChaCha8Rng::seed_from_u64(61);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 20; // >= DEEP_MIN_PRESTIGE_RANK
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        assert!(!deep.persistent.discovered);

        process_combat_events(
            &mut state,
            vec![CombatEvent::SubzoneBossDefeated {
                xp_gained: 300,
                result: BossDefeatResult::ExpanseCycle,
            }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(deep.persistent.discovered);
        assert!(result.deep_changed);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::DeepDiscovered)));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::SubzoneBossDefeated { .. })));
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::TheDeepDiscovered));
    }

    #[test]
    fn process_combat_events_z50_loom_zone_cycle_triggers_vessel_signal_discovery() {
        let mut rng = ChaCha8Rng::seed_from_u64(71);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();

        assert!(!state.vessel_signal_discovered);

        process_combat_events(
            &mut state,
            vec![CombatEvent::SubzoneBossDefeated {
                xp_gained: 300,
                result: BossDefeatResult::LoomZoneCycle { zone_id: 50 },
            }],
            &haven_bonuses,
            &mut achievements,
            &mut deep,
            false,
            &mut result,
            &mut rng,
        );

        assert!(state.vessel_signal_discovered);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::VesselSignalDiscovered)));
    }

    // ── process_item_drop ────────────────────────────────────────────────────

    #[test]
    fn process_item_drop_boss_drop_salvages_when_not_equipped() {
        use crate::items::generation::generate_item_with_rng;
        use crate::items::types::EquipmentSlot;

        let mut rng = ChaCha8Rng::seed_from_u64(81);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 20;
        state.zone_progression.current_zone_id = 3;

        for slot in [
            EquipmentSlot::Weapon,
            EquipmentSlot::Armor,
            EquipmentSlot::Helmet,
            EquipmentSlot::Gloves,
            EquipmentSlot::Boots,
            EquipmentSlot::Amulet,
            EquipmentSlot::Ring,
        ] {
            let guard = generate_item_with_rng(slot, Rarity::Mythic, 999, &mut rng);
            state.equipment.set(slot, Some(guard));
        }

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_item_drop(&mut state, Some(3), &haven_bonuses, &mut result, &mut rng);

        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::ItemDropped {
                equipped: false,
                from_boss: true,
                ..
            }
        )));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassDiscovered)));
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassSalvaged { .. })));
        assert!(state.stormglass_discovered);
        assert!(state.stormglass > 0);
    }

    #[test]
    fn process_item_drop_boss_drop_equipped_skips_salvage_even_when_stormglass_active() {
        let mut rng = ChaCha8Rng::seed_from_u64(83);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 20;
        state.zone_progression.current_zone_id = 10;

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_item_drop(&mut state, Some(10), &haven_bonuses, &mut result, &mut rng);

        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::ItemDropped { equipped: true, .. })));
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassSalvaged { .. })));
    }

    #[test]
    fn process_item_drop_boss_drop_without_stormglass_access_never_salvages() {
        use crate::items::generation::generate_item_with_rng;
        use crate::items::types::EquipmentSlot;

        let mut rng = ChaCha8Rng::seed_from_u64(82);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.zone_progression.current_zone_id = 10;
        // prestige_rank stays 0 (< STORMGLASS_MIN_PRESTIGE_RANK) and stormglass undiscovered.

        for slot in [
            EquipmentSlot::Weapon,
            EquipmentSlot::Armor,
            EquipmentSlot::Helmet,
            EquipmentSlot::Gloves,
            EquipmentSlot::Boots,
            EquipmentSlot::Amulet,
            EquipmentSlot::Ring,
        ] {
            let guard = generate_item_with_rng(slot, Rarity::Mythic, 999, &mut rng);
            state.equipment.set(slot, Some(guard));
        }

        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        process_item_drop(&mut state, Some(10), &haven_bonuses, &mut result, &mut rng);

        assert!(result.events.iter().any(|e| matches!(
            e,
            TickEvent::ItemDropped {
                equipped: false,
                ..
            }
        )));
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::StormglassSalvaged { .. })));
        assert!(!state.stormglass_discovered);
    }

    #[test]
    fn process_item_drop_mob_drop_eventually_fires_item_dropped_event() {
        let mut rng = ChaCha8Rng::seed_from_u64(84);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 50; // maxes the item drop chance
        state.zone_progression.current_zone_id = 3;
        state.zone_progression.fighting_boss = false;

        let haven_bonuses = Haven::new().compute_bonuses();

        // Drop chance capped at 25%; 100 tries gives P(never drops) ≈ 3e-13.
        let mut dropped = false;
        for _ in 0..100 {
            let mut result = TickResult::default();
            process_item_drop(&mut state, None, &haven_bonuses, &mut result, &mut rng);
            if result.events.iter().any(|e| {
                matches!(
                    e,
                    TickEvent::ItemDropped {
                        from_boss: false,
                        ..
                    }
                )
            }) {
                dropped = true;
                break;
            }
        }

        assert!(
            dropped,
            "Mob should eventually drop an item at max drop chance"
        );
    }

    // ── process_discoveries ──────────────────────────────────────────────────

    #[test]
    fn process_discoveries_dungeon_discovery_populates_active_dungeon() {
        let mut rng = ChaCha8Rng::seed_from_u64(101);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut discovered = false;

        for _ in 0..5000 {
            state.active_dungeon = None;
            let mut result = TickResult::default();
            process_discoveries(&mut state, &mut rng, &mut result);
            if result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::DungeonDiscovered { .. }))
            {
                discovered = true;
                break;
            }
        }

        assert!(
            discovered,
            "Dungeon should be discovered within 5000 attempts"
        );
        assert!(state.active_dungeon.is_some());
    }

    #[test]
    fn process_discoveries_fishing_discovery_populates_active_fishing() {
        let mut rng = ChaCha8Rng::seed_from_u64(111);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut discovered = false;

        for _ in 0..2000 {
            state.active_dungeon = None;
            state.active_fishing = None;
            let mut result = TickResult::default();
            process_discoveries(&mut state, &mut rng, &mut result);
            if result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::FishingSpotDiscovered { .. }))
            {
                discovered = true;
                break;
            }
        }

        assert!(
            discovered,
            "Fishing spot should be discovered within 2000 attempts"
        );
    }

    // ── process_zone_achievements ────────────────────────────────────────────

    #[test]
    fn process_zone_achievements_handles_all_boss_defeat_variants() {
        let mut achievements = Achievements::default();

        process_zone_achievements(
            &BossDefeatResult::ZoneComplete {
                old_zone: "Meadow",
                old_zone_id: 2,
                new_zone_id: 3,
            },
            &mut achievements,
            "Hero",
        );
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::Zone2Complete));

        process_zone_achievements(
            &BossDefeatResult::ZoneCompleteButGated {
                zone_name: "Wilds",
                old_zone_id: 4,
                required_prestige: 2,
            },
            &mut achievements,
            "Hero",
        );
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::Zone4Complete));

        process_zone_achievements(&BossDefeatResult::StormsEnd, &mut achievements, "Hero");
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::Zone10Complete));

        process_zone_achievements(&BossDefeatResult::ExpanseCycle, &mut achievements, "Hero");
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::BeyondInfinity));

        process_zone_achievements(
            &BossDefeatResult::FractureCycle { zone_id: 13 },
            &mut achievements,
            "Hero",
        );
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::FractureZone13));

        process_zone_achievements(
            &BossDefeatResult::LoomZoneCycle { zone_id: 35 },
            &mut achievements,
            "Hero",
        );
        // Zone 35 has no individual achievement mapping (table tops out at 30) —
        // should not panic, and should not unlock anything.
        assert!(achievements.take_newly_unlocked().is_empty());

        process_zone_achievements(
            &BossDefeatResult::FrontierBackoff {
                zone_id: 20,
                blocked_zone_id: 21,
            },
            &mut achievements,
            "Hero",
        );
        assert!(achievements
            .take_newly_unlocked()
            .contains(&AchievementId::FractureZone20));

        process_zone_achievements(
            &BossDefeatResult::SubzoneComplete { new_subzone_id: 2 },
            &mut achievements,
            "Hero",
        );
        assert!(achievements.take_newly_unlocked().is_empty());

        process_zone_achievements(
            &BossDefeatResult::WeaponRequired {
                weapon_name: "Stormbreaker",
            },
            &mut achievements,
            "Hero",
        );
        assert!(achievements.take_newly_unlocked().is_empty());
    }

    // ── track_passive_prestige_gain ──────────────────────────────────────────

    #[test]
    fn track_passive_prestige_gain_fires_achievement_when_rank_increases() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 5;
        let mut achievements = Achievements::default();

        track_passive_prestige_gain(&state, &mut achievements, 5);
        assert!(achievements.take_newly_unlocked().is_empty());

        track_passive_prestige_gain(&state, &mut achievements, 3);
        assert!(!achievements.take_newly_unlocked().is_empty());
    }

    // ── tick_vessel_whispers ─────────────────────────────────────────────────

    #[test]
    fn tick_vessel_whispers_noop_when_signal_not_discovered() {
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut result = TickResult::default();

        tick_vessel_whispers(&mut state, &mut result);

        assert!(result.events.is_empty());
    }

    #[test]
    fn tick_vessel_whispers_stop_once_the_departure_was_seen() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.vessel_signal_discovered = true;
        state.vessel_departure_seen = true;
        state.play_time_seconds = 10_000;
        let mut result = TickResult::default();

        tick_vessel_whispers(&mut state, &mut result);

        assert!(result.events.is_empty());
    }

    #[test]
    fn tick_vessel_whispers_emits_after_interval_elapses() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.vessel_signal_discovered = true;
        state.vessel_last_whisper_at = 0;
        state.play_time_seconds = crate::vessel::WHISPER_INTERVAL_SECONDS;
        let mut result = TickResult::default();

        tick_vessel_whispers(&mut state, &mut result);

        assert_eq!(state.vessel_last_whisper_at, state.play_time_seconds);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::VesselWhisper { .. })));
    }

    #[test]
    fn tick_vessel_whispers_does_not_fire_before_interval() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.vessel_signal_discovered = true;
        state.vessel_last_whisper_at = 0;
        state.play_time_seconds = crate::vessel::WHISPER_INTERVAL_SECONDS - 1;
        let mut result = TickResult::default();

        tick_vessel_whispers(&mut state, &mut result);

        assert!(result.events.is_empty());
    }

    // ── tick_challenge_ai ────────────────────────────────────────────────────

    #[test]
    fn tick_challenge_ai_noop_without_active_minigame() {
        let mut rng = ChaCha8Rng::seed_from_u64(121);
        let mut state = GameState::new("Hero".to_string(), 0);

        tick_challenge_ai(&mut state, &mut rng);

        assert!(state.active_minigame.is_none());
    }

    #[test]
    fn tick_challenge_ai_dispatches_to_each_minigame_variant() {
        use crate::challenges::{
            ChessDifficulty, ChessGame, GoDifficulty, GoGame, GomokuDifficulty, GomokuGame,
            MorrisDifficulty, MorrisGame, ShardFusionDifficulty, ShardFusionGame,
        };

        let mut rng = ChaCha8Rng::seed_from_u64(122);
        let mut state = GameState::new("Hero".to_string(), 0);

        state.active_minigame = Some(ActiveMinigame::Chess(Box::new(ChessGame::new(
            ChessDifficulty::Novice,
        ))));
        tick_challenge_ai(&mut state, &mut rng);

        state.active_minigame = Some(ActiveMinigame::Morris(MorrisGame::new(
            MorrisDifficulty::Novice,
        )));
        tick_challenge_ai(&mut state, &mut rng);

        state.active_minigame = Some(ActiveMinigame::Gomoku(GomokuGame::new(
            GomokuDifficulty::Novice,
        )));
        tick_challenge_ai(&mut state, &mut rng);

        state.active_minigame = Some(ActiveMinigame::Go(GoGame::new(GoDifficulty::Novice)));
        tick_challenge_ai(&mut state, &mut rng);

        state.active_minigame = Some(ActiveMinigame::ShardFusion(ShardFusionGame::new(
            ShardFusionDifficulty::Novice,
        )));
        tick_challenge_ai(&mut state, &mut rng);

        // Reaching here without panicking exercises every dispatch arm.
    }

    // ── tick_challenge_discovery ─────────────────────────────────────────────

    #[test]
    fn tick_challenge_discovery_skips_during_chrono_surge() {
        let mut rng = ChaCha8Rng::seed_from_u64(131);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.chrono_surge_active = true;
        state.prestige_rank = 5;
        let haven_bonuses = Haven::new().compute_bonuses();
        let mut result = TickResult::default();

        tick_challenge_discovery(&mut state, &haven_bonuses, &mut rng, &mut result);

        assert!(result.events.is_empty());
    }

    #[test]
    fn tick_challenge_discovery_eventually_discovers_a_challenge() {
        let mut rng = ChaCha8Rng::seed_from_u64(132);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 5;
        let haven_bonuses = Haven::new().compute_bonuses();

        let mut discovered = false;
        for _ in 0..3_000_000 {
            let mut result = TickResult::default();
            tick_challenge_discovery(&mut state, &haven_bonuses, &mut rng, &mut result);
            if result
                .events
                .iter()
                .any(|e| matches!(e, TickEvent::ChallengeDiscovered { .. }))
            {
                discovered = true;
                break;
            }
        }

        assert!(
            discovered,
            "A challenge should be discovered within 3,000,000 ticks"
        );
    }

    // ── sync_derived_stats ───────────────────────────────────────────────────

    #[test]
    fn sync_derived_stats_applies_prestige_ascension_and_sigil_hp_bonuses() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.derived_stats_dirty = true;
        state.prestige_rank = 20;
        state.ascension_level = 3;
        let enhancement = crate::enhancement::EnhancementProgress::new();
        let sigil_bonuses = SigilBonuses {
            max_hp_percent: 50.0,
            ..Default::default()
        };

        let ascension_mult = crate::ascension::ascension_combat_multiplier(state.ascension_level);
        sync_derived_stats(&mut state, &enhancement, &sigil_bonuses, ascension_mult);

        assert!(!state.derived_stats_dirty);
        assert!(state.combat_state.player_max_hp > state.cached_derived_stats.max_hp);
    }

    #[test]
    fn sync_derived_stats_skips_recalculation_and_bonus_branches_when_clean() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.derived_stats_dirty = false;
        let expected = state.cached_derived_stats.max_hp;
        let enhancement = crate::enhancement::EnhancementProgress::new();
        let sigil_bonuses = SigilBonuses::default();

        let ascension_mult = crate::ascension::ascension_combat_multiplier(state.ascension_level);
        sync_derived_stats(&mut state, &enhancement, &sigil_bonuses, ascension_mult);

        assert_eq!(state.combat_state.player_max_hp, expected);
    }

    // ── compute_merged_bonuses ───────────────────────────────────────────────

    #[test]
    fn compute_merged_bonuses_recomputes_and_caches_when_dirty() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.bonuses_dirty = true;
        let haven = Haven::new();

        let (haven_bonuses, sigil_bonuses) = compute_merged_bonuses(&haven, &mut state);

        assert!(!state.bonuses_dirty);
        assert_eq!(
            state.cached_haven_bonuses.drop_rate_percent,
            haven_bonuses.drop_rate_percent
        );
        assert_eq!(
            state.cached_sigil_bonuses.xp_percent,
            sigil_bonuses.xp_percent
        );
    }

    #[test]
    fn compute_merged_bonuses_returns_cached_values_when_not_dirty() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.bonuses_dirty = false;
        state.cached_haven_bonuses.drop_rate_percent = 42.0;
        let haven = Haven::new();

        let (haven_bonuses, _sigil_bonuses) = compute_merged_bonuses(&haven, &mut state);

        assert_eq!(haven_bonuses.drop_rate_percent, 42.0);
    }

    // ── run_combat ───────────────────────────────────────────────────────────

    #[test]
    fn run_combat_computes_power_rating_and_processes_events() {
        let mut rng = ChaCha8Rng::seed_from_u64(141);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.derived_stats_dirty = true;
        let enhancement = crate::enhancement::EnhancementProgress::new();
        let ascension_mult = crate::ascension::ascension_combat_multiplier(state.ascension_level);
        sync_derived_stats(
            &mut state,
            &enhancement,
            &SigilBonuses::default(),
            ascension_mult,
        );
        crate::core::game_logic::spawn_enemy_if_needed(&mut state, &mut rand::rng());
        state.combat_state.player_current_hp = state.combat_state.player_max_hp;

        let mut achievements = Achievements::default();
        let mut deep = crate::deep::DeepState::new();
        let loom = crate::loom::LoomState::new();
        let mut result = TickResult::default();
        let haven_bonuses = Haven::new().compute_bonuses();
        let sigil_bonuses = SigilBonuses::default();

        run_combat(
            &mut state,
            1.6, // exceeds ATTACK_INTERVAL_SECONDS, guaranteeing at least one swing
            &haven_bonuses,
            &sigil_bonuses,
            ascension_mult,
            &mut achievements,
            &mut deep,
            &loom,
            false,
            &mut result,
            &mut rng,
        );

        assert!(state.cached_power_rating > 0.0);
    }

    // ── update_play_time ─────────────────────────────────────────────────────

    #[test]
    fn update_play_time_increments_seconds_and_records_xp_sample() {
        let mut state = GameState::new("Hero".to_string(), 0);
        state.xp_this_second = 500;
        let mut tick_counter = TICKS_PER_SECOND - 1;
        let play_before = state.play_time_seconds;

        update_play_time(&mut state, &mut tick_counter);

        assert_eq!(tick_counter, 0);
        assert_eq!(state.play_time_seconds, play_before + 1);
        assert_eq!(state.xp_rate_samples.back(), Some(&500));
        assert_eq!(state.xp_this_second, 0);
    }

    /// Only seconds with a kill used to count, which made the rate five times
    /// too high at a kill every five seconds.
    #[test]
    fn xp_per_hour_counts_the_seconds_between_kills() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut tick_counter = 0;
        for tick in 0..100 * TICKS_PER_SECOND {
            if tick % (5 * TICKS_PER_SECOND) == 0 {
                crate::core::xp::apply_tick_xp(&mut rng, &mut state, 300.0);
            }
            update_play_time(&mut state, &mut tick_counter);
        }
        assert_eq!(state.xp_rate_samples.len(), 100);
        assert_eq!(state.xp_per_hour(), Some(300 / 5 * 3600));
    }

    #[test]
    fn update_play_time_does_not_increment_before_full_second() {
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut tick_counter = 0u32;
        let play_before = state.play_time_seconds;

        update_play_time(&mut state, &mut tick_counter);

        assert_eq!(tick_counter, 1);
        assert_eq!(state.play_time_seconds, play_before);
    }

    #[test]
    fn update_play_time_evicts_oldest_xp_sample_when_window_full() {
        let mut state = GameState::new("Hero".to_string(), 0);
        for _ in 0..crate::core::constants::XP_RATE_WINDOW_SECONDS {
            state.xp_rate_samples.push_back(0);
        }
        state.xp_this_second = 10;
        let mut tick_counter = TICKS_PER_SECOND - 1;

        update_play_time(&mut state, &mut tick_counter);

        assert_eq!(
            state.xp_rate_samples.len(),
            crate::core::constants::XP_RATE_WINDOW_SECONDS
        );
        assert_eq!(state.xp_rate_samples.back(), Some(&10));
    }

    // ── tick_haven_discovery / tick_soulforge_discovery ─────────────────────

    #[test]
    fn tick_haven_discovery_discovers_at_extreme_prestige() {
        let mut rng = ChaCha8Rng::seed_from_u64(151);
        let state = {
            let mut s = GameState::new("Hero".to_string(), 0);
            s.prestige_rank = 500_000; // pushes the (uncapped) discovery chance past 1.0
            s
        };
        let mut haven = Haven::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_haven_discovery(
            &state,
            &mut haven,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(haven.discovered);
        assert!(result.haven_changed);
        assert!(result.achievements_changed);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::HavenDiscovered)));
    }

    #[test]
    fn tick_haven_discovery_debug_mode_suppresses_achievement_flag() {
        let mut rng = ChaCha8Rng::seed_from_u64(152);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 500_000;
        let mut haven = Haven::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_haven_discovery(
            &state,
            &mut haven,
            &mut achievements,
            true,
            &mut result,
            &mut rng,
        );

        assert!(haven.discovered);
        assert!(!result.achievements_changed);
    }

    #[test]
    fn tick_haven_discovery_skips_when_dungeon_active() {
        let mut rng = ChaCha8Rng::seed_from_u64(153);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 500_000;
        state.active_dungeon = Some(crate::dungeon::generation::generate_dungeon(
            1,
            0,
            1,
            &mut rand::rng(),
        ));
        let mut haven = Haven::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_haven_discovery(
            &state,
            &mut haven,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(!haven.discovered);
    }

    #[test]
    fn tick_soulforge_discovery_discovers_at_extreme_prestige() {
        let mut rng = ChaCha8Rng::seed_from_u64(161);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 500_000;
        let mut enhancement = crate::enhancement::EnhancementProgress::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_soulforge_discovery(
            &state,
            &mut enhancement,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(enhancement.discovered);
        assert!(result.enhancement_changed);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::SoulforgeDiscovered)));
    }

    #[test]
    fn tick_soulforge_discovery_skips_when_fishing_active() {
        let mut rng = ChaCha8Rng::seed_from_u64(162);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.prestige_rank = 500_000;
        state.active_fishing = Some(crate::fishing::FishingSession {
            spot_name: "Cove".to_string(),
            total_fish: 5,
            fish_caught: Vec::new(),
            items_found: Vec::new(),
            ticks_remaining: 1,
            phase: crate::fishing::FishingPhase::Casting,
        });
        let mut enhancement = crate::enhancement::EnhancementProgress::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_soulforge_discovery(
            &state,
            &mut enhancement,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(!enhancement.discovered);
    }

    // ── tick_deep_missions ───────────────────────────────────────────────────

    #[test]
    fn tick_deep_missions_noop_before_discovery() {
        let mut rng = ChaCha8Rng::seed_from_u64(171);
        let state = GameState::new("Hero".to_string(), 0);
        let mut deep = crate::deep::DeepState::new();
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_deep_missions(
            &state,
            &mut deep,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(!result.deep_changed);
        assert!(result.events.is_empty());
    }

    #[test]
    fn tick_deep_missions_refreshes_pool_once_discovered() {
        let mut rng = ChaCha8Rng::seed_from_u64(172);
        let state = GameState::new("Hero".to_string(), 0);
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_deep_missions(
            &state,
            &mut deep,
            &mut achievements,
            false,
            &mut result,
            &mut rng,
        );

        assert!(result.deep_changed);
        assert!(!deep.session.available_missions.is_empty());
    }

    /// A discovered Deep whose frontier is Layer `frontier`, with an offer list
    /// that a first tick has already drawn up.
    fn deep_with_frontier(frontier: u32) -> crate::deep::DeepState {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.deepest_layer_reached = frontier;
        for layer in 1..frontier {
            deep.persistent.layer_record_mut(layer).cleared = true;
        }
        let _ = deep.persistent.layer_record_mut(frontier);
        deep.session.warband_marks = 5_000;
        deep_tick(&mut deep);
        deep
    }

    fn deep_tick(deep: &mut crate::deep::DeepState) -> TickResult {
        let mut result = TickResult::default();
        tick_deep_missions(
            &GameState::new("Hero".to_string(), 0),
            deep,
            &mut Achievements::default(),
            false,
            &mut result,
            &mut ChaCha8Rng::seed_from_u64(173),
        );
        result
    }

    #[test]
    fn running_construction_is_not_offered_again_and_does_not_save_every_tick() {
        use crate::deep::{Infrastructure, Mission, MissionStatus, MissionType};

        let mut deep = deep_with_frontier(2);
        let outpost = MissionType::Construction(Infrastructure::Outpost);
        deep.session.active_missions.push(Mission {
            id: 1,
            mission_type: outpost,
            layer: 1,
            squad: vec![],
            started_at: UtcTime::now(),
            ends_at: UtcTime::now() + SignedDuration::from_hours(2),
            events: vec![],
            pending_event_index: 0,
            status: MissionStatus::Active,
            result: None,
            is_first_orders: false,
            recommended_archetype: None,
        });

        assert!(deep_tick(&mut deep).deep_changed, "the offer is withdrawn");
        for _ in 0..10 {
            assert!(
                !deep_tick(&mut deep).deep_changed,
                "nothing happened, so nothing may be saved"
            );
        }
        let offers = &deep.session.available_missions;
        assert!(!offers
            .iter()
            .any(|m| m.layer == 1 && m.mission_type == outpost));
        assert_eq!(
            offers
                .iter()
                .filter(|m| matches!(m.mission_type, MissionType::Construction(_)))
                .count(),
            3,
            "the other three pieces stay on offer"
        );
    }

    /// A save from a time when opening the Gateway left Layer 30 uncleared.
    #[test]
    fn an_open_gateway_clears_layer_30_once_in_an_old_save() {
        use crate::deep::{MissionType, GATEWAY_LAYER};

        let mut deep = deep_with_frontier(GATEWAY_LAYER);
        let offered = |deep: &crate::deep::DeepState, layer, mission_type| {
            deep.session
                .available_missions
                .iter()
                .any(|m| m.layer == layer && m.mission_type == mission_type)
        };
        assert!(offered(
            &deep,
            GATEWAY_LAYER,
            MissionType::GatewayExpedition
        ));
        assert!(!offered(&deep, GATEWAY_LAYER, MissionType::Breakthrough));

        deep.persistent.gateway_opened = true;
        let saved = serde_json::to_string(&deep).unwrap();
        let mut deep: crate::deep::DeepState = serde_json::from_str(&saved).unwrap();
        let mut achievements = Achievements::default();
        let mut tick = |deep: &mut crate::deep::DeepState| {
            let mut result = TickResult::default();
            tick_deep_missions(
                &GameState::new("Hero".to_string(), 0),
                deep,
                &mut achievements,
                false,
                &mut result,
                &mut ChaCha8Rng::seed_from_u64(3),
            );
            (result, achievements.take_newly_unlocked())
        };

        let (result, unlocked) = tick(&mut deep);
        assert!(result.deep_changed && result.achievements_changed);
        assert!(unlocked.contains(&AchievementId::PowerCoreVI));
        assert_eq!(deep.persistent.frontier_layer(), GATEWAY_LAYER + 1);
        assert_eq!(deep.persistent.fracture_zone_cap, 30);
        assert!(deep.persistent.pending_fracture_region_unlock.is_some());
        for gone in [MissionType::GatewayExpedition, MissionType::Breakthrough] {
            assert!(!offered(&deep, GATEWAY_LAYER, gone));
        }
        assert!(offered(&deep, GATEWAY_LAYER + 1, MissionType::Breakthrough));

        deep.persistent.pending_fracture_region_unlock = None;
        let (result, unlocked) = tick(&mut deep);
        assert!(!result.deep_changed, "the list settles");
        assert!(unlocked.is_empty());
        assert!(deep.persistent.pending_fracture_region_unlock.is_none());
    }

    #[test]
    fn tick_deep_missions_breakthrough_success_unlocks_fracture_region() {
        use crate::deep::{
            MercArchetype, MercQuality, MercStatus, Mercenary, Mission, MissionStatus, MissionType,
        };

        let mut succeeded = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let state = GameState::new("Hero".to_string(), 0);
            let mut deep = crate::deep::DeepState::new();
            deep.persistent.discovered = true;

            let merc = Mercenary {
                id: 1,
                name: "Bruiser".to_string(),
                archetype: MercArchetype::Vanguard,
                power: 999_999,
                resilience: 999_999,
                expertise: 0,
                level: 1,
                missions_completed: 0,
                quality: MercQuality::Common,
                status: MercStatus::OnMission(1),
            };
            deep.session.roster.insert(merc.id, merc);

            let now = UtcTime::now();
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 3,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(4),
                ends_at: now - SignedDuration::from_secs(5),
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            deep.session.active_missions.push(mission);

            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            tick_deep_missions(
                &state,
                &mut deep,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            if deep.persistent.pending_fracture_region_unlock.is_some() {
                assert!(result.deep_changed);
                assert_eq!(deep.persistent.fracture_zone_cap, 14);
                assert!(result
                    .events
                    .iter()
                    .any(|e| matches!(e, TickEvent::DeepMissionComplete { .. })));
                assert!(achievements
                    .take_newly_unlocked()
                    .contains(&AchievementId::FirstBreakthrough));
                succeeded = true;
                break;
            }
        }

        assert!(
            succeeded,
            "An overpowered Breakthrough mission should succeed and unlock a fracture region within 20 seeds"
        );
    }

    #[test]
    fn tick_deep_missions_breakthrough_success_with_cap_already_satisfied_skips_region_unlock() {
        use crate::deep::{
            MercArchetype, MercQuality, MercStatus, Mercenary, Mission, MissionStatus, MissionType,
        };

        let mut succeeded = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let state = GameState::new("Hero".to_string(), 0);
            let mut deep = crate::deep::DeepState::new();
            deep.persistent.discovered = true;
            // Fracture cap already at (or above) the Red Fault region's end zone,
            // so the breakthrough's `new_cap > fracture_zone_cap` check must take
            // its false path even though a FractureRegion is found for this layer.
            deep.persistent.fracture_zone_cap = 14;

            let merc = Mercenary {
                id: 1,
                name: "Bruiser".to_string(),
                archetype: MercArchetype::Vanguard,
                power: 999_999,
                resilience: 999_999,
                expertise: 0,
                level: 1,
                missions_completed: 0,
                quality: MercQuality::Common,
                status: MercStatus::OnMission(1),
            };
            deep.session.roster.insert(merc.id, merc);

            let now = UtcTime::now();
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 3,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(4),
                ends_at: now - SignedDuration::from_secs(5),
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            deep.session.active_missions.push(mission);

            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            tick_deep_missions(
                &state,
                &mut deep,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            if achievements
                .take_newly_unlocked()
                .contains(&AchievementId::FirstBreakthrough)
            {
                assert!(deep.persistent.pending_fracture_region_unlock.is_none());
                assert_eq!(deep.persistent.fracture_zone_cap, 14);
                succeeded = true;
                break;
            }
        }

        assert!(
            succeeded,
            "An overpowered Breakthrough mission should succeed within 20 seeds"
        );
    }

    #[test]
    fn tick_deep_missions_gateway_expedition_success_fires_gateway_achievement() {
        use crate::deep::{
            GuildRank, MercArchetype, MercQuality, MercStatus, Mercenary, Mission, MissionStatus,
            MissionType, GATEWAY_LAYER,
        };

        let mut succeeded = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let state = GameState::new("Hero".to_string(), 0);
            let mut deep = crate::deep::DeepState::new();
            deep.persistent.discovered = true;
            deep.persistent.guild_rank = GuildRank::MAX;

            let merc = Mercenary {
                id: 1,
                name: "Vanguard".to_string(),
                archetype: MercArchetype::Vanguard,
                power: 999_999,
                resilience: 999_999,
                expertise: 0,
                level: 1,
                missions_completed: 0,
                quality: MercQuality::Common,
                status: MercStatus::OnMission(1),
            };
            deep.session.roster.insert(merc.id, merc);

            let now = UtcTime::now();
            let mission = Mission {
                id: 1,
                mission_type: MissionType::GatewayExpedition,
                layer: GATEWAY_LAYER,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(72),
                ends_at: now - SignedDuration::from_secs(5),
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            deep.session.active_missions.push(mission);

            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            tick_deep_missions(
                &state,
                &mut deep,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            if deep.persistent.gateway_opened {
                let unlocked = achievements.take_newly_unlocked();
                assert!(unlocked.contains(&AchievementId::GatewayOpened));
                // Opening the Gateway clears its layer, with all that follows.
                assert!(unlocked.contains(&AchievementId::PowerCoreVI));
                let cleared = |layer| deep.persistent.layer_record(layer).unwrap().cleared;
                assert!(cleared(GATEWAY_LAYER));
                assert_eq!(deep.persistent.fracture_zone_cap, 30);
                succeeded = true;
                break;
            }
        }

        assert!(
            succeeded,
            "An overpowered Gateway Expedition should succeed within 20 seeds"
        );
    }

    #[test]
    fn tick_deep_missions_breakthrough_at_non_fracture_layer_skips_region_lookup_body() {
        use crate::deep::{
            MercArchetype, MercQuality, MercStatus, Mercenary, Mission, MissionStatus, MissionType,
        };

        // Layer 1 doesn't map to any FractureRegion (regions start at layer 3),
        // so `FractureRegion::from_layer(1)` returns `None` and the whole
        // `if let Some(region) = ...` body must be skipped entirely.
        let mut succeeded = false;
        for seed in 0u64..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let state = GameState::new("Hero".to_string(), 0);
            let mut deep = crate::deep::DeepState::new();
            deep.persistent.discovered = true;

            let merc = Mercenary {
                id: 1,
                name: "Bruiser".to_string(),
                archetype: MercArchetype::Vanguard,
                power: 999_999,
                resilience: 999_999,
                expertise: 0,
                level: 1,
                missions_completed: 0,
                quality: MercQuality::Common,
                status: MercStatus::OnMission(1),
            };
            deep.session.roster.insert(merc.id, merc);

            let now = UtcTime::now();
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 1,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(4),
                ends_at: now - SignedDuration::from_secs(5),
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            deep.session.active_missions.push(mission);

            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            tick_deep_missions(
                &state,
                &mut deep,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            if achievements
                .take_newly_unlocked()
                .contains(&AchievementId::FirstBreakthrough)
            {
                assert!(deep.persistent.pending_fracture_region_unlock.is_none());
                assert_eq!(deep.persistent.fracture_zone_cap, 11);
                succeeded = true;
                break;
            }
        }

        assert!(
            succeeded,
            "An overpowered Breakthrough mission at layer 1 should succeed within 20 seeds"
        );
    }

    #[test]
    fn tick_deep_missions_weak_squad_yields_partial_and_failure_outcomes_with_casualties() {
        use crate::deep::{
            MercArchetype, MercQuality, MercStatus, Mercenary, Mission, MissionStatus, MissionType,
        };

        let mut saw_partial = false;
        let mut saw_failure = false;
        let mut saw_merc_lost = false;

        for seed in 0u64..80 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let state = GameState::new("Hero".to_string(), 0);
            let mut deep = crate::deep::DeepState::new();
            deep.persistent.discovered = true;

            let merc = Mercenary {
                id: 1,
                name: "Recruit".to_string(),
                archetype: MercArchetype::Scout,
                power: 1,
                resilience: 1,
                expertise: 0,
                level: 1,
                missions_completed: 0,
                quality: MercQuality::Common,
                status: MercStatus::OnMission(1),
            };
            deep.session.roster.insert(merc.id, merc);

            let now = UtcTime::now();
            let mission = Mission {
                id: 1,
                mission_type: MissionType::Breakthrough,
                layer: 7,
                squad: vec![1],
                started_at: now - SignedDuration::from_hours(12),
                ends_at: now - SignedDuration::from_secs(5),
                events: Vec::new(),
                pending_event_index: 0,
                status: MissionStatus::Active,
                result: None,
                is_first_orders: false,
                recommended_archetype: None,
            };
            deep.session.active_missions.push(mission);

            let mut achievements = Achievements::default();
            let mut result = TickResult::default();

            tick_deep_missions(
                &state,
                &mut deep,
                &mut achievements,
                false,
                &mut result,
                &mut rng,
            );

            for event in &result.events {
                if let TickEvent::DeepMissionComplete { message } = event {
                    if message.contains("(Partial Success)") {
                        saw_partial = true;
                    }
                    if message.contains("(Failure)") {
                        saw_failure = true;
                    }
                }
            }
            if achievements
                .take_newly_unlocked()
                .contains(&AchievementId::FirstMercLost)
            {
                saw_merc_lost = true;
            }

            if saw_partial && saw_failure && saw_merc_lost {
                break;
            }
        }

        assert!(saw_partial, "expected at least one Partial Success outcome");
        assert!(saw_failure, "expected at least one Failure outcome");
        assert!(
            saw_merc_lost,
            "expected at least one lost merc within 80 seeds"
        );
    }

    // ── tick_loom ────────────────────────────────────────────────────────────

    #[test]
    fn tick_loom_noop_before_gateway_opens() {
        let deep = crate::deep::DeepState::new();
        let mut loom = crate::loom::LoomState::new();
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(!loom.persistent.discovered);
        assert!(result.events.is_empty());
    }

    #[test]
    fn tick_loom_discovers_when_gateway_opens() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;
        let mut loom = crate::loom::LoomState::new();
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(loom.persistent.discovered);
        assert!(result.loom_changed);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::LoomDiscovered)));
    }

    #[test]
    fn tick_loom_skips_ticking_during_chrono_surge() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;
        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        let mut state = GameState::new("Hero".to_string(), 0);
        state.chrono_surge_active = true;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert_eq!(loom.persistent.advanced_to_ms, 0);
    }

    #[test]
    fn tick_loom_ticks_base_production_after_discovery() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;
        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        // The first tick starts the clock, so there is nothing to credit yet.
        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);
        assert!(loom.persistent.advanced_to_ms > 0);
        assert_eq!(loom.persistent.nodes[0].buffer, 0.0);

        loom.persistent.advanced_to_ms -= 100;
        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);
        assert!(loom.persistent.nodes[0].buffer > 0.0);
    }

    #[test]
    fn tick_loom_completes_pattern_and_initializes_wr_pr_conversion() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        loom.persistent.active_pattern = 0;
        loom.persistent.patterns = vec![crate::loom::WovenPattern {
            index: 0,
            name: "Test Pattern".to_string(),
            requirements: vec![crate::loom::PatternRequirement {
                resource: crate::loom::Resource::Ember,
                required_rate: 0.0,
                sustain_duration_secs: 0.01,
                sustained_secs: 0.0,
                completed: false,
                amount: 0.0,
                accumulated: 0.0,
            }],
            completed: false,
            flavor: String::new(),
            eternal: false,
        }];
        // Force a real wall-clock delta so the sustain timer clearly exceeds the
        // tiny requirement duration on the very next tick.
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 1000;

        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(loom.persistent.patterns[0].completed);
        assert!(result.loom_changed);
        assert_ne!(loom.persistent.wr_pr_last_granted_at, 0);
    }

    #[test]
    fn tick_loom_wr_pr_conversion_grants_pr_once_fill_period_has_elapsed() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::fixtures::loom_finished(7);

        // Last grant far enough in the past that `elapsed >= fill_secs` on this tick.
        let now_ts = clock::now_secs();
        loom.persistent.wr_pr_last_granted_at = now_ts - 1000;
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 100;

        let mut state = GameState::new("Hero".to_string(), 0);
        let prestige_before = state.prestige_rank;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(state.prestige_rank > prestige_before);
        assert!(result.loom_changed);
        assert!(loom.persistent.wr_pr_last_granted_at > now_ts - 1000);
        assert!(result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::WovenRealityPRGranted { .. })));
    }

    #[test]
    fn tick_loom_wr_pr_conversion_skips_grant_when_no_production_rate() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        loom.persistent.patterns = vec![crate::loom::WovenPattern {
            index: 0,
            name: "Already Done".to_string(),
            requirements: vec![],
            completed: true,
            flavor: String::new(),
            eternal: false,
        }];
        // No Woven Reality production has ever been recorded, so `wr_to_pr_per_hour`
        // resolves to 0 and the grant body (`if pr_per_hour > 0`) must be skipped.
        let now_ts = clock::now_secs();
        loom.persistent.wr_pr_last_granted_at = now_ts - 1000;
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 100;

        let mut state = GameState::new("Hero".to_string(), 0);
        let prestige_before = state.prestige_rank;
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert_eq!(state.prestige_rank, prestige_before);
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, TickEvent::WovenRealityPRGranted { .. })));
    }

    #[test]
    fn tick_loom_applies_time_warp_and_unlocks_neighbor_nodes() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);

        // Pre-fill Ember Spindle's buffer above the 50% neighbor-unlock threshold
        // so the fill-ratio gate is satisfied regardless of this tick's own
        // (warp-inflated) production.
        loom.persistent.nodes[crate::loom::NodeId::EmberSpindle.index()].buffer = 200.0;

        // A large time warp (branch at "loom.time_warp > 1.0") inflates a single
        // nominal 100ms tick into hours of wall-clock-equivalent progress, enough
        // to cross the 2.0-hour neighbor unlock threshold from a cold start.
        loom.time_warp = 100_000.0;
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 100;

        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(result.loom_changed);
        assert!(loom.graph_dirty);
        // Ember Spindle's two cycle-neighbors (Reflection Lens, Resonance Forge)
        // should both have unlocked in this single tick.
        assert!(loom.persistent.nodes[crate::loom::NodeId::ReflectionLens.index()].unlocked);
        assert!(loom.persistent.nodes[crate::loom::NodeId::ResonanceForge.index()].unlocked);
    }

    #[test]
    fn tick_loom_completes_shuttle_construction_and_merges_shuttle_output_into_rates() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);
        // Manually unlock Void Condenser too so the active shuttle below has a
        // producing source for its second input slot.
        loom.persistent.nodes[crate::loom::NodeId::VoidCondenser.index()].unlocked = true;

        // Shuttle #0: already built and active, pulling from both extractors.
        // Its output (ForgedLight) is not itself an extractor resource, so it
        // only ends up in the tick's merged `produced` map (and thus the loom's
        // rate trackers) via the shuttle_produced merge loop.
        let mut active_shuttle = crate::loom::Shuttle::new(
            crate::loom::Resource::Ember,
            crate::loom::Resource::VoidEssence,
            crate::loom::NodeNature::Heat,
            crate::loom::Resource::ForgedLight,
            1.0,
            1,
            vec![crate::loom::LoomNodeRef::Extractor(
                crate::loom::NodeId::EmberSpindle,
            )],
            vec![crate::loom::LoomNodeRef::Extractor(
                crate::loom::NodeId::VoidCondenser,
            )],
        );
        active_shuttle.under_construction = false;
        loom.persistent.shuttles.push(active_shuttle);

        // Shuttle #1: still under construction, but nearly done — a large time
        // warp on a single nominal tick pushes it over the finish line.
        let mut building_shuttle = crate::loom::Shuttle::new(
            crate::loom::Resource::Ember,
            crate::loom::Resource::VoidEssence,
            crate::loom::NodeNature::Heat,
            crate::loom::Resource::ForgedLight,
            1.0,
            1,
            vec![],
            vec![],
        );
        building_shuttle.under_construction = true;
        building_shuttle.construction_secs_remaining = 5.0;
        loom.persistent.shuttles.push(building_shuttle);

        loom.time_warp = 1_000.0;
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 100;

        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(
            result.loom_changed,
            "completing a shuttle should flag a save"
        );
        assert!(!loom.persistent.shuttles[1].under_construction);
        assert_eq!(loom.persistent.shuttles[1].construction_secs_remaining, 0.0);

        // The active shuttle's ForgedLight output only reaches the loom-level
        // rate trackers through the shuttle_produced merge in tick_loom.
        let forged_rate = loom
            .rate_trackers
            .get(&crate::loom::Resource::ForgedLight)
            .map(|t| t.rate_per_hour())
            .unwrap_or(0.0);
        assert!(
            forged_rate > 0.0,
            "expected ForgedLight production merged into rate trackers, got {forged_rate}"
        );
    }

    #[test]
    fn tick_loom_reaching_a_pattern_milestone_queues_it_for_consumption() {
        let mut deep = crate::deep::DeepState::new();
        deep.persistent.discovered = true;
        deep.persistent.gateway_opened = true;

        let mut loom = crate::loom::LoomState::new();
        crate::loom::complete_discovery(&mut loom);

        // Three already-completed patterns plus one about to complete this tick
        // lands exactly on completed_pattern_count() == 4, the ThreadWilds
        // milestone threshold.
        let mut patterns: Vec<crate::loom::WovenPattern> = (0..3)
            .map(|i| crate::loom::WovenPattern {
                index: i,
                name: format!("Done {i}"),
                requirements: vec![],
                completed: true,
                flavor: String::new(),
                eternal: false,
            })
            .collect();
        patterns.push(crate::loom::WovenPattern {
            index: 3,
            name: "Almost Done".to_string(),
            requirements: vec![crate::loom::PatternRequirement {
                resource: crate::loom::Resource::Ember,
                required_rate: 0.0,
                sustain_duration_secs: 0.01,
                sustained_secs: 0.0,
                completed: false,
                amount: 0.0,
                accumulated: 0.0,
            }],
            completed: false,
            flavor: String::new(),
            eternal: false,
        });
        loom.persistent.patterns = patterns;
        loom.persistent.active_pattern = 3;
        // Force a real wall-clock delta so the sustain timer clearly exceeds the
        // tiny requirement duration on the very next tick.
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 1000;

        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();

        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert!(loom.persistent.patterns[3].completed);
        assert_eq!(loom.persistent.completed_pattern_count(), 4);
        assert_eq!(
            loom.persistent.pending_pattern_milestones,
            vec![crate::loom::PatternMilestone::ThreadWilds]
        );
    }

    // ── tick_loom after time away ────────────────────────────────────────────

    const HOUR: i64 = 3600;

    /// Tick once with a finished Loom after `away` seconds without a tick.
    /// Returns the Prestige Ranks that this tick and the next ten pay.
    fn ranks_after(loom: &mut crate::loom::LoomState, away: i64) -> u64 {
        let now = UtcTime::now();
        loom.persistent.advanced_to_ms = now.as_millis() - away * 1000;
        loom.persistent.wr_pr_last_granted_at = now.as_secs() - away;
        ranks_from_ticks(loom)
    }

    fn ranks_from_ticks(loom: &mut crate::loom::LoomState) -> u64 {
        let deep = crate::deep::DeepState::new();
        let mut state = GameState::new("Hero".to_string(), 0);
        for _ in 0..11 {
            tick_loom(
                &deep,
                loom,
                &mut state,
                &mut Achievements::default(),
                &mut TickResult::default(),
            );
        }
        state.prestige_rank
    }

    #[test]
    fn tick_loom_pays_the_prestige_ranks_of_at_most_7_days() {
        // 50 units/hr make 75 PR/hr: one Prestige Rank every 48 seconds.
        let mut loom = crate::fixtures::loom_finished(7);
        assert_eq!(ranks_after(&mut loom, 8 * HOUR), 600);
        assert_eq!(ranks_after(&mut loom, 7 * 24 * HOUR), 12_600);
        assert_eq!(ranks_after(&mut loom, 10 * 24 * HOUR), 12_600);
        assert_eq!(ranks_from_ticks(&mut loom), 0, "paid again");
    }

    /// The Extractors were being upgraded the whole time, so the first tick
    /// back finds no Weave Rate, and later ones pay.
    #[test]
    fn tick_loom_forfeits_the_time_beyond_7_days_also_when_it_pays_late() {
        let mut loom = crate::fixtures::loom_finished(7);
        loom.persistent.nodes[0].upgrading = true;
        loom.persistent.nodes[0].upgrade_remaining_secs = 1e9;
        assert_eq!(ranks_after(&mut loom, 10 * 24 * HOUR), 0);
        loom.persistent.nodes[0].upgrading = false;
        loom.rate_trackers.clear();
        loom.persistent.advanced_to_ms -= 1000;
        assert_eq!(ranks_from_ticks(&mut loom), 12_600);
    }

    /// The last upgrade: 38 hours without Woven Reality. It pays the same
    /// whether the game was closed when production came back or open.
    #[test]
    fn tick_loom_pays_a_pause_the_same_with_the_game_open_or_closed() {
        // 131.25 units/hr: one Prestige Rank every 11 seconds.
        let pause = 38 * HOUR;
        let full = (pause / 11) as u64;

        let mut closed = crate::fixtures::loom_finished(20);
        let paid = ranks_after(&mut closed, pause);
        assert_eq!(paid, full);

        let mut open = crate::fixtures::loom_finished(20);
        open.persistent.nodes[0].upgrading = true;
        open.persistent.nodes[0].upgrade_remaining_secs = 1e9;
        assert_eq!(ranks_after(&mut open, pause), 0);
        open.persistent.nodes[0].upgrading = false;

        // The player watches: ticks of 100ms, for half a minute.
        let deep = crate::deep::DeepState::new();
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut paid_at = None;
        for tick in 0..300 {
            open.persistent.advanced_to_ms = UtcTime::now().as_millis() - 100;
            tick_loom(
                &deep,
                &mut open,
                &mut state,
                &mut Achievements::default(),
                &mut TickResult::default(),
            );
            if state.prestige_rank > 0 && paid_at.is_none() {
                paid_at = Some(tick);
                assert!(
                    state.prestige_rank.abs_diff(full) <= 1,
                    "{} ranks, not {full}",
                    state.prestige_rank
                );
            }
        }
        let paid_at = paid_at.expect("the pause was never paid");
        assert!((100..=250).contains(&paid_at), "paid at tick {paid_at}");
    }

    #[test]
    fn tick_loom_pays_a_second_hero_only_for_the_time_since_the_first_one() {
        let mut loom = crate::fixtures::loom_finished(7);
        assert_eq!(ranks_after(&mut loom, 24 * HOUR), 1_800);
        let lived = |loom: &crate::loom::LoomState| {
            loom.persistent.patterns[28].requirements[0].sustained_secs
        };
        let before = lived(&loom);
        // Whatever the second hero's own last save says.
        assert_eq!(ranks_from_ticks(&mut loom), 0);
        assert!(lived(&loom) - before < 5.0);
    }

    #[test]
    fn tick_loom_survives_a_clock_that_was_set_backwards() {
        let mut loom = crate::fixtures::loom_finished(7);
        assert_eq!(ranks_after(&mut loom, -3 * 24 * HOUR), 0);
        let now = clock::now_secs();
        assert!((now - loom.persistent.wr_pr_last_granted_at).abs() < 5);
        assert!((now * 1000 - loom.persistent.advanced_to_ms).abs() < 5_000);
    }

    #[test]
    fn tick_loom_reports_every_pattern_completed_during_time_away() {
        let deep = crate::deep::DeepState::new();
        let mut loom = crate::fixtures::loom_finished(7);
        // Four patterns are missing, among them the milestone at 4.
        for (i, pattern) in loom.persistent.patterns.iter_mut().enumerate() {
            pattern.completed = i > 3 && !pattern.eternal;
        }
        for pattern in &mut loom.persistent.patterns[4..28] {
            pattern.eternal = true; // out of the count
        }
        loom.persistent.active_pattern = 0;
        loom.persistent.advanced_to_ms = UtcTime::now().as_millis() - 13 * HOUR * 1000;
        let mut state = GameState::new("Hero".to_string(), 0);
        let mut achievements = Achievements::default();
        let mut result = TickResult::default();
        tick_loom(&deep, &mut loom, &mut state, &mut achievements, &mut result);

        assert_eq!(loom.persistent.completed_pattern_count(), 4);
        assert!(result.loom_changed);
        assert_eq!(state.cached_loom_zone_cap, 34);
        assert_eq!(
            loom.persistent.pending_pattern_milestones,
            vec![crate::loom::PatternMilestone::ThreadWilds]
        );
    }
}
