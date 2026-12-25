# Terminal Interface Specification

## Purpose

Quest runs in a text terminal and is played with the keyboard. This capability owns what all screens share: how they adapt to the size of the terminal, which key opens which screen, which of several open things gets the keys, and how the game tells the player that something happened. What one system shows on its own screen, and the keys inside it, belong to that system's capability. The start screen belongs to `character-roster`, the Act 2 voyage to `vessel-act2`, and leaving the terminal in order at the end to `diagnostics`. The main view is what the player sees while a hero is in play and no other screen, message, or question is open.

## Requirements

### Requirement: Fit the layout to the terminal size

The system SHALL choose the layout of the main view from the size of the terminal, again for every frame. Sizes are written as columns x rows.

| Layout | Columns | Rows |
|---|---|---|
| Small | 40 to 59 | 16 to 23 |
| Medium | 60 to 79 | 24 to 29 |
| Large | 80 to 119 | 30 to 39 |
| Extra large | 120 or more | 40 or more |

Columns and rows SHALL be judged separately, and the smaller of the two results SHALL decide.

#### Scenario: Wide but low terminal

- **WHEN** the terminal is 120x22
- **THEN** the main view uses the small layout

#### Scenario: Window made narrower

- **WHEN** the player narrows the terminal from 80x30 to 79x30
- **THEN** the next frame uses the medium layout, and the game goes on

### Requirement: Ask for a larger terminal when it is too small

Below 40 columns or 16 rows, the system SHALL show a message with the needed and the current size in place of the main view. The game SHALL go on meanwhile, and the main view SHALL come back as soon as there is room.

Two kinds of screens need more than that, and SHALL ask for it:

- The Loom needs a terminal of 100x30.
- A minigame needs a part of the main view of a minimum size: 45x22 for Chess, 56x19 for Shard Fusion, up to 66x23 for Vault Warden, depending on the vault, and at most 36x18 for every other minigame. The message SHALL name the game, the needed size, and the size of that part, and SHALL say that Esc forfeits. A minigame gets the full width of the terminal in the small and medium layouts, and half of it in the large and extra large ones.

#### Scenario: Below the smallest size

- **WHEN** the terminal is 39x20
- **THEN** a message says that 40x16 is needed and that the terminal has 39x20

#### Scenario: Chess on 80 columns

- **WHEN** a game of Chess is open in an 80x30 terminal
- **THEN** a message says that Chess needs 45x22 and has 40x24
- **AND** the board appears once the terminal is at least 90 columns wide

#### Scenario: Loom on 90 columns

- **WHEN** the Loom is open in a 90x40 terminal
- **THEN** a message asks for 100x30 in place of the Loom

### Requirement: Show the panels each layout has room for

The main view SHALL show these parts, depending on the layout:

| Part | Small | Medium | Large and extra large |
|---|---|---|---|
| Name and title, level, Prestige Rank, XP multiplier, zone, and subzone | on one line | on one line | yes |
| Progress to the next level, and XP per hour | yes | yes | yes |
| What the hero does now, see "Show one activity at a time" | yes | yes | yes |
| Ticker, see "Report events in the ticker" | yes | yes | yes |
| Attributes | no | from 26 rows | yes, with their caps |
| Power Level, play time, Ascension, and what the next Prestige Rank needs and brings | no | no | yes |
| Equipment, and the Storm Sigils once one is etched | no | no | as far as the rows allow |
| The Deep and the Power Cores, once The Deep is discovered | no | no | yes |
| Zone progress, see "Show the zone's progress and the next gate" | no | no | yes |
| Notice that challenges are waiting | no | no | yes |
| Update status (see `self-update`) | a waiting update | a waiting update | yes |

For each slot, the equipment list SHALL show the item's name with its enhancement level, if it has one, and its rarity, tier, zone, and power, or that the slot is empty. No screen shows the attributes and affixes of a single item.

Equipment SHALL give up its rows first. Once The Deep is discovered, all seven slots are in sight only from 39 rows, one more with an Ascension level and six more with Storm Sigils, and none is in sight at 80x30.

#### Scenario: Two more rows

- **WHEN** the player enlarges a 60x24 terminal to 60x26
- **THEN** a line with the six attributes appears

#### Scenario: Equipment on a small terminal

- **WHEN** The Deep is not discovered yet, the hero puts on an item in a 60x24 terminal, and the player then enlarges the terminal to 80x30
- **THEN** no equipment is listed at first, and the large layout lists the item

### Requirement: Show one activity at a time

The main view SHALL show the first of these that applies: an open minigame, the open challenge menu, a fishing session, a dungeon run, or the fight. In the small layout, the first four SHALL also take the place of the XP progress and the ticker, and the first three that of the health of both sides. In the large and extra large layouts, a short block about the zone SHALL stay above a minigame.

#### Scenario: Minigame during a dungeon run

- **WHEN** the player accepts a challenge while the hero explores a dungeon
- **THEN** the minigame is shown, and the dungeon run goes on out of sight
- **AND** the dungeon map is back after the minigame, if the run is not over yet

### Requirement: Show the zone's progress and the next gate

In the large and extra large layouts, the system SHALL show this about the hero's zone:

- The subzone's name and description, its number, and how many subzones the zone has.
- The kills until the boss. While the boss is fought, its name takes their place, together with the weapon that can hurt it if the hero lacks that weapon.
- A bar with the number of the zone and of the highest zone open to the account: Zone 11, or the last zone that The Deep or the Woven Patterns have opened. It fills with the share of those zones whose bosses are all defeated.
- The next zone, when the hero lacks the Prestige Rank or the Ascension level for it, and what it needs.

The `zones` capability owns the gates themselves.

Known gap: a hero below Prestige Rank 25 who has reached Zone 10 is told today that Zone 11 needs that rank, although it opens at any rank.

#### Scenario: Prestige Rank too low

- **WHEN** a hero at Prestige Rank 4 can enter only Zones 1 and 2
- **THEN** the main view says that Zone 3 is locked and needs Prestige Rank 5

### Requirement: Show how a fight is going

During a fight, the system SHALL show the enemy's name, the health of both sides, the time until the next attack of each side, and the seconds until a subzone or zone boss enrages (see `combat`). In the large and extra large layouts, the enrage time SHALL take the place of the time until the boss's next attack.

Every hit SHALL show for 0.8 seconds next to the health it changes. Critical hits, hits without effect for lack of a weapon, reflected damage, and recovered health SHALL each look different from a normal hit.

From the medium layout up, a picture of the enemy SHALL stand in front of the zone's scenery, and a line SHALL say when the hero is recovering. Zones 1 to 30 each have their own scenery, and Zones 31 to 50 share one. Without an enemy, every layout SHALL say that the hero is looking for one.

Every layout SHALL show the health of both sides in numbers. Health and attack times SHALL stay in sight during a dungeon run, and in the large and extra large layouts also while the challenge menu is open.

#### Scenario: Critical hit

- **WHEN** the hero lands a critical hit for 120 damage
- **THEN** 120 shows for 0.8 seconds, marked as a critical hit, and the enemy's health bar gets shorter

#### Scenario: Dungeon fight on a small terminal

- **WHEN** the hero fights in a dungeon in a 40x16 terminal
- **THEN** the health of both sides stands below the map in numbers, with the time until their next attacks

#### Scenario: Boss fight on a medium terminal

- **WHEN** a zone boss has been fought for 20 seconds in a 60x24 terminal
- **THEN** the main view shows the time until both next attacks and 40 seconds until the boss enrages

### Requirement: Open each screen with one key

In the main view, these keys SHALL work, in upper and lower case:

| Key | Opens | When |
|---|---|---|
| P | The question before a prestige (see `character-progression`) | The hero has the level for the next rank |
| H | The Haven | It is discovered |
| S | The Soulforge | It is discovered |
| G | The Stormglass Exchange | The hero has discovered Stormglass |
| D | The Deep | It is discovered |
| L | The Loom | It is discovered |
| U | The Ascension dialog | See `ascension` |
| V | The Vessel | Act 2 is switched on and the signal is found (see `vessel-act2`) |
| Tab | The challenge menu | At least one challenge is waiting |
| A | The achievements | Always |
| T | The Time Vault | The save history works (see `time-vault`) |
| W | The wiki, in the web browser | Always |
| ! | The bug report (see `diagnostics`) | Always |
| Esc | The start screen (see `character-roster`) | Always |

When the condition is not met, the key SHALL do nothing. When no web browser can be started, W SHALL show the address of the wiki until the player presses Esc.

#### Scenario: Loom not discovered yet

- **WHEN** the player presses L before the Loom is discovered
- **THEN** nothing opens

#### Scenario: Wiki without a web browser

- **WHEN** the player presses W on a computer where no web browser can be started
- **THEN** the address of the wiki is shown until the player presses Esc

### Requirement: Name the keys in the main view

The bottom of the main view SHALL name the keys. A key for something that is not discovered yet SHALL be left out. Next to their keys, the hints SHALL also tell when a prestige is possible, how the missions of The Deep stand (see `deep`), and how many new achievements the player has not looked at yet.

| Layout | Keys left out of the hints |
|---|---|
| Small | All but Esc, P, and ! |
| Medium | Tab, V |
| Large and extra large | None. Tab stands with the notice about waiting challenges, V with the hero's Prestige Rank |

A key that is left out SHALL still work.

The hints SHALL have one line in the small layout and two in the others, or one in the medium layout while a minigame is open. A hint SHALL be shown whole or not at all. When space is short, the wording SHALL get shorter first, and the running build and an update status that asks for nothing SHALL be left out. Then the hints SHALL go one by one, in this order: ! and W, T, A, P, U, and the other systems. What waits for the player SHALL outlast them: a possible prestige, new achievements, and news from The Deep. Esc and a waiting update SHALL always be in sight.

From 80x30 up, all hints fit, also with everything discovered.

#### Scenario: Key without a hint

- **WHEN** the player presses A in a 40x16 terminal
- **THEN** the achievements open, although the bottom line does not name the key

#### Scenario: Update while everything is discovered

- **WHEN** an update is waiting and the hero has discovered everything in an 80x30 terminal
- **THEN** the bottom of the main view names all keys and says that there is an update

#### Scenario: Too many hints for the line

- **WHEN** the hints of a 60x24 terminal do not all fit
- **THEN** the key of the bug report is left out first, and no hint is cut

#### Scenario: New system

- **WHEN** the hero discovers the Haven in an 80x30 terminal
- **THEN** the bottom of the main view names H from then on

### Requirement: Give the keys to one thing at a time

Each key SHALL go only to the first of these that is open, and nothing else SHALL react to it:

1. A Chrono Surge or its summary (see `stormglass`)
2. A message or a question
3. A screen: the achievements, the Time Vault, the Haven, the Soulforge, the Stormglass Exchange, The Deep, the Loom, or the Vessel
4. A minigame
5. The challenge menu
6. The main view

In a debug run, an open debug menu comes after the screens and before a minigame (see `diagnostics`).

What gets the keys SHALL also be drawn on top. Only an open debug menu is drawn over everything, also over a message that opens meanwhile and gets the keys.

#### Scenario: Message over a game of Chess

- **WHEN** a message about a new achievement opens during a game of Chess and the player presses an arrow key
- **THEN** the cursor on the board stays where it is until the player closes the message

#### Scenario: Key of another screen

- **WHEN** the Haven is open and the player presses S
- **THEN** the Soulforge does not open

### Requirement: Close a message only with its own keys

A message that opens by itself SHALL stay open until the player presses one of its keys, so that keys typed for something else do not close it unread. All other keys SHALL do nothing meanwhile.

| Message | Keys that close it |
|---|---|
| Discovery, opened Fracture region, Woven Pattern milestone | Enter, Esc |
| New achievements | Enter, Esc, Space |

The keys of other messages and of questions belong to the capability that shows them.

#### Scenario: Message appears while the player types

- **WHEN** a message about a new achievement opens and the player presses P
- **THEN** the message stays open and no question about a prestige appears

### Requirement: Step back with Esc

Esc SHALL go back one step: from a question or a detail page to its screen, from a screen to the main view, from the main view to the start screen, and from there out of the game. Only these differ:

- Where Esc would give something up, it asks first: in a minigame (see `challenges`), in a choice that is already paid for at the Stormglass Exchange (see `stormglass`), and in the main view while challenges are waiting (see `character-roster`).
- Some messages close only with Enter: the two about the Storm Leviathan (see `fishing`) and those that wait in The Deep (see `deep`).
- The Soulforge takes no keys while it hammers (see `enhancement`).
- Esc finishes a running Chrono Surge at once (see `stormglass`).

#### Scenario: Two steps back

- **WHEN** the list of titles is open on top of the achievements and the player presses Esc twice
- **THEN** the first Esc goes back to the achievements, and the second to the main view

### Requirement: Announce discoveries one at a time

The system SHALL open a message for the discovery of the Haven, the Soulforge, Stormglass, The Deep, the Loom, and the Vessel's signal (see `vessel-act2`), for a Fracture region that opens, for a Woven Pattern milestone (see `loom`), and for new achievements (see `achievements`). The message about a discovery SHALL name the key that opens the new screen.

Only one message SHALL be open at a time. The others SHALL wait, in the order of the events, until no message, question, or screen is open. Events of the same tick SHALL come in this order: Storm Leviathan, discoveries, region, milestone, achievements.

Messages about achievements that wait one after the other SHALL be joined. The joined message SHALL list up to 12 names, how many more there are, and the points of all together.

Messages still waiting when the player leaves the hero SHALL be dropped; the discoveries and achievements themselves are kept. A Chrono Surge opens no messages (see `stormglass`).

Known gap: a minigame does not hold a message back today. In the four minigames that run in real time, the message takes the keys while the minigame runs on behind it.

#### Scenario: Discovery behind an open screen

- **WHEN** the Soulforge is discovered while the Haven is open
- **THEN** its message opens after the player closes the Haven

#### Scenario: Many achievements at once

- **WHEN** 2, 3, and 10 new achievements wait one after the other
- **THEN** one message lists 12 names and says that there are 3 more

### Requirement: Report events in the ticker

The ticker is one line on which messages move from right to left. It SHALL report:

- items, and the treasure, key, defeated elites and bosses, and end of a dungeon run
- the hero's deaths, enraged bosses, and retreats
- new subzones and zones, opened Fracture regions, and Woven Pattern milestones
- fish, items from fishing, and new fishing ranks
- challenges, dungeons, and fishing spots that were found
- new levels, achievements, Ascensions, and XP gained while away
- finished missions of The Deep, and Prestige Ranks from Power Cores
- Stormglass from salvaged items and dungeon caches

It SHALL NOT report single hits, kills, or the XP of a kill. During a Chrono Surge it reports nothing (see `stormglass`), and with Act 2 switched on it also carries the messages of the Vessel (see `vessel-act2`).

The messages SHALL move by 4 characters per second, and faster the more text is waiting, up to 20 times. At most 30 messages SHALL be kept, and a new one SHALL then replace the oldest. Once Stormglass is discovered, the balance SHALL stand at the left end at all times.

Known gaps: the combat log, to which several other capabilities add lines, is shown on no screen today, so a message that goes only there reaches nobody. One of these is the catch of the Storm Leviathan: the player sees only the achievement that comes with the account's first catch.

#### Scenario: Item found

- **WHEN** an enemy drops an item and the hero puts it on
- **THEN** the ticker shows its rarity, tier, name, zone, and power, and marks it as equipped

#### Scenario: Too many messages

- **WHEN** 30 messages are in the ticker and another one arrives
- **THEN** the oldest is dropped and the new one follows the rest

### Requirement: Show when the game was last saved

While a hero is in play, the top right corner SHALL show when the game was last saved, over every screen. It SHALL add the last snapshot when the save history works, and the last upload when a cloud repository is linked (see `time-vault`). Each SHALL show as busy for 1 second, or half a second for a save that a snapshot follows, and then with the local time. Before the first time it SHALL show a placeholder. The voyage of Act 2 does not show them, and a debug run shows its own mark instead (see `diagnostics`).

#### Scenario: Autosave

- **WHEN** the game saves by itself at five past two in the afternoon
- **THEN** the corner shows for 1 second that the game is saving, and then 2:05 PM

### Requirement: Draw often and use each key press once

On a computer that keeps up, the system SHALL draw the game about 20 times per second while a hero is in play, and about 60 times per second during Skyward Gauntlet, Containment Breach, Serpent's Path, and Sigil Surge. The start screen and the voyage of Act 2 SHALL be drawn about 10 times per second.

The system SHALL use each key press once and in the order typed. It SHALL use up to 32 waiting key presses before it draws again, so that a key that is held down stops acting when it is released. Releasing a key SHALL do nothing.

#### Scenario: Arrow key held down

- **WHEN** the player holds the Down key in the list of achievements and lets go
- **THEN** the highlight stops at once and does not run on

### Requirement: Redraw the whole screen after a resize

When the size of the terminal changes, the system SHALL clear the screen and draw it completely at the new size, on every screen of the game. Nothing of the old picture SHALL stay, and the game SHALL go on.

#### Scenario: Resize with a screen open

- **WHEN** the player enlarges the terminal from 80x30 to 120x40 while the Haven is open
- **THEN** the Haven fills the new size, and no parts of the smaller picture are left

### Requirement: Keep text inside its panel

Text that is too long SHALL be cut at the edge of its panel, or continue on the next line where the panel is made for that. It SHALL NOT break a frame or move other panels. A wide character, such as an emoji, fills two columns. It SHALL NOT be cut in half, and SHALL NOT push the text or the frame next to it out of line.

The lists of achievements, titles, snapshots, and Deep Layers SHALL scroll so that the highlighted entry stays in sight.

Known gaps: these lists do not scroll today, so what does not fit cannot be seen:

- the Haven, which shows all of its 14 rooms only from 21 rows
- the challenge menu, which shows all of its up to 14 challenges only from 19 rows, and in the large layout only from 35
- in The Deep, the mission offers (up to 18, all in sight only from 31 rows), the running missions, and the mercenaries, both in their list (8 at 24 rows, none at 16) and when a squad is chosen
- the timelines of the Time Vault (15 at 24 rows)

Two panels also break their frame today. Below 75 columns, long room names in the Haven run into the panel beside the list. From 62 to 94 columns, so do the marks for buildings in The Deep's list of Layers.

#### Scenario: Long name and title

- **WHEN** a hero's name and title leave no room for the zone on the one line of a 40x16 terminal
- **THEN** the line ends at the right edge, and the lines below it stay in place

#### Scenario: Wide character at the edge

- **WHEN** only one column is left in a panel and the next character is an emoji
- **THEN** the emoji is left out and the frame stays whole

### Requirement: Run every animation from one clock

Everything that moves or counts down on the screen SHALL take the time from one clock that tests can stop, and drawing SHALL NOT use random numbers. Drawing the same state twice with a stopped clock SHALL give the same picture, so that a test can compare whole screens with saved copies and find every unintended change.

Known gaps: these parts do not use the clock today, and those tests leave them out: the start screen, the animations of the Stormglass Exchange and of the Chrono Surge, the save status in the corner, and the last hint on the result screen of a minigame. The order of the mercenaries in The Deep also differs from one start of the game to the next.

#### Scenario: Same state, same picture

- **WHEN** a test stops the clock and draws the main view of the same hero twice
- **THEN** both pictures are equal
