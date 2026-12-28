# Diagnostics

## Purpose

Quest provides a bug report, a local frame timing log and a debug menu. This capability describes what they collect, how players control what they share, and what happens to the terminal on exit.

## Requirements

### Requirement: Build a bug report during play

Pressing `!` in the main view SHALL copy the save data to the clipboard and show a summary, including whether the copy worked and any error. A clipboard command must accept the data and exit successfully. Play continues behind the report. Esc SHALL cancel. Enter SHALL close the report and open a GitHub issue form with the summary filled in. If the browser cannot start, the game SHALL show the address of the empty form until the player presses Esc.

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

The issue form SHALL contain a summary. The clipboard SHALL hold four separate JSON blocks for the hero, Haven, Soulforge and achievements, each folded when pasted into the issue. These include the hero's Vessel flags and account achievement counters. The report SHALL omit the Deep, Loom, voyage and colony files and the cloud settings, including the GitHub token.

#### Scenario: Data in the summary

- **WHEN** the player opens the bug report
- **THEN** the summary includes the build date and commit, hero name, level, Prestige Rank, zone, subzone, overworld boss status and rarity in each equipment slot
- **AND** it includes fishing rank and fish caught, Haven rooms built, highest enhancement reached, percentage of achievements unlocked, account kills and play time in hours and minutes

#### Scenario: Hero without a Haven

- **WHEN** a player who has not discovered the Haven builds a bug report
- **THEN** the summary says there is no Haven, and the rest of the report is complete

### Requirement: Let the player decide what to share

Quest SHALL keep the timing log local. It SHALL send no report on its own. Opening the issue form with Enter puts the summary, including the hero's name, in the address sent to GitHub. The player can add the save data by pasting it into the form before submitting. The [`time-vault`](../time-vault/spec.md) capability covers cloud transfers separately.

#### Scenario: Player cancels

- **WHEN** the player presses `!`, the copy succeeds and the player presses Esc
- **THEN** nothing has left the computer, and the clipboard holds the save data

### Requirement: Open the bug page from the start screen

When the player presses `!` on the start screen, the system SHALL open an empty issue form in the web browser. No hero is loaded there, so the form SHALL hold no game data and the clipboard SHALL NOT change.

#### Scenario: Problem before a hero is loaded

- **WHEN** the player presses `!` on the start screen
- **THEN** an empty issue form opens in the web browser

### Requirement: Log frame timings on request

With `QUEST_PERF_LOG` set to a writable path, Quest SHALL replace the file when timing starts. The first two lines begin with `#` and give the build and column names. Each subsequent line SHALL contain three tab-separated values, in order, giving milliseconds since the log started, the phase and its duration in microseconds. The log contains no save data. An unset variable or a failed open SHALL leave logging off without interrupting play.

#### Scenario: Timed phases

- **WHEN** a player opens the start screen and plays a hero
- **THEN** the log records these phases on the corresponding screens
- **AND** creation, rename, deletion and Act 2 voyage screens have no timing phases of their own

| Screen | Parts |
|---|---|
| Main view | `update` (game progress and saving), `draw`, `wait` (waiting for a key or the next frame), `input` (handling a key) |
| Start screen | `splash_update`, `splash_list` (reading the heroes), `splash_draw`, `splash_wait` |

#### Scenario: Look for a slow screen

- **WHEN** the player starts the game with `QUEST_PERF_LOG=/tmp/quest-perf.log` and drawing one frame takes 40 milliseconds
- **THEN** that file has a `draw` line with a time of about 40,000 microseconds

#### Scenario: File cannot be created

- **WHEN** `QUEST_PERF_LOG` names a file in a folder that does not exist
- **THEN** the game starts and plays normally, and there is no log

### Requirement: Enable the debug menu at startup

Only `quest --debug` SHALL enable the debug menu. A debug run announces at startup that saves are disabled, replaces the main view's save status with a debug mark and disables the Time Vault. The player cannot switch modes during a run. See [`persistence`](../persistence/spec.md) for what the start screen can still write.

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

In a debug run, the backtick key SHALL toggle the menu in the main view, challenge menu or active minigame when no other window is open. Tab or Right selects the next category, Shift+Tab or Left the previous one. Up and Down select an option. Enter SHALL run it and close the menu except in Borders. Esc SHALL close the menu without running an option.

#### Scenario: Options by category

- **WHEN** the player browses the debug menu
- **THEN** each category offers the actions below

| Category | What its options do |
|---|---|
| Challenges | Offer any one of the 14 challenges |
| World | Start a dungeon or a fishing session, or discover the Haven or the Soulforge |
| Resources | Discover Stormglass, add 1,000 or 100,000 Stormglass, unlock and fill every Storm Sigil slot, put an S+ sigil in the first slot or make the next Chrono Surge overcharged |
| Items | Forge Stormbreaker or one of the three god items |
| The Deep | Discover the Deep, add 10,000 Warband Marks, refresh missions or recruits, clear the current Layer, finish active missions or unlock Layer 3, 7, 12, 18, 25 or 30 |
| Zones | Travel to any zone from 1 to 30 |
| Character | Set rank or level to 1, 5, 25, 50, 100, 250, 500, 1,000, 2,500 or 5,000, or raise all attributes to their cap |
| Soulforge | Set the enhancement of every slot, from +0 to +10 |
| Loom | Discover the Loom, select a legacy archetype with no effect, unlock all Extractors, add 100 units to each buffer, complete or skip to a pattern, build a test Shuttle for Forged Light or Ember Echo, clear all Shuttles or toggle 10,000× speed |
| Borders | Change the style of the borders on the screen |

#### Scenario: Travel to a zone

- **WHEN** the player chooses to travel to Zone 20 in the debug menu
- **THEN** the hero is in Zone 20, and the menu closes

### Requirement: Give the terminal back on exit

When the game ends, Quest SHALL leave the full screen view and restore normal terminal input. A normal quit, including from the start screen, SHALL print a short goodbye. An error or crash that ends play SHALL print its message in place of the goodbye. See [`game-loop`](../game-loop/spec.md) for the progress retained.

#### Scenario: Quit from the start screen

- **WHEN** the player presses Esc on the start screen
- **THEN** the terminal shows what it showed before the game, and typed keys work as usual

#### Scenario: Game crashes

- **WHEN** the game crashes while a hero is fighting
- **THEN** the terminal shows what it showed before the game, followed by the message of the crash, and typed keys work as usual

### Requirement: Background failures do not end the game

An update check or cloud transfer that crashes in the background SHALL leave the game running and the terminal display intact. Quest SHALL report the failed check as described in [`self-update`](../self-update/spec.md) or show a cloud error as described in [`time-vault`](../time-vault/spec.md).

#### Scenario: Cloud transfer crashes

- **WHEN** a cloud transfer crashes while a hero is fighting
- **THEN** the cloud status shows an error, and the fight goes on
