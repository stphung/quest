# Delta: items — Power From Base and Roll Quality

## MODIFIED Requirements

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
