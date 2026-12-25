# Ascension Specification

## Purpose

Ascension is a per-character prestige sink that trades Prestige Rank for a permanent combat power multiplier across ten tiers (I–X). Each tier multiplies the player's outgoing damage, defensive value, and maximum HP by a single shared factor. Tiers I–VI are gated by progress into the Deep, while the endgame tiers VII–X are gated by completed Woven Patterns instead. This capability defines the tier ceiling, the cost table, the multiplier curve, the eligibility gates, how the player ascends, how the multiplier enters combat, and how the earned level persists.

## Requirements

### Requirement: Ascension Level Range and Sequential Progression

The system SHALL track a per-character Ascension level that starts at 0 (no ascension) and never exceeds a maximum of 10. Ascension SHALL be purchased one tier at a time — a purchase always targets the level immediately above the current one — and once level 10 is reached no further ascension is possible. At level 0 the combat multiplier SHALL be exactly 1.0x (no effect).

#### Scenario: New character starts unascended

- **WHEN** a character is first created
- **THEN** its Ascension level is 0 and its Ascension combat multiplier is 1.0x

#### Scenario: Purchase advances exactly one tier

- **WHEN** a character at Ascension level N (N < 10) successfully ascends
- **THEN** the Ascension level becomes N + 1, not any higher tier in a single action

#### Scenario: Maximum tier blocks further ascension

- **WHEN** a character already at Ascension level 10 attempts to ascend
- **THEN** the attempt is rejected as already at the maximum level and the level is unchanged

### Requirement: Prestige Rank Cost Table

The system SHALL charge Prestige Rank to ascend, deducting the full cost of the target tier on success. The cost to reach each tier SHALL be exactly: I = 35 PR, II = 65 PR, III = 120 PR, IV = 200 PR, V = 325 PR, VI = 500 PR, VII = 1,500 PR, VIII = 4,000 PR, IX = 8,000 PR, X = 15,000 PR. Each cost is charged independently per tier (not cumulatively), so reaching Ascension VI from scratch costs 1,245 PR in total across the six purchases, and reaching Ascension X costs 29,745 PR across all ten.

#### Scenario: Cost is deducted on a successful ascension

- **WHEN** a character with sufficient Prestige Rank ascends from level 2 to level 3
- **THEN** exactly 120 Prestige Rank is deducted and the level becomes 3

#### Scenario: Endgame tier costs

- **WHEN** a character ascends into the Loom-gated tiers
- **THEN** the costs are 1,500 PR for VII, 4,000 PR for VIII, 8,000 PR for IX, and 15,000 PR for X

#### Scenario: Insufficient Prestige Rank blocks the purchase

- **WHEN** a character's current Prestige Rank is less than the target tier's cost
- **THEN** the ascension is rejected for insufficient Prestige Rank, no Prestige Rank is spent, and the level is unchanged

### Requirement: Ascension Combat Multiplier Curve

The system SHALL derive a single combat multiplier from the Ascension level. For levels 1 through 6 the multiplier SHALL be 2 raised to the level (2x, 4x, 8x, 16x, 32x, 64x). For levels 7 and above the multiplier SHALL be 64 times 1.5 raised to (level − 6), yielding 96x at VII, 144x at VIII, 216x at IX, and 324x at X. Level 0 SHALL yield 1.0x.

#### Scenario: Doubling tiers I through VI

- **WHEN** the Ascension level is 1, 2, 3, 4, 5, or 6
- **THEN** the multiplier is 2x, 4x, 8x, 16x, 32x, or 64x respectively

#### Scenario: Diminishing endgame tiers VII through X

- **WHEN** the Ascension level is 7, 8, 9, or 10
- **THEN** the multiplier is 96x, 144x, 216x, or 324x respectively

### Requirement: Deep Layer Gates for Tiers I–VI

The system SHALL require a cleared Deep Layer to ascend into tiers I through VI. The Layer that has to be cleared SHALL be exactly: I → Layer 3, II → Layer 7, III → Layer 12, IV → Layer 18, V → Layer 25, VI → Layer 30. The dialog calls the deepest cleared Layer "reached". Tiers VII and above SHALL have no Deep Layer gate.

#### Scenario: Deep gate not yet met

- **WHEN** a character with enough Prestige Rank for Ascension IV has cleared the Deep only down to Layer 15
- **THEN** the ascension is rejected because the required Layer 18 has not been cleared, and no Prestige Rank is spent

#### Scenario: Deep gate satisfied

- **WHEN** a character has cleared at least the required Deep Layer for the target tier and meets its Prestige Rank cost
- **THEN** the Deep gate does not block the ascension

#### Scenario: Endgame tiers ignore the Deep gate

- **WHEN** a character ascends into tier VII or higher
- **THEN** no Deep Layer requirement is checked

### Requirement: Woven Pattern Gates for Tiers VII–X

The system SHALL require a minimum count of completed Woven Patterns to ascend into the endgame tiers VII through X. The required completed pattern count SHALL be exactly: VII → 8 patterns, VIII → 16 patterns, IX → 22 patterns, X → 28 patterns. Tiers I through VI SHALL have no Woven Pattern gate.

#### Scenario: Pattern gate not yet met

- **WHEN** a character with enough Prestige Rank for Ascension X has completed only 27 Woven Patterns
- **THEN** the ascension is rejected because 28 completed patterns are required, and no Prestige Rank is spent

#### Scenario: Pattern gate satisfied

- **WHEN** a character has completed at least the required number of Woven Patterns for the target endgame tier and meets its Prestige Rank cost
- **THEN** the Woven Pattern gate does not block the ascension

#### Scenario: Early tiers ignore the pattern gate

- **WHEN** a character ascends into any tier from I through VI
- **THEN** no completed Woven Pattern count is required

### Requirement: Eligibility Evaluation and Failure Reporting

The system SHALL allow an ascension only when the maximum level is not yet reached, the current Prestige Rank covers the target tier's cost, the Deep Layer gate (tiers I–VI) is satisfied, and the Woven Pattern gate (tiers VII–X) is satisfied. The Ascension dialog SHALL show the cost and the gate of the next tier next to what the player has, and SHALL mark each one as met or not met, so the player sees every missing requirement before trying. A rejected attempt SHALL leave both the Ascension level and the Prestige Rank balance unchanged; the dialog stays open and no further message appears. Prestige Rank is only deducted when all applicable checks pass.

#### Scenario: All conditions satisfied yields success

- **WHEN** the target tier is at or below level 10, the Prestige Rank cost is affordable, and every applicable gate is met
- **THEN** the Prestige Rank cost is deducted, the Ascension level advances by one, and the resulting multiplier is reported

#### Scenario: Every missing requirement is visible

- **WHEN** a character lacks the Prestige Rank cost and also fails a gate
- **THEN** the dialog marks both the cost and the gate as not met, and confirming changes nothing

#### Scenario: No partial state change on rejection

- **WHEN** any eligibility check fails
- **THEN** neither the Ascension level nor the Prestige Rank balance is modified

### Requirement: Multiplier Application to Damage, Defense, and HP

The system SHALL apply the Ascension combat multiplier, as one and the same factor, to the hero's damage, defense, and maximum HP. `combat` says at which step it enters damage and defense. It SHALL multiply maximum HP after the prestige flat-HP addition and before the maximum HP bonus from Storm Sigils. A multiplier of 1.0 (Ascension level 0) SHALL leave all three quantities unchanged. The multiplier SHALL NOT change experience, item drops, attack speed, HP regeneration time, or the chance or multiplier of a critical hit.

#### Scenario: Damage is scaled before enemy defense

- **WHEN** a player attack resolves at an Ascension multiplier greater than 1.0
- **THEN** the multiplier is applied to the post-flat-damage value before the enemy's defense is subtracted and before any critical hit multiplier

#### Scenario: Defense is scaled before subtraction

- **WHEN** an enemy attack resolves at an Ascension multiplier greater than 1.0
- **THEN** the player's combined base and flat defense is multiplied by the Ascension multiplier before being subtracted from the enemy's damage

#### Scenario: Maximum HP is scaled

- **WHEN** the Ascension multiplier is 2x, and the hero has 100 HP from attributes and equipment, 20 flat HP from prestige, and a Storm Sigil that gives 10% maximum HP
- **THEN** the hero's maximum HP is 264, which is (100 + 20) × 2 × 1.10

#### Scenario: Unascended character is unaffected

- **WHEN** the Ascension level is 0 (multiplier 1.0x)
- **THEN** damage, defense, and maximum HP are unchanged by the Ascension system

### Requirement: Ascension Persists Across Prestige

The system SHALL store the Ascension level as per-character save data that survives prestige. A prestige reset SHALL NOT reduce the earned Ascension level, even though the Prestige Rank previously spent on ascension is not refunded. Save data that predates the Ascension system SHALL load with an Ascension level of 0.

#### Scenario: Level survives a prestige reset

- **WHEN** a character at Ascension level 5 performs a prestige
- **THEN** the character remains at Ascension level 5 after the reset while its spent Prestige Rank is not returned

#### Scenario: Legacy save defaults to unascended

- **WHEN** a save file that omits the Ascension level is loaded
- **THEN** the character's Ascension level defaults to 0

### Requirement: Gates belong to the account, the level to the hero

The Deep Layer and the number of completed Woven Patterns that count for the gates SHALL be those of the account, so progress made with one hero SHALL count for every hero. The Ascension level, and the Prestige Rank that pays for it, SHALL belong to the hero who ascends.

#### Scenario: A second hero uses the account's progress

- **WHEN** the account has cleared Deep Layer 30, and a hero who never ascended holds 35 Prestige Rank
- **THEN** that hero can ascend to Ascension I at once
- **AND** no other hero's Ascension level or Prestige Rank changes

### Requirement: Ascending from the dialog

The player SHALL be able to open the Ascension dialog once the Deep is discovered and either the hero has ascended before or the account has cleared Deep Layer 3, the gate of Ascension I. Before that, the dialog SHALL NOT open. The dialog SHALL show the current tier and the next tier, each with its multiplier, together with the requirements of the next tier. Confirming a possible ascension SHALL perform it and close the dialog. Canceling SHALL close the dialog and change nothing. At Ascension X the dialog SHALL show the current tier with its multiplier and that the maximum is reached, and SHALL offer nothing to confirm.

#### Scenario: The dialog does not open before the first gate

- **WHEN** a hero has never ascended and the account has cleared only Deep Layer 2
- **THEN** the dialog does not open

#### Scenario: The dialog opens without enough Prestige Rank

- **WHEN** the account has cleared Deep Layer 3 and a hero who never ascended holds 10 Prestige Rank
- **THEN** the dialog opens, marks the 35 PR cost as not met and Deep Layer 3 as met, and confirming changes nothing

### Requirement: An ascension takes effect at once

A successful ascension SHALL raise the multiplier from the next tick on. Everything that depends on the current Prestige Rank, such as the experience multiplier and the flat prestige bonuses (see character-progression), SHALL fall to the value for the rank that is left after paying. Level and equipment SHALL stay as they are, and the hero SHALL stay in the current zone, even when the rank that is left is below its requirement. Moving on to the next zone SHALL depend on the rank that is left (see zones). The game SHALL write the new tier and multiplier to the log, save at once, and record a snapshot in the Time Vault (see time-vault).

#### Scenario: Paying lowers the bonuses that depend on rank

- **WHEN** a hero with Prestige Rank 40 ascends to Ascension I for 35 PR
- **THEN** the hero has Prestige Rank 5 and a 2x multiplier
- **AND** the experience multiplier and the flat prestige bonuses are those of Prestige Rank 5

#### Scenario: The current zone is kept, the next one has to be earned again

- **WHEN** a hero with Prestige Rank 40 fights in a zone that requires Prestige Rank 15, and ascends to Ascension I
- **THEN** the hero stays in that zone with Prestige Rank 5
- **AND** cannot move on to a next zone that requires Prestige Rank 15 until the rank is high enough again

### Requirement: What else ascension unlocks

Ascension VII, VIII, IX, and X SHALL each be one of the gates of a group of Loom zones (see zones), and Ascension X SHALL be one of the conditions for launching the Vessel (see vessel-act2). An ascension SHALL unlock at once the Loom zones whose gates are then all met, counting the Prestige Rank that is left after paying. Ascension SHALL NOT change the Loom itself: at every tier, Shuttles stay at level 1 and production stays the same (see loom).

#### Scenario: A new tier opens Loom zones

- **WHEN** a hero ascends to Ascension VII and then meets every other gate of Zones 35-38
- **THEN** those zones are unlocked at once

#### Scenario: Ascension leaves the Loom alone

- **WHEN** a hero ascends to Ascension X
- **THEN** every Shuttle stays at level 1 and every production rate in the Loom stays the same
