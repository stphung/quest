# Combat Specification

## Purpose

Combat is the auto-battler core of the game: the hero fights the current enemy on a fixed timing cadence, dealing and taking damage through ordered pipelines. The player gives no orders during a fight. This capability defines attack timing, the player-to-enemy and enemy-to-player damage/defense pipelines, enemy stats, boss encounters, post-kill regeneration, stalemates, death handling, and the Zone 10 weapon gate. The hero's own stats and the size of every item, Haven, Storm Sigil, god item, prestige, and ascension bonus belong to other capabilities; this one says where each of them enters a fight. Windborne, Giant's Might, Divine Bulwark, and Swiftstrider are the bonuses of god items (see `god-items`).

## Requirements

### Requirement: Combat Turn Cadence and State Progression

The system SHALL advance combat only when an enemy is present and the player is not regenerating. Each 100ms tick the player and enemy attack timers accumulate elapsed time; the player attacks when its timer reaches the effective player interval (base 1.5 seconds, shortened by attack-speed bonuses) and the enemy attacks when its timer reaches the effective enemy interval. Within a single tick the player's attack SHALL resolve before the enemy's attack, and a timer SHALL reset to zero when its owner attacks.

The effective player interval SHALL be 1.5 seconds divided by (1 + total attack-speed percent / 100). The total adds up the attack speed from gear affixes, the Windborne passive, and Storm Sigils. Time beyond the interval SHALL NOT carry over to the next attack, so in effect the interval is rounded up to a whole number of ticks. Both timers SHALL start again from zero when a new enemy appears. In the overworld, the next enemy SHALL appear as soon as the hero has finished regenerating or has retreated.

#### Scenario: No enemy present

- **WHEN** there is no current enemy and the player is not regenerating
- **THEN** no attacks occur and combat produces no damage events that tick

#### Scenario: Player timer reaches the interval

- **WHEN** the player attack timer reaches or exceeds the effective player interval (1.5 seconds at the base attack speed)
- **THEN** the player resolves an attack and the player attack timer resets to zero

#### Scenario: Attack speed shortens the interval

- **WHEN** the hero's attack-speed bonuses add up to +100%
- **THEN** the interval is 0.75 seconds, and the hero attacks every 0.8 seconds because attacks happen on whole ticks

#### Scenario: Player kill preempts the enemy attack

- **WHEN** the player's attack this tick reduces the enemy to zero HP and the enemy's timer was also ready
- **THEN** the enemy does not attack this tick and combat transitions to regeneration

### Requirement: Enemy Attack Interval by Enemy Tier

The system SHALL select the enemy's attack interval from the encounter tier: 2.0 seconds for a normal mob, 1.8 seconds for a subzone boss, 1.5 seconds for a zone (final-subzone) boss, 1.6 seconds for a dungeon elite, and 1.4 seconds for a dungeon boss. Dungeon room type SHALL take precedence, then overworld boss status, then the normal-mob default.

#### Scenario: Normal overworld mob

- **WHEN** the current enemy is an ordinary mob and no boss fight is active
- **THEN** the enemy attacks every 2.0 seconds

#### Scenario: Zone boss versus subzone boss

- **WHEN** a boss fight is active in the zone's final subzone
- **THEN** the enemy attacks every 1.5 seconds
- **AND** a boss fight in a non-final subzone attacks every 1.8 seconds

#### Scenario: Dungeon elite and boss rooms

- **WHEN** the active dungeon's current room is an Elite room
- **THEN** the enemy attacks every 1.6 seconds
- **AND** a Boss room enemy attacks every 1.4 seconds

### Requirement: Player-to-Enemy Damage Pipeline

The system SHALL compute player attack damage by applying these operations strictly in order: (1) start from the player's base damage, which is physical damage plus magic damage and already includes gear (see the `character-progression` capability); (2) multiply by (1 + Giant's Might percent / 100); (3) multiply by (1 + total damage percent / 100), where the total is the Haven Armory percent plus the Storm Sigil damage percent; (4) add prestige flat damage; (5) multiply by the ascension multiplier (default 1.0); (6) subtract the enemy's defense and floor the result at a minimum of 1; (7) if the attack is a critical hit, multiply by the critical multiplier (base 2.0). Intermediate results SHALL be truncated to whole numbers. The percent bonuses in steps 2 and 3 are two distinct multipliers applied at their own stages and SHALL NOT be summed.

Each attack SHALL also roll for a double strike, a second hit in the same attack. The chance is the Haven War Room percent plus the Storm Sigil double-strike percent.

#### Scenario: Ordered application of all stages

- **WHEN** a player attack resolves against an enemy with nonzero defense
- **THEN** the two percentage multipliers apply before the prestige flat addition, the ascension multiplier applies after the flat addition and before defense subtraction, and defense is subtracted last (before any crit)

#### Scenario: Defense floor guarantees minimum damage

- **WHEN** the enemy's defense is greater than or equal to the post-ascension damage
- **THEN** the dealt damage is floored to 1 before any critical multiplier

#### Scenario: Double strike lands a bonus hit

- **WHEN** the double-strike roll succeeds and the enemy survives the first hit
- **THEN** the same damage, including the critical multiplier if the first hit was critical, is dealt a second time in this attack, and only the first hit is shown as a critical
- **AND** no second hit is dealt when the first one defeats the enemy

#### Scenario: Worked example

- **WHEN** a hero with 100 base damage, +150% from Giant's Might, +25% from the Armory, +15% from Storm Sigils, +50 prestige damage, and a 2x ascension multiplier hits an enemy with 200 defense
- **THEN** the hit deals 600 damage (100, 250, 350, 400, 800, then 600 after defense), or 1,200 as a critical hit at the base multiplier

### Requirement: Critical Hits

The system SHALL roll for a critical hit on each player attack using the player's base critical chance (5% plus Dexterity and gear, see the `character-progression` capability) plus the bonuses from the Haven Watchtower, Storm Sigils, and Prestige Rank (the prestige bonus is capped at 15 percentage points). The roll SHALL be a whole number from 0 to 99 and SHALL succeed when it is below the total chance. A fraction of a percent therefore counts as a full percent, and a total of 100% or more always succeeds. A successful roll SHALL multiply the post-defense damage by the critical multiplier (base 2.0, raised by Crit Multiplier affixes on gear, see the `items` capability).

#### Scenario: Critical roll succeeds

- **WHEN** the rolled value falls under the total critical chance
- **THEN** the post-defense damage is multiplied by the critical multiplier (2x at base) and the hit is flagged as a critical

#### Scenario: Prestige critical bonus is capped

- **WHEN** prestige rank would grant more than 15 percentage points of critical chance
- **THEN** the prestige contribution to critical chance is limited to 15 percentage points

#### Scenario: Critical chance from several sources adds up

- **WHEN** the hero has a 12% base chance, +20% from the Watchtower, +5% from Storm Sigils, and +10.5% from prestige
- **THEN** the total is 47.5% and 48 of the 100 possible rolls are critical hits

### Requirement: Enemy-to-Player Defense Pipeline

The system SHALL compute the damage the player takes by applying these operations strictly in order: (1) sum the player's defense and prestige flat defense; (2) multiply that total defense by the ascension multiplier (default 1.0); (3) subtract the total defense from the enemy's damage and floor the result at a minimum of 1; (4) if the hero has a damage-reduction percent, multiply by (1 − reduction percent / 100) and floor again at a minimum of 1. That percent is the Divine Bulwark percent plus the Storm Sigil damage-reduction percent. Damage-reduction affixes on gear are not part of it; they raise the player's defense in step 1 (see the `items` capability). Intermediate results SHALL be truncated to whole numbers. The final value SHALL be subtracted from the player's current HP.

#### Scenario: Defense reduces incoming damage with a floor

- **WHEN** an enemy attack resolves and the scaled total defense is less than the enemy's damage
- **THEN** the player loses (enemy damage − total defense) HP, never less than 1

#### Scenario: Bulwark damage reduction applies after defense

- **WHEN** a damage-reduction percentage from Divine Bulwark or Storm Sigils is active
- **THEN** it is applied after defense subtraction and the result is floored at a minimum of 1 HP lost

#### Scenario: Overwhelming defense still lets one damage through

- **WHEN** the scaled total defense is greater than or equal to the enemy's damage
- **THEN** the player still loses at least 1 HP from the hit

#### Scenario: Worked example for a hit on the hero

- **WHEN** an enemy with 500 damage hits a hero with 100 defense, +50 prestige defense, a 2x ascension multiplier, 30% from Divine Bulwark, and 5% from Storm Sigils
- **THEN** the total defense is 300, 200 damage is left after it, and the hero loses 130 HP

### Requirement: Enemy Stat Sourcing from Static Zone Tables

The system SHALL source enemy HP, damage, and defense from a fixed 50-entry per-zone stat table rather than from the player's stats. Each entry provides a base value plus a per-subzone-depth step for HP, damage, and defense; the step is added once per subzone depth beyond the first. HP and damage SHALL each be multiplied by their own random factor from 0.9 up to 1.1, rounded down, and never fall below 1; defense SHALL NOT receive variance. The base values and steps of Zones 1–11 SHALL be:

| Zone | HP | Damage | Defense |
|---|---|---|---|
| 1 | 55 + 9 | 7 + 2 | 0 + 0 |
| 2 | 90 + 14 | 13 + 3 | 2 + 1 |
| 3 | 160 + 22 | 22 + 4 | 6 + 2 |
| 4 | 215 + 27 | 31 + 6 | 10 + 3 |
| 5 | 305 + 32 | 42 + 7 | 16 + 3 |
| 6 | 380 + 40 | 53 + 8 | 22 + 4 |
| 7 | 485 + 45 | 67 + 10 | 29 + 4 |
| 8 | 575 + 54 | 78 + 11 | 35 + 6 |
| 9 | 685 + 63 | 92 + 13 | 43 + 6 |
| 10 | 810 + 72 | 109 + 14 | 52 + 7 |
| 11 | 5,000 + 400 | 500 + 80 | 250 + 30 |

Fracture zones 12–30 SHALL be 1.6x stronger per zone above The Expanse (Zone 11) baseline, and Loom zones 31–50 SHALL be 1.25x stronger per zone above the Zone 30 baseline. This scaling applies to every base value and step and is baked into the static table. The table holds whole numbers, so each one is within 1 of the previous zone's number times 1.6 or 1.25. The first subzone of Zone 30 has base values of 37,778,883 HP, 3,777,930 damage, and 1,888,978 defense; that of Zone 50 has 3,276,795,762 HP, 327,683,193 damage, and 163,842,724 defense.

An enemy in a dungeon SHALL use the numbers of the first subzone of the zone where the dungeon was found, whatever subzone the hero was in. Ordinary enemies SHALL get random names, which have no effect on their numbers.

#### Scenario: Deeper subzone raises base stats

- **WHEN** an enemy spawns in a later subzone of a zone
- **THEN** its pre-variance HP, damage, and defense equal the zone base plus (subzone depth − 1) times the corresponding per-depth step

#### Scenario: Variance affects HP and damage only

- **WHEN** a zone enemy is generated
- **THEN** its HP and damage are each scaled by an independent factor in the range 0.9x–1.1x
- **AND** its defense equals the computed base with no variance applied

#### Scenario: Fracture and Loom scaling is fixed per zone

- **WHEN** comparing consecutive fracture zones (12 through 30)
- **THEN** each zone's tabled base stats are 1.6x the previous zone's, and each Loom zone (31 through 50) is 1.25x the previous zone's, give or take 1 for rounding

#### Scenario: Ordinary enemy in Zone 1, Subzone 3

- **WHEN** an ordinary enemy appears in Zone 1, Subzone 3, where the base values are 73 HP and 11 damage
- **THEN** it has 65 to 80 HP, 9 to 12 damage, and no defense

#### Scenario: The Expanse is a wall after Zone 10

- **WHEN** a hero moves from Zone 10 to Zone 11
- **THEN** the base values of the first subzone rise to about 6.2x the HP, 4.6x the damage, and 4.8x the defense

### Requirement: Boss Encounter Spawning and Stat Multipliers

The system SHALL spawn the subzone's named boss as the next enemy after 10 mob kills in the current subzone (the `zones` capability says which kills count and when the count starts again). Boss stats SHALL be those of an ordinary enemy in the same subzone, with its depth step and random factors, scaled by tier multipliers applied as (HP, damage, defense): 3.0/1.5/1.8 for a subzone boss, 5.0/1.8/2.5 for a zone (final-subzone) boss, 2.2/1.5/1.6 for a dungeon elite, and 3.5/1.8/2.0 for a dungeon boss. Each result SHALL be rounded down.

#### Scenario: Boss spawns after ten kills

- **WHEN** the player reaches 10 kills in the current subzone
- **THEN** the next encounter is the subzone's boss rather than a normal mob

#### Scenario: Zone boss uses the higher multipliers

- **WHEN** the boss is the zone's final-subzone (zone) boss
- **THEN** its stats are scaled by 5.0x HP, 1.8x damage, and 2.5x defense over an ordinary enemy of that subzone

#### Scenario: Zone 1 boss

- **WHEN** the boss of Zone 1, Subzone 3 appears, where ordinary enemies have 65 to 80 HP and 9 to 12 damage
- **THEN** the boss has 325 to 400 HP and 16 to 21 damage

### Requirement: HP Regeneration After a Kill

The system SHALL enter a regeneration state immediately after any enemy is killed, restoring the player toward full HP over a base duration of 2.5 seconds. Regeneration SHALL take priority over new combat, and no new enemy attacks occur while regenerating. HP SHALL rise during that time and be full at its end. This applies after every kill, in the overworld and in dungeons, bosses included.

The effective duration SHALL be 2.5 seconds × (1 − Bedroom percent / 100) × (1 − total regeneration-delay percent / 100) ÷ ((1 + gear regeneration percent / 100) × (1 + Alchemy Lab percent / 100)). The Bedroom and the Alchemy Lab are Haven rooms. The total regeneration-delay percent is the Swiftstrider percent plus the Storm Sigil regeneration-delay percent. When that total reaches 100%, regeneration SHALL finish on the next tick.

#### Scenario: Regeneration starts on kill

- **WHEN** an enemy dies
- **THEN** the current enemy is cleared and the player begins regenerating HP over 2.5 seconds (at the base rate)

#### Scenario: Regeneration completes to full HP

- **WHEN** the regeneration timer reaches the effective regeneration duration
- **THEN** the player's HP is set to maximum and the regeneration state ends

#### Scenario: Haven rooms shorten regeneration

- **WHEN** the Bedroom shortens regeneration by 50%, the Alchemy Lab speeds it up by 100%, and the hero has no other regeneration bonus
- **THEN** the effective duration is 0.625 seconds, and the hero is at full HP on the 7th tick after the kill

### Requirement: Player Death Handling

The system SHALL handle player death without any prestige loss and by restoring the player's HP to maximum. On death inside a dungeon the player SHALL exit the dungeon and the current enemy SHALL be cleared; the player's zone, subzone, and kill count in the overworld SHALL stay as they were. On death to an overworld boss the player SHALL immediately retreat to the last safe zone (the highest zone with a boss defeated since the last prestige, defaulting to Zone 1) at subzone 1 with the subzone kill count reset to zero. In practice the last safe zone is the current zone once its first subzone boss has fallen, and otherwise the zone before it.

On death to an overworld mob the player SHALL retry the same encounter: the player and the enemy are both back at full HP, and both attack timers start again from zero. Only after 3 consecutive deaths SHALL the player retreat to the last safe zone in the same way as after a boss death. Defeating any enemy or retreating SHALL clear the count of consecutive deaths, and deaths in a dungeon SHALL NOT add to it. Both kinds of retreat SHALL be remembered for the frontier backoff in the `zones` capability.

Known gap: a hero can still get stuck today. An item with more power can lower the hero's damage (see `items`), and once the hero has beaten a boss in a zone, that zone is the last safe zone. A hero who becomes too weak for its first enemies dies or retreats there again and again, until the player prestiges or buys enough strength elsewhere, such as an Ascension level.

#### Scenario: Death inside a dungeon

- **WHEN** the player's HP reaches zero while a dungeon is active
- **THEN** the dungeon is exited, the current enemy is cleared, HP is restored to maximum, and no prestige is lost
- **AND** a hero that had 7 kills in Zone 3, Subzone 2 before the dungeon continues there with 7 kills

#### Scenario: Death to an overworld boss

- **WHEN** the player dies while fighting an overworld boss
- **THEN** the player retreats to the highest zone with a defeated boss at subzone 1, the subzone kill count resets to zero, and HP is restored to maximum with no prestige loss

#### Scenario: Death to an overworld mob retries then retreats

- **WHEN** the player dies to an ordinary overworld mob
- **THEN** the same enemy is reset to full HP and the fight continues, unless this is the third consecutive death, in which case the player retreats to the last safe zone

#### Scenario: Where the last safe zone is

- **WHEN** a hero in Zone 6 dies to the boss of its first subzone and has defeated no boss in Zone 6 since the last prestige
- **THEN** the hero retreats to Zone 5, Subzone 1
- **AND** if the hero had already defeated the first boss of Zone 6 and died to the second, it would retreat to Zone 6, Subzone 1

### Requirement: Boss Enrage Timeout

The system SHALL enrage a boss after 60 seconds of continuous boss combat, instantly defeating the player. On enrage the player SHALL be restored to full HP and retreat to subzone 1 of the current zone with the subzone kill count reset, and the encounter SHALL indicate whether the boss was weapon-gated. An enrage SHALL NOT count as a death: it does not add to the count of consecutive deaths and is not remembered for the frontier backoff. The player SHALL see the seconds left while the boss is alive. The enrage applies to overworld bosses; dungeon elites and dungeon bosses have the limit in "End a stalemate" instead.

Known gap: in a dungeon found with the kill that brings out a boss, the enrage, and in Zone 10 also the weapon gate below, reach into the dungeon today (see `dungeon`). A death there also uses up part of the 60 seconds against the boss that waits outside.

#### Scenario: Boss fight exceeds the enrage timer

- **WHEN** a boss fight has been ongoing for at least 60 seconds
- **THEN** the boss enrages, the player is reset to full HP and returned to subzone 1 of the current zone, and combat ends without prestige loss

### Requirement: Zone 10 Final-Boss Weapon Gate

The system SHALL block the player's attacks against the Zone 10 (Storm Citadel) final-subzone boss until the player has forged Stormbreaker. While blocked, player attacks SHALL deal no damage and SHALL show BLOCK in place of the damage. In the large and extra large layouts the zone block also names the weapon that is needed. The boss still attacks; `zones` says how such a fight can end. Non-final-subzone bosses and other zones SHALL NOT be weapon-gated.

#### Scenario: Attacking the gated Zone 10 boss without Stormbreaker

- **WHEN** the player attacks the Zone 10 final boss without having forged Stormbreaker
- **THEN** the attack deals no damage and shows BLOCK

#### Scenario: Stormbreaker unlocks the boss

- **WHEN** the player has forged Stormbreaker
- **THEN** attacks against the Zone 10 final boss proceed through the normal damage pipeline

### Requirement: Reflect damage back to the enemy

When the hero's gear carries reflection affixes, the system SHALL deal part of every hit the hero takes back to the enemy. The reflected damage SHALL be the damage of the hit after defense and damage reduction, multiplied by the total reflection percent / 100 and rounded down. When that rounds to 0, nothing SHALL be reflected. The enemy's defense SHALL NOT lower reflected damage, and reflected damage SHALL NOT be critical. An enemy that reflection defeats SHALL count as a normal kill, except for the final boss of Zone 10 without the Stormbreaker (see `zones`), and the hero SHALL survive that hit even when it takes the hero to 0 HP.

#### Scenario: Part of the hit goes back

- **WHEN** an enemy with 200 defense hits for 40 damage and the hero has 25% reflection
- **THEN** the hero loses 40 HP and the enemy loses 10 HP

#### Scenario: Reflection wins the fight

- **WHEN** a hit takes the hero to 0 HP and the reflected part takes the enemy to 0 HP
- **THEN** the enemy is defeated, the hero gets the XP for the kill, and regeneration starts
- **AND** the hit does not count as a death

### Requirement: End a stalemate

The system SHALL end a fight that lasts too long, so that a hero who can neither win nor die is not stuck. The limit SHALL be 30 seconds against an ordinary overworld enemy and 60 seconds in any dungeon room, elite and boss rooms included. The time SHALL count from the moment the enemy appears, and a death and retry against the same enemy SHALL NOT restart it.

At the limit the player SHALL retreat to the last safe zone (see "Player Death Handling") at subzone 1, with HP restored to maximum, the subzone kill count reset to zero, and no prestige loss. A stalemate SHALL clear the count of consecutive deaths and SHALL NOT be remembered for the frontier backoff. In a dungeon it SHALL also end the dungeon (see the `dungeon` capability).

#### Scenario: Ordinary enemy that does not fall

- **WHEN** the hero has fought the same ordinary overworld enemy for 30 seconds and neither side has won
- **THEN** the hero retreats to the last safe zone at subzone 1 with full HP and 0 kills

#### Scenario: Retries share one limit

- **WHEN** an ordinary enemy defeats the hero after 12 seconds and again after 24 seconds
- **THEN** the hero retreats at 30 seconds because of the stalemate, before a third death can happen

### Requirement: Keep current HP when maximum HP changes

When the player's maximum HP rises during a fight, for example because the player gains an Ascension level or etches a Max HP sigil, the system SHALL leave current HP as it is until the next regeneration. When maximum HP falls below current HP, current HP SHALL drop to the new maximum.

#### Scenario: Max HP sigil etched during a fight

- **WHEN** the player etches a sigil worth +10% maximum HP while the hero is at 120 of 200 HP
- **THEN** the hero is at 120 of 220 HP and reaches 220 with the regeneration after the next kill

### Requirement: Continue a saved fight

When a hero is loaded, the system SHALL go on with the fight or the regeneration that was saved, including the time already counted toward the next attacks. The time counted toward the enrage and toward the stalemate limit SHALL start again from zero. The `persistence` capability says what a save holds and when a strong enemy is replaced by a new one.

#### Scenario: Time limit after loading

- **WHEN** a hero in Zone 1 is saved 25 seconds into a fight with an ordinary enemy and is then loaded
- **THEN** the same fight goes on, and a stalemate can end it only after 30 more seconds
