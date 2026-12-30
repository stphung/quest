## ADDED Requirements

### Requirement: Local saves without version control

Quest SHALL use the current save files without initializing a repository, making snapshots or synchronizing progress. It SHALL leave any old repository and credentials untouched.

#### Scenario: Return after an upgrade

- **WHEN** the save directory contains a hero, a Git repository and a legacy cloud token
- **THEN** the hero is playable and saving updates the local files without using the repository or token
