## Context

The changes to dates, large ranks and combat displays left a few rules implicit. A player can see three different measures of power, and a maintainer can read the same time in several formats. Treating those values as interchangeable would produce incorrect examples.

## Goals and scope

Describe the rules a player can observe and the data a save must preserve. Keep past proposals and designs as historical records. No changes to the Rust modules or the balance of the game are needed.

## Decisions

- Use the calculations in `core`, `character` and `combat` for progression. Check the display separately in `ui`. Damage per second in a fight, the Power Level in the stats panel and the comparison used by `items` answer different questions.
- Check the result screens against `challenges` and the input handlers. What the player sees on a win and when the game pays it are separate steps.
- Follow the saved values through the character, Deep, Vessel and history loaders. A time zone change must leave elapsed time intact, and saving a large rank must preserve its value.
- Add a requirement where the behavior had no home. Correct examples of existing rules alongside those rules so future readers have one place to check.
- Keep the requirement short enough for both the pinned OpenSpec CLI and the stricter length checks in version 2.1. Separate rules that can change independently. Put longer tables in a scenario that identifies the input and the expected row or result.
- Link to the owning capability for details. For example, `zones` gives the gates, `combat` gives enemy stats and `balance-verification` distinguishes the highest zone a simulation opens from the highest it actually reaches.

## Risks and verification

A comment or an old example can outlive its implementation. Compare them with the paths the running game uses and the tests for each case. Where the code still violates an intended rule, describe the discrepancy as a known gap.

For example, the prestige input handler can lose eligibility between the question and confirmation. A replay opened the question at level 10 and P0, gave the hero a passive rank and confirmed with and without the Haven Vault. Both paths kept the run but advanced the Deep generation and requested a prestige snapshot. The Vault also remembered the submitted selection. Keep that discrepancy with the confirmation rule.

Check the document links and run `openspec validate --specs --strict` with the pinned CLI and version 2.1. Run `cargo test --test save_compat_tests`, `cargo test --test character_tests --test history_tests`, `cargo test --bin quest minigame_result_tests` and `make check`.

## Verification notes

The review used the game at `b5a6672`. Both OpenSpec 1.5.0 and 2.1.0 passed strict validation. The targeted tests, `make check-full` and `make check` passed, with all six repository checks enabled.

Ten additional checks ran in a disposable copy. For reproducible boundary cases, advance timers in 100 ms steps from zero, compare the same fight at 40×16, 60×24, 80×30 and 160×45, and place a pipe at row 8 to test each flight difficulty. The Apprentice Runic Lights generator produced an all-dark board with a fresh ChaCha8 seed of 4009. For Invoke Challenge, leave 11 of the 14 types pending and trigger a discovery either just before payment or just before choosing.
