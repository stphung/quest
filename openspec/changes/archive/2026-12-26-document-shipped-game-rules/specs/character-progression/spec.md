## ADDED Requirements

### Requirement: Preserve large ranks and attributes

Prestige Rank, attributes, their caps and prestige level requirements SHALL keep values through 18,446,744,073,709,551,615. Additions and cap calculations stop at that limit. For an attribute modifier, values above 9,223,372,036,854,775,807 count as that value. A hero's level can reach at most 4,294,967,295. A higher level requirement SHALL remain out of reach even at that level.

#### Scenario: A rank larger than the highest possible level

- **WHEN** a hero has Prestige Rank 5,000,000,000
- **THEN** each attribute has a cap of 25,000,000,020 and the next prestige requires level 74,999,999,950
- **AND** even at level 4,294,967,295 the hero cannot prestige

#### Scenario: Damage from large attributes

- **WHEN** a hero has 10,000,000,010 each in Strength and Intelligence and wears no equipment
- **THEN** physical and magic damage are each 10,000,000,005, for 20,000,000,010 base damage
