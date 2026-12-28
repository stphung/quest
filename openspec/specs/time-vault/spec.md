# Time Vault and cloud saves

## Purpose

The Time Vault keeps snapshots of the whole save folder. A player can review progress, restore an earlier save, play alternate timelines and sync the history with one GitHub repository. See [`persistence`](../persistence/spec.md) for the individual files.

[Milestones](#requirement-record-milestones) · [History](#requirement-browse-timelines-and-snapshots) · [Restore](#requirement-restore-a-past-snapshot) · [Cloud setup](#requirement-link-a-cloud-repository) · [Conflicts](#requirement-resolve-one-timeline-at-a-time) · [New computer](#requirement-restore-cloud-saves-on-an-unplayed-computer) · [Timelines](#requirement-fork-a-timeline) · [Timeouts](#requirement-end-stalled-cloud-operations)

## Requirements

### Requirement: Initialize the Time Vault

Outside debug mode, Quest SHALL open the save folder's Git history or create one on the `main` timeline, with an initial snapshot labeled “Initialize save history”. It SHALL ignore temporary save files and `.cloud.json`, including copies of the cloud settings in backups, and stop tracking the root settings file if an older version captured it.

#### Scenario: First run creates the vault

- **WHEN** the game starts and the save directory has no existing history repository
- **THEN** a repository is created, all current save files are captured into an initial snapshot named "Initialize save history"
- **AND** the primary timeline is named "main"
- **AND** the cloud-configuration file is excluded from tracked history

#### Scenario: Existing vault is reused

- **WHEN** the game starts and a history repository already exists in the save directory
- **THEN** the existing repository is opened and no additional initial snapshot is created

#### Scenario: Debug mode keeps no history

- **WHEN** the game runs with `--debug`
- **THEN** no snapshot is recorded, and the Time Vault does not open

### Requirement: Record milestones

Quest SHALL request snapshots for a zone boss victory that advances the hero, dungeon completion, catching the Storm Leviathan, unlocking an achievement, prestige, Ascension, a challenge win, Haven construction or upgrade, Soulforge success or failure, Storm Sigil activation, Chrono Surge completion, Vessel launch, first arrival and the Last Crossing.

#### Scenario: Milestone records a snapshot

- **WHEN** the hero defeats the zone boss of Zone 5 and moves on to Zone 6
- **THEN** a new snapshot is added to the active timeline describing that milestone

#### Scenario: Dungeon completed

- **WHEN** the hero defeats the boss of a dungeon
- **THEN** a new snapshot named "Completed a dungeon" is added to the active timeline

#### Scenario: A zone cycles

- **WHEN** the hero defeats the final boss of Zone 10 while a retreat still blocks advancing
- **THEN** the cycle alone adds no zone victory snapshot
- **AND** any newly earned achievement can still trigger its own snapshot

### Requirement: Combine closely spaced milestones

A queued snapshot SHALL wait until at least 0.5 seconds after the latest save indicator started. On the Voyage there is no indicator or delay. Pending milestones share one snapshot. The last one names it, except that an achievement SHALL never replace a pending label.

#### Scenario: A dungeon victory earns an achievement

- **WHEN** the hero completes a dungeon and earns an achievement before the pending snapshot runs
- **THEN** the label stays “Completed a dungeon” and the snapshot includes both

#### Scenario: A second save restarts the wait

- **WHEN** a new milestone starts the save indicator 0.3 seconds after the first one
- **THEN** the combined snapshot waits until at least 0.8 seconds after the first save

### Requirement: Keep the whole save folder together

Snapshots SHALL include all tracked saves and update backups. A new backup alone SHALL trigger neither a new snapshot nor a cloud conflict. It joins the next snapshot. Changes to older backups count as progress. Restores, forks, switches and downloads SHALL keep the local backups even if the target lacks them.

#### Scenario: Restore from before an update

- **WHEN** the player runs `quest update` and then restores an older snapshot
- **THEN** the update backup is still available in `backups/`

#### Scenario: An earlier backup changes

- **WHEN** the player modifies a file already in a tracked backup
- **THEN** the next snapshot request detects a change

### Requirement: Capture outstanding changes on exit

Returning from a hero SHALL finish background saving and snapshot the session, using any pending milestone as the label. If the exit save fails, Quest SHALL keep the session open and defer any queued snapshot until a complete save succeeds. Closing the program from the roster SHALL request another snapshot when at least one entry remains. Unchanged contents SHALL produce no duplicate snapshot.

#### Scenario: Leaving the game records a snapshot

- **WHEN** the player quits to the start screen without having reached a milestone since the last snapshot
- **THEN** a new snapshot with the progress of the whole session is added to the active timeline

#### Scenario: A failed exit save while a milestone is waiting

- **WHEN** a milestone is waiting for a snapshot and a shared file fails to save on exit
- **THEN** no snapshot or upload of the partial save occurs
- **AND** a successful retry records the complete save with the waiting milestone label

#### Scenario: No change means no snapshot

- **WHEN** a snapshot is requested but the save contents are identical to the most recent snapshot
- **THEN** no new snapshot is added

#### Scenario: A new hero has never been played

- **WHEN** the player creates a hero and quits from the roster
- **THEN** the new hero is in the last snapshot

### Requirement: Keep autosaves separate from snapshots

The 30-second autosave SHALL write files without adding a Time Vault snapshot. Routine combat, XP and level gains alone SHALL leave the history unchanged.

#### Scenario: Autosave does not snapshot

- **WHEN** the 30-second autosave fires
- **THEN** the save files are written to disk
- **AND** no new snapshot is added to the history

#### Scenario: Routine combat does not snapshot

- **WHEN** the hero defeats an ordinary enemy or gains experience without hitting a milestone
- **THEN** no new snapshot is added

### Requirement: Read progress from the snapshot label

A hero snapshot SHALL use `<description> | Lv<level> P<prestige> Z<zone>-<subzone> <H>h<MM>m @<name>`. Show the description, hero name when recorded, local date and time, first 7 characters of the snapshot ID, level, rank, zone and play time as space permits. Read progress from the label, using zero for missing numbers. Start-screen snapshots use the last saved readable hero when available.

#### Scenario: Snapshot encodes progress

- **WHEN** a level-18 hero at prestige 0 in zone 2 subzone 3 with 2h15m playtime named "Hero" records a snapshot
- **THEN** the snapshot label ends with `| Lv18 P0 Z2-3 2h15m @Hero`

#### Scenario: Metadata read back for browsing

- **WHEN** the Time Vault lists a snapshot
- **THEN** it takes the short identifier and local time from the history and reads level, prestige, zone and play time from the label

#### Scenario: A rank above the 32-bit limit

- **WHEN** the label includes `Lv18 P5000000000 Z2-3 2h05m @Hero`
- **THEN** the card reports P5000000000, Zone 2 and 2h 05m

#### Scenario: A snapshot without hero data

- **WHEN** the Time Vault reads the original “Initialize save history” snapshot
- **THEN** the level, rank, zone and play time fields default to zero

### Requirement: Browse timelines and snapshots

The Time Vault SHALL list the active timeline first and the others alphabetically. Show snapshots newest first. Up and Down move within a panel. Tab and Shift+Tab change panels. Selecting a different timeline SHALL reset the snapshot selection to its newest entry. Esc closes the browser.

#### Scenario: Open the Time Vault

- **WHEN** the player opens the Time Vault
- **THEN** the timelines are listed with the active timeline first, then the others alphabetically
- **AND** the selected timeline's snapshots are shown newest first

#### Scenario: Inspect another timeline

- **WHEN** the player moves to a different timeline with Down, then presses Tab
- **THEN** the newest snapshot of that timeline is selected without switching the running game

### Requirement: Restore a past snapshot

Enter on an active timeline's snapshot SHALL ask for confirmation and warn that the restore replaces all heroes and shared progress. Esc cancels. Enter again SHALL save and snapshot current progress first. If the chosen files differ, append them as a new snapshot with one `Restored: ` prefix and the original label. Keep later snapshots and the timeline's ancestry intact.

#### Scenario: Restore requires confirmation

- **WHEN** the player chooses to restore a snapshot but does not confirm
- **THEN** no restore occurs and the save state is unchanged

#### Scenario: One hero's stats describe a snapshot of the whole roster

- **WHEN** the player selects a snapshot labeled with one hero's name and progress
- **THEN** the card and confirmation identify that hero, and the confirmation explains that the restore affects all heroes and shared progress
- **AND** a snapshot with no hero name still shows the same warning

#### Scenario: A restore can be undone

- **WHEN** the player restores an earlier snapshot and then restores the safety point taken just before it
- **THEN** the game reloads at the progress from before the first restore

#### Scenario: A cloud pull does not undo a restore

- **WHEN** the player restores an earlier snapshot after the later ones were pushed to the cloud, and an automatic pull follows
- **THEN** the restored save stays in place, and the next push sends the restore to the cloud

#### Scenario: Restore identical files

- **WHEN** the target's files, including retained backups, already match the latest snapshot
- **THEN** no duplicate restore snapshot is created

### Requirement: Reload replaced progress together

After a restore, fork, switch, download or conflict resolution replaces the active saves, Quest SHALL reload all shared systems and the active hero together. Return to the roster if the hero is missing. During play restart the Loom and passive rank clocks, close the Exchange and clear any surge and its summary. Keep Deep mission deadlines.

#### Scenario: Account-wide progress follows the reload

- **WHEN** the save files are replaced by a restore, a fork, a timeline switch, or a cloud pull or conflict resolution
- **THEN** the Haven, Soulforge, achievements, Deep, and Loom are all reloaded from those files along with the character
- **AND** the next save writes the reloaded progress rather than the progress held before the reload
- **AND** if a hero is in play, the Loom's clock and the clocks for the Prestige Ranks from Power Cores and from the Loom restart, so the time since the snapshot brings nothing
- **AND** Deep missions keep their original end times, so any that ended after the snapshot was taken complete at once

#### Scenario: The hero is not in the restored files

- **WHEN** the save files are replaced while a hero is in play and the new files do not contain that hero
- **THEN** the account-wide progress is reloaded and the game returns to the start screen without saving the hero

#### Scenario: A cloud pull finds nothing new

- **WHEN** a cloud pull completes without changing the active timeline
- **THEN** the running game is not reloaded and keeps progress that has not been saved yet

### Requirement: Handle elapsed time after a restore

A restore during play SHALL give no offline credit for the age of the snapshot. A restore at the start screen SHALL use the ordinary time-away rules on the next hero load (see [`game-loop`](../game-loop/spec.md)). Deep missions still finish at their saved times.

#### Scenario: Restore reloads earlier state

- **WHEN** the player selects an earlier snapshot on the active timeline during play and confirms the restore
- **THEN** the current state is first saved and snapshotted as a safety point
- **AND** the game reloads at the chosen snapshot's state
- **AND** nothing is credited for the time since that snapshot

#### Scenario: Restore on the start screen

- **WHEN** the player restores a snapshot from two days ago on the start screen and then opens the hero
- **THEN** the hero gets those two days as time away

### Requirement: Link a cloud repository

With the timeline panel selected, C SHALL start linking when no cloud is linked. Validate the player's GitHub personal access token, then offer to create a repository or select an existing one. Show private status. List up to 100 repositories under the player's `quest-time-vaults` topic. If none are found, list up to 100 repositories the player owns, most recently updated first.

#### Scenario: Repositories with the Quest topic

- **WHEN** the account has two repositories with the topic and three without it
- **THEN** only the two tagged repositories and the creation option appear

#### Scenario: Older saves without the topic

- **WHEN** the topic search returns no repositories
- **THEN** the player can choose from their own repositories

### Requirement: Create a save repository

A new repository name SHALL have 1 to 30 ASCII letters, digits, hyphens or underscores. The input converts letters to lowercase and ignores unsupported or excess characters. A new repository SHALL be private by default. Tab toggles visibility before creation.

#### Scenario: Create a repository

- **WHEN** the player enters a valid token and creates a repository without changing its visibility
- **THEN** a private repository is created in the player's GitHub account and linked

### Requirement: Manage the cloud link

G in the timeline panel SHALL open the linked repository's menu when available. Offer upload, download, changing repositories, replacing the token and unlinking. Upload, download and unlink require confirmation. Token fields SHALL reveal at most the last four characters and the token SHALL stay out of new snapshots.

#### Scenario: A letter that no token has

- **WHEN** the player types or pastes a letter such as é into a token field
- **THEN** the game goes on, and the field shows only the last four characters

#### Scenario: Unlink the cloud

- **WHEN** the player unlinks the cloud and confirms
- **THEN** the token is removed from this computer and syncing stops
- **AND** every timeline remains, both here and in the cloud

#### Scenario: Replace the token

- **WHEN** the player enters a new token for the linked cloud
- **THEN** the same repository stays linked, and a conflict that is not settled stays open

### Requirement: Upload eligible timelines during play

After an ordinary queued milestone snapshot, or after linking in play without a conflict, Quest SHALL try to upload all eligible timelines. Skip conflicting timelines and protect newer cloud versions. Allow only one cloud operation at a time. A skipped request leaves outstanding snapshots for the next upload. Direct arrival snapshots can wait for the start screen to sync.

#### Scenario: A snapshot is uploaded

- **WHEN** a new snapshot is recorded while a cloud is linked and no cloud operation is running
- **THEN** the local timelines are uploaded in the background

#### Scenario: The cloud has a newer version

- **WHEN** another computer has uploaded a newer version of a timeline that this one has not downloaded yet, and an upload runs
- **THEN** the cloud keeps its version, and the status shows the error

#### Scenario: Upload already in progress

- **WHEN** a new snapshot is made while an upload runs
- **THEN** the game keeps running and the next upload includes the missing snapshot

### Requirement: Show cloud status and errors

Play SHALL continue during sync and after failure. The start screen and Time Vault SHALL distinguish offline, linked, syncing, out of sync, expired token and error. A single-line status shortens unrecognized errors over 60 characters to 57 plus `...`, except upload refusals. The Vault wraps long errors below the panels, preserving at least four panel rows and cutting the end if necessary.

#### Scenario: Upload during play shows

- **WHEN** a snapshot during play starts an upload
- **THEN** the cloud state is "syncing" until the upload ends, also in a Time Vault that is open

#### Scenario: GitHub is not available

- **WHEN** GitHub answers a cloud operation with an error 503 and the Time Vault is open in a window of 120x40 or 40x16
- **THEN** it shows "GitHub is temporarily unavailable — try again later" from the first word to the last

#### Scenario: Several notices need the same space

- **WHEN** a Vault action error, history notice, snapshot error and long cloud error are pending
- **THEN** the space below the panels shows the first available message in that order

### Requirement: Replace saves without an intervening write

A cloud download SHALL run in the background without touching the live saves. Applying it, restoring, forking, switching and resolving conflicts SHALL wait for an active autosave, then replace and reload together without saving stale state in between. This also applies during a voyage. Without save history, including debug mode, cloud sync SHALL be off.

#### Scenario: Nothing is lost by the pull

- **WHEN** the save files match the last snapshot and the cloud has a newer version of the active timeline
- **THEN** the newer version replaces them without a question, and no snapshot is added

#### Scenario: Only updated since the last snapshot

- **WHEN** the save folder holds nothing new but a backup that `quest update` made, and the cloud has a newer version of the active timeline
- **THEN** the newer version replaces the save files without a question, and the backup stays in the save folder

### Requirement: Protect unsent progress during a download

If applying a download would replace progress outside the history, Quest SHALL first snapshot it and treat that timeline as a conflict. This safeguard applies on the roster and in play. If the snapshot fails, preserve local files and the timeline and show the error.

#### Scenario: The game was closed without a snapshot

- **WHEN** the save files hold progress that is in no snapshot, and the start screen downloads a newer version of the active timeline
- **THEN** the local saves stay in place, that progress is in a new snapshot, and the status is out of sync

#### Scenario: A pull finds newer saves while a hero is in play

- **WHEN** a pull that brings a newer version of the active timeline finishes while a hero is in play
- **THEN** the hero's current progress is saved and snapshotted, the game goes on with it, and the player is asked to resolve the conflict

#### Scenario: The progress cannot be snapshotted

- **WHEN** a pull would replace progress in no snapshot, and making the snapshot fails
- **THEN** the local saves and the timeline stay as they are, and the error is shown

#### Scenario: A snapshot is taken while a pull downloads

- **WHEN** a new snapshot is added to the active timeline while a pull is downloading newer saves for it
- **THEN** the local saves stay in place and the player is asked to resolve the conflict

### Requirement: Require a safety snapshot

Before restoring, forking, switching timelines or backing up the local version for Keep both, Quest SHALL save any current progress and ensure it is in history. On failure, leave the local timeline and saves in place. A failed restore, fork, switch or deletion SHALL show the reason in the Time Vault until the next key.

#### Scenario: The snapshot before a restore fails

- **WHEN** the player confirms a restore, a fork, or a timeline switch, and the current state can't be snapshotted
- **THEN** the game goes on with the current progress, no timeline changes, and the Time Vault says why

#### Scenario: Keep both includes the latest progress

- **WHEN** the player resolves a conflict with "Keep both" after making progress that is in no snapshot
- **THEN** the backup timeline holds that progress
- **AND** the game reloads from the cloud version

### Requirement: Sync the start screen in both directions

A linked start screen SHALL open immediately, download in the background, then upload missing snapshots after a successful download and after use of the Vault. Skip conflicting timelines on upload and never overwrite a newer cloud version. An unplayed computer SHALL upload nothing. Replacing the token SHALL restart both steps.

#### Scenario: The session continues on another computer

- **WHEN** the player quits on one computer, closes the game, and starts it on another computer that was in sync before and is on the same timeline
- **THEN** the second computer loads the progress of the whole session without a question

#### Scenario: The cloud can't be reached

- **WHEN** the download fails
- **THEN** the error is shown, nothing is uploaded, and the player can start a hero or close the game right away

#### Scenario: Another timeline conflicts

- **WHEN** a timeline that is not being played conflicts, and the active one has snapshots that the cloud lacks
- **THEN** the active timeline is uploaded, and the status stays out of sync

#### Scenario: A newer version could not be loaded

- **WHEN** a newer version of a timeline was downloaded, but replacing the local saves failed
- **THEN** the status is not "synced" after a later upload

### Requirement: Refresh before acting on a hero

Playing, creating, deleting or renaming SHALL wait for the download. Repeat it if more than 60 seconds have passed since it ended, including sleep, or if the clock moved backwards. After the download, ask about an unseen conflict before continuing. Give the active timeline priority and remember a deferred answer for that cloud version.

#### Scenario: A hero is started while the saves download

- **WHEN** the player starts a hero before the download has finished
- **THEN** the game waits for it and starts the hero with the newest saves
- **AND** pressing Enter again, or holding it, does not skip the wait

#### Scenario: A conflict is found before a hero starts

- **WHEN** the player starts a hero, and a timeline conflicts with the cloud
- **THEN** the hero doesn't start, and the Time Vault opens with the question about the conflict
- **AND** if the player decides later, starting the hero again works

#### Scenario: The start screen was left open

- **WHEN** another computer uploads a session while this start screen is open, and the player starts a hero minutes later
- **THEN** the hero starts with the progress of that session

#### Scenario: Several timelines conflict when a hero starts

- **WHEN** the player starts a hero, and the active timeline and another one conflict
- **THEN** the question is about the active timeline

#### Scenario: A slow cloud and an open conflict

- **WHEN** the player decides to settle a conflict later, and every download takes more than a minute
- **THEN** the player is not asked again about the same version, and the hero starts

### Requirement: Wait for outstanding uploads on quit

After checking for unsaved changes on the roster, quitting SHALL wait for any upload the cloud can accept, including an in-progress “Keep my saves” choice. If a snapshot failed or saves remain outside the cloud on exit, tell the player why.

#### Scenario: The game closes while something is not in the cloud

- **WHEN** the player closes the game, and the cloud has a conflicting version, can't be reached, or the player didn't wait
- **THEN** the game closes and says that the saves are not in the cloud, and why

#### Scenario: The game is closed right after a conflict is answered

- **WHEN** the player answers a conflict with "Keep my saves" on the start screen and closes the game while that is being uploaded
- **THEN** the game waits for the upload, so that the cloud holds the version the player chose

### Requirement: Let the player skip a sync wait

The start screen SHALL say what it is waiting for. S continues immediately. Esc cancels a pending hero action and Enter cancels a pending quit. The key that started the wait SHALL never dismiss it. A failed operation ends the wait.

#### Scenario: The player doesn't wait

- **WHEN** the player chooses to go on at once
- **THEN** the hero starts with the local saves, or the game closes
- **AND** a newer cloud version can produce a conflict, and the next start screen retries eligible uploads

#### Scenario: Return from a quit wait

- **WHEN** the player presses Esc to quit and Enter while the upload is pending
- **THEN** the game stays at the roster

### Requirement: Show what each cloud choice affects

If one timeline has new snapshots both locally and remotely, the Vault SHALL name it and compare every hero's name, level, Prestige Rank and play time on both sides. Keep all choices visible and give a count if some heroes do not fit. K keeps local saves and replaces the cloud copy, C takes the cloud version and discards the local one, B takes the cloud version with a local backup timeline, and Esc defers.

#### Scenario: The account has several heroes

- **WHEN** the local version has a level 50 hero and a new one, and the player is asked about a conflict
- **THEN** the question shows both heroes, so that the player knows what "discard mine" discards

#### Scenario: The cloud changed after the player was asked

- **WHEN** the player answers, but the cloud has a different version by now than the one the question showed
- **THEN** keeping the local version does not overwrite it, and the player is asked again with the new version
- **AND** taking the cloud's version takes the one that was shown, and the next pull brings the new one or asks about it

### Requirement: Resolve one timeline at a time

Snapshot current progress before applying a choice. It SHALL apply to the named timeline only. Resume the interrupted download, reload only for replaced active saves and leave the status out of sync while conflicts remain. Other timelines SHALL still sync. Reopening the Vault SHALL ask about an unresolved conflict.

#### Scenario: A timeline other than main conflicts

- **WHEN** the player settles a conflict on a timeline other than "main"
- **THEN** the choice is applied to that timeline
- **AND** "main" keeps its snapshots, both locally and in the cloud

#### Scenario: The conflict is on a timeline that is not being played

- **WHEN** the player settles a conflict on a timeline that is not the active one
- **THEN** the running game is not reloaded and keeps progress that has not been saved yet

#### Scenario: Several timelines conflict

- **WHEN** the player settles a conflict and another timeline still conflicts
- **THEN** the player is asked about that timeline next
- **AND** the status is linked only once no conflict is left

#### Scenario: The rest of the pull would replace the timeline being played

- **WHEN** the player settles a conflict on another timeline while the cloud has a newer version of the active one
- **THEN** the active timeline is not replaced, and the player is asked about it as a conflict

#### Scenario: One timeline conflicts and another is newer in the cloud

- **WHEN** a download brings a newer version of the active timeline while another timeline conflicts
- **THEN** the active timeline is updated as usual, and the player is asked about the other one

#### Scenario: The player makes progress while "Keep local" uploads

- **WHEN** the upload ends and the rest of the pull would replace the active timeline
- **THEN** the progress made during the upload is snapshotted, and the player is asked about it as a conflict

### Requirement: Prevent accidental conflict choices

The conflict question SHALL wait for any open dialog to close and ignore input until 750 ms have passed without a key. While cloud work is running it SHALL show a wait message and accept only cancellation. Withdraw the question when the conflict is resolved.

#### Scenario: A key is pressed as the question appears

- **WHEN** the player is typing or holding a key as the question appears
- **THEN** the key does not settle the conflict, and the question stays open

#### Scenario: A question comes up while the cloud is busy

- **WHEN** the player presses the key of an answer while a download or an upload runs
- **THEN** nothing is discarded, and the question stays open and asks the player to wait

### Requirement: Recognize a computer with no local progress

A computer SHALL count as unplayed only when `main` is active and the only local timeline, its single snapshot has nothing except the ignore rule, and the folder contains only `.git`, `.gitignore` and optionally `.cloud.json`. If any check fails or cannot be read, preserve local progress and ask about unrelated histories.

#### Scenario: Something was made on this computer

- **WHEN** the player links a cloud that holds saves, on a computer with no heroes but with account-wide progress, earlier snapshots, another timeline, or any other file in the save folder
- **THEN** no local file or timeline is changed, and the player is asked to resolve the conflict

### Requirement: Restore cloud saves on an unplayed computer

On initial restore or later downloads, Quest SHALL adopt the cloud's `main` timeline and reload all its saves on an unplayed computer if the cloud history includes the `.cloud.json` ignore rule. A missing or unrecognized cloud `main` SHALL leave local `main` intact.

#### Scenario: Restore on a computer without saves

- **WHEN** the player links a cloud that holds saves, on a computer where nothing has been played
- **THEN** the heroes and account-wide progress from the cloud's "main" timeline are loaded, and the status is linked
- **AND** the cloud's other timelines are available in the Time Vault
- **AND** the next snapshot continues the cloud's "main" timeline

#### Scenario: The cloud is empty

- **WHEN** the player restores from a cloud repository that has no timelines
- **THEN** the cloud is linked, the local saves are unchanged, and the next push fills the cloud

#### Scenario: The cloud has no main timeline

- **WHEN** the player restores from a cloud that has other timelines but no "main"
- **THEN** the cloud is linked, those timelines are available in the Time Vault, and the local "main" is unchanged

#### Scenario: The repository does not hold saves

- **WHEN** the player restores from a repository whose "main" was not made by the game
- **THEN** none of its files are put in the save folder, and the status is out of sync

### Requirement: Offer cloud restore before creating a hero

On launch with history, no heroes and no cloud link, Quest SHALL offer restore and explain how new players skip it. Esc or a successful restore without heroes or conflict opens creation. Cancelling creation goes to the roster. Once skipped or completed, hide the offer until the next launch.

#### Scenario: A new player skips the restore

- **WHEN** the game starts with no heroes and no linked cloud, and the player presses Esc in the restore prompt
- **THEN** hero creation opens

#### Scenario: Hero creation is cancelled

- **WHEN** the player skips the restore and then cancels hero creation
- **THEN** the start screen appears without the restore prompt, and Esc quits the game

#### Scenario: The restore brings heroes

- **WHEN** the player restores from a cloud that holds heroes
- **THEN** the start screen lists them, and hero creation does not open

#### Scenario: The restore brings no heroes

- **WHEN** the player restores from a cloud that holds no heroes, and there is no conflict
- **THEN** the cloud is linked and hero creation opens

### Requirement: Enter cloud restore details

The restore prompt SHALL ask for a GitHub token and repository, initially `quest-saves`. Tab and Shift+Tab switch fields, Enter submits nonempty values and Esc skips. Create a missing repository privately. Disable roster shortcuts in the prompt and all input while restoring. An error SHALL leave the prompt available for a retry.

#### Scenario: The restore fails

- **WHEN** the token is refused or GitHub can't be reached
- **THEN** the prompt shows the error, and the player can enter a token again or skip

#### Scenario: Repository missing

- **WHEN** the player submits a valid token and keeps the default name on an account without that repository
- **THEN** the game creates a private `quest-saves` repository

### Requirement: Handle an empty roster

Without history, Quest SHALL open creation directly on first launch. An already linked cloud SHALL leave the roster open to receive heroes. Deleting the last hero with history and no link SHALL offer restore if it has not already been skipped or completed. Skipping then returns to the roster.

#### Scenario: The cloud is linked but there are no heroes here

- **WHEN** the game starts with no heroes and a linked cloud
- **THEN** the start screen appears without the restore prompt, and lists the cloud's heroes once they are downloaded

#### Scenario: Debug mode

- **WHEN** the game starts with `--debug` and no heroes
- **THEN** hero creation opens without the restore prompt

#### Scenario: The last hero is deleted

- **WHEN** the player deletes the last hero while no cloud is linked and has not skipped the restore since the game started
- **THEN** the restore is offered, and skipping it leads back to the start screen

### Requirement: Fork a timeline

B SHALL offer to fork from the selected snapshot or, on the timeline side, its latest snapshot. Accept an unused name of 1 to 16 lowercase ASCII letters, digits, hyphens or underscores. Reserve `main` and reject a leading hyphen. Input converts letters to lowercase and ignores invalid or excess characters. Explain that creating a branch loads the selected snapshot and keeps the previous branch. After a safety snapshot, switch to the fork and reload.

#### Scenario: Fork a new timeline

- **WHEN** the player branches from a snapshot with a valid, unused name
- **THEN** a new timeline is created at that snapshot and becomes the active timeline
- **AND** the current state is saved and snapshotted beforehand

#### Scenario: Invalid timeline name is rejected

- **WHEN** validation receives a name of "main", an empty name, a name over 16 characters, a name starting with a hyphen, or a name already in use
- **THEN** the timeline is not created

#### Scenario: Type a long fork name

- **WHEN** the player types `Trial_1234567890x`
- **THEN** the name field holds `trial_1234567890`

### Requirement: Switch timelines

Enter on an inactive timeline or any of its snapshots SHALL offer to switch to that timeline. Esc cancels. Confirming with Enter SHALL save and snapshot progress, switch to the latest version of the chosen timeline and reload.

#### Scenario: Switch to another timeline

- **WHEN** the player switches to an existing timeline other than the active one and confirms
- **THEN** the current state is saved and snapshotted, the target timeline is checked out, and the game reloads from it

#### Scenario: Older snapshot of another timeline

- **WHEN** the player selects an older snapshot of an inactive timeline and confirms the switch
- **THEN** the other timeline opens at its latest snapshot
- **AND** the player can now select the earlier snapshot for a restore

### Requirement: Delete a local timeline

D on the timeline side SHALL offer local deletion only for a timeline other than `main` and the active one. Enter confirms only with the exact name. Esc cancels. If a cloud copy exists, the next download SHALL bring it back.

#### Scenario: Delete a disposable timeline

- **WHEN** the player selects a non-main, non-active timeline and types its exact name to confirm deletion
- **THEN** that timeline is removed from the vault

#### Scenario: Deleted timeline that is in the cloud

- **WHEN** the player deletes a timeline that the linked cloud also has, and a download runs later
- **THEN** the timeline is listed again

#### Scenario: Protected timelines cannot be deleted

- **WHEN** the player attempts to delete the "main" timeline or the currently active timeline
- **THEN** the deletion is refused

### Requirement: Keep snapshots indefinitely

The Time Vault SHALL keep snapshots without an age or count limit, including after a restore. Only the specific recovery for an old cloud token can replace an entire history automatically. A refusal for any other reason or no reason SHALL keep all snapshots and show GitHub's response.

#### Scenario: History is not auto-trimmed

- **WHEN** many milestone snapshots accumulate over a long play session
- **THEN** older snapshots remain in the timeline's history and are not automatically removed

#### Scenario: A restore keeps later snapshots

- **WHEN** the player restores a snapshot that has later snapshots after it
- **THEN** the later snapshots stay in the timeline's list, below the new "Restored" snapshot

#### Scenario: Another rule refuses the upload

- **WHEN** GitHub refuses an upload because the repository only takes changes through a pull request
- **THEN** every timeline keeps its snapshots, and the status shows the error

### Requirement: Recover a timeline rejected for an old cloud token

Only when GitHub cites a secret and an unsent snapshot contains the cloud settings file SHALL Quest retry with one snapshot of the newest saves. Replace only the affected timeline, and only after the cloud accepts the snapshot. Protect concurrent uploads and progress made during the retry. Explain the loss in the label and name the timelines in the Vault. Point to the notice in play and on the roster, or report it on exit.

#### Scenario: An old snapshot holds the token

- **WHEN** GitHub refuses an upload of "main" because it contains a secret, and an unsent old snapshot holds the cloud-configuration file
- **THEN** "main" has one snapshot with the newest saves, here and in the cloud, and other timelines keep theirs
- **AND** the player is told that the older snapshots of "main" are gone, and why

#### Scenario: Removing the old snapshots does not help

- **WHEN** GitHub refuses the single snapshot too
- **THEN** the timeline keeps all its snapshots, and the status shows the error

### Requirement: Respect history locks

Quest SHALL leave lock files in place regardless of age. A lock that blocks a snapshot, restore, fork, switch, deletion or cloud operation SHALL be reported with its full path and advice to remove it only when no other program uses the saves. A locked history SHALL prevent changes to files or timelines by pulls, conflict choices, restores, forks and switches.

#### Scenario: A leftover lock stops the snapshots

- **WHEN** a killed program left `index.lock` in the `.git` folder of the save folder, and the hero prestiges
- **THEN** the save files hold the new progress, and the save indicator shows "see [T]"
- **AND** the Time Vault names the full path of `index.lock` and says to delete it if no other program is using the saves

#### Scenario: A restore is stopped by a lock

- **WHEN** the player confirms a restore, a fork, or a switch while `HEAD.lock` or the lock file of the active timeline exists
- **THEN** no save file and no timeline changes, the lock file stays, and the Time Vault names it

### Requirement: Report a failed snapshot

Save files SHALL still be written if a snapshot fails. The save indicator and start screen SHALL point to the Vault, which explains the failure until a snapshot succeeds or none is needed. The next successful snapshot SHALL include outstanding progress.

#### Scenario: The lock is gone

- **WHEN** a lock prevented an earlier snapshot and the lock file is now gone and the next snapshot is recorded
- **THEN** it holds all progress since the last one that succeeded, and the notice disappears

### Requirement: End stalled cloud operations

Allow 10 seconds to connect to a Git server, 30 seconds without sending or receiving data and 15 seconds total per GitHub API request. Data transfer SHALL restart the inactivity timer. A timeout SHALL leave saves alone, explain the failure and allow retry without restarting. A rejected token SHALL end the attempt without repeated submissions.

#### Scenario: The server stops answering

- **WHEN** the server accepts the connection for an upload or a download, but sends nothing for 30 seconds
- **THEN** the operation ends, and the Time Vault shows that the connection timed out
- **AND** the player can start another cloud operation right away

#### Scenario: The connection is slow

- **WHEN** an operation takes longer than 30 seconds in total, but the server is never silent for that long
- **THEN** the operation is completed

#### Scenario: A restore gets no answer

- **WHEN** the server stops answering during a restore from the start screen
- **THEN** the prompt shows that the connection timed out and accepts input again

#### Scenario: The token is rejected

- **WHEN** the git server or the GitHub API rejects the token of a linked cloud
- **THEN** the operation ends, and the status shows that the token has expired

### Requirement: Check cloud history before linking

Linking SHALL fail if Quest cannot download the repository's timelines to check for conflicts. With no link the Vault SHALL continue to offer linking after a failure.

#### Scenario: The first link fails

- **WHEN** linking a cloud from the Time Vault fails while no cloud is linked
- **THEN** nothing is uploaded, and the player can link a cloud again from the Time Vault

### Requirement: Upload current progress on request
Manual upload SHALL snapshot current progress before starting the upload. A save or snapshot failure SHALL stop the upload and show an error.

#### Scenario: Manual upload after gaining a level
- **WHEN** a player confirms an upload after leveling without reaching a milestone
- **THEN** the uploaded timeline includes the new level
