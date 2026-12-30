---
name: wiki-audit
description: Multi-agent wiki audit — finds stale numbers, missing systems, and broken links in the player-facing wiki. Use when wiki is stale, after game changes, or before releases.
---

<!-- meta-audit scope-universe: quest.wiki/*.md -->

# Audit Player-Facing Wiki

Check [audit permissions](../../../scripts/README.md#audit-permissions) first. Apply the publishing steps below only to an authorized run.

Multi-agent audit of the [GitHub wiki](https://github.com/stphung/quest/wiki). The wiki is its own Git repository. This skill clones it into `quest.wiki/`, which this repo ignores. Finds stale content, missing systems, and broken links, then auto-fixes safe patterns.

## When to Use

- After landing new game systems, challenges, or mechanics
- When balance constants change (discovery rates, rewards, costs, XP curves)
- New zones, rooms, achievements, or equipment added
- Before a release

**For developer docs:** Use the `doc-audit` skill instead.

## Get the Wiki

Run from the repo root:

```bash
# Clone the wiki if it isn't here yet
[ -e quest.wiki/.git ] || git clone https://github.com/stphung/quest.wiki.git quest.wiki

# Start from its latest published version. Each step runs only if the one before worked
(cd quest.wiki && [ "$(git rev-parse --show-toplevel)" = "$(pwd -P)" ] &&
  [ -z "$(git status --porcelain)" ] &&
  git fetch origin master && git switch master && git merge --ff-only origin/master &&
  [ -z "$(git log origin/master..HEAD --oneline)" ]) && echo "Wiki ready"
```

Continue only if it prints `Wiki ready`. If it doesn't, the folder is not a working clone, or it holds edits or commits that were never published. Look at them before you change anything, because the push below would publish them.

## Phase 1: Parallel Audit (4 Agents, Read-Only)

Start 4 read-only subagents at the same time. Each agent cross-references wiki pages against source code to find discrepancies.

**Agent 1 — Core Gameplay**

Scope: `quest.wiki/Combat.md`, `quest.wiki/Zones-and-Progression.md`, `quest.wiki/Prestige.md`, `quest.wiki/Equipment.md`

Cross-reference against: `src/combat/`, `src/zones/`, `src/character/`, `src/items/`, `src/core/constants.rs`

**Agent 2 — Discovery Systems**

Scope: `quest.wiki/Dungeons.md`, `quest.wiki/Fishing.md`, `quest.wiki/Haven.md`, `quest.wiki/Soulforge.md`

Cross-reference against: `src/dungeon/`, `src/fishing/`, `src/haven/`, `src/enhancement/`

**Agent 3 — Late-Game Systems**

Scope: `quest.wiki/Challenges.md`, `quest.wiki/The-Deep.md`, `quest.wiki/Stormglass.md`, `quest.wiki/Achievements.md`, `quest.wiki/Power-Cores.md`

Cross-reference against: `src/challenges/`, `src/deep/`, `src/stormglass/`, `src/achievements/`, `src/power_cores/`

**Agent 4 — Guides & Meta**

Scope: `quest.wiki/Home.md`, `quest.wiki/Getting-Started.md`, `quest.wiki/Strategy-Guide.md`, `quest.wiki/Stormbreaker-Path.md`, `quest.wiki/Controls-and-UI.md`, `quest.wiki/Ascension.md`, `quest.wiki/Loom-of-Worlds.md`

Cross-reference against: `src/core/constants.rs`, `src/input/`, `src/ascension/`, `src/loom/`

### Anti-Patterns

Each agent searches for:

| Pattern | Severity | Example | Fix |
|---------|----------|---------|-----|
| Missing game system | HIGH | Loom not documented in wiki | Create or add section |
| Stale numbers/constants | HIGH | Wiki says "15% drop rate" but code says 20% | Update to match code |
| Missing zone/achievement/item | MEDIUM | New zones added but not in wiki | Add entries |
| Broken cross-links | MEDIUM | `[[Page Name]]` points to renamed page | Fix link |
| Stale strategy advice | LOW | Guide recommends outdated build order | Update advice |

Each agent produces a ranked report: page, pattern, severity (HIGH/MEDIUM/LOW), current value vs correct value, whether auto-fixable.

## Phase 2: Fix (Sequential)

Spawn fix agents based on audit findings.

### Auto-fix (no user approval needed)

- Update constant values to match source code
- Fix broken cross-links
- Add missing zones/achievements/items to existing tables

### Flag for user review

- Creating new wiki pages from scratch
- Removing documented sections
- Changing strategy/gameplay advice

### Wiki Update Rules

- Player-facing tone: friendly, engaging, practical tips alongside mechanics
- Use `[[Page Name]]` for cross-references
- Data tables for numbers-heavy content
- Translate code concepts to player language ("prestige" not "reset")
- Every page: "See Also" or "Related Pages" section

## Phase 3: Verify

1. All wiki pages match source constants
2. No broken cross-links
3. Report summary of: findings, auto-fixes applied, items flagged for review

### Push Wiki Changes

```bash
git -C quest.wiki add -A &&
  git -C quest.wiki commit -m "docs: audit updates" &&
  git -C quest.wiki push origin master
```

Skip this if no page changed. If the push is rejected, someone edited the wiki meanwhile: fetch, rebase on `origin/master`, check the pages again and push. Never force it.

The push publishes the pages. The main repo has nothing to update, so the fixes need no PR.

## Output

Report the hash of the wiki commit you pushed and the final status. The run log below still lands through a PR.

## Log This Run

`commit_sha` must be captured correctly, or `meta-audit`'s later re-verification will
check the wrong code state:

- **`commit_sha`**: `git merge-base HEAD origin/main` — the commit `main` was at when
  this audit's agents did their read-only cross-referencing, i.e. the exact state every
  finding's `correct_value` describes. Do NOT use `git rev-parse HEAD` (that's this
  branch's own commit, not the code being audited) or the PR's eventual merge commit
  (for skills that modify the audited code itself — e.g. perf-audit, test-audit — the
  merge commit contains the *fix*, not the pre-fix state a finding describes). Capture
  this before the branch is deleted.
- **PR URL**: `null`, because wiki fixes are pushed to the wiki and have no PR.

1. Build a JSON summary: date (YYYY-MM-DD), the `commit_sha` above, a null `pr_url`, agent
   count, the scope actually covered, and every finding (location, claim, correct value,
   severity, category, whether auto-fixed). Example:
   ```json
   {
     "type": "run",
     "date": "2026-07-10",
     "commit_sha": "abc1234...",
     "pr_url": null,
     "agent_count": 4,
     "scope": ["Combat.md", "Equipment.md"],
     "findings": [
       {
         "location": "Combat.md:42",
         "claim": "...",
         "correct_value": "...",
         "severity": "HIGH",
         "category": "stale-constant",
         "auto_fixed": true
       }
     ]
   }
   ```
   `findings` is `[]` for an all-clear run — still log it, it counts toward the threshold.
2. Write it to a temp file and run:
   ```bash
   scripts/audit-eval-log.sh wiki-audit /tmp/wiki-audit-run.json
   ```
3. Check the threshold:
   ```bash
   scripts/audit-eval-check.sh wiki-audit
   ```
   If it prints `TRIGGER`, invoke the `meta-audit` skill for `wiki-audit` next. If it
   prints `SKIP: n/5`, nothing further to do.
4. Commit the updated history log on a small new branch and land it on `main` via the
   `ship` skill — this file lives in the main repo and needs a merge to become visible to
   future runs.
