## Decisions

Use the existing recoverable group writer for every ordinary save. A tick needs a save if any milestone occurs. Input only needs to say whether to save. Remove snapshot labels and the deferred commit queue. Keep the autosave join before foreground writes and retry on failed quit.

Open the local roster directly. Offer creation once when the initial roster is empty. Never open an old save repository, read its token or delete player data. Keep the legacy credential file out of roster scans and update backups. Players who used several machines should bring their preferred active files to each machine before upgrading.

## Verification

Exercise first launch, the unused T key, title selection, milestone writes, interrupted saves, failed quits and a pre-existing account. Check the same save and rules fixtures in Unreal.
