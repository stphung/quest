# Items, Drops & Equipment Specification

## Purpose

Defines how the game generates, drops, scores, and equips loot. Items are produced through a single seeded generation path that stamps each one with an equipment slot, a rarity, an item level derived from the zone, and a quality tier rolled on an exponential curve. Item level and tier together scale the item's attributes and affixes, and an intrinsic, character-independent power score drives automatic equipping of upgrades. This capability covers mob and boss drop rates and rarity tables, the tier curve and multiplier table, what each affix does, item scoring, auto-equip, what happens to items that are not equipped, how items are named and shown, and the seven equipment slots. Enhancement and god items are separate capabilities that extend items rather than replace these rules.

## Requirements

### Requirement: Generate Items Through a Single Seeded Entry Point

The system SHALL generate every item through one generation routine driven by a caller-provided random number generator, so that the same seed produces the same item. Each generated item SHALL carry an equipment slot, a rarity, an item level (ilvl), a quality tier (T0–T9), attribute bonuses, a (possibly empty) list of affixes, and a procedurally generated display name. God items are the exception: they are fixed, not rolled (see `god-items`).

#### Scenario: Reproducible generation from a seed

- **WHEN** the generation routine is invoked twice with the same slot, rarity, item level, and an equivalent seeded RNG
- **THEN** it produces two items with identical tier, attributes, affixes, and display name

#### Scenario: Every item is fully populated

- **WHEN** an item is generated
- **THEN** it has the requested slot, the requested rarity, the requested item level, a tier in the range T0–T9, and a non-empty display name

### Requirement: Scale Item Level From Zone

The system SHALL set an item's level (ilvl) to the number of the hero's current zone multiplied by 10, so Zone 1 yields ilvl 10, Zone 10 yields ilvl 100, and Zone 50 yields ilvl 500. The same rule SHALL apply to every source of items. A boss's item SHALL have the level of the boss's zone, also when the defeat takes the hero to another zone. Item level SHALL contribute an ilvl multiplier of `1.0 + (ilvl − 10) / 30.0`, giving 1.0× at ilvl 10, ~2.33× at ilvl 50, 4.0× at ilvl 100, and ~17.33× at ilvl 500. An item level below 10 SHALL count as 10. Items from saves older than item levels SHALL load as ilvl 10. Those saves hold Crit Multiplier affixes in percent (5 to 50), and they SHALL load as the same bonus in today's numbers (0.05 to 0.50).

#### Scenario: Zone determines item level

- **WHEN** an item drops in Zone 1
- **THEN** the item's ilvl is 10

- **WHEN** an item drops in Zone 10
- **THEN** the item's ilvl is 100

- **WHEN** an item drops in Zone 50
- **THEN** the item's ilvl is 500, the highest any drop can have

#### Scenario: Boss that opens the next zone

- **WHEN** the zone boss of Zone 5 falls and the hero moves on to Zone 6
- **THEN** the boss's item is ilvl 50

#### Scenario: Crit Multiplier from a save without item levels

- **WHEN** an old save holds a weapon without an item level and with a Crit Multiplier affix of 30
- **THEN** it loads as ilvl 10 with a Crit Multiplier affix of 0.30, and the hero's critical hits deal 2.30× damage

#### Scenario: Higher item level yields stronger items on average

- **WHEN** many items of the same rarity are generated at ilvl 100 versus ilvl 10
- **THEN** the ilvl 100 items have a higher average attribute total because of the larger ilvl multiplier

### Requirement: Roll Item Tier On An Exponential Quality Curve

The system SHALL roll a quality tier from T0 through T9 using a fixed exponential distribution where lower tiers are common and T9 is exceedingly rare. The per-tier probabilities SHALL be:

| Tier | Probability |
|------|-------------|
| T0 | 38.0% |
| T1 | 24.0% |
| T2 | 15.0% |
| T3 | 10.0% |
| T4 | 6.0% |
| T5 | 3.5% |
| T6 | 2.0% |
| T7 | 1.0% |
| T8 | 0.4% |
| T9 | 0.1% |

An item whose recorded tier is outside the range T0–T9 SHALL be treated as T5. Items loaded from older saves that predate the tier system SHALL default to tier T1.

#### Scenario: Tier distribution over many rolls

- **WHEN** the tier roll is sampled a large number of times
- **THEN** roughly 38% land on T0, ~24% on T1, and only ~0.1% on T9, matching the table above

#### Scenario: Out-of-range tier falls back to T5

- **WHEN** an item's tier value is greater than 9
- **THEN** its quality multiplier is resolved as if it were T5

### Requirement: Apply The Tier Quality Multiplier

The system SHALL map each tier to a stat multiplier ranging from 0.40× at T0 to 1.00× at T9, and SHALL scale both attribute values and affix values by the effective multiplier `ilvl_multiplier × tier_multiplier`. The tier multipliers SHALL be:

| Tier | Multiplier |
|------|-----------|
| T0 | 0.40× |
| T1 | 0.47× |
| T2 | 0.54× |
| T3 | 0.61× |
| T4 | 0.68× |
| T5 | 0.74× |
| T6 | 0.80× |
| T7 | 0.86× |
| T8 | 0.93× |
| T9 | 1.00× |

Each scaled attribute boost SHALL be rounded to a whole number and SHALL be at least 1. Affix values SHALL be rounded to a whole number, except Crit Multiplier, which SHALL be rounded to two decimals. Affix values have no minimum, so a weak affix can round down to 0.

#### Scenario: Tier scales item strength

- **WHEN** many Legendary items of ilvl 100 are generated at T0 and at T9
- **THEN** the T9 items' attribute total is about 2.5× the T0 items' (1.00 ÷ 0.40) on average

#### Scenario: Rounding hides the tier of weak items

- **WHEN** a Common item is generated at ilvl 10
- **THEN** each of its attribute boosts is +1, whether the item is T0 or T9

#### Scenario: Combined scaling at max item level and tier

- **WHEN** an item is generated at ilvl 500 (~17.33× ilvl multiplier) and T9 (1.00× tier multiplier)
- **THEN** its base attribute and affix values are multiplied by ~17.33×

#### Scenario: A weak affix rounds down to nothing

- **WHEN** a T0 Magic item with an Attack Speed affix is generated at ilvl 10, where the base roll of 0.3 to 1.0 is multiplied by 0.40
- **THEN** the affix value rounds to 0 and the affix adds nothing

### Requirement: Assign Attributes And Affixes By Rarity

The system SHALL give each item 1 to 3 attribute boosts (each count equally likely) with per-rarity base value ranges, and a per-rarity number of affixes drawn from a pool of nine affix types. Each boost SHALL roll its own value and SHALL land on STR, DEX, CON, INT, WIS, or CHA with equal chance, so several boosts can add up on the same attribute. Where the table gives a range of affix counts, each count SHALL be equally likely. Each affix SHALL pick its type with equal chance and independently of the others, so one item can carry the same affix type more than once. The slot SHALL NOT influence which attributes or affixes an item rolls. Common items SHALL never receive affixes.

| Rarity | Base range per attribute boost (at ilvl 10, T9) | Affix count |
|--------|-------------------------------------------------|-------------|
| Common | 1 | 0 |
| Magic | 1–2 | 1 |
| Rare | 2–3 | 2–3 |
| Epic | 3–4 | 3–4 |
| Legendary/Mythic | 4–6 | 4–5 |

Affix values SHALL be drawn evenly from these base ranges and scaled by the effective ilvl × tier multiplier. Ordinary items are never Mythic, so the Mythic ranges are only used to score god items.

| Affix type | Magic | Rare | Epic | Legendary/Mythic |
|------------|-------|------|------|------------------|
| Damage, Crit Chance, Damage Reduction, HP Regen, Damage Reflection, XP Gain (each in %) | 1–3 | 2–4 | 4–6 | 6–10 |
| Attack Speed (%) | 0.3–1.0 | 0.7–1.3 | 1.3–2.0 | 2.0–3.3 |
| HP Bonus (HP) | 10–20 | 20–35 | 30–50 | 50–80 |
| Crit Multiplier | 0.05–0.10 | 0.10–0.15 | 0.15–0.25 | 0.20–0.35 |

#### Scenario: Boosts add up on one attribute

- **WHEN** a T9 Legendary of ilvl 100 rolls three attribute boosts of 6, and all three land on Strength
- **THEN** the item gives +72 Strength (3 × 6 × 4.0)

#### Scenario: Common items carry no affixes

- **WHEN** a Common item is generated
- **THEN** it has zero affixes and at least one attribute bonus

#### Scenario: Rarity governs affix count

- **WHEN** a Magic item is generated
- **THEN** it has exactly 1 affix

- **WHEN** a Legendary item is generated
- **THEN** it has between 4 and 5 affixes

### Requirement: Rank Rarity Tiers In A Fixed Order

The system SHALL define six rarity tiers ordered Common < Magic < Rare < Epic < Legendary < Mythic. The Mythic tier SHALL display as "God" and SHALL be reserved exclusively for god items; ordinary generation and drops SHALL never produce Mythic items.

#### Scenario: Rarity ordering

- **WHEN** two rarities are compared
- **THEN** Common is lowest, Legendary outranks Epic, and Mythic (displayed as "God") outranks Legendary

#### Scenario: Mythic reserved for god items

- **WHEN** an item is produced by ordinary mob or boss drops
- **THEN** its rarity is at most Legendary and is never Mythic

### Requirement: Take rarity from the item's source

The system SHALL give items only from the four sources below, and each source SHALL set the item's rarity in its own way. The chance to get an item from an enemy is set in this capability; Treasure rooms and fish catches set theirs in `dungeon` and `fishing`.

| Source | Rarity |
|--------|--------|
| Ordinary enemy, in a zone or in a dungeon's Combat room | Mob rarity roll, at most Epic |
| The boss of any subzone | Fixed boss table |
| Dungeon Treasure room | Mob rarity roll, then raised by the dungeon's size, at most Legendary |
| Fish catch | The same step as the fish's rarity, from Common to Legendary |

Dungeon Elites, dungeon bosses, challenges, the Deep, the Loom, and time spent away from the game SHALL NOT give items.

#### Scenario: Items inside a dungeon

- **WHEN** a hero clears a dungeon's Combat rooms, its Elite, its Treasure rooms, and its boss
- **THEN** items can come only from the Combat rooms and the Treasure rooms

#### Scenario: No items while away

- **WHEN** a hero comes back after 7 days away
- **THEN** the simulated kills gave experience but no items

### Requirement: Drop Items From Mobs With Prestige-Scaled Chance

The system SHALL, on a normal (non-boss) enemy kill, drop an item with probability `0.15 + prestige_rank × 0.01`, capped at 0.25 (15% base, +1% per prestige rank, hard ceiling 25%). The Trophy Hall (Haven) drop-rate bonus and the Drop Rate bonus of etched Storm Sigils SHALL be added together and applied multiplicatively to this chance, but the final drop chance SHALL never exceed 0.25. From prestige rank 10 on, the chance is 25% without any bonus, so these bonuses add nothing. Mob drops SHALL be capped at Epic rarity and SHALL never be Legendary. When an item drops, its slot SHALL be chosen at random and its item level SHALL be the current zone's ilvl.

#### Scenario: Base drop chance at prestige 0

- **WHEN** a mob is killed at prestige rank 0 with no Haven or sigil bonus
- **THEN** the item drop probability is 15%

#### Scenario: Trophy Hall raises a low drop chance

- **WHEN** a mob is killed at prestige rank 0 with a +15% Trophy Hall bonus
- **THEN** the item drop probability is 17.25% (15% × 1.15)

#### Scenario: Drop chance caps at 25%

- **WHEN** a mob is killed at prestige rank 10 or higher, with or without a Trophy Hall or sigil bonus
- **THEN** the drop probability is 25%

#### Scenario: Mobs never drop Legendary

- **WHEN** a mob drops an item, even at maximum prestige and Haven rarity bonus
- **THEN** the item's rarity is Common, Magic, Rare, or Epic — never Legendary

### Requirement: Roll Mob Drop Rarity With Prestige And Haven Modifiers

The system SHALL roll mob drop rarity from a base distribution of 60% Common, 28% Magic, 10% Rare, 2% Epic. A prestige bonus of 0.5% per rank (capped at 10%, reached at rank 20) SHALL shift weight out of Common: it lowers the Common weight (floored at 20%) and raises the Rare weight (by 60% of the bonus) with the remainder going to Epic. A Haven Workshop rarity bonus SHALL apply multiplicatively to the non-Common rates, capped at +25%, with Common absorbing the remainder (floored at 20%). With both bonuses at their maximum the rates are 37.5% Common, 35% Magic, 20% Rare, and 7.5% Epic, so Common never comes down to its 20% floor. Dungeon Treasure rooms SHALL make the same roll before their own rarity boost (see `dungeon`).

#### Scenario: Base rarity distribution

- **WHEN** mob rarity is rolled many times at prestige rank 0 with no Haven bonus
- **THEN** results approximate 60% Common, 28% Magic, 10% Rare, 2% Epic

#### Scenario: Prestige improves rarity up to rank 20

- **WHEN** mob rarity is rolled at prestige rank 20 or higher with no Haven bonus
- **THEN** the rates are 50% Common, 28% Magic, 16% Rare, and 6% Epic

#### Scenario: Haven Workshop reduces Common share

- **WHEN** mob rarity is rolled at prestige rank 0 with a +25% Workshop rarity bonus
- **THEN** the rates are 50% Common, 35% Magic, 12.5% Rare, and 2.5% Epic

### Requirement: Guarantee Boss Drops With Fixed Rarity Tables

The system SHALL always drop exactly one item when the boss of any subzone is defeated, independent of drop-chance rolls. Boss drops SHALL ignore Haven, sigil, and prestige bonuses and SHALL use fixed rarity tables. A normal boss SHALL roll 40% Magic, 35% Rare, 23% Epic, 2% Legendary. Every boss in Zone 10 SHALL roll 20% Magic, 40% Rare, 35% Epic, 5% Legendary. Bosses in Zones 11 to 50 SHALL use the normal table. Bosses SHALL never drop Common items.

#### Scenario: Boss always drops

- **WHEN** the boss of any subzone is defeated
- **THEN** exactly one item is produced, with item level equal to the zone's ilvl

#### Scenario: Zone 10 bosses have a higher Legendary rate

- **WHEN** many Zone 10 boss kills and many boss kills in other zones are compared
- **THEN** the Zone 10 bosses yield Legendary at ~5% versus ~2% for the others, including bosses in Zones 11 to 50

#### Scenario: Bosses never drop Common

- **WHEN** a boss drop rarity is rolled
- **THEN** the result is Magic, Rare, Epic, or Legendary — never Common

### Requirement: Provide Seven Equipment Slots

The system SHALL define exactly seven equipment slots — Weapon, Armor, Helmet, Gloves, Boots, Amulet, Ring — each holding at most one item. Items SHALL be assigned a slot chosen uniformly at random from these seven, whatever their source, and each slot SHALL be independently equippable. Any hero SHALL be able to wear any item: there is no level or attribute requirement. The Stormbreaker is not one of these items. It is an account achievement that takes no slot and gives no stats (see `haven` and `zones`).

#### Scenario: All slots reachable on drops

- **WHEN** many items are dropped
- **THEN** every one of the seven slots appears as a drop target

#### Scenario: Slots are independent

- **WHEN** a Weapon and an Armor item are equipped
- **THEN** both occupy their respective slots simultaneously without displacing each other

### Requirement: Apply the stats of equipped items

Every equipped item SHALL add its attributes to the hero's own attributes before the hero's combat stats are worked out (see `character-progression`). The attribute cap limits only the hero's own attributes, so items can take the total above it. A newly equipped item SHALL count from the next tick. Attributes and affix values SHALL first be scaled by the slot's Soulforge level (see `enhancement`), and each affix type SHALL then act as follows:

| Affix type | Effect | Several of the same type |
|------------|--------|--------------------------|
| Damage | Raises the hero's physical and magic damage by its percentage, before every other damage bonus (see `combat`) | Multiply |
| Crit Chance | Adds its value to the hero's critical chance in percentage points; the sum of base chance, Dexterity, and items is rounded down to a whole percent | Add up |
| Crit Multiplier | Adds its value to the 2.0× critical multiplier | Add up |
| Attack Speed | Divides the 1.5-second attack interval by (1 + total ÷ 100); the total includes other attack speed bonuses, such as Storm Sigils | Add up |
| HP Bonus | Adds its value to maximum HP, before the prestige HP bonus and the Ascension and sigil multipliers | Add up |
| Damage Reduction | Raises the defense the hero gets from Dexterity by its percentage, rounded down. It does not lower hits by a percentage, does not raise the flat prestige defense, and does nothing for a hero without a Dexterity bonus | Multiply |
| HP Regen | Divides the recovery time after a kill by (1 + total ÷ 100) | Add up |
| Damage Reflection | Deals its percentage of the damage the hero just took back to the attacker, rounded down; this can kill the attacker | Add up |
| XP Gain | Raises the experience from kills and from time away by its percentage | Add up |

Wisdom and Charisma on items SHALL raise experience in the same way as the hero's own. Affix types that were removed from the game SHALL stay on items from old saves and do nothing.

#### Scenario: Item attributes count in combat

- **WHEN** a hero with 10 Strength equips an item that gives +4 Strength
- **THEN** the hero fights with 14 Strength, and physical damage rises from 5 to 9 before other bonuses

#### Scenario: Damage affixes multiply

- **WHEN** two equipped items each carry a Damage affix of 10%
- **THEN** the hero's physical and magic damage are 1.21× what they would be without them

#### Scenario: Attack Speed affixes add up

- **WHEN** equipped items carry Attack Speed affixes of 10% and 15%, and the hero has no other attack speed bonus
- **THEN** the hero's attack interval is 1.2 seconds (1.5 ÷ 1.25)

#### Scenario: A Crit Multiplier affix raises critical hits

- **WHEN** a hero equips an item with a Crit Multiplier affix of 1.40, the best roll in Zone 10
- **THEN** the hero's critical hits deal 3.40× damage instead of 2.0×

#### Scenario: XP Gain raises experience

- **WHEN** a hero equips an item with a 40% XP Gain affix and no attributes
- **THEN** each kill gives 1.4× the experience it would give without the item

#### Scenario: XP Gain affixes add up

- **WHEN** a hero wears two items without attributes, one with a 40% and one with a 50% XP Gain affix
- **THEN** each kill gives 1.9× the experience it would give without them

### Requirement: Score Item Power Intrinsically

The system SHALL compute an intrinsic, character-independent power score for each item, on the fly and without storing it, as `rarity base × ilvl multiplier × tier multiplier × (1 + 0.25 × roll quality)`, rounded to an integer. The same item SHALL always produce the same power score regardless of who holds it. The rarity bases SHALL be:

| Rarity | Base |
|--------|------|
| Common | 10 |
| Magic | 20 |
| Rare | 35 |
| Epic | 55 |
| Legendary | 80 |
| God (Mythic) | 120 |

Roll quality SHALL range from 0 to 1. It is the sum of the item's attribute total and each affix value, each divided by the highest value the generator could have rolled for that item's rarity, item level, and tier, divided by the number of rolls the rarity can have (one for attributes plus its maximum affix count). Each ordinary roll SHALL count for at most 1 and at least 0, an affix the item did not roll SHALL count as 0, and unknown affixes SHALL count as 0. The highest possible rolls SHALL come from the same range definitions the generator uses. An item level above the last zone's drop level (500) SHALL score as that level. God items are scored by the `god-items` capability's ceiling rule.

#### Scenario: Perfect roll adds a quarter

- **WHEN** a T9 Legendary of item level 500 has the highest possible attribute total and five affixes at their highest possible value
- **THEN** its power score is 1733 (80 × 17.33 × 1.00 × 1.25)

#### Scenario: Higher tier beats lucky rolls

- **WHEN** the worst possible T9 roll is compared with the best possible T6 roll of the same rarity and item level
- **THEN** the T9 item's power is at least as high

#### Scenario: Roll luck is bounded

- **WHEN** the best and worst possible rolls of the same rarity, item level, and tier are compared
- **THEN** their power scores differ by a factor of at most 1.3

#### Scenario: Power rises with zone

- **WHEN** the median power of generated Legendary items is taken for each of the 50 zones
- **THEN** it strictly increases from each zone to the next

#### Scenario: Gaining an affix never lowers power

- **WHEN** an affix of any type and value is added to an item
- **THEN** the item's power score does not decrease

#### Scenario: Legacy values outside today's ranges

- **WHEN** an item from an old save has an unknown affix, or a value above what the generator can roll today
- **THEN** the unknown affix adds nothing and the oversized value counts as a perfect roll

#### Scenario: Power is build-independent

- **WHEN** the same item is scored for two different characters
- **THEN** both compute the identical power number

### Requirement: Auto-Equip Higher-Power Items

The system SHALL automatically equip a newly acquired item into its slot when the item's intrinsic power is strictly greater than the currently equipped item's power (treating an empty slot as power 0); on equal power it SHALL keep the incumbent. An item that would replace another one SHALL also not make the hero weaker: the hero's average damage over time multiplied by its maximum HP SHALL be at least as high with the new item as with the old one. Damage over time counts critical hits, attack speed, the slot's Soulforge level, and the hero's other bonuses. Defense, HP regeneration, reflection, and experience do not count. An empty slot SHALL take any item, and a God Item SHALL replace any ordinary one. A Mythic ("God") item SHALL never be auto-replaced by an item of any lower rarity.

#### Scenario: Upgrade replaces incumbent

- **WHEN** a new item has strictly higher power than the item in its slot
- **THEN** the new item is equipped, replacing the old one

#### Scenario: Equal or lower power is rejected

- **WHEN** a new item has power equal to or lower than the equipped item
- **THEN** the equipped item is kept and the new item is not auto-equipped

#### Scenario: An upgrade that weakens the hero is refused

- **WHEN** a hero wears a Common weapon with +20 Strength and finds an Epic weapon with more power, no attributes, and only an XP Gain affix
- **THEN** the Common weapon is kept, and the Epic one is treated like any other item that is not equipped

#### Scenario: Damage can be traded for HP

- **WHEN** an item with more power lowers the hero's damage over time by 10% and raises its maximum HP by 20%
- **THEN** the item is equipped, because the product of the two rises by 8%

#### Scenario: God items are protected

- **WHEN** a Mythic (God) item is equipped and a higher-power Legendary item is offered for the same slot
- **THEN** the Mythic item is retained and the Legendary is not auto-equipped

### Requirement: Keep no spare items

The system SHALL have no inventory, and the player SHALL NOT be able to equip or remove an item by hand. An item that is not equipped, whether from an enemy, a Treasure room, or a fish, SHALL be gone at once, and SHALL be salvaged for Stormglass if the hero can earn it (see `stormglass`). An item that an upgrade replaces SHALL be gone as well, without any Stormglass.

#### Scenario: Weaker drop is salvaged

- **WHEN** a hero who has discovered Stormglass finds a weapon with less power than the equipped one
- **THEN** the found weapon is not equipped, and the hero gets its Stormglass value

#### Scenario: Replaced item is gone

- **WHEN** a dropped armor replaces the equipped armor
- **THEN** the old armor cannot be put back on, and it gives no Stormglass

#### Scenario: Fishing find is treated like any other item

- **WHEN** a hero with an empty Ring slot catches a fish that yields a ring
- **THEN** the hero wears the ring

### Requirement: Show an item's quality

When an enemy or a Treasure room gives an item, the system SHALL show its rarity, tier, name, zone (item level ÷ 10), and power, and SHALL mark it if it was equipped. A fishing find SHALL show only its name. The equipment list SHALL show the same details for every worn item (see `terminal-interface`), and next to its power what the slot's Soulforge level adds to it (power × Soulforge multiplier, rounded, minus the power).

#### Scenario: Equipment list shows the Soulforge share of power

- **WHEN** an equipped item has a power of 400 and its slot is at +5 (1.30×)
- **THEN** the equipment list shows a power of 400 and a bonus of 120

#### Scenario: Drop announcement

- **WHEN** a T6 Epic from Zone 20 drops and is equipped
- **THEN** the announcement shows that it is Epic, T6, and from Zone 20, with its name and power, and marks it as equipped

### Requirement: Name items from slot, rarity, and first affix

The system SHALL pick each item's base name at random from the names for its slot: six for a Weapon and four for every other slot. A Common item SHALL carry only the base name, and a Magic item SHALL carry the base name after a fixed quality word. A Rare, Epic, or Legendary item SHALL also carry a word or a phrase that belongs to the type of its first affix, as a word before or a phrase after the base name with equal chance.

#### Scenario: Name reveals the first affix

- **WHEN** the first affix of a Rare pair of boots is Attack Speed
- **THEN** its name combines a base name for boots with the word or the phrase for Attack Speed, such as "Swift Boots" or "Boots of Haste"

#### Scenario: Common item has a plain name

- **WHEN** a Common Ring drops
- **THEN** its name is one of the four base names for a Ring and nothing else
