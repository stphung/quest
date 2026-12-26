# Self-update

## Purpose

Quest checks for new releases in the background. This capability covers installation, command-line options, version comparison, the notices players see and how `quest update` protects the existing installation and saves. See [`game-loop`](../game-loop/spec.md) for the interval between checks.

## Requirements

### Requirement: Install the game with one command

The install script SHALL support Linux on x86-64 and macOS on Intel and Apple Silicon. It downloads the latest release with `curl` or, if unavailable, `wget`. It SHALL install `quest` in `QUEST_INSTALL_DIR`, defaulting to `~/.local/bin` when unset or empty. If the directory is missing from `PATH`, the script SHALL print how to add it. An unsupported system or the absence of both download tools SHALL stop installation with an error.

#### Scenario: Install to the default folder

- **WHEN** the player runs the script on a Mac and `~/.local/bin` is not on the `PATH`
- **THEN** `quest` is installed in `~/.local/bin`, and the script prints the line that adds the folder to the `PATH`

### Requirement: Builds are named by date and commit

Quest SHALL identify a build by its date and the first seven characters of its commit. A missing part reads `unknown`. Both `quest --version` and `quest -v` SHALL print `quest <date> (<commit>)` and exit. A local build after a commit or branch switch SHALL use the new commit, including in a linked worktree.

#### Scenario: Ask for the version

- **WHEN** the player runs `quest --version`
- **THEN** the build date and the commit are printed, and the game does not start

#### Scenario: Local build after a commit

- **WHEN** a developer commits in a worktree and rebuilds Quest there
- **THEN** the version shows the new commit even if the branch name stayed the same

### Requirement: Command-line options

Quest SHALL act on the first argument only. An unknown argument SHALL print an error naming it and pointing to `quest --help`, then exit with status 1. The update command exits with status 0 for an installation, a declined update or an up-to-date build, and 1 for failure.

#### Scenario: Recognized commands

- **WHEN** the player starts Quest with one of these commands
- **THEN** Quest performs the corresponding action and ignores any extra arguments

| Command | Effect |
|---|---|
| `quest` | Start the game |
| `quest update` | Check for an update and offer to install it |
| `quest --version`, `quest -v` | Print the version |
| `quest --help`, `quest -h` | List the commands |
| `quest --debug` | Start a debug run (see the [`diagnostics`](../diagnostics/spec.md) capability) |

#### Scenario: Unknown command

- **WHEN** the player runs `quest upgrade`
- **THEN** an error names `upgrade` and points to `quest --help`, the exit status is 1, and the game does not start

#### Scenario: Extra argument

- **WHEN** the player runs `quest --version --debug`
- **THEN** Quest prints its version and exits without starting a debug run

### Requirement: Compare the build with the latest release

Quest SHALL compare its build with GitHub's latest release without requiring an account or sending game data. The release tag must start with `build-`. A failed request or missing prefix fails the check. Matching seven-character commits count as up to date. For different commits, Quest SHALL offer the release unless the installed date is later. Only calendar dates count. The literal `unknown` sorts after every release date.

#### Scenario: Same commit rebuilt later

- **WHEN** the release and the installed build have the same first seven commit characters but different dates
- **THEN** the check reports that the game is up to date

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

The start screen SHALL open while the background check runs and retain its result on return from a hero. It SHALL show the installed version, the check in progress, then either the available release, confirmation that Quest is current or the first 60 characters of the first error line. A successful check includes up to six installed changes. If that history cannot be loaded, the installed commit stands in for it.

#### Scenario: Update without its list of changes

- **WHEN** an update is available and its list of changes could not be loaded
- **THEN** the start screen shows the date and commit of the update and that `quest update` installs it, and no list of changes

#### Scenario: Update available

- **WHEN** the check finds a release with eight new changes
- **THEN** the start screen shows its date and commit, the five newest changes with their ages when available, that there are more, and how to install it

#### Scenario: Back from a hero

- **WHEN** the check finds an update, and the player plays a hero and comes back to the start screen
- **THEN** the start screen still shows the update

#### Scenario: Check fails

- **WHEN** the check fails
- **THEN** the start screen shows the reason, and every hero can still be played

### Requirement: Show the result during play

During play, checks SHALL run without pausing or opening a window (see [`game-loop`](../game-loop/spec.md)). Every layout SHALL signal an available update at the bottom of the main view, with its commit when space permits. Large and extra large layouts also show the installed commit and a running check or up-to-date status when space permits. A failed check SHALL leave the update status blank.

#### Scenario: Update appears during play

- **WHEN** a new version is released while a hero is fighting and the next check finds it
- **THEN** the bottom of the main view says that there is an update, and the fight goes on

#### Scenario: Check fails during play

- **WHEN** a check during play fails
- **THEN** the bottom of the main view shows nothing about updates, and the check is repeated later

### Requirement: Install only when the player asks

Only `quest update` SHALL offer to install a release. It shows both versions, up to 15 changes and the number remaining. At the prompt, `n` and `no` decline, ignoring case and surrounding spaces. Every other response, including Enter alone, accepts. Quest SHALL wait for acceptance before copying saves or downloading the program. If the build is current or the check fails, it SHALL explain why and stop.

#### Scenario: Player declines

- **WHEN** the player answers `n`
- **THEN** nothing is backed up, downloaded, or replaced

#### Scenario: Player presses Enter

- **WHEN** the player presses Enter without typing an answer
- **THEN** the update is installed

### Requirement: Back up the saves first

On acceptance Quest SHALL show the backup directory, download URL and destination, extraction directory and program to replace. Before downloading it SHALL copy all top-level `.json` files, including cloud settings and any Act 2 saves, into `backups/YYYY-MM-DD_HHMMSS` in the save directory, using local time. It skips subfolders and skips the backup if there are no files to copy. A copy error SHALL stop the update.

#### Scenario: An isolated save folder

- **WHEN** the player accepts with `QUEST_DIR=/tmp/quest-test`
- **THEN** the plan names `/tmp/quest-test/backups` and the backup uses that folder

#### Scenario: Saves are backed up

- **WHEN** the player accepts an update on December 24, 2026 at 18:30:45 and has two heroes and a Haven
- **THEN** both hero files and `haven.json` are copied to `backups/2026-12-24_183045` before the download starts

#### Scenario: Backup fails

- **WHEN** the disk is full and the copy fails
- **THEN** the command shows the error, nothing is downloaded, and the installed program is unchanged

### Requirement: Keep backups for manual recovery

The updater SHALL leave backups in place for the player to copy back manually. Quest SHALL neither load them automatically nor remove them when restoring other saves. See [`time-vault`](../time-vault/spec.md) for how snapshots handle new backups and copies of the cloud settings, which contain the GitHub token.

#### Scenario: Older snapshot restored

- **WHEN** the player restores a snapshot that is older than a backup
- **THEN** the backup is still in the save folder

### Requirement: Download the file for the platform

Quest SHALL select a release file for the current platform before asking to install. A missing file SHALL stop the update with an error. Releases currently cover Linux and macOS. Quest can identify a Windows download but none is published. The updater SHALL download and unpack the file in `quest-update` under the system temporary directory, without comparing a checksum, and attempt to remove that folder after success.

#### Scenario: Select a release asset

- **WHEN** an update is available
- **THEN** Quest looks for the file matching the running system

| System | File |
|---|---|
| Linux, 64-bit Intel/AMD | `quest-x86_64-unknown-linux-gnu.tar.gz` |
| macOS, Intel | `quest-x86_64-apple-darwin.tar.gz` |
| macOS, Apple Silicon | `quest-aarch64-apple-darwin.tar.gz` |
| Windows, 64-bit Intel/AMD | `quest-x86_64-pc-windows-msvc.zip` |

#### Scenario: Apple Silicon Mac

- **WHEN** the player accepts an update on a Mac with Apple Silicon
- **THEN** `quest-aarch64-apple-darwin.tar.gz` is downloaded

#### Scenario: Windows

- **WHEN** the player runs `quest update` on Windows and a newer release exists
- **THEN** the command says there is no download for the platform, does not ask to install, and exits with status 1

### Requirement: Replace the program file

Quest SHALL replace the running program at its existing path. On Linux and macOS it moves the old program to `quest.old`, copies the new one into place with executable permissions, then removes the old copy. If the rename fails, it SHALL first back up the program beside the download before overwriting it. A failed local signing attempt on macOS SHALL leave the update installed. Already running games keep their old version until restarted.

#### Scenario: Update succeeds

- **WHEN** the new program is in place
- **THEN** the command says the update is complete, and the next `quest` runs the new version

#### Scenario: No signing tool

- **WHEN** the signing tool cannot be started on a Mac
- **THEN** the update still finishes

### Requirement: Recover from an interrupted update

A failure before replacement SHALL leave the program and saves untouched. Backups and temporary files remain. If replacement fails, Quest SHALL try to restore the old program and, if that also fails, name its location and where to put it. In each case Quest SHALL report the error, exit with status 1 and start with a fresh check on the next attempt.

#### Scenario: Download is interrupted

- **WHEN** the connection drops during the download
- **THEN** the command shows the error and exits with status 1, and `quest` still starts the old version

#### Scenario: Disk is full during the replacement

- **WHEN** the new program cannot be copied because the disk is full
- **THEN** the command shows the error and exits with status 1, and `quest` still starts the old version
