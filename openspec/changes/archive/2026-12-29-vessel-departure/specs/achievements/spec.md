## ADDED Requirements

### Requirement: Skip achievements the game does not know

The game SHALL load an account file that names an achievement, a counter or a title this version does not have. It SHALL skip each unknown unlock, progress entry and counter, treat an unknown title as no title and keep everything else in the file. The next save leaves out what was skipped.

#### Scenario: An account from another version

- **WHEN** an account file holds Slayer I, one unlock this version does not have and that unlock as the chosen title
- **THEN** the file loads with Slayer I unlocked, one achievement counted and no title
- **AND** the next save holds Slayer I and not the unknown achievement

#### Scenario: A counter the game does not have

- **WHEN** an account file holds 7 kills and a counter this version does not have
- **THEN** the file loads with 7 kills and the next save leaves the unknown counter out
