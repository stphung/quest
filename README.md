# quest

[![CI](https://github.com/stphung/quest/actions/workflows/ci.yml/badge.svg)](https://github.com/stphung/quest/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS-blue.svg)](https://github.com/stphung/quest/releases/latest)

A terminal-based idle RPG written in Rust. Watch your hero grow stronger automatically as they battle through 50 zones, explore procedural dungeons, fish for legendary catches, and dive into layered endgame systems — prestige, Ascension, the Deep, and the Loom of Worlds.

> **Why "quest"?** Because that's exactly what it is. Simple, memorable, and to the point.

## Quick Start

**Install and play with one command (macOS / Linux):**

```bash
curl -sSf https://raw.githubusercontent.com/stphung/quest/main/install.sh | sh
```

The installer downloads the latest release for your platform, installs to `~/.local/bin/quest`, and tells you how to add it to your `PATH` if needed. Then run `quest` to start your adventure. Your saves are kept in `~/.quest/`.

Quest now saves locally. If you used Time Vault, make sure the latest files you want are on this computer before upgrading. Quest leaves existing Git history and GitHub repositories alone. It no longer syncs them. Revoke any GitHub token you used only for Quest and keep old `.cloud.json` files and backups private.

### Updating

```bash
quest update
```

This shows what is new and asks first. Then it backs up your saves and installs the latest release.

### Manual Download

Grab a binary for your platform from the [releases page](https://github.com/stphung/quest/releases/latest).

**Supported platforms:**
- Linux (x86_64)
- macOS (Intel x86_64 and Apple Silicon ARM64)

### Building from Source

**Prerequisites:** the latest stable Rust and a C compiler.

```bash
git clone https://github.com/stphung/quest.git
cd quest
cargo run --release
```

## Playing the Game

Quest plays itself — your hero fights, levels, and loots automatically. You steer the meta: when to prestige, which endgame systems to invest in, and which challenges to accept. While the game is closed, your hero keeps gaining XP at a quarter of the normal rate, for up to seven days.

Controls are shown in-game, and pressing **W** opens the [wiki](https://github.com/stphung/quest/wiki) in your browser.

**For the full picture — zones, attributes, prestige, dungeons, fishing, items, Haven, Ascension, the Deep, the Loom, and every other system — see the [Quest Wiki](https://github.com/stphung/quest/wiki).**

### Reporting lag

If the game feels slow to respond, capture a timing log and attach it to your bug report:

```bash
QUEST_PERF_LOG=/tmp/quest-perf.log quest
```

Play until the lag happens, quit, and attach the file. It records how long each frame spent updating, drawing, waiting for input, and handling keys — no save data.

## Development

Contributions welcome. The wiki covers gameplay; this section and [AGENTS.md](AGENTS.md) cover the code.

### Setup

For dependencies and a disposable game session, follow [quest-bootstrap](.agents/skills/quest-bootstrap/SKILL.md) or invoke `$quest-bootstrap` in Codex or `/quest-bootstrap` in Claude Code.

```bash
make setup             # Configure Git hooks and set up the pinned OpenSpec CLI
cargo build            # Build
cargo run              # Run the game
```

See the [OpenSpec workflow](openspec/README.md#working-from-specs) for installation options and the project skills.

### Build & Test

```bash
make check             # Run the PR checks this machine has the tools for, and list any skipped
make check-full        # Run every PR check; installs nothing outside target/
make fmt               # Auto-fix formatting
```

Run `make check` before pushing — it mirrors the PR checks. See [checks by change](scripts/README.md#checks-by-change) for the targeted verification steps that match what you touched (snapshot tests, simulators, save-compat tests, and more).

### Project Structure

```
src/
├── main.rs            # Entry point, game loop
├── input/             # Keyboard input routing
├── core/              # Game state, tick engine, constants
├── character/         # Attributes, prestige, save system
├── combat/            # Enemy generation, combat logic
├── zones/             # Zone data and progression (base, Fracture, Loom)
├── dungeon/           # Procedural dungeon system
├── fishing/           # Fishing minigame
├── items/             # Equipment and drop system
├── enhancement/       # Soulforge equipment enhancement
├── ascension/         # Combat power multiplier system
├── deep/              # Mercenary expedition system
├── loom/              # Resource production chains
├── stormglass/        # Currency and Storm Sigils
├── power_cores/       # Passive PR generation
├── god_items/         # Norse mythology endgame items
├── vessel/            # The signal, the Vessel screen and the departure that ends Act I
├── challenges/        # Challenge minigames
├── haven/             # Account-level base building
├── achievements/      # Achievement tracking system
├── main_helpers/      # Orchestration between main.rs and domain modules
├── utils/             # Build info, updater, debug menu, bug reports
├── bin/               # Simulator and fixture-generator binaries
└── ui/                # Terminal UI components
```

Larger modules have their own `AGENTS.md` with implementation patterns and extension guides. Start with the [shared development rules](AGENTS.md).

### Tech Stack

Built with [Ratatui](https://github.com/ratatui/ratatui) and [Crossterm](https://github.com/crossterm-rs/crossterm) for the terminal UI, a 100ms game tick (10 ticks/sec), and JSON save files.

## License

Open source under the MIT License.
