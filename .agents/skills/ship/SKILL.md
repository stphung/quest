---
name: ship
description: Push branch, create PR with automerge, and watch until merged. Use for explicit ship requests or the scoped fixes and logs of a user-requested named audit. Generic push, merge or land requests do not invoke this skill.
---

# Ship

Check [audit permissions](../../../scripts/README.md#audit-permissions) before shipping audit work.

Push the current branch, create a squash-merge PR, enable automerge, and watch CI until it merges. Fix any issues that arise.

## Prerequisites

- Current branch is NOT main (must be on a feature/fix branch)
- All changes are committed (no uncommitted work)
- `gh` CLI is authenticated

## Steps

1. **Validate state**
   ```bash
   git status -s          # Must be clean
   git branch --show-current  # Must not be main
   ```
   If on main, abort with a message. If there are uncommitted changes, warn the user.

2. **Push branch**
   ```bash
   git push -u origin HEAD
   ```

3. **Create PR**
   - Use `git log main..HEAD` to understand all commits on the branch
   - Generate a concise PR title (under 70 characters) and body summarizing the changes
   - Create the PR:
     ```bash
     gh pr create --title "..." --body "..."
     ```

4. **Enable automerge**
   ```bash
   gh pr merge <number> --auto --squash
   ```

5. **Follow it until it merges**

   Run this in the background if your agent wakes you when a background command exits. If it doesn't, keep waiting on the command until it does:
   ```bash
   .agents/skills/ship/scripts/follow.sh pr <number>
   ```
   Don't use `gh run watch` for this. It follows one CI run, so it misses a PR that starts to conflict because something else merged.

6. **Fix whatever stopped it, then go back to step 5**

   The last line starts with `RESULT:` and says what happened.

   | Exit code | Meaning | What to do |
   |---|---|---|
   | 0 | Merged | Report release status in step 7 |
   | 2 | Closed without merging | Find out why, and tell the user |
   | 3 | Conflicts with main | `git fetch origin && git merge origin/main`, resolve, rerun the affected checks, push |
   | 4 | A check failed | Read `gh run view <run-id> --log-failed`, fix the cause, commit, push. Rerun without a fix only if the job never started |
   | 5 | Timed out | Look at what it was waiting for before you run it again |
   | 6 | Green but not merging | Check that auto-merge is on, the PR isn't a draft, and no review is required |

   Before you resolve a conflict, check whether the work already landed through another PR. If main has all of it, close the PR with a comment that says where it landed, and close its issue.

7. **Report publication separately**

   Verify the merge on main. Check main CI and Release once for that merge. Report pending CI as awaiting checks. Only a successful push run for the current main commit permits packaging. A queued or failed Mac build holds publication for all platforms. It does not block CI or completion of the merge task.

   ```bash
   MERGE_SHA=$(gh pr view --json mergeCommit --jq '.mergeCommit.oid')
   git fetch origin main && git merge-base --is-ancestor "$MERGE_SHA" origin/main
   gh run list --workflow ci.yml --event push --commit "$MERGE_SHA" --limit 1 --json status,conclusion,url
   gh run list --workflow release.yml --event workflow_run --commit "$MERGE_SHA" --json displayTitle,headSha,status,conclusion,url \
     --jq 'map(select(.displayTitle == ("Release " + .headSha))) | .[:1]'
   ```

   Only when asked to follow publication, run `.agents/skills/ship/scripts/follow.sh release`. It follows the newest release and retries jobs that never got a runner up to five times.

## Stacked PRs

If one PR contains another's commits, enable auto-merge only on the first. Whichever merges first makes the other conflict, because squash merging drops the shared history. After the first merges, merge main into the second and then enable auto-merge on it.

## Output

Report the PR URL, merge commit and release status. Include the run URL when available.
