## MODIFIED Requirements

### Requirement: Save milestones during play

Quest SHALL save immediately on achievement unlocks, discovery of a shared system, a zone victory that advances the hero, dungeon completion, catching the Storm Leviathan, the first full watch of the Vessel's departure and offline XP credited after computer sleep. Deep and Loom milestones also trigger saves.

#### Scenario: Automatic progress

- **WHEN** a mission finishes, a mercenary recovers, offers refresh, a Core or the Loom pays ranks, a Shuttle finishes, an Extractor unlocks or a pattern completes
- **THEN** the game saves the progress without waiting for the next autosave

#### Scenario: A zone cycles

- **WHEN** a boss victory returns the hero to the first subzone of the same zone and unlocks no achievement
- **THEN** the zone result alone does not trigger a save
