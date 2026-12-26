//! Maps [`TickEvent`]s to ticker messages and damage numbers.
//!
//! This is a binary-only module (not part of `lib.rs`) because it bridges
//! pure game-logic events from [`core::tick`] to what the screen shows.

use crate::combat::types::{DamageFlash, DAMAGE_FLASH_DURATION};
use crate::core::game_state::{GameState, TickerEntry, TickerSegment};
use crate::core::tick::TickEvent;
use crate::items::types::Rarity;
use crate::ui::rarity_color;
use crate::zones::BossDefeatResult;
use ratatui::style::Color;

/// Flags returned from apply_tick_events indicating which discovery overlays to show.
pub struct TickEventFlags {
    pub haven_discovered: bool,
    pub soulforge_discovered: bool,
    pub stormglass_discovered: bool,
    pub deep_discovered: bool,
    pub loom_discovered: bool,
    pub vessel_signal_discovered: bool,
    pub fracture_region_unlocked: Option<crate::zones::FractureRegion>,
    pub pattern_milestone_reached: Option<crate::loom::PatternMilestone>,
}

/// Maps tick events to ticker messages and damage numbers.
/// Returns flags indicating which discovery events were present.
pub fn apply_tick_events(game_state: &mut GameState, events: &[TickEvent]) -> TickEventFlags {
    let mut haven_discovered = false;
    let mut soulforge_discovered = false;
    let mut stormglass_discovered = false;
    let mut deep_discovered = false;
    let mut loom_discovered = false;
    let mut vessel_signal_discovered = false;
    let mut fracture_region_unlocked = None;
    let mut pattern_milestone_reached = None;
    for event in events {
        match event {
            TickEvent::PlayerAttack { damage, was_crit } => {
                let (text, color, bold) = if *was_crit {
                    (format!("\u{2605}{}\u{2605}", damage), Color::Yellow, true)
                } else {
                    (format!("-{}", damage), Color::Green, false)
                };
                game_state
                    .combat_state
                    .enemy_damage_floats
                    .push(DamageFlash {
                        text,
                        color,
                        bold,
                        remaining: DAMAGE_FLASH_DURATION,
                    });
            }
            TickEvent::PlayerAttackBlocked { .. } => {
                game_state
                    .combat_state
                    .enemy_damage_floats
                    .push(DamageFlash {
                        text: "BLOCK".to_string(),
                        color: Color::DarkGray,
                        bold: false,
                        remaining: DAMAGE_FLASH_DURATION,
                    });
            }
            TickEvent::EnemyAttack { damage, .. } => {
                game_state
                    .combat_state
                    .player_damage_floats
                    .push(DamageFlash {
                        text: format!("-{}", damage),
                        color: Color::Red,
                        bold: false,
                        remaining: DAMAGE_FLASH_DURATION,
                    });
            }
            TickEvent::DamageReflected { damage } => {
                game_state
                    .combat_state
                    .enemy_damage_floats
                    .push(DamageFlash {
                        text: format!("\u{1f4a5}{}", damage),
                        color: Color::Magenta,
                        bold: false,
                        remaining: DAMAGE_FLASH_DURATION,
                    });
            }
            TickEvent::RegenComplete { healed } => {
                game_state
                    .combat_state
                    .player_damage_floats
                    .push(DamageFlash {
                        text: format!("+{}", healed),
                        color: Color::Green,
                        bold: false,
                        remaining: DAMAGE_FLASH_DURATION,
                    });
            }
            TickEvent::BossEnrage { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1f525}",
                    text: "Boss Enraged!".to_string(),
                    color: Color::Red,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::PlayerDied => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2620}",
                    text: "Slain!".to_string(),
                    color: Color::Red,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::PlayerDiedInDungeon => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2620}",
                    text: "Slain!".to_string(),
                    color: Color::Red,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::ItemDropped {
                item_name,
                rarity,
                tier,
                ilvl,
                power,
                equipped,
                slot: _,
                stats: _,
                from_boss: _,
            } => {
                let rc = rarity_color(*rarity);
                let tc = crate::ui::tier_color(*tier);
                let mut segs = vec![
                    TickerSegment {
                        text: format!("{} ", rarity.name()),
                        color: rc,
                    },
                    TickerSegment {
                        text: format!("T{}", tier),
                        color: tc,
                    },
                    TickerSegment {
                        text: format!(" {}", item_name),
                        color: rc,
                    },
                    TickerSegment {
                        text: format!(" Z{}", ilvl / 10),
                        color: Color::DarkGray,
                    },
                    TickerSegment {
                        text: format!(" \u{26A1}{}", power),
                        color: Color::Cyan,
                    },
                ];
                if *equipped {
                    segs.push(TickerSegment {
                        text: " \u{1F528}".to_string(),
                        color: rc,
                    });
                }
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2694}",
                    text: String::new(),
                    color: rc,
                    bold: *tier >= 7
                        || matches!(rarity, Rarity::Epic | Rarity::Legendary | Rarity::Mythic),
                    segments: Some(segs),
                });
            }
            TickEvent::SubzoneBossDefeated { result, .. } => {
                // Push zone advancement to ticker
                match result {
                    BossDefeatResult::SubzoneComplete { .. } => {
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F5FA}",
                            text: "New Area!".to_string(),
                            color: Color::Cyan,
                            bold: false,
                            segments: None,
                        });
                    }
                    BossDefeatResult::ZoneComplete {
                        old_zone: _,
                        new_zone_id,
                        ..
                    } => {
                        let zone_name = crate::zones::get_zone(*new_zone_id)
                            .map(|z| z.name)
                            .unwrap_or("???");
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F5FA}",
                            text: format!("Zone: {}!", zone_name),
                            color: Color::Cyan,
                            bold: true,
                            segments: None,
                        });
                    }
                    BossDefeatResult::ZoneCompleteButGated {
                        zone_name,
                        required_prestige,
                        ..
                    } => {
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F512}",
                            text: format!("{} cleared! P{} needed", zone_name, required_prestige),
                            color: Color::DarkGray,
                            bold: false,
                            segments: None,
                        });
                    }
                    BossDefeatResult::StormsEnd => {
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F5FA}",
                            text: "All Zones Conquered!".to_string(),
                            color: Color::Yellow,
                            bold: true,
                            segments: None,
                        });
                    }
                    BossDefeatResult::ExpanseCycle => {
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F5FA}",
                            text: "Expanse Cycles!".to_string(),
                            color: Color::Cyan,
                            bold: false,
                            segments: None,
                        });
                    }
                    BossDefeatResult::FrontierBackoff {
                        blocked_zone_id, ..
                    } => {
                        let blocked_name = crate::zones::get_zone(*blocked_zone_id)
                            .map(|z| z.name)
                            .unwrap_or("Unknown");
                        game_state.ticker.push(TickerEntry {
                            icon: "\u{1F6E1}",
                            text: format!("Regrouping before {}!", blocked_name),
                            color: Color::DarkGray,
                            bold: false,
                            segments: None,
                        });
                    }
                    _ => {} // WeaponRequired doesn't go to ticker
                }
            }
            TickEvent::DungeonTreasureFound {
                item_name,
                rarity,
                tier,
                ilvl,
                power,
                equipped,
            } => {
                let rc = rarity_color(*rarity);
                let tc = crate::ui::tier_color(*tier);
                let mut segs = vec![
                    TickerSegment {
                        text: format!("{} ", rarity.name()),
                        color: rc,
                    },
                    TickerSegment {
                        text: format!("T{}", tier),
                        color: tc,
                    },
                    TickerSegment {
                        text: format!(" {}", item_name),
                        color: rc,
                    },
                    TickerSegment {
                        text: format!(" Z{}", ilvl / 10),
                        color: Color::DarkGray,
                    },
                    TickerSegment {
                        text: format!(" \u{26A1}{}", power),
                        color: Color::Cyan,
                    },
                ];
                if *equipped {
                    segs.push(TickerSegment {
                        text: " \u{1F528}".to_string(),
                        color: rc,
                    });
                }
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F48E}",
                    text: String::new(),
                    color: rc,
                    bold: *tier >= 7
                        || matches!(rarity, Rarity::Epic | Rarity::Legendary | Rarity::Mythic),
                    segments: Some(segs),
                });
            }
            TickEvent::DungeonKeyFound => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F5DD}",
                    text: "Key found!".to_string(),
                    color: Color::Yellow,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::DungeonBossDefeated { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F451}",
                    text: "Dungeon Boss!".to_string(),
                    color: Color::Magenta,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DungeonEliteDefeated { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2694}",
                    text: "Elite!".to_string(),
                    color: Color::Magenta,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::DungeonCompleted { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F3F0}",
                    text: "Dungeon Complete!".to_string(),
                    color: Color::Magenta,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DungeonFailed => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F480}",
                    text: "Dungeon failed".to_string(),
                    color: Color::Red,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::FishingItemFound { item_name, .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F41F}",
                    text: item_name.clone(),
                    color: Color::Cyan,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::FishingRankUp { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F3A3}",
                    text: "Rank Up!".to_string(),
                    color: Color::Cyan,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::FishCaught {
                fish_name, rarity, ..
            } => {
                let text = format!("{} {}", fish_name, rarity.name());
                let color = rarity_color(*rarity);
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F41F}",
                    text,
                    color,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::StormLeviathanCaught => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F409}",
                    text: "You caught the Storm Leviathan!".to_string(),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::ChallengeDiscovered { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F3B2}",
                    text: "New Challenge!".to_string(),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DungeonDiscovered { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F3F0}",
                    text: "Dungeon Found!".to_string(),
                    color: Color::Magenta,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::FishingSpotDiscovered { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F41F}",
                    text: "Fishing Spot Found!".to_string(),
                    color: Color::Cyan,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::AchievementUnlocked { name } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F3C6}",
                    text: name.clone(),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::HavenDiscovered => {
                haven_discovered = true;
            }
            TickEvent::SoulforgeDiscovered => {
                soulforge_discovered = true;
            }
            TickEvent::StormglassDiscovered => {
                stormglass_discovered = true;
            }
            TickEvent::DeepDiscovered => {
                deep_discovered = true;
            }
            TickEvent::VesselSignalDiscovered => {
                // Act 2 kill-switch: the flag still persists on GameState
                // (set in tick_stages), but nothing is shown while disabled.
                if crate::vessel::act2_enabled() {
                    vessel_signal_discovered = true;
                    game_state.ticker.push(TickerEntry {
                        icon: "\u{2726}",
                        text: "A signal from beyond".to_string(),
                        color: Color::Rgb(150, 120, 200),
                        bold: true,
                        segments: None,
                    });
                }
            }
            TickEvent::VesselWhisper { message } => {
                if crate::vessel::act2_enabled() {
                    game_state.ticker.push(TickerEntry {
                        icon: "\u{2726}",
                        text: (*message).to_string(),
                        color: Color::Rgb(120, 90, 160),
                        bold: false,
                        segments: None,
                    });
                }
            }
            TickEvent::DeepMissionComplete { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F4DC}",
                    text: "Mission Complete!".to_string(),
                    color: Color::Cyan,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DeepEventPending { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{26A1}",
                    text: "Deep Event!".to_string(),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DeepMercInjured { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1FA79}",
                    text: "Merc Injured".to_string(),
                    color: Color::Yellow,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::DeepMercLost { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1FAA6}",
                    text: "Merc Lost!".to_string(),
                    color: Color::Red,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DeepBreakthrough { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2B50}",
                    text: "Breakthrough!".to_string(),
                    color: Color::Magenta,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::DeepGuildRankUp { .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2694}",
                    text: "Guild Rank Up!".to_string(),
                    color: Color::Cyan,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::StormglassSalvaged {
                item_name, amount, ..
            } => {
                let sg_color = Color::Rgb(100, 180, 255);
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F48E}",
                    text: format!("Salvaged {} \u{2192} +{} SG", item_name, amount),
                    color: sg_color,
                    bold: false,
                    segments: None,
                });
            }
            TickEvent::StormglassDungeonCache { amount } => {
                let sg_color = Color::Rgb(100, 180, 255);
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F48E}",
                    text: format!("Found {} Stormglass!", amount),
                    color: sg_color,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::FractureRegionUnlocked { region, .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F30B}",
                    text: region.unlock_ticker_text().to_string(),
                    color: Color::Magenta,
                    bold: true,
                    segments: None,
                });
                fracture_region_unlocked = Some(*region);
            }
            TickEvent::Ascended { level } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2728}",
                    text: format!("Ascension {}!", level),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::LeveledUp { new_level } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{2B06}",
                    text: format!("Level {}!", new_level),
                    color: Color::Green,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::CombatRetreat { zone_name, .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1f3c3}",
                    text: format!("Overwhelmed! You retreat to {}...", zone_name),
                    color: Color::Yellow,
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::PowerCoreGranted { core_name } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{26A1}",
                    text: format!("{} Core!", core_name),
                    color: Color::Rgb(255, 165, 0),
                    bold: true,
                    segments: None,
                });
            }
            TickEvent::LoomDiscovered => {
                loom_discovered = true;
            }
            TickEvent::PatternMilestoneReached { milestone, .. } => {
                game_state.ticker.push(TickerEntry {
                    icon: "\u{1F9F5}",
                    text: milestone.unlock_ticker_text().to_string(),
                    color: Color::Cyan,
                    bold: true,
                    segments: None,
                });
                pattern_milestone_reached = Some(*milestone);
            }
            // Nothing on screen announces these.
            TickEvent::EnemyDefeated { .. }
            | TickEvent::DungeonRoomEntered { .. }
            | TickEvent::DungeonBossUnlocked
            | TickEvent::FishingMessage { .. }
            | TickEvent::WovenRealityPRGranted { .. } => {}
        }
    }
    TickEventFlags {
        haven_discovered,
        soulforge_discovered,
        stormglass_discovered,
        deep_discovered,
        loom_discovered,
        vessel_signal_discovered,
        fracture_region_unlocked,
        pattern_milestone_reached,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vessel_events() -> Vec<TickEvent> {
        vec![
            TickEvent::VesselSignalDiscovered,
            TickEvent::VesselWhisper {
                message: crate::vessel::whisper_message(0),
            },
        ]
    }

    #[test]
    fn storm_leviathan_catch_is_announced_in_the_ticker() {
        let mut state = GameState::new("Hero".to_string(), 0);

        apply_tick_events(&mut state, &[TickEvent::StormLeviathanCaught]);

        assert_eq!(state.ticker.len(), 1);
        for _ in 0..10 {
            state.ticker.tick(); // it comes in from the right
        }
        let visible = state.ticker.visible_entries(80);
        let (entry, _) = visible[0];
        assert!(entry.text.contains("Storm Leviathan"), "{}", entry.text);
        assert!(entry.bold);
    }

    /// The only ticker entry after `event`: its icon, its base color, whether it
    /// is bold, and its segments.
    fn item_entry(event: TickEvent) -> (&'static str, Color, bool, Vec<(String, Color)>) {
        let mut state = GameState::new("Hero".to_string(), 0);
        apply_tick_events(&mut state, &[event]);
        assert_eq!(state.ticker.len(), 1);
        for _ in 0..10 {
            state.ticker.tick(); // it comes in from the right
        }
        let visible = state.ticker.visible_entries(200);
        let (entry, _) = visible[0];
        assert_eq!(entry.text, "", "the segments hold the text");
        let segments = entry.segments.as_ref().unwrap();
        let segments = segments.iter().map(|s| (s.text.clone(), s.color));
        (entry.icon, entry.color, entry.bold, segments.collect())
    }

    #[test]
    fn found_items_are_announced_in_the_ticker() {
        // Rarity, tier and equipped, then whether the entry is bold.
        for (rarity, tier, equipped, bold) in [
            (Rarity::Common, 0, false, false),
            (Rarity::Rare, 6, true, false),
            (Rarity::Magic, 7, false, true),
            (Rarity::Epic, 1, true, true),
            (Rarity::Legendary, 9, false, true),
            (Rarity::Mythic, 2, true, true),
        ] {
            let item_name = "Test Blade".to_string();
            let dropped = TickEvent::ItemDropped {
                item_name: item_name.clone(),
                rarity,
                tier,
                ilvl: 125,
                power: 42,
                equipped,
                slot: "Weapon".to_string(),
                stats: "+8 STR".to_string(),
                from_boss: false,
            };
            let treasure = TickEvent::DungeonTreasureFound {
                item_name,
                rarity,
                tier,
                ilvl: 125,
                power: 42,
                equipped,
            };
            let color = rarity_color(rarity);
            let mut segments = vec![
                (format!("{} ", rarity.name()), color),
                (format!("T{tier}"), crate::ui::tier_color(tier)),
                (" Test Blade".to_string(), color),
                (" Z12".to_string(), Color::DarkGray),
                (" \u{26A1}42".to_string(), Color::Cyan),
            ];
            if equipped {
                segments.push((" \u{1F528}".to_string(), color));
            }
            assert_eq!(
                item_entry(dropped),
                ("\u{2694}", color, bold, segments.clone())
            );
            assert_eq!(item_entry(treasure), ("\u{1F48E}", color, bold, segments));
        }
    }

    /// While Act 2 is dark-shipped, the vessel events must map to NOTHING —
    /// no ticker entry, no discovery flag. (The persistent
    /// `vessel_signal_discovered` GameState flag is set elsewhere, in
    /// tick_stages, deliberately unconditionally.)
    #[test]
    fn vessel_events_map_to_nothing_while_dark_shipped() {
        assert!(
            !crate::vessel::act2_enabled(),
            "this test assumes Act 2 is dark-shipped in this run"
        );
        let mut state = GameState::new("Hero".to_string(), 0);
        let ticker_before = state.ticker.len();

        let flags = apply_tick_events(&mut state, &vessel_events());

        assert!(!flags.vessel_signal_discovered, "no discovery modal queued");
        assert_eq!(state.ticker.len(), ticker_before, "no ticker entries");
    }

    /// Self-skipping flag-ON smoke test: a green no-op in ordinary (dark)
    /// runs; actually exercised by the dedicated `QUEST_ACT2=1 cargo test
    /// flag_on` step in CI / scripts/ci-checks.sh, which reruns the built
    /// test binaries in a fresh process where the OnceLock caches the flag ON.
    #[test]
    fn flag_on_vessel_events_map_to_ticker_and_discovery_flag() {
        if !crate::vessel::act2_enabled() {
            return;
        }
        let mut state = GameState::new("Hero".to_string(), 0);
        let ticker_before = state.ticker.len();

        let flags = apply_tick_events(&mut state, &vessel_events());

        assert!(
            flags.vessel_signal_discovered,
            "the discovery flag surfaces so main.rs can queue the modal"
        );
        assert_eq!(
            state.ticker.len(),
            ticker_before + 2,
            "the signal and the whisper each push a ticker entry"
        );
    }
}
