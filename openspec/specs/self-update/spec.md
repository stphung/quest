# Self-Update Specification

## Purpose

Quest tells the player when a newer version exists, and installs it only when the player asks for it with `quest update`. This capability owns the install script, how a version is named, the command-line options, how the game compares itself with the latest release, what the player sees from that check, and how an update is installed. The game-loop capability owns how often the check repeats during play.

## Requirements

### Requirement: Install the game with one command

The system SHALL provide an install script for Linux (64-bit Intel/AMD) and macOS (Intel and Apple Silicon). The script SHALL download the latest release for the player's system and put the program `quest` in `~/.local/bin`, or in the folder named by `QUEST_INSTALL_DIR` when that is set. When that folder is not on the player's `PATH`, the script SHALL print the line that adds it. On any other system, or without `curl` or `wget`, it SHALL stop with an error and install nothing.

#### Scenario: Install to the default folder

- **WHEN** the player runs the script on a Mac and `~/.local/bin` is not on the `PATH`
- **THEN** `quest` is installed in `~/.local/bin`, and the script prints the line that adds the folder to the `PATH`

### Requirement: Builds are named by date and commit

The system SHALL name every version by its build date and the first seven characters of its commit, the identifier of the exact source code it was built from. The project has no version numbers. `quest --version` and `quest -v` SHALL print both and exit. A part that was not known when the program was built SHALL read `unknown`.

#### Scenario: Ask for the version

- **WHEN** the player runs `quest --version`
- **THEN** the build date and the commit are printed, and the game does not start

### Requirement: Command-line options

The system SHALL act on the first word after `quest` and ignore any further words:

| Command | Effect |
|---|---|
| `quest` | Start the game |
| `quest update` | Check for an update and offer to install it |
| `quest --version`, `quest -v` | Print the version |
| `quest --help`, `quest -h` | List the commands |
| `quest --debug` | Start a debug run (see the diagnostics capability) |

Any other word SHALL print an error that names it, and exit with status 1 without starting the game. `quest update` SHALL exit with status 0 when it installed an update, when there was none, and when the player declined, and with status 1 when it failed.

#### Scenario: Unknown command

- **WHEN** the player runs `quest upgrade`
- **THEN** an error names `upgrade` and points to `quest --help`, the exit status is 1, and the game does not start

### Requirement: Compare the build with the latest release

The system SHALL compare its own build with the latest release of the game on GitHub. The check needs no account and sends no game data. The result SHALL be one of these:

| Situation | Result |
|---|---|
| The first seven characters of the commits are the same | Up to date |
| The commits differ and the build date is later than the release date | Up to date: the build is newer than the release |
| The commits differ and the build date is the same or earlier | An update is available |
| The release cannot be read, or its tag does not name a commit | The check failed |

Only the dates are compared, not the times. A build that does not know its date counts as newer than any release.

#### Scenario: Two versions from one day

- **WHEN** the build and the latest release have the same date and different commits
- **THEN** an update is available

#### Scenario: Build is newer than the release

- **WHEN** the player runs a build made one day after the latest release
- **THEN** the build counts as up to date and the older release is not offered

#### Scenario: No connection

- **WHEN** GitHub cannot be reached
- **THEN** the check has failed, and neither an update nor "up to date" is reported

### Requirement: List what changed

When an update is available, the system SHALL load the changes between the player's build and the release and list them newest first, one line per change. If the list cannot be loaded, the update SHALL still be offered, without the list.

#### Scenario: Changes cannot be loaded

- **WHEN** an update is available and GitHub does not know the player's commit
- **THEN** `quest update` still offers the update and shows no list of changes

### Requirement: Show the result on the start screen

The start screen SHALL open without waiting for the update check, which runs in the background from the moment the game starts. The start screen SHALL show:

- while the check runs, that it is running;
- when an update is available, its date and commit, the five newest changes with their age, whether there are more, and that `quest update` installs it;
- when the build is up to date, that it is the latest version;
- when the check failed, the reason, cut to 60 characters.

It SHALL also show the version that is installed and, unless the check failed, up to six of the latest changes in it.

The result SHALL stay on the start screen until the game ends, also when the player comes back to it from a hero.

#### Scenario: Update without its list of changes

- **WHEN** an update is available and its list of changes could not be loaded
- **THEN** the start screen shows the date and commit of the update and that `quest update` installs it, and no list of changes

#### Scenario: Update available

- **WHEN** the check finds a release with eight new changes
- **THEN** the start screen shows its date and commit, the five newest changes, that there are more, and how to install it

#### Scenario: Back from a hero

- **WHEN** the check finds an update, and the player plays a hero and comes back to the start screen
- **THEN** the start screen still shows the update

#### Scenario: Check fails

- **WHEN** the check fails
- **THEN** the start screen shows the reason, and every hero can still be played

### Requirement: Show the result during play

The system SHALL also check during play; the game-loop capability owns when. At the two largest window sizes (see the terminal-interface capability), the bottom of the main view SHALL show the commit of the running build and, where the window has room for it (see the gap in terminal-interface), one of these: that a check is running, that the build is the latest, or the commit of the update that is available. After a failed check it SHALL show nothing about updates. A check SHALL NOT pause the game or open a window.

#### Scenario: Update appears during play

- **WHEN** a new version is released while a hero is fighting and the next check finds it
- **THEN** the bottom of the main view shows the commit of the new version, and the fight goes on

#### Scenario: Check fails during play

- **WHEN** a check during play fails
- **THEN** the bottom of the main view shows nothing about updates, and the check is repeated later

### Requirement: Install only when the player asks

The system SHALL NOT download or install anything until the player runs `quest update` and accepts. The command SHALL show the player's version, the new version, and up to 15 changes with the number of further ones, and SHALL then ask whether to install. `n` or `no`, in upper or lower case, SHALL decline. Any other answer, including Enter alone, SHALL accept. When there is no update, the command SHALL say so and stop. When the check fails, it SHALL say why and stop.

#### Scenario: Player declines

- **WHEN** the player answers `n`
- **THEN** nothing is backed up, downloaded, or replaced

#### Scenario: Player presses Enter

- **WHEN** the player presses Enter without typing an answer
- **THEN** the update is installed

### Requirement: Back up the saves first

After the player accepts, and before anything is downloaded, the system SHALL copy every `.json` file directly in the save folder to `backups/YYYY-MM-DD_HHMMSS` in the save folder, named after the local date and time. This covers the heroes, the progress they share, and the cloud settings, which hold the GitHub token. Files in subfolders, such as the Time Vault's history, are not copied. With no such file, this step SHALL be skipped. If the copy fails, the update SHALL stop there.

The system SHALL NOT remove old backups or load them by itself. Backups are part of the save history (see the time-vault capability), but loading other saves from it SHALL NOT remove a backup from the save folder either. To go back, the player copies the files back by hand.

#### Scenario: Older snapshot restored

- **WHEN** the player restores a snapshot that is older than a backup
- **THEN** the backup is still in the save folder

#### Scenario: Saves are backed up

- **WHEN** the player accepts an update on December 24, 2026 at 18:30:45 and has two heroes and a Haven
- **THEN** both hero files and `haven.json` are copied to `backups/2026-12-24_183045` before the download starts

#### Scenario: Backup fails

- **WHEN** the disk is full and the copy fails
- **THEN** the command shows the error, nothing is downloaded, and the installed program is unchanged

### Requirement: Download the file for the platform

The system SHALL download the release file made for the player's system:

| System | File |
|---|---|
| Linux, 64-bit Intel/AMD | `quest-x86_64-unknown-linux-gnu.tar.gz` |
| macOS, Intel | `quest-x86_64-apple-darwin.tar.gz` |
| macOS, Apple Silicon | `quest-aarch64-apple-darwin.tar.gz` |
| Windows, 64-bit Intel/AMD | `quest-x86_64-pc-windows-msvc.zip` |

When the release has no file for the player's system, the command SHALL say so and stop before it asks to install. Releases are made for Linux and macOS only, so on Windows the command can report an update but not install one.

The file is stored and unpacked in a folder named `quest-update` in the system's temporary folder, which SHALL be removed after a successful update. The download is not compared with a checksum.

#### Scenario: Apple Silicon Mac

- **WHEN** the player accepts an update on a Mac with Apple Silicon
- **THEN** `quest-aarch64-apple-darwin.tar.gz` is downloaded

#### Scenario: Windows

- **WHEN** the player runs `quest update` on Windows and a newer release exists
- **THEN** the command says there is no download for the platform, does not ask to install, and exits with status 1

### Requirement: Replace the program file

The system SHALL put the new program in place of the one that is running the command, in the same folder and with the same name, and SHALL allow it to be run. On Linux and macOS, the old program SHALL be renamed to `quest.old`, the new one copied to its place, and `quest.old` removed. If the old program cannot be renamed, the new one SHALL be copied over it. On macOS, the new program SHALL also be signed on the player's computer, because macOS can refuse to run it otherwise; a signing error SHALL NOT stop the update.

A game that is already running continues with the old version. The player starts `quest` again to use the new one.

#### Scenario: Update succeeds

- **WHEN** the new program is in place
- **THEN** the command says the update is complete, and the next `quest` runs the new version

#### Scenario: No signing tool

- **WHEN** the signing tool cannot be started on a Mac
- **THEN** the update still finishes

### Requirement: Failure part way

When a step before the replacement fails, the system SHALL stop, show the reason, exit with status 1, and leave the installed program and the saves unchanged. The backup and any temporary files stay, and the next attempt starts again from the check. When the replacement itself fails, the system SHALL put the old program back, show the reason, and exit with status 1. When the old program cannot be put back either, the error SHALL say where it is and where it belongs.

#### Scenario: Download is interrupted

- **WHEN** the connection drops during the download
- **THEN** the command shows the error and exits with status 1, and `quest` still starts the old version

#### Scenario: Disk is full during the replacement

- **WHEN** the new program cannot be copied because the disk is full
- **THEN** the command shows the error and exits with status 1, and `quest` still starts the old version
