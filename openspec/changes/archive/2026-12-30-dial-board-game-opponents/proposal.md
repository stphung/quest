## Why

The computer opponents were slow and hard to tune. In Chess, Morris and Gomoku they search inside the 100 ms tick, and a Master move could hold up the game for several ticks. In Go, a Master move took about 25 seconds. Difficulty in Morris and Gomoku was one number, the moves to look ahead, and each step up made the search several times slower.

## What Changes

- Chess and Go keep the same opponent, move for move, on a faster board.
- Morris and Gomoku get new searches. They stop after a set number of positions, so a move costs about the same at any point in a game.
- Each Morris and Gomoku tier is one row of dials: positions to look at, the chance of a random move and, in Gomoku, how many fours in a row it plans.
- In Morris, the computer no longer goes around in circles when it is ahead.

## Capabilities

### Modified Capabilities

- `challenges`: how the computer picks a move in Morris and Gomoku, and what each tier sets.

## Balance

Each tier is set to play about as well as it did before, measured against the old opponent and a simulated casual player. Rewards and waits stay the same. The [design](design.md#how-hard-each-tier-is) has the numbers. Morris games that used to go on forever now end, mostly in a loss for the casual player.

## Non-goals

- Making any tier harder.
- New dials for Chess and Go. Chess keeps its depth and Go its number of random games.
- Changing rules, rewards, waits or how the games look.
