## ADDED Requirements

### Requirement: Computer opponents reply the same on every machine

In Chess, Nine Men's Morris, Gomoku and Go, the computer SHALL stop its search after a set depth, or a set number of positions or random games. It SHALL NOT stop because of the time that has passed. The tier and the game's random numbers decide the reply, never the speed of the machine.

#### Scenario: Same position on a slow machine

- **WHEN** two machines of different speeds reach the same position on the same tier with the same random numbers
- **THEN** the computer plays the same move on both

## MODIFIED Requirements

### Requirement: Play Nine Men's Morris against the computer

Morris SHALL have 24 points in 16 lines of three. Each side starts with 9 pieces. Starting with the player, the sides SHALL take turns placing one piece on an empty point. After all 18 placements, each turn moves one piece to an empty neighboring point. With exactly 3 left, a side can fly to any empty point. Enter places, picks up, moves or takes a piece at the cursor. The computer waits 1 to 3 seconds before moving and again before taking a piece.

#### Scenario: Choose a Morris opponent

- **WHEN** the player starts Morris
- **THEN** the tier sets the computer's search and rewards as shown

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Positions the computer looks at before each move | 50 | 100 | 500 | 5,000 |
| Chance that it plays a random legal move instead | 65% | 0% | 0% | 5% |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

#### Scenario: The computer plans its own capture

- **WHEN** the computer looks ahead at a move that fills one of its lines, or one of the player's
- **THEN** it counts taking a piece as part of that move
- **AND** it expects the side that filled the line to take the piece that helps that side most

#### Scenario: The computer avoids going around in circles

- **WHEN** the computer is ahead, and a move would bring back one of the last 40 positions since a piece was last placed or taken
- **THEN** its search counts that move as a draw, so it prefers one that keeps the lead

#### Scenario: Flying with the last three pieces

- **WHEN** all pieces have been placed and the player selects one of only three left
- **THEN** the game announces that the player can fly to any empty point, even one across the board

### Requirement: Choose a reply in Gomoku

The computer SHALL complete five if possible. Failing that, it SHALL block the player's immediate win if one is available. Otherwise it searches the 18 most promising points that share a possible five with a stone, and 12 for each later move. It chooses at random between equally good moves.

#### Scenario: Choose a Gomoku opponent

- **WHEN** the player starts Gomoku
- **THEN** the tier sets the computer's search, its wait before each move and the rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Positions the computer looks at before each move | 100 | 200 | 1,000 | 5,000 |
| Fours in a row it plans to force a win | 0 | 0 | 2 | 8 |
| Chance that it plays any of the 18 points instead | 20% | 10% | 6% | 4% |
| Wait before its move (seconds) | 0.9 | 1.1 | 1.3 | 1.5 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |

#### Scenario: Computer blocks a four

- **WHEN** the player has four stones side by side with one end open, and the computer cannot complete five itself
- **THEN** the computer places its stone on the open end

#### Scenario: Master forces a win with fours

- **WHEN** a Master computer can win by making one four after another, each of which the player has to block, and its random move does not come up
- **THEN** it plays the first of them, as long as the win takes at most 8 fours
- **AND** it spends at most 1 in 5 of its positions on this check before its normal search
