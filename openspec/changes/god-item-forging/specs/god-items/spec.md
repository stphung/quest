# God Items: Delta

## MODIFIED Requirements

### Requirement: God Item Acquisition

The system SHALL grant ownership of a God Item only through its forge action or the adoption rule for already-worn items; no procedural drop or discovery roll SHALL produce a God Item. Forging SHALL succeed only when that God Item's requirement is met, the account does not already own it, and the forging hero has at least 50 Prestige Ranks. A successful forge SHALL deduct exactly 50 Prestige Ranks from that hero, record account ownership, wear the item in its slot, and record a "Forged {name}" save-history snapshot. Forging SHALL have no chance of failure. A refused forge SHALL change nothing. The debug menu MAY forge without the requirement or cost.

#### Scenario: Forging a ready God Item

- **WHEN** a hero with 62 Prestige Ranks forges Sleipnir and its requirement is met
- **THEN** the hero has 12 Prestige Ranks, the account owns Sleipnir, and the hero is wearing it in the Boots slot

#### Scenario: Not enough Prestige Ranks

- **WHEN** a hero with 49 Prestige Ranks tries to forge a ready God Item
- **THEN** the forge is refused and no ranks, ownership or equipment change

#### Scenario: Requirement not met

- **WHEN** a hero tries to forge a God Item whose requirement is incomplete
- **THEN** the forge is refused and nothing changes

#### Scenario: Already owned

- **WHEN** a hero tries to forge a God Item the account already owns
- **THEN** the forge is refused and no ranks are spent

## ADDED Requirements

### Requirement: God Item Forge Requirements

The system SHALL treat each God Item as ready to forge when its requirement is met from account-level records:

- **Asprika**: at least one completed cycle of The Expanse (Zone 11).
- **Sleipnir**: Master-difficulty wins in at least 3 different challenge games, and any equipment slot having ever reached +7.
- **Megingjord**: any equipment slot having ever reached +9.

Progress SHALL count achievements earned before this feature existed, SHALL be shared by all heroes on the account, and SHALL NOT decrease when a Soulforge level is later lost.

#### Scenario: Existing progress counts

- **WHEN** an account that completed an Expanse cycle before this feature existed is loaded
- **THEN** Asprika is ready to forge

#### Scenario: Repeat wins in one game count once

- **WHEN** the account has beaten only Chess at Master, any number of times
- **THEN** Sleipnir's challenge progress is 1 of 3

#### Scenario: Both Sleipnir conditions are needed

- **WHEN** the account has Master wins in 3 different games but no slot has ever reached +7
- **THEN** Sleipnir is not ready

#### Scenario: Losing a level keeps progress

- **WHEN** a slot reaches +9 and later falls to +7
- **THEN** Megingjord's requirement remains met

### Requirement: Account-Wide God Item Ownership

Ownership of a forged God Item SHALL be permanent and account-wide. Every hero on the account SHALL be able to wear an owned God Item at no cost, with no minimum level or Prestige Rank. Deleting the hero who forged it SHALL NOT remove ownership.

#### Scenario: Second hero wears an owned item

- **WHEN** one hero has forged Megingjord and a different, newly created hero chooses to wear it
- **THEN** the second hero wears Megingjord and spends no Prestige Ranks

### Requirement: Wearing and Taking Off God Items

The system SHALL let a hero wear or take off an owned God Item at any time at no cost. Wearing one SHALL set aside the item it displaces, holding at most one item per slot for that hero. Taking the God Item off SHALL return the set-aside item unchanged, or leave the slot empty if there is none. Drops received while the God Item is worn SHALL NOT replace the set-aside item. Auto-equip SHALL NOT put a God Item back on. Prestige SHALL discard set-aside items.

#### Scenario: Swap is lossless

- **WHEN** a hero wearing a Legendary ring wears Megingjord and later takes it off without prestiging
- **THEN** the same Legendary ring is back in the slot with identical stats, and the account still owns Megingjord

#### Scenario: Nothing was set aside

- **WHEN** a hero takes off a God Item and no item was set aside for that slot
- **THEN** the slot is empty and the next item found for it is auto-equipped as normal

#### Scenario: Prestige clears set-aside items

- **WHEN** a hero wearing a God Item with an item set aside prestiges
- **THEN** the God Item is still worn and the set-aside item is gone

### Requirement: God Items Persist Through Prestige

A worn God Item SHALL remain worn through every prestige, whether or not the Vault is built, and SHALL provide its bonuses from the first moment of the new run.

#### Scenario: Prestige without a Vault

- **WHEN** a hero wearing Sleipnir and six ordinary items prestiges with no Vault built
- **THEN** Sleipnir is still worn and the six ordinary items are cleared

### Requirement: Adoption of Already-Worn God Items

When a hero is loaded wearing a God Item the account does not own, the system SHALL grant the account ownership at no cost and SHALL NOT remove or alter the item. This SHALL also apply after a save-history restore, a timeline fork or switch, and a cloud reload.

#### Scenario: Save with an unowned God Item

- **WHEN** a save whose hero wears Megingjord is loaded and the account does not own Megingjord
- **THEN** the account owns Megingjord, the hero still wears it, and no Prestige Ranks are spent
