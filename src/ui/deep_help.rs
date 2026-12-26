//! Text of the [?] help pages of The Deep.
//!
//! The tables are built from the game's own constants, so they follow a balance
//! change by themselves. A page has room for [`HELP_ROWS`] lines of
//! [`HELP_COLS`] characters in a 60x24 terminal; longer text would be cut.

use crate::deep::squad::{
    EXPERTISE_MARKS_PERCENT, FAST_CLASS_TIME_PERCENT, MEDIC_HARM_PERCENT, OVERPOWERED_TIME_PERCENT,
    RECOMMENDED_CLASS_POWER_PERCENT, VANGUARD_HARM_PERCENT,
};
use crate::deep::types::EXTRA_SLOT_LAYER;
use crate::deep::{
    effective_concurrent_missions, familiarity_gain, guild_upgrade_cost, mission_duration_secs,
    promotion_cost_range, promotion_guild_rank_required, promotion_missions_required, texts,
    DeepView, FamiliarityLevel, GuildRank, Infrastructure, LayerTier, MercQuality, MissionType,
};

/// Characters per line in the narrowest panel.
#[cfg(test)]
const HELP_COLS: usize = 36;
/// Lines per page in a terminal of 24 rows.
#[cfg(test)]
const HELP_ROWS: usize = 20;

const QUALITIES: [MercQuality; 4] = [
    MercQuality::Common,
    MercQuality::Uncommon,
    MercQuality::Rare,
    MercQuality::Elite,
];

/// Reference content for the help page of one tab.
pub(super) fn help_content(view: DeepView) -> Vec<String> {
    match view {
        DeepView::Active => active_page(),
        DeepView::NewMission => deploy_page(),
        DeepView::Roster => roster_page(),
        DeepView::Infrastructure => layers_page(),
        DeepView::Recruit => recruit_page(),
        // Check-in events never happen in the game, so this view never opens.
        DeepView::EventResponse => Vec::new(),
    }
}

/// Collects fixed lines and table rows into one page.
#[derive(Default)]
struct Page(Vec<String>);

impl Page {
    fn text(mut self, lines: &[&str]) -> Self {
        self.0.extend(lines.iter().map(|l| l.to_string()));
        self
    }

    fn rows(mut self, rows: impl IntoIterator<Item = String>) -> Self {
        self.0.extend(rows);
        self
    }
}

fn active_page() -> Vec<String> {
    let ranks = (GuildRank::MIN.0..=GuildRank::MAX.0).map(|n| {
        let rank = GuildRank(n);
        let cost = match n {
            1 => None,
            _ => guild_upgrade_cost(GuildRank(n - 1)),
        };
        format!(
            "{n} {:<12}{:>5} {:>4} {:>5} {:>5}",
            rank.display_name(),
            rank.max_roster(),
            runs(rank),
            or_dash(rank.required_breakthrough_layer()),
            or_dash(cost),
        )
    });
    Page::default()
        .text(&[
            "THE DEEP \u{2014} Quick Reference",
            "",
            "Missions go on while the game is",
            "closed. Results wait for you.",
            "",
            "WARBAND MARKS",
            "Earned by missions. They pay for",
            "missions, recruits, promotions, and",
            "guild ranks.",
            "",
            "GUILD RANK    MERCS RUNS LAYER MARKS",
        ])
        .rows(ranks)
        .rows([format!(
            "Rank 1: 2 runs once Layer {EXTRA_SLOT_LAYER} is clear"
        )])
        .text(&[
            "Clear the Layer, pay the Marks, then",
            "press [G] on the Roster tab.",
            "All of this survives a prestige.",
        ])
        .0
}

/// Missions at once, as a range where clearing a Layer adds one.
fn runs(rank: GuildRank) -> String {
    let (min, max) = (
        effective_concurrent_missions(rank, 0),
        effective_concurrent_missions(rank, EXTRA_SLOT_LAYER),
    );
    if min == max {
        min.to_string()
    } else {
        format!("{min}-{max}")
    }
}

fn deploy_page() -> Vec<String> {
    let missions = [
        ("Supply Run", MissionType::SupplyRun, "none"),
        ("Recon", MissionType::Recon, "low"),
        ("Expedition", MissionType::Expedition, "medium"),
        ("Breakthrough", MissionType::Breakthrough, "high"),
        (
            "Construction",
            MissionType::Construction(Infrastructure::Outpost),
            "none",
        ),
        ("Gateway", MissionType::GatewayExpedition, "high"),
    ]
    .map(|(name, mission, risk)| {
        let hours = |tier| mission_duration_secs(tier, mission) / 3600;
        let (min, max) = (hours(LayerTier::Shallows), hours(LayerTier::Void));
        let hours = if min == max {
            min.to_string()
        } else {
            format!("{min}-{max}")
        };
        format!(
            "{name:<12}{hours:>5} {risk:>6} {:>11}",
            format!("+{}", familiarity_gain(mission))
        )
    });
    Page::default()
        .text(&["MISSION     HOURS   RISK FAMILIARITY"])
        .rows(missions)
        .text(&[
            "Deeper Layers take longer.",
            "Expedition earns the most Marks.",
            "Breakthrough opens the next Layer.",
            "Gateway clears Layer 30 in 72 hours.",
            "",
        ])
        .rows([
            "SQUAD POWER / RECOMMENDED".to_string(),
            format!("150% or more  95%, {OVERPOWERED_TIME_PERCENT}% less time"),
        ])
        .text(&[
            "100% to 149%  85-90% success",
            "75% to 99%    30% success, 20% fail",
            "Below 75%     no success, 50% fail",
            "The rest are partial successes.",
            "With no risk, a mission succeeds.",
        ])
        .rows([format!(
            "Recommended class adds {RECOMMENDED_CLASS_POWER_PERCENT}% Power"
        )])
        .0
}

fn roster_page() -> Vec<String> {
    let promotions = QUALITIES
        .into_iter()
        .filter_map(|from| Some((from, from.next()?)))
        .map(|(from, to)| {
            let (min, max) = promotion_cost_range(to);
            format!(
                "{:<13}{:>8} {:>5} {:>8}",
                quality_name(to),
                promotion_missions_required(from),
                promotion_guild_rank_required(to),
                format!("{min}-{max}")
            )
        });
    Page::default()
        .text(&[
            "MERCENARIES",
            "Power       Decides how missions end",
            "Resilience  Lowers the risk of harm,",
        ])
        .rows([
            format!("            {}", texts::resilience_note()),
            "Expertise   Best one in the squad:".to_string(),
            format!("            +{EXPERTISE_MARKS_PERCENT}% Marks per point"),
        ])
        .text(&[
            "",
            "LEVELS",
            "Level 2 takes 5 missions in all, and",
            "each later level 2 missions more.",
            "+3 Power, +2 Resilience. No maximum.",
            "",
            "INJURIES heal in 8-12 hours, or in",
            "12-16 if a Medic prevented a loss.",
            "",
            "PROMOTE TO   MISSIONS  RANK    MARKS",
        ])
        .rows(promotions)
        .text(&["[P] Promote   [G] Raise guild rank"])
        .0
}

fn layers_page() -> Vec<String> {
    let bands = [0u8, 25, 50, 75].map(|from| {
        let level = FamiliarityLevel::from_familiarity(from);
        let to = if from == 75 { 100 } else { from + 24 };
        format!(
            "{:<9}{:>6} {:>9} {:>9}",
            level.display_name(),
            format!("{from}-{to}"),
            percent(level.duration_factor()),
            percent(level.mark_yield_multiplier())
        )
    });
    Page::default()
        .text(&["FAMILIARITY  %      TIME     MARKS"])
        .rows(bands)
        .text(&["Every mission on a Layer adds some.", "", "INFRASTRUCTURE"])
        .rows([
            building(Infrastructure::Outpost, "Outpost", "-25% mission time"),
            building(
                Infrastructure::SupplyCache,
                "Supply Cache",
                "+75% Supply Run Marks",
            ),
            building(
                Infrastructure::Watchtower,
                "Watchtower",
                "+40 familiarity, once",
            ),
            building(Infrastructure::Bridge, "Bridge", "-2% time on deeper"),
        ])
        .text(&[
            "               Layers, up to -30%",
            "",
            "Missions go to the frontier and the",
            "two Layers before it. You can build",
            "on those two, one of each. Farther",
            "back only a Bridge still helps.",
        ])
        .0
}

/// One line per building, with the mark it has in the list of Layers.
fn building(infra: Infrastructure, name: &str, effect: &str) -> String {
    format!("{} {name:<13}{effect}", infra.icon())
}

fn recruit_page() -> Vec<String> {
    let qualities = QUALITIES.map(|quality| {
        let (min, max) = quality.cost_range();
        format!(
            "{:<10}{:>5} {:>10} {:>9}",
            quality_name(quality),
            format!("+{}", quality.flat_bonus()),
            format!("+{}", quality.flat_bonus() + quality.primary_bonus()),
            format!("{min}-{max}")
        )
    });
    Page::default()
        .text(&[
            "RECRUITING",
            "New recruits come every 24 hours, or",
            "when the last one is hired.",
            "Higher guild ranks bring more and",
            "better recruits. Arcanists come from",
            "Rank 2, Saboteurs from Rank 3.",
            "",
            "QUALITY   STATS MAIN STATS     MARKS",
        ])
        .rows(qualities)
        .text(&["", "CLASS     MAIN STATS   SQUAD, ONCE"])
        .rows([
            class(
                "Vanguard",
                "Power, Res.",
                &less(VANGUARD_HARM_PERCENT, "harm"),
            ),
            class(
                "Scout",
                "Res., Exp.",
                &less(FAST_CLASS_TIME_PERCENT, "time"),
            ),
            class("Medic", "Res., Exp.", &less(MEDIC_HARM_PERCENT, "harm*")),
            class("Arcanist", "Expertise", "more Marks"),
            class(
                "Saboteur",
                "Expertise",
                &less(FAST_CLASS_TIME_PERCENT, "time"),
            ),
        ])
        .text(&["* not Medics. Losses become injuries"])
        .0
}

/// One line per class: main stats, and what one of them does for a squad.
fn class(name: &str, stats: &str, effect: &str) -> String {
    format!("{name:<10}{stats:<13}{effect}")
}

fn less(percent: u32, of: &str) -> String {
    format!("-{percent}% {of}")
}

fn quality_name(quality: MercQuality) -> &'static str {
    match quality {
        MercQuality::Common => "Common",
        MercQuality::Uncommon => "Uncommon",
        MercQuality::Rare => "Rare",
        MercQuality::Elite => "Elite",
    }
}

fn or_dash(value: Option<u32>) -> String {
    value.map_or_else(|| "-".to_string(), |v| v.to_string())
}

/// A factor as a change in percent: 0.85 is `-15%`, 1.0 is `-`.
fn percent(factor: f64) -> String {
    match ((factor - 1.0) * 100.0).round() as i32 {
        0 => "-".to_string(),
        change => format!("{change:+}%"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABS: [DeepView; 5] = [
        DeepView::Infrastructure,
        DeepView::Active,
        DeepView::NewMission,
        DeepView::Roster,
        DeepView::Recruit,
    ];

    fn has_row(view: DeepView, words: &[&str]) {
        let page = help_content(view);
        assert!(
            page.iter()
                .any(|line| line.split_whitespace().eq(words.iter().copied())),
            "no line {words:?} in {page:#?}"
        );
    }

    #[test]
    fn help_pages_fit_a_24_row_terminal() {
        for view in TABS {
            let page = help_content(view);
            assert!(!page.is_empty());
            assert!(page.len() <= HELP_ROWS, "{view:?} has {} rows", page.len());
            for line in &page {
                let cols = line.chars().count();
                assert!(cols <= HELP_COLS, "{view:?}: {cols} columns in {line:?}");
            }
        }
    }

    /// The numbers of the `deep` spec, as a player reads them.
    #[test]
    fn help_pages_match_the_spec() {
        has_row(
            DeepView::Active,
            &["1", "Freelancers", "5", "1-2", "-", "-"],
        );
        has_row(DeepView::Active, &["2", "Company", "7", "2", "3", "200"]);
        has_row(
            DeepView::Active,
            &["5", "Vanguard", "15", "4", "19", "3000"],
        );

        has_row(
            DeepView::NewMission,
            &["Supply", "Run", "1-6", "none", "+2"],
        );
        has_row(DeepView::NewMission, &["Recon", "1-10", "low", "+5"]);
        has_row(
            DeepView::NewMission,
            &["Expedition", "3-30", "medium", "+15"],
        );
        has_row(DeepView::NewMission, &["Gateway", "72", "high", "+15"]);

        has_row(DeepView::Roster, &["Uncommon", "3", "2", "160-260"]);
        has_row(DeepView::Roster, &["Elite", "12", "4", "400-600"]);

        let layers = DeepView::Infrastructure;
        has_row(layers, &["Unknown", "0-24", "-", "-"]);
        has_row(layers, &["Mapped", "25-49", "-15%", "-"]);
        has_row(layers, &["Familiar", "50-74", "-30%", "+10%"]);
        has_row(layers, &["Mastered", "75-100", "-45%", "+25%"]);

        has_row(DeepView::Recruit, &["Common", "+0", "+0", "50-80"]);
        has_row(DeepView::Recruit, &["Rare", "+4", "+6", "130-200"]);
        has_row(DeepView::Recruit, &["Elite", "+8", "+12", "200-300"]);
    }

    /// Claims of the older design that the pages used to make (#881).
    #[test]
    fn help_pages_drop_the_older_design() {
        let all = TABS.map(|v| help_content(v).join("\n")).join("\n");
        for claim in [
            "Resets",
            "Prestige Rank",
            "Light",
            "Severe",
            "Max level",
            "XP",
            "+50%",
        ] {
            assert!(!all.contains(claim), "still says {claim:?}");
        }
    }
}
