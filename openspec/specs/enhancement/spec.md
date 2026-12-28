# Soulforge equipment enhancement

## Purpose

The Soulforge lets a hero spend Prestige Ranks (PR) to improve the account’s equipment slots. An enhancement multiplies the attributes and affixes of any item worn there. At higher levels a failed attempt can undo progress. A Soul Tithe buys certainty at a higher price.

## Requirements

### Requirement: Discover the Soulforge

The Soulforge SHALL stay hidden until discovery. Only heroes at Prestige Rank 15 or above can discover it. Each eligible tick SHALL compare a uniform roll in [0, 1) with `0.000014 + (rank − 15) × 0.000007`. A roll below that threshold discovers it. No roll occurs during a dungeon, fishing session or challenge minigame. Discovery SHALL permanently let every Act 1 hero on the account use the Soulforge at any rank.

#### Scenario: No discovery below the prestige threshold

- **WHEN** the player's Prestige Rank is below 15
- **THEN** the Soulforge discovery probability is zero and it cannot be discovered

#### Scenario: Discovery chance rises with prestige rank

- **WHEN** the player is at Prestige Rank 15 with no active dungeon, fishing session, or minigame
- **THEN** the per-tick discovery probability is 0.000014, rising by 0.000007 for each rank above 15

#### Scenario: Discovery is not rolled during active content

- **WHEN** a dungeon, fishing session, or challenge minigame is active
- **THEN** no Soulforge discovery roll is made that tick

#### Scenario: Discovery becomes certain

- **WHEN** an eligible hero at P500,000 has yet to discover the Soulforge
- **THEN** the threshold exceeds 1 and the next eligible roll succeeds

#### Scenario: Discovery persists

- **WHEN** the Soulforge has already been discovered
- **THEN** it remains discovered and is never re-hidden

#### Scenario: New hero uses the account's Soulforge

- **WHEN** the account has discovered the Soulforge and a hero at Prestige Rank 1 opens it
- **THEN** the hero can pay 1 Prestige Rank to raise a slot from +0 to +1

### Requirement: Enhance each equipment slot independently

The account SHALL track seven independent slot levels, each a whole number from +0 through +10. All heroes SHALL share them. A slot SHALL keep its level through prestige, replacement and loss of the equipped item. An empty slot can be enhanced.

#### Scenario: Slots advance independently

- **WHEN** one equipment slot is enhanced
- **THEN** only that slot's level changes and the other six slots keep their existing levels

#### Scenario: Level stays with the slot

- **WHEN** a hero with a +6 Weapon slot prestiges and loses the weapon
- **THEN** the slot is still at +6, and the next weapon in it gets the +6 multiplier

#### Scenario: Level is capped at the maximum

- **WHEN** the player picks a slot that is already at +10
- **THEN** no attempt starts, no Prestige Rank is charged, and the level stays at +10

#### Scenario: Enhance an empty slot

- **WHEN** one hero enhances the empty Boots slot from +0 to +1
- **THEN** another hero gets the +1 multiplier as soon as that hero equips Boots

### Requirement: Charge the hero for each completed attempt

The hero in play SHALL have enough PR before an attempt can start and SHALL pay its full price when the attempt succeeds or fails. Standard attempts use the target level’s price.

| Target level | Standard cost (PR) |
|--------------|--------------------|
| +1 | 1 |
| +2 | 1 |
| +3 | 1 |
| +4 | 1 |
| +5 | 2 |
| +6 | 3 |
| +7 | 3 |
| +8 | 4 |
| +9 | 4 |
| +10 | 5 |

#### Scenario: Cost is spent on success and on failure

- **WHEN** a standard attempt to reach a target level resolves, regardless of whether it succeeded or failed
- **THEN** the standard Prestige Rank cost for that target level is subtracted from the player's Prestige Rank

#### Scenario: Attempt blocked when unaffordable

- **WHEN** the player's Prestige Rank is less than the cost of enhancing a slot to its next level
- **THEN** the enhancement for that slot cannot be started

### Requirement: Buy guaranteed success with a Soul Tithe

Only targets +5 through +10 SHALL offer the Soul Tithe. A hero who can afford it SHALL be able to pay the higher price for guaranteed success without risking a downgrade. It counts as one attempt and one success.

| Target level | Soul Tithe cost (PR) |
|--------------|----------------------|
| +5 | 4 |
| +6 | 6 |
| +7 | 8 |
| +8 | 25 |
| +9 | 85 |
| +10 | 750 |

#### Scenario: Soul Tithe guarantees the upgrade

- **WHEN** the player pays the Soul Tithe cost to reach +8
- **THEN** 25 Prestige Rank is spent and the slot reaches +8 with certainty, with no chance of failure or downgrade

#### Scenario: Soul Tithe is unavailable at guaranteed tiers

- **WHEN** the target level is +1 through +4
- **THEN** no Soul Tithe option is offered

#### Scenario: Soul Tithe is out of reach

- **WHEN** a player with 7 Prestige Rank tries to switch a +7 attempt to the Soul Tithe (8 PR)
- **THEN** the attempt stays a standard one that costs 3 Prestige Rank

### Requirement: Choose and confirm an attempt

S SHALL open the discovered Soulforge. Up and Down select a slot. Enter opens confirmation if a standard attempt is possible. Left or Right switches between the standard price and an affordable Soul Tithe. Esc backs out for free or closes the slot menu. Enter at confirmation SHALL check the current level and rank again. If the selected attempt is no longer possible, the game SHALL return to the slot menu without charging.

#### Scenario: The price becomes unaffordable

- **WHEN** a hero confirms a +8 Soul Tithe with only 24 PR left
- **THEN** the slot menu reopens without an attempt or a charge

#### Scenario: Choose the Soul Tithe

- **WHEN** a hero with 25 PR selects a +7 slot, presses Enter, then Right
- **THEN** the confirmation offers a guaranteed upgrade to +8 for 25 PR
- **AND** Esc returns to the slot menu without spending PR

### Requirement: Hammer before settling an attempt

On confirmation the game SHALL determine the outcome and hammer for 50 game ticks (normally 5 seconds). Combat and other idle systems continue. The Soulforge SHALL ignore keys and leave the cost, level and statistics unchanged until hammering ends. The pending attempt SHALL stay out of saves, so closing the game during hammering loses it at no cost.

#### Scenario: Cost is charged at the end

- **WHEN** a hero with 10 Prestige Ranks confirms a standard +8 attempt (4 PR) and earns no more ranks during hammering
- **THEN** the player still has 10 Prestige Rank during the 5 seconds of hammering, and 6 after it

#### Scenario: Game closed during the hammering

- **WHEN** the game is closed 3 seconds into the hammering
- **THEN** the hero has the same Prestige Rank and the slot has the same level when the game starts again

### Requirement: Cancel a stale attempt

Before charging, the game SHALL cancel an attempt if the hero can no longer pay, the slot’s level changed since the roll, or the Soulforge is no longer discovered. The game SHALL explain the cancellation and leave the rank, enhancement and statistics unchanged. A cancellation earns no achievement, Stormglass or Time Vault snapshot. An attempt SHALL never carry over to another hero.

#### Scenario: Hero can no longer pay

- **WHEN** the player has only 1 Prestige Rank left when an attempt that costs 4 is settled
- **THEN** the attempt is cancelled, the player keeps the 1 Prestige Rank, and the overlay says that 4 are needed

#### Scenario: Hero has exactly the cost

- **WHEN** the hammering ends and the player's Prestige Rank equals the attempt's cost
- **THEN** the attempt resolves normally and the player is left with 0 Prestige Rank

#### Scenario: Slot level changed during the hammering

- **WHEN** the slot has changed from +3 to +9 by the time an attempt to reach +4 is settled
- **THEN** the attempt is cancelled, no Prestige Rank is charged, and the slot stays at +9

#### Scenario: The Soulforge is no longer discovered

- **WHEN** a replacement save lacks the Soulforge when hammering ends
- **THEN** the overlay explains why the attempt was cancelled
- **AND** the attempt costs nothing and earns no rewards or snapshot

#### Scenario: Another hero is opened

- **WHEN** a hero is left while one of its attempts is hammering, and the player then opens another hero
- **THEN** the attempt is gone and the other hero is not charged

### Requirement: Roll for standard success by target level

Only the target level SHALL determine the success probability of a standard attempt. The first four levels always succeed.

| Target level | Success probability |
|--------------|---------------------|
| +1 | 100% |
| +2 | 100% |
| +3 | 100% |
| +4 | 100% |
| +5 | 70% |
| +6 | 55% |
| +7 | 40% |
| +8 | 30% |
| +9 | 20% |
| +10 | 10% |

#### Scenario: Low levels are guaranteed

- **WHEN** a standard attempt targets any level from +1 through +4
- **THEN** the attempt always succeeds

#### Scenario: High levels roll against the published rate

- **WHEN** a standard attempt targets +10
- **THEN** it succeeds with 10% probability and otherwise fails

### Requirement: Apply success and failure to the current level

A success SHALL raise the slot level by one. A failed standard attempt SHALL subtract the penalty for the target level from the slot’s current level, stopping at +0.

| Target level | Failure penalty (levels lost) |
|--------------|-------------------------------|
| +1 to +4 | 0 |
| +5 to +9 | 1 |
| +10 | 2 |

#### Scenario: Success raises the level by one

- **WHEN** a standard attempt to reach +6 succeeds
- **THEN** the slot's enhancement level becomes +6

#### Scenario: Failure at a mid tier drops one level

- **WHEN** a standard attempt to reach +5 (from +4) fails
- **THEN** the slot's enhancement level drops by one to +3 and the attempt's Prestige Rank cost is still consumed

#### Scenario: Failure at the top tier drops two levels

- **WHEN** a standard attempt to reach +10 (from +9) fails
- **THEN** the slot's enhancement level drops by two to +7 and the attempt's Prestige Rank cost is still consumed

### Requirement: Record the result of an attempt

On success or failure, Quest SHALL apply the resulting multiplier at once, save the game and add a Time Vault snapshot (see [`time-vault`](../time-vault/spec.md)). The result SHALL stay on screen until the player presses a key. The attempt SHALL count toward the enhancement achievements (see [`achievements`](../achievements/spec.md)). A failed attempt grants Stormglass if the hero has discovered it (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Failed attempt is saved

- **WHEN** a standard attempt to reach +8 fails for a hero who has discovered Stormglass
- **THEN** the slot drops to +6, the hero gets the Stormglass for a failed +8 attempt, and the game is saved with a Time Vault snapshot
- **AND** the result shows the amount of Stormglass earned below the level change

#### Scenario: Failure before Stormglass discovery

- **WHEN** an attempt fails before the hero discovers Stormglass
- **THEN** the result shows the level change without a Stormglass reward

#### Scenario: Success counts at once

- **WHEN** an attempt raises the Weapon slot from +4 to +5
- **THEN** the equipped weapon's attributes and affixes count 1.30× right away, without a level-up or a new item

#### Scenario: Dismiss the result

- **WHEN** the player presses a key after a successful, failed or cancelled attempt
- **THEN** the Soulforge returns to the slot menu and clears the Soul Tithe choice

### Requirement: Scale the equipped item’s attributes and affixes

The slot’s multiplier SHALL equal `1 + cumulative bonus percentage / 100`. It SHALL scale only the equipped item’s attribute bonuses and affix values. Round each scaled attribute bonus to the nearest integer and keep fractional affix values. A God Item’s combat passive and timer reductions SHALL stay unchanged (see [`god-items`](../god-items/spec.md)).

#### Scenario: Read the multiplier for a slot

- **WHEN** the game calculates the contribution of an equipped item
- **THEN** the slot’s level determines the cumulative bonus and multiplier in this table

| Level | Cumulative bonus | Multiplier |
|-------|------------------|------------|
| +0 | 0% | 1.00x |
| +1 | 5% | 1.05x |
| +2 | 10% | 1.10x |
| +3 | 15% | 1.15x |
| +4 | 20% | 1.20x |
| +5 | 30% | 1.30x |
| +6 | 40% | 1.40x |
| +7 | 55% | 1.55x |
| +8 | 75% | 1.75x |
| +9 | 100% | 2.00x |
| +10 | 150% | 2.50x |

#### Scenario: Maxed slot multiplies item stats by 2.5

- **WHEN** a slot is at +10 and holds an equipped item
- **THEN** that item's attribute bonuses and affix values contribute 2.5x their base amount

#### Scenario: Unenhanced slot leaves stats unchanged

- **WHEN** a slot is at +0
- **THEN** the equipped item's attribute bonuses and affix values contribute their base amount unchanged (1.0x)

#### Scenario: Small attribute bonuses need a high level

- **WHEN** an item that gives +1 Strength sits in a slot at +6 (1.40x)
- **THEN** it still gives +1 Strength, and it gives +2 once the slot is at +7 (1.55x)

### Requirement: Track attempts and the highest level

The account SHALL keep totals for attempts, successes and failures, plus the highest level ever reached in any slot. Each settled attempt SHALL increase the attempt count and exactly one of the other two totals. The Soulforge SHALL show the three counts and the achievement browser SHALL show all four numbers.

#### Scenario: Counters update on each attempt

- **WHEN** an enhancement attempt resolves as a success
- **THEN** total attempts and total successes each increase by one and total failures is unchanged

#### Scenario: Highest level reached is retained

- **WHEN** a slot reaches a new highest enhancement level
- **THEN** the recorded highest level reached is updated and never decreases afterward, even if the slot later loses levels to failures
