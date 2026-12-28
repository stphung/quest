# Save files and account progress

## Purpose

Describe where Quest keeps each hero and the progress shared by the account, when it saves, and how it handles older or damaged files. The [`time-vault`](../time-vault/spec.md) capability covers save history and cloud copies.

[File map](#requirement-files-in-the-save-folder) · [Timestamps](#requirement-preserve-saved-times-across-time-zones) · [Compatibility](#requirement-keep-old-saves-readable) · [Damaged files](#requirement-fall-back-to-fresh-account-progress) · [When saves happen](#requirement-write-a-regular-save) · [Debug mode](#requirement-debug-mode-does-not-save-during-play) · [Act 2 saves](#requirement-keep-voyages-and-colonies-with-their-heroes)

## Requirements

### Requirement: Choose the save folder

Quest SHALL use one save folder for all systems and create it on launch if necessary. A nonblank `QUEST_DIR` supplies the exact path, with relative paths starting in the game's working directory. Otherwise the game SHALL use `.quest` inside the operating system's home directory. If neither location is available, finding the save directory SHALL fail.

#### Scenario: QUEST_DIR override

- **WHEN** `QUEST_DIR` is set to a non-empty path
- **THEN** all save and load operations use that path as the save directory, isolating the run from the player's real `~/.quest` saves

#### Scenario: Empty override falls back to default

- **WHEN** `QUEST_DIR` is unset, empty, or only whitespace
- **THEN** the save directory resolves to `~/.quest` under the home directory

#### Scenario: Home directory undeterminable

- **WHEN** `QUEST_DIR` is not usable and the home directory cannot be determined
- **THEN** directory resolution returns an error instead of a fabricated path

#### Scenario: Relative save folder

- **WHEN** the game starts in `/tmp/run` with `QUEST_DIR=saves`
- **THEN** it reads and writes `/tmp/run/saves`

### Requirement: Files in the save folder

Quest SHALL store hero and account saves as readable JSON in the save folder. An equipped God Item travels with the hero's equipment. Save history, cloud settings and update backups also live in this folder.

#### Scenario: Contents of the save folder

- **WHEN** a player inspects a save folder after playing several heroes
- **THEN** each entry has the scope and lifetime shown below

| File | Holds | Shared by | Written |
|---|---|---|---|
| `<sanitized hero name>.json` | one hero | only that hero | on each regular save |
| `achievements.json` | achievements, lifetime counters, and the chosen title | all heroes | on each regular save |
| `haven.json` | the Haven, and the items last picked for its Vault | all heroes | once the Haven is discovered |
| `enhancement.json` | the Soulforge | all heroes | once the Soulforge is discovered |
| `deep.json` | the Deep and the Power Cores | all heroes | once the Deep is discovered |
| `loom.json` | the Loom | all heroes | once the Loom is discovered |
| `voyage-<hero ID>.json` | the current Act 2 crossing | only the hero that is on it | during a voyage |
| `colony-<hero ID>.json` | the Act 2 colony | only the hero that founded it | from the first arrival on |
| `voyage.json`, `colony.json` | the crossing and the colony of one hero, from an older version | only the hero whose ID is in them | read for migration only |
| `voyage-<hero ID>.json.damaged`, `colony-<hero ID>.json.damaged` | a damaged crossing or colony, kept for the player | only that hero | on recovery, with `-2`, `-3` and so on for later copies |
| `.git`, `.gitignore` | the save history | the whole folder | see [`time-vault`](../time-vault/spec.md) |
| `.cloud.json` | the link to the cloud repository, with its access token | this computer | see [`time-vault`](../time-vault/spec.md) |
| `backups/` | copies of the save files, made before an update is installed | the whole folder | see [`self-update`](../self-update/spec.md) |

#### Scenario: A new player's folder

- **WHEN** a player creates a first hero named "Sigrid", plays for a minute, and has discovered none of the shared systems
- **THEN** the save directory holds `sigrid.json`, `achievements.json`, and the save history, but none of the other files that the shared systems write

### Requirement: Save each hero separately

Each hero SHALL have one file named for the sanitized name (see [`character-roster`](../character-roster/spec.md)). It holds the ID and name, level, XP, attributes, current and lifetime prestige, play time and last save, combat, equipment, any dungeon, fishing progress, zones, Stormglass and its discovery, Storm Sigils, Ascension and the Vessel flags. The game SHALL write version 2 and accept any readable version number.

#### Scenario: Character save round-trips

- **WHEN** a character is saved and then loaded again
- **THEN** its level, experience, prestige rank, ascension level, attributes, zone progression, and equipped items are identical to what was saved

#### Scenario: Prestige past 32 bits

- **WHEN** a hero at P5,000,000,000 is saved and opened again
- **THEN** the roster and the loaded hero still show a rank of 5,000,000,000

### Requirement: Count time away from the last play session

An active save SHALL stamp the file with the current wall-clock time when it writes the hero. A rename SHALL preserve the previous time so the next load credits all time away.

#### Scenario: Last-save time is refreshed on write

- **WHEN** a character is saved during an active session
- **THEN** the persisted last-save timestamp is the current time at the moment of writing, preventing accrual of offline experience for time spent actively playing

#### Scenario: Rename an idle hero

- **WHEN** the player renames a hero last played four hours ago and opens the hero an hour later
- **THEN** the game counts five hours away

### Requirement: Resume a saved fight

Quest SHALL restore the enemy and both sides' HP but reset temporary session data. On opening a hero from the start screen it SHALL discard an enemy whose maximum HP exceeds 2.5 times the hero's maximum from attributes and equipment, including current Soulforge levels. The next spawn supplies a fresh enemy.

#### Scenario: Transient state resets on load

- **WHEN** a character file is loaded into game state
- **THEN** run-only fields (active fishing session, waiting challenges, an open challenge, the count of deaths in a row, the ticker, the XP-per-hour figures, cached derived stats) are reconstructed to their defaults rather than read from disk

#### Scenario: A hard fight starts over after a load

- **WHEN** a hero with 200 maximum HP after enhancements opens a save with a boss whose full HP is 600
- **THEN** the game clears the boss and the next enemy starts at full HP

#### Scenario: Enemy at the limit

- **WHEN** the same hero opens a save with a wounded enemy whose full HP is 500
- **THEN** the enemy keeps its remaining HP

### Requirement: Preserve saved times across time zones

The hero's last save SHALL use whole seconds since midnight UTC on January 1, 1970. Time stamps written as text, including Deep mission times and the start of a voyage, SHALL use UTC with a trailing `Z`. Whole seconds have no fraction. Otherwise the game writes the shortest of 3, 6 or 9 fractional digits that preserves the time. Reading a time with an explicit offset SHALL preserve the same instant.

#### Scenario: Mission saved in another time zone

- **WHEN** a mission ends at `2024-03-10T10:30:00+02:30` in an older save
- **THEN** the next save writes `2024-03-10T08:00:00Z` and the mission ends at the same instant

#### Scenario: Fractional seconds survive a round trip

- **WHEN** a crossing begins 123,450 microseconds after `2024-03-10T08:00:00Z`
- **THEN** its start time is saved as `2024-03-10T08:00:00.123450Z` and loads with the same precision

### Requirement: Share account progress

Haven rooms and Vault items, Soulforge levels, achievements and titles, Deep progress including Power Cores, and Loom progress SHALL be shared across heroes and survive prestige. Each regular save SHALL write achievements and the shared systems already discovered.

#### Scenario: Account state survives prestige and character switches

- **WHEN** a player prestiges or switches to a different character
- **THEN** Haven rooms, Soulforge enhancement levels, achievements, Deep progress, and Loom progress remain available to the account

#### Scenario: Undiscovered systems are not written

- **WHEN** a save occurs while the Deep (or Haven, Soulforge, or Loom) has not yet been discovered
- **THEN** that system's account file is not written

### Requirement: Keep old saves readable

Quest SHALL read older saves using defaults, aliases or migrations. A hero needs a version, ID, name, level, XP, attributes, rank, lifetime prestige count, last save, play time, fight and equipment. A missing later field SHALL take its default. Unrecognized fields SHALL be ignored and disappear on the next write.

#### Scenario: New field added with a default

- **WHEN** a new field is added to a save with a default
- **THEN** an older save that lacks the field still loads, taking the default for the missing field

#### Scenario: Save from a newer version

- **WHEN** a hero saved by a newer version holds a field that the running version does not know
- **THEN** the hero loads and the next save omits the field

#### Scenario: Required field missing

- **WHEN** a hero file has no equipment field
- **THEN** the game treats it as damaged

### Requirement: Test compatibility with frozen saves

The compatibility tests SHALL load every committed generation of saves. Keep the files frozen, fix failures in the loader and add a new generation for an intentional format migration. Coverage SHALL include five heroes, every shared system, a pre-version-2 Loom, both old Act 2 files and two launched heroes with separate voyages and colonies.

#### Scenario: Committed corpus stays frozen

- **WHEN** a code change causes a committed corpus file to fail deserialization
- **THEN** the fix restores compatibility in code (default, alias, or migration) and the committed corpus file is left unchanged

#### Scenario: Real load paths gate the corpus

- **WHEN** the save-compatibility test suite runs
- **THEN** the committed heroes, the Loom, and the Act 2 files are loaded in the same way as in the running game, so a break is caught before shipping
- **AND** the Haven, Soulforge, achievements, and Deep files are read into the same data as in the running game, but a failure counts as an error, because the running game would hide it by starting over

#### Scenario: Representative hero saves

- **WHEN** the tests load the first generation
- **THEN** they cover a new hero, midgame, endgame, a boss about to appear and a dungeon run with Storm Sigils and a God Item

### Requirement: Convert old Deep injuries

A Deep injury measured in missed missions SHALL become 6 hours per mission remaining, with a minimum of 6 hours from the load.

#### Scenario: Injury from an old save

- **WHEN** an old Deep file holds a mercenary who has to sit out 2 more missions
- **THEN** the mercenary is healthy again 12 hours after the file was loaded

#### Scenario: Zero missions remaining in an old injury

- **WHEN** the file still marks a mercenary as injured with zero missions to sit out
- **THEN** the injury lasts 6 hours from the load

### Requirement: Fall back to fresh account progress

If a shared file is absent, unreadable or incompatible, Quest SHALL start that system from its defaults without a warning. An unreadable file stays on disk until the next write for that system. This can silently erase progress, so the compatibility tests must catch load failures. An earlier snapshot can still be restored through [`time-vault`](../time-vault/spec.md).

#### Scenario: Corrupt account file resets silently

- **WHEN** an account-level file such as `haven.json` or `deep.json` contains malformed JSON
- **THEN** the loader returns a default (empty) state and the game continues without an error, silently discarding prior progress for that system

#### Scenario: Missing account file starts fresh

- **WHEN** an account-level file does not exist yet
- **THEN** the loader returns a default state so a first-time system starts cleanly

#### Scenario: When a damaged file gets replaced

- **WHEN** both `achievements.json` and `haven.json` fail to load
- **THEN** the next regular save replaces the achievements file
- **AND** the Haven file stays in place until a save after rediscovery

### Requirement: Keep damaged heroes visible

A failed hero load SHALL return an error and leave the file in place. The roster SHALL mark unreadable JSON and identifiable but damaged heroes as corrupted and show the file name. The deletion screen SHALL use the header when readable and a placeholder otherwise.

#### Scenario: Corrupt character file listed as corrupted

- **WHEN** the character list is built and a file has a readable hero header but damaged equipment
- **THEN** it appears in the list flagged as corrupted rather than being hidden or auto-reset

#### Scenario: Load of corrupt character errors

- **WHEN** the game attempts to load a character file whose JSON is invalid
- **THEN** the load returns an error instead of substituting a default character

### Requirement: Distinguish heroes from shared files

The roster SHALL scan `.json` files. It SHALL skip valid JSON without a string `character_name` and flag unreadable hero files. Skip unreadable files with reserved account names and `.cloud.json`. Sort by last save, newest first, using zero for an unreadable header.

#### Scenario: Account files excluded from character list

- **WHEN** the save directory contains both character files and account files (e.g. `haven.json`)
- **THEN** only the character files appear in the character list and the account files are silently skipped

#### Scenario: Damaged account file

- **WHEN** `haven.json` holds text that is not valid JSON
- **THEN** the character list omits it and never offers to delete it as a hero

#### Scenario: Listing ordered by recency

- **WHEN** multiple characters exist
- **THEN** they are listed with the most recently saved character first

#### Scenario: Readable JSON with incompatible account data

- **WHEN** `haven.json` is valid JSON with incorrectly typed room data and no hero name
- **THEN** the Haven starts fresh and the file stays out of the roster

### Requirement: Load and repair the Loom

A Loom save older than version 2 SHALL yield a fresh, undiscovered Loom. On loading a supported version, Quest SHALL reset an invalid pattern selection to the first available pattern and remove references to missing Shuttles. Before writing and after reading, it SHALL repair nonfinite numbers, including old JSON `null` values, with safe defaults. See [`loom`](../loom/spec.md) for saves without a clock.

#### Scenario: Empty value in place of a number

- **WHEN** a current-version Loom file holds `null` as the stock of one Extractor
- **THEN** that Extractor is empty, and the rest of the Loom loads as it was saved

#### Scenario: Legacy Loom save resets cleanly

- **WHEN** a Loom file with a version below the current Loom save version is loaded
- **THEN** the loader returns a fresh, undiscovered Loom state with no shuttles or patterns, and does not error

#### Scenario: Current Loom save is sanitized

- **WHEN** a current-version Loom file is loaded whose active pattern is number 999
- **THEN** the first pattern becomes the active one, and everything else in the Loom is kept

#### Scenario: Repair a broken Shuttle link

- **WHEN** a Shuttle takes input from one real Shuttle and one that no longer exists
- **THEN** only the real source remains connected

### Requirement: Write a regular save

A regular save SHALL write the hero, achievements, Haven, Soulforge, Deep and Loom in that order, skipping undiscovered systems. Timed autosaves use a copy of the state in the background (see [`game-loop`](../game-loop/spec.md)). Some saves also create a snapshot (see [`time-vault`](../time-vault/spec.md)). XP, levels, ordinary loot, clearing a subzone and losing a challenge do not by themselves trigger an immediate write.

#### Scenario: An item waits for the next save

- **WHEN** the hero finds an item, and the game is killed 5 seconds later, before anything was saved
- **THEN** the item is missing when the hero is opened again

#### Scenario: Autosave still writing

- **WHEN** the previous background autosave is still running at the next autosave interval
- **THEN** the game skips starting a second background writer

### Requirement: Save consequential actions immediately

Outside debug mode, Quest SHALL save on prestige, Ascension, building or upgrading a Haven room, forging Stormbreaker, a Soulforge result, launch, a challenge win, spending at the Stormglass Exchange, changing the Deep or Loom, or leaving a hero. Chrono Surge SHALL save on completion. See [`time-vault`](../time-vault/spec.md) for saves before replacing progress.

#### Scenario: Save on consequential action

- **WHEN** the hero prestiges or the player leaves the hero
- **THEN** state is saved at once rather than waiting for the next autosave

#### Scenario: Spend Stormglass

- **WHEN** the player buys a reward at the Exchange
- **THEN** the game saves the purchase without waiting for the timer

### Requirement: Save milestones during play

Quest SHALL save immediately on achievement unlocks, discovery of a shared system, a zone victory that advances the hero, dungeon completion, catching the Storm Leviathan, a voyage arrival and offline XP credited after computer sleep. Deep and Loom milestones also trigger saves.

#### Scenario: Automatic progress

- **WHEN** a mission finishes, a mercenary recovers, offers refresh, a Core or the Loom pays ranks, a Shuttle finishes, an Extractor unlocks or a pattern completes
- **THEN** the game saves the progress without waiting for the next autosave

#### Scenario: A zone cycles

- **WHEN** a boss victory returns the hero to the first subzone of the same zone and unlocks no achievement
- **THEN** the zone result alone does not trigger a save

### Requirement: Write only the files an action changes

Creating or renaming a hero SHALL write only that hero. Choosing a title on the start screen SHALL write only achievements. During a voyage a decision SHALL save the crossing, a yard purchase the colony, and a jump both. An arrival SHALL save both files and the regular game.

#### Scenario: Jump from the dock

- **WHEN** a hero commits to another crossing
- **THEN** the colony records departure and the voyage file holds the new crossing

#### Scenario: Start-screen title

- **WHEN** the player chooses a title before selecting a hero
- **THEN** no hero's last-save time changes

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

### Requirement: Debug mode does not save during play

When the game is started with `--debug`, the system SHALL NOT write any save file while a hero is in play, and SHALL NOT add to the save history. What happens to the hero is lost when the player leaves it, and what happens in the shared systems is lost when the program ends. The start screen works as usual: creating, renaming, or deleting a hero and choosing a title change the files. Cloud saves are off (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: Title chosen after a debug run

- **WHEN** an achievement is unlocked in a debug run, and the player then chooses a title on the start screen
- **THEN** the title is saved and the achievement is not, unless the title comes from that achievement: then no title is saved

#### Scenario: Progress in debug mode

- **WHEN** a player starts the game with `--debug`, gains five levels with a hero, leaves the game, and starts it again without `--debug`
- **THEN** the hero has the level it had before

### Requirement: Keep voyages and colonies with their heroes

Quest SHALL name each Act 2 file with the hero's stable ID. Lowercase ASCII letters, digits and hyphens keep their spelling. Each other byte becomes `%` plus two lowercase hexadecimal digits. A file SHALL load only for the ID stored inside it. A rename preserves the ID and saving one hero leaves other heroes' files alone.

#### Scenario: Two heroes on the Voyage

- **WHEN** Astrid is on a crossing and has a colony, and Bjorn launches the Vessel and arrives at the Tree
- **THEN** Astrid still has the same crossing and colony, and Bjorn has a separate crossing and colony

#### Scenario: ID with an unsafe character

- **WHEN** a hero with ID `a/B` saves a voyage
- **THEN** the file is `voyage-a%2f%42.json`

### Requirement: Migrate old Act 2 files

For each crossing or colony, a readable matching file named for the hero SHALL take priority. Otherwise Quest SHALL look for a matching `voyage.json` or `colony.json`. Reading alone changes nothing. After writing the hero's own file, Quest SHALL remove a readable matching old file and leave foreign or unidentified files alone.

#### Scenario: Foreign voyage is not inherited

- **WHEN** a hero without a crossing is loaded, and `voyage.json` holds the ID of another hero
- **THEN** the load returns nothing, and the file stays as it is for the hero it belongs to

#### Scenario: Files of an older version

- **WHEN** `voyage.json` and `colony.json` hold Astrid's ID, and Astrid goes on with the crossing and arrives at the Tree
- **THEN** the crossing goes on where it was, and the arrival adds to the same colony
- **AND** both are now in files with Astrid's ID in the name, and the two old files are gone

#### Scenario: Recover from the older copy

- **WHEN** the hero's own voyage is damaged but `voyage.json` holds a readable crossing for that hero
- **THEN** Quest can resume the older crossing while preserving the damaged copy

### Requirement: Keep damaged Act 2 files for recovery

On opening a hero outside debug mode, Quest SHALL move a damaged or mismatched file aside, also checking before replacing a hero's file. A damaged shared file counts only if it still identifies the hero. Copies use the hero's own file name with `.damaged`, then `.damaged-2` and so on. History includes them, but loads and the roster ignore them. See [`vessel-act2`](../vessel-act2/spec.md) for messages and recovery.

#### Scenario: A new hero has no voyage file

- **WHEN** a hero has just launched, and there is no voyage file with its ID
- **THEN** the maiden voyage begins, and nothing is said about files

#### Scenario: A damaged voyage file is kept

- **WHEN** the voyage file of a hero holds invalid JSON, and `voyage-<hero ID>.json.damaged` is there from an earlier time
- **THEN** opening the hero moves the file to `voyage-<hero ID>.json.damaged-2`, and the earlier one keeps its content
- **AND** the hero's new crossing is saved in `voyage-<hero ID>.json`

#### Scenario: The damaged file cannot be moved

- **WHEN** a save would overwrite an unreadable crossing that cannot be set aside
- **THEN** the save fails and leaves the damaged crossing in place

### Requirement: Delete only the last copy's Act 2 progress

Deleting a hero SHALL also remove its crossing, colony, damaged copies and matching readable old files, even with Act 2 switched off. Quest SHALL do this only if it can read the deleted hero's ID and confirm from a fresh roster that no remaining file uses that ID.

#### Scenario: Rename cut short

- **WHEN** a rename left two hero files with one ID and the player deletes one of them
- **THEN** the surviving hero keeps the same voyage and colony

#### Scenario: Unknown owner

- **WHEN** the player deletes a damaged hero with an unreadable header
- **THEN** all voyage and colony files remain in place
