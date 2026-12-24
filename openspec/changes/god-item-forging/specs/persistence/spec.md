# Persistence: Delta

## ADDED Requirements

### Requirement: God Item State Storage

The system SHALL store God Item ownership in the account-level achievement record and SHALL NOT create a separate God Item file. Worn God Items and the items they set aside SHALL be stored in the character save. The set-aside field SHALL default to empty, so saves written before it existed load unchanged.

#### Scenario: Older save loads

- **WHEN** a character save without the set-aside field is loaded
- **THEN** it loads successfully with nothing set aside and all other state unchanged

#### Scenario: Restoring to before a forge

- **WHEN** the player restores a save-history snapshot taken before a God Item was forged
- **THEN** the account does not own that item, the hero is not wearing it, and the 50 Prestige Ranks are back

#### Scenario: Restoring to after a forge

- **WHEN** the player then restores a snapshot taken after the forge
- **THEN** ownership, the worn item and the reduced Prestige Rank all return together
