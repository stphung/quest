//! Power Cores data model: per-layer passive PR generation system.
//!
//! Each Power Core is unlocked by clearing a specific Deep layer milestone achievement.
//! Once unlocked, a core passively generates prestige ranks over time at a fixed rate.
//! State is persisted as part of `DeepPersistent` in `~/.quest/deep.json`.

use crate::achievements::{AchievementId, Achievements};

/// Static definition of a Power Core.
#[derive(Debug, Clone)]
pub struct PowerCoreDef {
    /// The achievement that unlocks this core.
    pub achievement_id: AchievementId,
    /// Display name of the core.
    pub name: &'static str,
    /// Prestige ranks granted per day (86400 seconds).
    pub pr_per_day: u64,
    /// Deep layer required to unlock this core.
    pub required_layer: u32,
}

/// All Power Core definitions, indexed by Power Core achievement milestones.
pub const ALL_POWER_CORES: &[PowerCoreDef] = &[
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreI,
        name: "Red Fault",
        pr_per_day: 2,
        required_layer: 3,
    },
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreII,
        name: "Mirror Scar",
        pr_per_day: 3,
        required_layer: 7,
    },
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreIII,
        name: "Black Mouth",
        pr_per_day: 5,
        required_layer: 12,
    },
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreIV,
        name: "Hollow Throne",
        pr_per_day: 8,
        required_layer: 18,
    },
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreV,
        name: "Wailing Reach",
        pr_per_day: 12,
        required_layer: 25,
    },
    PowerCoreDef {
        achievement_id: AchievementId::PowerCoreVI,
        name: "Origin Wound",
        pr_per_day: 18,
        required_layer: 30,
    },
];

/// Look up the static definition for a given achievement ID.
///
/// Returns `None` if `id` does not correspond to any Power Core.
pub fn get_power_core_def(id: AchievementId) -> Option<&'static PowerCoreDef> {
    ALL_POWER_CORES.iter().find(|def| def.achievement_id == id)
}

/// Return all Power Core definitions whose unlock achievement has been earned.
pub fn get_unlocked_cores(achievements: &Achievements) -> Vec<&'static PowerCoreDef> {
    ALL_POWER_CORES
        .iter()
        .filter(|def| achievements.is_unlocked(def.achievement_id))
        .collect()
}

/// Seconds required for a core to fill once and grant 1 PR.
///
/// `fill_duration_secs = 86400 / pr_per_day`
pub fn fill_duration_secs(pr_per_day: u64) -> i64 {
    86400 / pr_per_day as i64
}

/// Fill ratio of a power core progress bar in the range [0.0, 1.0].
///
/// `elapsed` is the number of seconds since the last grant.
/// `fill_secs` is the number of seconds per cycle (from `fill_duration_secs`).
/// Returns 1.0 when fully filled (ready to grant).
pub fn fill_ratio(elapsed: i64, fill_secs: i64) -> f64 {
    if fill_secs > 0 {
        (elapsed.max(0) as f64 / fill_secs as f64).min(1.0)
    } else {
        1.0
    }
}

/// Format the time remaining until a power core grants its next PR.
///
/// When `ratio >= 1.0` (core ready), returns `"Ready!"`.
/// When `hours > 0`, returns `"Xh Ym"`.
/// Otherwise returns `"Ym"`.
#[allow(dead_code)] // Used only by tests
pub fn format_core_time_remaining(remaining_secs: i64, ratio: f64) -> String {
    if ratio >= 1.0 {
        "Ready!".to_string()
    } else {
        let remaining = remaining_secs.max(0) as u64;
        let hours = remaining / 3600;
        let mins = (remaining % 3600) / 60;
        if hours > 0 {
            format!("{}h {}m", hours, mins)
        } else {
            format!("{}m", mins)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_power_cores_have_nonzero_rate() {
        for def in ALL_POWER_CORES {
            assert!(
                def.pr_per_day > 0,
                "Power Core '{}' has pr_per_day == 0",
                def.name
            );
        }
    }

    #[test]
    fn all_power_cores_have_nonempty_name() {
        for def in ALL_POWER_CORES {
            assert!(
                !def.name.is_empty(),
                "Power Core for {:?} has empty name",
                def.achievement_id
            );
        }
    }

    #[test]
    fn six_power_cores_defined() {
        assert_eq!(ALL_POWER_CORES.len(), 6);
    }

    #[test]
    fn get_power_core_def_finds_known_id() {
        let def = get_power_core_def(AchievementId::PowerCoreI);
        assert!(def.is_some());
        let def = def.unwrap();
        assert_eq!(def.name, "Red Fault");
        assert_eq!(def.pr_per_day, 2);
    }

    #[test]
    fn get_power_core_def_returns_none_for_unrelated_id() {
        // SlayerI is not a power core achievement
        let def = get_power_core_def(AchievementId::SlayerI);
        assert!(def.is_none());
    }

    #[test]
    fn fill_duration_secs_correct_for_one_pr_per_day() {
        assert_eq!(fill_duration_secs(1), 86400);
    }

    #[test]
    fn fill_duration_secs_correct_for_six_pr_per_day() {
        assert_eq!(fill_duration_secs(6), 14400); // 4h
    }

    #[test]
    fn all_cores_unique_achievement_ids() {
        let mut seen = std::collections::HashSet::new();
        for def in ALL_POWER_CORES {
            assert!(
                seen.insert(def.achievement_id),
                "Duplicate achievement_id {:?} in ALL_POWER_CORES",
                def.achievement_id
            );
        }
    }

    #[test]
    fn get_unlocked_cores_returns_empty_with_no_achievements() {
        let achievements = Achievements::default();
        let cores = get_unlocked_cores(&achievements);
        assert!(cores.is_empty());
    }

    #[test]
    fn fill_ratio_zero_at_start() {
        assert_eq!(fill_ratio(0, 100), 0.0);
    }

    #[test]
    fn fill_ratio_half_way() {
        assert!((fill_ratio(50, 100) - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn fill_ratio_caps_at_one() {
        assert_eq!(fill_ratio(150, 100), 1.0);
        assert_eq!(fill_ratio(100, 100), 1.0);
    }

    #[test]
    fn fill_ratio_clamps_negative_elapsed_to_zero() {
        assert_eq!(fill_ratio(-50, 100), 0.0);
    }

    #[test]
    fn fill_ratio_returns_one_when_fill_secs_zero_or_negative() {
        assert_eq!(fill_ratio(50, 0), 1.0);
        assert_eq!(fill_ratio(50, -10), 1.0);
    }

    #[test]
    fn format_core_time_remaining_ready_when_ratio_at_least_one() {
        assert_eq!(format_core_time_remaining(0, 1.0), "Ready!");
        assert_eq!(format_core_time_remaining(100, 1.5), "Ready!");
    }

    #[test]
    fn format_core_time_remaining_shows_hours_and_minutes() {
        // 2h 30m = 9000s
        assert_eq!(format_core_time_remaining(9000, 0.5), "2h 30m");
    }

    #[test]
    fn format_core_time_remaining_shows_minutes_only_under_an_hour() {
        assert_eq!(format_core_time_remaining(600, 0.5), "10m");
    }

    #[test]
    fn format_core_time_remaining_clamps_negative_remaining_to_zero() {
        assert_eq!(format_core_time_remaining(-100, 0.5), "0m");
    }

    #[test]
    fn core_definitions_ascending_pr_rate() {
        // Each successive core should grant at least as many PR/day as the previous.
        for window in ALL_POWER_CORES.windows(2) {
            assert!(
                window[1].pr_per_day >= window[0].pr_per_day,
                "Core '{}' ({} PR/day) is not >= preceding core '{}' ({} PR/day)",
                window[1].name,
                window[1].pr_per_day,
                window[0].name,
                window[0].pr_per_day,
            );
        }
    }
}
