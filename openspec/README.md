# Specs for Quest

Quest is built from specs, using [OpenSpec](https://github.com/Fission-AI/OpenSpec). Changes
start as a proposal against the specs, get built, and are then folded back in.

| Path | What it holds |
|---|---|
| [`specs/`](specs/) | What the game does now, one folder per capability |
| [`changes/`](changes/) | Work in progress, including the proposal, design, task list and spec changes |
| [`changes/archive/`](changes/archive/README.md) | Shipped changes indexed by capability. Keep their proposals and designs permanently |
| [`config.yaml`](config.yaml) | Project background and rules that OpenSpec adds to everything it writes |

The reasons behind the game's design are in [`docs/decisions.md`](../docs/decisions.md), and
[`docs/README.md`](../docs/README.md) says where every other kind of document goes.

## Capabilities

In these specs, `P15` means the hero currently holds 15 Prestige Ranks (PR). Spending PR
can change which gates the hero meets. For a quick way to check a run, start with
[zone requirements](specs/zones/spec.md#requirement-prestige-gates-before-the-fracture),
[combat stats](specs/combat/spec.md#requirement-enemy-stats-by-zone-and-subzone) and
[time to prestige](specs/character-progression/spec.md#requirement-estimate-time-to-the-next-level-and-prestige).
The [save file map](specs/persistence/spec.md#requirement-files-in-the-save-folder)
shows which progress belongs to one hero and which is shared.

| Capability | What it covers |
|---|---|
| **The main game** | |
| [`game-loop`](specs/game-loop/spec.md) | The 100 ms tick, pauses, sleep, offline progress, autosave and update checks |
| [`combat`](specs/combat/spec.md) | Attack timing, damage and defense, bosses, death and retreat |
| [`zones`](specs/zones/spec.md) | The 50 zones, their bosses, and what opens each one |
| [`character-progression`](specs/character-progression/spec.md) | Attributes, Power Level, XP, levels, prestige and large ranks |
| [`character-roster`](specs/character-roster/spec.md) | Creating, choosing, renaming and deleting heroes |
| **Items** | |
| [`items`](specs/items/spec.md) | How items are made, dropped, scored and equipped |
| [`enhancement`](specs/enhancement/spec.md) | Soulforge levels, odds, costs and Soul Tithe |
| [`god-items`](specs/god-items/spec.md) | Asprika, Sleipnir and Megingjord |
| **Along the way** | |
| [`dungeon`](specs/dungeon/spec.md) | Finding, exploring and leaving dungeons |
| [`fishing`](specs/fishing/spec.md) | Sessions, ranks, catches and the Storm Leviathan |
| [`challenges`](specs/challenges/spec.md) | Discovery, controls, difficulty, outcomes and rewards for all 14 minigames |
| [`achievements`](specs/achievements/spec.md) | Achievements, scores and titles |
| **Later systems** | |
| [`haven`](specs/haven/spec.md) | Shared rooms, costs, bonuses, the Vault and forging Stormbreaker |
| [`stormglass`](specs/stormglass/spec.md) | The currency, Storm Sigils, Chrono Surge and the Storm Lure |
| [`deep`](specs/deep/spec.md) | Mercenaries, missions, layers and the guild |
| [`power-cores`](specs/power-cores/spec.md) | Prestige Ranks earned over time |
| [`ascension`](specs/ascension/spec.md) | Permanent power, its costs and what each level needs |
| [`loom`](specs/loom/spec.md) | Extractors, Shuttles, Woven Patterns and what they give back |
| [`vessel-act2`](specs/vessel-act2/spec.md) | Vessel launch, the Voyage, the colony and the ferry era (Act 2 is off by default) |
| **Around the game** | |
| [`terminal-interface`](specs/terminal-interface/spec.md) | Terminal sizes, panels, combat displays, keys, windows and notifications |
| [`persistence`](specs/persistence/spec.md) | Save files, timestamps, compatibility and recovery from damaged files |
| [`time-vault`](specs/time-vault/spec.md) | Snapshots, restores, timelines, cloud sync and conflict resolution |
| [`self-update`](specs/self-update/spec.md) | Finding and installing a newer version |
| [`diagnostics`](specs/diagnostics/spec.md) | Debug mode, bug reports and performance logs |
| [`balance-verification`](specs/balance-verification/spec.md) | The simulators and the progression check |

## Working from specs

Run `make setup` once, or `make openspec-setup` for the CLI alone. Both use the version
pinned in the [`Makefile`](../Makefile). Setup upgrades a standalone CLI in place.
Otherwise, it uses npm for a global install when available. The
[npm package requires Node.js 22.20.0 or newer](https://github.com/Fission-AI/OpenSpec#quick-start).
If you use an older Node.js version or don't have npm, use the
[standalone installer](https://openspec.dev/cli/install.sh) and rerun `make openspec-setup`.
Check the active version with `openspec --version`.

Quest checks in the [shared skills](../.agents/skills/). Claude Code follows links in
`.claude/skills/` to those same files. Ask your agent in plain language or invoke a skill
directly, for example `$openspec-propose "improve the fishing panel"` in Codex or
`/openspec-propose "improve the fishing panel"` in Claude Code.

| Skill | When to use it |
|---|---|
| [`openspec`](../.agents/skills/openspec/SKILL.md) | Get help or check where a change stands |
| [`openspec-explore`](../.agents/skills/openspec-explore/SKILL.md) | Investigate an idea before proposing it |
| [`openspec-propose`](../.agents/skills/openspec-propose/SKILL.md) | Create a proposal, design, tasks and delta specs in `changes/` |
| [`openspec-update-change`](../.agents/skills/openspec-update-change/SKILL.md) | Revise an existing plan |
| [`openspec-apply-change`](../.agents/skills/openspec-apply-change/SKILL.md) | Implement the tasks, run the [targeted checks](../AGENTS.md#how-to-verify-your-change) and finish with `make check` |
| [`openspec-sync-specs`](../.agents/skills/openspec-sync-specs/SKILL.md) | Fold the delta specs into `specs/` and keep the change open |
| [`openspec-archive-change`](../.agents/skills/openspec-archive-change/SKILL.md) | Sync the specs and move a finished change to `changes/archive/` |

When upgrading the CLI, change the pin and run `make openspec-setup`. Use
`openspec update --dry-run` to check that the preview keeps the core workflows listed
above in this project. Run `openspec update`, review the generated files and links,
then run `openspec validate --all --strict`.

## Keeping the specs true

- A spec describes what a player or a maintainer can see, with exact numbers. Names from the
  code belong in the module's `AGENTS.md`.
- Each fact lives in one spec. Link to the capability that owns it from other specs.
- Every requirement says SHALL or MUST and has at least one scenario with WHEN and THEN.
- Keep the rule before the first scenario within 500 characters, including any known gap.
  Split independent rules into separate requirements. Put a lookup table with the scenario
  that explains when to use it and what result to expect.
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
