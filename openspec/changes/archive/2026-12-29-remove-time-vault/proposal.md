## Why

Retire Time Vault and the GitHub sync built on its timelines. The game can save locally without a repository, credentials or conflict resolution.

## What Changes

- **BREAKING** Remove timeline browsing, restores, forks, snapshot creation and cloud linking and sync.
- Keep the active saves, automatic recovery, update backups and immediate local saves.
- Leave old repositories and credentials in place for their owners.

## Capabilities

### Modified Capabilities

- `persistence` keeps active saves local and ignores legacy metadata.
- Retire `time-vault` and remove its controls and promises from the other capabilities.

## Impact

Quest drops its Git client. Unreal consumes the shared input and save code and needs a separate pin review. Its own Steam Cloud support is independent.
