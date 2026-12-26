# Specs for Quest

Quest is built from specs, using [OpenSpec](https://github.com/Fission-AI/OpenSpec). Changes
start as a proposal against the specs, get built, and are then folded back in.

| Path | What it holds |
|---|---|
| [`specs/`](specs/) | What the game does now, one folder per capability |
| `changes/` | Work in progress: a proposal, a design, a task list, and the spec changes |
| [`changes/archive/`](changes/archive/) | Changes that have shipped. Their proposals and designs are kept for good |
| [`config.yaml`](config.yaml) | Project background and rules that OpenSpec adds to everything it writes |

The reasons behind the game's design are in [`docs/decisions.md`](../docs/decisions.md), and
[`docs/README.md`](../docs/README.md) says where every other kind of document goes.

## Capabilities

| Capability | What it covers |
|---|---|
| **The main game** | |
| [`game-loop`](specs/game-loop/spec.md) | The 100 ms tick, what stops it, autosave, time away, update checks |
| [`combat`](specs/combat/spec.md) | Attack timing, damage and defense, bosses, death and retreat |
| [`zones`](specs/zones/spec.md) | The 50 zones, their bosses, and what opens each one |
| [`character-progression`](specs/character-progression/spec.md) | Attributes, XP, levels and prestige |
| [`character-roster`](specs/character-roster/spec.md) | Creating, choosing, renaming and deleting heroes |
| **Items** | |
| [`items`](specs/items/spec.md) | How items are made, dropped, scored and equipped |
| [`enhancement`](specs/enhancement/spec.md) | The Soulforge: levels, odds, costs and Soul Tithe |
| [`god-items`](specs/god-items/spec.md) | Asprika, Sleipnir and Megingjord |
| **Along the way** | |
| [`dungeon`](specs/dungeon/spec.md) | Finding, exploring and leaving dungeons |
| [`fishing`](specs/fishing/spec.md) | Sessions, ranks, catches and the Storm Leviathan |
| [`challenges`](specs/challenges/spec.md) | The 14 minigames: how they turn up, difficulty and rewards |
| [`achievements`](specs/achievements/spec.md) | Achievements, scores and titles |
| **Later systems** | |
| [`haven`](specs/haven/spec.md) | The account's base: rooms, costs and bonuses |
| [`stormglass`](specs/stormglass/spec.md) | The currency, Storm Sigils, Chrono Surge and the Storm Lure |
| [`deep`](specs/deep/spec.md) | Mercenaries, missions, layers and the guild |
| [`power-cores`](specs/power-cores/spec.md) | Prestige Ranks earned over time |
| [`ascension`](specs/ascension/spec.md) | Permanent power, its costs and what each level needs |
| [`loom`](specs/loom/spec.md) | Extractors, Shuttles, Woven Patterns and what they give back |
| [`vessel-act2`](specs/vessel-act2/spec.md) | Act 2, which is switched off: the launch, the Voyage and the ferry era |
| **Around the game** | |
| [`terminal-interface`](specs/terminal-interface/spec.md) | Terminal sizes, panels, keys, windows and notifications |
| [`persistence`](specs/persistence/spec.md) | Save files, and what keeps old saves working |
| [`time-vault`](specs/time-vault/spec.md) | Save history, restoring, timelines and cloud saves |
| [`self-update`](specs/self-update/spec.md) | Finding and installing a newer version |
| [`diagnostics`](specs/diagnostics/spec.md) | Debug mode, bug reports and performance logs |
| [`balance-verification`](specs/balance-verification/spec.md) | The simulators and the progression check |

## Working from specs

1. `openspec-propose` creates a change with a proposal, a design, tasks and the spec
   changes. Use `openspec-explore` first if the idea needs thinking through.
2. `openspec-apply-change` builds it. Check the result with the commands in the root
   [`AGENTS.md`](../AGENTS.md), "How to Verify Your Change", and finish with `make check`.
3. `openspec-archive-change` folds the spec changes into `specs/` and moves the change to the archive.
   `openspec-sync-specs` does only the first half.

These are skills in `.agents/skills/`. The root `AGENTS.md`, "Skills", says how to call one.
They need the OpenSpec CLI. `make setup` installs it with npm, and
`make openspec-setup` installs only that. The version is pinned in the `Makefile`.

## Keeping the specs true

- A spec describes what a player or a maintainer can see, with exact numbers. Names from the
  code belong in the module's `AGENTS.md`.
- Each fact lives in one spec. Others name the capability that has it.
- Every requirement says SHALL or MUST and has at least one scenario with WHEN and THEN.
- When a spec and the code disagree, one of them has a bug. Find out which was intended and fix
  the other. Don't change a spec to match a bug.
- If the bug is in the code and stays for now, keep the intended rule and add a paragraph above
  the first scenario that starts with `Known gap:` and says what the game does today. Put the
  issue number after the words if there is one: `Known gap (#863):`. Whoever fixes the bug
  removes the paragraph.
- `grep -rn "Known gap" openspec/specs` lists every gap, so don't keep a second list. A gap that
  could also be closed by removing the part is a question for
  [`docs/open-questions.md`](../docs/open-questions.md).
- Run `openspec validate --specs --strict` after editing one.
