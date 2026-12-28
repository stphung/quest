# Recover interrupted saves

## Context

The hero and five shared systems already replace individual JSON files atomically. The credential-free Time Vault can be unavailable, and a successful autosave can be newer than its latest snapshot.

## Goals / Non-Goals

Keep the entire previous regular save until the new one is durable. Preserve live retry, discovery gates, legacy files and independent hero and account formats. Leave gameplay, cloud protocols and separate single-file operations unchanged.

## Decisions

Before the first replacement, write one private local rollback journal through the existing atomic file writer in `core/save_file`. Record the previous contents and absence of files participating in this save. Reserve a name excluded from history and ordinary temporary cleanup. Flush directory entries before writing data and before removing the journal. Removal commits the save. Keep the journal through rollback so repeating a recovery is safe. Serialize operations on the save directory without locking a whole play session.

Both regular paths in `main_helpers/persistence` use the same operation. Recover before opening the character manager and before another save. Keep the current in-memory state on failure. History must refuse a snapshot or replacement over an unfinished save, including cloud replacements. Recovery errors stop startup with a diagnostic before terminal setup. A successful recovery needs no new screen.

Reordering the writes can reverse which half of a purchase survives. Reverting to the last snapshot could erase completed autosaves or new heroes. A new permanent save layout would require migration and changes to cloud history.

## Risks / Trade-offs

The local journal needs space and extra writes. If the folder is full or inaccessible, preserve the journal and retry after the player repairs the storage problem. A folder with no journal follows the existing load rules. Progress mixed by an older version has no reliable recovery point.

Verify with the persistence and input routing tests, `cargo test --test save_compat_tests --test character_tests --test history_tests`, the offline cloud tests, disposable game restarts and `make check`.
