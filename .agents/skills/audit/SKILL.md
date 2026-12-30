---
name: audit
description: Run all audit skills — perf-audit, test-audit, doc-audit, wiki-audit, dependency-audit — in parallel on isolated worktrees. Use when you want a full project health check or before a release.
---

# Full Audit

Check [audit permissions](../../../scripts/README.md#audit-permissions) first. Apply the publishing steps below only to an authorized run.

Run all 5 audit skills in parallel on isolated git worktrees for a comprehensive project health check.

## When to Use

- Before a release
- After landing a large feature
- Periodic health check
- When asked to "audit everything" or "full audit"

## Process

Launch all 5 audit skills simultaneously, each on its own worktree. Ship each repository fix independently. For `wiki-audit`, follow its direct wiki push and separate run log PR instructions throughout.

### Parallel Launch

Make a worktree and branch for each audit, from the repo root:

```bash
git fetch origin main
for name in perf-audit test-audit doc-audit wiki-audit dependency-audit; do
  git worktree add ".worktrees/$name" -b "$name-$(date +%Y%m%d)" origin/main
done
```

Then start 5 subagents at the same time, one per worktree. Each needs to edit files, run commands and push without asking for approval. Each agent prompt should:

1. Read its corresponding skill file from the repo (e.g., `.agents/skills/perf-audit/SKILL.md`)
2. Follow the skill instructions exactly
3. Commit fixes on the worktree's branch, push, create a PR with automerge, and wait for merge
4. Return a summary of findings and the PR URL

```
Agent 1 — perf-audit   → Read .agents/skills/perf-audit/SKILL.md, execute it fully
Agent 2 — test-audit   → Read .agents/skills/test-audit/SKILL.md, execute it fully
Agent 3 — doc-audit    → Read .agents/skills/doc-audit/SKILL.md, execute it fully
Agent 4 — wiki-audit   → Read .agents/skills/wiki-audit/SKILL.md, execute it fully
Agent 5 — dependency-audit → Read .agents/skills/dependency-audit/SKILL.md, execute it fully
```

**Important**: Resolve overlapping edits before each PR merges. Worktrees isolate local changes only.

### Agent Prompt Template

Each agent should receive a prompt like:

> You are running a full audit of the Quest codebase. Read the skill file at `.agents/skills/{name}/SKILL.md` and follow its instructions completely. Work only in the git worktree at `{absolute path}`, and run every command from there.
>
> Key requirements:
> - Follow every phase described in the skill file
> - Use the branch that is already checked out there, `{name}-YYYYMMDD`
> - Commit all changes with a descriptive message
> - Push the branch and create a PR with automerge enabled (`gh pr merge --auto --squash`)
> - Wait for CI to pass and the PR to merge
> - If CI fails, fix the issues and push again
> - Return: (1) summary of findings, (2) fixes applied, (3) PR URL and merge status

## Output

After all 5 agents complete, remove the worktree of each audit whose PR merged (`git worktree remove .worktrees/<name>`). For `wiki-audit`, first check that `status --porcelain`, `log --branches --not --remotes --oneline` and `stash list` all print nothing when run with `git -C .worktrees/wiki-audit/quest.wiki`, because removing the worktree deletes its wiki clone. Then compile and report a summary table:

| Audit | Findings | Fixes | PR | Status |
|-------|----------|-------|----|--------|
| perf-audit | ... | ... | #N | merged/pending |
| test-audit | ... | ... | #N | merged/pending |
| doc-audit | ... | ... | #N | merged/pending |
| wiki-audit | ... | ... | #N | merged/pending |
| dependency-audit | ... | ... | #N | merged/pending |
