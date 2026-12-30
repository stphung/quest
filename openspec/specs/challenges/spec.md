# Challenge minigames

## Purpose

Players can take on optional games of skill while their heroes keep adventuring. The [challenge table](#scenario-an-empty-menu-gives-every-game-a-chance) lists the odds of each game and links its menu title to the controls, rules and rewards.

## Requirements

### Requirement: Offer fourteen minigames

All 14 minigames SHALL share the discovery rules, menu, four difficulties, reward system and forfeit confirmation below. Only one can be active at a time. In a game with a cursor, the arrow keys SHALL move it.

#### Scenario: Roster size

- **WHEN** the available challenge types are listed
- **THEN** there are exactly 14, each with the shared rules
- **AND** the roster is Chess, Nine Men's Morris, Gomoku, Minesweeper (Trap Detection), Rune Deciphering, Go, Serpent's Path (Snake), Skyward Gauntlet (Flappy Bird), Containment Breach (JezzBall), Sigil Surge (Runic Shift), Sigil Matrix (Sudoku), Shard Fusion, Runic Lights and Vault Warden

#### Scenario: Only one active minigame

- **WHEN** a minigame is already active
- **THEN** no second minigame can be started and no new challenge can be discovered until the active one ends

### Requirement: Discover challenges during idle play

Each eligible tick SHALL have a base discovery chance of 0.000014, about once every two hours. The hero must currently hold at least 1 Prestige Rank. Spending back down to 0 stops discovery. No roll occurs during a dungeon, fishing session, active minigame, Chrono Surge or time away. Invoke Challenge is a separate purchase (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Below the prestige gate

- **WHEN** a character at Prestige Rank 0 plays for any length of time
- **THEN** no challenge is ever discovered

#### Scenario: Blocked by a competing activity

- **WHEN** the character is in a dungeon, fishing, or already in an active minigame
- **THEN** the per-tick discovery roll is skipped and no new challenge is discovered

#### Scenario: Eligible character discovers over time

- **WHEN** a character at Prestige Rank 1 or higher is idle-battling and not otherwise occupied
- **THEN** each tick rolls against the base 0.000014 chance and a challenge may be added to the challenge menu

#### Scenario: Chrono Surge finds nothing

- **WHEN** a hero at Prestige Rank 20 runs a Chrono Surge of 288,000 ticks
- **THEN** no challenge is discovered during it

### Requirement: Raise discovery odds with the Library

The account's Library bonus (see [`haven`](../haven/spec.md)) SHALL multiply the per-tick chance by `1 + bonus percentage / 100`. A zero bonus leaves it unchanged.

#### Scenario: No Haven bonus

- **WHEN** the Haven discovery bonus is 0 percent
- **THEN** the effective discovery chance equals the base 0.000014

#### Scenario: Positive Haven bonus raises the rate

- **WHEN** the Haven discovery bonus is greater than 0 percent
- **THEN** the effective discovery chance is the base chance scaled up by (1 + bonus percentage / 100), producing more discoveries over time than with no bonus
- **AND** a bonus of 50 percent gives a chance of 0.000021 per tick, about one challenge every 80 minutes

### Requirement: Choose among challenges still missing from the menu

A successful discovery SHALL add one pending challenge, excluding every type already waiting. If all are waiting, it adds none. Each eligible type's chance SHALL be its weight divided by the sum of eligible weights. This favors short puzzles over longer strategy games. See [`stormglass`](../stormglass/spec.md) for choices bought through Invoke Challenge.

#### Scenario: An empty menu gives every game a chance

- **WHEN** a discovery succeeds with no pending challenges
- **THEN** all 256 weight units are in play, with the following chances rounded to one decimal place

| Title in Pending Challenges | Weight | Chance with an empty menu |
|---|---|---|
| [Rune Deciphering: Ancient Tablet](#requirement-break-the-code-in-rune-deciphering) | 30 | 11.7% |
| [Minesweeper: Trap Detection](#requirement-clear-a-trapped-floor-in-minesweeper) | 28 | 10.9% |
| [Serpent's Path](#requirement-feed-the-snake-in-serpents-path) | 22 | 8.6% |
| [Skyward Gauntlet](#requirement-fly-through-the-skyward-gauntlet) | 20 | 7.8% |
| [Sigil Surge](#requirement-clear-the-stack-in-sigil-surge) | 20 | 7.8% |
| [Shard Fusion](#requirement-merge-shards-in-shard-fusion) | 20 | 7.8% |
| [Runic Lights](#requirement-darken-every-rune-in-runic-lights) | 20 | 7.8% |
| [Containment Breach](#requirement-wall-in-the-orbs-of-containment-breach) | 18 | 7.0% |
| [Sigil Matrix: Arcane Grid](#requirement-fill-the-grid-in-sigil-matrix) | 18 | 7.0% |
| [Vault Warden](#requirement-push-the-relics-home-in-vault-warden) | 18 | 7.0% |
| [Gomoku: Five Stones](#requirement-play-gomoku-against-the-computer) | 15 | 5.9% |
| [Morris: The Millkeeper's Game](#requirement-play-nine-mens-morris-against-the-computer) | 12 | 4.7% |
| [Chess: The Hooded Challenger](#requirement-play-chess-against-the-computer) | 8 | 3.1% |
| [Go: Territory Control](#requirement-play-go-against-the-computer) | 7 | 2.7% |

#### Scenario: Weighted pick added to the menu

- **WHEN** a discovery roll succeeds and at least one roster type is not already pending
- **THEN** exactly one challenge of a type chosen by relative weight is added to the challenge menu

#### Scenario: No duplicate pending challenge

- **WHEN** a challenge type is already pending in the menu
- **THEN** automatic discovery excludes that type and cannot add a duplicate

#### Scenario: Full menu adds nothing

- **WHEN** every roster type is already pending
- **THEN** the successful roll adds no new challenge

### Requirement: Choose one of four difficulty tiers

Each challenge SHALL offer Novice, Apprentice, Journeyman and Master in ascending order, all open to every hero. Opening the detail view SHALL select Novice each time. The game starts at the chosen difficulty. Each higher tier pays a larger reward for winning the same minigame.

#### Scenario: Tier selection on accept

- **WHEN** a player opens a pending challenge's detail view and chooses a difficulty
- **THEN** the selectable options are exactly Novice, Apprentice, Journeyman, and Master, and the game starts at the chosen tier

#### Scenario: Reward increases with tier

- **WHEN** the same minigame is won at a higher tier versus a lower tier
- **THEN** the higher tier awards a greater reward

### Requirement: Accept or decline a challenge

Tab SHALL open the menu at the first pending challenge, if any. Up and Down select a challenge and Enter opens its story, difficulties and rewards. Up and Down then select a difficulty. Enter SHALL remove the challenge and start that game. D in the detail view discards it without a game or reward and closes the menu if it was the last. Neither choice needs confirmation. Esc or Tab backs out one step.

#### Scenario: Accepting starts the game

- **WHEN** the player accepts a pending challenge at a chosen difficulty
- **THEN** that challenge is removed from the menu and the corresponding minigame becomes the active minigame at that difficulty

#### Scenario: Declining discards the challenge

- **WHEN** the player declines a pending challenge
- **THEN** it is removed from the menu, no minigame starts, and no reward is granted

### Requirement: Keep challenges waiting while the hero plays on

A discovered challenge SHALL wait in the menu with no time limit. It SHALL stay there while the hero fights, fishes, explores a dungeon, or prestiges, and while the player plays another minigame. Waiting challenges and an open minigame SHALL NOT be saved, so both are gone when the hero is loaded again. [`character-roster`](../character-roster/spec.md) says how the game asks before the player leaves a hero with challenges waiting.

#### Scenario: Challenge waits for hours

- **WHEN** a challenge is discovered and the player first opens the menu 6 hours later
- **THEN** the challenge is still waiting

#### Scenario: Game closes during a minigame

- **WHEN** the game closes while a minigame is open and two other challenges are waiting
- **THEN** the next start shows no open minigame and no waiting challenge
- **AND** no reward has been paid

### Requirement: Grant the winning tier's rewards

A win SHALL pay the amounts in its game's difficulty table. Missing reward types pay zero. Prestige Ranks add to the hero's current rank with no reset. Fishing Ranks stop at the hero's current cap (see [`fishing`](../fishing/spec.md)), and each rank over it SHALL pay 1,000 Stormglass instead. A loss, draw or forfeit consumes only the challenge and pays nothing.

#### Scenario: Win grants the difficulty's reward

- **WHEN** a hero who has discovered Stormglass closes a winning result at a given difficulty
- **THEN** the Prestige Ranks, Stormglass, and Fishing Ranks defined for that difficulty are added to the character

#### Scenario: Fishing rank reward at the cap

- **WHEN** a hero who has discovered Stormglass, at fishing rank 30 without a Tier 4 Fishing Dock, wins Nine Men's Morris at Master for 1 Fishing Rank and 10,000 Stormglass
- **THEN** the fishing rank stays 30 and the win pays 11,000 Stormglass

#### Scenario: Only one of two Fishing Ranks fits

- **WHEN** the same hero wins Rune Deciphering at Master for 2 Fishing Ranks and 4,000 Stormglass at fishing rank 29
- **THEN** the fishing rank becomes 30 and the win pays 5,000 Stormglass

#### Scenario: Fishing rank reward above rank 30

- **WHEN** a hero at fishing rank 35, on an account with a Tier 4 Fishing Dock, wins Rune Deciphering at Master for 2 Fishing Ranks
- **THEN** the hero's fishing rank becomes 37

#### Scenario: Non-win grants nothing

- **WHEN** the active minigame ends in a loss, draw, or forfeit
- **THEN** Prestige Ranks, Stormglass, experience, and Fishing Ranks receive no change from the challenge

### Requirement: Convert Stormglass to XP before discovery

The menu SHALL show the currency reward, including the part paid for Fishing Ranks over the cap, as level XP until the hero discovers Stormglass. At payout, a hero who has discovered it receives the listed Stormglass. Otherwise the hero SHALL receive `(Stormglass / 10)%` of the full XP requirement for the next level, using the current level and rounding down. See [`character-progression`](../character-progression/spec.md) for when level-ups take effect.

#### Scenario: Stormglass falls back to experience before discovery

- **WHEN** a winning reward includes Stormglass but Stormglass has not yet been discovered
- **THEN** no Stormglass is granted and the character instead gains experience equal to (Stormglass / 10) percent of the next level's requirement

#### Scenario: Stormglass discovered during a game

- **WHEN** the hero starts Novice Chess before discovery and discovers Stormglass before closing the winning result
- **THEN** the currency reward pays 1,000 Stormglass and no XP

### Requirement: Explain the outcome on the result screen

A win SHALL show the reward the hero gets, with Stormglass in place of Fishing Ranks over the cap, as the menu does, and with the currency portion shown as a percentage of level XP until the hero discovers Stormglass and as Stormglass thereafter. A result that names the cause of a defeat SHALL distinguish giving up from losing in play. A score of zero alone SHALL NOT count as a forfeit.

#### Scenario: The same win before and after discovery

- **WHEN** the player wins Novice Chess
- **THEN** the result shows 100% level XP before Stormglass discovery or 1,000 Stormglass after discovery

#### Scenario: A crash before the first pipe

- **WHEN** the player crashes in Skyward Gauntlet before clearing a pipe
- **THEN** the result reports a crash with zero pipes cleared

#### Scenario: Walking away from a vault

- **WHEN** the player confirms a forfeit in Vault Warden with restarts left
- **THEN** the result says the player walked away and makes no claim that the restarts ran out

### Requirement: Pay out when the player closes the result screen

The result SHALL stay open until dismissed. The first key press starts a two-second wait, during which the game ignores more presses. The next key after the wait SHALL close the result. Only then does the game pay the reward and save a win to disk immediately. Closing the program first loses the reward.

#### Scenario: Stray keys do not skip the result

- **WHEN** a run of Serpent's Path ends while the player is still pressing keys
- **THEN** the first of those presses starts the wait, and the result stays on screen for at least 2 more seconds

#### Scenario: Win is paid on closing

- **WHEN** the hero has discovered Stormglass and the player wins Go at Master, presses a key, waits 3 seconds, and presses a key again
- **THEN** the screen closes, the hero gets 5 Prestige Ranks and 12,500 Stormglass, and the game is saved

#### Scenario: Game closed on the result screen

- **WHEN** the game is closed while a win is still on screen
- **THEN** the hero has no reward for it at the next start

### Requirement: Confirm a forfeit with Esc twice

Esc SHALL ask whether to give up. Another Esc confirms a loss with no reward. Any other key SHALL cancel the question and do nothing else. In Chess and Morris, Esc first puts down a selected piece. The next Esc asks about giving up. While the computer is thinking, the game ignores all keys including Esc.

#### Scenario: First forfeit input arms confirmation

- **WHEN** the player presses the forfeit key once on the player's turn with no piece selected
- **THEN** the game enters a pending-forfeit state and continues without a result

#### Scenario: Second forfeit input confirms the loss

- **WHEN** the player presses the forfeit key again while forfeit is pending
- **THEN** the game resolves as a loss and no reward is granted

#### Scenario: Any other input cancels the pending forfeit

- **WHEN** the player presses any non-forfeit input while forfeit is pending
- **THEN** the pending-forfeit state is cleared and the game continues without acting on that key

#### Scenario: Esc puts down a selected piece first

- **WHEN** the player has selected a knight in Chess and presses Esc
- **THEN** the knight is no longer selected and the game does not ask about giving up

### Requirement: Keep the game running behind a minigame

Fights, drops, deaths, dungeon runs, fishing, the Loom, Deep missions and autosaves SHALL continue at normal speed during a minigame. The hero can still find a dungeon or fishing spot. Only discovery of challenges, the Haven and the Soulforge SHALL stop until the result screen closes. Even the hero's death leaves the minigame running.

#### Scenario: Hero dies during a game of Go

- **WHEN** the hero dies in a fight while the player is playing Go
- **THEN** the game of Go goes on unchanged

#### Scenario: The Go opponent needs longer than its minimum delay

- **WHEN** the computer is still searching after the [Go delay](#requirement-play-go-against-the-computer)
- **THEN** play and autosaves continue while it finishes all its simulations
- **AND** the reply is played once, only if the same turn is still active

#### Scenario: Haven and challenge discovery pause

- **WHEN** a hero at Prestige Rank 12 who has not found the Haven spends an hour in Sigil Matrix
- **THEN** neither the Haven nor another challenge is discovered in that hour

### Requirement: Run four minigames in real time

Skyward Gauntlet, Serpent's Path, Containment Breach and Sigil Surge SHALL run in real time. They wait for Space to start and pause during forfeit confirmation, even on the opening page. Up also starts Skyward Gauntlet and Enter starts Containment Breach. After a delay, a frame SHALL make up at most 0.1 seconds for flight and orbs or 0.5 for snake and sigils. The other ten games have no clock. See [`terminal-interface`](../terminal-interface/spec.md) for messages during play.

#### Scenario: Nothing moves on the opening page

- **WHEN** the player accepts Serpent's Path and presses nothing for 5 minutes
- **THEN** the snake has not moved

#### Scenario: Aiming before the start

- **WHEN** the player presses arrow keys, or X in Containment Breach, on the opening page of Containment Breach or Sigil Surge
- **THEN** the cursor moves or the wall turns, and the game still waits for its start key
- **AND** the start key keeps that aim and only starts the game

#### Scenario: Aiming while asked about giving up

- **WHEN** the player presses Esc and then an arrow key on the opening page
- **THEN** the question is gone, the cursor has not moved and the game still waits

#### Scenario: Asking to give up pauses the run

- **WHEN** the player presses Esc in the middle of a run of Skyward Gauntlet
- **THEN** the character and the pipes stand still until the player answers

### Requirement: Credit the win when the result closes

Closing a winning result SHALL record the minigame and difficulty for [`achievements`](../achievements/spec.md) exactly once. Losses, draws and forfeits SHALL produce no win record.

#### Scenario: Win emits a tracking record

- **WHEN** the player closes the winning result of a minigame at a specific difficulty
- **THEN** a win record carrying that minigame's type and difficulty is emitted for achievement tracking

#### Scenario: Non-win emits no record

- **WHEN** the minigame ends in a loss, draw, or forfeit
- **THEN** no win record is emitted

### Requirement: Play Chess against the computer

The player SHALL move first as White. Enter selects a piece or moves it to a legal destination. Choosing another friendly piece switches selection. Chess SHALL allow castling and en passant and always promote a pawn to a queen. The computer SHALL wait 1.5 to 3.9 seconds before each move, plus 0.1 seconds for every 5 legal moves it has. The side delivering checkmate wins.

#### Scenario: Choose a Chess opponent

- **WHEN** the player starts Chess
- **THEN** the chosen tier sets the computer's search, chance of a random move, displayed strength and reward for checkmate

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Moves the computer looks ahead, its own included | 2 | 2 | 3 | 4 |
| Chance that it plays a random legal move instead | 50% | 0% | 0% | 0% |
| Strength shown to the player (ELO) | ~500 | ~800 | ~1,100 | ~1,350 |
| Prestige Ranks | 1 | 2 | 3 | 5 |
| Stormglass | 1,000 | 2,500 | 5,000 | 12,500 |

#### Scenario: The computer finishes a won game

- **WHEN** the computer can mate at once, and another of its moves would leave the player in stalemate
- **THEN** it mates, unless its tier's random move comes up
- **AND** in its search, stalemate and too few pieces to win count as a draw, and a mate counts for more the sooner it comes

#### Scenario: Checkmate at Master

- **WHEN** the hero has discovered Stormglass and the player checkmates the computer at Master
- **THEN** the game is won and closing the result pays 5 Prestige Ranks and 12,500 Stormglass

### Requirement: Recognize a draw in Chess

A side unable to move legally while out of check SHALL draw by stalemate. Without checkmate, the game SHALL also draw if each side has just a king, a king with one or two knights, or a king with one or two bishops. Repetition and long stretches without a capture SHALL NOT end play.

#### Scenario: Stalemate pays nothing

- **WHEN** the player's move leaves the computer without a legal move, and the computer is not in check
- **THEN** the game is a draw and pays nothing

#### Scenario: A draw with knights left

- **WHEN** a capture leaves White with a king and two knights and Black with a lone king, without checkmate
- **THEN** the game ends in a draw

### Requirement: Record each finished game of Chess

When the player closes a Chess result, the hero's Chess record SHALL count one game played and one win, loss or draw. A forfeit counts as a loss. A win also adds the Prestige Ranks earned to the hero's total from Chess. These counts reset on loading the hero.

#### Scenario: A win followed by a forfeit

- **WHEN** a hero with no Chess record wins at Apprentice, forfeits a second game and closes both results
- **THEN** the record shows two games, one win, one loss, no draws and 2 Prestige Ranks earned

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

### Requirement: Take a piece for completing a line in Morris

A side that fills a line with its pieces SHALL immediately take one enemy piece, even when two lines form at once. Only pieces outside full lines may be taken unless all enemy pieces are in full lines. After all 18 placements a side SHALL lose if it has fewer than 3 pieces or has no legal move on its turn. Morris has no draw.

#### Scenario: Piece in a full line is safe

- **WHEN** the player fills a line while the computer has one full line and two pieces outside it
- **THEN** the player can take either of those two pieces, but none from the full line

#### Scenario: Two pieces left

- **WHEN** all pieces are placed and the player takes a piece that leaves the computer with 2
- **THEN** the player wins

#### Scenario: No legal move

- **WHEN** it is the player's turn, the player has 5 pieces, and none of them has an empty neighboring point
- **THEN** the player loses

### Requirement: Play Gomoku against the computer

The player SHALL move first on a 15 by 15 board. The sides take turns placing one stone on any empty point, using Enter for the player's move. Five or more stones of one color in an unbroken row, column or diagonal SHALL win. A full board without a winner SHALL be a draw.

#### Scenario: Six in a row

- **WHEN** the player places a stone that joins two and three of the player's stones into six side by side
- **THEN** the player wins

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

### Requirement: Clear a trapped floor in Minesweeper

Enter SHALL open a cell. The first opening places traps outside that cell and its 8 neighbors. A safe cell shows the number of adjacent traps, including diagonals. A zero also opens its neighbors, spreading through more zeroes. F toggles a flag on a closed cell, keeping it closed while flagged. Opening a trap SHALL lose at once. Opening every safe cell SHALL win regardless of flags. There are no extra lives.

#### Scenario: Set up the trapped floor

- **WHEN** the player starts Minesweeper
- **THEN** the chosen difficulty sets the size, number of traps and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Columns by rows | 9 by 9 | 12 by 12 | 16 by 16 | 20 by 16 |
| Traps | 10 | 25 | 40 | 60 |
| Prestige Ranks | 0 | 0 | 0 | 1 |
| Stormglass | 500 | 1,200 | 2,500 | 6,000 |

#### Scenario: First cell is always safe

- **WHEN** the player opens the first cell of a Master board
- **THEN** neither that cell nor any cell next to it holds a trap

#### Scenario: Win without flags

- **WHEN** the player has opened all 71 cells without a trap on a Novice board and placed no flag
- **THEN** the player wins

### Requirement: Break the code in Rune Deciphering

Left and Right SHALL select a slot, Up and Down change its rune and F clear all slots. Enter submits only a complete guess. The first complete submission sets the hidden code. Guessing the entire code SHALL win, even on the last guess. Using up the guesses without solving it SHALL lose.

#### Scenario: Choose a code to decipher

- **WHEN** the player starts Rune Deciphering
- **THEN** the chosen tier sets the rune pool, code length, guess limit, repetition rule and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Different runes | 5 | 6 | 6 | 8 |
| Slots | 3 | 4 | 4 | 5 |
| Guesses | 10 | 10 | 8 | 8 |
| A rune can be in the code more than once | No | No | Yes | Yes |
| Prestige Ranks | 0 | 0 | 0 | 1 |
| Stormglass | 300 | 800 | 1,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 1 | 2 |

#### Scenario: Last guess fails

- **WHEN** the eighth guess at Master is wrong
- **THEN** the player loses

### Requirement: Report rune matches without revealing slots

Each accepted guess SHALL show counts of exact, misplaced and unmatched runes without identifying the slots. Each rune in the code counts once, with exact matches first. At Novice and Apprentice a repeated rune SHALL trigger a warning and cost no guess. Cycling a rune or submitting a valid guess clears the warning. F clears the slots but leaves the warning. The forfeit question takes priority over it.

#### Scenario: Answer to a guess

- **WHEN** the code is A, B, C, D and the player guesses A, C, E, B
- **THEN** the answer is 1 in the right slot, 2 in another slot, and 1 not in the code

#### Scenario: Repeated rune at Novice

- **WHEN** the player submits a complete guess with the same rune in two slots at Novice
- **THEN** the guess is refused and all remaining guesses are still there

#### Scenario: Ask to quit after a rejected guess

- **WHEN** the player presses Esc while the duplicate warning is visible
- **THEN** the forfeit question appears in place of the warning

### Requirement: Play Go against the computer

The player SHALL move first as Black on a 9 by 9 board. Enter places a stone and P passes. A group with no empty point directly beside it SHALL be captured. A move that leaves its own group without such a point is illegal unless it captures. When a lone stone takes one stone, the other side SHALL NOT take that lone stone straight back on its next turn.

#### Scenario: Choose a Go opponent

- **WHEN** the computer considers a move
- **THEN** it plays random games of up to 120 moves, takes the move it tried most often and uses the tier's simulation count, delay and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Random games before each move | 500 | 2,000 | 8,000 | 20,000 |
| Wait before its move (seconds) | 0.5 | 0.8 | 1.0 | 1.5 |
| Prestige Ranks | 1 | 2 | 3 | 5 |
| Stormglass | 1,000 | 2,500 | 5,000 | 12,500 |

#### Scenario: Taking back a longer chain is not a ko

- **WHEN** the computer takes one stone with a move that joins three of its stones, and their only free point is where the taken stone was
- **THEN** the player can play there at once and take all three

### Requirement: Score Go after two consecutive passes

Two passes in a row SHALL end Go. Each side SHALL score one point per stone still on the board and per empty point in areas touching only its own stones. All remaining stones count as alive, so the player must capture lost stones before passing. Captured stones score nothing. White, the computer, SHALL get 6 extra points for moving second. The higher score wins and a tie draws. The game SHALL state these rules beside the board, or below it in a narrow window.

#### Scenario: Six points for White decide the game

- **WHEN** both sides pass with 43 points for Black and 38 for White before the extra points
- **THEN** White wins with 44 and the player loses
- **AND** the result shows 43 against 38 + 6

#### Scenario: Equal scores

- **WHEN** both sides pass with 42 points for Black and 36 for White before the extra points
- **THEN** the game is a draw and pays nothing

### Requirement: Fly through the Skyward Gauntlet

The bird SHALL stay in one column on a field 50 columns wide and 18 rows high as pipes approach from the right. Space or Up makes it flap. Passing the target number of pipes in one run SHALL win. Hitting a pipe, the ceiling or the ground costs one of 3 lives. After a crash, the next run waits for a flap and starts at 0 pipes. The third crash SHALL lose the game.

#### Scenario: Crash with a life left

- **WHEN** the player crashes after 9 of 10 pipes at Novice with 3 lives
- **THEN** 2 lives are left and the next run starts from 0 pipes
- **AND** the bird waits for Space or Up before moving

#### Scenario: Crash with no life left

- **WHEN** the player crashes and has no life left
- **THEN** the player loses

### Requirement: Match the flight controls and pipe openings to difficulty

Flight SHALL advance in 16 ms steps. A flap sets upward speed before gravity applies. Gravity increases downward speed to a maximum of 0.35 rows per step. The game SHALL state how many rows the drawn opening has on a field shown in full. The bird may also overlap the pipe below by one row.

#### Scenario: Set up a flight

- **WHEN** the player chooses a Skyward Gauntlet tier
- **THEN** the tier sets the flight, pipe layout, target and rewards, with the drawn opening and the safe rows shown separately below

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Pipes to pass | 10 | 15 | 20 | 30 |
| Opening drawn and stated on screen (rows) | 8 | 6 | 6 | 4 |
| Rows in which the character passes safely | 9 | 7 | 7 | 5 |
| Gravity added each step (rows per step) | 0.005 | 0.006 | 0.007 | 0.008 |
| Upward speed set by a flap (rows per step) | 0.18 | 0.19 | 0.20 | 0.22 |
| Pipe speed (columns per step) | 0.073 | 0.097 | 0.121 | 0.145 |
| Approximate pipe speed (columns per second) | 4.6 | 6.1 | 7.6 | 9.1 |
| Columns between pipes | 20 | 17 | 15 | 13 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

### Requirement: Feed the snake in Serpent's Path

The snake SHALL start in the middle of a 26 by 26 field, 3 cells long and heading right. It moves continuously, one cell at a time. Arrow keys steer without reversing. Each meal adds one cell and puts new food on a random empty cell. Eating the target amount SHALL win. Hitting the edge or the snake's body SHALL lose immediately, with no spare lives. The head may enter the cell the tail leaves on the same move.

#### Scenario: Choose a pace for Serpent's Path

- **WHEN** the player starts Serpent's Path
- **THEN** the difficulty sets the food target, time between moves and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Food to eat | 10 | 15 | 20 | 25 |
| Time per move (milliseconds) | 200 | 150 | 120 | 90 |
| Prestige Ranks | 0 | 0 | 0 | 1 |
| Stormglass | 300 | 800 | 1,500 | 4,000 |

#### Scenario: Last food wins

- **WHEN** the snake eats for the tenth time at Novice
- **THEN** the player wins

#### Scenario: Hitting the edge

- **WHEN** the snake leaves the field after 24 of 25 food at Master
- **THEN** the player loses

### Requirement: Wall in the orbs of Containment Breach

Orbs SHALL bounce off edges and captured cells on a 34 by 22 field. X switches between vertical and horizontal. Enter or Space starts one wall on an uncaptured cell. It grows one cell every 70 ms at each end until both ends reach an edge or captured cell. Only then SHALL the wall and all areas without orbs become captured. Reaching the target share of the field SHALL win.

#### Scenario: Set up a containment field

- **WHEN** the player starts Containment Breach
- **THEN** the difficulty sets the number of orbs, their speed, the minimum share to capture and the rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Orbs | 2 | 3 | 4 | 5 |
| Share of the field to capture | 60% | 70% | 78% | 84% |
| Orb speed (cells per second) | 6.0 | 6.8 | 7.6 | 8.4 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |

#### Scenario: Finished wall captures the empty side

- **WHEN** a vertical wall reaches both edges and all orbs are on its left
- **THEN** the wall and every cell to its right are captured

### Requirement: Protect a growing wall in Containment Breach

While a wall grows, the player SHALL NOT move or turn the cursor or start another wall. An orb touching any unfinished wall SHALL destroy that wall and cost one of 3 lives. Play then waits for a restart with the same captured cells and orbs. Losing the third life SHALL lose the game.

#### Scenario: Orb hits a growing wall

- **WHEN** an orb touches a growing wall while the player has 3 lives and 40% of the field
- **THEN** the wall is gone, 2 lives are left, and the player still has 40% of the field
- **AND** play waits for Enter or Space

### Requirement: Clear the stack in Sigil Surge

A 6 by 12 well SHALL start partly filled with 5 kinds of sigils and no matches. While nothing moves or clears, Space swaps two adjacent cells under the cursor horizontally, including a sigil with an empty cell. Three or more equal sigils together in a row or column SHALL clear after 0.8 seconds. Sigils above fall and can make more matches. When movement and clearing stop, having sigils only in the bottom 3 rows SHALL win.

#### Scenario: Three full rows are low enough

- **WHEN** the last sigil above the third row from the bottom clears and nothing is moving
- **THEN** the player wins, even when the three rows at the bottom are full

### Requirement: Raise the stack in Sigil Surge

Each new row SHALL push the stack up one row. The cursor follows until it reaches the top. The timer pauses while sigils move or clear. Otherwise R raises a row immediately and restarts the timer, but does nothing on the opening page. If the top row holds any sigil when a row rises, the player SHALL lose one of 3 lives and wait to start a fresh board. The third overflow SHALL lose the game.

#### Scenario: Set the pace in Sigil Surge

- **WHEN** the player chooses a tier
- **THEN** the well starts with the listed rows filled, rises at the listed interval and pays these rewards on a win

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Rows filled at the start | 7 | 8 | 9 | 9 |
| Seconds between new rows | 7 | 6 | 5 | 3 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

#### Scenario: Stack reaches the top

- **WHEN** a new row rises while the top row holds a sigil and the player has 3 lives
- **THEN** 2 lives are left and a new board waits for the player to start

#### Scenario: Third time at the top

- **WHEN** a new row rises while the top row holds a sigil and the player has 1 life
- **THEN** the player loses

### Requirement: Fill the grid in Sigil Matrix

Sigil Matrix SHALL use a 9 by 9 Sudoku grid with digits 1 to 9 appearing once in every row, column and 3 by 3 box. Given cells are fixed. In other cells the player enters digits with 1 to 9 and clears them with Backspace or Delete. Repeated digits SHALL be marked, with no penalty for errors. Filling all 81 cells with the unique solution SHALL win. There are no lives and only giving up loses.

#### Scenario: Wrong digit costs nothing

- **WHEN** the player enters a second 5 in a row
- **THEN** both 5s are marked and the game goes on

#### Scenario: Last digit

- **WHEN** the player fills the last empty cell and every cell holds the right digit
- **THEN** the player wins

### Requirement: Keep one solution in Sigil Matrix

The game SHALL remove a given digit only if the remaining grid still has exactly one solution. A puzzle may keep more givens than its target. This is common at Master, where almost half the grids have 25 or more and a few have 28. The challenge menu SHALL show the range of givens the player really gets, not the target.

#### Scenario: Set a target for the number of givens

- **WHEN** the player starts a Sigil Matrix puzzle
- **THEN** the chosen tier sets the target range for givens and the rewards for a solution

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Given cells aimed for | 38 to 42 | 30 to 34 | 26 to 28 | 22 to 24 |
| Given cells in the menu | 38 to 42 | 30 to 34 | 26 to 28 | 22 to 28 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

### Requirement: Merge shards in Shard Fusion

The 4 by 4 grid SHALL start with two shards. An arrow slides all shards as far as possible that way. Two equal shards merge into one worth twice as much. Each can merge only once per move. Reaching the target SHALL win immediately. A changed grid adds a 2 or 4 on a random empty cell. A full grid with no equal neighbors horizontally or vertically SHALL lose. The game ignores arrows for 0.2 seconds while sliding, or 0.3 seconds if any shards merge.

#### Scenario: Set the target in Shard Fusion

- **WHEN** the player starts Shard Fusion
- **THEN** the tier sets the target shard, chance of spawning a 4 and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Target | 256 | 512 | 1,024 | 2,048 |
| Chance that a new shard is a 4 | 5% | 10% | 15% | 20% |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |

#### Scenario: One merge per move

- **WHEN** a row holds 2, 2, 2, 2 and the player slides left
- **THEN** before a new shard appears, the row holds 4, 4 and two empty cells

#### Scenario: Move that changes nothing

- **WHEN** the player presses an arrow key and no shard can move or merge that way
- **THEN** no new shard appears

### Requirement: Darken every rune in Runic Lights

Space SHALL switch the rune at the cursor and those directly above, below, left and right from dark to lit or lit to dark. Leaving every rune dark SHALL win, even on the last allowed flip. Leaving any rune lit on the last flip SHALL lose. Reversing a flip requires spending another flip on the same rune.

#### Scenario: Flip in a corner

- **WHEN** the player flips a corner rune
- **THEN** that rune and its two neighbors change, and no other rune does

#### Scenario: Solved on the last flip

- **WHEN** the fifteenth flip at Novice leaves all runes dark
- **THEN** the player wins

### Requirement: Start Runic Lights with a solvable puzzle

The game SHALL flip distinct random runes on a dark square board, leaving at least one lit. Reversing those flips solves the puzzle within the displayed par. Beating par SHALL NOT change the reward.

If the setup flips cancel out, the game SHALL redraw the cells at the same depth until at least one rune is lit.

#### Scenario: Set the par and move limit

- **WHEN** the player starts Runic Lights
- **THEN** the tier sets the grid size, number of setup flips, par, flip limit and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Grid | 3 by 3 | 4 by 4 | 5 by 5 | 6 by 6 |
| Flips used to make the grid | 3 to 5 | 5 to 8 | 8 to 12 | 12 to 16 |
| Par shown to the player | 5 | 8 | 12 | 16 |
| Flips allowed | 15 | 24 | 36 | 48 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

### Requirement: Push the relics home in Vault Warden

The game SHALL draw one vault at random from the chosen tier's fixed set, with 155 vaults across all tiers. Arrow keys walk or push one relic at a time. The character cannot pull or push into a wall or another relic. Putting every relic on a pedestal SHALL win. A relic off its pedestal in a corner or along a wall with no reachable pedestal SHALL be marked as stuck. Play continues.

#### Scenario: Choose a vault

- **WHEN** the player starts Vault Warden
- **THEN** the game selects from the tier's set of vaults with these relic counts and rewards

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Vaults in the set | 38 | 38 | 38 | 41 |
| Relics | 1 to 3 | 1 to 4 | 2 to 6 | 4 to 16 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

#### Scenario: Two relics in a line

- **WHEN** the character walks into a relic with another relic right behind it
- **THEN** nothing moves

#### Scenario: A pedestal in a corner

- **WHEN** the player pushes the last misplaced relic onto a pedestal in a corner
- **THEN** the game counts the relic as home and the player wins

### Requirement: Restart the same vault in Vault Warden

There SHALL be no move limit and no way to undo one move. R SHALL reset the same vault, up to 5 times on any tier. Pressing R a sixth time SHALL lose the game immediately.

#### Scenario: Restart puts everything back

- **WHEN** the player presses R with 5 restarts left
- **THEN** all relics and the character are back at their starting places and 4 restarts are left

#### Scenario: Sixth restart loses

- **WHEN** the player presses R with no restarts left
- **THEN** the player loses

### Requirement: Computer opponents reply the same on every machine

In Chess, Nine Men's Morris, Gomoku and Go, the computer SHALL stop its search after a set depth, or a set number of positions or random games. It SHALL NOT stop because of the time that has passed. The tier and the game's random numbers decide the reply, never the speed of the machine.

#### Scenario: Same position on a slow machine

- **WHEN** two machines of different speeds reach the same position on the same tier with the same random numbers
- **THEN** the computer plays the same move on both
