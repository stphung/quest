# Save Persistence & Account Model Specification

## Purpose

Define how Quest persists game state to disk as human-readable JSON, split between per-character run state and shared account-level state, and how the save directory is resolved (honoring the `QUEST_DIR` environment variable for isolated runs, otherwise the default OS home directory). This capability owns the durable on-disk file contract, the autosave and save-on-event flow, and — most importantly — the backward-compatibility guarantee that existing player saves keep loading across code changes, together with the silent-wipe hazard that makes the committed save corpus the only signal a compatibility break has occurred.

## Requirements

### Requirement: Save Directory Resolution

The system SHALL resolve a single save directory for all persistence, preferring the `QUEST_DIR` environment variable when it is set to a non-empty (non-whitespace) value, and otherwise defaulting to the `.quest` directory inside the operating-system home directory (i.e. `~/.quest`). Every persistence module SHALL resolve its file paths through this shared resolver rather than constructing the home path independently. If neither `QUEST_DIR` is usable nor the home directory can be determined, directory resolution SHALL fail rather than silently pick an arbitrary location. The value of `QUEST_DIR` SHALL be used exactly as given, so a relative path starts from the folder in which the game was started. The game SHALL create the save directory at launch when it does not exist yet.

#### Scenario: QUEST_DIR override

- **WHEN** `QUEST_DIR` is set to a non-empty path
- **THEN** all save and load operations use that path as the save directory, isolating the run from the player's real `~/.quest` saves

#### Scenario: Empty override falls back to default

- **WHEN** `QUEST_DIR` is unset, empty, or only whitespace
- **THEN** the save directory resolves to `~/.quest` under the home directory

#### Scenario: Home directory undeterminable

- **WHEN** `QUEST_DIR` is not usable and the home directory cannot be determined
- **THEN** directory resolution returns an error instead of a fabricated path

### Requirement: Files in the save folder

The system SHALL keep everything it saves in the save directory, in these files:

| File | Holds | Shared by | Written |
|---|---|---|---|
| `<hero name>.json` | one hero | only that hero | on every save |
| `achievements.json` | achievements, lifetime counters, and the chosen title | all heroes | on every save |
| `haven.json` | the Haven, and the items last picked for its Vault | all heroes | once the Haven is discovered |
| `enhancement.json` | the Soulforge | all heroes | once the Soulforge is discovered |
| `deep.json` | the Deep and the Power Cores | all heroes | once the Deep is discovered |
| `loom.json` | the Loom | all heroes | once the Loom is discovered |
| `voyage-<hero ID>.json` | the current Act 2 crossing | only the hero that is on it | during a voyage |
| `colony-<hero ID>.json` | the Act 2 colony | only the hero that founded it | from the first arrival on |
| `voyage.json`, `colony.json` | the crossing and the colony of one hero, from an older version | only the hero whose ID is in them | never; see "Act 2 Voyage and Colony Files Are Character-Keyed" |
| `voyage-<hero ID>.json.damaged`, `colony-<hero ID>.json.damaged` | a damaged crossing or colony, kept for the player | only that hero | when it is found; more of them end in `.damaged-2`, `.damaged-3`, and so on |
| `.git`, `.gitignore` | the save history | the whole folder | see time-vault |
| `.cloud.json` | the link to the cloud repository, with its access token | this computer | see time-vault |
| `backups/` | copies of the save files, made before an update is installed | the whole folder | see self-update |

Save files SHALL be readable JSON text. God Items have no file of their own: an equipped one is saved with the hero.

#### Scenario: A new player's folder

- **WHEN** a player creates a first hero named "Sigrid", plays for a minute, and has discovered none of the shared systems
- **THEN** the save directory holds `sigrid.json`, `achievements.json`, and the save history, but none of the other files that the shared systems write

### Requirement: Per-Character Run State File

The system SHALL persist each character's run state to its own JSON file named after the sanitized character name (`{sanitized_name}.json`, see character-roster) within the save directory. This file SHALL carry the character's identity, level, experience, attributes, prestige rank and lifetime prestige count, play time, combat/equipment/dungeon/fishing/zone state, Stormglass currency and Storm Sigils, ascension level, and Act 2 vessel flags. The file SHALL include a save-format version field (currently 2), which the game writes but does not check on load. On every save the stored last-save timestamp SHALL be set to the current wall-clock time (not a value carried in memory), so that active play cannot be replayed as offline progression.

The fight in progress is saved as well, with the enemy and the HP of both sides. On load, an enemy whose full HP is more than 2.5 times the maximum HP that the hero gets from attributes and equipment SHALL be dropped, and a new enemy with full HP takes its place.

#### Scenario: Character save round-trips

- **WHEN** a character is saved and then loaded again
- **THEN** its level, experience, prestige rank, ascension level, attributes, zone progression, and equipped items are identical to what was saved

#### Scenario: Last-save time is refreshed on write

- **WHEN** a character is saved during an active session
- **THEN** the persisted last-save timestamp is the current time at the moment of writing, preventing accrual of offline experience for time spent actively playing

#### Scenario: Transient state resets on load

- **WHEN** a character file is loaded into game state
- **THEN** run-only fields (active fishing session, waiting challenges, an open challenge, the count of deaths in a row, the ticker, the XP-per-hour figures, cached derived stats) are reconstructed to their defaults rather than read from disk

#### Scenario: A hard fight starts over after a load

- **WHEN** a hero with 200 maximum HP from attributes and equipment is saved while fighting a boss with 600 full HP, and is then loaded
- **THEN** the boss is gone, and a new one appears with full HP

### Requirement: Account-Level State Files

The system SHALL persist account-level progression — shared across all characters and surviving every prestige reset — in separate JSON files in the same save directory, one file per system: `haven.json`, `enhancement.json`, `achievements.json`, `deep.json`, and `loom.json`. The Deep file SHALL also carry Power Core state. Account files that gate on discovery (Haven, Soulforge/enhancement, the Deep, the Loom) SHALL be written only once their system has been discovered; achievements SHALL always be written.

#### Scenario: Account state survives prestige and character switches

- **WHEN** a player prestiges or switches to a different character
- **THEN** Haven rooms, Soulforge enhancement levels, achievements, Deep progress, and Loom progress persist unchanged because they live in account-level files, not in the character save

#### Scenario: Undiscovered systems are not written

- **WHEN** a save occurs while the Deep (or Haven, Soulforge, or Loom) has not yet been discovered
- **THEN** that system's account file is not written

### Requirement: Backward-Compatibility Contract

The system SHALL keep loading save files written by earlier versions of the game. New or changed serialized fields SHALL be made load-compatible with existing saves through serde defaults, field aliases, or explicit migration logic — never by editing or regenerating committed save files to match new code. A committed save corpus SHALL exist and SHALL be loaded through the game's real deserialization paths as a regression gate; a failure of that gate means existing player saves would break and MUST be fixed in code, not by touching the corpus. After an intentional, migration-backed format change, a NEW corpus generation SHALL be added while all older generations continue to load.

The corpus (a set of saves kept from an earlier version) SHALL cover five heroes (a new one, one in mid-game, one in the endgame, one with a boss due, and one in a dungeon with Storm Sigils and a God Item), every shared save file, both Act 2 files as older versions wrote them, the Act 2 files of two launched heroes, and one Loom from before save version 2.

A field that the running version does not know SHALL be ignored on load; it is gone after the next save. A field that was added after a file was written SHALL take a default. Only the oldest parts of a hero file have no default, and a hero file without one of them is damaged: version, identifier, name, level, experience, attributes, prestige rank, lifetime prestige count, last-save time, play time, fight, and equipment.

One old format is converted on load. Injuries in the Deep used to be saved as a number of missions to sit out: such an injury SHALL become 6 hours for each of those missions, and at least 6 hours, counted from the load.

#### Scenario: New field added with a default

- **WHEN** a new field is added to a serialized save structure and marked with a serde default
- **THEN** an older save that lacks the field still loads, taking the default for the missing field

#### Scenario: Committed corpus stays frozen

- **WHEN** a code change causes a committed corpus file to fail deserialization
- **THEN** the fix restores compatibility in code (default, alias, or migration) and the committed corpus file is left unchanged

#### Scenario: Real load paths gate the corpus

- **WHEN** the save-compatibility test suite runs
- **THEN** the committed heroes, the Loom, and the Act 2 files are loaded in the same way as in the running game, so a break is caught before shipping
- **AND** the Haven, Soulforge, achievements, and Deep files are read into the same data as in the running game, but a failure counts as an error, because the running game would hide it by starting over

#### Scenario: Injury from an old save

- **WHEN** an old Deep file holds a mercenary who has to sit out 2 more missions
- **THEN** the mercenary is healthy again 12 hours after the file was loaded

#### Scenario: Save from a newer version

- **WHEN** a hero saved by a newer version holds a field that the running version does not know
- **THEN** the hero loads without that field

### Requirement: Silent Progress Wipe on Account-File Parse Failure

The system's account-level loaders (Haven, enhancement, achievements, the Deep, the Loom) SHALL fall back to a fresh default state when their file is missing, unreadable, or fails to parse — they do NOT surface an error or halt. Because this fallback silently discards the player's existing account progress on a parse failure, the committed save corpus SHALL be treated as the only reliable signal that an account-file format change has broken compatibility.

The damaged file stays on disk until the game writes it again. For `achievements.json` that is the next save. For the others it is the first save after the system has been discovered again. Until then the hero list shows the damaged file as a corrupted save (see character-roster), and an earlier version can still be restored from the save history (see time-vault).

#### Scenario: Corrupt account file resets silently

- **WHEN** an account-level file such as `haven.json` or `deep.json` contains malformed JSON
- **THEN** the loader returns a default (empty) state and the game continues without an error, silently discarding prior progress for that system

#### Scenario: Missing account file starts fresh

- **WHEN** an account-level file does not exist yet
- **THEN** the loader returns a default state so a first-time system starts cleanly

### Requirement: Character-File Corruption Is Surfaced, Not Discarded

Unlike account files, the system SHALL NOT silently overwrite a character save that fails to load. A character load that cannot parse SHALL return an error, and the start screen SHALL list such a file by its file name and mark it as corrupted, so the player can see and choose to delete it rather than losing it unknowingly. The delete screen SHALL use any header fields that could still be read, or a placeholder name when even the header is unreadable.

#### Scenario: Corrupt character file listed as corrupted

- **WHEN** the character list is built and one `.json` character file cannot be fully deserialized
- **THEN** it appears in the list flagged as corrupted rather than being hidden or auto-reset

#### Scenario: Load of corrupt character errors

- **WHEN** the game attempts to load a character file whose JSON is invalid
- **THEN** the load returns an error instead of substituting a default character

### Requirement: Account-File Isolation in Character Listing

When enumerating characters, the system SHALL scan `.json` files in the save directory and SHALL skip any file that lacks a string `character_name` field, treating it as an account-level file rather than a character. The resulting character list SHALL be sorted by last-save time, most recent first.

#### Scenario: Account files excluded from character list

- **WHEN** the save directory contains both character files and account files (e.g. `haven.json`)
- **THEN** only the character files appear in the character list and the account files are silently skipped

#### Scenario: Damaged account file

- **WHEN** `haven.json` holds text that is not valid JSON
- **THEN** it appears in the character list as a corrupted save, because the game cannot tell what the file was

#### Scenario: Listing ordered by recency

- **WHEN** multiple characters exist
- **THEN** they are listed with the most recently saved character first

### Requirement: Loom Version-Gated Reset and Load Sanitization

The Loom account loader SHALL compare the loaded file's stored version against the current Loom save version and, when the stored version is older, SHALL discard the file and return a fresh Loom state rather than loading incompatible data — performing this reset cleanly without erroring. On loading a current-version Loom file, the loader SHALL also repair broken values: a number that is not finite, such as infinity, gets a safe default, an active pattern that does not exist becomes the first pattern, and a Shuttle's link to a Shuttle that does not exist is removed. JSON cannot hold a number that is not finite, so the system SHALL repair one before it writes the file as well. Older versions of the game wrote it as an empty value (`null`). The loader SHALL read an empty value in place of a number as a number that is not finite, and repair it, too.

#### Scenario: Empty value in place of a number

- **WHEN** a current-version Loom file holds `null` as the stock of one Extractor
- **THEN** that Extractor is empty, and the rest of the Loom loads as it was saved

#### Scenario: Legacy Loom save resets cleanly

- **WHEN** a Loom file with a version below the current Loom save version is loaded
- **THEN** the loader returns a fresh, undiscovered Loom state with no shuttles or patterns, and does not error

#### Scenario: Current Loom save is sanitized

- **WHEN** a current-version Loom file is loaded whose active pattern is number 999
- **THEN** the first pattern becomes the active one, and everything else in the Loom is kept

### Requirement: Autosave and Save-on-Event Flow

The system SHALL save at regular intervals during play (see game-loop) and SHALL additionally save at once after each of these events:

- a prestige, a new Ascension level, a room built or upgraded in the Haven, the forging of the Stormbreaker, the result of a Soulforge attempt, and the launch of the Vessel
- a challenge won, and Stormglass spent at the Stormglass Exchange on anything but a Chrono Surge
- any change the player makes in the Deep, in the Loom, or on an Act 2 voyage
- an unlocked achievement, and the discovery of the Haven, the Soulforge, the Deep, or the Loom
- a change that the Deep or the Loom makes by itself, such as a finished mission, a recovered mercenary, new missions on offer, Prestige Ranks from a Power Core or from the Loom, a finished Shuttle, an unlocked Extractor, or a completed pattern
- a zone boss defeated that lets the hero move on to the next zone, a completed dungeon, the Storm Leviathan caught, and an arrival on an Act 2 voyage
- the end of a Chrono Surge
- offline experience credited after the computer slept
- a hero created or renamed, a title chosen, and leaving a running hero
- a step in the Time Vault that replaces the save files (see time-vault)

Everything else waits for the next save, such as experience and levels, items, a cleared subzone, and a lost challenge.

A save SHALL write the character file plus the applicable account files together, and MAY create a git history commit afterward. Creating or renaming a hero writes only that hero's file, choosing a title on the start screen writes only the achievements, and a change the player makes on a voyage writes only the Act 2 files. To avoid blocking the game loop, a save MAY run on a background thread over a cloned snapshot of the state.

#### Scenario: Save on consequential action

- **WHEN** the hero prestiges or the player leaves the hero
- **THEN** state is saved at once rather than waiting for the next autosave

#### Scenario: An item waits for the next save

- **WHEN** the hero finds an item, and the game is killed 5 seconds later, before anything was saved
- **THEN** the item is missing when the hero is opened again

### Requirement: Failed and interrupted saves

The system SHALL go on playing when a save file cannot be written, and shows no error for it. The next save tries again. Only creating and renaming a hero report a failed write (see character-roster).

A save writes one file after the other: the hero, the achievements, the Haven, the Soulforge, the Deep, and the Loom. A save that is interrupted or fails SHALL leave the last good version of the file it was writing. To do so, the system writes the new version to a temporary file in the same folder and then puts it in the place of the old one. A temporary file that a killed game leaves behind is never listed as a hero and never becomes part of the save history, and a later start of the game removes it.

The game does not notice when it runs twice on the same save directory. Each copy then overwrites what the other one saved.

#### Scenario: Killed during a save

- **WHEN** the game is killed while it writes a hero's file
- **THEN** the file holds either the version from before that save or the new one, and the hero can be opened

#### Scenario: Disk is full

- **WHEN** an autosave cannot write because the disk is full
- **THEN** the game goes on without a message, and the next autosave tries again 30 seconds later

### Requirement: Debug mode does not save during play

When the game is started with `--debug`, the system SHALL NOT write any save file while a hero is in play, and SHALL NOT add to the save history. What happens to the hero is lost when the player leaves it, and what happens in the shared systems is lost when the program ends. The start screen works as usual: creating, renaming, or deleting a hero and choosing a title change the files. Cloud saves are off (see time-vault).

#### Scenario: Title chosen after a debug run

- **WHEN** an achievement is unlocked in a debug run, and the player then chooses a title on the start screen
- **THEN** the title is saved and the achievement is not, unless the title comes from that achievement: then no title is saved

#### Scenario: Progress in debug mode

- **WHEN** a player starts the game with `--debug`, gains five levels with a hero, leaves the game, and starts it again without `--debug`
- **THEN** the hero has the level it had before

### Requirement: Act 2 Voyage and Colony Files Are Character-Keyed

The system SHALL keep the Act 2 crossing of each hero in `voyage-<hero ID>.json` and its colony in `colony-<hero ID>.json`. The ID is the one saved with the hero: it is unique and never changes, so a rename leaves these files alone, and heroes with similar names have separate ones. A lowercase letter, a digit, and a hyphen SHALL stand for themselves in the file name, and any other byte of an ID as `%` and its two-digit hexadecimal code. Saving a hero's crossing or colony SHALL leave those of every other hero as they are. Deleting a hero SHALL remove its two files and the damaged ones that were moved aside, unless another hero file has the same ID.

Each file SHALL also hold the ID of its hero. A load SHALL return the stored state only when that ID matches, so that a hero never gets the Act 2 progress of another one.

Older versions had one `voyage.json` and one `colony.json` for all heroes. The hero whose ID is in such a file SHALL own it. As long as that hero has no readable file of its own, the system SHALL load the old one for it, and never for another hero. Loading SHALL NOT move or change it. Once the hero's own file is written, the old one SHALL be removed. The system SHALL leave an old file alone when it belongs to another hero, or when it cannot be read and does not show whose it is.

A missing file SHALL be told from a damaged one, which is there but cannot be read as this hero's crossing or colony. A damaged file SHALL NOT be overwritten or deleted. When the hero is opened, or before a save would replace it, the system SHALL move it aside in the save folder, under its own name with `.damaged` added. A file moved aside earlier SHALL stay as it is, and the next one gets a number. A file moved aside is never loaded, is not listed as a hero, and is part of the save history. An old `voyage.json` or `colony.json` that is damaged but still shows the hero's ID counts as that hero's damaged file. What the hero goes on with, and what the player is told, is in `vessel-act2`. In debug mode nothing is moved.

#### Scenario: Two heroes on the Voyage

- **WHEN** Astrid is on a crossing and has a colony, and Bjorn launches the Vessel and arrives at the Tree
- **THEN** Astrid still has the same crossing and colony, and Bjorn has its own

#### Scenario: Foreign voyage is not inherited

- **WHEN** a hero without a crossing is loaded, and `voyage.json` holds the ID of another hero
- **THEN** the load returns nothing, and the file stays as it is for the hero it belongs to

#### Scenario: Files of an older version

- **WHEN** `voyage.json` and `colony.json` hold Astrid's ID, and Astrid goes on with the crossing and arrives at the Tree
- **THEN** the crossing goes on where it was, and the arrival adds to the same colony
- **AND** both are now in files with Astrid's ID in the name, and the two old files are gone

#### Scenario: A new hero has no voyage file

- **WHEN** a hero has just launched, and there is no voyage file with its ID
- **THEN** the maiden voyage begins, and nothing is said about files

#### Scenario: A damaged voyage file is kept

- **WHEN** the voyage file of a hero holds invalid JSON, and `voyage-<hero ID>.json.damaged` is there from an earlier time
- **THEN** opening the hero moves the file to `voyage-<hero ID>.json.damaged-2`, and the earlier one keeps its content
- **AND** the hero's new crossing is saved in `voyage-<hero ID>.json`
