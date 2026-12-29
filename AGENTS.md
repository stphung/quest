# Quest - Terminal-Based Idle RPG

A terminal-based idle RPG written in Rust. Your hero automatically battles through 50 zones, gains XP, levels up, explores dungeons, fishes, and prestiges into layered endgame systems (Haven, Soulforge, the Deep, the Loom, Ascension — and a dark-shipped Act 2).

## Build & Run

```bash
make setup             # First time: configure git hooks, install the OpenSpec CLI
cargo build            # Build
cargo run              # Run the game
make check             # Run the CI checks this machine has the tools for
make check-full        # Run every CI check; installs nothing outside target/
make fmt               # Auto-fix formatting
```

## Spec-Driven Development (OpenSpec)

Development is **spec-driven** via [OpenSpec](https://github.com/Fission-AI/OpenSpec). `openspec/specs/` says *what the game does now*, one spec per capability — see [openspec/README.md](openspec/README.md) for the list and the rules for writing them.

**Start non-trivial work from the affected capability specs.** Use the OpenSpec skills by name, with `$` in Codex or `/` in Claude Code.

1. `openspec-propose` creates a proposal, design, tasks and delta specs under `openspec/changes/`. Use `openspec-explore` for read-only investigation first, or `openspec-update-change` to revise an existing plan.
2. `openspec-apply-change` implements the tasks. Verify with the targeted commands in "How to Verify Your Change" below and finish with `make check`.
3. `openspec-archive-change` folds the delta specs into `openspec/specs/` and archives the change. Use `openspec-sync-specs` to sync while keeping the change open.

Requirements carry exact balance numbers. Keep them in sync with "Key Constants" below. When a spec and the code disagree, find out which was intended and fix the other. For a bug that stays for now, add a `Known gap:` paragraph in the spec ([openspec/README.md](openspec/README.md) has the format). Remove it when you fix the bug.

**Design-process docs** (the *how/why*, which the behavioral specs don't hold) — see [docs/README.md](docs/README.md) for the "where does this doc go?" map:
- The design for one change lives in that change's `design.md`, which moves to `openspec/changes/archive/` when it ships. Design docs from before OpenSpec are there too. **Never delete an archived `design.md` or `proposal.md`**: they are the only record of why things were built the way they were. A build plan (`tasks.md`) can go once its change has shipped.
- Design that spans systems or acts lives in `docs/dossiers/`. Decisions go in `docs/decisions.md`, and open questions in `docs/open-questions.md`.
- Keep documents only for work in progress and for what has shipped. When work goes on hold, note where it stands on its GitHub issue, delete its design docs, and add a row to "On hold" in `docs/README.md`.

## Shared Gameplay

Before coding, trace the fact or rule from its spec to the Rust function that decides it. Check what the client can reuse at its reviewed Quest revision (its pin). Identify which layer owns any gap.

- **Rust Quest** owns progression, eligibility, timing, costs, spending, rewards, balance and saves. If a rule or a reusable answer is missing, implement and test it here. Build on existing queries and expose the smallest typed, read-only query needed. Keep it independent of terminal rendering. Never mutate state to answer a question, parse UI strings or copy balance constants into a client.
- **Client bridge** passes existing facts into the frame the UI reads. Reuse the current pin when it already has the answer. If only a display field is missing, add it to the bridge.
- **Client UI** owns layout, labels and navigation.

When Rust needs to change, test and merge it here first. Review the client's pin update separately, then wire the new data into the frame and UI.

**Journey guide example.** At P1 in Zone 1, the next objective is to beat the current subzone boss. [`ZoneProgression::next_closed_gate()`](src/zones/gates.rs) reports a later requirement, P5 for Zone 3. An available challenge is an optional detour.

**PR review.** Name the source function, check for duplicated rules and verify that tests compare the query with gameplay at the boundary (e.g. Zone 3 stays closed at P4 and opens at P5).

## Development Workflow

**Use git worktrees for feature work.** Create isolated worktrees for branches instead of switching branches in the main workspace.

**Before pushing code, run:**
```bash
make check             # Runs scripts/ci-checks.sh (same commands as CI)
```

This runs the PR quality checks:
1. Format checking (`cargo fmt --check`)
2. Clippy linting (`cargo clippy --all-targets -- -D warnings`)
3. All tests (`cargo test`, plus the Act 2 flag-ON subset `QUEST_ACT2=1 cargo test flag_on`)
4. Progression check (`cargo run --release --bin simulator -- --check-progression`, plus the Act 2 voyage gate `cargo run --release --bin voyage_simulator`)
5. Security audit (`cargo audit --deny yanked`)
6. Coverage check (`scripts/coverage-check.sh`): at least 90% of lines for game logic, and 88% for the code only the binary has (input, saving and tick events). Raise the second number when its coverage improves

**Only Rust is required, and checks never install tools on the machine.** `make check` skips a check whose tool is missing (rustfmt, clippy, cargo-audit, cargo-llvm-cov) and lists it at the end. Read that list: a skipped check has not passed. To run everything, use `make check-full`, which keeps its own copies of the tools in `target/check-tools` (`make clean` clears them). CI runs all six on every PR either way. When you add a check or a script, keep to this: use what is already there, say what was skipped, and don't install tools on someone's machine unasked.

### How to Verify Your Change

`make check` is the final gate before every push. But run the *targeted* verification for what you touched first — it is faster and catches what the generic gate can't. Pick the row(s) matching your change:

| You changed… | Verify with |
|--------------|-------------|
| `src/ui/` rendering | `cargo test snapshot` — review the diff; re-bless intentional changes with `INSTA_UPDATE=always cargo test snapshot` and commit the `.snap` diffs. For visual changes, also screenshot the real game with the `drive-game` skill |
| A full-screen overlay (Haven/Deep/Loom/Soulforge/Stormglass/Time Vault/Voyage) | `cargo test overlay_snapshot` — same re-bless workflow; scenes render via their entry points in `src/ui/overlay_snapshot_tests.rs` |
| Combat, zones, XP, or balance constants (`core/constants.rs`, `ZONE_ENEMY_STATS`, multipliers) | `cargo test` + `cargo run --release --bin simulator -- --check-progression`. For balance questions beyond the CI gate ("can players still reach Z50?"), run the `balance-sim` skill |
| Core tick loop (`src/core/tick*.rs`) | `cargo test --test game_tick_tests` + progression check. Keep the loop seeded-RNG clean — `game_tick_with_context()` takes `rng: &mut R` for a reason |
| The Deep (`src/deep/`) | `cargo test --test deep_tests` + `cargo run --bin deep_simulator -- --hours 24 --seed 1 --strategy balanced` |
| Loom (`src/loom/`) | `cargo test --test loom_tests` + `cargo test overlay_snapshot` (graph renderer) + progression check (Loom unlocks are asserted in the endgame scenario) |
| Items, drops, generation (`src/items/`) | `cargo test --test item_tests` + `cargo test snapshot` (equipment panel renders names/tiers/colors). Keep `generate_item_with_rng` the single RNG entry point — fixtures depend on seeded generation |
| `GameState` fields / serde / persistence | `cargo test --test save_compat_tests` — loads the committed save corpus (`tests/fixtures/saves/`) through the real load paths; a failure means existing player saves break (account loaders silently wipe progress on parse failure, so this is the only red flag you get). Fix with `serde(default)`/`alias`/migration, never by editing the corpus. Also `cargo test --test character_tests --test history_tests` |
| Time Vault or cloud sync (`src/history/`) | `cargo test --test history_tests --test cloud_timeout_tests --test cloud_refusal_tests` + `cargo test --bin quest cloud` + `cargo test --bin quest start_screen` |
| A challenge minigame (`src/challenges/`) | That game's unit tests + `cargo test snapshot_all_minigames`. New minigame? Use the `add-challenge` skill — it covers all 17 integration points |
| The Vessel / Voyage (`src/vessel/`) | `cargo test --test vessel_launch_gate_test --test voyage_tests --test underway_tests --test souls_tests --test letters_tests --test price_tests --test arrival_tests --test ferryman_tests --test ferry_pages_tests --test act2_flag_on_tests --test act2_time_vault_interplay_test` + `QUEST_ACT2=1 cargo test flag_on` + `cargo test overlay_snapshot` (voyage scenes) + `cargo run --bin voyage_simulator`. Act 2 is dark by default (`vessel::ACT2_ENABLED = false`) — set `QUEST_ACT2=1` to see it in a real game |
| Keyboard input (`src/input/`) | `cargo test input::replay_tests` — the headless input-replay harness (`src/input/harness.rs`) drives `handle_game_input` and asserts on resulting state/frames; extend `replay_tests.rs` for the key path you changed. For a consequential action, assert the returned `InputResult` too (e.g. `NeedsSaveWithEvent(SaveEvent::PrestigeRank(..))`) — a wrong variant silently skips the save. For visual/e2e confirmation, also drive the real game with the `drive-game` skill |
| Another game module | `cargo test --test <name>_tests` for haven, fishing, stormglass, enhancement or achievement. Dungeons, Ascension, Power Cores and god items are in `misc_tests` |
| Fixtures or the UI clock (`src/fixtures.rs`, `src/ui/clock.rs`) | Full `cargo test` — nearly every snapshot depends on them. If `snapshot_rendering_is_deterministic` fails, you introduced a wall-clock/RNG/ordering leak; fix that, never re-bless around it |
| Dependencies (`Cargo.toml`) | `cargo audit --deny yanked` (CI runs it even where local sandboxes can't) + the `dependency-audit` skill for a deeper pass |
| Docs / wiki | `doc-audit` / `wiki-audit` skills check for stale constants and broken links |

Two habits that make verification meaningful:
- **Verify the behavior, not just the build.** A green `cargo check` proves nothing about a gameplay change — run the row above that actually exercises it.
- **Snapshot diffs are the review, not noise.** When a `.snap` file changes, read the diff before re-blessing; an unexpected changed frame is the test working.

## CI/CD Pipeline

**On every PR** (`.github/workflows/ci.yml`): six independent jobs — `fmt`, `clippy`, `test`, `balance` (progression check), `audit`, `coverage` — each running its check inline (not by invoking `scripts/ci-checks.sh`). A `ci-pass` gate job requires all six to succeed before merge.

**On push to main:** Builds release binaries for 3 platforms (Linux, macOS x86/ARM), signs macOS binaries with an ad-hoc signature (prevents Gatekeeper blocking), and creates a GitHub release with downloadable binaries. `clippy`, `test`, `balance` and `coverage` run too, but the release doesn't wait for them. They check what several merges add up to, and they save the build caches that every PR starts from. If one fails on main, fix it in a new PR.

**Actions are pinned to a commit** with the version in a comment, and the repository refuses any other. Dependabot updates them once a month in one PR, which merges by itself when CI passes (`.github/workflows/dependabot-auto-merge.yml`). That merge makes no release; the next ordinary one does. Only the `release` job and the auto-merge job can write to the repository.

**Key insight:** `scripts/ci-checks.sh` (run locally via `make check`) mirrors the PR jobs' commands but is not itself invoked by CI — the two are maintained in parallel, so keep them in sync when changing either. The coverage minimums are the exception: both call `scripts/coverage-check.sh`, which has the only copy of those settings.

## Skills (`.agents/skills/`)

Ask in natural language to trigger them, or call one by name: `/ship` in Claude Code, `$ship` in Codex.

They are written for any coding agent. Where one asks for read-only subagents, use `Explore` in Claude Code and `explorer` in Codex. If your agent runs fewer at once than a skill asks for, work in batches; if it has none, do each part yourself in turn.

| Skill | What it does |
|-------|--------------|
| `audit` | Runs the 5 audit skills below in parallel, each in its own worktree |
| `perf-audit` | Finds slow spots, fixes the safe ones, adds benchmarks |
| `test-audit` | Finds flaky and slow tests by area, fixes the safe ones, checks with 10 runs |
| `doc-audit` | Finds stale facts in the `AGENTS.md` files, `README.md` and `docs/` |
| `wiki-audit` | Finds stale numbers, missing systems and broken links in the [GitHub wiki](https://github.com/stphung/quest/wiki), a separate repository it clones into the ignored `quest.wiki/` |
| `dependency-audit` | Outdated versions, unused dependencies, security advisories, features |
| `meta-audit` | Re-checks what the audit skills found and improves them. Starts by itself after 5 runs of one |
| `add-challenge` | Checklist for a new challenge minigame, all 17 integration points |
| `balance-sim` | Runs the simulator across strategies and seeds, and writes a balance report |
| `write-dossier` | Writes or refreshes a `docs/dossiers/*.md`, with research and simulator runs |
| `drive-game` | Plays the real game against `mkstate` fixtures (isolated via `QUEST_DIR`): presses keys, checks the screen, takes PNG screenshots |
| `clean-workspace` | Resets the repo to a fresh-clone-like state: removes stale branches and uncommitted files |
| `ship` | Pushes, opens a PR with automerge, fixes conflicts and CI failures until it merges, then follows the release build |
| `openspec`, `openspec-*` | OpenSpec help, and the steps above. Generated by the OpenSpec CLI, so don't edit them by hand |

## Architecture

Entry point: `src/main.rs` — runs a 100ms tick game loop using Ratatui (with Crossterm backend). Its sibling `src/tick_events.rs` (binary-only, not part of the library crate) turns core `TickEvent`s into ticker messages and damage numbers via `apply_tick_events()`.

Every module below has its own `AGENTS.md` with implementation patterns, integration points, and extension guides. Read it before changing the module; it may not have loaded for you.

### Supporting more than one coding agent

The project works with both Claude Code and Codex. Shared material goes where both can use it, and `.claude/` and `.codex/` hold only what connects each one to it:

- **Instructions** go in `AGENTS.md` only. A `CLAUDE.md` or `CLAUDE.local.md` in the repo root makes Claude Code skip every `AGENTS.md`.
- **Skills** go in `.agents/skills/`. Claude Code finds each one through a link in `.claude/skills/`, so a new skill needs one: `ln -s ../../.agents/skills/<name> .claude/skills/<name>`. Write them without tool names or `/commands` that only one agent has.
- **Hooks** are scripts in `scripts/`, set up in both `.claude/settings.json` and `.codex/config.toml`. Change both together.

## Modules

| Module | Path | Purpose |
|--------|------|---------|
| Core | `src/core/` | Game tick engine, state, XP/leveling, constants |
| Combat | `src/combat/` | Combat state machine, damage pipelines |
| Character | `src/character/` | Attributes, prestige, persistence |
| Zones | `src/zones/` | 50 zones, fracture regions, Loom zones, progression |
| Dungeon | `src/dungeon/` | Procedural generation, room system |
| Fishing | `src/fishing/` | Sessions, 40 ranks, Storm Leviathan |
| Items | `src/items/` | Generation, scoring, drop rates |
| Enhancement | `src/enhancement/` | Soulforge equipment enhancement |
| Ascension | `src/ascension/` | Combat power multiplier system |
| Deep | `src/deep/` | Mercenary expedition system |
| Stormglass | `src/stormglass/` | Currency, Storm Sigils, daily rotation |
| Power Cores | `src/power_cores/` | Passive PR generation |
| God Items | `src/god_items/` | 3 Norse mythology endgame items |
| Haven | `src/haven/` | Account-level base building |
| Achievements | `src/achievements/` | Achievement tracking, titles, scores |
| Challenges | `src/challenges/` | 14 challenge minigames |
| History | `src/history/` | Git-based save versioning (Time Vault) |
| Input | `src/input/` | Keyboard input routing |
| UI | `src/ui/` | Terminal UI components (Ratatui) |
| Utils | `src/utils/` | Build info, updater, debug menu, bug reports |
| Loom | `src/loom/` | Resource production chains: Extractors, Shuttles, Woven Patterns |
| Vessel | `src/vessel/` | Act 2: Vessel launch gate + Voyage engine, dark behind the `ACT2_ENABLED` kill-switch (`QUEST_ACT2=1` to preview) |
| Main Helpers | `src/main_helpers/` | Orchestration between main.rs and domain modules |

### Simulators

**Game Simulator** (`src/bin/simulator/`): Headless game balance simulator calling `game_tick_with_context()` with no UI/delay. `--help` lists the options. A strategy profile (`--strategy casual`, `optimal` or `speedrun`) plays for the player: it prestiges, buys Haven rooms and Ascension levels at the real price, and hands out challenge wins, Soulforge levels, Deep Layers, and Loom patterns for free, and sigils for a little Stormglass.

**Progression check** (`simulator --check-progression`): CI gate asserting the game still progresses. Runs 3 scenarios across multiple seeds — early-game (2h at P0), prestige-economy (6h, optimal strategy), endgame-systems (30h at P200 speedrun) — and asserts coarse progression facts (zone/level pacing, PR economy, Deep/Loom/Ascension unlocks). Scenarios and thresholds live in `src/bin/simulator/scenarios.rs`; two runs with the same seed are equal, and thresholds carry ~2x headroom because any change that shifts the random rolls gives every seed a different run.

**Deep Simulator** (`src/bin/deep_simulator.rs`): Headless Deep expedition simulator. `--help` lists the options.

**Voyage Simulator** (`src/bin/voyage_simulator.rs`): Headless Act 2 voyage simulator — plays crossings in simulated wall-clock time and asserts every strategy completes. Supports `--runs`, `--seed`, `--strategy`, `--checkin-hours`.

**Fixture Generator** (`src/bin/mkstate.rs`): Writes character save fixtures for named scenarios (`fresh`, `midgame`, `endgame`, `boss`, plus `custom` shaped entirely by override flags), and on request `loom.json` and the hero's voyage and colony files. Pair with the `QUEST_DIR` env var (honored by `core::paths::get_quest_dir()`) to run the game against an isolated save directory. `scripts/drive.py` then plays the real game against those saves (the `drive-game` skill has the recipe). The scenario builders live in `src/fixtures.rs` (`quest::fixtures`), shared with the UI snapshot tests — mkstate feeds them the wall clock and thread RNG, tests feed a fixed timestamp and a seeded RNG.

### UI Snapshot Tests (`src/ui/snapshot_tests.rs`, `src/ui/overlay_snapshot_tests.rs`)

Deterministic full-frame snapshots (insta + ratatui `TestBackend`) of the main screen at each responsive size tier, and of the full-screen overlays. They are part of `cargo test`, so they gate CI. The determinism rules (freezable `ui/clock.rs`, no wall-clock reads in render code) are in [src/ui/AGENTS.md](src/ui/AGENTS.md).

### Library Crate (`src/lib.rs`)

Exposes all game logic modules for integration testing. UI module is private (terminal-coupled).

## Common Patterns

### Module Structure
Most game modules follow this layout:
```
module/
├── mod.rs         # Public API re-exports
├── types.rs       # Data structures and enums
├── logic.rs       # Business logic and state transitions
└── generation.rs  # (optional) Procedural generation
```

### Difficulty Tiers
All challenge minigames use 4 difficulty levels: Novice, Apprentice, Journeyman, Master.

### Forfeit Pattern
All interactive minigames: first Esc sets `forfeit_pending`, second Esc confirms, any other key cancels and does nothing else. Real-time games do this on their opening page too.

### Haven Bonus Injection
Haven bonuses are passed as explicit parameters rather than accessed globally. This keeps modules decoupled.

## Key Constants

- **Tick interval**: 100ms (10 ticks/sec)
- **Player attack interval**: 1.5s
- **Enemy attack intervals**: normal 2.0s, subzone boss 1.8s, zone boss 1.5s, dungeon elite 1.6s, dungeon boss 1.4s
- **HP regen after kill**: 2.5s
- **Autosave**: every 30s
- **Update check**: every 15min +/-5min jitter
- **XP gain**: Mostly from defeating enemies (200-400 ticks of passive XP per kill, scaled by the prestige multiplier, WIS and CHA (own and on items), XP Gain affixes, and the Haven + Storm Sigil XP bonus). Fish, the dungeon boss bonus, and challenge wins before Stormglass is discovered give XP too
- **Offline XP**: 25% rate, max 7 days (simulates kills)
- **Mob item drop rate**: 15% base + 1% per prestige rank (capped at 25%), times the Trophy Hall and Drop Rate sigil bonus (up to 28.75% with the Hall alone), max rarity Epic
- **Boss item drops**: Guaranteed, can include Legendary (2% normal boss, 5% every boss in Zone 10)
- **Item level**: ilvl = zone_id x 10 (Zone 1 = ilvl 10, Zone 50 = ilvl 500)
- **Item tier**: T0-T9 quality roll (exponential curve: T0 38%, T9 0.1%). Stat multiplier: T0 0.40x to T9 1.00x
- **Boss spawn**: After 10 kills in subzone (kills reset to 0 after the boss dies or enrages, and when the hero retreats or prestiges)
- **Haven discovery**: requires P10+, base chance 0.000014/tick + 0.000007 per rank above 10
- **Challenge discovery**: ~2hr avg per challenge (requires P1+)
- **Soulforge discovery**: requires P15+, base chance 0.000014/tick + 0.000007 per rank above 15
- **The Deep discovery**: triggers when the boss of The Endless, the last subzone of the Expanse (Zone 11), falls at P15+ (no per-tick RNG roll)
- **Enhancement levels**: 0-10, success rates 100% (+1-4), 70%/55%/40% (+5-7), 30%/20%/10% (+8-10)
- **Enhancement costs**: 1 PR (+1-4), 2/3/3 PR (+5-7), 4 PR (+8-9), 5 PR (+10)
- **Enemy stats**: a fixed row per zone in `ZONE_ENEMY_STATS`. From the Zone 11 base they grow 1.6x per Fracture zone, and from Zone 30 1.25x per Loom zone. The rows already include this: the game reads neither `FRACTURE_ZONE_STAT_MULTIPLIER` nor `LOOM_ZONE_STAT_MULTIPLIER`
- **Fracture zone unlock** (dual-gated: Deep layer + prestige): Layer 3 + P50 -> Z12-14, Layer 7 + P75 -> Z15-17, Layer 12 + P100 -> Z18-20, Layer 18 + P150 -> Z21-23, Layer 25 + P200 -> Z24-26, Layer 30 + P300 -> Z27-30
- **Ascension cost**: [35, 65, 120, 200, 325, 500] PR for I-VI; [1500, 4000, 8000, 15000] PR for VII-X
- **Ascension multiplier**: 2^level for I-VI (2x to 64x); 64 * 1.5^(level-6) for VII+ (96x, 144x, 216x, 324x)
- **Ascension pattern gates**: VII = 8 patterns, VIII = 16, IX = 22, X = 28 completed Woven Patterns
- **Loom Zone unlock** (triple-gated: patterns + ascension + prestige): 4p/—/P2k -> Z31-34, 8p/VII/P5k -> Z35-38, 16p/VIII/P15k -> Z39-42, 22p/IX/P30k -> Z43-46, 28p/X/P50k -> Z47-50
- **WR→PR conversion**: PR/hr = WR × (1 + WR/100) — self-multiplying, ~1:1 at low rates, 2.3× at max. Paid as whole ranks at a whole number of seconds, 327 PR/hr at max (activates when all 28 patterns complete)
- **Shuttle level**: always 1
- **Power Cores**: 6 cores (2-18 PR/day), unlocked at Deep Layers 3/7/12/18/25/30, 48 PR/day together
- **Act 2 kill-switch**: `vessel::ACT2_ENABLED = false` (compile-time); `QUEST_ACT2=1` env var overrides at runtime for preview/tests
- **Vessel launch gate**: clear Zone 50 to discover the signal, then burn 250,000 PR in a single all-or-nothing action (requires 28 Woven Patterns + Ascension X)

## Combat Mechanics

- **Damage pipeline** (player -> enemy): base -> Giant's Might % -> Haven + Storm Sigil damage % -> prestige flat -> ascension mult -> enemy defense -> min 1 -> crit (base 2x + CritMultiplier affix bonus + 0.01x per point that Watchtower, sigil and prestige crit put above 100%)
- **Defense pipeline** (enemy -> player): enemy damage - (base defense + prestige flat) x ascension mult -> min 1 -> Bulwark + Storm Sigil damage reduction % -> min 1
- **Death**: Dying to a boss retreats to Subzone 1 of the highest zone with a defeated boss (Zone 1 if none). So do the third death in a row to an ordinary enemy, and 30s without beating one (60s in a dungeon). A boss that isn't beaten in 60s enrages and sends the hero to Subzone 1 of the current zone. A dungeon death exits the dungeon. No death costs prestige
- **Weapon gates**: Zone 10 final boss requires Stormbreaker

## Dependencies

Versions are in `Cargo.toml`. What it doesn't say: Jiff (dates and time zones) is used only in `src/core/clock.rs`, rand_chacha gives the simulators and tests their seeded RNG, petgraph holds the Loom's graph, and git2 runs the Time Vault with its own OpenSSL.
