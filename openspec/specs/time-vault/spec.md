# Time Vault — Save History Specification

## Purpose

Define the Time Vault: a save-versioning system that keeps a full history of the player's save state so meaningful moments can be revisited or undone. Each notable game event records a versioned snapshot of the entire save; the player browses these snapshots through the Time Vault overlay and can restore an earlier one, branch alternate timelines from any snapshot, or discard timelines they no longer want. This capability owns snapshot triggers, the progress metadata carried by each snapshot, the browse/restore/fork/switch/delete flows, retention behavior, and keeping the history in sync with a GitHub repository.

## Requirements

### Requirement: Initialize the Save History Vault

The system SHALL maintain the save history as a versioned repository stored alongside the player's save files. On first use, when no repository yet exists, the system SHALL create one, capture every existing save file into a single initial snapshot labeled "Initialize save history", and name the primary timeline "main". The system SHALL keep the cloud-configuration file out of the tracked history by excluding it via an ignore rule, and SHALL remove it from tracking if it was previously captured.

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

### Requirement: Capture Snapshots on Milestone Events

The system SHALL record a new snapshot of the full save state when a meaningful milestone occurs, including: defeating a zone boss that lets the hero move on to the next zone (the final boss of Zone 10 always does), completing a dungeon, catching the Storm Leviathan, unlocking an achievement, prestiging, gaining an Ascension level, winning a challenge minigame, building or upgrading a Haven room, a Soulforge enhancement succeeding or failing, and completing a Chrono Surge. The system SHALL also record a snapshot when the player leaves the game for the start screen, and again when the player closes the program from there while a hero exists. A snapshot SHALL be recorded only when the save contents actually changed since the previous snapshot; if nothing changed, no snapshot is added.

Activating a Storm Sigil SHALL also record a snapshot, and so SHALL launching the Vessel, the first arrival at the end of a crossing, and finishing the Last Crossing. When several milestones happen before that snapshot is made, up to half a second later, the system SHALL record one snapshot, labeled with the last of them. An achievement SHALL NOT take the label from another milestone, because it often comes along with one.

The full save state is every file in the save folder except the cloud-configuration file. It includes the backups that `quest update` makes (see self-update), without the copies of that file in them. Restoring a snapshot, forking, switching, and a download SHALL keep the backups that are in the save folder, also those that the loaded snapshot lacks. A new backup alone SHALL NOT count as a change or as progress: it records no snapshot and leads to no conflict, and it becomes part of the next snapshot. Every other change SHALL count, also one to an older backup.

#### Scenario: Milestone records a snapshot

- **WHEN** the hero defeats the zone boss of Zone 5 and moves on to Zone 6
- **THEN** a new snapshot is added to the active timeline describing that milestone

#### Scenario: Dungeon completed

- **WHEN** the hero defeats the boss of a dungeon
- **THEN** a new snapshot named "Completed a dungeon" is added to the active timeline

#### Scenario: Leaving the game records a snapshot

- **WHEN** the player quits to the start screen without having reached a milestone since the last snapshot
- **THEN** a new snapshot with the progress of the whole session is added to the active timeline

#### Scenario: No change means no snapshot

- **WHEN** a snapshot is requested but the save contents are identical to the most recent snapshot
- **THEN** no new snapshot is added

### Requirement: Snapshot Cadence Is Event-Driven, Not Time-Based

The system SHALL trigger snapshots from milestone events and player actions rather than on a fixed timer. The routine 30-second autosave SHALL write the save files to disk without adding a snapshot to the history, and ordinary combat or experience gains SHALL NOT add snapshots.

#### Scenario: Autosave does not snapshot

- **WHEN** the 30-second autosave fires
- **THEN** the save files are written to disk
- **AND** no new snapshot is added to the history

#### Scenario: Routine combat does not snapshot

- **WHEN** the hero defeats an ordinary enemy or gains experience without hitting a milestone
- **THEN** no new snapshot is added

### Requirement: Embed Progress Metadata in Each Snapshot

Each snapshot SHALL carry a human-readable label followed by an encoded progress summary in the form `<description> | Lv<level> P<prestige> Z<zone>-<subzone> <H>h<MM>m @<character name>`, where the playtime is formatted as hours and two-digit minutes. The Time Vault SHALL read this summary back to display, for each snapshot, its short identifier (the first 7 characters of the version hash), timestamp, character level, prestige rank, zone, and total playtime — without opening the save file itself.

#### Scenario: Snapshot encodes progress

- **WHEN** a level-18 hero at prestige 0 in zone 2 subzone 3 with 2h15m playtime named "Hero" records a snapshot
- **THEN** the snapshot label ends with `| Lv18 P0 Z2-3 2h15m @Hero`

#### Scenario: Metadata read back for browsing

- **WHEN** the Time Vault lists a snapshot
- **THEN** it shows that snapshot's short identifier, timestamp, level, prestige, zone, and playtime parsed from the encoded summary

### Requirement: Browse Timelines and Snapshots

The Time Vault overlay SHALL present the player's timelines and, for a selected timeline, its snapshots. Timelines SHALL be listed with the currently active timeline first and the remainder in alphabetical order. Snapshots within a timeline SHALL be listed newest first.

#### Scenario: Open the Time Vault

- **WHEN** the player opens the Time Vault
- **THEN** the timelines are listed with the active timeline first, then the others alphabetically
- **AND** the selected timeline's snapshots are shown newest first

### Requirement: Restore a Past Snapshot

The system SHALL let the player select an earlier snapshot on the active timeline and, after an explicit confirmation, restore the save to that snapshot's state. Before restoring, the system SHALL save and snapshot the current state so no progress is silently lost. Restoring SHALL add a new snapshot to the active timeline, labeled "Restored: " followed by the chosen snapshot's label and holding that snapshot's saves. It SHALL keep the snapshots taken after the chosen one, and SHALL NOT move the timeline backwards. While a hero is in play, the game SHALL then reload from the restored save, and SHALL credit nothing for the time since that snapshot. After a restore on the start screen, opening the hero credits that time as time away (see `game-loop`).

#### Scenario: Restore reloads earlier state

- **WHEN** the player selects an earlier snapshot on the active timeline during play and confirms the restore
- **THEN** the current state is first saved and snapshotted as a safety point
- **AND** the game reloads at the chosen snapshot's state
- **AND** nothing is credited for the time since that snapshot

#### Scenario: Restore on the start screen

- **WHEN** the player restores a snapshot from two days ago on the start screen and then opens the hero
- **THEN** the hero gets those two days as time away

#### Scenario: A restore can be undone

- **WHEN** the player restores an earlier snapshot and then restores the safety point taken just before it
- **THEN** the game reloads at the progress from before the first restore

#### Scenario: A cloud pull does not undo a restore

- **WHEN** the player restores an earlier snapshot after the later ones were pushed to the cloud, and an automatic pull follows
- **THEN** the restored save stays in place, and the next push sends the restore to the cloud

#### Scenario: Restore requires confirmation

- **WHEN** the player chooses to restore a snapshot but does not confirm
- **THEN** no restore occurs and the save state is unchanged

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

### Requirement: Link a cloud repository

The player SHALL be able to link the save history to one repository in their own GitHub account, using a GitHub personal access token. In the Time Vault, the system SHALL check the token first and then let the player choose a repository or create one. The list SHALL show which repositories are private. It SHALL contain only the repositories the game created, or all of them if there are none. The name of a new repository SHALL contain only lowercase letters, digits, hyphens, and underscores, and SHALL be at most 30 characters. A new repository SHALL be private unless the player makes it public.

The player SHALL be able to change the repository, replace the token, and unlink the cloud. Unlinking SHALL ask for confirmation. The system SHALL show only the last four characters of a token, and SHALL NOT include it in any snapshot.

#### Scenario: A letter that no token has

- **WHEN** the player types or pastes a letter such as é into a token field
- **THEN** the game goes on, and the field shows only the last four characters

#### Scenario: Create a repository

- **WHEN** the player enters a valid token and creates a repository without changing its visibility
- **THEN** a private repository is created in the player's GitHub account and linked

#### Scenario: Unlink the cloud

- **WHEN** the player unlinks the cloud and confirms
- **THEN** the token is removed from this computer and syncing stops
- **AND** every timeline remains, both here and in the cloud

#### Scenario: Replace the token

- **WHEN** the player enters a new token for the linked cloud
- **THEN** the same repository stays linked, and a conflict that is not settled stays open

### Requirement: Sync with the linked cloud

While a cloud is linked and a hero is in play, the system SHALL upload the local timelines after each new snapshot, except those that conflict and those that are newer in the cloud. Linking a cloud in the game SHALL upload them at once, unless a timeline conflicts. What happens on the start screen is in "The Start Screen Syncs Both Ways". The player SHALL also be able to start an upload or a download from the Time Vault, after confirming it. Only one cloud operation SHALL run at a time. A request made while another one runs SHALL be skipped, and the next upload SHALL include every snapshot that is still missing in the cloud.

The game SHALL go on during a cloud operation and after a failed one. The start screen and the Time Vault SHALL show whether the cloud is offline (none is linked), synced, syncing, out of sync (a timeline conflicts), has an expired token, or had an error. The Time Vault SHALL show the whole message of an error in every supported window size, below the timelines and snapshots if it doesn't fit next to the title. If a message needs more rows than the window has, it SHALL be shortened at its end.

#### Scenario: Upload during play shows

- **WHEN** a snapshot during play starts an upload
- **THEN** the cloud state is "syncing" until the upload ends, also in a Time Vault that is open

#### Scenario: A snapshot is uploaded

- **WHEN** a new snapshot is recorded while a cloud is linked and no cloud operation is running
- **THEN** the local timelines are uploaded in the background

#### Scenario: The cloud has a newer version

- **WHEN** another computer has uploaded a newer version of a timeline that this one has not downloaded yet, and an upload runs
- **THEN** the cloud keeps its version, and the status shows the error

#### Scenario: GitHub is not available

- **WHEN** GitHub answers a cloud operation with an error 503 and the Time Vault is open in a window of 120x40 or 40x16
- **THEN** it shows "GitHub is temporarily unavailable — try again later" from the first word to the last

### Requirement: Cloud Pulls and Local Saves Do Not Overwrite Each Other

A cloud pull SHALL download in the background without changing any save file. The game SHALL then replace the save files and reload from them in one step, with no save in between, and SHALL first wait for any autosave still being written. If a pull would replace save files that hold progress in no snapshot, the system SHALL snapshot them first and treat the timeline as a conflict for the player to settle, whether the pull is applied on the start screen or in the game. Without a save history, as in debug mode, the system SHALL NOT sync with the cloud. Reloading without a save in between SHALL also hold for restores, forks, timeline switches, and conflict resolutions, and while a voyage is under way. Before backing up the local timeline for "Keep both", the system SHALL save and snapshot the current state so that the backup holds all progress. If the backup cannot be made, the system SHALL leave the local saves in place and show the error. If the save history is locked by another program or by a game that was killed, a pull, a conflict resolution, a restore, a fork, or a timeline switch SHALL change no save file and no timeline. A restore, a fork, or a timeline switch SHALL also change nothing if the snapshot of the current state before it fails for any other reason. If one of these three or a deletion fails, the Time Vault SHALL show why until the next key. "The History Can Be Locked" says what the player is told about a lock.

#### Scenario: The snapshot before a restore fails

- **WHEN** the player confirms a restore, a fork, or a timeline switch, and the current state can't be snapshotted
- **THEN** the game goes on with the current progress, no timeline changes, and the Time Vault says why

#### Scenario: The game was closed without a snapshot

- **WHEN** the save files hold progress that is in no snapshot, and the start screen downloads a newer version of the active timeline
- **THEN** the local saves stay in place, that progress is in a new snapshot, and the status is out of sync

#### Scenario: A pull finds newer saves while a hero is in play

- **WHEN** a pull that brings a newer version of the active timeline finishes while a hero is in play
- **THEN** the hero's current progress is saved and snapshotted, the game goes on with it, and the player is asked to resolve the conflict

#### Scenario: Nothing is lost by the pull

- **WHEN** the save files match the last snapshot and the cloud has a newer version of the active timeline
- **THEN** the newer version replaces them without a question, and no snapshot is added

#### Scenario: Only updated since the last snapshot

- **WHEN** the save folder holds nothing new but a backup that `quest update` made, and the cloud has a newer version of the active timeline
- **THEN** the newer version replaces the save files without a question, and the backup stays in the save folder

#### Scenario: The progress cannot be snapshotted

- **WHEN** a pull would replace progress in no snapshot, and making the snapshot fails
- **THEN** the local saves and the timeline stay as they are, and the error is shown

#### Scenario: A snapshot is taken while a pull downloads

- **WHEN** a new snapshot is added to the active timeline while a pull is downloading newer saves for it
- **THEN** the local saves stay in place and the player is asked to resolve the conflict

#### Scenario: Keep both includes the latest progress

- **WHEN** the player resolves a conflict with "Keep both" after making progress that is in no snapshot
- **THEN** the backup timeline holds that progress
- **AND** the game reloads from the cloud version

### Requirement: The Start Screen Syncs Both Ways

When a cloud is linked, the start screen SHALL appear without waiting for it, then download the cloud's timelines in the background and apply them. Once that has succeeded, it SHALL upload any snapshot the cloud lacks, except on timelines that conflict, and again after the player has used the Time Vault. An upload SHALL NOT replace a newer version in the cloud. A computer on which nothing has been played SHALL upload nothing. After the player has entered a new token, the start screen SHALL do both again.

Playing, creating, deleting, or renaming a hero SHALL wait for the download, and SHALL first repeat a download that ended more than a minute ago, counting the time the computer was asleep. If a timeline conflicts once the download has ended, the system SHALL ask the player about it before going on, unless the player has already seen that question for the version in the cloud. Closing the game SHALL first snapshot heroes that are in no snapshot, then wait for the upload if the cloud lacks something it can take, or if the player has just answered a conflict with "Keep my saves". While waiting, the game SHALL say what it is waiting for, and the player SHALL be able to go on at once or go back to the start screen. Neither SHALL be possible with the key that led to the wait. A failed download or upload SHALL end the wait.

If the game closes while the cloud lacks a snapshot, or the last snapshot failed, the system SHALL say so and give the reason.

#### Scenario: The session continues on another computer

- **WHEN** the player quits on one computer, closes the game, and starts it on another computer that was in sync before and is on the same timeline
- **THEN** the second computer loads the progress of the whole session without a question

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

#### Scenario: The player doesn't wait

- **WHEN** the player chooses to go on at once
- **THEN** the hero starts with the local saves, or the game closes
- **AND** no progress is lost: a newer version from the cloud becomes a conflict, and the next visit to the start screen uploads what is missing

#### Scenario: The cloud can't be reached

- **WHEN** the download fails
- **THEN** the error is shown, nothing is uploaded, and the player can start a hero or close the game right away

#### Scenario: Another timeline conflicts

- **WHEN** a timeline that is not being played conflicts, and the active one has snapshots that the cloud lacks
- **THEN** the active timeline is uploaded, and the status stays out of sync

#### Scenario: Several timelines conflict when a hero starts

- **WHEN** the player starts a hero, and the active timeline and another one conflict
- **THEN** the question is about the active timeline

#### Scenario: A newer version could not be loaded

- **WHEN** a newer version of a timeline was downloaded, but replacing the local saves failed
- **THEN** the status is not "synced" after a later upload

#### Scenario: The game closes while something is not in the cloud

- **WHEN** the player closes the game, and the cloud has a conflicting version, can't be reached, or the player didn't wait
- **THEN** the game closes and says that the saves are not in the cloud, and why

#### Scenario: The game is closed right after a conflict is answered

- **WHEN** the player answers a conflict with "Keep my saves" on the start screen and closes the game while that is being uploaded
- **THEN** the game waits for the upload, so that the cloud holds the version the player chose

#### Scenario: A slow cloud and an open conflict

- **WHEN** the player decides to settle a conflict later, and every download takes more than a minute
- **THEN** the player is not asked again about the same version, and the hero starts

### Requirement: Cloud Conflicts Are Settled One Timeline at a Time

When a timeline has new snapshots both locally and in the cloud, the system SHALL ask the player to settle that conflict, naming the timeline and showing the name, level, Prestige Rank, and playtime of every hero in both versions. The player SHALL be able to keep the local version and replace the cloud's, take the cloud's version and discard the local one, take the cloud's version and keep the local one as a backup timeline, or decide later. The choice SHALL apply only to the named timeline. The system SHALL snapshot the current state before it carries out the choice, and SHALL reload the game only if the save files of the active timeline were replaced. It SHALL then finish the pull that the conflict interrupted, and SHALL NOT report the cloud as synced while another timeline still conflicts. A conflict SHALL NOT keep other timelines from being downloaded or uploaded. While a conflict is not settled, the system SHALL ask about it whenever the player opens the Time Vault.

The question SHALL NOT take the place of another dialog the player has open, and SHALL ignore every key until 0.75 seconds have passed without one. The system SHALL take the question back once the conflict is settled. While a cloud operation runs, the question SHALL say so and accept only "Cancel", because the versions may be about to change. The possible answers SHALL be visible in every supported window size. If the window is too small for every hero, the question SHALL say how many are left out.

#### Scenario: The account has several heroes

- **WHEN** the local version has a level 50 hero and a new one, and the player is asked about a conflict
- **THEN** the question shows both heroes, so that the player knows what "discard mine" discards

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
- **AND** the status is synced only once no conflict is left

#### Scenario: The rest of the pull would replace the timeline being played

- **WHEN** the player settles a conflict on another timeline while the cloud has a newer version of the active one
- **THEN** the active timeline is not replaced, and the player is asked about it as a conflict

#### Scenario: A key is pressed as the question appears

- **WHEN** the player is typing or holding a key as the question appears
- **THEN** the key does not settle the conflict, and the question stays open

#### Scenario: One timeline conflicts and another is newer in the cloud

- **WHEN** a download brings a newer version of the active timeline while another timeline conflicts
- **THEN** the active timeline is updated as usual, and the player is asked about the other one

#### Scenario: A question comes up while the cloud is busy

- **WHEN** the player presses the key of an answer while a download or an upload runs
- **THEN** nothing is discarded, and the question stays open and asks the player to wait

#### Scenario: The player makes progress while "Keep local" uploads

- **WHEN** the upload ends and the rest of the pull would replace the active timeline
- **THEN** the progress made during the upload is snapshotted, and the player is asked about it as a conflict

#### Scenario: The cloud changed after the player was asked

- **WHEN** the player answers, but the cloud has a different version by now than the one the question showed
- **THEN** keeping the local version does not overwrite it, and the player is asked again with the new version
- **AND** taking the cloud's version takes the one that was shown, and the next pull brings the new one or asks about it

### Requirement: Restore Cloud Saves on a New Computer

When the cloud holds a "main" timeline and nothing has been played on this computer, the system SHALL replace the local "main" with the cloud's, load the save files and all account-wide progress from it, and report the cloud as synced. This SHALL apply to a restore from the start screen and to every later pull. A computer counts as unplayed only if all of these hold: "main" is its only timeline and is active; "main" has a single snapshot, which contains no file except the ignore rule; and the save folder contains nothing except the history, the ignore rule, and the cloud configuration. In every other case, or if any of this cannot be read, the system SHALL keep the local saves and timelines as they are and treat a "main" that shares no snapshot with the cloud's as a conflict for the player to resolve. The system SHALL also leave the local "main" as it is when the cloud's "main" lacks the ignore rule that every save history has.

#### Scenario: Restore on a computer without saves

- **WHEN** the player links a cloud that holds saves, on a computer where nothing has been played
- **THEN** the heroes and account-wide progress from the cloud's "main" timeline are loaded, and the status is synced
- **AND** the cloud's other timelines are available in the Time Vault
- **AND** the next snapshot continues the cloud's "main" timeline

#### Scenario: Something was made on this computer

- **WHEN** the player links a cloud that holds saves, on a computer with no heroes but with account-wide progress, earlier snapshots, another timeline, or any other file in the save folder
- **THEN** no local file or timeline is changed, and the player is asked to resolve the conflict

#### Scenario: The cloud is empty

- **WHEN** the player restores from a cloud repository that has no timelines
- **THEN** the cloud is linked, the local saves are unchanged, and the next push fills the cloud

#### Scenario: The cloud has no main timeline

- **WHEN** the player restores from a cloud that has other timelines but no "main"
- **THEN** the cloud is linked, those timelines are available in the Time Vault, and the local "main" is unchanged

#### Scenario: The repository does not hold saves

- **WHEN** the player restores from a repository whose "main" was not made by the game
- **THEN** none of its files are put in the save folder, and the status is out of sync

### Requirement: Offer the Cloud Restore on First Launch

When the game starts with no heroes and no linked cloud, the system SHALL offer to restore saves from the cloud before the player creates a hero, and SHALL say that new players can skip this and with which key. Skipping SHALL take one key and open hero creation, and so SHALL a restore that brings no heroes. A restore that brings heroes SHALL show them on the start screen. A failed restore SHALL show the error in the prompt, where the player can try again or skip. Cancelling hero creation SHALL lead to the start screen, where the player can create a hero or quit. Once skipped or finished, the offer SHALL NOT appear again until the next launch.

The system SHALL NOT offer the restore when there is no save history, as with `--debug`, and SHALL open hero creation instead. When the cloud is already linked, the system SHALL stay on the start screen, where the player can create a hero or wait for the cloud's heroes. When the player deletes the last hero, the system SHALL make the same offer, but skipping it SHALL lead back to the start screen.

The prompt SHALL ask for a GitHub token and for the name of the repository, which starts as `quest-saves`. Tab SHALL move between the two, Enter SHALL start the restore, and Esc SHALL skip it. If the player's account has no repository with that name, the system SHALL create a private one. No other key of the start screen SHALL work while the prompt is open, and no key at all while the restore runs.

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

#### Scenario: The restore fails

- **WHEN** the token is refused or GitHub can't be reached
- **THEN** the prompt shows the error, and the player can enter a token again or skip

#### Scenario: The cloud is linked but there are no heroes here

- **WHEN** the game starts with no heroes and a linked cloud
- **THEN** the start screen appears without the restore prompt, and lists the cloud's heroes once they are downloaded

#### Scenario: Debug mode

- **WHEN** the game starts with `--debug` and no heroes
- **THEN** hero creation opens without the restore prompt

#### Scenario: The last hero is deleted

- **WHEN** the player deletes the last hero while no cloud is linked and has not skipped the restore since the game started
- **THEN** the restore is offered, and skipping it leads back to the start screen

### Requirement: Fork and Switch Timelines

The system SHALL let the player branch a new timeline from any snapshot under a chosen name and switch between existing timelines. Switching SHALL ask for confirmation. Choosing a snapshot on a timeline that is not active SHALL offer to switch to that timeline instead of restoring the snapshot. Forking or switching SHALL first save and snapshot the current state, then check out the target timeline and reload the game. A new timeline name SHALL contain only lowercase letters, digits, hyphens, and underscores, SHALL be at most 16 characters, SHALL NOT be empty, SHALL NOT be "main", and SHALL NOT start with a hyphen; a name that is invalid or already in use SHALL be rejected without creating a timeline.

#### Scenario: Fork a new timeline

- **WHEN** the player branches from a snapshot with a valid, unused name
- **THEN** a new timeline is created at that snapshot and becomes the active timeline
- **AND** the current state is saved and snapshotted beforehand

#### Scenario: Invalid timeline name is rejected

- **WHEN** the player tries to create a timeline named "main", an empty name, a name over 16 characters, a name starting with a hyphen, or a name already in use
- **THEN** the timeline is not created

#### Scenario: Switch to another timeline

- **WHEN** the player switches to an existing timeline other than the active one and confirms
- **THEN** the current state is saved and snapshotted, the target timeline is checked out, and the game reloads from it

### Requirement: Delete Timelines With Guardrails

The system SHALL let the player delete a timeline only after typing its exact name to confirm, and SHALL refuse to delete the "main" timeline or the currently active timeline. Deleting SHALL remove the timeline on this computer only. With a linked cloud, the cloud keeps its copy, and the next download SHALL bring the timeline back.

#### Scenario: Delete a disposable timeline

- **WHEN** the player selects a non-main, non-active timeline and types its exact name to confirm deletion
- **THEN** that timeline is removed from the vault

#### Scenario: Deleted timeline that is in the cloud

- **WHEN** the player deletes a timeline that the linked cloud also has, and a download runs later
- **THEN** the timeline is listed again

#### Scenario: Protected timelines cannot be deleted

- **WHEN** the player attempts to delete the "main" timeline or the currently active timeline
- **THEN** the deletion is refused

### Requirement: Retain Snapshots Without Automatic Pruning

The system SHALL retain snapshots indefinitely and SHALL NOT automatically prune or cap the number of snapshots on a timeline. A restore SHALL NOT remove any snapshot. There is one exception: when GitHub refuses an upload because an old snapshot holds the access token, the system SHALL replace that timeline, here and in the cloud, with a single snapshot of its newest saves.

The system SHALL do this only if GitHub names a secret as the reason and a snapshot that the cloud lacks holds the cloud-configuration file. The cloud SHALL come first: the local snapshots SHALL stay until GitHub has accepted the single one. The system SHALL NOT replace a version that another computer has uploaded in the meantime, and SHALL keep the progress of a snapshot made during the upload. The label of the single snapshot SHALL say why the others are gone. The game and the start screen SHALL point the player to the Time Vault, which SHALL name the timelines and the reason. If the player closes the game first, it SHALL say so then.

When GitHub refuses an upload for any other reason, or gives none, the system SHALL leave every timeline as it is and show what GitHub said.

#### Scenario: History is not auto-trimmed

- **WHEN** many milestone snapshots accumulate over a long play session
- **THEN** older snapshots remain in the timeline's history and are not automatically removed

#### Scenario: A restore keeps later snapshots

- **WHEN** the player restores a snapshot that has later snapshots after it
- **THEN** the later snapshots stay in the timeline's list, below the new "Restored" snapshot

#### Scenario: An old snapshot holds the token

- **WHEN** GitHub refuses an upload of "main" because it contains a secret, and an old snapshot holds the cloud-configuration file
- **THEN** "main" has one snapshot with the newest saves, here and in the cloud, and other timelines keep theirs
- **AND** the player is told that the older snapshots of "main" are gone, and why

#### Scenario: Another rule refuses the upload

- **WHEN** GitHub refuses an upload because the repository only takes changes through a pull request
- **THEN** every timeline keeps its snapshots, and the status shows the error

#### Scenario: Removing the old snapshots does not help

- **WHEN** GitHub refuses the single snapshot too
- **THEN** the timeline keeps all its snapshots, and the status shows the error

### Requirement: The History Can Be Locked

A program that writes to the save history locks it with a file, and leaves that file behind if it is killed. The system SHALL NOT delete such a lock file, however old it is, because it can't tell whether a program still holds it. When a lock stops a snapshot, a restore, a fork, a switch, a deletion, or a cloud operation, the system SHALL name the full path of the lock file and tell the player to delete it if no other program is using the saves.

When a snapshot fails for any reason, the save files SHALL still be written. The save indicator and the start screen SHALL then point the player to the Time Vault, which SHALL say why, until a snapshot succeeds or none is needed. The next snapshot SHALL hold everything that the failed one would have.

#### Scenario: A leftover lock stops the snapshots

- **WHEN** a killed program left `index.lock` in the `.git` folder of the save folder, and the hero prestiges
- **THEN** the save files hold the new progress, and the save indicator shows "see [T]"
- **AND** the Time Vault names the full path of `index.lock` and says to delete it if no other program is using the saves

#### Scenario: The lock is gone

- **WHEN** the lock file is gone and the next snapshot is recorded
- **THEN** it holds all progress since the last one that succeeded, and the notice disappears

#### Scenario: A restore is stopped by a lock

- **WHEN** the player confirms a restore, a fork, or a switch while `HEAD.lock` or the lock file of the active timeline exists
- **THEN** no save file and no timeline changes, the lock file stays, and the Time Vault names it

### Requirement: Cloud Operations Always End

Every cloud operation SHALL end, even if the server stops answering. The system SHALL give up on a connection to the git server after 10 seconds, on a git server that neither sends nor accepts data after 30 seconds, and on a GitHub API request after 15 seconds in total. The 30 seconds SHALL start again whenever data moves, so that a slow connection is not cut off. When an operation gives up, the system SHALL show that the connection timed out, SHALL leave the save files as they are, and SHALL accept the next cloud action without a restart. If the token is rejected, the system SHALL end the operation instead of sending the token over and over.

Linking a cloud SHALL fail if its timelines can't be downloaded, so that a conflict with saves already in the cloud does not go unnoticed. While no cloud is linked, the Time Vault SHALL offer to link one, even after an attempt that failed.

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

#### Scenario: The first link fails

- **WHEN** linking a cloud from the Time Vault fails while no cloud is linked
- **THEN** nothing is uploaded, and the player can link a cloud again from the Time Vault
