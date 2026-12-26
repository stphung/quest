## ADDED Requirements

### Requirement: Explain the outcome on the result screen

A win SHALL show the selected tier's reward, with the currency portion shown as a percentage of level XP until the hero discovers Stormglass and as Stormglass thereafter. A result that names the cause of a defeat SHALL distinguish giving up from losing in play. A score of zero alone SHALL NOT count as a forfeit.

#### Scenario: The same win before and after discovery

- **WHEN** the player wins Novice Chess
- **THEN** the result shows 100% level XP before Stormglass discovery or 1,000 Stormglass after discovery

#### Scenario: A crash before the first pipe

- **WHEN** the player crashes in Skyward Gauntlet before clearing a pipe
- **THEN** the result reports a crash with zero pipes cleared

#### Scenario: Walking away from a vault

- **WHEN** the player confirms a forfeit in Vault Warden with restarts left
- **THEN** the result says the player walked away and makes no claim that the restarts ran out
