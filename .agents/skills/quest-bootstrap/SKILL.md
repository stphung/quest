---
name: quest-bootstrap
description: Set up or repair a standalone Rust Quest checkout, build the game and verify an isolated terminal session.
---

# Bootstrap Quest

Use a standalone checkout of [Quest](https://github.com/stphung/quest). If missing, install Git and run `git clone https://github.com/stphung/quest.git` from a parent directory with a free destination. Leave the Unreal project's pinned `QuestCore` alone. For the editor, follow [Quest Unreal setup](https://github.com/stphung/quest-unreal/blob/main/.agents/skills/quest-bootstrap/SKILL.md).

## Prepare the checkout

1. Work from the directory containing `Cargo.toml`. Read [AGENTS.md](../../../AGENTS.md). Check `git status -sb`, `git worktree list` and `git config --get core.hooksPath`. Preserve existing edits and investigate any custom hooks before setup changes them.
2. Reuse installed tools. Install missing Git, Make, a native linker and Python 3. For native dependency builds, install CMake if needed. On macOS use `xcode-select --install` for command line tools. On Ubuntu use `sudo apt-get install git build-essential cmake python3`. On Windows use Ubuntu in WSL for the Unix terminal driver.
3. Install [rustup](https://rustup.rs/) if missing. Run `rustup toolchain install stable --profile minimal -c rustfmt -c clippy` if the compiler or components are missing. Check `rustup show` and `cargo --version` from the worktree.
4. Follow [OpenSpec setup](../../../openspec/README.md#working-from-specs) for Node and npm or the standalone CLI. `make setup` configures shared Git hooks and can install or upgrade OpenSpec globally. For an optional worktree-local npm install, use the Makefile's `OPENSPEC_VERSION` and add its bin directory to this shell's PATH before setup.

```bash
version=$(awk '/^OPENSPEC_VERSION :=/ {print $3}' Makefile)
npm install --prefix target/tools --engine-strict "@fission-ai/openspec@$version"
export PATH="$PWD/target/tools/node_modules/.bin:$PATH"
```

## Build and test

Run from the root. Setup can succeed while the CLI is missing. Check for `scripts/hooks` and compare the reported OpenSpec version with the [Makefile](../../../Makefile).

```bash
make setup
git config --get core.hooksPath
openspec --version
cargo check --all-targets
cargo build
```

For an isolated smoke test, use a fresh save directory. Stop if creation fails. Never point the fixture generator at personal saves.

```bash
(
  set -e
  FX=$(mktemp -d)
  QUEST_DIR="$FX" ./target/debug/mkstate midgame --name Hero
  python3 scripts/drive.py --saves "$FX" --size 160x45 ./target/debug/quest -- wait:Hero key:Enter sleep:1 key:Enter key:g "wait:Stormglass Exchange"
)
```

For interactive testing use `FX=$(mktemp -d) && QUEST_DIR="$FX" cargo run`. See [drive-game](../drive-game/SKILL.md) for screenshots. Run [targeted checks](../../../scripts/README.md#checks-by-change), then `make check`. Report revision, platform, build, live session, skips and blockers separately. `make check-full` keeps extra tools under `target/`. Setup does not authorize shipping.
