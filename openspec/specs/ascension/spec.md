# Ascension

## Purpose

A hero spends Prestige Ranks to ascend through ten permanent tiers. Each tier multiplies damage, defense and maximum HP by the same factor. Progress in the Deep and the Loom opens higher tiers for the account.

## Requirements

### Requirement: Ascend one tier at a time

Each hero SHALL start at Ascension level 0 with a 1.0× combat multiplier. Each purchase SHALL advance that hero by one tier. No hero can ascend past level 10 (Ascension X).

#### Scenario: New character starts unascended

- **WHEN** a character is first created
- **THEN** its Ascension level is 0 and its Ascension combat multiplier is 1.0x

#### Scenario: Purchase advances exactly one tier

- **WHEN** a character at Ascension level N (N < 10) successfully ascends
- **THEN** the Ascension level becomes N + 1, not any higher tier in a single action

#### Scenario: Maximum tier blocks further ascension

- **WHEN** a character already at Ascension level 10 attempts to ascend
- **THEN** the attempt is rejected as already at the maximum level and the level is unchanged

### Requirement: Prestige Rank costs

The hero SHALL pay the full cost of the next tier only when the purchase succeeds. Tiers I through VI cost 35, 65, 120, 200, 325 and 500 PR respectively. Tiers VII through X cost 1,500, 4,000, 8,000 and 15,000 PR respectively. From level 0, reaching VI costs 1,245 PR in six purchases and reaching X costs 29,745 PR in ten.

#### Scenario: Cost is deducted on a successful ascension

- **WHEN** a character with sufficient Prestige Rank ascends from level 2 to level 3
- **THEN** exactly 120 Prestige Rank is deducted and the level becomes 3

#### Scenario: Endgame tier costs

- **WHEN** a character ascends into the Loom-gated tiers
- **THEN** the costs are 1,500 PR for VII, 4,000 PR for VIII, 8,000 PR for IX, and 15,000 PR for X

#### Scenario: Insufficient Prestige Rank blocks the purchase

- **WHEN** a character's current Prestige Rank is less than the target tier's cost
- **THEN** the ascension is rejected for insufficient Prestige Rank, no Prestige Rank is spent, and the level is unchanged

### Requirement: Combat multiplier by tier

The system SHALL derive a single combat multiplier from the Ascension level. For levels 1 through 6 the multiplier SHALL be 2 raised to the level (2x, 4x, 8x, 16x, 32x, 64x). For levels 7 and above the multiplier SHALL be 64 times 1.5 raised to (level − 6), yielding 96x at VII, 144x at VIII, 216x at IX, and 324x at X. Level 0 SHALL yield 1.0x.

#### Scenario: Doubling tiers I through VI

- **WHEN** the Ascension level is 1, 2, 3, 4, 5, or 6
- **THEN** the multiplier is 2x, 4x, 8x, 16x, 32x, or 64x respectively

#### Scenario: Diminishing endgame tiers VII through X

- **WHEN** the Ascension level is 7, 8, 9, or 10
- **THEN** the multiplier is 96x, 144x, 216x, or 324x respectively

### Requirement: Deep Layer gates for tiers I–VI

Ascension tiers I through VI SHALL require the account to have cleared Deep Layers 3, 7, 12, 18, 25 and 30 respectively. The dialog calls the deepest cleared Layer “reached”. Tiers VII through X SHALL have no Deep Layer gate.

#### Scenario: Deep gate not yet met

- **WHEN** a character with enough Prestige Rank for Ascension IV has cleared the Deep only down to Layer 15
- **THEN** the ascension is rejected because the required Layer 18 has not been cleared, and no Prestige Rank is spent

#### Scenario: Deep gate satisfied

- **WHEN** a character has cleared at least the required Deep Layer for the target tier and meets its Prestige Rank cost
- **THEN** the Deep gate does not block the ascension

#### Scenario: Endgame tiers ignore the Deep gate

- **WHEN** a character ascends into tier VII or higher
- **THEN** no Deep Layer requirement is checked

### Requirement: Woven Pattern gates for tiers VII–X

Tiers VII, VIII, IX and X SHALL require at least 8, 16, 22 and 28 completed Woven Patterns respectively. Tiers I through VI SHALL have no Woven Pattern gate.

#### Scenario: Pattern gate not yet met

- **WHEN** a character with enough Prestige Rank for Ascension X has completed only 27 Woven Patterns
- **THEN** the ascension is rejected because 28 completed patterns are required, and no Prestige Rank is spent

#### Scenario: Pattern gate satisfied

- **WHEN** a character has completed at least the required number of Woven Patterns for the target endgame tier and meets its Prestige Rank cost
- **THEN** the Woven Pattern gate does not block the ascension

#### Scenario: Early tiers ignore the pattern gate

- **WHEN** a character ascends into any tier from I through VI
- **THEN** no completed Woven Pattern count is required

### Requirement: Check the cost and the gate together

The Ascension dialog SHALL compare the hero’s Prestige Rank and the account’s progress with the next tier’s price and gate. It SHALL mark each requirement as met or unmet. A hero below X SHALL be able to ascend only when both are met. An unsuccessful attempt SHALL leave the level and rank unchanged and the dialog open, with no further message.

#### Scenario: The hero meets both requirements

- **WHEN** the target tier is at or below level 10, the Prestige Rank cost is affordable, and every applicable gate is met
- **THEN** the Prestige Rank cost is deducted, the Ascension level advances by one, and the multiplier becomes the one shown in the preview

#### Scenario: Every missing requirement is visible

- **WHEN** a character lacks the Prestige Rank cost and also fails a gate
- **THEN** the dialog marks both the cost and the gate as not met, and confirming changes nothing

#### Scenario: No partial state change on rejection

- **WHEN** any eligibility check fails
- **THEN** neither the Ascension level nor the Prestige Rank balance is modified

### Requirement: Apply the multiplier to damage, defense and HP

Ascension SHALL multiply damage, defense and maximum HP by the same factor. See [`combat`](../combat/spec.md) for the order of damage and defense calculations. For maximum HP, the factor applies after adding flat prestige HP and before applying Storm Sigils. At level 0 all three values stay unchanged. Ascension SHALL leave XP, item drops, attack speed, HP recovery time, critical chance and critical damage multiplier unchanged.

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

### Requirement: Ascension survives prestige

The system SHALL store the Ascension level as per-character save data that survives prestige. A prestige reset SHALL NOT reduce the earned Ascension level, even though the Prestige Rank previously spent on ascension is not refunded. Save data that predates the Ascension system SHALL load with an Ascension level of 0.

#### Scenario: Level survives a prestige reset

- **WHEN** a character at Ascension level 5 performs a prestige
- **THEN** the character remains at Ascension level 5 after the reset while its spent Prestige Rank is not returned

#### Scenario: Legacy save defaults to unascended

- **WHEN** a save file that omits the Ascension level is loaded
- **THEN** the character's Ascension level defaults to 0

### Requirement: The account opens tiers and the hero pays

The Deep Layer and the number of completed Woven Patterns that count for the gates SHALL be those of the account, so progress made with one hero SHALL count for every hero. The Ascension level, and the Prestige Rank that pays for it, SHALL belong to the hero who ascends.

#### Scenario: A second hero uses the account's progress

- **WHEN** the account has cleared Deep Layer 30, and a hero who never ascended holds 35 Prestige Rank
- **THEN** that hero can ascend to Ascension I at once
- **AND** no other hero's Ascension level or Prestige Rank changes

### Requirement: Open the Ascension dialog

U SHALL open the Ascension dialog only if the account has discovered the Deep and either the account has cleared Layer 3 or the hero has ascended before. It SHALL show the current and next tiers, their multipliers and the next tier’s requirements. At X it SHALL show the current multiplier and a message that the maximum has been reached, with no purchase to confirm.

#### Scenario: The dialog does not open before the first gate

- **WHEN** a hero has never ascended and the account has cleared only Deep Layer 2
- **THEN** the dialog does not open

#### Scenario: The dialog opens without enough Prestige Rank

- **WHEN** the account has cleared Deep Layer 3 and a hero who never ascended holds 10 Prestige Rank
- **THEN** the dialog opens, marks the 35 PR cost as not met and Deep Layer 3 as met, and confirming changes nothing

#### Scenario: The hero has reached Ascension X

- **WHEN** the player opens the dialog at X
- **THEN** it shows 324× and offers only to close

### Requirement: Confirm or cancel an ascension

Y SHALL attempt the purchase. On success the dialog SHALL close, the ticker SHALL announce the new tier, and the game SHALL save immediately and record a Time Vault snapshot (see [`time-vault`](../time-vault/spec.md)). N or Esc SHALL close the dialog without a purchase.

#### Scenario: Confirm the first tier

- **WHEN** a hero eligible for Ascension I presses Y
- **THEN** the dialog closes and the ticker announces Ascension I
- **AND** the game saves the purchase and records a snapshot

#### Scenario: Cancel an affordable purchase

- **WHEN** an eligible hero presses Esc or N
- **THEN** the dialog closes without spending any Prestige Ranks

### Requirement: The new tier and remaining rank take effect together

From the next tick the new multiplier SHALL apply. The XP multiplier, flat prestige bonuses and other rank effects SHALL use the rank left after payment (see [`character-progression`](../character-progression/spec.md)). Level, equipment and current zone SHALL stay unchanged even if the remaining rank falls below the zone requirement. The next zone SHALL still require enough rank (see [`zones`](../zones/spec.md)).

#### Scenario: Paying lowers the bonuses that depend on rank

- **WHEN** a hero with Prestige Rank 40 ascends to Ascension I for 35 PR
- **THEN** the hero has Prestige Rank 5 and a 2x multiplier
- **AND** the experience multiplier and the flat prestige bonuses are those of Prestige Rank 5

#### Scenario: The hero keeps the current zone but must qualify for the next

- **WHEN** a hero with Prestige Rank 40 fights in a zone that requires Prestige Rank 15, and ascends to Ascension I
- **THEN** the hero stays in that zone with Prestige Rank 5
- **AND** cannot move on to a next zone that requires Prestige Rank 15 until the rank is high enough again

### Requirement: What else Ascension unlocks

Ascension VII, VIII, IX and X SHALL each gate a group of Loom zones (see [`zones`](../zones/spec.md)). The game SHALL unlock every eligible Loom zone immediately after purchase, using the rank left after payment. Ascension X SHALL also be required to launch the Vessel (see [`vessel-act2`](../vessel-act2/spec.md)). At every tier Shuttles SHALL stay at level 1 and Loom production rates SHALL stay the same (see [`loom`](../loom/spec.md)).

#### Scenario: A new tier opens Loom zones

- **WHEN** a hero ascends to Ascension VII and then meets every other gate of Zones 35-38
- **THEN** those zones are unlocked at once

#### Scenario: Ascension leaves the Loom alone

- **WHEN** a hero ascends to Ascension X
- **THEN** every Shuttle stays at level 1 and every production rate in the Loom stays the same
