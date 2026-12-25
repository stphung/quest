# Diagnostics Specification

## Purpose

This capability covers the tools that help a player report a problem and a developer find one: the bug report built during play, the log of frame timings, and the debug menu. It says which data leaves the computer, and when. It also says what happens to the terminal when the game ends, and to the game when background work fails.

## Requirements

### Requirement: Build a bug report during play

When the player presses `!` in the main view, the system SHALL build a bug report from the hero that is being played. It SHALL copy the save data to the clipboard at once, and open a window with a short summary that says whether the copy worked, or why it failed. The game goes on behind the window.

- Enter SHALL open a new issue on the game's GitHub page in the web browser, with the summary already filled in, and close the window.
- Esc SHALL close the window without opening anything.

If the web browser cannot be started, the system SHALL show the address of the empty issue form until the player presses Esc, so the player can open it by hand.

#### Scenario: Report a bug

- **WHEN** the player presses `!` and then Enter
- **THEN** a new issue with the summary filled in opens in the web browser, and the save data is in the clipboard, ready to paste

#### Scenario: Clipboard not available

- **WHEN** the system has no clipboard program
- **THEN** the window shows the error, and Enter still opens the issue with the summary

#### Scenario: No web browser

- **WHEN** the player presses Enter and the web browser cannot be started
- **THEN** the address of the issue form is shown until the player presses Esc

### Requirement: Content of a bug report

The bug report SHALL hold these two parts:

| Part | Content |
|---|---|
| Summary | Build date and commit; the hero's name, level, and Prestige Rank; zone, subzone, and whether a boss is being fought; the rarity of the item in each slot; fishing rank and fish caught; Haven rooms built; the highest enhancement level reached; the share of achievements unlocked; total kills; play time |
| Save data | The hero, the Haven, the Soulforge, and the achievements, as JSON |

Each block of save data SHALL be folded when it is pasted into the issue. The Deep, the Loom, Act 2, and the cloud settings with the GitHub token are not part of the report.

#### Scenario: Hero without a Haven

- **WHEN** a player who has not discovered the Haven builds a bug report
- **THEN** the summary says there is no Haven, and the rest of the report is complete

### Requirement: Nothing is sent without the player

The system SHALL NOT send a bug report or frame timings anywhere by itself. Cloud saves are separate: the player links them, and the time-vault capability owns what they send. The data in a bug report leaves the computer in two ways only:

- The summary is part of the address that opens when the player presses Enter, so GitHub receives it when the page loads. It includes the hero's name.
- The save data is sent when the player pastes it into the issue and submits it.

#### Scenario: Player cancels

- **WHEN** the player presses `!` and then Esc
- **THEN** nothing has left the computer, and the clipboard holds the save data

### Requirement: Open the bug page from the start screen

When the player presses `!` on the start screen, the system SHALL open an empty issue form in the web browser. No hero is loaded there, so the form SHALL hold no game data and the clipboard SHALL NOT change.

#### Scenario: Problem before a hero is loaded

- **WHEN** the player presses `!` on the start screen
- **THEN** an empty issue form opens in the web browser

### Requirement: Log frame timings on request

When the environment variable `QUEST_PERF_LOG` names a file, the system SHALL write to it how long each part of every frame takes, to find the cause of a slow screen. The file SHALL be replaced when the game starts. It begins with two lines that start with `#`: the build, and the column names. After that, each line SHALL hold three values separated by tabs: the milliseconds since the log began, the name of the part, and the microseconds it took.

| Screen | Parts |
|---|---|
| Main view | `update` (game progress and saving), `draw`, `wait` (waiting for a key or the next frame), `input` (handling a key) |
| Start screen | `splash_update`, `splash_list` (reading the heroes), `splash_draw`, `splash_wait` |

The log SHALL hold no save data. The screens for creating, renaming, and deleting a hero, and the Act 2 voyage, are not measured. When the variable is not set, or the file cannot be created, the system SHALL play as usual and write no log.

#### Scenario: Look for a slow screen

- **WHEN** the player starts the game with `QUEST_PERF_LOG=/tmp/quest-perf.log` and drawing one frame takes 40 milliseconds
- **THEN** that file has a `draw` line with a time of about 40,000 microseconds

#### Scenario: File cannot be created

- **WHEN** `QUEST_PERF_LOG` names a file in a folder that does not exist
- **THEN** the game starts and plays normally, and there is no log

### Requirement: Debug menu needs a debug run

A debug run is a run started with `quest --debug`. The system SHALL offer the debug menu only in a debug run, and SHALL NOT offer any way to turn a normal run into one. A debug run SHALL announce at the start that saves are disabled, and SHALL show a debug mark in the main view in place of the save status. The Time Vault SHALL NOT open in a debug run.

What happens to a hero in a debug run is not saved. The start screen of a debug run still changes files; the persistence capability owns what is written.

#### Scenario: Normal run

- **WHEN** the player presses the backtick key during a normal run
- **THEN** no menu opens

#### Scenario: Debug run

- **WHEN** the player presses the backtick key in the main view of a debug run
- **THEN** the debug menu opens

#### Scenario: Back to a normal run

- **WHEN** the debug menu raises a level 10 hero to level 500, and the player quits and starts a normal run
- **THEN** the hero is at level 10

### Requirement: What the debug menu can do

The backtick key SHALL open and close the debug menu in the main view, in the challenge menu, and during a challenge, but not while another window is open. Tab, Shift+Tab, Left, and Right SHALL change the category, Up and Down the option, Enter SHALL run the option, and Esc SHALL close the menu. The menu SHALL close after an option has run, except in the borders category, and the result SHALL be written to the combat log (no screen shows that log today, see `terminal-interface`).

| Category | What its options do |
|---|---|
| Challenges | Offer any one of the 14 challenges |
| World | Start a dungeon or a fishing session; discover the Haven or the Soulforge |
| Resources | Discover Stormglass; add 1,000 or 100,000 Stormglass; fill the Storm Sigil slots; make the next Chrono Surge overcharged |
| Items | Forge Stormbreaker or one of the three god items |
| The Deep | Discover it; add 10,000 Warband Marks; refresh missions or recruits; clear the current Layer; finish active missions; unlock Layer 3, 7, 12, 18, 25, or 30 |
| Zones | Travel to any zone from 1 to 30 |
| Character | Set the Prestige Rank or the level, up to 5,000; raise all attributes to their cap |
| Soulforge | Set the enhancement of every slot, from +0 to +10 |
| Loom | Discover it; set an archetype, a leftover of an earlier design that does nothing; unlock all Extractors; fill them; complete patterns or jump to one; build or clear shuttles; run it 10,000 times faster |
| Borders | Change the style of the borders on the screen |

#### Scenario: Travel to a zone

- **WHEN** the player chooses to travel to Zone 20 in the debug menu
- **THEN** the hero is in Zone 20, the menu closes, and the combat log shows the result

### Requirement: Give the terminal back on exit

When the player quits, the system SHALL leave the full screen view, return the terminal to its normal input mode, and print a short goodbye. This SHALL happen when the player quits from the start screen, and also when a crash or an error ends the game. The message of that crash or error SHALL then be printed to the terminal instead of the goodbye. The game-loop capability owns what progress is lost then.

#### Scenario: Quit from the start screen

- **WHEN** the player presses Esc on the start screen
- **THEN** the terminal shows what it showed before the game, and typed keys work as usual

#### Scenario: Game crashes

- **WHEN** the game crashes while a hero is fighting
- **THEN** the terminal shows what it showed before the game, followed by the message of the crash, and typed keys work as usual

### Requirement: Background failures do not end the game

The system SHALL run update checks and cloud transfers in the background. A crash in one of them SHALL NOT end the game: a crashed update check SHALL count as a failed check (see the self-update capability), and a crashed cloud transfer SHALL be shown as a cloud error (see the time-vault capability). The message of such a crash SHALL NOT be printed over the game.

#### Scenario: Cloud transfer crashes

- **WHEN** a cloud transfer crashes while a hero is fighting
- **THEN** the cloud status shows an error, and the fight goes on
