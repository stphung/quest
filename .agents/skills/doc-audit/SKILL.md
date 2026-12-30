---
name: doc-audit
description: Audit agent guidance, README and design docs against source. Use when docs are stale, after features or before releases.
---

<!-- meta-audit scope-universe: AGENTS.md scripts/README.md openspec/README.md openspec/config.yaml .agents/skills/quest-bootstrap/SKILL.md docs/*.md docs/dossiers/*.md src/*/AGENTS.md README.md -->

# Audit developer documentation

Check [audit permissions](../../../scripts/README.md#audit-permissions) first. Apply the publishing steps below only to an authorized run.

Check current claims, links, commands and integration advice against the code. Use `wiki-audit` for the separate player wiki.

## Phase 1: Parallel Audit (6 Agents, Read-Only)

Start 6 read-only subagents at the same time. Each agent cross-references documentation against actual source code to find discrepancies.

**Agent 1 — Root & Architecture**

Scope: `AGENTS.md`, `scripts/README.md`, `openspec/README.md`, `openspec/config.yaml`, `.agents/skills/quest-bootstrap/SKILL.md`, `docs/*.md` (README, decisions, open-questions), `docs/dossiers/*.md`

Verify that the root points to the right workflow, module map and checks. Check ownership boundaries, setup commands and dependency claims. Keep OpenSpec and test guidance pointed at the same sources.

Dossier caveat (`docs/dossiers/*.md`, living docs refreshed manually; the
`README.md` there is exempt): only the **Mechanics & Constants** and **Interrelations**
sections make present-tense claims — cross-reference those against source as usual. The
**Balance Evidence** and **Fun Assessment** sections are *dated snapshots* of past
simulator runs and rubric scores; do not flag them for disagreeing with current source.
A dossier whose `Last refreshed` sha is far behind HEAD while commits have touched its
system's paths gets one MEDIUM "stale dossier — needs a manual refresh"
finding (flag for review, not auto-fixed), not a per-line teardown.

**Agent 2 — Core Engine**

Scope: `src/core/AGENTS.md`, `src/combat/AGENTS.md`, `src/character/AGENTS.md`, `src/zones/AGENTS.md`

**Agent 3 — Content Systems**

Scope: `src/dungeon/AGENTS.md`, `src/fishing/AGENTS.md`, `src/items/AGENTS.md`, `src/challenges/AGENTS.md`

**Agent 4 — Progression Systems**

Scope: `src/haven/AGENTS.md`, `src/enhancement/AGENTS.md`, `src/ascension/AGENTS.md`, `src/stormglass/AGENTS.md`, `src/deep/AGENTS.md`, `src/power_cores/AGENTS.md`, `src/god_items/AGENTS.md`, `src/loom/AGENTS.md`, `src/vessel/AGENTS.md`

**Agent 5 — Infrastructure**

Scope: `src/ui/AGENTS.md`, `src/input/AGENTS.md`, `src/utils/AGENTS.md`, `src/main_helpers/AGENTS.md`, `src/achievements/AGENTS.md`

**Agent 6 — README (player-facing)**

Scope: `README.md`

Check every player-facing claim against source, not against other docs: the intro (zone count, system roster), the "Playing the Game" section (offline rate and limit, and any key it names, verified against the handlers in `src/input/`), install/update/platform claims (`install.sh`, `src/utils/updater.rs`, the build job in `release.yml`), the `make` commands, and the project-structure tree. The README leaves the details of each system to the wiki, so a system it doesn't describe is not a gap. Two README-specific rules: (1) do NOT advertise dark-shipped / kill-switched features (anything behind a switch that is off in released builds) — players can't see them yet; (2) prefer removing a precise-but-wrong number over inventing a new unverified one.

### What counts as a finding

Verify each module against the [guide template](agents-md-template.md). Follow the links to the spec and real caller. Confirm that an agent can identify the deciding function, callers, traps and targeted tests. A new file or enum variant alone needs no documentation. Keep balance values in the specs and code.

| Severity | Report |
| --- | --- |
| High | Missing module guide, misleading safety or gameplay advice, stale README gameplay claims, advertised disabled features |
| Medium | Broken paths, incorrect type or binding, missing integration step or test, stale dossier |
| Low | Stale dependency version, redundant lists or duplicated rules |

For a disabled module in the README tree, keep a neutral entry such as “Feature-flagged module (disabled by default)”. Never advertise gated content.

Each agent reports the file, pattern, severity, current and verified behavior, and whether the fix is safe.

## Phase 2 — Fix in sequence

Assign fix agents from the findings. Auto-fix verified renames, dead references, stale versions, types and factual errors. If specs and code disagree, establish intent before fixing either. Flag section removals, architecture rewrites, new guides and dossier refreshes for review. Preserve work in progress.

## Phase 3 — Verify

1. Run `make check` and report skips.
2. Check that each `src/*/` except `bin/` has an AGENTS.md, all linked paths and commands resolve, and `git ls-files '*CLAUDE*.md'` prints nothing.
3. Check every README number against source and ensure disabled content stays hidden.
4. Summarize findings, automatic fixes and items needing review.

## Output

Report the PR URL and final status when done (use the `ship` skill).

## Log This Run

`commit_sha` and the PR URL must be captured correctly, or `meta-audit`'s later
re-verification will check the wrong code state or lose track of provenance:

- **`commit_sha`**: `git merge-base HEAD origin/main` — the commit `main` was at when
  this audit's agents did their read-only cross-referencing, i.e. the exact state every
  finding's `correct_value` describes. Do NOT use `git rev-parse HEAD` (that's this
  branch's own commit, not the code being audited) or the PR's eventual merge commit
  (for skills that modify the audited code itself — e.g. perf-audit, test-audit — the
  merge commit contains the *fix*, not the pre-fix state a finding describes). Capture
  this before the branch is deleted.
- **PR URL**: from the `ship` skill's own reported result, once it completes.

1. Build a JSON summary: date (YYYY-MM-DD), the `commit_sha` above, the PR URL, agent
   count, the scope actually covered, and every finding (location, claim, correct value,
   severity, category, whether auto-fixed). Example:
   ```json
   {
     "type": "run",
     "date": "2026-07-10",
     "commit_sha": "abc1234...",
     "pr_url": "https://github.com/stphung/quest/pull/999",
     "agent_count": 6,
     "scope": ["AGENTS.md", "src/combat/AGENTS.md"],
     "findings": [
       {
         "location": "src/combat/AGENTS.md:42",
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
   scripts/audit-eval-log.sh doc-audit /tmp/doc-audit-run.json
   ```
3. Check the threshold:
   ```bash
   scripts/audit-eval-check.sh doc-audit
   ```
   If it prints `TRIGGER`, invoke the `meta-audit` skill for `doc-audit` next. If it
   prints `SKIP: n/5`, nothing further to do.
4. Commit the updated history log on a small new branch and land it on `main` via the
   same branch, PR and `ship` skill convention used for the audit fix itself — this file lives in
   the main repo and needs its own merge to become visible to future runs.
