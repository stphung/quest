## ADDED Requirements

### Requirement: Estimate damage per second in a fight

The hero's timer and damage per second (DPS) SHALL use the combat interval with all speed bonuses, before rounding up to whole ticks. Divide physical plus magic damage by that interval and multiply by `1 + critical chance × (critical multiplier − 1)`. Use the chance from attributes and equipment as a fraction without a cap. Exclude enemy defense, double strikes and other damage bonuses. Show DPS as a whole number and attack timers to tenths of a second.

#### Scenario: Faster attacks change both figures

- **WHEN** the hero has 100 combined damage, a 10% critical chance, a 2× critical multiplier, no attack speed bonuses and room to show DPS
- **THEN** the timer starts at 1.5 seconds and the display reads 73 DPS
- **AND** adding 100% attack speed halves the interval to 0.75 seconds, displayed as 0.8 seconds, and raises the estimate to 147 DPS

#### Scenario: Critical chance above 100%

- **WHEN** the hero has 100 combined damage, a 1.5-second interval, a 2× critical multiplier and 150% critical chance from attributes
- **THEN** the estimate uses a factor of 2.5 and reads 167 DPS even though a hit can only be critical once

### Requirement: Fit damage estimates beside the timers

Small and medium layouts SHALL omit the hero's DPS if the status line would overflow. Large and extra large layouts SHALL show the full estimate for each side. Use enemy damage divided by the enemy's interval, before defense. In a dungeon, room and key progress replace the hero's estimate in these larger layouts.

Known gap: At 80×30 the large layout cuts off the DPS column. A fresh hero sees the label with no number.

#### Scenario: Compact fight

- **WHEN** a hero dealing an estimated 7 DPS is in combat with both countdowns visible
- **THEN** the 40×16 layout keeps the timers and omits DPS
- **AND** at 60×24 both timers and the 7 DPS fit

#### Scenario: Enemy estimate before defense

- **WHEN** a hero fights an enemy with 96 damage and a 2-second interval at 160×45
- **THEN** the enemy row shows 48 DPS regardless of the hero's defense
