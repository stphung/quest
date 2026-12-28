# Recover interrupted saves

## Why

A failed save followed by a restart can charge a hero for a missing Haven room or pay the same Power Core cycle twice (#970). The last complete autosave may be newer than any Time Vault snapshot.

## What Changes

- Keep the previous regular save recoverable until every applicable file has been replaced.
- Recover before opening progress and before retrying. Keep live progress available after a failed save.
- Refuse to load, snapshot or replace progress if recovery cannot finish.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `persistence` — recover the last complete regular save across process restarts.

## Impact

The regular writer, startup and history operations share a local recovery check. Existing JSON files, game rules and cloud snapshots retain their formats.
