# Terminal interface

## Purpose

Quest uses the keyboard and adapts to the terminal. This spec covers the main view during play, shared controls and notifications. Each system describes its own screens. See [`character-roster`](../character-roster/spec.md) for the start screen, [`vessel-act2`](../vessel-act2/spec.md) for the Voyage and [`diagnostics`](../diagnostics/spec.md) for terminal cleanup.

[Layouts](#requirement-fit-the-layout-to-the-terminal-size) · [Minigame sizes](#requirement-fit-a-minigame-into-its-panel) · [Combat](#requirement-show-how-a-fight-is-going) · [DPS](#requirement-estimate-damage-per-second-in-a-fight) · [Shortcuts](#requirement-open-each-screen-with-one-key) · [Messages](#requirement-announce-discoveries-one-at-a-time) · [Ticker](#requirement-report-events-in-the-ticker) · [Save indicators](#requirement-show-when-the-game-was-last-saved)

## Requirements

### Requirement: Fit the layout to the terminal size

For each frame, Quest SHALL rate columns and rows separately and use the smaller layout. Sizes below are columns × rows.

#### Scenario: Pick a layout

- **WHEN** the terminal meets the 40×16 minimum
- **THEN** the column and row counts each qualify for one of these layouts

| Layout | Columns | Rows |
|---|---|---|
| Small | 40 to 59 | 16 to 23 |
| Medium | 60 to 79 | 24 to 29 |
| Large | 80 to 119 | 30 to 39 |
| Extra large | 120 or more | 40 or more |

#### Scenario: Wide but low terminal

- **WHEN** the terminal is 120x22
- **THEN** the main view uses the small layout

#### Scenario: Window made narrower

- **WHEN** the player narrows the terminal from 80x30 to 79x30
- **THEN** the next frame uses the medium layout, and the game goes on

### Requirement: Ask for a larger terminal when it is too small

Below 40 columns or 16 rows, Quest SHALL replace the main view with the required and current sizes. The Loom needs 100×30 and SHALL ask for more space below that. Play continues and the full view returns as soon as it fits.

#### Scenario: Below the smallest size

- **WHEN** the terminal is 39x20
- **THEN** a message says that 40x16 is needed and that the terminal has 39x20

#### Scenario: Loom on 90 columns

- **WHEN** the Loom is open in a 90x40 terminal
- **THEN** a message asks for 100x30 in place of the Loom

### Requirement: Fit a minigame into its panel

The minigame SHALL use the full width in all layouts. If the board will not fit, show the game, required panel size, available panel size and an Esc forfeit hint. The [`challenges`](../challenges/spec.md) capability defines the forfeit controls.

#### Scenario: Check the space for a board

- **WHEN** the game compares a minigame's panel to its minimum size
- **THEN** both dimensions must meet the minimum below

| Minigame | Minimum columns × rows |
|---|---|
| Chess | 46 × 23 |
| Nine Men's Morris | 27 × 16 |
| Gomoku | 31 × 18 |
| Trap Detection (Minesweeper) | 22 × 13 |
| Rune Deciphering | 26 × 10 |
| Go | 27 × 14 |
| Serpent's Path | 30 × 19 |
| Skyward Gauntlet | 30 × 12 |
| Containment Breach | 38 × 24 |
| Sigil Surge | 36 × 18 |
| Sigil Matrix | 30 × 18 |
| Shard Fusion | 56 × 19 |
| Runic Lights | (4 × grid size + 6) × (2 × grid size + 6) |
| Vault Warden | (2 × vault width + 6) × (vault height + 6), up to 66 × 23 |

#### Scenario: Chess on 80 columns

- **WHEN** a game of Chess is open in an 80x30 terminal
- **THEN** the complete board and controls appear

#### Scenario: Master Runic Lights

- **WHEN** a 6×6 board needs room in a small layout
- **THEN** the panel needs 30 columns and 18 rows

### Requirement: Show the panels each layout has room for

The main view SHALL keep the hero's identity, current activity and key hints visible. Wider and taller layouts SHALL add the panels below. An activity can take space from other panels as described under “Show one activity at a time”.

#### Scenario: Compare the main layouts

- **WHEN** the hero is fighting in the overworld
- **THEN** the main view uses the following panels as space allows

| Part | Small | Medium | Large and extra large |
|---|---|---|---|
| Name and title, level, Prestige Rank, kill XP multiplier including gear, attributes, Haven and sigils, zone, and subzone | on one line | on one line | yes |
| Progress to the next level, and XP per hour | yes | yes | yes |
| Current activity | yes | yes | yes |
| Ticker | yes | yes | yes |
| Attributes | no | from 26 rows | yes, with their caps |
| Power Level, play time, Ascension, and what the next Prestige Rank needs and brings | no | no | yes |
| Equipment, and the Storm Sigils once one is etched | no | no | as far as the rows allow |
| The Deep and Power Cores after discovery | no | no | yes |
| Zone progress | no | no | yes |
| Notice of waiting challenges outside the menu and minigames | no | no | yes |
| Update status (see [`self-update`](../self-update/spec.md)) | a waiting update | a waiting update | yes |

#### Scenario: Two more rows

- **WHEN** the player enlarges a 60x24 terminal to 60x26
- **THEN** a line with the six attributes appears

#### Scenario: The total critical chance

- **WHEN** the attributes show with their caps, and the hero has a 93% critical chance of their own, 35 points from bonuses, and no gear that raises critical damage
- **THEN** the heading above them reads “Attributes · Crit 128% (×2.28)”

### Requirement: Show as many equipment slots as fit

An equipment row SHALL show an empty slot or the item's name, enhancement if any, rarity, tier, zone and power. Individual item attributes and affixes have no detail view. Equipment SHALL give up rows first. With the Deep discovered, seven slots require 39 rows, plus one with Ascension and six with Storm Sigils.

#### Scenario: Equipment on a small terminal

- **WHEN** The Deep is not discovered yet, the hero puts on an item in a 60x24 terminal, and the player then enlarges the terminal to 80x30
- **THEN** no equipment is listed at first, and the large layout lists the item

#### Scenario: Endgame equipment in a short window

- **WHEN** the Deep has been discovered and the player uses an 80×30 terminal
- **THEN** no equipment row fits

#### Scenario: All seven rows with Ascension and sigils

- **WHEN** the hero has the Deep, Ascension and Storm Sigils and the large layout has 46 rows
- **THEN** all seven equipment slots fit

### Requirement: Format play time

The stats panel SHALL break play time into 30-day months, then 7-day weeks, days, hours, minutes and seconds. Omit leading zero units and keep every unit after the first nonzero one, down to seconds.

#### Scenario: Time just short of a month

- **WHEN** a hero has played for exactly 29 days
- **THEN** play time reads `4w 1d 0h 0m 0s`

#### Scenario: Days left after a full month

- **WHEN** a hero has played for exactly 38 days
- **THEN** play time reads `1mo 1w 1d 0h 0m 0s`

### Requirement: Show one activity at a time

Show the first active entry in this order. An open minigame SHALL take priority over the challenge menu, then fishing, a dungeon and finally combat. In small layouts all four special activities replace XP progress and the ticker, and only dungeons retain both health rows. In large and extra large layouts at least 31 rows tall, a short zone summary SHALL stay above a minigame.

#### Scenario: Minigame during a dungeon run

- **WHEN** the player accepts a challenge while the hero explores a dungeon
- **THEN** the minigame is shown, and the dungeon run goes on out of sight
- **AND** the dungeon map is back after the minigame, if the run is not over yet

### Requirement: Show the zone's progress and the next gate

The large and extra large zone panel SHALL show the subzone name, description, number and total, and kills to the boss. During an active overworld boss fight show its name and any missing required weapon. The bar runs to Zone 11 or the highest zone revealed by Deep or Loom progress and fills by the share with every boss defeated. Name the first zone ahead, within that range, that the Prestige Rank and Ascension level held now do not open, and what it needs (see [`zones`](../zones/spec.md)).

#### Scenario: Prestige Rank too low

- **WHEN** a hero at Prestige Rank 4 can enter only Zones 1 and 2
- **THEN** the main view says that Zone 3 is locked and needs Prestige Rank 5

#### Scenario: Ranks spent since the last prestige

- **WHEN** a hero prestiges to P60, spends down to P25 and stands in Zone 12, with the Deep open to Zone 14
- **THEN** the main view says that Zone 13 is locked and needs Prestige Rank 50

#### Scenario: Zone 11 needs no rank

- **WHEN** a hero at Prestige Rank 20 has reached Zone 10
- **THEN** the main view names no Prestige Rank for Zone 11

### Requirement: Show how a fight is going

The combat view SHALL show the enemy name, numeric health and both attack countdowns, or a search message without an enemy. Show seconds to enrage for subzone and zone bosses (see [`combat`](../combat/spec.md)). In large and extra large layouts this replaces the boss's attack countdown. Keep health and timers during dungeon runs, and in the two larger layouts also with the challenge menu open.

#### Scenario: Dungeon fight on a small terminal

- **WHEN** the hero fights in a dungeon in a 40x16 terminal
- **THEN** the health of both sides stands below the map in numbers, with the time until their next attacks

#### Scenario: Boss fight on a medium terminal

- **WHEN** a zone boss has been fought for 20 seconds in a 60x24 terminal
- **THEN** the main view shows the time until both next attacks and 40 seconds until the boss enrages

### Requirement: Distinguish hits and healing

The most recent hit SHALL appear beside the affected health for up to 0.8 seconds. Distinguish ordinary hits, critical hits, attacks blocked by a weapon requirement, reflected damage and healing.

#### Scenario: Critical hit

- **WHEN** the hero lands a critical hit for 120 damage
- **THEN** 120 shows for 0.8 seconds, marked as a critical hit, and the enemy's health bar gets shorter

### Requirement: Draw the enemy in its zone

From the medium layout up the game SHALL show the enemy against the zone scenery and indicate recovery between fights. Zones 1–30 have separate backgrounds. Zones 31–50 share scenery but retain their zone colors and enemy shapes. A short name match SHALL use a whole word.

#### Scenario: Loom enemies share a background

- **WHEN** the hero meets Frayed Bobbin in Zone 31, Woven Weftwalker in 35, Loose Unmaker in 40, Grand Designer in 46 and First Loombinder in 50
- **THEN** their shapes are automaton, spectral, devouring, mirrored and abyssal respectively

#### Scenario: A partial name match

- **WHEN** the enemy is Fray Hunter
- **THEN** the letters “ray” inside “Fray” do not count as an aquatic keyword

### Requirement: Estimate damage per second in a fight

The hero's timer and damage per second (DPS) SHALL use the combat interval with all speed bonuses. Use the damage per hit after all combat bonuses, Ascension and enemy defense. Average over critical hits and double strikes using combat's chance cap and critical multiplier. Round DPS to whole numbers and timers to tenths of a second.

#### Scenario: Faster attacks change both figures

- **WHEN** the hero has 100 damage after defense, a 10% critical chance, a 2× critical multiplier, no attack speed bonuses and room to show DPS
- **THEN** the timer starts at 1.5 seconds and the display reads 73 DPS
- **AND** adding 100% attack speed halves the interval to 0.75 seconds, displayed as 0.8 seconds, and raises the estimate to 147 DPS

#### Scenario: Critical chance above 100%

- **WHEN** the hero has 100 damage after defense, a 1.5-second interval, a 2× critical multiplier and 150% critical chance from attributes
- **THEN** the estimate uses a factor of 2 and reads 133 DPS

### Requirement: Fit damage estimates beside the timers

Small and medium layouts SHALL omit the hero's DPS if the status line would overflow. Large and extra large layouts SHALL show both estimates. Use damage after the hero's defense and damage reduction divided by the enemy's interval. Shorten large numbers with a unit so a hit or DPS value never loses its last digits to clipping. In a dungeon, room and key progress replace the hero's estimate in these larger layouts.

#### Scenario: Compact fight

- **WHEN** a hero dealing an estimated 7 DPS is in combat with both countdowns visible
- **THEN** the 40×16 layout keeps the timers and omits DPS
- **AND** at 60×24 both timers and the 7 DPS fit

#### Scenario: Enemy estimate before defense

- **WHEN** a hero fights an enemy with 96 damage after defense and a 2-second interval at 160×45
- **THEN** the enemy row shows 48 DPS

### Requirement: Open each screen with one key

The main view SHALL accept the shortcuts below in either letter case. A key with an unmet condition does nothing. If the browser cannot start, W SHALL show the wiki address until Esc.

#### Scenario: Main view shortcuts

- **WHEN** the main view has focus
- **THEN** each key has the following effect when its condition holds

| Key | Opens | When |
|---|---|---|
| P | The question before a prestige (see [`character-progression`](../character-progression/spec.md)) | The hero has the level for the next rank |
| H | The Haven | It is discovered |
| S | The Soulforge | It is discovered |
| G | The Stormglass Exchange | The hero has discovered Stormglass |
| D | The Deep | It is discovered |
| L | The Loom | It is discovered |
| U | The Ascension dialog | See [`ascension`](../ascension/spec.md) |
| V | The Vessel | Act 2 is switched on and the signal is found (see [`vessel-act2`](../vessel-act2/spec.md)) |
| Tab | The challenge menu | At least one challenge is waiting |
| A | The achievements | Always |
| T | The Time Vault | The save history works (see [`time-vault`](../time-vault/spec.md)) |
| W | The wiki, in the web browser | Always |
| ! | The bug report (see [`diagnostics`](../diagnostics/spec.md)) | Always |
| Esc | Return to the roster or confirm leaving with challenges waiting (see [`character-roster`](../character-roster/spec.md)) | Always |

#### Scenario: Loom not discovered yet

- **WHEN** the player presses L before the Loom is discovered
- **THEN** nothing opens

#### Scenario: Wiki without a web browser

- **WHEN** the player presses W on a computer where no web browser can be started
- **THEN** the address of the wiki is shown until the player presses Esc

### Requirement: Name the keys in the main view

Hints SHALL omit undiscovered systems, flag a possible prestige and, when shown, include Deep mission status and the unread achievement count. A hidden shortcut still works. Use one line in the small layout and two in the others. Hide main-view shortcuts while the challenge menu or a minigame owns the keys.

#### Scenario: Where the hints appear

- **WHEN** the player changes terminal size
- **THEN** the layout determines which hints appear outside the footer or are omitted

| Layout | Keys left out of the hints |
|---|---|
| Small | All but Esc, P, and ! |
| Medium | Tab, V |
| Large and extra large | None. Tab stands with the notice about waiting challenges, V with the hero's Prestige Rank |

#### Scenario: Key without a hint

- **WHEN** the player presses A in a 40x16 terminal
- **THEN** the achievements open, although the bottom line does not name the key

#### Scenario: New system

- **WHEN** the hero discovers the Haven in an 80x30 terminal
- **THEN** the bottom of the main view names H from then on

### Requirement: Make key hints fit

Shorten wording, then drop the build and inactive update status. If needed, remove whole hints in order, starting with ! and W, then T, A, P, U and the remaining systems. Keep waiting actions longer, including available prestige, unread achievements and Deep news. Esc and a waiting update SHALL always stay visible. From 80×30 all hints SHALL fit.

#### Scenario: Update while everything is discovered

- **WHEN** an update is waiting and the hero has discovered everything in an 80x30 terminal
- **THEN** the bottom of the main view names all keys and says that there is an update

#### Scenario: Too many hints for the line

- **WHEN** the hints of a 60x24 terminal do not all fit
- **THEN** the key of the bug report is left out first, and no hint is cut

### Requirement: Send each key to one screen

Each key SHALL reach only the first active layer in this order. A Chrono Surge or its summary takes priority over a message or question, a system screen, the debug menu, a minigame, the challenge menu and the main view. The layer receiving input SHALL appear on top, except that an open debug menu stays visible even over a new message that takes the keys (see [`diagnostics`](../diagnostics/spec.md)).

#### Scenario: Message over a game of Chess

- **WHEN** a message about a new achievement opens during a game of Chess and the player presses an arrow key
- **THEN** the cursor on the board stays where it is until the player closes the message

#### Scenario: Key of another screen

- **WHEN** the Haven is open and the player presses S
- **THEN** the Soulforge does not open

### Requirement: Close a message only with its own keys

Automatic messages SHALL wait for one of their own keys and consume all others. Enter or Esc closes a discovery, new Fracture region or Woven Pattern milestone. The displayed shortcut also opens the announced system, including U for the next Ascension and A for achievements. V opens the Vessel directly from its signal. Enter, Esc or Space closes a new achievement message. Any key dismisses the welcome after time away. See each system for its other prompts.

#### Scenario: Message appears while the player types

- **WHEN** a message about a new achievement opens and the player presses P
- **THEN** the message stays open and no question about a prestige appears

#### Scenario: Open the Vessel from the discovery message

- **WHEN** Act 2 is enabled and the signal message is open
- **THEN** pressing V opens the Vessel screen without an extra dismissal

### Requirement: Step back with Esc

Esc SHALL normally close the current prompt or detail view, return from a system to play, leave play for the roster or quit from the roster. Minigames, paid Exchange choices and waiting challenges have forfeit or exit confirmations. Storm Leviathan notices and Deep mission results require Enter. Hammering in the Soulforge ignores all keys. Esc finishes Chrono Surge immediately.

#### Scenario: Two steps back

- **WHEN** the list of titles is open on top of the achievements and the player presses Esc twice
- **THEN** the first Esc goes back to the achievements, and the second to the main view

#### Scenario: An encounter needs acknowledgment

- **WHEN** the Storm Leviathan encounter message is open and the player presses Esc
- **THEN** the message stays open until Enter (see [`fishing`](../fishing/spec.md))

### Requirement: Announce discoveries one at a time

Quest SHALL show one automatic message at a time. Keep the others in order until screens, prompts and real-time games close. Within one tick queue Storm Leviathan notices first, then discoveries with their opening keys (Haven, Soulforge, Stormglass, Deep, Loom, Vessel signal), Fracture region, Woven Pattern milestone and achievements. A Chrono Surge opens no messages. Leaving a hero drops queued messages while keeping the unlocks.

#### Scenario: Discovery behind an open screen

- **WHEN** the Soulforge is discovered while the Haven is open
- **THEN** its message opens after the player closes the Haven

#### Scenario: First salvage during a real-time minigame

- **WHEN** a P15 hero discovers [`stormglass`](../stormglass/spec.md) by salvaging an item while the player plays Serpent's Path
- **THEN** the arrow keys keep steering the serpent and the discovery message waits until the player closes the result

#### Scenario: A game needs continuous control

- **WHEN** Skyward Gauntlet, Containment Breach, Serpent's Path or Sigil Surge is open
- **THEN** new messages wait through the result screen

### Requirement: Group consecutive achievement messages

Consecutive achievement messages still in the queue SHALL become one. Show up to 12 names, the count left over and the points for every achievement in the group. Another type of message SHALL separate groups.

#### Scenario: Many achievements at once

- **WHEN** 2, 3, and 10 new achievements wait one after the other
- **THEN** one message lists 12 names and says that there are 3 more

#### Scenario: A discovery between achievements

- **WHEN** two queued achievement messages have a Haven discovery between them
- **THEN** the messages appear separately on either side of the discovery

### Requirement: Report events in the ticker

A single line SHALL report finds and milestones. Keep the balance at the left once the hero discovers Stormglass. Omit individual hits, ordinary kills, XP per kill and Woven Reality rank payouts. Chrono Surge ticks add no messages. With Act 2 enabled the ticker also carries the Vessel's signal and whispers (see [`vessel-act2`](../vessel-act2/spec.md)).

#### Scenario: Item found

- **WHEN** an enemy drops an item and the hero puts it on
- **THEN** the ticker shows its rarity, tier, name, zone, and power, and marks it as equipped

#### Scenario: Events during ordinary play

- **WHEN** the hero reaches a milestone or makes a discovery outside a surge
- **THEN** the ticker reports the corresponding event

| Activity | Ticker entries |
|---|---|
| Combat and loot | Item drops, deaths, enraged bosses and retreats |
| Travel | Subzone and zone changes, blocked advances, new Fracture regions and Woven Pattern milestones |
| Dungeons | Discovery, treasure, the key, defeated elites and bosses, completion or failure |
| Fishing | New spots, catches including the Storm Leviathan, items and rank increases |
| Progression | Levels, achievements, Ascensions and XP earned while away |
| Challenges | New challenges |
| The Deep | Completed missions and Prestige Ranks from Power Cores |
| Stormglass | Salvage and dungeon caches |

### Requirement: Keep the ticker moving

The ticker SHALL move right to left with 3 characters between entries. Each tick, divide the distance still queued before the newest entry by 30. Limit the speed to 0.4–8 characters per tick (4–80 per second, up to 20× normal). Keep at most 30 entries, replacing the oldest first.

#### Scenario: Too many messages

- **WHEN** 30 messages are in the ticker and another one arrives
- **THEN** the oldest is dropped and the new one follows the rest

#### Scenario: A backlog of messages

- **WHEN** 60 characters still separate the newest entry from the visible area
- **THEN** the ticker advances 2 characters on this tick

### Requirement: Show when the game was last saved

During ordinary play the upper right SHALL show the last save, last snapshot if history works, and last upload for a linked cloud. Use a placeholder before the first, a busy indicator for 1 second and then local time. A queued snapshot can replace the save indicator after 0.5 seconds (see [`time-vault`](../time-vault/spec.md)). The Voyage omits them. Debug mode has its own mark (see [`diagnostics`](../diagnostics/spec.md)).

#### Scenario: Autosave

- **WHEN** the game saves by itself at five past two in the afternoon
- **THEN** the corner shows for 1 second that the game is saving, and then 2:05 PM

#### Scenario: A failed or skipped autosave

- **WHEN** a write fails or an earlier autosave is still running at the next interval
- **THEN** the previous save time remains until all applicable files have been written successfully

### Requirement: Draw often and use each key press once

With no input, ordinary play SHALL wait up to 50 ms per frame (about 20 per second). The four real-time minigames target 16 ms (about 60 per second), the roster and Voyage 100 ms (about 10 per second). A surge skips the wait. In ordinary play, handle queued presses once and in order, up to 32 before redrawing. Ignore release and repeat events.

#### Scenario: Arrow key held down

- **WHEN** the player holds the Down key in the list of achievements and lets go
- **THEN** the highlight stops at once and does not run on

#### Scenario: A long paste

- **WHEN** more than 32 ordinary key presses are waiting in the main game
- **THEN** the game can tick and draw again after the first 32

### Requirement: Redraw the whole screen after a resize

When the size of the terminal changes, the system SHALL clear the screen and draw it completely at the new size, on every screen of the game. Nothing of the old picture SHALL stay, and the game SHALL go on.

#### Scenario: Resize with a screen open

- **WHEN** the player enlarges the terminal from 80x30 to 120x40 while the Haven is open
- **THEN** the Haven fills the new size, and no parts of the smaller picture are left

### Requirement: Keep text inside its panel

Quest SHALL clip or wrap long text within its panel, leaving neighboring panels and borders in place. A wide character occupies two columns and SHALL stay whole or be omitted.

#### Scenario: Long name and title

- **WHEN** a hero's name and title leave no room for the zone on the one line of a 40x16 terminal
- **THEN** the line ends at the right edge, and the lines below it stay in place

#### Scenario: Wide character at the edge

- **WHEN** only one column is left in a panel and the next character is an emoji
- **THEN** the emoji is left out and the frame stays whole

### Requirement: Keep selected rows and mission details visible

Lists SHALL scroll to keep the selected row visible in achievements, titles, challenges, Haven, timelines, snapshots and the Deep's Layers, offers, missions and roster. Haven room names SHALL fit from 50 columns. Each Deep offer SHALL show name, time and price. Shorten the price unit first, then omit the risk label while keeping its marker, and shorten the name last.

#### Scenario: Haven in a small window

- **WHEN** the player moves down to the last room of the Haven in a window of 16 rows
- **THEN** the list scrolls, and that room is in sight and highlighted

#### Scenario: Mission offers in a narrow window

- **WHEN** the player opens the mission offers of The Deep in a window of 50 columns
- **THEN** every offer shows its time and its price, with a gap between them

### Requirement: Run every animation from one clock

Everything that moves or counts down on the screen SHALL take the time from one clock that tests can stop, and drawing SHALL NOT use random numbers. Drawing the same state twice with a stopped clock SHALL give the same picture, so that a test can compare whole screens with saved copies and find every unintended change.

#### Scenario: Same state, same picture

- **WHEN** a test stops the clock and draws the main view of the same hero twice
- **THEN** both pictures are equal
