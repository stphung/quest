# Character Progression: Delta

## MODIFIED Requirements

### Requirement: Prestige Resets Run Progress

The system SHALL, on a successful prestige, reset the current run: character level to 1, XP to 0, all attributes to their base value of 10, all equipment except worn God Items to a complete wipe, any items set aside by worn God Items discarded, any active dungeon cleared, any active fishing session and active minigame cleared, combat state reset to a fresh 50 base HP, and zone progression reset to Zone 1 / subzone 1 with kill counters and defeated-boss records cleared. After reset the set of unlocked zones (up to Zone 30) SHALL be recomputed from the new, higher Prestige Rank so newly-qualified zones become available. A vault-preserving prestige variant MAY instead retain a limited set of equipment slots (gated elsewhere by vault tier) while performing the same run reset.

#### Scenario: Run state wiped on prestige

- **WHEN** a level-130 character at Prestige Rank 9 wearing no God Items prestiges
- **THEN** its level returns to 1, XP to 0, all attributes to 10, equipment is emptied, and zone progression restarts at Zone 1 subzone 1

#### Scenario: Worn God Items survive

- **WHEN** a character wearing a God Item and ordinary items prestiges without a Vault
- **THEN** only the God Item remains equipped

#### Scenario: Zone unlocks recomputed for new rank

- **WHEN** the prestige raises the character to a rank meeting a higher zone's prestige requirement
- **THEN** that zone (id ≤ 30) is present in the unlocked set after the reset
