## ADDED Requirements

### Requirement: Recover the last complete regular save

Quest SHALL keep the previous regular save recoverable until the hero, achievements and all discovered shared systems have been saved together. Before loading any progress after interruption it SHALL restore the last complete save, even if newer than the latest snapshot. Recovery data SHALL stay out of the roster, snapshots and uploads.

#### Scenario: Restart before retry

- **WHEN** the game stops after only part of a regular save reached disk
- **THEN** the next session opens with the previous hero and shared progress together
- **AND** files first created by the interrupted save are absent

#### Scenario: Retry in the same session

- **WHEN** a regular save fails and the player keeps playing
- **THEN** a successful retry saves the latest live progress together
- **AND** reopening keeps that complete retry

#### Scenario: Recovery cannot finish

- **WHEN** restoring a file fails or the game stops during recovery
- **THEN** the recovery data remains available for another attempt
- **AND** Quest reports any error and does not load, snapshot or replace incomplete progress

## MODIFIED Requirements

### Requirement: Protect each file during a save

Quest SHALL write a temporary file in the same directory before replacing each destination. Temporary files SHALL stay out of the roster and history and be cleaned up on a later launch.

#### Scenario: Killed during a save

- **WHEN** the game is killed while it writes a hero's file
- **THEN** the file holds either the version from before that save or the new one, and the hero can be opened

#### Scenario: Leftover temporary file

- **WHEN** a process stops before replacing the previous save
- **THEN** the incomplete copy never appears as a hero or in the Time Vault

### Requirement: Continue after an ordinary save failure

If a file cannot be written during ordinary play, Quest SHALL warn in the ticker, keep the last successful save time and try again on the next save. Creation and rename errors are visible (see [`character-roster`](../character-roster/spec.md)). Separate games may still use the same save folder.

#### Scenario: Disk is full

- **WHEN** an autosave cannot write because the disk is full
- **THEN** the ticker reports a failed save and the next autosave tries again 30 seconds later

#### Scenario: Two games use one save folder

- **WHEN** two running games save the same hero
- **THEN** the last successful replacement wins
