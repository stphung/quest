## 1. Document the existing game

- [x] 1.1 Check the large-number, clock, combat display and challenge result examples against their calculations and tests.
- [x] 1.2 Correct the main loop, hero progression, combat and zone descriptions.
- [x] 1.3 Check item drops, challenges, achievements, fishing and dungeons, including rewards and timing.
- [x] 1.4 Reconcile the late-game systems, including which timers run during a surge, time away and a crossing.
- [x] 1.5 Check the player interface, save lifecycle, updates, diagnostics and simulator assumptions.

## 2. Verify the documentation

- [x] 2.1 Fold the additions into the current specs. Check references, numeric examples, requirement length and scenarios.
- [x] 2.2 Run strict OpenSpec validation and check the diff for whitespace and unintended changes.
- [x] 2.3 Run `cargo test --test save_compat_tests`, `cargo test --test character_tests --test history_tests` and `cargo test --bin quest minigame_result_tests`.
- [x] 2.4 Run `make check` and review any skipped checks.
