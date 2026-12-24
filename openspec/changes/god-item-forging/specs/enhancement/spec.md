# Enhancement: Delta

## ADDED Requirements

### Requirement: God Items Tab in the Soulforge

Once the Soulforge is discovered, its screen SHALL offer a God Items tab alongside enhancement. The tab SHALL list all three God Items with their requirement progress, the 50 Prestige Rank cost, and whether each is locked, ready, owned or worn. It SHALL let the player forge a ready item after a confirmation, and wear or take off an owned one. The confirmation SHALL show the Prestige Rank remaining after payment and the highest zone the hero could reach after the next prestige at that rank. For an owned item, the tab SHALL compare damage, effective HP and XP against the ordinary item for that slot.

#### Scenario: Progress visible from discovery

- **WHEN** the Soulforge has been discovered and the player opens the God Items tab
- **THEN** all three God Items and their requirement progress are shown, including those not started

#### Scenario: Confirmation warns about zone access

- **WHEN** a hero at Prestige Rank 62 opens the forge confirmation
- **THEN** it shows that the hero will be at Prestige Rank 12 and that the next run would be limited to Zone 6 until more ranks are earned

#### Scenario: Cancelling changes nothing

- **WHEN** the player cancels the forge confirmation
- **THEN** no Prestige Ranks are spent and nothing is forged

### Requirement: God Item Readiness Notices

When a God Item's requirement becomes met during play, the system SHALL add a combat-log message naming it. While any God Item is ready and not owned, and the Soulforge is discovered, the Soulforge entry on the main screen SHALL show a marker. The marker SHALL be derived from current progress so that it also appears for accounts that qualified before this feature existed.

#### Scenario: Requirement met during play

- **WHEN** a slot reaches +9 for the first time and Megingjord is not owned
- **THEN** a combat-log message says Megingjord can be forged and the Soulforge entry shows the marker

#### Scenario: Marker clears

- **WHEN** the last ready God Item is forged
- **THEN** the marker is no longer shown
