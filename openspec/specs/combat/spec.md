# Combat

## Purpose

The hero fights automatically. Combat determines when each side attacks, how much damage it deals, how enemies scale with the zone, and how the hero recovers or retreats. See [`character-progression`](../character-progression/spec.md) for the hero's base stats and prestige bonuses, [`god-items`](../god-items/spec.md) for the named passives, and [`zones`](../zones/spec.md) for the consequences of defeating a boss.

[Attack order](#requirement-attack-order-on-a-combat-tick) · [Damage dealt](#requirement-damage-dealt-by-the-hero) · [Damage taken](#requirement-damage-taken-by-the-hero) · [Enemy stats](#requirement-enemy-stats-by-zone-and-subzone) · [Recovery](#requirement-hp-regeneration-after-a-kill) · [Deaths](#requirement-death-and-retries) · [Enrage](#requirement-boss-enrage) · [Stalemates](#requirement-end-a-stalemate)

## Requirements

### Requirement: Attack order on a combat tick

When an enemy is present and the hero is ready to fight, each combat tick SHALL add 100 ms to both attack timers. Check the fight's time limit first, then resolve the hero's attack, then the surviving enemy's. Each side SHALL attack when its timer reaches its interval. The enemy's timer then restarts at zero, and the hero's keeps the excess. A new enemy starts at zero. In the overworld the next enemy appears as soon as regeneration or a retreat ends.

#### Scenario: No enemy present

- **WHEN** there is no current enemy and the player is not regenerating
- **THEN** no attacks occur and combat produces no damage events that tick

#### Scenario: Player timer reaches the interval

- **WHEN** the player attack timer reaches or exceeds the effective player interval (1.5 seconds at the base attack speed)
- **THEN** the player resolves an attack and the player attack timer starts again with what it had beyond the interval

#### Scenario: A fight reaches its limit as an attack comes due

- **WHEN** an overworld boss reaches the 60-second enrage limit on the tick when the hero would deal a killing blow
- **THEN** the boss enrages before either side attacks

#### Scenario: The hero attacks first

- **WHEN** the player's attack this tick reduces the enemy to zero HP and the enemy's timer was also ready
- **THEN** the enemy does not attack this tick and combat transitions to regeneration

### Requirement: The hero's attack interval

The hero SHALL attack every `1.5 ÷ (1 + total attack speed bonus / 100)` seconds on average. Add the percentages from equipment affixes, Windborne and Storm Sigils. Attacks happen on whole ticks, so an attack SHALL carry the unused part of its last tick over to the next one, also to the next enemy. The hero's death, a retreat and a boss enrage clear it.

#### Scenario: Attack speed shortens the interval

- **WHEN** the hero's attack-speed bonuses add up to +100%
- **THEN** the interval is 0.75 seconds, and in a long fight the hero attacks after 8 ticks and after 7 ticks in turn

#### Scenario: A small bonus is never lost

- **WHEN** the hero has +10% attack speed, an interval of about 1.36 seconds, and one fight lasts 100 seconds
- **THEN** the hero attacks 73 times, against 66 times without the bonus

### Requirement: Enemy attack intervals

An ordinary enemy SHALL attack every 2.0 seconds, a non-final subzone boss every 1.8 seconds and a zone boss every 1.5 seconds. In a dungeon only the room matters. An ordinary enemy attacks every 2.0 seconds, an Elite every 1.6 seconds and the dungeon boss every 1.4 seconds.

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

### Requirement: Damage dealt by the hero

For each unblocked attack the game SHALL add physical and magic damage including gear. Increase that sum by the Giant's Might percentage, then increase the result by the combined Haven Armory and Storm Sigil percentage. Add flat prestige damage, multiply by Ascension (1× by default), subtract enemy defense with a minimum of 1 damage and finally apply any critical multiplier. Round down at each step.

#### Scenario: Apply each bonus in order

- **WHEN** a player attack resolves against an enemy with nonzero defense
- **THEN** both percentage increases apply before prestige, Ascension multiplies the result and defense reduces it before any critical hit

#### Scenario: Defense floor guarantees minimum damage

- **WHEN** the enemy's defense is greater than or equal to the damage after Ascension
- **THEN** the dealt damage is floored to 1 before any critical multiplier

#### Scenario: Damage with bonuses and defense

- **WHEN** a hero with 100 base damage, +150% from Giant's Might, +25% from the Armory, +15% from Storm Sigils, +50 prestige damage, and a 2× Ascension multiplier hits an enemy with 200 defense
- **THEN** the hit deals 600 damage (100, 250, 350, 400, 800, then 600 after defense), or 1,200 as a critical hit at the base multiplier

### Requirement: Double strikes

Each unblocked attack SHALL have a chance of a second hit equal to the Haven War Room and Storm Sigil double-strike percentages added together. The roll can be any fraction from 0 up to but excluding 100. A roll below the sum succeeds. The second hit uses the first hit's damage without another critical roll.

#### Scenario: Double strike lands a bonus hit

- **WHEN** the double-strike roll succeeds and the enemy survives the first hit
- **THEN** the second hit deals the same damage, including any critical multiplier, but only the first hit can show as critical

#### Scenario: A lethal first hit

- **WHEN** the hero rolls a double strike and the first hit defeats the enemy
- **THEN** the fight ends without a second hit

### Requirement: Critical hits

Each unblocked attack SHALL roll a whole number from 0 to 99. A roll below the combined critical chance succeeds. Add the hero's own chance (5% adjusted by Dexterity and gear) and the bonuses: Haven Watchtower, Storm Sigils and prestige (up to 15 points). A fractional total rounds up and 100% or more always succeeds. A critical hit SHALL multiply damage after defense by 2.0 plus Crit Multiplier affixes ([`items`](../items/spec.md)), plus 0.01 per point the bonuses put above 100%.

#### Scenario: Critical roll succeeds

- **WHEN** the rolled value falls under the total critical chance
- **THEN** the post-defense damage is multiplied by the critical multiplier (2× at base) and the hit is flagged as a critical

#### Scenario: Prestige critical bonus is capped

- **WHEN** prestige rank would grant more than 15 percentage points of critical chance
- **THEN** the prestige contribution to critical chance is limited to 15 percentage points

#### Scenario: Critical chance from several sources adds up

- **WHEN** the hero has a 12% base chance, +20% from the Watchtower, +5% from Storm Sigils, and +10.5% from prestige
- **THEN** the total is 47.5% and 48 of the 100 possible rolls are critical hits

#### Scenario: Critical chance above 100% raises the damage

- **WHEN** the hero has a 93% chance of their own, bonuses add 35 points, and no gear raises the critical multiplier
- **THEN** the total is 128%, every hit is critical and deals 2.28× damage

#### Scenario: Dexterity alone goes above 100%

- **WHEN** the hero has a 400% chance of their own, bonuses add 35 points, and no gear raises the critical multiplier
- **THEN** every hit is critical and deals 2.35× damage: the hero's own points above 100% add nothing

### Requirement: Damage taken by the hero

The game SHALL add flat prestige defense to the hero's defense and multiply by Ascension (1× by default). Damage Reduction affixes raise the hero's defense before this sum (see [`items`](../items/spec.md)). Subtract the result from enemy damage, then reduce what remains by the sum of Divine Bulwark and Storm Sigil damage reduction. Round down at each step with a minimum of 1 damage after each reduction. The hero SHALL lose that much HP, down to zero.

#### Scenario: Defense reduces incoming damage with a floor

- **WHEN** an enemy attack resolves and the scaled total defense is less than the enemy's damage and no further reduction applies
- **THEN** the player loses (enemy damage − total defense) HP, never less than 1

#### Scenario: Bulwark damage reduction applies after defense

- **WHEN** a damage-reduction percentage from Divine Bulwark or Storm Sigils is active
- **THEN** it is applied after defense subtraction and the result is floored at a minimum of 1 HP lost

#### Scenario: Overwhelming defense still lets one damage through

- **WHEN** the scaled total defense is greater than or equal to the enemy's damage
- **THEN** the player still loses at least 1 HP from the hit

#### Scenario: Defense and damage reduction together

- **WHEN** an enemy with 500 damage hits a hero with 100 defense, +50 prestige defense, a 2× Ascension multiplier, 30% from Divine Bulwark, and 5% from Storm Sigils
- **THEN** the total defense is 300, 200 damage is left after it, and the hero loses 130 HP

### Requirement: Enemy stats by zone and subzone

Enemy HP, damage and defense SHALL come from a fixed row for each of the 50 zones, independent of the hero's stats. Add the listed step once for each subzone after the first. Use Subzone 1 of the discovery zone for all dungeon rooms. Multiply HP and damage by independent random factors from 0.9 inclusive to 1.1 exclusive and round down to at least 1. Defense stays fixed. Ordinary enemies have random names that do not affect their stats.

#### Scenario: Enemy in the first eleven zones

- **WHEN** an enemy appears in Zones 1–11
- **THEN** its stats before random variation and any boss multipliers use these values, shown as base + step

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

#### Scenario: Deeper subzone raises base stats

- **WHEN** an enemy spawns in a later subzone of a zone
- **THEN** its pre-variance HP, damage, and defense equal the zone base plus (subzone depth − 1) times the corresponding per-depth step

#### Scenario: Variance affects HP and damage only

- **WHEN** a zone enemy is generated
- **THEN** its HP and damage are each scaled by an independent factor at least 0.9 and below 1.1
- **AND** its defense equals the computed base with no variance applied

#### Scenario: Dungeon found deep in a zone

- **WHEN** a hero discovers a dungeon in Zone 2, Subzone 3
- **THEN** a Combat room starts from 90 HP, 13 damage and 2 defense before random variation

#### Scenario: Ordinary enemy in Zone 1, Subzone 3

- **WHEN** an ordinary enemy appears in Zone 1, Subzone 3, where the base values are 73 HP and 11 damage
- **THEN** it has 65 to 80 HP, 9 to 12 damage, and no defense

#### Scenario: The jump in strength at The Expanse

- **WHEN** a hero moves from Zone 10 to Zone 11
- **THEN** the base values of the first subzone rise to about 6.2× the HP, 4.6× the damage, and 4.8× the defense

### Requirement: Fracture and Loom enemy stats

Each base value and step SHALL grow by 1.6× per zone from Zone 11 through the Fracture zones (12–30), then by 1.25× per zone from Zone 30 through the Loom zones (31–50). Each fixed whole number is within 1 of the previous zone's value times the multiplier. Use the listed numbers directly without applying the growth a second time.

#### Scenario: Enemy in a Fracture or Loom zone

- **WHEN** an enemy appears in Zones 12–50
- **THEN** its stats before random variation and any boss multipliers use these values, shown as base + step

| Zone | HP | Damage | Defense |
|---|---|---|---|
| 12 | 8,000 + 640 | 800 + 128 | 400 + 48 |
| 13 | 12,800 + 1,024 | 1,280 + 205 | 640 + 77 |
| 14 | 20,480 + 1,638 | 2,048 + 328 | 1,024 + 123 |
| 15 | 32,768 + 2,621 | 3,277 + 524 | 1,638 + 197 |
| 16 | 52,429 + 4,194 | 5,243 + 839 | 2,621 + 315 |
| 17 | 83,886 + 6,711 | 8,389 + 1,342 | 4,194 + 503 |
| 18 | 134,218 + 10,737 | 13,422 + 2,148 | 6,711 + 805 |
| 19 | 214,748 + 17,180 | 21,475 + 3,436 | 10,737 + 1,289 |
| 20 | 343,597 + 27,488 | 34,360 + 5,498 | 17,180 + 2,062 |
| 21 | 549,755 + 43,981 | 54,976 + 8,797 | 27,488 + 3,299 |
| 22 | 879,608 + 70,370 | 87,962 + 14,075 | 43,981 + 5,278 |
| 23 | 1,407,373 + 112,592 | 140,739 + 22,520 | 70,370 + 8,445 |
| 24 | 2,251,797 + 180,147 | 225,182 + 36,032 | 112,592 + 13,512 |
| 25 | 3,602,875 + 288,235 | 360,291 + 57,651 | 180,147 + 21,619 |
| 26 | 5,764,600 + 461,176 | 576,466 + 92,242 | 288,235 + 34,590 |
| 27 | 9,223,360 + 737,882 | 922,346 + 147,587 | 461,176 + 55,344 |
| 28 | 14,757,376 + 1,180,611 | 1,475,754 + 236,139 | 737,882 + 88,550 |
| 29 | 23,611,802 + 1,888,978 | 2,361,206 + 377,822 | 1,180,611 + 141,680 |
| 30 | 37,778,883 + 3,022,365 | 3,777,930 + 604,515 | 1,888,978 + 226,688 |
| 31 | 47,223,604 + 3,777,956 | 4,722,412 + 755,644 | 2,361,222 + 283,360 |
| 32 | 59,029,505 + 4,722,445 | 5,903,016 + 944,555 | 2,951,528 + 354,200 |
| 33 | 73,786,881 + 5,903,057 | 7,378,770 + 1,180,693 | 3,689,410 + 442,750 |
| 34 | 92,233,601 + 7,378,821 | 9,223,462 + 1,475,867 | 4,611,763 + 553,438 |
| 35 | 115,292,001 + 9,223,526 | 11,529,327 + 1,844,833 | 5,764,703 + 691,797 |
| 36 | 144,115,002 + 11,529,408 | 14,411,659 + 2,306,042 | 7,205,879 + 864,746 |
| 37 | 180,143,752 + 14,411,759 | 18,014,574 + 2,882,552 | 9,007,349 + 1,080,933 |
| 38 | 225,179,690 + 18,014,699 | 22,518,218 + 3,603,190 | 11,259,186 + 1,351,166 |
| 39 | 281,474,613 + 22,518,374 | 28,147,772 + 4,503,988 | 14,073,983 + 1,688,957 |
| 40 | 351,843,266 + 28,147,968 | 35,184,715 + 5,629,985 | 17,592,479 + 2,111,197 |
| 41 | 439,804,082 + 35,184,959 | 43,980,894 + 7,037,481 | 21,990,598 + 2,638,996 |
| 42 | 549,755,103 + 43,981,199 | 54,976,117 + 8,796,851 | 27,488,248 + 3,298,745 |
| 43 | 687,193,879 + 54,976,499 | 68,720,146 + 10,996,064 | 34,360,310 + 4,123,431 |
| 44 | 858,992,348 + 68,720,624 | 85,900,183 + 13,745,080 | 42,950,387 + 5,154,288 |
| 45 | 1,073,740,435 + 85,900,780 | 107,375,229 + 17,181,350 | 53,687,984 + 6,442,860 |
| 46 | 1,342,175,544 + 107,375,975 | 134,219,036 + 21,476,687 | 67,109,980 + 8,053,576 |
| 47 | 1,677,719,430 + 134,219,968 | 167,773,795 + 26,845,859 | 83,887,475 + 10,066,969 |
| 48 | 2,097,149,288 + 167,774,961 | 209,717,244 + 33,557,324 | 104,859,343 + 12,583,712 |
| 49 | 2,621,436,609 + 209,718,701 | 262,146,554 + 41,946,654 | 131,074,179 + 15,729,640 |
| 50 | 3,276,795,762 + 262,148,376 | 327,683,193 + 52,433,318 | 163,842,724 + 19,662,050 |

### Requirement: Boss and Elite stats

The subzone's named boss SHALL be the next overworld enemy after 10 ordinary kills in that subzone (see [`zones`](../zones/spec.md)). Each boss or dungeon Elite SHALL start with the stats of an ordinary enemy for that location, including depth, random variation and rounding. Apply the multipliers for the encounter and round each result down again.

#### Scenario: A stronger encounter

- **WHEN** an overworld boss or a dungeon Elite or boss appears
- **THEN** the following multipliers apply to its ordinary stats

| Encounter | HP | Damage | Defense |
|---|---|---|---|
| Subzone boss | 3.0× | 1.5× | 1.8× |
| Zone boss | 5.0× | 1.8× | 2.5× |
| Dungeon Elite | 2.2× | 1.5× | 1.6× |
| Dungeon boss | 3.5× | 1.8× | 2.0× |

#### Scenario: Boss spawns after ten kills

- **WHEN** the player reaches 10 ordinary overworld kills in the current subzone
- **THEN** the next overworld encounter is the subzone's boss

#### Scenario: Zone boss uses the higher multipliers

- **WHEN** the boss is the zone's final-subzone (zone) boss
- **THEN** its stats are scaled by 5.0× HP, 1.8× damage, and 2.5× defense over an ordinary enemy of that subzone

#### Scenario: Zone 1 boss

- **WHEN** the boss of Zone 1, Subzone 3 appears, where ordinary enemies have 65 to 80 HP and 9 to 12 damage
- **THEN** the boss has 325 to 400 HP and 16 to 21 damage

#### Scenario: The strongest bosses keep gaining HP

- **WHEN** the hero encounters the zone bosses of Zones 43–50 in order
- **THEN** each has more maximum HP than the previous one even with random variation
- **AND** the Zone 50 boss has at least 19,464,251,695 HP (4,325,389,266 × 0.9, rounded down, then multiplied by 5)

### Requirement: HP regeneration after a kill

After every kill, including dungeon enemies and bosses, the game SHALL remove the enemy and start regeneration even if the hero has full HP. Combat waits until regeneration ends. On each tick before the end, the hero SHALL regain the remaining missing HP times the fraction of the duration elapsed, rounded down. At the end the hero reaches full HP.

#### Scenario: Regeneration starts on kill

- **WHEN** an enemy dies
- **THEN** the current enemy is cleared and the player begins regenerating HP over 2.5 seconds (at the base rate)

#### Scenario: Regeneration completes to full HP

- **WHEN** the regeneration timer reaches the effective regeneration duration
- **THEN** the player's HP is set to maximum and the regeneration state ends

#### Scenario: Healing uses the remaining missing HP

- **WHEN** the hero starts a 2.5-second recovery missing 100 HP
- **THEN** the first tick restores 4 HP and the second restores 7 HP (8% of the remaining 96, rounded down)

### Requirement: Regeneration time

Regeneration SHALL take `2.5 seconds × (1 − Bedroom / 100) × (1 − delay reduction / 100) ÷ ((1 + gear regeneration / 100) × (1 + Alchemy Lab / 100))`. The Bedroom and Alchemy Lab percentages come from the Haven. Delay reduction adds Swiftstrider and Storm Sigil percentages. Regeneration ends on the first tick that reaches the duration, and the unused part of that tick SHALL count for the next recovery.

#### Scenario: Haven rooms shorten regeneration

- **WHEN** the Bedroom shortens regeneration by 50%, the Alchemy Lab speeds it up by 100%, and the hero has no other regeneration bonus
- **THEN** the effective duration is 0.625 seconds, and the hero is at full HP on the 7th tick after the kill, or on the 6th when an earlier recovery left enough time over

#### Scenario: Full delay reduction

- **WHEN** Swiftstrider and Storm Sigils reduce the delay by at least 100%
- **THEN** regeneration finishes on the next combat tick

### Requirement: Death and retries

Death SHALL restore full HP without costing any prestige. A dungeon death ends the run, clears the room's enemy and leaves overworld progress intact. Death to an overworld boss or a third consecutive death to an ordinary overworld enemy SHALL cause a retreat. On either of the first two ordinary deaths the hero retries the same enemy with both at full HP and both attack timers at zero. Dungeon deaths do not add to the count. Any kill or retreat clears it.

#### Scenario: Death inside a dungeon

- **WHEN** the player's HP reaches zero in a dungeon and the enemy survives
- **THEN** the dungeon is exited, the current enemy is cleared, HP is restored to maximum, and no prestige is lost
- **AND** a hero that had 7 kills in Zone 3, Subzone 2 before the dungeon continues there with 7 kills

#### Scenario: Death to an overworld mob retries then retreats

- **WHEN** the player dies to an ordinary overworld mob
- **THEN** the same enemy is reset to full HP and the fight continues, unless this is the third consecutive death, in which case the player retreats to the last safe zone

### Requirement: Retreat to the last safe zone

A retreat after a death or stalemate SHALL return the hero at full HP to Subzone 1 of the highest zone where the hero has defeated any boss since the last prestige, or Zone 1 if none. The subzone kill count returns to zero. Only a retreat caused by death SHALL delay reentry into the zone the hero left (see frontier backoff in [`zones`](../zones/spec.md)).

#### Scenario: Death to an overworld boss

- **WHEN** the player dies while fighting an overworld boss
- **THEN** the player retreats to the highest zone with a defeated boss at subzone 1, the subzone kill count resets to zero, and HP is restored to maximum with no prestige loss

#### Scenario: Where the last safe zone is

- **WHEN** a hero in Zone 6 dies to the boss of its first subzone and has defeated no boss in Zone 6 since the last prestige
- **THEN** the hero retreats to Zone 5, Subzone 1
- **AND** if the hero had already defeated the first boss of Zone 6 and died to the second, it would retreat to Zone 6, Subzone 1

### Requirement: Boss enrage

An overworld boss SHALL enrage after 60 seconds of combat. The hero returns at full HP to Subzone 1 of the current zone with zero kills. The game SHALL show the seconds left during the fight and say on enrage if a missing weapon blocked the hero. Enrage costs no prestige, adds no death and causes no frontier backoff. Dungeon Elites and bosses use the stalemate limit instead.

#### Scenario: Boss fight exceeds the enrage timer

- **WHEN** an overworld boss fight has been ongoing for at least 60 seconds
- **THEN** the boss enrages, the player is reset to full HP and returned to subzone 1 of the current zone, and combat ends without prestige loss

### Requirement: The Stormbreaker gate

The final boss of Zone 10 (Storm Citadel) SHALL block every attack until the account has forged Stormbreaker. Each blocked attack resets the hero's timer, deals zero damage and shows BLOCK. The large and extra large layouts also name the required weapon. The boss still attacks. See [`zones`](../zones/spec.md) for the outcome if reflection kills it. Earlier subzone bosses and all other zones have no weapon gate.

#### Scenario: Attacking the gated Zone 10 boss without Stormbreaker

- **WHEN** the player attacks the Zone 10 final boss without having forged Stormbreaker
- **THEN** the attack deals no damage and shows BLOCK

#### Scenario: Stormbreaker unlocks the boss

- **WHEN** the player has forged Stormbreaker
- **THEN** attacks against the Zone 10 final boss proceed through the normal damage pipeline

### Requirement: Reflect damage back to the enemy

The hero SHALL reflect `damage after defense and reduction × total gear reflection percent / 100`, rounded down. A result of zero deals no damage. The hero's remaining HP and the enemy's defense do not limit reflection. Reflection cannot be critical. A reflected kill SHALL resolve before the hero's death, even at 0 HP, and count like any other kill except at the Stormbreaker gate (see [`zones`](../zones/spec.md)).

#### Scenario: Part of the hit goes back

- **WHEN** an enemy with 200 defense hits for 40 damage and the hero has 25% reflection
- **THEN** the hero loses 40 HP and the enemy loses 10 HP

#### Scenario: Reflection wins the fight

- **WHEN** a hit takes the hero to 0 HP and the reflected part takes the enemy to 0 HP
- **THEN** the enemy is defeated, the hero gets the XP for the kill, and regeneration starts
- **AND** the hit does not count as a death

#### Scenario: A hit exceeds the hero's remaining HP

- **WHEN** a hero with 5 HP and 25% reflection takes a 40-damage hit from an enemy with 10 HP left
- **THEN** reflection deals 10 damage and the hero survives to regenerate

### Requirement: End a stalemate

A fight SHALL end after 30 seconds against an ordinary overworld enemy or 60 seconds in any dungeon room, including Elite and Boss rooms. Time counts from the enemy's appearance and includes retries. At the limit the hero SHALL retreat to the last safe zone without losing prestige, clear consecutive deaths and abandon any active dungeon (see [`dungeon`](../dungeon/spec.md)).

#### Scenario: Ordinary enemy that does not fall

- **WHEN** the hero has fought the same ordinary overworld enemy for 30 seconds and neither side has won
- **THEN** the hero retreats to the last safe zone at subzone 1 with full HP and 0 kills

#### Scenario: Retries share one limit

- **WHEN** an ordinary enemy defeats the hero after 12 seconds and again after 24 seconds
- **THEN** the hero retreats at 30 seconds because of the stalemate, before a third death can happen

### Requirement: Keep current HP when maximum HP changes

To find maximum HP, the game SHALL add flat prestige HP to the hero's HP from attributes and equipment, multiply by Ascension, then apply the Max HP percentage from Storm Sigils, rounding down after each multiplication. Raising maximum HP during a fight SHALL leave current HP unchanged. Lowering it below current HP SHALL bring current HP down to the new maximum.

#### Scenario: Max HP sigil etched during a fight

- **WHEN** the player etches a sigil worth +10% maximum HP while the hero is at 120 of 200 HP
- **THEN** the hero is at 120 of 220 HP and reaches 220 with the regeneration after the next kill

#### Scenario: Maximum HP falls during a fight

- **WHEN** a hero at 190 of 200 HP loses a bonus and maximum HP falls to 180
- **THEN** the hero has 180 of 180 HP

### Requirement: Continue a saved fight

When a hero is loaded, the system SHALL go on with the fight or the regeneration that was saved, including the time already counted toward the next attacks. The time counted toward the enrage and toward the stalemate limit SHALL start again from zero. The [`persistence`](../persistence/spec.md) capability says what a save holds and when a strong enemy is replaced by a new one.

#### Scenario: Saved attack progress

- **WHEN** a hero without attack speed bonuses is saved 1 second into an attack and the same fight resumes on load
- **THEN** the hero needs only another 0.5 seconds to attack

#### Scenario: Time limit after loading

- **WHEN** a hero in Zone 1 is saved 25 seconds into a fight with an ordinary enemy and is then loaded
- **THEN** the same fight goes on, and a stalemate can end it only after 30 more seconds
