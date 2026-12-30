# Diagnostics and updates

Check [diagnostics](../../openspec/specs/diagnostics/spec.md) and [self-update](../../openspec/specs/self-update/spec.md) before changing platform behavior.

- [check_update_info](updater.rs) runs in the background from [main](../main.rs). [Start-screen scheduling](../main_helpers/update.rs) owns jitter. Trace the CLI separately through `run_update_command`. Preserve backups and failure recovery.
- Check [build metadata](build_info.rs) across updates, key hints, reports and logs. Keep debug actions in [the debug menu](debug_menu.rs), with key handling and drawing in their own modules.
- Use [FakeDesktop](bug_report.rs) to assert `opened()` and `copied()` in tests. Use `FakeDesktop::unavailable()` to reach fallbacks. Never open real links or replace the clipboard during tests.

**Verify** with `cargo test utils` and input replay for keys. Check visible changes with snapshots.
