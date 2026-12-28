## ADDED Requirements

### Requirement: Upload current progress on request
Manual upload SHALL snapshot current progress before starting the upload. A save or snapshot failure SHALL stop the upload and show an error.

#### Scenario: Manual upload after gaining a level
- **WHEN** a player confirms an upload after leveling without reaching a milestone
- **THEN** the uploaded timeline includes the new level
