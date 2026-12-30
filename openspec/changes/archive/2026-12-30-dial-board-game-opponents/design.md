## Context

The game loop calls the computer opponent once per 100 ms tick. Chess, Morris and Gomoku search inside that tick, so a slow move freezes the whole game. Go searches on its own thread, so a slow move only makes the player wait. Morris and Gomoku set difficulty by moves to look ahead, and a move could take 200 times longer in one position than in another.

## Decisions

**Count positions, not moves ahead or time.** The search goes one move deeper each round until it has looked at the number of positions the tier allows. That bounds the slowest move, gives the same reply on every machine and lets difficulty change in small steps. A time limit was turned down because the computer would play worse on a slow machine and tests could not repeat a game.

**Slips are a dial of their own.** A search this quick rarely loses to a casual player, even on the lowest settings. The chance of a random move sets how often someone can win. In Gomoku a slip still picks one of the 18 most promising points and never misses a five, so it looks like a mistake rather than a joke.

**Keep Chess and Go move for move.** Both already had a good difficulty curve. Chess now searches on bit sets instead of copying the `chess-engine` board, and Go tracks groups and their free points instead of finding them again for every move. Tests compare both with the plain rules.

**Morris remembers the last 40 positions.** Morris has no draw. Without the memory, 118 of 600 games between Master and Journeyman settings, with slips off, had no winner after 300 moves. With it, 53 did.

**Gomoku looks for fours first.** A four forces the reply, so a chain of them is cheap to follow and reaches much further than the normal search. Journeyman plans 2 and Master 8.

Turned down:

- A stronger Go search. The one we tried beat the current Novice 58 to 2 with only 10 random games per move, so it could not be matched to the current tiers.
- Stopping the old searches early at the top level only. It saved less than half of the time.
- Searching Chess, Morris and Gomoku on another thread, as Go does. At a few milliseconds there is nothing left to hide.

Modules: `src/challenges/{chess,go,gomoku,morris}`. Checks: `cargo test challenges`, `cargo test snapshot_all_minigames`, `cargo test input::replay_tests` and `make check`. After changing a dial, run `cargo test --release --test board_game_tiers -- --ignored --nocapture`.

## How fast it is

Milliseconds for one computer move, measured on an Apple silicon laptop with old and new code on the same positions, one search at a time.

| | Before: P50 | P90 | P99 | Slowest | After: P50 | P90 | P99 | Slowest |
|---|---|---|---|---|---|---|---|---|
| Chess Novice | 0.01 | 0.50 | 0.74 | 1.1 | 0.01 | 0.04 | 0.05 | 0.07 |
| Chess Apprentice | 0.42 | 0.71 | 0.95 | 1.1 | 0.03 | 0.05 | 0.06 | 0.08 |
| Chess Journeyman | 7.3 | 19 | 27 | 30 | 0.11 | 0.21 | 0.37 | 0.51 |
| Chess Master | 81 | 253 | 413 | 502 | 0.49 | 1.2 | 3.0 | 3.5 |
| Morris Novice | <0.01 | 0.04 | 0.25 | 1.3 | <0.01 | 0.01 | 0.01 | 0.09 |
| Morris Apprentice | 0.09 | 0.51 | 7.7 | 20 | 0.01 | 0.01 | 0.02 | 0.04 |
| Morris Journeyman | 0.42 | 3.1 | 24 | 419 | 0.04 | 0.06 | 0.07 | 0.09 |
| Morris Master | 1.9 | 25 | 291 | 435 | 0.42 | 0.53 | 0.61 | 0.68 |
| Gomoku Novice | 1.6 | 1.7 | 1.8 | 1.8 | 0.03 | 0.04 | 0.05 | 0.06 |
| Gomoku Apprentice | 5.4 | 7.6 | 10 | 13 | 0.07 | 0.08 | 0.09 | 0.11 |
| Gomoku Journeyman | 34 | 54 | 64 | 88 | 0.20 | 0.24 | 0.28 | 0.29 |
| Gomoku Master | 87 | 173 | 268 | 360 | 0.76 | 1.2 | 1.4 | 1.4 |
| Go Novice | 803 | 916 | - | 942 | 6.2 | 6.6 | 12 | 15 |
| Go Apprentice | 2,862 | 4,357 | - | 4,415 | 24 | 27 | 28 | 28 |
| Go Journeyman | 10,577 | 12,088 | - | 12,088 | 96 | 104 | 137 | 137 |
| Go Master | 24,674 | 34,326 | - | 34,326 | 245 | 257 | 259 | 259 |

The old Go code was too slow for a P99: Novice has 31 samples, and the other tiers have 12, 8 and 6.

## How hard each tier is

A simulated casual player shows how often someone could win. In Morris the casual player is the old Apprentice with one random move in four. In Gomoku it is the old Novice with one in ten. The last column plays the new tier against the old one, and counts a game without a winner as half.

| | Casual player wins: before | After | New tier against old |
|---|---|---|---|
| Morris Novice | 87.3% | 88.3% | 54% |
| Morris Apprentice | 6.3% | 6.5% | 62% |
| Morris Journeyman | 2.5% | 2.3% | 72% |
| Morris Master | 3.3% | 1.9% | 69% |
| Gomoku Novice | 29.8% | 28.1% | 57% |
| Gomoku Apprentice | 13.8% | 14.3% | 54% |
| Gomoku Journeyman | 5.0% | 6.7% | 66% |
| Gomoku Master | 4.2% | 5.0% | 50% |

The new Morris tiers score above 50% mainly because they finish games that the old ones left open.

## Risks

- The casual player is a program. Real players may find a tier easier or harder than it suggests. The dials are there to fix that.
- The gap between Morris Novice and Apprentice is wide, and was before. At 200 positions and a slip chance of 20%, the casual player won 17% of games, which would sit between them.
