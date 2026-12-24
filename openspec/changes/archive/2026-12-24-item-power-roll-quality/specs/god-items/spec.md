# Delta: god-items — Ceiling of the Power Scale

## ADDED Requirements

### Requirement: God Items Top the Power Scale

The system SHALL score every God Item's base power at the last zone's drop level (item level 500) and tier T9, whatever item level and tier the item itself carries, so that every God Item scores above the best possible drop from any zone. A God Item's passive SHALL count toward its roll quality as one extra affix of the matching type (Divine Bulwark as Damage Reduction, Windborne as Attack Speed, Giant's Might as Damage Percent), judged against that affix's highest roll at the God Item's own item level and allowed to exceed a perfect roll; total roll quality SHALL still be capped at 1. This SHALL affect only the power score, not the God Item's stats.

#### Scenario: God Items outscore every drop

- **WHEN** the three God Items are scored
- **THEN** Asprika scores 2304, Megingjord 2564, and Sleipnir 2600, all above the 1733 of a perfect Zone 50 T9 Legendary

#### Scenario: God Item from a save without a tier

- **WHEN** a God Item saved before tiers existed loads with the default tier T1
- **THEN** its power score is still above every possible drop
