# Achievements and titles

Trace [achievement rules](../../openspec/specs/achievements/spec.md) from a gameplay event or key press to [unlock](unlock.rs), notifications and [account persistence](persistence.rs).

- Add a stable `AchievementId` in [types](types.rs), an entry in [ALL_ACHIEVEMENTS](data.rs), then a [milestone](milestones.rs) or [handler](handlers.rs). Wire it into [tick stages](../core/tick_stages.rs) or the [input path](../main_helpers/achievements.rs). Test the threshold and repeated events.
- Keep unlocking idempotent. Check the account score, modal queue, ticker and save flag. Loading a hero can sync achievements without replaying ticker entries.
- Add title grants in [titles](titles.rs). Validate the selected title on load. Save only the selection from the start screen so debug unlocks cannot leak into the account.

**Verify** with `cargo test --test achievement_tests`. Run snapshots for browser or notification changes and compatibility tests for persistence.
