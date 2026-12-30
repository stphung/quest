## Context

Zone 50 is the last zone, and it already needs all 28 Woven Patterns and Ascension X. The Loom keeps paying Prestige Ranks after that with nothing to aim at. The owner wanted an ending that is live for every player and can be watched again, with the hero free to keep playing.

## Decisions

**The ending spends nothing.** `vessel::can_launch` holds the four conditions, so other clients have one query for "is the Vessel ready". The 250,000 ranks are a threshold. `departure_available` adds "or already watched", so a watched departure stays available after the ranks are spent.

**One saved field, `vessel_departure_seen`.** Only Enter on the fifth scene sets it and asks for a save, once. Esc at any scene leaves it unset. The signal has its own field, and both survive prestige and Ascension.

**Whispers stop at the first full watch.** They exist to keep the Vessel in mind during the climb to 250,000 ranks.

**The departure covers the terminal, and the save status keeps its corner.** The scene marker “N / 5 — Heading” sits at the top left because the save status is drawn over every screen at the top right. The keys sit on the second row from the bottom.

**`[V]` in the key hints.** The hero panel row appears from the large layout up only, so medium terminals would have no sign of the key.

**The signal message has a compact layout.** At 40 columns the full message is cut off, including its keys.

**The account loader skips names it does not know.** An account file names each unlock by its ID, and one unknown ID failed the whole file, which starts the account over. `known_achievements` and `known_title` leave out unknown unlocks, progress entries and the chosen title. Unknown counters were already ignored. A player can go back to an older version, and the list of achievements can change.

## Options turned down

- *Spend the ranks and reset, like a prestige.* The player would pay 250,000 ranks for five scenes and have little left to do.
- *End the game after the departure.* The owner wants players to keep playing.
- *A confirmation before the scenes.* Nothing is lost, so there is nothing to confirm.

## How it should feel

The signal after Zone 50 is a promise, and the whispers keep it in mind for the long climb to 250,000 ranks. The Vessel screen is honest about what Enter does: “Nothing is spent. Your hero stays here and plays on.” The departure is a quiet reward that can be shown to someone else later.

The ready screen at 40 columns by 16 rows:

```
┌ ✦ The Vessel ✦ ──────────────────────┐
│                                      │
│      ✓ 28 / 28 Woven Patterns        │
│            ✓ Ascension X             │
│         ✓ Zone 50 conquered          │
│        ✓ P300,000 / 250,000          │
│                                      │
│  ████████████████████████████  READY │
│                                      │
│      [Enter] Watch the departure     │
│   Nothing is spent. Your hero stays  │
│          here and plays on.          │
│             [Esc] Not yet            │
│                                      │
│                                      │
└──────────────────────────────────────┘
```

## Modules and checks

Touched: `vessel` (`mod.rs` and `departure.rs`), `core` (state, save form, whisper stage), `achievements` (loader), `character` (save data), `input`, `main_helpers`, `ui` (Vessel scene, departure, hints, hero panel), `bin/mkstate`.

Checks from [Checks by change](../../../../scripts/README.md#checks-by-change): `cargo test overlay_snapshot`, `cargo test snapshot`, `cargo test input::replay_tests`, `cargo test --test save_compat_tests --test character_tests`, `cargo test --test achievement_tests`, `cargo test --test game_tick_tests`, `cargo test --test vessel_launch_gate_test`, the progression check and `make check`. The real game was driven with `drive-game` at 120x40, 80x24 and 40x16 for a ready hero, a hero with the signal only, a hero without it and a hero who watched the departure.

## Risks and open questions

- **Players meet the Vessel without the signal message.** A hero whose save already records the signal gets the hero panel row, the hint and the whispers, and the message is not shown again.
- **Unreal's bridge has to follow at its next pin update.** A follow-on issue in that repository lists every call site.
- **The Eternal Weave says “the world needs you to leave it” at 250,000 ranks.** It reads as story, and the Vessel screen says plainly that the hero stays.
- **What follows Act I** is open.
