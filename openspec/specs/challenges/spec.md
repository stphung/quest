# Challenge Minigames Specification

## Purpose

Challenge minigames are optional, player-controlled skill games that appear randomly during idle play once the hero has prestiged at least once. This capability defines the shared framework every minigame plugs into: how challenges are discovered and offered, the four common difficulty tiers, how a challenge is accepted or declined, how a victory pays out rewards, and the uniform forfeit-confirmation flow. It also holds the rules of each of the 14 minigames: the board, how it is won and lost, how strong the computer opponent is, and what it pays.

## Requirements

### Requirement: Challenge Roster and Shared Framework

The system SHALL offer a fixed roster of exactly 14 challenge minigames — Chess, Morris, Gomoku, Minesweeper, Rune Deciphering, Go, Snake (Serpent's Path), Flappy Bird (Skyward Gauntlet), JezzBall (Containment Breach), Sigil Surge (Runic Shift), Sudoku (Sigil Matrix), Shard Fusion, Runic Lights, and Vault Warden. Every minigame in the roster SHALL conform to the same shared framework: it is discoverable through the same discovery gate, offers the same four difficulty tiers, is accepted or declined through the same challenge menu, pays out through the same reward structure, and uses the same forfeit-confirmation flow. In a minigame with a cursor, the arrow keys SHALL move it. Only one minigame SHALL be active at any given time.

#### Scenario: Roster size

- **WHEN** the set of selectable challenge types is enumerated
- **THEN** exactly 14 distinct minigames are available, each conforming to the shared framework

#### Scenario: Only one active minigame

- **WHEN** a minigame is already active
- **THEN** no second minigame can be started and no new challenge can be discovered until the active one ends

### Requirement: Challenge Discovery Gate

The system SHALL make challenges discoverable only when the character has reached Prestige Rank 1 or higher and is not currently in a dungeon, not fishing, and not already in an active minigame. When those conditions hold, the system SHALL roll once per game tick against a base per-tick discovery chance of 0.000014 (approximately one challenge every two hours of active play). The rank that counts is the hero's current rank, so a hero who has spent it down to 0 finds none. While any gate condition fails, the discovery roll SHALL NOT occur and no challenge SHALL be offered. The ticks of a Chrono Surge (see `stormglass`) and time spent away from the game SHALL NOT find challenges either. A challenge can also be bought with Stormglass (see `stormglass`).

#### Scenario: Below the prestige gate

- **WHEN** a character at Prestige Rank 0 plays for any length of time
- **THEN** no challenge is ever discovered

#### Scenario: Blocked by a competing activity

- **WHEN** the character is in a dungeon, fishing, or already in an active minigame
- **THEN** the per-tick discovery roll is skipped and no challenge is offered

#### Scenario: Eligible character discovers over time

- **WHEN** a character at Prestige Rank 1 or higher is idle-battling and not otherwise occupied
- **THEN** each tick rolls against the base 0.000014 chance and a challenge may be added to the challenge menu

#### Scenario: Chrono Surge finds nothing

- **WHEN** a hero at Prestige Rank 20 runs a Chrono Surge of 288,000 ticks
- **THEN** no challenge is discovered during it

### Requirement: Haven Discovery Boost

The system SHALL allow an account-level Haven discovery bonus to increase the effective challenge discovery chance. The effective per-tick chance SHALL equal the base chance multiplied by (1 + bonus_percent / 100). A bonus of 0 SHALL leave the base chance unchanged, and a positive bonus SHALL raise the discovery chance proportionally. The bonus comes from the Library (see `haven`).

#### Scenario: No Haven bonus

- **WHEN** the Haven discovery bonus is 0 percent
- **THEN** the effective discovery chance equals the base 0.000014

#### Scenario: Positive Haven bonus raises the rate

- **WHEN** the Haven discovery bonus is greater than 0 percent
- **THEN** the effective discovery chance is the base chance scaled up by (1 + bonus_percent / 100), producing more discoveries over time than with no bonus
- **AND** a bonus of 50 percent gives a chance of 0.000021 per tick, about one challenge every 80 minutes

### Requirement: Weighted Selection and Deduplication

When a discovery roll succeeds, the system SHALL choose which minigame to offer using a weighted distribution across the roster, so that faster puzzles appear more often and longer strategy games appear more rarely. The system SHALL exclude any challenge type already pending in the challenge menu from the selection pool, and SHALL add exactly one pending challenge of the selected type. If every roster type is already pending, no new challenge SHALL be added.

A minigame's chance SHALL be its weight divided by the sum of the weights of all minigames that are not pending. The weights SHALL be:

| Minigame | Weight | Chance while nothing is pending |
|---|---|---|
| Rune Deciphering | 30 | 11.7% |
| Minesweeper | 28 | 10.9% |
| Serpent's Path | 22 | 8.6% |
| Skyward Gauntlet | 20 | 7.8% |
| Sigil Surge | 20 | 7.8% |
| Shard Fusion | 20 | 7.8% |
| Runic Lights | 20 | 7.8% |
| Containment Breach | 18 | 7.0% |
| Sigil Matrix | 18 | 7.0% |
| Vault Warden | 18 | 7.0% |
| Gomoku | 15 | 5.9% |
| Morris | 12 | 4.7% |
| Chess | 8 | 3.1% |
| Go | 7 | 2.7% |

#### Scenario: Weighted pick added to the menu

- **WHEN** a discovery roll succeeds and at least one roster type is not already pending
- **THEN** exactly one challenge of a type chosen by relative weight is added to the challenge menu

#### Scenario: No duplicate pending challenge

- **WHEN** a challenge type is already pending in the menu
- **THEN** that type is excluded from selection so the menu never holds two pending challenges of the same type

#### Scenario: Full menu adds nothing

- **WHEN** every roster type is already pending
- **THEN** the successful roll adds no new challenge

### Requirement: Four Difficulty Tiers

The system SHALL offer every minigame at exactly four difficulty tiers, in ascending order: Novice, Apprentice, Journeyman, and Master. When a pending challenge is accepted, the player SHALL select one of these four tiers, and the started game SHALL use the selected tier. Every tier SHALL be open to every hero, and the choice SHALL start at Novice each time a challenge's detail view is opened. Higher tiers SHALL yield larger victory rewards than lower tiers of the same minigame.

#### Scenario: Tier selection on accept

- **WHEN** a player opens a pending challenge's detail view and chooses a difficulty
- **THEN** the selectable options are exactly Novice, Apprentice, Journeyman, and Master, and the game starts at the chosen tier

#### Scenario: Reward increases with tier

- **WHEN** the same minigame is won at a higher tier versus a lower tier
- **THEN** the higher tier awards a greater reward

### Requirement: Accept and Decline Pending Challenges

The system SHALL hold discovered challenges as pending entries in a challenge menu until the player acts on each. The menu SHALL open only while at least one challenge is pending. A challenge's detail view SHALL show its story, the four tiers, and the reward of each tier. Accepting (Enter) and declining (D) SHALL both happen in that view, without asking for confirmation. Esc or Tab SHALL go back one step. Accepting a pending challenge SHALL remove it from the menu and start the corresponding minigame at the selected difficulty as the single active minigame. Declining a pending challenge SHALL remove it from the menu without starting a game and without granting any reward.

#### Scenario: Accepting starts the game

- **WHEN** the player accepts a pending challenge at a chosen difficulty
- **THEN** that challenge is removed from the menu and the corresponding minigame becomes the active minigame at that difficulty

#### Scenario: Declining discards the challenge

- **WHEN** the player declines a pending challenge
- **THEN** it is removed from the menu, no minigame starts, and no reward is granted

### Requirement: Keep challenges waiting while the hero plays on

A discovered challenge SHALL wait in the menu with no time limit. It SHALL stay there while the hero fights, fishes, explores a dungeon, or prestiges, and while the player plays another minigame. Waiting challenges and an open minigame SHALL NOT be saved, so both are gone when the hero is loaded again. `character-roster` says how the game asks before the player leaves a hero with challenges waiting.

#### Scenario: Challenge waits for hours

- **WHEN** a challenge is discovered and the player first opens the menu 6 hours later
- **THEN** the challenge is still waiting

#### Scenario: Game closes during a minigame

- **WHEN** the game closes while a minigame is open and two other challenges are waiting
- **THEN** the next start shows no open minigame and no waiting challenge
- **AND** no reward has been paid

### Requirement: Victory Reward Payout

The system SHALL grant a reward only when the player wins the active minigame, applying the reward defined for that minigame's chosen difficulty. A reward SHALL be composed of Prestige Ranks, a Stormglass currency amount, and Fishing Ranks, any of which may be zero. Stormglass SHALL be paid as Stormglass currency when Stormglass has been discovered; when it has not, the Stormglass amount SHALL instead be converted to experience equal to (Stormglass / 10) percent of the experience required for the character's next level. Prestige Ranks SHALL be added to the hero's current rank without resetting anything. Fishing Rank rewards SHALL stop at the hero's maximum fishing rank (see `fishing`), and SHALL grant nothing to a hero already there. A loss, draw, or forfeit SHALL grant no reward of any kind, and SHALL cost nothing but the challenge itself.

Known gap: a win raises the fishing rank past the hero's maximum today, up to 40, so a hero without the Fishing Dock can reach the Storm Leviathan.

#### Scenario: Win grants the difficulty's reward

- **WHEN** the player wins a minigame at a given difficulty
- **THEN** the Prestige Ranks, Stormglass, and Fishing Ranks defined for that difficulty are added to the character

#### Scenario: Stormglass falls back to experience before discovery

- **WHEN** a winning reward includes Stormglass but Stormglass has not yet been discovered
- **THEN** no Stormglass is granted and the character instead gains experience equal to (Stormglass / 10) percent of the next level's requirement

#### Scenario: Fishing rank reward respects the cap

- **WHEN** a winning reward includes Fishing Ranks and the character is already at the maximum fishing rank
- **THEN** the fishing rank is not increased beyond the maximum

#### Scenario: Fishing rank reward above rank 30

- **WHEN** a hero at fishing rank 35, on an account with a Tier 4 Fishing Dock, wins Rune Deciphering at Master for 2 Fishing Ranks
- **THEN** the hero's fishing rank becomes 37

#### Scenario: Non-win grants nothing

- **WHEN** the active minigame ends in a loss, draw, or forfeit
- **THEN** Prestige Ranks, Stormglass, experience, and Fishing Ranks are all unchanged

### Requirement: Pay out when the player closes the result screen

When a minigame ends, the system SHALL show the result, with what a win pays, until the player closes it. The first key press on the result screen SHALL only start a wait of 2 seconds. Key presses during the wait SHALL be ignored, and the next one after it SHALL close the screen. The reward SHALL be paid at that moment, and a win SHALL be saved to disk right away, with a snapshot (see `time-vault`). If the game closes while the result is still on screen, the reward SHALL be lost.

Known gaps: two result screens name the wrong reward today. A win in Minesweeper is announced as 1, 2, 3, or 5 Prestige Ranks, although it pays Stormglass, plus 1 Prestige Rank only at Master. A draw in Chess is announced as +5,000 XP and pays nothing.

#### Scenario: Stray keys do not skip the result

- **WHEN** a run of Serpent's Path ends while the player is still pressing keys
- **THEN** the first of those presses starts the wait, and the result stays on screen for at least 2 more seconds

#### Scenario: Win is paid on closing

- **WHEN** the player wins Go at Master, presses a key, waits 3 seconds, and presses a key again
- **THEN** the screen closes, the hero gets 5 Prestige Ranks and 12,500 Stormglass, and the game is saved

#### Scenario: Game closed on the result screen

- **WHEN** the game is closed while a win is still on screen
- **THEN** the hero has no reward for it at the next start

### Requirement: Forfeit Confirmation Flow

The system SHALL use a two-step forfeit confirmation shared by all minigames. The first forfeit input (Esc) SHALL set a pending-forfeit state without ending the game. A second consecutive forfeit input SHALL confirm the forfeit and resolve the game as a loss. Any other input while forfeit is pending SHALL cancel the pending-forfeit state and return to normal play. A confirmed forfeit SHALL be treated as a loss and therefore SHALL grant no reward.

The key that cancels SHALL do nothing else. In Chess and Morris, Esc SHALL first put down a selected piece, and only the next Esc SHALL ask about giving up. While a computer opponent is thinking, all keys SHALL be ignored, Esc included.

Known gaps: in Chess and Morris the arrow keys and Enter do not cancel a pending forfeit today. They do their normal job, and the next Esc ends the game. In the four real-time minigames Esc does nothing on the opening page, although the screen offers it, so the player has to start a run before giving up.

#### Scenario: First forfeit input arms confirmation

- **WHEN** the player presses the forfeit key once during a game
- **THEN** the game enters a pending-forfeit state and continues without a result

#### Scenario: Second forfeit input confirms the loss

- **WHEN** the player presses the forfeit key again while forfeit is pending
- **THEN** the game resolves as a loss and no reward is granted

#### Scenario: Any other input cancels the pending forfeit

- **WHEN** the player presses any non-forfeit input while forfeit is pending
- **THEN** the pending-forfeit state is cleared and the game continues normally

#### Scenario: Esc puts down a selected piece first

- **WHEN** the player has selected a knight in Chess and presses Esc
- **THEN** the knight is no longer selected and the game does not ask about giving up

### Requirement: Keep the game running behind a minigame

While a minigame is open, the rest of the game SHALL go on at its normal speed: fights, drops, deaths, dungeons, fishing, the Loom, missions in the Deep, and autosaves. A dungeon or a fishing spot can still be found. Only the discovery of challenges, the Haven, and the Soulforge SHALL stop until the minigame's result screen is closed. Nothing that happens to the hero, death included, SHALL end the minigame.

#### Scenario: Hero dies during a game of Go

- **WHEN** the hero dies in a fight while the player is playing Go
- **THEN** the game of Go goes on unchanged

#### Scenario: No discoveries during a minigame

- **WHEN** a hero at Prestige Rank 12 who has not found the Haven spends an hour in Sigil Matrix
- **THEN** neither the Haven nor another challenge is discovered in that hour

### Requirement: Run four minigames in real time

Skyward Gauntlet, Serpent's Path, Containment Breach, and Sigil Surge SHALL run in real time. The other ten SHALL have no time limit. A real-time minigame SHALL wait on an opening page until the player presses Space; Up also works in Skyward Gauntlet, and Enter in Containment Breach. It SHALL stand still while a forfeit is pending. When the game falls behind, for example because the computer was asleep, a run SHALL make up at most 0.1 seconds in Skyward Gauntlet and Containment Breach, and at most 0.5 seconds in Serpent's Path and Sigil Surge. `terminal-interface` says when a message may open over a run.

#### Scenario: Nothing moves on the opening page

- **WHEN** the player accepts Serpent's Path and presses nothing for 5 minutes
- **THEN** the snake has not moved

#### Scenario: Asking to give up pauses the run

- **WHEN** the player presses Esc in the middle of a run of Skyward Gauntlet
- **THEN** the character and the pipes stand still until the player answers

### Requirement: Achievement Tracking on Win

The system SHALL, upon a minigame victory, emit a win record identifying the minigame type and the difficulty tier that was won, for consumption by the achievement system. A loss, draw, or forfeit SHALL emit no such win record.

#### Scenario: Win emits a tracking record

- **WHEN** the player wins a minigame at a specific difficulty
- **THEN** a win record carrying that minigame's type and difficulty is emitted for achievement tracking

#### Scenario: Non-win emits no record

- **WHEN** the minigame ends in a loss, draw, or forfeit
- **THEN** no win record is emitted

### Requirement: Play Chess against the computer

The system SHALL offer Chess by the usual rules, with the player as White and moving first. Enter SHALL pick up the piece under the cursor, and then put it down where the cursor is. The player SHALL win by checkmate and SHALL lose by being checkmated. The game SHALL be a draw when the side to move has no legal move and is not in check, or when neither side has enough pieces left to win: a king alone, or a king with one knight, two knights, one bishop, or two bishops. Castling and en passant SHALL work, and a pawn that reaches the far side SHALL always become a queen. There SHALL be no clock, and neither repeated positions nor a long time without a capture SHALL end the game.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Moves the computer looks ahead, its own included | 2 | 2 | 3 | 4 |
| Chance that it plays a random legal move instead | 50% | 0% | 0% | 0% |
| Strength shown to the player (ELO) | ~500 | ~800 | ~1,100 | ~1,350 |
| Prestige Ranks | 1 | 2 | 3 | 5 |
| Stormglass | 1,000 | 2,500 | 5,000 | 12,500 |

The computer SHALL wait 1.5 to 3.9 seconds before each move, plus 0.1 seconds for every 5 legal moves it has.

Known gaps: the computer cannot end a game today. When its move would give checkmate or a draw, the move is not played. At Novice it plays another move instead. On the other tiers the board stays as it is, no result appears, and the player can only give up. Also, a pawn that could capture on both sides is offered only the capture toward the a-file, and castling on the queen's side is offered only while castling on the king's side is not possible.

#### Scenario: Checkmate at Master

- **WHEN** the player checkmates the computer at Master
- **THEN** the game is won and pays 5 Prestige Ranks and 12,500 Stormglass

#### Scenario: Stalemate pays nothing

- **WHEN** the player's move leaves the computer without a legal move, and the computer is not in check
- **THEN** the game is a draw and pays nothing

### Requirement: Play Nine Men's Morris against the computer

The system SHALL offer Nine Men's Morris (called Morris elsewhere in this spec) on the usual board of 24 points and 16 lines of three points. Each side has 9 pieces, and the player SHALL move first. Enter SHALL place, pick up, put down, or take a piece at the cursor. The sides SHALL first take turns placing one piece on any empty point. When all 18 are placed, they SHALL take turns moving one piece to an empty neighboring point. A side with exactly 3 pieces left SHALL be able to move a piece to any empty point.

A side that fills a line with its own pieces SHALL at once take one enemy piece off the board, and only one even when it fills two lines at once. It SHALL NOT take a piece that stands in a full line, unless all enemy pieces do. Once all pieces are placed, a side SHALL lose when it has fewer than 3 pieces left, or when it has no legal move on its turn. There SHALL be no draw and no clock.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Moves the computer looks ahead, its own included | 2 | 3 | 4 | 5 |
| Chance that it plays a random legal move instead | 50% | 0% | 0% | 0% |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

Taking a piece counts as a move of its own when the computer looks ahead. The computer SHALL wait 1 to 3 seconds before each move, and again before it takes a piece.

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

The system SHALL offer Gomoku on a board of 15 by 15 points. The player SHALL move first, and the sides SHALL take turns placing one stone on any empty point (Enter for the player). The first side with five or more of its stones side by side in a row, a column, or a diagonal SHALL win. A full board without a winner SHALL be a draw. There SHALL be no clock.

The computer SHALL complete five whenever it can. If it cannot, it SHALL block a point where the player would complete five. If there is none, it SHALL look ahead by the number of moves below, trying only the 15 most promising points within two points of a stone. It SHALL choose at random between moves that look equally good.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Moves the computer looks ahead, its own included | 2 | 3 | 4 | 5 |
| Wait before its move (seconds) | 0.9 | 1.1 | 1.3 | 1.5 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |

#### Scenario: Six in a row

- **WHEN** the player places a stone that joins two and three of the player's stones into six side by side
- **THEN** the player wins

#### Scenario: Computer blocks a four

- **WHEN** the player has four stones side by side with one end open, and the computer cannot complete five itself
- **THEN** the computer places its stone on the open end

### Requirement: Clear a trapped floor in Minesweeper

The system SHALL offer Minesweeper on the boards below. Opening a cell (Enter) SHALL show how many of its up to 8 neighbors hold a trap. A cell with no trap next to it SHALL also open its neighbors, and theirs in turn where they have no trap next to them either. Opening a trap SHALL lose the game at once. The player SHALL win when every cell without a trap is open. The player can flag a cell (F), which keeps it closed until the flag is removed the same way; flags SHALL NOT count toward winning. The traps SHALL be placed when the player opens the first cell, never in that cell or next to it. There SHALL be no clock and no lives.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Columns by rows | 9 by 9 | 12 by 12 | 16 by 16 | 20 by 16 |
| Traps | 10 | 25 | 40 | 60 |
| Prestige Ranks | 0 | 0 | 0 | 1 |
| Stormglass | 500 | 1,200 | 2,500 | 6,000 |

Known gap: pressing Enter on a flagged cell before any cell is open places the traps today without opening anything. The first cell opened after that can hold a trap.

#### Scenario: First cell is always safe

- **WHEN** the player opens the first cell of a Master board
- **THEN** neither that cell nor any cell next to it holds a trap

#### Scenario: Win without flags

- **WHEN** the player has opened all 71 cells without a trap on a Novice board and placed no flag
- **THEN** the player wins

### Requirement: Break the code in Rune Deciphering

The system SHALL hide a code of runes for the player to guess. A guess SHALL fill every slot: Left and Right choose a slot, Up and Down change its rune, F empties all slots, and Enter sends the guess. The answer to a guess SHALL count three things: runes that are right and in the right slot, runes that belong in another slot, and runes that are not in the code. It SHALL NOT say which slot is which. The player SHALL win by guessing the whole code and SHALL lose when the last guess fails. There SHALL be no clock.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Different runes | 5 | 6 | 6 | 8 |
| Slots | 3 | 4 | 4 | 5 |
| Guesses | 10 | 10 | 8 | 8 |
| A rune can be in the code more than once | No | No | Yes | Yes |
| Prestige Ranks | 0 | 0 | 0 | 1 |
| Stormglass | 300 | 800 | 1,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 1 | 2 |

On a tier where the code cannot repeat a rune, a guess that repeats one SHALL be refused without using up a guess. A rune repeated in a guess SHALL be counted as right only as often as the code holds it.

#### Scenario: Answer to a guess

- **WHEN** the code is A, B, C, D and the player guesses A, C, E, B
- **THEN** the answer is 1 in the right slot, 2 in another slot, and 1 not in the code

#### Scenario: Repeated rune at Novice

- **WHEN** the player enters the same rune in two slots at Novice
- **THEN** the guess is refused and all remaining guesses are still there

#### Scenario: Last guess fails

- **WHEN** the eighth guess at Master is wrong
- **THEN** the player loses

### Requirement: Play Go against the computer

The system SHALL offer Go on a board of 9 by 9 points, with the player as Black and moving first. A group of stones with no empty point next to it SHALL be taken off the board. A stone SHALL NOT be placed where its own group would have no empty point next to it, unless it captures. When a move captures exactly one stone, the other side SHALL NOT play on that point in its next move if that would take the capturing stones straight back.

Enter SHALL place a stone and P SHALL pass. Two passes in a row, one by each side, SHALL end the game. Each side SHALL score its stones on the board plus the empty areas that touch only its own stones, and White, the computer, SHALL get 6 points more for moving second. The higher score SHALL win, and equal scores SHALL be a draw. Captured stones SHALL NOT score. Every stone still on the board SHALL count as alive, so a player has to capture lost stones before passing. There SHALL be no clock.

The computer SHALL play random games out from the current position, up to 120 moves each, and SHALL choose the move it tried most often.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Random games before each move | 500 | 2,000 | 8,000 | 20,000 |
| Wait before its move (seconds) | 0.5 | 0.8 | 1.0 | 1.5 |
| Prestige Ranks | 1 | 2 | 3 | 5 |
| Stormglass | 1,000 | 2,500 | 5,000 | 12,500 |

#### Scenario: Six points for White decide the game

- **WHEN** both sides pass with 43 points for Black and 38 for White before the extra points
- **THEN** White wins with 44 and the player loses

#### Scenario: Equal scores

- **WHEN** both sides pass with 42 points for Black and 36 for White before the extra points
- **THEN** the game is a draw and pays nothing

### Requirement: Fly through the Skyward Gauntlet

The system SHALL offer a flight through a row of pipes on a field 50 columns wide and 18 rows high. The character stays in one column and falls, and each flap (Space or Up) makes it rise, while pipes come toward it from the right. The player SHALL win by passing the number of pipes below in one run. Hitting a pipe, the ceiling, or the ground is a crash. The player SHALL start with 3 lives. A crash SHALL use up a life and start a new run from 0 pipes. Losing the third life SHALL lose the game.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Pipes to pass | 10 | 15 | 20 | 30 |
| Opening stated on screen (rows) | 7 | 6 | 5 | 4 |
| Rows in which the character passes safely | 9 | 7 | 7 | 5 |
| Pipe speed (columns per second) | 4.6 | 6.1 | 7.6 | 9.1 |
| Columns between pipes | 20 | 17 | 15 | 13 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

The character SHALL move in steps of 16 milliseconds. In each step its falling speed SHALL grow by 0.005, 0.006, 0.007, or 0.008 rows per step (Novice to Master), up to 0.35. A flap SHALL replace that speed with a rise of 0.18, 0.19, 0.20, or 0.22 rows per step.

Known gap: one more run starts today after the third life is lost, so a game can have four runs.

#### Scenario: Crash with a life left

- **WHEN** the player crashes after 9 of 10 pipes at Novice with 3 lives
- **THEN** 2 lives are left and the next run starts from 0 pipes

#### Scenario: Crash with no life left

- **WHEN** the player crashes and has no life left
- **THEN** the player loses

### Requirement: Feed the snake in Serpent's Path

The system SHALL offer a snake on a field of 26 by 26 cells. The snake SHALL start in the middle, 3 cells long and heading right, and SHALL move one cell at a time without stopping. The player steers with the arrow keys and SHALL NOT be able to turn straight back. Eating SHALL make the snake one cell longer and put new food on a random empty cell. The player SHALL win by eating the number of times below. Running into the edge or into the snake's own body SHALL lose the game at once: there are no lives. The snake SHALL be able to enter the cell that its tail leaves in the same move.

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

The system SHALL offer a field of 34 by 22 cells in which orbs fly about and bounce off edges and captured cells. The player SHALL win by capturing at least the share of the field below. The player picks a cell, turns the wall between vertical and horizontal with X, and starts it there with Enter or Space. The wall SHALL grow from that cell to both sides, one cell every 70 milliseconds on each side, until both ends reach the edge or a captured cell. Only then SHALL the wall become captured, together with every area that holds no orb.

Only one wall SHALL grow at a time, and the player SHALL NOT move or turn the cursor meanwhile. A wall SHALL NOT start on a captured cell. The player SHALL start with 3 lives. An orb that touches any part of a growing wall SHALL destroy the wall and use up a life, and the game SHALL then wait for the player to start again, with the captured cells and the orbs as they were. Losing the third life SHALL lose the game.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Orbs | 2 | 3 | 4 | 5 |
| Share of the field to capture | 60% | 70% | 78% | 84% |
| Orb speed (cells per second) | 6.0 | 6.8 | 7.6 | 8.4 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |

Known gap: the game goes on today after the third life is lost, and only the fourth hit loses it.

#### Scenario: Finished wall captures the empty side

- **WHEN** a vertical wall reaches both edges and all orbs are on its left
- **THEN** the wall and every cell to its right are captured

#### Scenario: Orb hits a growing wall

- **WHEN** an orb touches a growing wall while the player has 3 lives and 40% of the field
- **THEN** the wall is gone, 2 lives are left, and the player still has 40% of the field

### Requirement: Clear the stack in Sigil Surge

The system SHALL offer a well 6 columns wide and 12 rows high, partly filled with sigils of 5 kinds. The player SHALL win when no sigil is left in the fourth row from the bottom or in any row above it, judged when nothing is moving or clearing. Space SHALL swap the two cells side by side under the cursor, one of which can be empty. Three or more equal sigils next to each other in a row or a column SHALL clear after 0.8 seconds. The sigils above them SHALL then fall, which can clear more.

A new row SHALL rise from below at the interval below and push everything up by one row. The time until the next row SHALL stand still while sigils move or clear. While nothing moves or clears, R SHALL bring the next row at once and start the interval again. The player SHALL start with 3 lives. When a row rises while the top row holds a sigil, the player SHALL lose a life and get a new board. Losing the third life SHALL lose the game.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Rows filled at the start | 7 | 8 | 9 | 9 |
| Seconds between new rows | 7 | 6 | 5 | 3 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 500 | 1,200 | 2,500 | 4,000 |
| Fishing Ranks | 0 | 0 | 0 | 1 |

#### Scenario: Three full rows are low enough

- **WHEN** the last sigil above the third row from the bottom clears and nothing is moving
- **THEN** the player wins, even when the three rows at the bottom are full

#### Scenario: Stack reaches the top

- **WHEN** a new row rises while the top row holds a sigil and the player has 3 lives
- **THEN** 2 lives are left and a new board waits for the player to start

#### Scenario: Third time at the top

- **WHEN** a new row rises while the top row holds a sigil and the player has 1 life
- **THEN** the player loses

### Requirement: Fill the grid in Sigil Matrix

The system SHALL offer a Sudoku grid of 9 by 9 cells, in which the digits 1 to 9 must each appear once in every row, column, and 3 by 3 box. Some cells SHALL be given, and the player SHALL NOT be able to change those. In any other cell, 1 to 9 SHALL enter a digit, and Backspace or Delete SHALL remove it. Every grid SHALL have exactly one solution. The player SHALL win when all 81 cells hold that solution. Digits that repeat in a row, column, or box SHALL be marked, but a wrong digit SHALL cost nothing. There SHALL be no clock and no lives, so the player can only lose by giving up.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Given cells aimed for | 38 to 42 | 30 to 34 | 26 to 28 | 22 to 24 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

A cell SHALL only be emptied while the grid still has one solution, so a grid can keep more given cells than aimed for. That is common at Master, where almost half of the grids have 25 or more.

#### Scenario: Wrong digit costs nothing

- **WHEN** the player enters a second 5 in a row
- **THEN** both 5s are marked and the game goes on

#### Scenario: Last digit

- **WHEN** the player fills the last empty cell and every cell holds the right digit
- **THEN** the player wins

### Requirement: Merge shards in Shard Fusion

The system SHALL offer a grid of 4 by 4 cells that starts with two shards. An arrow key SHALL slide all shards that way as far as they go, and two equal shards that meet SHALL merge into one of twice the value. A shard SHALL merge at most once per move. After each move that changes the grid, a new shard SHALL appear on a random empty cell: a 2, or a 4 with the chance below. The player SHALL win as soon as a shard reaches the target, and SHALL lose when the grid is full and no neighboring shards are equal. There SHALL be no clock.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Target | 256 | 512 | 1,024 | 2,048 |
| Chance that a new shard is a 4 | 5% | 10% | 15% | 20% |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 800 | 2,000 | 4,000 | 10,000 |

Arrow keys SHALL be ignored while shards move, which takes 0.2 seconds, or 0.3 seconds after a merge.

#### Scenario: One merge per move

- **WHEN** a row holds 2, 2, 2, 2 and the player slides left
- **THEN** the row becomes 4, 4 with two empty cells

#### Scenario: Move that changes nothing

- **WHEN** the player presses an arrow key and no shard can move or merge that way
- **THEN** no new shard appears

### Requirement: Darken every rune in Runic Lights

The system SHALL offer a square grid of runes, some of them lit. Space SHALL flip the rune under the cursor and the runes directly above, below, left, and right of it: lit runes go dark and dark runes light up. The player SHALL win when all runes are dark, also on the last allowed flip. The player SHALL lose when the last allowed flip leaves a rune lit. There SHALL be no clock and no way to take a flip back other than flipping the same rune again.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Grid | 3 by 3 | 4 by 4 | 5 by 5 | 6 by 6 |
| Flips used to make the grid | 3 to 5 | 5 to 8 | 8 to 12 | 12 to 16 |
| Par shown to the player | 5 | 8 | 12 | 16 |
| Flips allowed | 15 | 24 | 36 | 48 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

A grid SHALL be made by flipping that many different runes on a dark grid, so it can always be solved within par. Beating par SHALL NOT change the reward.

#### Scenario: Flip in a corner

- **WHEN** the player flips a corner rune
- **THEN** that rune and its two neighbors change, and no other rune does

#### Scenario: Solved on the last flip

- **WHEN** the fifteenth flip at Novice leaves all runes dark
- **THEN** the player wins

### Requirement: Push the relics home in Vault Warden

The system SHALL pick one vault at random from the tier's fixed set; the four sets hold 155 vaults together. The player SHALL win when every relic stands on a pedestal. The character walks with the arrow keys and pushes a relic by walking into it. It SHALL push only one relic at a time, SHALL NOT push it into a wall or another relic, and SHALL NOT pull. A relic in a corner, or along a wall where it can reach no pedestal, SHALL be marked as stuck, and the game SHALL go on. There SHALL be no clock, no limit on moves, and no way to take a single move back.

R SHALL start the same vault again. A game SHALL allow 5 restarts on every tier, and pressing R once more SHALL lose the game at once.

| | Novice | Apprentice | Journeyman | Master |
|---|---|---|---|---|
| Vaults in the set | 38 | 38 | 38 | 41 |
| Relics | 1 to 3 | 1 to 4 | 2 to 6 | 4 to 16 |
| Prestige Ranks | 0 | 0 | 1 | 2 |
| Stormglass | 400 | 1,200 | 3,000 | 6,000 |

#### Scenario: Two relics in a line

- **WHEN** the character walks into a relic with another relic right behind it
- **THEN** nothing moves

#### Scenario: Restart puts everything back

- **WHEN** the player presses R with 5 restarts left
- **THEN** all relics and the character are back at their starting places and 4 restarts are left

#### Scenario: Sixth restart loses

- **WHEN** the player presses R with no restarts left
- **THEN** the player loses
