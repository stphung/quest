# Achievements: Delta

## MODIFIED Requirements

### Requirement: Achievement Categories, Count, and Scoring

The system SHALL define 257 achievements, each assigned to one of twelve browsing categories grouped under two acts — Act I · The Ascent (Combat, Level, Prestige, Progression, Challenges, Exploration, The Deep, Loom, Stats) and Act II · The Crossing (The Voyage, The Ferry, The Era) — and one point value drawn from a tiered scale of 5, 10, 25, 50, 100, 250, and 500 points. The achievement browser SHALL present an act selector above the category tabs, showing per-act unlocked/total and points summaries, with tab cycling scoped to the selected act and a single key toggling acts; the Act II label SHALL render dimmed while the Act 2 kill-switch is off (its rows remain visible and locked, per the visible-but-unearnable ruling). The achievement score SHALL be computed as the sum of the point values of all currently unlocked achievements, and the system SHALL also expose the unlocked/total count overall and per category and an overall unlock percentage. The score SHALL rise only as new achievements unlock and SHALL equal zero when none are unlocked.

#### Scenario: Score is the sum of unlocked points

- **WHEN** two achievements worth 5 and 25 points are unlocked and no others
- **THEN** the achievement score is 30

#### Scenario: Category counts reflect unlocks

- **WHEN** two Combat achievements are unlocked
- **THEN** the Combat category reports two unlocked out of its total, and categories with no unlocks report zero

#### Scenario: Acts partition the categories

- **WHEN** the browser's act selector is toggled
- **THEN** only the selected act's category tabs are shown, every category belongs to exactly one act, and cycling wraps within the act

## ADDED Requirements

### Requirement: God Item Forging Achievements

The system SHALL define one Progression achievement, worth 100 points each, for owning each God Item: Asprika, Sleipnir and Megingjord. Each SHALL unlock when the account first gains ownership, whether by forging or by adopting an already-worn item, and SHALL serve as the permanent record of that ownership.

#### Scenario: Forging unlocks the achievement

- **WHEN** a hero forges Sleipnir
- **THEN** the Sleipnir achievement unlocks with that hero's name and the achievement score rises by 100

#### Scenario: Meeting the requirement is not enough

- **WHEN** a God Item's requirement is met but it has not been forged
- **THEN** its achievement remains locked
