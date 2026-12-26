# Dungeons

## Purpose

Define when a hero enters a dungeon, how its rooms connect, how the hero finds the key and the boss, and what the hero earns and keeps. The [`combat`](../combat/spec.md) and [`items`](../items/spec.md) capabilities cover enemy stats and item generation.

## Requirements

### Requirement: Discover and enter a dungeon

Each ordinary kill outside a dungeon SHALL have a 1% chance to reveal a dungeon at any Prestige Rank. A subzone boss, zone boss or kill inside a dungeon gives no roll. On success the hero SHALL enter immediately without a choice and skip the fishing discovery roll for that kill. The game uses the hero's current level and rank to choose the size and records the current zone for enemy scaling.

#### Scenario: Discovery roll succeeds

- **WHEN** the player kills an ordinary enemy while not in a dungeon and the 1% roll succeeds
- **THEN** a new dungeon is generated and becomes the active dungeon with the player placed at its entrance
- **AND** the zone the player was in is recorded on the dungeon for enemy scaling

#### Scenario: No discovery while already in a dungeon

- **WHEN** an enemy is killed while a dungeon is already active
- **THEN** no dungeon discovery roll occurs and no new dungeon is created

#### Scenario: Boss kills do not roll

- **WHEN** the player defeats a subzone boss or a zone boss
- **THEN** no dungeon discovery roll occurs for that kill

#### Scenario: Prestige does not change discovery rate

- **WHEN** the discovery roll is made at any prestige rank
- **THEN** the discovery chance remains 1% per kill, and prestige rank instead influences the generated dungeon's size and rewards

### Requirement: Choose a dungeon size

The base tier SHALL start at 0 below level 25, 1 at levels 25–74 or 2 at level 75 and above. Add one tier per two full Prestige Ranks, capped at 100 added tiers. The game SHALL then subtract one tier with 20% probability, leave the tier unchanged with 60% or add one with 20%. The result cannot fall below 0. Each size has a fixed grid, room count range and number of Treasure rooms.

#### Scenario: Low-level fresh character yields a small dungeon band

- **WHEN** a dungeon is rolled for a level-10, prestige-0 character
- **THEN** the base tier is 0 (Small) and the rolled size is Small or, on the +1 variance, Medium

#### Scenario: Prestige raises the size band

- **WHEN** a dungeon is rolled for a level-10 character at prestige rank 6
- **THEN** the base tier is 3 (Epic) before variance is applied

#### Scenario: Size fixes grid and room-count range

- **WHEN** the size roll gives a final tier in the table
- **THEN** the dungeon has the matching size, grid dimensions, room count range and Treasure count

| Tier | Size | Grid | Rooms | Treasure rooms |
|---|---|---|---|---|
| 0 | Small | 5×5 | 8–12 | 1 |
| 1 | Medium | 7×7 | 15–20 | 2 |
| 2 | Large | 9×9 | 25–30 | 3 |
| 3 | Epic | 11×11 | 35–45 | 5 |
| 4 or higher | Legendary | 13×13 | 50–65 | 8 |

#### Scenario: A low-level hero at P10

- **WHEN** a level 1 hero at P10 rolls a dungeon
- **THEN** even a roll of −1 leaves tier 4, so the dungeon is always Legendary

### Requirement: Carve a connected maze

The game SHALL choose a room count uniformly within the size range. A randomized depth-first walk from the grid center SHALL carve that many rooms, linking each new room both ways to its parent. Every room must be reachable from the Entrance. Unlinked neighbors have a wall between them. After special rooms are placed, each walled pair except those touching the Boss room SHALL have a 15% chance of gaining a link to form a loop.

#### Scenario: Room count stays within the size band

- **WHEN** a dungeon of a given size finishes generation
- **THEN** its total room count lies within that size's target room-count range

#### Scenario: Full connectivity

- **WHEN** any generated dungeon is inspected from the entrance
- **THEN** a path of connected rooms exists from the entrance to every other room, including the boss and elite rooms

### Requirement: Place the Entrance and the Boss room

Before adding loops the game SHALL place one Entrance in the dead end farthest from the grid center, then one Boss room in the remaining dead end farthest from the Entrance. A dead end has one link. Placement uses straight-line distance. The Boss room SHALL keep exactly one link and never block the path to the key. It can sit beside the Entrance only with a wall between them.

#### Scenario: Boss room is a dead end

- **WHEN** any dungeon is generated
- **THEN** the boss room has exactly one connection, and that connection does not lead to the entrance

### Requirement: Place the Elite and Treasure rooms

The Elite guarding the key SHALL occupy the remaining dead end farthest from the Entrance if at least 2 squares away. Otherwise use the farthest dead end that shares no edge with the Entrance, then the farthest remaining room meeting that condition. In small dungeons few dead ends remain, so the Elite seldom occupies one. The game SHALL place Treasure rooms randomly among the remaining rooms and make the rest Combat rooms.

#### Scenario: Elite requires exploration

- **WHEN** any dungeon is generated
- **THEN** the elite (key) room is not orthogonally adjacent to the entrance

#### Scenario: No dead end left for the elite

- **WHEN** the maze has only two dead ends, and the Entrance and the Boss room have taken both
- **THEN** the Elite room is the remaining room farthest from the entrance, and has more than one connection

#### Scenario: Treasure room count matches size

- **WHEN** a Legendary dungeon is generated
- **THEN** it contains exactly 8 Treasure rooms, one Entrance, one Elite, one Boss, and the rest Combat rooms

### Requirement: Enter and clear rooms

The Entrance starts clear. A Treasure room clears and gives its item on entry. Neither has enemies. A Combat, Elite or Boss room SHALL block departure until its enemy dies. Entering any room reveals its linked neighbors for navigation. A wall blocks that reveal. The game SHALL count a room as cleared on the first departure, including the Entrance. A return visit adds no fight, reward or cleared room.

#### Scenario: Treasure room auto-clears

- **WHEN** the player enters a Treasure room
- **THEN** the room is immediately cleared, no enemy is fought, and a treasure item is produced

#### Scenario: Combat room blocks departure until cleared

- **WHEN** the player enters a Combat, Elite, or Boss room for the first time
- **THEN** combat starts and the player cannot move to another room until the room's enemy is defeated

#### Scenario: Backtracking through cleared rooms

- **WHEN** the player re-enters a room already marked cleared
- **THEN** no new combat begins and the cleared-room count is not incremented again
- **AND** a cleared Treasure room gives no second item and no second Stormglass cache

### Requirement: Time each step through the dungeon

The hero SHALL move one room at a time. Count time only while the current room is clear and reset it on each move. Move on the first tick to reach 2.5 seconds for a new room or 0.8 seconds for a cleared one. A speed bonus of P percent from [`god-items`](../god-items/spec.md) scales both thresholds by `1 − P/100`.

Known gap: Eight 100 ms ticks add up to just under 0.8 seconds on the movement timer. With no speed bonus, a cleared room takes 9 ticks instead of 8.

#### Scenario: Movement without a bonus

- **WHEN** the hero starts moving from a cleared room with no dungeon speed bonus
- **THEN** entering an unexplored room takes 25 ticks and entering a cleared one takes 8

#### Scenario: Movement blocked during combat

- **WHEN** the current room's combat is not yet resolved
- **THEN** the move timer does not advance the player and no room transition occurs

#### Scenario: Speed bonus shortens the interval

- **WHEN** a 50% dungeon-speed bonus is active
- **THEN** the hero reaches the 1.25-second threshold for a new room on tick 13 and the 0.4-second threshold for a cleared room on tick 4

### Requirement: Choose the shortest route

The hero SHALL head for the nearest revealed, unentered room by number of steps. With the key, the hero SHALL prefer the shortest known route to the Boss room, fighting in new rooms along the way. Every intermediate room must be revealed or visited. The boss can still be hidden. If no route qualifies, exploration continues. The boss's defeat ends the run and forfeits unvisited rooms, including treasure.

#### Scenario: Key found with rooms still unexplored

- **WHEN** the hero gets the key while a revealed Treasure room is 1 step away and the boss room is 4 steps away along revealed rooms
- **THEN** the hero heads for the boss room, not the Treasure room
- **AND** the Treasure room is lost when the boss is defeated, unless the path led through it

#### Scenario: The last step is still hidden

- **WHEN** the hero holds the key and only the Boss room on a route is still hidden from the explorer
- **THEN** the hero follows that route even if another unexplored room is closer

#### Scenario: A hidden step blocks a route

- **WHEN** every route to the boss includes a hidden intermediate room
- **THEN** the hero explores the closest revealed unentered room instead

### Requirement: Require the Elite's key

Defeating the Elite SHALL grant the key once and unlock the Boss room. The explorer SHALL skip the Boss room when choosing a route until the hero has the key.

#### Scenario: Elite grants the key

- **WHEN** the Elite room's guardian is defeated for the first time
- **THEN** the key is acquired and the boss room becomes an unlocked target

#### Scenario: Boss skipped without key

- **WHEN** the boss room is revealed but the key has not been found
- **THEN** the auto-explorer does not select the boss room as its next destination

### Requirement: Scale enemies to the discovery zone

Dungeon enemies SHALL use the first subzone of the zone where the dungeon was found. Combat rooms have ordinary enemies. Elite and Boss enemies are stronger and attack faster (see [`combat`](../combat/spec.md) for the multipliers and intervals). An enemy SHALL appear only after the hero has finished recovering from the previous kill.

#### Scenario: Enemies scale to the discovery zone

- **WHEN** a dungeon discovered in a higher zone spawns any enemy
- **THEN** that enemy's base stats derive from the dungeon's stored discovery zone, not the player's current overworld zone
- **AND** they are those of the zone's first subzone, even when the dungeon was found in its last

### Requirement: Award kill XP and a dungeon completion bonus

Every dungeon kill SHALL give normal kill XP (see [`character-progression`](../character-progression/spec.md)). Only Combat rooms roll ordinary enemy drops (see [`items`](../items/spec.md)). The Elite and boss drop no items. Defeating the boss SHALL add a uniform bonus within the dungeon's size range, announce the defeat in the ticker and end the run. No other bonus changes this extra XP.

#### Scenario: Roll bonus XP on completion

- **WHEN** the hero kills the dungeon boss
- **THEN** the game adds the following XP to the normal kill award, including both ends of each range

| Size | Extra XP |
|---|---|
| Small | 1,000–1,500 |
| Medium | 2,000–3,000 |
| Large | 4,000–6,000 |
| Epic | 8,000–12,000 |
| Legendary | 15,000–25,000 |

#### Scenario: Boss completion bonus

- **WHEN** the dungeon boss is defeated in a Large dungeon
- **THEN** a bonus experience reward in the range 4,000–6,000 is granted on top of the boss kill experience, and the dungeon is cleared and completed
- **AND** the bonus is in that range at every prestige rank

### Requirement: Grant one item per Treasure room

A Treasure room SHALL roll mob rarity with prestige and Workshop bonuses, then raise it by 1 step for Small, Medium or Large, 2 for Epic or 3 for Legendary, capped at Legendary. Minimum rarities are Magic, Rare and Epic respectively. Item level is 10 times the current zone number. The hero SHALL equip upgrades as in [`items`](../items/spec.md). At P15 or after discovery, the room also pays a Stormglass cache (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Treasure rarity boost by size

- **WHEN** a Treasure room item is generated in an Epic dungeon
- **THEN** the item's rolled rarity is raised by 2 tiers, not exceeding Legendary
- **AND** an item that rolled Common comes out Rare

#### Scenario: A cache before the first salvage

- **WHEN** a hero at P15 enters a Treasure room before discovering Stormglass and equips its item
- **THEN** the cache pays once but does not discover Stormglass

### Requirement: Leave safely on death or stalemate

Death or a 60-second stalemate in any dungeon fight, including an Elite or boss, SHALL end the run and restore full HP without costing prestige. The hero keeps XP and items already gained. Death leaves zone progress intact. A stalemate SHALL send the hero to Subzone 1 of the highest zone with a defeated boss, or Zone 1 if none, with the kill count reset to zero (see [`combat`](../combat/spec.md)).

#### Scenario: Death exits with no prestige loss

- **WHEN** the player's HP reaches zero while inside a dungeon
- **THEN** the dungeon is abandoned, the player survives with HP restored, and prestige rank is unchanged

#### Scenario: Stalemate timeout abandons the dungeon

- **WHEN** a single dungeon fight lasts 60 seconds without resolving
- **THEN** the player retreats out of the dungeon safely with no prestige loss and the dungeon is cleared from the active state
- **AND** a hero who found it in Zone 6, with Zone 5 the highest zone with a defeated boss, is now in Zone 5, subzone 1, with 0 kills

### Requirement: Dungeon runs need no player input

The hero SHALL explore and fight automatically. The player cannot steer, skip rooms or abandon the run at will. Only boss defeat, death, stalemate or prestige ends a run. There is no overall time limit. Saving and restarting SHALL preserve the dungeon, current room, cleared rooms and key. Time away does not advance the run.

#### Scenario: Game closed inside a dungeon

- **WHEN** the player closes the game with 9 of 17 rooms cleared and the key in hand, and comes back 8 hours later
- **THEN** the hero is in the same room of the same dungeon, with 9 rooms cleared and the key, and goes on exploring

#### Scenario: Prestige inside a dungeon

- **WHEN** the hero prestiges while inside a dungeon
- **THEN** the dungeon is gone and the new run starts in Zone 1

### Requirement: Zone progress stands still inside a dungeon

Enemies defeated inside a dungeon SHALL NOT count toward the kills that bring out a subzone boss (see [`zones`](../zones/spec.md)). When a run ends with the boss defeated or the hero dead, the hero SHALL be back in the same zone and subzone, with the kill count from the moment the dungeon was found. A subzone boss that is due SHALL wait outside and change nothing in the dungeon.

#### Scenario: Kill count after a dungeon

- **WHEN** a hero with 6 kills in the subzone finds a dungeon, defeats 12 enemies inside it, and then its boss
- **THEN** the subzone kill count is still 6

#### Scenario: A boss that is due waits outside

- **WHEN** the tenth kill in a subzone finds a dungeon
- **THEN** the dungeon follows its own rules, and the subzone boss appears after the hero has left it

### Requirement: What the dungeon map shows

The dungeon map SHALL show the layout, connections and Boss room from the start. Other unvisited rooms look unexplored even when revealed for navigation. Once visited, they show their type or the cleared Combat symbol. When the whole map does not fit, the view SHALL follow the hero and keep the current room in sight. The status line gives dungeon size, cleared and total rooms, and key status.

#### Scenario: Treasure is not given away

- **WHEN** a Treasure room is next to the hero but has not been entered
- **THEN** the map shows it as unexplored, like any other room
- **AND** after the hero has been inside, the map shows it as a Treasure room

#### Scenario: Goal visible from the start

- **WHEN** the hero has just entered a dungeon whose map fits the terminal
- **THEN** the map shows the boss room and the full layout, with 0 rooms cleared and no key

#### Scenario: Map larger than the terminal

- **WHEN** the hero explores a Large dungeon on an 80x30 terminal
- **THEN** two rows of the 9x9 grid are not drawn, and they are never the ones around the hero
