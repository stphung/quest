# Character progression

## Purpose

A hero gains XP, levels and attribute points. Prestige resets the run and adds a rank. Other rewards and purchases change that same rank without resetting the hero. This spec defines the thresholds, bonuses and estimates shown during play.

[Attributes](#requirement-turn-attributes-into-modifiers) · [Power Level](#requirement-show-power-level) · [Level costs](#requirement-convert-xp-into-levels) · [XP rate](#requirement-compute-the-xp-rate-for-kills-and-time-away) · [Time estimates](#requirement-estimate-time-to-the-next-level-and-prestige) · [Prestige](#requirement-qualify-for-the-next-prestige-rank) · [Spending ranks](#requirement-spend-prestige-ranks)

## Requirements

### Requirement: Turn attributes into modifiers

Every hero SHALL start with six nonnegative attributes at 10 each. Compute each modifier as `(value − 10) ÷ 2`, truncating toward zero. Values 7–8 give −1, 9–11 give 0, and 12–13 give +1.

#### Scenario: Fresh character attribute baseline

- **WHEN** a new character is created
- **THEN** all six attributes are 10 and every attribute modifier is +0

#### Scenario: Modifier truncates toward zero

- **WHEN** an attribute value is 7
- **THEN** its modifier is −1 (because `(7 − 10) / 2` truncates to −1), and a value of 9 yields a modifier of +0

#### Scenario: Effect of one modifier point

- **WHEN** a modifier rises by one
- **THEN** its contribution changes as shown below before other multipliers

| Attribute | Change per modifier point |
|---|---|
| Strength (STR) | +2 physical damage |
| Dexterity (DEX) | +1 defense and +1 percentage point of critical chance |
| Constitution (CON) | +10 maximum HP |
| Intelligence (INT) | +2 magic damage |
| Wisdom (WIS) | +5 percentage points to the Wisdom factor for kill and offline XP |
| Charisma (CHA) | +0.1 to the prestige factor for kill and offline XP |

### Requirement: Calculate base combat stats

With neutral modifiers and no gear, the hero SHALL have 50 maximum HP, 5 physical damage, 5 magic damage, 0 defense, 5% critical chance and a 2.0× critical multiplier. Add physical and magic damage for attacks. Round HP, each damage type, defense and critical chance down. HP and each damage type have a minimum of 1, defense and critical chance a minimum of 0. See [`combat`](../combat/spec.md) for later bonuses.

#### Scenario: First attack without bonuses

- **WHEN** a new hero attacks before any equipment or account bonus
- **THEN** the base hit is 10 before defense or critical hits

### Requirement: Count equipment in all six attributes

Quest SHALL multiply each item attribute bonus by the slot's enhancement multiplier, round it to the nearest whole point and add it to the hero's own attribute before computing modifiers. The hero's cap does not limit gear. Apply enhanced affixes after calculating the stats (see [`enhancement`](../enhancement/spec.md) and [`items`](../items/spec.md)).

#### Scenario: Attributes on gear count toward the modifier

- **WHEN** a hero with 10 STR equips a weapon with +5 STR in an unenhanced slot
- **THEN** the modifier is worked out from 15 STR (+2) and physical damage is 9 (`5 + 2 × 2`)

#### Scenario: Damage affixes multiply together

- **WHEN** a hero with 55 physical damage from attributes equips one item with +10% damage and one with +20% damage, both in unenhanced slots
- **THEN** physical damage is 72 (`55 × 1.10 × 1.20`, rounded down)

#### Scenario: Wisdom and Charisma from gear

- **WHEN** an unenhanced item adds 2 WIS and 4 CHA to a P0 hero with 10 in both and no XP affixes
- **THEN** the modifiers become +1 and +2, giving an XP rate of 1.26 per tick

### Requirement: Show Power Level

Power Level SHALL be the rounded square root of estimated damage per second times effective HP. Use fully boosted maximum HP divided by `1 − damage reduction`, with reduction as a fraction capped at 99%. Refresh the estimate during combat. It has no effect on fights and omits defense, regeneration and reflection. See [`items`](../items/spec.md) for the separate equipment comparison.

#### Scenario: More HP and more damage both raise it

- **WHEN** a hero's estimated damage per second and effective HP both double
- **THEN** its Power Level doubles before rounding

#### Scenario: Damage reduction raises it

- **WHEN** a hero gains 19% damage reduction and nothing else changes
- **THEN** its Power Level rises by about 11% (the square root of `1 / 0.81`)

### Requirement: Estimate offense for Power Level

For Power Level, Quest SHALL start with the larger of physical and magic damage. Apply damage percentages, flat prestige damage and Ascension. Multiply by the average critical factor (total chance up to 100%, with the excess in the critical multiplier as in [`combat`](../combat/spec.md)) and `1 + double strike chance`, using fractional chances. Divide by the 1.5-second interval adjusted for God Item and Storm Sigil speed. Exclude attack speed affixes and enemy defense. See [`terminal-interface`](../terminal-interface/spec.md) for the DPS beside a fight.

#### Scenario: Fresh hero's Power Level

- **WHEN** a hero has 5 damage of each type, 50 HP, 5% critical chance, 2× critical damage and no other bonuses
- **THEN** the estimate uses `5 × 1.05 ÷ 1.5 = 3.5` damage per second
- **AND** Power Level is `round(√(3.5 × 50)) = 13`

#### Scenario: Attack speed on an item

- **WHEN** the only change to a hero is an Attack Speed affix
- **THEN** the attack interval shortens and the combat DPS estimate rises, while Power Level stays the same

### Requirement: Distribute level-up points within the cap

Each level SHALL give up to 3 points. Pick one of the six attributes at random for each attempt. Add 1 only below the cap `20 + 5 × current Prestige Rank` and stop after 3 successes or 100 attempts. A previously earned value at or above the cap stays in place until another point can fit. Recalculate derived stats before the next fight update.

#### Scenario: Standard level-up distribution

- **WHEN** a level-up finds three eligible picks in the first 100 attempts
- **THEN** exactly 3 points are added across the six attributes, none exceeding the cap of `20 + 5 × current Prestige Rank`

#### Scenario: Cap scales with prestige rank

- **WHEN** the character's Prestige Rank is 10
- **THEN** each attribute's cap is 70 (`20 + 5 × 10`)

#### Scenario: All attributes already capped

- **WHEN** a level-up occurs while all six attributes sit at the cap
- **THEN** no attribute points are distributed and all attributes remain at the cap

#### Scenario: Cap falls below an attribute

- **WHEN** a hero with 60 STR spends Prestige Rank and the cap falls to 55
- **THEN** STR stays 60 and later level-ups put no points into STR

#### Scenario: Only one point fits

- **WHEN** a P0 hero has five attributes at 20 and one at 19 and the first pick is the latter
- **THEN** that attribute reaches 20 and the other two points go unused

### Requirement: Convert XP into levels

Advancing from level L SHALL cost `floor(100 × L^1.5)` XP. The cost rises with level, including 3,162 XP at level 10 and 100,000 at level 100. While enough XP remains, subtract the cost, advance one level and distribute points. Keep the surplus. See “Preserve large ranks and attributes” for the level limit.

#### Scenario: XP requirement at a given level

- **WHEN** a character is level 1
- **THEN** 100 XP is required to reach level 2, and reaching level 3 additionally requires 282 XP

#### Scenario: Multiple level-ups from one award

- **WHEN** a fresh level-1 character with 0 XP receives 400 XP at once
- **THEN** it advances to level 3 (spending 100 then 282), gains 3 attribute points per level gained, and retains the leftover 18 XP toward level 4

### Requirement: Compute the XP rate for kills and time away

The base prestige multiplier SHALL be `1 + 0.5 × rank^0.7` at every rank. The per-tick XP rate is `1.0 × (base prestige multiplier + 0.1 × CHA modifier) × (1 + 0.05 × WIS modifier) × (1 + XP Gain / 100)`. Count gear in both modifiers and add enhanced XP Gain percentages together (see [`items`](../items/spec.md)). This rate values a kill or time away. A tick by itself earns nothing.

#### Scenario: Wisdom and Charisma in the same calculation

- **WHEN** a character has Prestige Rank 1 (base multiplier 1.5), +5 WIS modifier, a +3 CHA modifier and no XP Gain affixes
- **THEN** the prestige multiplier is 1.8 (`1.5 + 3 × 0.1`) and the per-tick XP rate is 2.25 (`1.0 × 1.8 × 1.25`), scaling every kill accordingly

#### Scenario: Base multiplier follows the rank

- **WHEN** a hero's rank rises with no Charisma bonus
- **THEN** P1 gives 1.5×, P5 about 2.543×, P10 about 3.506× and P20 about 5.071×

### Requirement: Pay XP for every enemy defeated

For each kill, Quest SHALL multiply the XP rate by a uniformly random whole number from 200 through 400 inclusive. Add the Haven Training Yard and Storm Sigil XP percentages, apply that combined increase once and round down to whole XP.

#### Scenario: Baseline kill XP

- **WHEN** a Prestige Rank 0 character with neutral WIS and CHA and no bonuses defeats an enemy
- **THEN** the kill awards between 200 and 400 XP

#### Scenario: Account and sigil bonuses are added together

- **WHEN** the per-tick XP rate is 1.0, the Training Yard gives +10% and Storm Sigils give +15%, and a kill rolls 300 ticks
- **THEN** the kill awards 375 XP (`300 × 1.25`)

### Requirement: XP from activities other than kills

Fishing and dungeon bosses SHALL award XP. Challenges also award XP until Stormglass discovery. Wisdom, Charisma, XP Gain affixes, Training Yard and Storm Sigils do not scale these awards. Process levels immediately for kills, dungeon bonuses and fishing. Challenge XP arrives at once, but the level check waits for a kill, fishing tick or another level check such as offline credit. Deep missions give no hero XP.

#### Scenario: Rewards outside ordinary kill XP

- **WHEN** one of these activities succeeds
- **THEN** the named capability determines the amount

| Activity | XP awarded | Capability |
|---|---|---|
| Catching a fish | by rarity, multiplied by `1 + 0.5 × rank^0.7` | [`fishing`](../fishing/spec.md) |
| Defeating a dungeon's boss | a bonus by dungeon size, on top of the kill XP | [`dungeon`](../dungeon/spec.md) |
| Winning a challenge before Stormglass is discovered | a percentage of the XP needed for the next level | [`challenges`](../challenges/spec.md) |

#### Scenario: Fish XP ignores CHA

- **WHEN** a Prestige Rank 1 hero with a +3 CHA modifier catches a fish worth 100 XP
- **THEN** the hero gains 150 XP (`100 × 1.5`)

#### Scenario: Challenge XP waits for the next kill

- **WHEN** a hero that is 200 XP short of a level wins a challenge worth 500 XP
- **THEN** the hero's XP rises by 500 at once and the next kill or fishing tick processes the pending level if play continues

### Requirement: Apply offline XP

Time away SHALL use the same XP rate as a kill with an average roll of 300 ticks. Apply the offline bonuses in [`game-loop`](../game-loop/spec.md). Exclude the Training Yard and regular Storm Sigil XP bonus. Convert the result into levels using the usual curve.

#### Scenario: One hour away

- **WHEN** a Prestige Rank 0 hero with neutral WIS and CHA and no XP bonuses has been away for 1 hour
- **THEN** the hero gains 54,000 XP (`3600 / 5 × 0.25` kills of 300 XP each)

### Requirement: Estimate XP per hour

Every tenth tick, Quest SHALL record XP from kills and dungeon boss bonuses, including zero. If that tick processes fishing, discard the entire second. Exclude fishing, challenge and offline XP. After 10 samples show `floor(3,600 × total XP ÷ sample count)` using the latest 900 recorded seconds. Clear the history on prestige and load.

#### Scenario: Not enough data yet

- **WHEN** a hero has just been loaded and fewer than 10 seconds have been recorded
- **THEN** no XP-per-hour figure and no time to the next level are shown

#### Scenario: Time between kills counts

- **WHEN** a hero earns 300 XP with a kill every five seconds
- **THEN** the figure is about 216,000 XP per hour

#### Scenario: Prestige starts the estimate again

- **WHEN** a hero with a shown XP-per-hour figure prestiges
- **THEN** the figure disappears until 10 new seconds have been recorded

#### Scenario: Fishing at the sample boundary

- **WHEN** the hero made a kill earlier in the second and is fishing on the tenth tick
- **THEN** that second contributes neither XP nor a sample to the rate

### Requirement: Estimate time to the next level and prestige

With a positive XP rate, Quest SHALL estimate time to level from the current XP shortfall. The large layouts also estimate time to prestige while the level is too low. For level L and target T, add `40 × ((T − 0.5)^2.5 − (L + 0.5)^2.5)` for levels after the current one. Divide XP by hourly rate, multiply by 3,600 and round down to whole seconds. Omit estimates until a positive rate is available.

#### Scenario: No recent kills

- **WHEN** ten recorded seconds contain zero XP
- **THEN** the rate reads `0/hr` and neither estimate appears

#### Scenario: Prestige at level 10

- **WHEN** a P0 hero at level 3 has 18 current XP and earns 14,400 XP per hour
- **THEN** the next level needs 501 XP and shows `~2m`
- **AND** the first prestige needs about 10,711 XP, so the displayed estimate is `~44m`

### Requirement: Preserve large ranks and attributes

Prestige Rank, attributes, their caps and prestige level requirements SHALL keep values through 18,446,744,073,709,551,615. Additions and cap calculations stop at that limit. For an attribute modifier, values above 9,223,372,036,854,775,807 count as that value. A hero's level can reach at most 4,294,967,295. A higher level requirement SHALL remain out of reach even at that level.

#### Scenario: A rank larger than the highest possible level

- **WHEN** a hero has Prestige Rank 5,000,000,000
- **THEN** each attribute has a cap of 25,000,000,020 and the next prestige requires level 74,999,999,950
- **AND** even at level 4,294,967,295 the hero cannot prestige

#### Scenario: Damage from large attributes

- **WHEN** a hero has 10,000,000,010 each in Strength and Intelligence and wears no equipment
- **THEN** physical and magic damage are each 10,000,000,005, for 20,000,000,010 base damage

### Requirement: Qualify for the next Prestige Rank

A hero SHALL qualify for manual prestige only at or above the level for the next rank. Use the current rank even if it came from rewards or fell after a purchase. Below the threshold the hero SHALL keep the current run and rank.

#### Scenario: Look up a prestige tier

- **WHEN** the player checks the current name or the level needed to enter another rank
- **THEN** the tier follows this table

| Target rank | Prestige name | Level required |
|---|---|---|
| 0 | None | 0 |
| 1 | Bronze | 10 |
| 2 | Silver | 25 |
| 3 | Gold | 50 |
| 4 | Platinum | 65 |
| 5 | Diamond | 80 |
| 6 | Emerald | 90 |
| 7 | Sapphire | 100 |
| 8 | Ruby | 110 |
| 9 | Obsidian | 120 |
| 10 | Celestial | 130 |
| 11 | Astral | 140 |
| 12 | Cosmic | 150 |
| 13 | Stellar | 160 |
| 14 | Galactic | 170 |
| 15 | Transcendent | 180 |
| 16 | Divine | 190 |
| 17 | Exalted | 200 |
| 18 | Mythic | 210 |
| 19 | Legendary | 220 |
| 20 and above | Eternal | `220 + (target rank − 19) × 15` |

#### Scenario: Eligible to prestige into rank 1

- **WHEN** a Prestige Rank 0 character reaches level 10
- **THEN** it becomes eligible to prestige into rank 1 (Bronze)

#### Scenario: Below threshold is a no-op

- **WHEN** a prestige is attempted while the character's level is below the next tier's required level
- **THEN** the character state is unchanged and no rank is gained

#### Scenario: First Eternal tier

- **WHEN** a P19 hero reaches level 235
- **THEN** the hero can prestige to P20 and the following prestige will require level 250

### Requirement: Confirm a prestige

P SHALL ask only when eligible. Show losses and compare rank names, base XP multipliers and attribute caps. N or Esc cancels. Y confirms or opens Haven Vault selection. Ignore other keys. Recheck eligibility before applying any prestige effects.

Known gap: If a passive rank raises the target beyond the hero's level during confirmation, the run stays intact but the game starts a new Deep generation, requests a prestige snapshot and remembers any submitted Vault choices.

#### Scenario: Not yet eligible

- **WHEN** a Prestige Rank 0 hero at level 9 presses P
- **THEN** no question appears and nothing changes

#### Scenario: Cancel

- **WHEN** the player presses P at a sufficient level and then N
- **THEN** the question closes and level, attributes, equipment, and Prestige Rank are unchanged

#### Scenario: Passive rank changes the target

- **WHEN** a P0 hero opens the question at level 10, receives a Power Core rank and confirms while still at level 10
- **THEN** the hero stays at P1 and level 10 with no manual prestige because P2 requires level 25
- **AND** the Deep generation, Time Vault history and remembered Vault choices should stay unchanged

### Requirement: Choose the items the Vault keeps

With the Haven Vault built, Quest SHALL list all seven slots. Up and Down move the highlight. Space toggles an occupied slot. Ignore additions beyond the Vault capacity (see [`haven`](../haven/spec.md)). Enter with a full selection confirms prestige. With fewer items, require two consecutive Enter presses. Any other key withdraws the request. Esc cancels that request first or, if none is pending, leaves without prestiging.

#### Scenario: Picks fill the Vault

- **WHEN** a Vault holds 3 items and the player has picked weapon, armor, and ring and presses Enter
- **THEN** the hero prestiges, keeps those three items, and loses the other equipment

#### Scenario: Fewer picks need a second Enter

- **WHEN** a Vault holds 3 items, the player has picked only the weapon, and presses Enter once
- **THEN** the hero has not prestiged and the list asks for Enter again

#### Scenario: Cancel a partial selection

- **WHEN** the player presses Enter with space left and then presses Esc twice
- **THEN** the first Esc withdraws confirmation and the second closes the list without a reset

### Requirement: Remember Vault choices across heroes

After a prestige, Quest SHALL remember the selected slots for the account. On the next selection preselect only occupied slots, up to the current limit. Cancelling SHALL leave the previous choices unchanged.

#### Scenario: Picks are remembered

- **WHEN** the player kept weapon and ring at the last prestige, now has a weapon but no ring equipped, and opens the list again
- **THEN** only the weapon is preselected

#### Scenario: Picks apply to another hero

- **WHEN** the last prestige kept the weapon and a second hero opens the Vault with a weapon equipped
- **THEN** that hero's own weapon is selected

### Requirement: Reset the current run

On manual prestige the hero SHALL restart in Zone 1, subzone 1 at level 1, 0 XP, all attributes 10 and a fresh fight with 50 base HP. Clear equipment except Vault picks. End any active dungeon, fishing session and minigame but keep waiting challenges. See [`zones`](../zones/spec.md) for defeated bosses and account unlocks.

#### Scenario: Run state wiped on prestige

- **WHEN** a level-130 character at Prestige Rank 9 with no Haven Vault prestiges
- **THEN** its level returns to 1, XP to 0, all attributes to 10, equipment is emptied, and zone progression restarts at Zone 1 subzone 1

#### Scenario: Waiting challenges survive

- **WHEN** a hero with two challenges waiting in the challenge menu prestiges
- **THEN** both challenges are still waiting

### Requirement: Keep progress across prestiges

A successful manual prestige SHALL add 1 to both the hero's Prestige Rank and lifetime prestige count. Keep identity, play time, fishing progress, Ascension, Stormglass, Storm Sigils and Vessel flags. Keep shared achievements, Haven, Soulforge, Deep and Loom progress. The Deep records a new generation (see [`deep`](../deep/spec.md)). Only manual prestige increases the lifetime count.

#### Scenario: Rank and count advance while account state persists

- **WHEN** a character prestiges from Prestige Rank 4
- **THEN** its Prestige Rank becomes 5, its lifetime prestige count increases by 1, and its Ascension level, fishing rank, Haven, and achievements are unchanged

### Requirement: Gain combat bonuses from Prestige Rank

The current rank R SHALL give `floor(5 × R^0.7)` flat damage, `floor(3 × R^0.6)` flat defense, `min(0.5 × R, 15)` percentage points of critical chance and `floor(15 × R^0.6)` flat HP. Add damage after percentage bonuses. Add defense and HP before Ascension, and apply Storm Sigil HP after Ascension. See [`combat`](../combat/spec.md) for the full order.

#### Scenario: Bonuses at rank 10

- **WHEN** Prestige Rank is 10
- **THEN** flat damage is 25, flat defense is 11, bonus crit chance is 5%, and flat HP is 59

#### Scenario: Crit bonus caps at 15 percent

- **WHEN** Prestige Rank is 30 or higher
- **THEN** the bonus critical-hit chance is capped at 15%

#### Scenario: No bonuses before first prestige

- **WHEN** Prestige Rank is 0
- **THEN** all four flat combat bonuses are zero

### Requirement: Earn Prestige Ranks

Manual prestige, challenge wins (0–5 ranks by game and difficulty), Power Cores and the Loom's Woven Reality conversion SHALL increase the same hero's rank. The two passive sources include real time away under their own rules. Only manual prestige resets the run.

#### Scenario: Challenge win grants ranks

- **WHEN** a character at Prestige Rank 3 wins a Master-difficulty chess challenge
- **THEN** its Prestige Rank becomes 8 without any run reset

#### Scenario: Passive ranks

- **WHEN** a hero receives 2 ranks from Power Cores and 1 from Woven Reality
- **THEN** the rank rises by 3 without changing the lifetime prestige count

### Requirement: Spend Prestige Ranks

A purchase SHALL require the full price and reduce current rank immediately. Recompute caps, XP multiplier, combat bonuses, drop chance and next prestige threshold from the new rank. Keep the hero's level, attributes, lifetime prestige count and current zone. Further movement follows zones.

#### Scenario: Where ranks can be spent

- **WHEN** the hero makes one of these purchases
- **THEN** the named capability sets the price and any other requirements

| Purchase | Cost in ranks | Capability |
|---|---|---|
| Build or upgrade a Haven room | by room and tier | [`haven`](../haven/spec.md) |
| Forge the Stormbreaker | 25 | [`haven`](../haven/spec.md) |
| Attempt a Soulforge enhancement | by target level | [`enhancement`](../enhancement/spec.md) |
| Gain an Ascension level | by level | [`ascension`](../ascension/spec.md) |
| Launch the Vessel (Act 2, normally off) | 250,000 | [`vessel-act2`](../vessel-act2/spec.md) |

#### Scenario: Spending lowers the bonuses

- **WHEN** a hero at Prestige Rank 25 forges the Stormbreaker for 25 ranks
- **THEN** its Prestige Rank is 0, its attribute cap falls from 145 to 20, all four flat combat bonuses are zero, and its next prestige needs level 10
- **AND** its level, attributes, and lifetime prestige count are unchanged

#### Scenario: Not enough ranks

- **WHEN** a hero at Prestige Rank 2 tries to build a Haven room that costs 3 ranks
- **THEN** the room is not built and the Prestige Rank stays 2

### Requirement: Use current rank at progression gates

Use current Prestige Rank for discovery checks. Challenges SHALL require P1, Haven P10, and Soulforge, Deep and Stormglass P15, with additional conditions in those capabilities. Spending can block future discoveries and zone entry but keeps discovered systems. Forging Stormbreaker costs 25 ranks (see [`haven`](../haven/spec.md)). Each rank adds 1 percentage point to the base 15% mob drop chance, up to 25% (see [`items`](../items/spec.md)).

#### Scenario: System gated below its rank requirement

- **WHEN** a character is Prestige Rank 9
- **THEN** Haven discovery (requires 10+) cannot occur yet

#### Scenario: Spend below the discovery threshold

- **WHEN** the hero forges Stormbreaker at P25 and falls to P0
- **THEN** the discovered Haven stays accessible but the hero cannot discover new challenges at P0

### Requirement: Character identity and rank names

Quest SHALL give each hero a stable unique ID and a chosen name that persist through prestige (see [`character-roster`](../character-roster/spec.md)). The prestige name follows current rank. The adventurer rank SHALL follow the hero's level.

#### Scenario: Determine the adventurer rank

- **WHEN** the stats panel shows an adventurer rank
- **THEN** it uses these level ranges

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
