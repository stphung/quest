## 1. End Act I at the departure

- [x] 1.1 Record the signal at the first Zone 50 final boss kill and whisper until the departure is watched.
- [x] 1.2 Open the Vessel screen for every hero with the signal and offer the departure when the Vessel is ready.
- [x] 1.3 Play the five scenes without spending anything. Save the first full watch.
- [x] 1.4 Name `[V]` in the key hints. Fit the signal message and the Vessel screen at 40x16.

## 2. Saves

- [x] 2.1 Add `vessel_departure_seen` to the hero, `false` by default.
- [x] 2.2 Skip achievement names the game does not know when loading an account file.

## 3. Specs and guides

- [x] 3.1 Add `vessel` and update `terminal-interface`, `persistence` and `achievements`.
- [x] 3.2 Update the guides, decisions, skills and the fixture generator's flags.

## 4. Checks

- [x] 4.1 `cargo test overlay_snapshot`, `cargo test snapshot` and `cargo test input::replay_tests`, with every snapshot diff read.
- [x] 4.2 `cargo test --test save_compat_tests --test character_tests --test achievement_tests --test game_tick_tests --test vessel_launch_gate_test`.
- [x] 4.3 Drive the real game for a ready hero, a hero with the signal only, a hero without it and a hero who watched the departure.
- [x] 4.4 The progression check.
- [x] 4.5 `make check`.
