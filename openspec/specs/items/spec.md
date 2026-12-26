# Items, drops and equipment

## Purpose

Define how ordinary loot is rolled, named, scored and equipped, how its bonuses stack, and where discarded items go. The [`enhancement`](../enhancement/spec.md) and [`god-items`](../god-items/spec.md) capabilities cover the Soulforge and fixed artifacts.

[Quality tiers](#requirement-roll-a-quality-tier-on-an-exponential-curve) · [Affixes](#requirement-roll-affix-types-and-values-independently) · [Rarity](#requirement-take-rarity-from-the-items-source) · [Drop rates](#requirement-raise-the-mob-drop-chance-with-prestige) · [Power](#requirement-score-item-power-independently-of-the-hero) · [Auto-equip](#requirement-equip-a-stronger-item-automatically) · [Names](#requirement-name-items-from-slot-rarity-and-first-affix)

## Requirements

### Requirement: Generate ordinary items from one seed

All ordinary items SHALL use one generation routine with the caller's random number generator. Given the same seed, slot, rarity and item level (ilvl), it SHALL produce the same quality tier (T0–T9), attribute bonuses, affixes and display name. God Items have fixed properties (see [`god-items`](../god-items/spec.md)).

#### Scenario: Reproducible generation from a seed

- **WHEN** the generation routine is invoked twice with the same slot, rarity, item level, and an equivalent seeded RNG
- **THEN** it produces two items with identical tier, attributes, affixes, and display name

#### Scenario: Every item is fully populated

- **WHEN** an item is generated
- **THEN** it has the requested slot, the requested rarity, the requested item level, a tier in the range T0–T9, and a non-empty display name

### Requirement: Set item level from the zone

Every ordinary drop SHALL have an item level of 10 times the hero's zone number. A boss's drop uses the zone where the fight took place even if the hero advances. The multiplier for stats SHALL be `1 + (ilvl − 10) / 30`, treating levels below 10 as 10. It gives 1.0× at ilvl 10, about 2.33× at 50, 4.0× at 100 and about 17.33× at 500.

#### Scenario: Zone determines item level

- **WHEN** the hero finds one item each in Zones 1, 10 and 50
- **THEN** their item levels are 10, 100 and 500 respectively
- **AND** no ordinary drop has an item level above 500

#### Scenario: Boss that opens the next zone

- **WHEN** the zone boss of Zone 5 falls and the hero moves on to Zone 6
- **THEN** the boss's item is ilvl 50

#### Scenario: Higher item level yields stronger items on average

- **WHEN** many items of the same rarity are generated at ilvl 100 versus ilvl 10
- **THEN** the ilvl 100 items have a higher average attribute total because of the larger ilvl multiplier

### Requirement: Read equipment from older saves

An item with no recorded level SHALL load at ilvl 10. One with no tier SHALL load at T1. On equipped items at ilvl 10, a Crit Multiplier value of 1.0 or more SHALL be divided by 100 on load. This converts the old 5–50 percent range to 0.05–0.50. Retired affixes remain on old items and have no effect.

#### Scenario: Crit Multiplier from a save without item levels

- **WHEN** an old save holds a weapon without an item level and with a Crit Multiplier affix of 30
- **THEN** it loads as ilvl 10 with a Crit Multiplier affix of 0.30, and the hero's critical hits deal 2.30× damage

#### Scenario: A modern Crit Multiplier survives a reload

- **WHEN** a saved ilvl 100 item has a Crit Multiplier of 1.40
- **THEN** the item keeps its full 1.40 bonus

### Requirement: Roll a quality tier on an exponential curve

Each ordinary item SHALL roll a tier from T0 to T9 using the same exponential distribution regardless of rarity or zone. For a recorded tier outside that range the game SHALL use the T5 multiplier.

#### Scenario: Choose the tier of a new drop

- **WHEN** the game rolls the quality of an ordinary item
- **THEN** the chance of each tier is given by its row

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

#### Scenario: Tier distribution over many rolls

- **WHEN** the tier roll is sampled a large number of times
- **THEN** roughly 38% land on T0, ~24% on T1, and only ~0.1% on T9, matching the table above

#### Scenario: Out-of-range tier falls back to T5

- **WHEN** an item's tier value is greater than 9
- **THEN** its quality multiplier is resolved as if it were T5

### Requirement: Scale attributes and affixes by tier

The game SHALL multiply each attribute boost and affix by the item level multiplier and the tier multiplier. It SHALL round boosts to whole numbers with a minimum of 1. It SHALL round Crit Multiplier to two decimals and other affixes to whole numbers. Affixes can round down to 0.

#### Scenario: Apply the item's tier

- **WHEN** an item has a tier in the table
- **THEN** its unrounded attribute and affix values use the corresponding multiplier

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

### Requirement: Roll attributes and affixes by rarity

An ordinary item SHALL receive 1, 2 or 3 attribute boosts with equal chances. Each boost rolls its own whole base value and independently picks STR, DEX, CON, INT, WIS or CHA with equal chances. Repeats add up. The slot does not affect these rolls or the affixes. Rarity SHALL set the base range per boost and the affix count, with equal chances within each range. Mythic ranges serve only to score God Items.

#### Scenario: Choose bonuses for an item

- **WHEN** the game generates an ordinary item of a given rarity
- **THEN** the value of each boost before scaling and the number of affixes fall in its row

| Rarity | Base range per attribute boost (at ilvl 10, T9) | Affix count |
|--------|-------------------------------------------------|-------------|
| Common | 1 | 0 |
| Magic | 1–2 | 1 |
| Rare | 2–3 | 2–3 |
| Epic | 3–4 | 3–4 |
| Legendary/Mythic | 4–6 | 4–5 |

#### Scenario: Boosts add up on one attribute

- **WHEN** a T9 Legendary of ilvl 100 rolls three attribute boosts of 6, and all three land on Strength
- **THEN** the item gives +72 Strength (3 × 6 × 4.0)

#### Scenario: Common items carry no affixes

- **WHEN** a Common item is generated
- **THEN** it has zero affixes and at least one attribute bonus

#### Scenario: Rarity governs affix count

- **WHEN** the hero finds a Magic item and a Legendary item
- **THEN** the Magic item has exactly 1 affix and the Legendary item has 4 or 5

### Requirement: Roll affix types and values independently

Each affix SHALL choose one of nine types with equal chances, including types already on the item. Its base value SHALL be uniform over the range for its type and rarity before item level and tier scaling. Mythic ranges serve only to score God Items.

#### Scenario: An item rolls a particular affix

- **WHEN** a Magic, Rare, Epic or Legendary item rolls an affix
- **THEN** the game draws its base value from the matching row and rarity column

| Affix type | Magic | Rare | Epic | Legendary/Mythic |
|------------|-------|------|------|------------------|
| Damage, Crit Chance, Damage Reduction, HP Regen, Damage Reflection, XP Gain (each in %) | 1–3 | 2–4 | 4–6 | 6–10 |
| Attack Speed (%) | 0.3–1.0 | 0.7–1.3 | 1.3–2.0 | 2.0–3.3 |
| HP Bonus (HP) | 10–20 | 20–35 | 30–50 | 50–80 |
| Crit Multiplier | 0.05–0.10 | 0.10–0.15 | 0.15–0.25 | 0.20–0.35 |

#### Scenario: Two affixes of the same type

- **WHEN** a Rare item rolls Damage on its first affix
- **THEN** its second affix still has a 1 in 9 chance to be Damage

### Requirement: Order rarities from Common to God

Rarities SHALL rank Common < Magic < Rare < Epic < Legendary < Mythic. Only God Items can be Mythic, shown as “God” (see [`god-items`](../god-items/spec.md)).

#### Scenario: Rarity ordering

- **WHEN** two rarities are compared
- **THEN** Common is lowest, Legendary outranks Epic, and Mythic (displayed as "God") outranks Legendary

#### Scenario: Mythic reserved for god items

- **WHEN** an item is produced by ordinary mob or boss drops
- **THEN** its rarity is at most Legendary and is never Mythic

### Requirement: Take rarity from the item's source

Ordinary loot SHALL come only from the four sources in the table. The source determines its rarity. This capability sets enemy drop chances. See [`dungeon`](../dungeon/spec.md) and [`fishing`](../fishing/spec.md) for the chances from Treasure rooms and catches. Dungeon Elites, dungeon bosses, challenges, the Deep, the Loom and time away SHALL NOT give items.

#### Scenario: Identify the rarity roll for a drop

- **WHEN** an ordinary item drops
- **THEN** its source determines which rule sets the rarity

| Source | Rarity |
|--------|--------|
| Ordinary enemy, in a zone or in a dungeon's Combat room | Mob rarity roll, at most Epic |
| The boss of any subzone | Fixed boss table |
| Dungeon Treasure room | Mob rarity roll, then raised by the dungeon's size, at most Legendary |
| Fish catch | The same step as the fish's rarity, from Common to Legendary |

#### Scenario: Items inside a dungeon

- **WHEN** a hero clears a dungeon's Combat rooms, its Elite, its Treasure rooms, and its boss
- **THEN** items can come only from the Combat rooms and the Treasure rooms

#### Scenario: No items while away

- **WHEN** a hero comes back after 7 days away
- **THEN** the simulated kills gave experience but no items

### Requirement: Raise the mob drop chance with prestige

An ordinary enemy SHALL have a 15% chance to drop an item, plus 1 percentage point per Prestige Rank up to 25%. Then multiply by `1 + (Trophy Hall % + etched Drop Rate sigil %) / 100`, with no further cap. Mob drops SHALL be at most Epic and use a random slot and the current zone's item level.

#### Scenario: Base drop chance at prestige 0

- **WHEN** a mob is killed at prestige rank 0 with no Haven or sigil bonus
- **THEN** the item drop probability is 15%

#### Scenario: Trophy Hall raises a low drop chance

- **WHEN** a mob is killed at prestige rank 0 with a +15% Trophy Hall bonus
- **THEN** the item drop probability is 17.25% (15% × 1.15)

#### Scenario: Prestige stops at 25% and the bonuses count on top

- **WHEN** a mob is killed at prestige rank 10 or higher
- **THEN** the drop probability is 25%, or 28.75% with a +15% Trophy Hall, or 31.25% with a +10% Drop Rate sigil as well

#### Scenario: Mobs never drop Legendary

- **WHEN** a mob drops an item, even at maximum prestige and Haven rarity bonus
- **THEN** the item's rarity is Common, Magic, Rare, or Epic — never Legendary

### Requirement: Improve mob rarity with prestige and the Workshop

Mob rarity SHALL start at 60% Common, 28% Magic, 10% Rare and 2% Epic. Each Prestige Rank through P20 shifts 0.5 percentage points from Common, 60% to Rare and 40% to Epic. The Haven Workshop then raises every non-Common rate by its percentage, capped at +25%. Common takes the remainder with a 20% floor at both steps. Treasure rooms use this roll before their own boost (see [`dungeon`](../dungeon/spec.md)).

#### Scenario: Base rarity distribution

- **WHEN** mob rarity is rolled many times at prestige rank 0 with no Haven bonus
- **THEN** results approximate 60% Common, 28% Magic, 10% Rare, 2% Epic

#### Scenario: Prestige improves rarity up to rank 20

- **WHEN** mob rarity is rolled at prestige rank 20 or higher with no Haven bonus
- **THEN** the rates are 50% Common, 28% Magic, 16% Rare, and 6% Epic

#### Scenario: Haven Workshop reduces Common share

- **WHEN** mob rarity is rolled at prestige rank 0 with a +25% Workshop rarity bonus
- **THEN** the rates are 50% Common, 35% Magic, 12.5% Rare, and 2.5% Epic

#### Scenario: Both rarity bonuses reach their limits

- **WHEN** the hero is at P20 or higher with a +25% Workshop bonus
- **THEN** the rates are 37.5% Common, 35% Magic, 20% Rare and 7.5% Epic
- **AND** even here Common stays above the 20% floor

### Requirement: Guarantee one item from each subzone boss

Defeating any subzone or zone boss SHALL yield one item regardless of Haven, sigil, prestige or drop chance bonuses. Every Zone 10 boss rolls 20% Magic, 40% Rare, 35% Epic and 5% Legendary. All other zones, including 11–50, roll 40% Magic, 35% Rare, 23% Epic and 2% Legendary. No boss drops Common. The weapon gate in [`zones`](../zones/spec.md) can prevent a defeat.

#### Scenario: Boss always drops

- **WHEN** the boss of any subzone is defeated
- **THEN** exactly one item is produced, with item level equal to the zone's ilvl

#### Scenario: Zone 10 bosses have a higher Legendary rate

- **WHEN** many Zone 10 boss kills and many boss kills in other zones are compared
- **THEN** the Zone 10 bosses yield Legendary at ~5% versus ~2% for the others, including bosses in Zones 11 to 50

#### Scenario: Bosses never drop Common

- **WHEN** a boss drop rarity is rolled
- **THEN** the result is Magic, Rare, Epic, or Legendary — never Common

#### Scenario: Reflection without the Stormbreaker

- **WHEN** reflection takes the last boss of Zone 10 to zero HP while the weapon gate still holds
- **THEN** the kill grants XP but no boss item

### Requirement: Provide seven equipment slots

Each hero SHALL have seven independent slots holding one item each at most. Ordinary drops SHALL choose uniformly among Weapon, Armor, Helmet, Gloves, Boots, Amulet and Ring. God Items have fixed slots. No item requires a level or attributes. The Stormbreaker is an account achievement, takes no slot and gives no stats (see [`haven`](../haven/spec.md) and [`zones`](../zones/spec.md)).

#### Scenario: All slots reachable on drops

- **WHEN** many items are dropped
- **THEN** every one of the seven slots appears as a drop target

#### Scenario: Slots are independent

- **WHEN** a Weapon and an Armor item are equipped
- **THEN** both occupy their respective slots simultaneously without displacing each other

### Requirement: Apply the stats of equipped items

From the next tick, the hero SHALL gain the equipped item's attributes and affixes scaled by that slot's Soulforge level (see [`enhancement`](../enhancement/spec.md)). Item attributes add to the hero's own before combat stats are calculated and can exceed the hero's attribute cap. Wisdom and Charisma on equipment affect XP just like the hero's own (see [`character-progression`](../character-progression/spec.md)).

#### Scenario: Combine affixes across equipped items

- **WHEN** one or more equipped items have affixes of the same type
- **THEN** their scaled values combine and affect the hero as shown in the matching row

| Affix type | Effect | Several of the same type |
|------------|--------|--------------------------|
| Damage | Multiplies physical and magic damage before other bonuses. Round each down after all Damage affixes (see [`combat`](../combat/spec.md)) | Multiply |
| Crit Chance | Adds its value to the hero's critical chance in percentage points. The sum of base chance, Dexterity, and items is rounded down to a whole percent | Add up |
| Crit Multiplier | Adds its value to the 2.0× critical multiplier | Add up |
| Attack Speed | Divides the 1.5-second attack interval by (1 + total ÷ 100). The total includes other attack speed bonuses, such as Storm Sigils | Add up |
| HP Bonus | Adds to maximum HP. Round down before the prestige HP bonus and the Ascension and sigil multipliers | Add up |
| Damage Reduction | Raises the defense the hero gets from Dexterity by its percentage, rounded down. It does not lower hits by a percentage, does not raise the flat prestige defense, and does nothing for a hero without a Dexterity bonus | Multiply |
| HP Regen | Divides the recovery time after a kill by (1 + total ÷ 100) | Add up |
| Damage Reflection | Deals its percentage of the damage the hero just took back to the attacker, rounded down. This can kill the attacker | Add up |
| XP Gain | Raises the experience from kills and from time away by its percentage | Add up |

#### Scenario: Item attributes count in combat

- **WHEN** a hero with 10 Strength equips an item that gives +4 Strength
- **THEN** the hero fights with 14 Strength, and physical damage rises from 5 to 9 before other bonuses

#### Scenario: Damage affixes multiply

- **WHEN** two equipped items each give 10% Damage and no other damage bonuses apply
- **THEN** physical and magic damage each multiply by 1.21 before rounding down, so 5 of each becomes 6 of each

#### Scenario: Attack Speed affixes add up

- **WHEN** equipped items carry Attack Speed affixes of 10% and 15%, and the hero has no other attack speed bonus
- **THEN** the hero's attack interval is 1.2 seconds (1.5 ÷ 1.25)

#### Scenario: A Crit Multiplier affix raises critical hits

- **WHEN** a hero equips an item with a Crit Multiplier affix of 1.40, the best single roll in Zone 10, with no other critical damage bonuses or enhancement
- **THEN** the hero's critical hits deal 3.40× damage instead of 2.0×

#### Scenario: XP Gain raises experience

- **WHEN** a hero gains 40% XP Gain from one item, with no other XP Gain affixes or change in Wisdom or Charisma
- **THEN** the same kill roll gives 1.4× the XP before rounding down

#### Scenario: XP Gain affixes add up

- **WHEN** the hero's only XP Gain bonuses are 40% and 50% from two items
- **THEN** the same kill roll gives 1.9× the XP before rounding down, with other bonuses unchanged

### Requirement: Score item power independently of the hero

The game SHALL compute power when needed without storing it. Round `rarity base × ilvl multiplier × tier multiplier × (1 + 0.25 × roll quality)` to the nearest integer. For ordinary items the base power uses at most ilvl 500, the highest drop level. God Items use the ceiling rule in [`god-items`](../god-items/spec.md). The same item SHALL always score the same for every hero.

#### Scenario: Choose the base for a power score

- **WHEN** an item is scored
- **THEN** the game uses the base for its rarity before applying multipliers

| Rarity | Base |
|--------|------|
| Common | 10 |
| Magic | 20 |
| Rare | 35 |
| Epic | 55 |
| Legendary | 80 |
| God (Mythic) | 120 |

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

#### Scenario: Power is build-independent

- **WHEN** the same item is scored for two different characters
- **THEN** both compute the identical power number

### Requirement: Measure the quality of an item's rolls

Roll quality SHALL average the attribute total and each affix as fractions of their maximum rolls. Use the generator's ranges at the item's own rarity, level and tier. Count the attribute total once and divide the sum by 1 plus the maximum affix count. Each ordinary fraction and the final quality SHALL be limited to 0–1. Missing or unknown affixes and affixes with a maximum of zero count as zero.

#### Scenario: Gaining an affix never lowers power

- **WHEN** an affix of any type and value is added to an item
- **THEN** the item's power score does not decrease

#### Scenario: Legacy values outside today's ranges

- **WHEN** an item from an old save has an unknown affix, or a value above what the generator can roll today
- **THEN** the unknown affix adds nothing and the oversized value counts as a perfect roll

### Requirement: Equip a stronger item automatically

An empty slot SHALL take any drop. For an ordinary replacement, the new item MUST have strictly more power and keep or raise the hero's average damage per second times maximum HP. The hero keeps the old item on equal power. A God Item SHALL replace any ordinary item and can never be displaced by one.

#### Scenario: Upgrade replaces incumbent

- **WHEN** a new ordinary item has strictly higher power and leaves average damage per second times maximum HP unchanged
- **THEN** the new item is equipped, replacing the old one

#### Scenario: Equal or lower power is rejected

- **WHEN** a new item has power equal to or lower than the equipped item
- **THEN** the equipped item is kept and the new item is not auto-equipped

#### Scenario: God items are protected

- **WHEN** a Mythic (God) item is equipped and a higher-power Legendary item is offered for the same slot
- **THEN** the Mythic item is retained and the Legendary is not auto-equipped

### Requirement: Compare the hero's strength before replacing equipment

The comparison SHALL include physical and magic damage together, critical chance and damage as in a fight, attack speed, slot enhancements and the hero's other damage and maximum HP bonuses. It SHALL ignore defense, HP regeneration, reflection and XP.

#### Scenario: An upgrade that weakens the hero is refused

- **WHEN** a hero wears a Common weapon with +20 Strength and finds an Epic weapon with more power, only Wisdom boosts and only XP Gain affixes
- **THEN** the Common weapon is kept, and the Epic one is treated like any other item that is not equipped

#### Scenario: Damage can be traded for HP

- **WHEN** an item with more power lowers the hero's damage over time by 10% and raises its maximum HP by 20%
- **THEN** the item is equipped, because the product of the two rises by 8%

#### Scenario: Higher damage with lower item power

- **WHEN** a weapon would increase the hero's damage and leave HP unchanged but has less item power
- **THEN** the hero keeps the current weapon

### Requirement: Keep no spare items

The system SHALL have no inventory, and the player SHALL NOT be able to equip or remove an item by hand. An item that is not equipped, whether from an enemy, a Treasure room, or a fish, SHALL be gone at once, and SHALL be salvaged for Stormglass if the hero can earn it (see [`stormglass`](../stormglass/spec.md)). An item that an upgrade replaces SHALL be gone as well, without any Stormglass.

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

When an enemy or a Treasure room gives an item, the system SHALL show its rarity, tier, name, zone (item level ÷ 10), and power, and SHALL mark it if it was equipped. A fishing find SHALL show only its name. The equipment list SHALL show the same details for every worn item (see [`terminal-interface`](../terminal-interface/spec.md)), and next to its power what the slot's Soulforge level adds to it (power × Soulforge multiplier, rounded, minus the power).

#### Scenario: Equipment list shows the Soulforge share of power

- **WHEN** an equipped item has a power of 400 and its slot is at +5 (1.30×)
- **THEN** the equipment list shows a power of 400 and a bonus of 120

#### Scenario: Drop announcement

- **WHEN** a T6 Epic from Zone 20 drops and is equipped
- **THEN** the announcement shows that it is Epic, T6, and from Zone 20, with its name and power, and marks it as equipped

### Requirement: Name items from slot, rarity, and first affix

The game SHALL pick an ordinary item's base name at random from six names for Weapon or four for each other slot. Common items use just that name. Magic items put “Fine” before it. Rare, Epic and Legendary items add a word before or a phrase after it with equal chances, chosen by the first affix.

#### Scenario: Name reveals the first affix

- **WHEN** the first affix of a Rare pair of boots is Attack Speed
- **THEN** its name combines a base name for boots with the word or the phrase for Attack Speed, such as "Swift Boots" or "Boots of Haste"

#### Scenario: Common item has a plain name

- **WHEN** a Common Ring drops
- **THEN** its name is one of the four base names for a Ring and nothing else
