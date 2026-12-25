# Character Roster Specification

## Purpose

The roster is the set of heroes saved in the save folder, and the screens the player sees before a game starts. This capability owns the start screen, how a hero is created, renamed, and deleted, the limit of three heroes, the rules for names, and how a running game goes back to the list. What a save file holds and how it is loaded belongs to the persistence capability. Snapshots and cloud saves belong to the time-vault capability.

## Requirements

### Requirement: Start screen lists the heroes

The system SHALL show a start screen that lists up to three heroes, the most recently saved first, with the first one highlighted when the game starts. When the player comes back from a hero, or from renaming one, that hero SHALL be highlighted. The list SHALL follow the save folder while the screen is open, so heroes that arrive from the cloud appear without a restart.

Each hero SHALL be shown with its name, the chosen title if there is one, its Ascension level in Roman numerals when it is above 0, its Prestige Rank when it is above 0, and its level. The title is shared by all heroes (see the achievements capability).

Above the list, the screen SHALL show progress that all heroes share: the achievement score when it is above 0, the enhancement level of every Soulforge slot, how many Haven rooms are built, and the deepest Layer cleared in the Deep. A system that is not discovered yet SHALL be left out. The state of cloud saves SHALL always be shown.

When the window is too low for all of this, the screen SHALL leave out the greeting, and then the name of the game in big letters, so that the heroes are in sight.

The screen SHALL react to these keys:

| Key | Effect |
|---|---|
| Up, Down | Move the highlight |
| Enter | Play the highlighted hero, or create one when the empty slot is highlighted |
| N | Create a hero |
| R | Rename the highlighted hero |
| D | Delete the highlighted hero |
| A | Open the achievements |
| T | Open the Time Vault |
| W | Open the wiki in the web browser |
| ! | Open the bug page (see the diagnostics capability) |
| Esc | Quit the game, without a question |

If the web browser cannot be started, the system SHALL show the address of the page until the player presses Esc.

With a linked cloud, playing, creating, renaming, or deleting a hero first waits for the download, and quitting waits for the upload (see time-vault). The time-vault capability also describes what the player sees when there is no hero: an offer to restore cloud saves, the creation screen, or an empty list ("Offer the Cloud Restore on First Launch").

#### Scenario: Start screen in a low window

- **WHEN** the game starts in a 40x16 or 80x16 terminal and three heroes are saved
- **THEN** all three are in sight, the highlighted one included, without the name of the game in big letters above it

#### Scenario: Last played hero comes first

- **WHEN** the save folder holds "Astrid", saved yesterday, and "Bjorn", saved an hour ago, and the game starts
- **THEN** "Bjorn" is listed first and highlighted, and "Astrid" second

#### Scenario: Highlight stays on the hero

- **WHEN** the player plays the second hero in the list and leaves the game for the start screen
- **THEN** that hero is listed first and highlighted

#### Scenario: Play a hero

- **WHEN** the player presses Enter on a hero
- **THEN** that hero is loaded and the game starts

### Requirement: At most three heroes

The system SHALL let the player create a hero only while fewer than three are listed. The first empty slot SHALL then offer to create one. With three heroes, there SHALL be no such slot and N SHALL do nothing. A damaged save counts as a hero.

#### Scenario: Roster is full

- **WHEN** three heroes are listed and the player presses N
- **THEN** nothing happens

#### Scenario: Damaged save takes a place

- **WHEN** two heroes and one damaged save are listed
- **THEN** no hero can be created until one of the three is deleted

### Requirement: Create a hero

The creation screen SHALL ask for a name and check it against the name rules after every change. Enter SHALL create the hero only when the name is valid. The new hero SHALL have a unique identifier, level 1, Prestige Rank 0, 10 in every attribute, and no equipment, and SHALL be saved at once. The system SHALL then return to the start screen, where the new hero is first in the list and highlighted.

If another save file already has the same name or the file cannot be written, the system SHALL show the reason and stay on the creation screen. Esc SHALL lead back to the start screen without creating a hero.

#### Scenario: Hero created

- **WHEN** the player types "Sigrid" and presses Enter
- **THEN** `sigrid.json` is saved with a level 1 hero, and the start screen shows "Sigrid" first

#### Scenario: Enter with an invalid name

- **WHEN** the name field holds "Sigrid!" and the player presses Enter
- **THEN** nothing is created and the screen keeps showing why the name is not allowed

### Requirement: Name rules

The system SHALL accept a name only when it follows all of these rules. Spaces at the start and end SHALL be removed first.

- It has 1 to 16 characters, whatever the language.
- It holds only letters, digits, spaces, hyphens, and underscores. Letters of any language are allowed.
- It is not a reserved name. The name of every account save file is reserved: achievements, colony, deep, enhancement, haven, loom, and voyage, in any mix of upper and lower case.

The same rules SHALL apply when a hero is created and when it is renamed.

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

The system SHALL turn a hero's name into its save file name by writing it in lower case, turning each space into an underscore, and adding `.json`. Two names that give the same file name SHALL count as the same name, so upper and lower case, and a space or an underscore, make no difference. Creating a hero, or renaming one, SHALL be refused with an explanation when another save file already has that file name, and all saves SHALL stay unchanged. The check happens on Enter, not while the player types.

#### Scenario: File name from a name

- **WHEN** a hero is named "My Hero"
- **THEN** it is saved as `my_hero.json`

#### Scenario: A name that would share a save file is refused

- **WHEN** a hero named "My Hero" exists and the player creates another hero, or renames one, to "my_hero"
- **THEN** the change is refused with an explanation and every save is unchanged

### Requirement: Rename a hero

The rename screen SHALL ask for a new name and check it in the same way as the creation screen. On Enter with a valid name, the system SHALL save the hero under the new name and then remove the old file. The hero SHALL keep its identifier, all of its progress, and the time it was last played, so a rename costs no time away. A new name that gives the same file name, such as a change of case only, SHALL be allowed. When a rename is refused or the new file cannot be written, the system SHALL show the reason, and the hero SHALL keep its old name and file. Esc SHALL leave the screen without renaming.

A rename SHALL NOT make a Time Vault snapshot of its own. The next snapshot holds the new file, and earlier ones hold the old file.

#### Scenario: Rename keeps the time away

- **WHEN** a hero that was last played 8 hours ago is renamed and then opened
- **THEN** 8 hours of offline experience are credited

#### Scenario: Rename moves the file

- **WHEN** the player renames "Sigrid" to "Freya"
- **THEN** the hero is saved in `freya.json` with the same level and equipment, and `sigrid.json` is gone

#### Scenario: Only the case changes

- **WHEN** the player renames "Freya" to "FREYA"
- **THEN** the hero is shown as "FREYA" and its save is still `freya.json`

### Requirement: Delete a hero

The delete screen SHALL show the hero's name, level, and prestige rank name, from the medium layout up also the play time, and SHALL ask the player to type the hero's name. Enter SHALL delete the hero only when the text matches the name exactly, including upper and lower case; otherwise Enter SHALL do nothing. Esc SHALL leave the screen without deleting. When the delete screen closes, the start screen SHALL highlight the first hero.

A delete SHALL remove only that hero's save file and, in Act 2, its crossing and colony, also damaged ones that were moved aside (persistence has the files). Progress shared by all heroes SHALL stay. Time Vault snapshots taken earlier still hold the hero.

#### Scenario: Name typed exactly

- **WHEN** the player types "Freya" on the delete screen for "Freya" and presses Enter
- **THEN** `freya.json` is removed, and the Haven, achievements, and other shared progress are unchanged

#### Scenario: Name does not match

- **WHEN** the player types "freya" on the delete screen for "Freya" and presses Enter
- **THEN** the hero is not deleted and the screen stays open

### Requirement: Damaged saves in the list

A hero save that cannot be loaded SHALL be listed by its file name and marked as corrupted (the persistence capability owns why it is not discarded). Enter on it SHALL do nothing. The player SHALL be able to delete it by typing its name, or `[CORRUPTED]` when the name cannot be read from the file. Renaming it SHALL fail with an error and leave the file as it is.

A file that cannot be read as a save at all SHALL be listed last. The game cannot tell whose file it was, so a damaged account save file is listed in the same way until the game writes that file again.

#### Scenario: Play a damaged save

- **WHEN** the player presses Enter on a save marked as corrupted
- **THEN** nothing happens

#### Scenario: Delete a damaged save

- **WHEN** the file `freya.json` cannot be read at all, and the player presses D on it, types `[CORRUPTED]`, and presses Enter
- **THEN** `freya.json` is removed

### Requirement: Return to the list from a running game

Esc in the main view SHALL save the hero and the shared progress and return to the start screen, where the player can choose the same hero or another one. Challenges waiting in the challenge menu are not saved, so while any are waiting the system SHALL ask first: Enter SHALL leave, and any other key SHALL go back to the game.

#### Scenario: Nothing waiting

- **WHEN** the player presses Esc in the main view with no challenge waiting
- **THEN** the hero is saved and the start screen opens

#### Scenario: Challenges waiting

- **WHEN** the player presses Esc in the main view with one challenge waiting, and then presses a key other than Enter
- **THEN** the game goes on and the challenge is still waiting
