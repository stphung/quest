# Dungeons Specification

## Purpose

Define the dungeon, a side activity the hero comes upon by chance: how it is discovered after a kill and immediately entered, how its grid of connected rooms is procedurally generated, the room types and the auto-exploration that walks them, the boss-key gating, the dungeon-specific combat cadence, the rewards for clearing rooms and defeating the dungeon boss, and the safe-exit rules on death or stalemate. Enemy stat pipelines and item generation belong to the combat and items capabilities and appear here only as inputs and outputs.

## Requirements

### Requirement: Dungeon Discovery And Entry

The system SHALL roll for dungeon discovery each time the player defeats an ordinary enemy in the open world, using a fixed 1% (0.01) chance per kill independent of prestige rank. Killing a subzone boss or a zone boss SHALL NOT roll, and neither SHALL a kill inside a dungeon. On a successful roll the system SHALL immediately generate and enter a dungeon shaped by the player's current character level, prestige rank, and current zone, storing that zone as the dungeon's scaling zone. The player SHALL NOT be asked first, and cannot decline. A dungeon discovery in a given kill SHALL suppress the fishing-spot discovery roll for that same kill.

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

### Requirement: Dungeon Size Determination

The system SHALL determine dungeon size from a base tier equal to a level component plus a prestige component: the level component is 0 below character level 25, 1 from level 25 to 74, and 2 at level 75 and above; the prestige component is the prestige rank divided by 2 (integer division). The system SHALL then apply a variance roll of -1 tier at 20% probability, no change at 60%, and +1 tier at 20%, clamped to a minimum tier of 0. Tiers map to Small (5x5 grid), Medium (7x7), Large (9x9), Epic (11x11), and Legendary (13x13) at tier 4 and above.

#### Scenario: Low-level fresh character yields a small dungeon band

- **WHEN** a dungeon is rolled for a level-10, prestige-0 character
- **THEN** the base tier is 0 (Small) and the rolled size is Small or, on the +1 variance, Medium

#### Scenario: Prestige raises the size band

- **WHEN** a dungeon is rolled for a level-10 character at prestige rank 6
- **THEN** the base tier is 3 (Epic) before variance is applied

#### Scenario: Size fixes grid and room-count range

- **WHEN** a dungeon of a given size is generated
- **THEN** its grid dimensions and target room-count range are fixed by size: Small 8-12 rooms, Medium 15-20, Large 25-30, Epic 35-45, Legendary 50-65

### Requirement: Procedural Room Generation

The system SHALL carve the dungeon as a connected maze using a randomized depth-first (recursive-backtracker) walk that begins at the grid center and continues until a target room count, rolled within the size's room-count range with each number equally likely, is reached. Each new room SHALL be linked, in both directions, to the room it was carved from. Neighboring rooms without a link have a wall between them. The generator SHALL additionally link such neighbors at a 15% (0.15) per-pair chance to create loops, while never adding an extra connection to the boss room. Every room in the finished dungeon SHALL be reachable from the entrance.

#### Scenario: Room count stays within the size band

- **WHEN** a dungeon of a given size finishes generation
- **THEN** its total room count lies within that size's target room-count range

#### Scenario: Full connectivity

- **WHEN** any generated dungeon is inspected from the entrance
- **THEN** a path of connected rooms exists from the entrance to every other room, including the boss and elite rooms

### Requirement: Special Room Placement

The system SHALL place exactly one Entrance room, exactly one Elite room, and exactly one Boss room, plus a size-determined number of Treasure rooms (Small 1, Medium 2, Large 3, Epic 5, Legendary 8) picked at random from the rest; all remaining rooms SHALL be Combat rooms. A dead end is a room with exactly one connection, and distances here are straight lines across the grid. The special rooms SHALL be placed in this order, before the extra connections are added:

1. The Entrance is the dead end farthest from the grid center.
2. The Boss room is the remaining dead end farthest from the entrance. It SHALL keep exactly one connection, so it can never block the path to the key.
3. The Elite room (the key guardian) is the remaining dead end farthest from the entrance, if one lies at least 2 squares away. Otherwise it is the farthest dead end that is not directly beside the entrance, and if there is none, the farthest room of any kind that is not directly beside it.

The Elite room SHALL therefore never be directly beside the entrance, but it is not always a dead end. In small dungeons it seldom is, because few dead ends are left. The Boss room SHALL never be linked to the entrance, but it can lie on the next square with a wall between them.

#### Scenario: Boss room is a dead end

- **WHEN** any dungeon is generated
- **THEN** the boss room has exactly one connection, and that connection does not lead to the entrance

#### Scenario: Treasure room count matches size

- **WHEN** a Legendary dungeon is generated
- **THEN** it contains exactly 8 Treasure rooms, one Entrance, one Elite, one Boss, and the rest Combat rooms

#### Scenario: Elite requires exploration

- **WHEN** any dungeon is generated
- **THEN** the elite (key) room is not orthogonally adjacent to the entrance

#### Scenario: No dead end left for the elite

- **WHEN** the maze has only two dead ends, and the Entrance and the Boss room have taken both
- **THEN** the Elite room is the remaining room farthest from the entrance, and has more than one connection

### Requirement: Room Types And Entry Behavior

The system SHALL treat each room type distinctly on first entry: an Entrance room has no enemy and starts cleared; a Treasure room has no combat, auto-clears on entry, and yields an item; a Combat room, an Elite room, and a Boss room each start combat that must be won before the player may leave. Entering a room SHALL mark the previously occupied room as cleared exactly once and reveal any hidden rooms connected to the newly entered room (a neighbor behind a wall stays hidden); re-entering an already-cleared room SHALL NOT start combat again, re-count it as cleared, or yield anything more.

Known gap: a Treasure room gives another item and another Stormglass cache today each time the hero walks back through it.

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

### Requirement: Auto-Exploration Movement

The system SHALL auto-explore the dungeon using shortest-path navigation (the fewest rooms) through the rooms revealed so far, advancing one room each time an accumulating move timer reaches its interval: 2.5 seconds when entering a new (unexplored) room and 0.8 seconds when traveling through already-cleared rooms. Movement SHALL be blocked while the current room is not yet cleared; the timer SHALL run only while it is, and SHALL start again from zero after each move. A god-item dungeon-speed bonus of P percent SHALL reduce the effective interval by multiplying it by (1 - P/100).

Until the key is held, the explorer SHALL head for the revealed, unentered room that is the fewest steps away. Once the key is held, it SHALL head straight for the boss room by the shortest path through revealed rooms, fighting through any unentered room on that path. If no such path is known yet, it SHALL go on exploring until one is. Rooms it has not entered when the boss falls, Treasure rooms included, SHALL be lost.

#### Scenario: New-room versus travel cadence

- **WHEN** the current room is cleared and a next room is chosen
- **THEN** the player moves after 2.5 seconds if that room is unexplored, or after 0.8 seconds if it is an already-cleared room being traveled through

#### Scenario: Movement blocked during combat

- **WHEN** the current room's combat is not yet resolved
- **THEN** the move timer does not advance the player and no room transition occurs

#### Scenario: Speed bonus shortens the interval

- **WHEN** a 50% dungeon-speed bonus is active
- **THEN** the effective new-room interval is 1.25 seconds and the travel interval is 0.4 seconds

#### Scenario: Key found with rooms still unexplored

- **WHEN** the hero gets the key while a revealed Treasure room is 1 step away and the boss room is 4 steps away along revealed rooms
- **THEN** the hero heads for the boss room, not the Treasure room
- **AND** the Treasure room is lost when the boss is defeated, unless the path led through it

### Requirement: Boss Key Gating

The system SHALL require the boss key before the auto-explorer routes to the boss room. Defeating the Elite room's guardian SHALL grant the key exactly once and unlock the boss. Until the key is held, the explorer SHALL skip the boss room when choosing where to go next.

#### Scenario: Elite grants the key

- **WHEN** the Elite room's guardian is defeated for the first time
- **THEN** the key is acquired and the boss room becomes an unlocked target

#### Scenario: Boss skipped without key

- **WHEN** the boss room is revealed but the key has not been found
- **THEN** the auto-explorer does not select the boss room as its next destination

### Requirement: Dungeon Combat Cadence And Enemy Scaling

The enemy of an Elite or Boss room SHALL attack faster and be stronger than the enemy of a Combat room, which is an ordinary enemy; `combat` has the attack intervals and the stat multipliers of all three. Dungeon enemies SHALL be scaled from the dungeon's stored discovery zone, always as if in its first subzone. The enemy of a newly entered room SHALL appear only when the health recovery from the last kill is complete.

#### Scenario: Enemies scale to the discovery zone

- **WHEN** a dungeon discovered in a higher zone spawns any enemy
- **THEN** that enemy's base stats derive from the dungeon's stored discovery zone, not the player's current overworld zone
- **AND** they are those of the zone's first subzone, even when the dungeon was found in its last

### Requirement: Dungeon Rewards

The system SHALL award experience for every enemy defeated inside the dungeon, the same as for an open-world kill (see `character-progression`), and accumulate it into the dungeon run's tally. Enemies in Combat rooms SHALL also roll the ordinary enemy item drop (see `items`); the elite and the boss SHALL drop no item. Entering a Treasure room SHALL generate an item whose rarity starts from the ordinary enemy rarity roll, is boosted by the dungeon size (+1 tier for Small, Medium, and Large; +2 for Epic; +3 for Legendary, capped at Legendary rarity) and whose item level derives from the player's current zone (10 times the zone id), and that item SHALL be auto-equipped when it is an upgrade. The item is therefore at least Magic in Small, Medium, and Large dungeons, at least Rare in Epic ones, and at least Epic in Legendary ones. A Treasure room also pays a Stormglass cache (see `stormglass`). Defeating the dungeon boss SHALL grant the boss kill experience plus a size-scaled bonus reward (Small 1000-1500, Medium 2000-3000, Large 4000-6000, Epic 8000-12000, Legendary 15000-25000) that no other bonus changes, report the run's total experience and number of Treasure items as a completion event, and end the dungeon.

#### Scenario: Treasure rarity boost by size

- **WHEN** a Treasure room item is generated in an Epic dungeon
- **THEN** the item's rolled rarity is raised by 2 tiers, not exceeding Legendary
- **AND** an item that rolled Common comes out Rare

#### Scenario: Boss completion bonus

- **WHEN** the dungeon boss is defeated in a Large dungeon
- **THEN** a bonus experience reward in the range 4000-6000 is granted on top of the boss kill experience, and the dungeon is cleared and completed
- **AND** the bonus is in that range at every prestige rank

### Requirement: Safe Exit On Death And Stalemate

The system SHALL treat death inside a dungeon as a safe exit: the player leaves the dungeon, the active dungeon is discarded, player HP is restored, and no prestige rank is lost, in contrast to an overworld boss death which resets subzone progress. Experience and items already gained in the dungeon SHALL be kept; only the rest of the dungeon is lost. A dungeon fight that stalls for 60 seconds, elite and boss fights included, SHALL trigger a retreat that likewise abandons the dungeon with no prestige loss, preventing the uncleared room's enemy from respawning in an endless loop ("Zone progress stands still inside a dungeon" names a case in which this does not hold today). Unlike death, this retreat SHALL also take the player back to subzone 1 of the highest zone with a defeated boss (Zone 1 if there is none) and set the subzone kill count to zero.

#### Scenario: Death exits with no prestige loss

- **WHEN** the player's HP reaches zero while inside a dungeon
- **THEN** the dungeon is abandoned, the player survives with HP restored, and prestige rank is unchanged

#### Scenario: Stalemate timeout abandons the dungeon

- **WHEN** a single dungeon fight lasts 60 seconds without resolving
- **THEN** the player retreats out of the dungeon safely with no prestige loss and the dungeon is cleared from the active state
- **AND** a hero who found it in Zone 6, with Zone 5 the highest zone with a defeated boss, is now in Zone 5, subzone 1, with 0 kills

### Requirement: Dungeon runs need no player input

The system SHALL explore and fight through a dungeon by itself. In normal play the player SHALL NOT be able to steer the hero, skip a room, or leave early. A run SHALL end only when its boss is defeated, when the hero dies, when a fight stalls, or when the hero prestiges. There SHALL be no time limit on the run as a whole. The run SHALL be saved with the hero, and after a restart it SHALL go on from the same room, with the same rooms cleared, key, and experience tally. Time spent away from the game SHALL NOT advance it.

#### Scenario: Game closed inside a dungeon

- **WHEN** the player closes the game with 9 of 17 rooms cleared and the key in hand, and comes back 8 hours later
- **THEN** the hero is in the same room of the same dungeon, with 9 rooms cleared and the key, and goes on exploring

#### Scenario: Prestige inside a dungeon

- **WHEN** the hero prestiges while inside a dungeon
- **THEN** the dungeon is gone and the new run starts in Zone 1

### Requirement: Zone progress stands still inside a dungeon

Enemies defeated inside a dungeon SHALL NOT count toward the kills that bring out a subzone boss (see `zones`). When a run ends with the boss defeated or the hero dead, the hero SHALL be back in the same zone and subzone, with the kill count from the moment the dungeon was found. A subzone boss that is due SHALL wait outside and change nothing in the dungeon.

Known gap: a dungeon found with the kill that brings out the boss, about one in ten, takes the boss's rules along today. Every Combat room gives an item from the boss table. A fight that lasts 60 seconds moves the hero to subzone 1 of the zone while the dungeon goes on. In the last subzone of Zone 10, a hero without the Stormbreaker cannot hurt any enemy in the dungeon.

#### Scenario: Kill count after a dungeon

- **WHEN** a hero with 6 kills in the subzone finds a dungeon, defeats 12 enemies inside it, and then its boss
- **THEN** the subzone kill count is still 6

#### Scenario: A boss that is due waits outside

- **WHEN** the tenth kill in a subzone finds a dungeon
- **THEN** the dungeon follows its own rules, and the subzone boss appears after the hero has left it

### Requirement: What the dungeon map shows

While a dungeon is active the system SHALL show a map of it. The map SHALL show every room, every connection, and the place of the boss room from the start. Any other room SHALL show only as unexplored until the hero enters it, whether or not it has been revealed; from then on the map SHALL show what it was. On a terminal too small for the whole map, its bottom and right-hand parts SHALL be cut off, and it does not scroll to follow the hero. The system SHALL also show the dungeon's size, the number of rooms cleared out of the total, and whether the key is held. A room SHALL count as cleared when the hero first moves out of it, the Entrance included.

#### Scenario: Treasure is not given away

- **WHEN** a Treasure room is next to the hero but has not been entered
- **THEN** the map shows it as unexplored, like any other room
- **AND** after the hero has been inside, the map shows it as a Treasure room

#### Scenario: Goal visible from the start

- **WHEN** the hero has just entered a dungeon
- **THEN** the map shows the boss room and the full layout, with 0 rooms cleared and no key

#### Scenario: Map larger than the terminal

- **WHEN** the hero explores a Large dungeon on an 80x30 terminal
- **THEN** the two bottom rows of the 9x9 grid are not drawn, and the hero is out of sight while in them
