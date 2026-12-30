#!/usr/bin/env bash
# Follow a PR until it merges, or main's release build until it publishes.
# Exits as soon as something needs fixing, and says what.
#
#   follow.sh pr <number>    0 merged       2 closed unmerged   3 conflicts with base
#                            4 check failed 5 timed out         6 green but not merging
#   follow.sh release        0 published    4 CI/build failed      5 timed out
#
# POLL (seconds, default 30) and MAX_MINUTES (default 90) can be overridden.
set -uo pipefail

poll=${POLL:-30}
deadline=$((SECONDS + ${MAX_MINUTES:-90} * 60))
last=""

say() { [ "$1" = "$last" ] || echo "$(date +%H:%M:%S) $1"; last=$1; }
finish() { echo "RESULT: $2"; exit "$1"; }
wait_or_stop() { [ "$SECONDS" -lt "$deadline" ] || finish 5 "timed out; last seen: $last"; sleep "$poll"; }

follow_pr() {
    local pr=$1 state mergeable status auto checks failed pending stuck=0
    while true; do
        # A failed request is retried on the next pass, never read as a result.
        if ! read -r state mergeable status auto < <(gh pr view "$pr" \
            --json state,mergeable,mergeStateStatus,autoMergeRequest \
            --jq '"\(.state) \(.mergeable) \(.mergeStateStatus) \(.autoMergeRequest != null)"' 2>/dev/null); then
            say "could not read PR #$pr, retrying"; wait_or_stop; continue
        fi
        case $state in
            MERGED) finish 0 "PR #$pr merged" ;;
            CLOSED) finish 2 "PR #$pr was closed without merging" ;;
        esac
        # Checked before CI: a conflicting PR never merges, however green it is,
        # and GitHub starts no new CI runs for it.
        [ "$mergeable" = CONFLICTING ] && finish 3 "PR #$pr conflicts with its base branch"

        # Exits non-zero while checks are pending or failed, so read the output instead.
        checks=$(gh pr checks "$pr" --json name,bucket --jq '.[] | "\(.bucket)\t\(.name)"' 2>/dev/null)
        failed=$(awk -F'\t' '$1 == "fail" || $1 == "cancel" { print $2 }' <<<"$checks" | paste -sd, -)
        pending=$(awk -F'\t' '$1 == "pending" { print $2 }' <<<"$checks" | paste -sd, -)
        [ -n "$failed" ] && finish 4 "PR #$pr has failed checks: $failed"

        if [ -n "$checks" ] && [ -z "$pending" ] && [ "$mergeable" = MERGEABLE ]; then
            # Allow a few passes for auto-merge to act on the last check.
            stuck=$((stuck + 1))
            [ "$stuck" -ge 6 ] && finish 6 "PR #$pr is green but not merging (status $status, auto-merge $auto)"
        else
            stuck=0
        fi
        say "PR #$pr $mergeable/$status, waiting on: ${pending:-the merge}"
        wait_or_stop
    done
}

# Start with main CI so a previous release cannot look like success while checks run.
follow_release() {
    local id sha status conclusion bad unassigned reruns=0
    while true; do
        if ! read -r id sha status conclusion < <(gh run list --branch main --workflow ci.yml --event push \
            --limit 1 --json databaseId,headSha,status,conclusion \
            --jq '.[] | "\(.databaseId) \(.headSha) \(.status) \(.conclusion)"' 2>/dev/null); then
            say "could not read main's CI runs, retrying"; wait_or_stop; continue
        fi
        if [ "$status" != completed ]; then
            say "waiting for main CI run $id for ${sha:0:7}"; wait_or_stop; continue
        fi
        [ "$conclusion" = success ] || finish 4 "main CI run $id for ${sha:0:7} ended as $conclusion"
        # A superseded CI run can also trigger a skipped workflow on this main tip.
        if ! read -r id status conclusion < <(gh run list --workflow release.yml --event workflow_run \
            --commit "$sha" --json databaseId,status,conclusion,displayTitle,headSha \
            --jq 'map(select(.displayTitle == ("Release " + .headSha))) | .[:1][] | "\(.databaseId) \(.status) \(.conclusion)"' 2>/dev/null); then
            say "waiting for Release for ${sha:0:7}"; wait_or_stop; continue
        fi
        if [ "$status" = completed ]; then
            if [ "$conclusion" = success ]; then
                gh release view "build-$sha" --json url --jq .url 2>/dev/null \
                    && finish 0 "release for ${sha:0:7} is published"
                finish 4 "run $id passed but release build-$sha is missing"
            fi
            # Jobs GitHub never found a runner for are safe to retry; real failures are not.
            bad=$(gh api "repos/{owner}/{repo}/actions/runs/$id/jobs" \
                --jq '[.jobs[] | select(.conclusion == "failure" or .conclusion == "cancelled")] | length' 2>/dev/null)
            unassigned=$(gh api "repos/{owner}/{repo}/actions/runs/$id/jobs" \
                --jq '[.jobs[] | select(.conclusion == "cancelled" and (.runner_name // "") == "")] | length' 2>/dev/null)
            if [ "${bad:-0}" -gt 0 ] && [ "$bad" = "$unassigned" ] && [ "$reruns" -lt 5 ]; then
                reruns=$((reruns + 1))
                say "run $id: $bad job(s) never got a runner, retry $reruns of 5"
                gh run rerun "$id" --failed || finish 4 "could not rerun $id"
            else
                finish 4 "release run $id for ${sha:0:7} ended as $conclusion"
            fi
        else
            say "release run $id for ${sha:0:7} is $status"
        fi
        wait_or_stop
    done
}

case "${1:-}" in
    pr) follow_pr "${2:?PR number required}" ;;
    release) follow_release ;;
    *) sed -n '2,10p' "$0"; exit 64 ;;
esac
