# Character roster

## Purpose

The start screen lets a player choose, create, rename or delete a hero. See [`persistence`](../persistence/spec.md) for file contents and recovery, and [`time-vault`](../time-vault/spec.md) for cloud sync, snapshots and the first launch on a new computer.

## Requirements

### Requirement: Start screen lists the heroes

The start screen SHALL show up to three heroes in save order, newest first. Initially highlight the first one. Refresh the list as files arrive from the cloud. Follow the highlighted file as it moves, including on returning from play. A rename keeps the row selected.

#### Scenario: Last played hero comes first

- **WHEN** the save folder holds "Astrid", saved yesterday, and "Bjorn", saved an hour ago, and the game starts
- **THEN** "Bjorn" is listed first and highlighted, and "Astrid" second

#### Scenario: Highlight stays on the hero

- **WHEN** the player plays the second hero in the list and leaves the game for the start screen
- **THEN** that hero is listed first and highlighted

#### Scenario: A cloud download changes the order

- **WHEN** a newly downloaded save moves the highlighted hero to the second row
- **THEN** that hero stays highlighted

### Requirement: Show personal and shared progress

Each hero SHALL show its name, chosen account title and level, plus any positive Ascension level in Roman numerals and positive Prestige Rank. Above the list, show the cloud status, a nonzero achievement score and discovered systems' progress (all Soulforge slot levels, Haven rooms built out of the total, deepest Layer cleared). In a short window the greeting SHALL go first, then the large game title.

#### Scenario: Start screen in a low window

- **WHEN** the game starts in a 40x16 or 80x16 terminal and three heroes are saved
- **THEN** all three are in sight, the highlighted one included, without the name of the game in big letters above it

#### Scenario: An established hero

- **WHEN** Sigrid has reached Ascension III, P80 and level 65 with no title selected
- **THEN** the entry reads `Sigrid (Asc III · P80 Lv65)`

### Requirement: Use the start screen

The roster SHALL accept the keys below. With a cloud link, playing, creating, renaming and deleting can wait for a download, and quitting can wait for an upload (see [`time-vault`](../time-vault/spec.md)). If the browser cannot open a link, the page address SHALL stay visible until Esc.

#### Scenario: Roster shortcuts

- **WHEN** no window or prompt covers the roster
- **THEN** the following keys act on the list or open the indicated screen

| Key | Effect |
|---|---|
| Up, Down | Move the highlight without wrapping |
| Enter | Play the highlighted hero, or create one when the empty slot is highlighted |
| N | Create a hero |
| R | Rename the highlighted hero |
| D | Delete the highlighted hero |
| A | Open the achievements |
| T | Open the Time Vault |
| W | Open the wiki in the web browser |
| ! | Open the bug page (see the [`diagnostics`](../diagnostics/spec.md) capability) |
| Esc | Quit, subject to the cloud wait |

#### Scenario: Play a hero

- **WHEN** the player presses Enter on a hero
- **THEN** that hero is loaded and the game starts

#### Scenario: Failed browser launch

- **WHEN** the player presses W and the browser cannot start
- **THEN** the wiki address appears and Esc returns to the roster

### Requirement: Limit the roster to three heroes

The player SHALL be able to create a hero only while fewer than three are listed, counting damaged entries. Offer creation in the first empty slot. A full roster SHALL have no such slot and ignore N. Every selectable hero SHALL be visible.

If extra saves exist, the three visible rows SHALL scroll with the selection.

#### Scenario: Roster is full

- **WHEN** three heroes are listed and the player presses N
- **THEN** nothing happens

#### Scenario: Damaged save takes a place

- **WHEN** two heroes and one damaged save are listed
- **THEN** no hero can be created until one of the three is deleted

### Requirement: Create a hero

The creation screen SHALL validate each edit. Enter with a valid name SHALL save a new hero with a unique ID, level 1, Prestige Rank 0, 10 in each attribute and no equipment. A collision or write failure SHALL show the reason and leave the form open. Esc cancels. On success or cancellation the roster SHALL highlight the first row.

#### Scenario: Hero created

- **WHEN** the player types "Sigrid" and presses Enter
- **THEN** `sigrid.json` is saved with a level 1 hero, and the start screen shows "Sigrid" first

#### Scenario: Enter with an invalid name

- **WHEN** the name field holds "Sigrid!" and the player presses Enter
- **THEN** nothing is created and the screen keeps showing why the name is not allowed

#### Scenario: Cancel creation

- **WHEN** the player selects the empty slot and presses Esc on the creation screen
- **THEN** the first row is highlighted and no hero was created

### Requirement: Name rules

For creation and rename, trim surrounding whitespace first. Quest SHALL accept 1 to 16 Unicode characters consisting of letters, numbers, ordinary spaces, hyphens or underscores. The reserved names `achievements`, `colony`, `deep`, `enhancement`, `haven`, `loom` and `voyage` SHALL be rejected regardless of case.

#### Scenario: Name in another alphabet

- **WHEN** the player enters a name of 16 Cyrillic letters
- **THEN** the name is accepted

#### Scenario: Name is too long

- **WHEN** the player enters a name of 17 letters
- **THEN** the name is rejected

#### Scenario: Reserved name

- **WHEN** the player enters "Haven"
- **THEN** the name is rejected, because `haven.json` holds the Haven

#### Scenario: Spaces around the name

- **WHEN** the player enters "  Sigrid " and presses Enter
- **THEN** the hero is named "Sigrid"

### Requirement: Save file name comes from the hero's name

Quest SHALL lowercase the trimmed name, turn each space into an underscore, keep only alphanumeric characters, underscores and hyphens, and append `.json`. On Enter, if a different save already occupies that path, Quest SHALL reject creation or rename, explain the collision and leave every save unchanged.

#### Scenario: File name from a name

- **WHEN** a hero is named "My Hero"
- **THEN** it is saved as `my_hero.json`

#### Scenario: A name that would share a save file is refused

- **WHEN** a hero named "My Hero" exists and the player creates another hero, or renames one, to "my_hero"
- **THEN** the change is refused with an explanation and every save is unchanged

### Requirement: Rename a hero

The rename screen SHALL apply the creation rules. Esc cancels. On Enter, write the new name before removing the old file. If both names map to the same file, update it in place. Keep the ID, progress and last play time. A validation or write failure SHALL show the reason and keep the original file. A rename alone creates no snapshot. The next snapshot contains the new name and earlier ones keep the old name.

#### Scenario: Rename keeps the time away

- **WHEN** a hero that was last played 8 hours ago is renamed and then opened
- **THEN** 8 hours of offline experience are credited

#### Scenario: Rename moves the file

- **WHEN** the player renames "Sigrid" to "Freya"
- **THEN** the hero is saved in `freya.json` with the same level and equipment, and `sigrid.json` is gone

#### Scenario: Only the case changes

- **WHEN** the player renames "Freya" to "FREYA"
- **THEN** the hero is shown as "FREYA" and its save is still `freya.json`

#### Scenario: Old file could not be removed

- **WHEN** writing the new file succeeds but deleting the old one fails
- **THEN** the game reports the rename failure and both files can remain with the same hero ID

### Requirement: Delete a hero

The delete screen SHALL show the hero's name, level and prestige tier, plus play time from the medium layout up. Enter SHALL delete only on an exact, case-sensitive name match. Esc cancels. On return highlight the first row. Deletion SHALL preserve shared progress and earlier snapshots. See [`persistence`](../persistence/spec.md) for the rules on removing the hero's Act 2 files.

#### Scenario: Name typed exactly

- **WHEN** the player types "Freya" on the delete screen for "Freya" and presses Enter
- **THEN** `freya.json` is removed, and the Haven, achievements, and other shared progress are unchanged

#### Scenario: Name does not match

- **WHEN** the player types "freya" on the delete screen for "Freya" and presses Enter
- **THEN** the hero is not deleted and the screen stays open

#### Scenario: Cancel deletion

- **WHEN** the player presses Esc on the delete screen for the second hero
- **THEN** both heroes remain and the first row is highlighted

### Requirement: Damaged saves in the list

A corrupted entry SHALL show its file name and the corruption warning. Enter SHALL do nothing. Offer deletion and ignore the rename key. Deletion requires the name in the readable header, or `[CORRUPTED]` for an unreadable header. See [`persistence`](../persistence/spec.md) for the exclusion of malformed account files and how entries are sorted.

#### Scenario: Play a damaged save

- **WHEN** the player presses Enter on a save marked as corrupted
- **THEN** nothing happens

#### Scenario: Delete a damaged save

- **WHEN** the file `freya.json` cannot be read at all, and the player presses D on it, types `[CORRUPTED]`, and presses Enter
- **THEN** `freya.json` is removed

#### Scenario: Damaged equipment with a readable header

- **WHEN** the data for Freya's equipment cannot be loaded but her hero header can
- **THEN** the roster shows `freya.json (CORRUPTED)` and deletion requires `Freya`

### Requirement: Return to the list from a running game

Esc in the main view SHALL return to the start screen, saving hero and account progress outside debug mode. Waiting challenges will be lost, so if any are waiting the game SHALL first ask for confirmation. Enter attempts to leave. Any other key returns to play. If saving fails, Quest SHALL report the failure in the ticker and keep the hero and waiting challenges in play.

#### Scenario: Nothing waiting

- **WHEN** the player presses Esc in the main view with no challenge waiting
- **THEN** the hero is saved and the start screen opens

#### Scenario: Retry after a failed save

- **WHEN** the player tries to leave and a hero or shared file cannot be written
- **THEN** the game reports the failure, keeps the previous save time and returns to play
- **AND** once the file can be written, leaving again saves the latest progress and opens the roster

#### Scenario: Challenges waiting

- **WHEN** the player presses Esc in the main view with one challenge waiting, and then presses a key other than Enter
- **THEN** the game goes on and the challenge is still waiting

#### Scenario: Leave with a challenge waiting

- **WHEN** the player presses Esc and then Enter with a challenge waiting
- **THEN** the roster opens and the challenge is gone when the hero is loaded again
