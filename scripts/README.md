# Scripts

These run with Rust and what a machine usually has. None of them installs a
tool on the machine.

| Script | What it does | Needs |
|--------|--------------|-------|
| `ci-checks.sh` | The PR checks (`make check`, and the pre-commit hook). Skips a check whose tool is missing and lists it at the end | Rust. Optional: rustfmt, clippy, cargo-audit, cargo-llvm-cov, Python 3 |
| `coverage-check.sh` | The coverage minimums, for game logic and for input and saving. The only copy of those settings | cargo-llvm-cov |
| `drive.py` | Plays the real game: presses keys, checks the screen and the links it opens, takes screenshots. Never touches real saves, the browser or the clipboard | Python 3. PNGs need Chrome or Chromium |
| `screenshot.sh` | Turns a captured screen into a PNG | Python 3, Chrome or Chromium. tmux only to capture a tmux pane |
| `record.sh` | Records a tmux pane as a video | tmux, ffmpeg, Python 3, Chromium |
| `ansi2html.py` | Converts a captured screen to HTML, for the two above | Python 3 |
| `audit-eval-log.sh`, `audit-eval-check.sh` | Record the runs of an audit skill, and say when the `meta-audit` skill is due. Each has a `.test.sh` | jq |
| `fmt-hook.sh` | Formats the code after an edit by a coding agent (set in `.claude/settings.json` and `.codex/config.toml`) | rustfmt |
| `hooks/pre-commit` | Runs `ci-checks.sh` before a commit. `make setup` turns it on | Rust |

`make check-full` runs every check in `ci-checks.sh` with its own copies of the
tools, kept in `target/check-tools`. It needs rustup.

## Checks by change

Run matching rows from the repository root, then `make check`. The progression check is `cargo run --release --bin simulator -- --check-progression`. Use `balance-sim` for wider balance questions.

| Change | Targeted checks |
| --- | --- |
| Rendering, overlays | `cargo test snapshot` and, for full-screen overlays, `cargo test overlay_snapshot`. [Review snapshots](../src/ui/AGENTS.md) and capture visual changes with `drive-game`. |
| Combat, zones, XP or balance | `cargo test` and the progression check |
| Tick loop | `cargo test --test game_tick_tests` and the progression check |
| Deep | `cargo test --test deep_tests` and `cargo run --bin deep_simulator -- --hours 24 --seed 1 --strategy balanced` |
| Loom | `cargo test --test loom_tests`, `cargo test overlay_snapshot` and the progression check |
| Gear or drops | `cargo test --test item_tests` and `cargo test snapshot` |
| GameState, serialization or saves | `cargo test --test save_compat_tests --test character_tests`. Fix old saves with defaults, aliases or migration. Account files that fail to load can silently reset. |
| Minigames | Affected unit tests and `cargo test snapshot_all_minigames`. Follow `add-challenge` for a new game. |
| Vessel or Voyage | Run the [Vessel checks](#vessel-checks) below. |
| Keyboard input | Extend [replay tests](../src/input/replay_tests.rs) and run `cargo test input::replay_tests`. Assert the returned result for consequential actions. |
| Haven, fishing, Stormglass, enhancement or achievements | `cargo test --test <name>_tests` with `haven`, `fishing`, `stormglass`, `enhancement` or `achievement` |
| Dungeons, Ascension, Power Cores or god items | `cargo test --test misc_tests` |
| Fixtures or UI clock | Full `cargo test`. Fix time, RNG or ordering leaks before accepting snapshots. |
| Dependencies | `cargo audit --deny yanked`. Use `dependency-audit` for deeper review. |
| Documentation or wiki | Use `doc-audit` or `wiki-audit` for stale guidance and broken links. |

Read every snapshot diff before accepting it. Never accept nondeterministic output. For isolated play use `QUEST_DIR` and [drive-game](../.agents/skills/drive-game/SKILL.md). The fixture generator and snapshots share [scenario builders](../src/fixtures.rs).

For balance work, check [simulator assumptions](../openspec/specs/balance-verification/spec.md) and [scenarios](../src/bin/simulator/scenarios.rs). A strategy can grant unlocks that real players must earn. Use the actual game to confirm player behavior.

### Vessel checks

```bash
cargo test --test vessel_launch_gate_test --test voyage_tests --test underway_tests \
  --test souls_tests --test letters_tests --test price_tests --test arrival_tests \
  --test ferryman_tests --test ferry_pages_tests --test act2_flag_on_tests
QUEST_ACT2=1 cargo test flag_on
cargo test overlay_snapshot
cargo run --bin voyage_simulator
```

## Agent tools

Ask for a skill in plain language or use `$name` in Codex and `/name` in Claude Code. See [shared skills](../.agents/skills/) and the [OpenSpec workflow](../openspec/README.md#working-from-specs).

- **Gameplay** — `add-challenge`, `balance-sim`, `drive-game`.
- **Design and maintenance** — `write-dossier`, `audit`, `perf-audit`, `test-audit`, `doc-audit`, `wiki-audit`, `dependency-audit` and `meta-audit`. The wiki is a separate repository.
- **Workspace and delivery** — `clean-workspace` can delete uncommitted work. The `ship` skill follows a PR through merge and reports release status separately.

Keep instructions in `AGENTS.md`. Avoid root `CLAUDE.md` and `CLAUDE.local.md` so both clients read the same guidance. For each shared skill, link `.claude/skills/<name>` to `../../.agents/skills/<name>`. Keep hooks in this directory and wire both `.claude/settings.json` and `.codex/config.toml`. Regenerate OpenSpec skills with the pinned CLI. Never hand-edit them.

Where skills call for read-only subagents, use Explore in Claude Code or explorer in Codex. Batch work to fit available slots or do it sequentially if none are available.

### Audit permissions

When the user asks for `audit` or an individual audit by name, ship that audit’s permitted fixes and run logs. This covers the full audit’s component runs and the meta-audit they trigger. Respect review-only requests, each skill’s review requirements and the wiki’s separate publishing process. Exclude unrelated changes.

Use `ship` for other work only on explicit request. Ordinary edits, generic verification and consulting an audit checklist confer no publishing permission. Report findings without publishing fixes or logs in those cases.

## CI and releases

Update [local checks](ci-checks.sh) and [CI](../.github/workflows/ci.yml) together. PRs require format, Clippy, tests including Act 2, progression and voyage simulation, dependency audit and coverage through `ci-pass`. Keep coverage thresholds in [one script](coverage-check.sh). Raise binary coverage requirements as coverage improves. List missing tools and skips instead of silently installing tools on the host.

Pin Actions to full commit hashes with versions in comments. Only release and Dependabot auto-merge jobs write to the repo. The monthly grouped Dependabot PR merges when green and waits for the next ordinary merge to release.

Ordinary pushes to main start [CI](../.github/workflows/ci.yml) and [Release](../.github/workflows/release.yml) independently. Allow automatic publication without separate approval. Always attempt Linux and both macOS architectures. Publish them together only when every build succeeds. A delayed or failed Mac build holds the release while checks finish independently. Fix main check failures in a new PR.
