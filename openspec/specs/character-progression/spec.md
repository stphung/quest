# Character Progression & Prestige Specification

## Purpose

Defines how a hero grows over a single run and across prestige cycles: the six RPG attributes and their per-modifier effects, the XP-to-level curve, the random attribute growth on each level-up, and the prestige loop that trades a reset run for a higher Prestige Rank. Prestige Rank belongs to one hero. It raises attribute caps, grants flat combat bonuses, multiplies XP, and gates nearly every endgame system, and it is also the currency that several of those systems spend. This capability owns the numbers behind that growth; it references combat, Ascension, Haven, and the Deep only as systems fed, gated, or paid for by Prestige Rank.

## Requirements

### Requirement: Character Attributes And Modifiers

The system SHALL model every character with exactly six attributes — Strength (STR), Dexterity (DEX), Constitution (CON), Intelligence (INT), Wisdom (WIS), and Charisma (CHA) — each stored as a non-negative integer that starts at a base value of 10 on a fresh character. Each attribute contributes to gameplay through its modifier, computed as `(value − 10) / 2` using integer division that truncates toward zero (so values 9–11 give +0, 12–13 give +1, 7–8 give −1). Each point of modifier has a fixed effect: STR adds +2 physical damage, INT adds +2 magic damage, CON adds +10 maximum HP, DEX adds +1 defense and +1% critical-hit chance, WIS adds +5% XP from kills and offline time, and CHA adds +0.1 to the prestige XP multiplier used for that same XP.

#### Scenario: Fresh character attribute baseline

- **WHEN** a new character is created
- **THEN** all six attributes are 10 and every attribute modifier is +0

#### Scenario: Modifier truncates toward zero

- **WHEN** an attribute value is 7
- **THEN** its modifier is −1 (because `(7 − 10) / 2` truncates to −1), and a value of 9 yields a modifier of +0

### Requirement: Combat stats from attributes and equipment

The system SHALL work out the hero's combat stats from the hero's attributes, the equipped items, and the enhancement level of each slot. With every modifier at +0 and no equipment, the hero SHALL have 50 maximum HP, 5 physical damage, 5 magic damage, 0 defense, a 5% critical-hit chance, and a critical multiplier of 2.0. An attack's base damage SHALL be physical damage plus magic damage.

STR, DEX, CON, and INT bonuses on equipped items SHALL be added to the hero's own attributes before the modifiers are worked out. Each bonus SHALL first be multiplied by its slot's enhancement multiplier (see the enhancement capability) and rounded to a whole number. The attribute cap does not limit bonuses from items. The affixes (extra bonuses) of equipped items SHALL then apply; the items capability says what each one does and how several of the same kind add up.

Maximum HP, damage, defense, and critical-hit chance SHALL be rounded down to whole numbers. Maximum HP, physical damage, and magic damage SHALL be at least 1, and defense and critical-hit chance SHALL be at least 0. Bonuses from Prestige Rank, Haven, Storm Sigils, God Items, and Ascension come on top; the combat capability gives their order for damage and defense.

#### Scenario: Attributes on gear count toward the modifier

- **WHEN** a hero with 10 STR equips a weapon with +5 STR in an unenhanced slot
- **THEN** the modifier is worked out from 15 STR (+2) and physical damage is 9 (`5 + 2 × 2`)

#### Scenario: Damage affixes multiply together

- **WHEN** a hero with 55 physical damage from attributes equips one item with +10% damage and one with +20% damage, both in unenhanced slots
- **THEN** physical damage is 72 (`55 × 1.10 × 1.20`, rounded down)

### Requirement: Power Level

The system SHALL show one number for the hero's combat strength, called Power Level: the square root of damage per second times effective HP, rounded to a whole number and brought up to date while the hero fights. Damage per second SHALL count the damage bonuses, critical hits, double strikes, and the attack speed that God Items and Storm Sigils give. Effective HP SHALL be maximum HP divided by the share of damage that damage reduction lets through.

Power Level is a guide and changes nothing in a fight. It uses the larger of physical and magic damage, although an attack uses both, and it leaves out defense, HP regeneration, reflection, and attack speed from affixes on equipment. It is not the power number of an item, which the items capability owns.

#### Scenario: More HP and more damage both raise it

- **WHEN** a hero's damage per second and maximum HP both double
- **THEN** its Power Level doubles

#### Scenario: Damage reduction raises it

- **WHEN** a hero gains 19% damage reduction and nothing else changes
- **THEN** its Power Level rises by about 11% (the square root of `1 / 0.81`)

### Requirement: Level-Up Grants Random Attribute Points Within Caps

The system SHALL grant exactly 3 attribute points on each level-up, distributing them one at a time to randomly chosen attributes among the six, and SHALL skip any attribute already at its cap and retry another attribute. The attribute cap SHALL equal `20 + 5 × prestige_rank`, so a Prestige Rank 0 character caps every attribute at 20 and each additional Prestige Rank raises the cap by 5. The system SHALL make at most 100 random picks per level-up; when no attribute is below the cap, all of them miss and no points are distributed. An attribute above the cap, which happens when Prestige Rank was spent, SHALL keep its value and gain nothing until the cap is above it again. Derived stats are recalculated after level-ups so the new attributes take effect.

#### Scenario: Standard level-up distribution

- **WHEN** a character with attributes below the cap gains a level
- **THEN** exactly 3 points are added across the six attributes, none exceeding the cap of `20 + 5 × prestige_rank`

#### Scenario: Cap scales with prestige rank

- **WHEN** the character's Prestige Rank is 10
- **THEN** each attribute's cap is 70 (`20 + 5 × 10`)

#### Scenario: All attributes already capped

- **WHEN** a level-up occurs while all six attributes sit at the cap
- **THEN** no attribute points are distributed and all attributes remain at the cap

#### Scenario: Cap falls below an attribute

- **WHEN** a hero with 60 STR spends Prestige Rank and the cap falls to 55
- **THEN** STR stays 60 and later level-ups put no points into STR

### Requirement: XP-To-Level Curve

The system SHALL require `floor(100 × level^1.5)` XP to advance from a given level to the next (base 100, exponent 1.5), yielding 100 XP for level 1→2, 282 for level 2→3, 3162 for level 10→11, and 100,000 for level 100→101. The curve SHALL be strictly increasing with level. Accumulated XP SHALL be applied in a loop: while current XP meets or exceeds the requirement for the next level, the requirement is subtracted, the level increments, and attribute points are distributed — so a single large XP award can produce multiple level-ups and any surplus XP carries over toward the following level. There is no maximum level.

#### Scenario: XP requirement at a given level

- **WHEN** a character is level 1
- **THEN** 100 XP is required to reach level 2, and reaching level 3 additionally requires 282 XP

#### Scenario: Multiple level-ups from one award

- **WHEN** a level-1 character with 0 XP receives 400 XP at once
- **THEN** it advances to level 3 (spending 100 then 282), gains 3 attribute points per level gained, and retains the leftover 18 XP toward level 4

### Requirement: Kill XP is scaled by Prestige Rank, WIS, and CHA

The system SHALL award XP for every enemy defeated, equal to the passive per-tick XP rate multiplied by a random 200–400 (inclusive) tick count, then increased by the Haven Training Yard percentage plus the Storm Sigil XP percentage (the two are added together), and rounded down. The rate only sets what a kill is worth: a tick without a kill grants no XP. The passive per-tick XP rate SHALL be `1.0 × prestige_multiplier × (1 + WIS_modifier × 0.05)`, where `prestige_multiplier = (1 + 0.5 × prestige_rank^0.7) + CHA_modifier × 0.1`. At Prestige Rank 0 with neutral WIS and CHA the per-tick rate is 1.0, so a kill yields 200–400 XP before the two percentages.

WIS and CHA on equipped items and XP Gain affixes also count here; the items capability owns that rule and says what of it does not work yet. The numbers in this capability are those without such items.

#### Scenario: Baseline kill XP

- **WHEN** a Prestige Rank 0 character with +0 WIS and +0 CHA defeats an enemy
- **THEN** the kill awards between 200 and 400 XP

#### Scenario: Multipliers stack multiplicatively

- **WHEN** a character has Prestige Rank 1 (base multiplier 1.5), +5 WIS modifier, and +3 CHA modifier
- **THEN** the prestige multiplier is 1.8 (`1.5 + 3 × 0.1`) and the per-tick XP rate is 2.25 (`1.0 × 1.8 × 1.25`), scaling every kill accordingly

#### Scenario: Account and sigil bonuses are added together

- **WHEN** the per-tick XP rate is 1.0, the Training Yard gives +10% and Storm Sigils give +15%, and a kill rolls 300 ticks
- **THEN** the kill awards 375 XP (`300 × 1.25`)

### Requirement: XP from activities other than kills

The system SHALL also award XP for the activities below. WIS, CHA, the Training Yard, and Storm Sigils SHALL NOT change these amounts.

| Activity | XP awarded | Numbers owned by |
|---|---|---|
| Catching a fish | by rarity, multiplied by `1 + 0.5 × prestige_rank^0.7` | fishing |
| Defeating a dungeon's boss | a bonus by dungeon size, on top of the kill XP | dungeon |
| Winning a challenge before Stormglass is discovered | a percentage of the XP needed for the next level | challenges |

Kill, dungeon, and fishing XP SHALL be turned into levels at once. Challenge XP SHALL be added at once, and any level it pays for SHALL come with the next kill or fishing tick. Missions in the Deep grant no XP to the hero.

#### Scenario: Fish XP ignores CHA

- **WHEN** a Prestige Rank 1 hero with a +3 CHA modifier catches a fish worth 100 XP
- **THEN** the hero gains 150 XP (`100 × 1.5`)

#### Scenario: Challenge XP waits for the next kill

- **WHEN** a hero that is 200 XP short of a level wins a challenge worth 500 XP
- **THEN** the hero's XP rises by 500 at once and the level-up happens with the next kill or fishing tick

### Requirement: Offline Progression Awards Reduced Kill-Based XP

The system SHALL grant XP for time away by simulating kills at a reduced rate. The game-loop capability owns the numbers: when time away is credited, how much of it counts, the rate of kills, and the bonuses that apply. Each simulated kill SHALL be worth the average kill, 300 ticks of the same per-tick XP rate as during play, so Prestige Rank, WIS, and CHA count. The Training Yard and the Storm Sigil XP bonus SHALL NOT apply to offline XP. Offline XP feeds the same level-up loop as online XP.

#### Scenario: One hour away

- **WHEN** a Prestige Rank 0 hero with +0 WIS and +0 CHA and no offline-XP bonus has been away for 1 hour
- **THEN** the hero gains 54,000 XP (`3600 / 5 × 0.25` kills of 300 XP each)

### Requirement: XP per hour estimate

The system SHALL show an XP-per-hour figure and the time it implies until the next level and, below the level needed to prestige, until that level. The figure SHALL be an estimate of what the hero earns now: the average XP per second over the last 900 recorded seconds, multiplied by 3600. The figure and both times SHALL stay hidden until 10 seconds have been recorded. The recorded seconds SHALL NOT be saved, and a prestige SHALL clear them.

Known gap: only seconds with a kill are recorded today, so the time between kills is missing. With a kill every five seconds, the figure is five times too high and both times are five times too short. XP for time away also counts as a single second, which makes the figure far too high after a long absence.

#### Scenario: Not enough data yet

- **WHEN** a hero has just been loaded and fewer than 10 seconds have been recorded
- **THEN** no XP-per-hour figure and no time to the next level are shown

#### Scenario: Prestige starts the estimate again

- **WHEN** a hero with a shown XP-per-hour figure prestiges
- **THEN** the figure disappears until 10 new seconds have been recorded

### Requirement: Prestige Requires Meeting The Next Tier's Level Threshold

The system SHALL allow a prestige only when the character's level is at least the required level of the next Prestige Rank's tier. Required levels SHALL be: rank 1 = 10, 2 = 25, 3 = 50, 4 = 65, 5 = 80, 6 = 90, 7 = 100, 8 = 110, 9 = 120, 10 = 130, 11 = 140, 12 = 150, 13 = 160, 14 = 170, 15 = 180, 16 = 190, 17 = 200, 18 = 210, 19 = 220, and for ranks 20 and above `220 + (rank − 19) × 15`. Each Prestige Rank SHALL carry a display name — 1 Bronze, 2 Silver, 3 Gold, 4 Platinum, 5 Diamond, 6 Emerald, 7 Sapphire, 8 Ruby, 9 Obsidian, 10 Celestial, 11 Astral, 12 Cosmic, 13 Stellar, 14 Galactic, 15 Transcendent, 16 Divine, 17 Exalted, 18 Mythic, 19 Legendary, and 20+ Eternal. Attempting to prestige while below the threshold SHALL have no effect.

#### Scenario: Eligible to prestige into rank 1

- **WHEN** a Prestige Rank 0 character reaches level 10
- **THEN** it becomes eligible to prestige into rank 1 (Bronze)

#### Scenario: Below threshold is a no-op

- **WHEN** a prestige is attempted while the character's level is below the next tier's required level
- **THEN** the character state is unchanged and no rank is gained

### Requirement: Confirm a prestige

The system SHALL ask for confirmation before a prestige. Pressing P in the main view SHALL open the question only when the hero meets the level for the next rank; otherwise P SHALL do nothing. The question SHALL list what is lost, and the current and next rank name, XP multiplier, and attribute cap. Y SHALL accept, N or Esc SHALL cancel without any change, and other keys SHALL be ignored. When the Haven Vault is built, Y SHALL open the choice of items to keep instead of prestiging at once.

#### Scenario: Not yet eligible

- **WHEN** a Prestige Rank 0 hero at level 9 presses P
- **THEN** no question appears and nothing changes

#### Scenario: Cancel

- **WHEN** the player presses P at a sufficient level and then N
- **THEN** the question closes and level, attributes, equipment, and Prestige Rank are unchanged

### Requirement: Choose the items the Vault keeps

When the Haven Vault is built, the system SHALL let the player pick which equipped items survive the prestige, up to the number of items the Vault holds (see the haven capability). The list SHALL show all seven equipment slots. Space SHALL add or remove the highlighted slot; an empty slot cannot be picked, and a pick beyond the limit SHALL be ignored.

Enter SHALL prestige at once when the limit is reached. With fewer picks, the first Enter SHALL ask for a second Enter, and only a second Enter in a row SHALL prestige. Any other key SHALL withdraw that request. Esc SHALL first withdraw a pending request, and otherwise SHALL close the list without prestiging.

The system SHALL remember the picks for all heroes and preselect the same slots at the next prestige, leaving out slots that are empty and any beyond the current limit. Picks SHALL be remembered only when the prestige happens.

#### Scenario: Picks fill the Vault

- **WHEN** a Vault holds 3 items and the player has picked weapon, armor, and ring and presses Enter
- **THEN** the hero prestiges, keeps those three items, and loses the other equipment

#### Scenario: Fewer picks need a second Enter

- **WHEN** a Vault holds 3 items, the player has picked only the weapon, and presses Enter once
- **THEN** the hero has not prestiged and the list asks for Enter again

#### Scenario: Picks are remembered

- **WHEN** the player kept weapon and ring at the last prestige, now has a weapon but no ring equipped, and opens the list again
- **THEN** only the weapon is preselected

### Requirement: Prestige Resets Run Progress

The system SHALL, on a successful prestige, reset the current run: character level to 1, XP to 0, all attributes to their base value of 10, equipment to a complete wipe, any active dungeon cleared, any active fishing session and active minigame cleared, combat state reset to a fresh 50 base HP, and zone progression reset to Zone 1 / subzone 1. The zones capability owns what happens to defeated bosses and unlocked zones. Items picked for the Haven Vault SHALL be the only equipment that is kept. Challenges waiting in the challenge menu SHALL NOT be cleared.

#### Scenario: Run state wiped on prestige

- **WHEN** a level-130 character at Prestige Rank 9 with no Haven Vault prestiges
- **THEN** its level returns to 1, XP to 0, all attributes to 10, equipment is emptied, and zone progression restarts at Zone 1 subzone 1

#### Scenario: Waiting challenges survive

- **WHEN** a hero with two challenges waiting in the challenge menu prestiges
- **THEN** both challenges are still waiting

### Requirement: Prestige Preserves And Advances Account Progression

The system SHALL, on a successful prestige, increment Prestige Rank by 1 and increment the lifetime prestige count by 1, while preserving everything outside the run. The hero keeps fishing rank and lifetime fishing progression, Ascension level, Stormglass currency and Storm Sigils, identity, and accumulated play time. The progress shared by all heroes is kept too: achievements, Haven, Soulforge enhancement levels, the Deep, and the Loom. The lifetime prestige count SHALL track only manual prestige actions.

#### Scenario: Rank and count advance while account state persists

- **WHEN** a character prestiges from Prestige Rank 4
- **THEN** its Prestige Rank becomes 5, its lifetime prestige count increases by 1, and its Ascension level, fishing rank, Haven, and achievements are unchanged

### Requirement: Prestige Rank Grants Flat Combat Bonuses

The system SHALL derive four flat combat bonuses from Prestige Rank that are independent of attributes and equipment: flat damage `floor(5.0 × rank^0.7)`, flat defense `floor(3.0 × rank^0.6)`, bonus critical-hit chance `min(rank × 0.5, 15.0)` percent, and flat HP `floor(15.0 × rank^0.6)`. At Prestige Rank 0 all four bonuses SHALL be zero. These bonuses feed the combat pipeline — flat damage added after percentage multipliers and before enemy defense, flat defense and bonus crit added to the DEX-derived values, and flat HP added to maximum HP. The Ascension multiplier and then the Storm Sigil maximum-HP percentage apply to that sum.

#### Scenario: Bonuses at rank 10

- **WHEN** Prestige Rank is 10
- **THEN** flat damage is 25, flat defense is 11, bonus crit chance is 5%, and flat HP is 59

#### Scenario: Crit bonus caps at 15 percent

- **WHEN** Prestige Rank is 30 or higher
- **THEN** the bonus critical-hit chance is capped at 15%

#### Scenario: No bonuses before first prestige

- **WHEN** Prestige Rank is 0
- **THEN** all four flat combat bonuses are zero

### Requirement: Prestige Rank is earned and spent

The system SHALL treat Prestige Rank as one total that both earning and spending change. Prestige Rank SHALL be earned from multiple sources: the manual prestige action (+1 per prestige), winning challenge minigames (0 to 5 ranks, by minigame and difficulty), passive Power Core generation, and the Loom's Woven-Reality-to-Prestige-Rank conversion. Passive grants SHALL accrue over both online ticks and offline time and add to the same Prestige Rank total.

Prestige Rank SHALL be spent on the purchases below. A purchase SHALL be refused when it costs more than the hero has, so the rank never falls below 0.

| Purchase | Cost in ranks | Owned by |
|---|---|---|
| Build or upgrade a Haven room | by room and tier | haven |
| Forge the Stormbreaker | 25 | haven |
| Attempt a Soulforge enhancement | by target level | enhancement |
| Gain an Ascension level | by level | ascension |
| Launch the Vessel (Act 2, normally off) | 250,000 | vessel-act2 |

Spending SHALL at once lower everything worked out from the current rank: the attribute cap, the XP multiplier, the flat combat bonuses, the mob item-drop chance, and the level needed for the next prestige. It SHALL NOT change the hero's level, attributes, or lifetime prestige count. The hero SHALL stay in the zone it is in; the zones capability says which rank each later step needs.

#### Scenario: Challenge win grants ranks

- **WHEN** a character at Prestige Rank 3 wins a Master-difficulty chess challenge
- **THEN** its Prestige Rank becomes 8 without any run reset

#### Scenario: Spending lowers the bonuses

- **WHEN** a hero at Prestige Rank 25 forges the Stormbreaker for 25 ranks
- **THEN** its Prestige Rank is 0, its attribute cap falls from 145 to 20, all four flat combat bonuses are zero, and its next prestige needs level 10
- **AND** its level, attributes, and lifetime prestige count are unchanged

#### Scenario: Not enough ranks

- **WHEN** a hero at Prestige Rank 2 tries to build a Haven room that costs 3 ranks
- **THEN** the room is not built and the Prestige Rank stays 2

### Requirement: Prestige Rank Gates Endgame Systems And Multiplies XP

The system SHALL use Prestige Rank as the primary gate for progression and endgame systems: challenge discovery requires Prestige Rank 1+, Haven discovery requires 10+, Soulforge, the Deep, and Stormglass require 15+, the Stormbreaker weapon requires 25, and individual zones unlock at their own prestige requirements. The hero's current rank counts, so a hero that has spent ranks can fall below a gate again, but a system that has been discovered SHALL stay available. Prestige Rank SHALL also raise the attribute cap (`20 + 5 × rank`), improve mob item-drop chance (+1% per rank over a 15% base, capped at 25%), and multiply XP gain via the prestige multiplier `1 + 0.5 × rank^0.7` (P1 = 1.5×, P5 ≈ 2.543×, P10 ≈ 3.506×, P20 ≈ 5.071×). The same formula SHALL apply at every rank.

#### Scenario: System gated below its rank requirement

- **WHEN** a character is Prestige Rank 9
- **THEN** Haven discovery (requires 10+) cannot occur yet

#### Scenario: XP multiplier grows with rank

- **WHEN** Prestige Rank rises from 0 to 1
- **THEN** the base XP multiplier rises from 1.0× to 1.5×

### Requirement: Character identity and rank names

The system SHALL assign each character a stable unique identifier and a player-chosen display name, persisting both across every prestige. The character-roster capability owns which names are allowed and how a hero is renamed. The system SHALL also show two names that follow from progress: the prestige rank name from the current Prestige Rank, and an adventurer rank from the hero's level:

| Level | Adventurer rank |
|---|---|
| 1–9 | Novice |
| 10–24 | Adept |
| 25–49 | Master |
| 50–74 | Grand Master |
| 75–99 | Legend |
| 100 and above | Mythic |

#### Scenario: Adventurer rank follows the level

- **WHEN** a level-24 hero gains a level
- **THEN** its adventurer rank changes from Adept to Master

#### Scenario: Identity survives prestige

- **WHEN** a character prestiges
- **THEN** its unique identifier and display name are unchanged
