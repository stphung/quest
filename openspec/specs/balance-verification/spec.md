# Balance Verification Specification

## Purpose

Balance verification is the set of automatic checks that play the game without a screen, much faster than a player could, and fail when the game no longer moves at the pace it promises. This capability records each promise with its numbers. It also says where a simulated game follows the rules of the real one, where it takes shortcuts, and how far a run can be repeated. The balance numbers themselves belong to the capability of each system.

## Requirements

### Requirement: Every change is checked

The project SHALL run six checks on every pull request (a proposed change to the game), and a final check SHALL pass only when all six have passed:

| Check | Fails when |
|---|---|
| Format | the code is not in the standard format |
| Lint | the Rust linter gives a warning |
| Tests | a test fails, including the tests that need Act 2 switched on |
| Balance | a promise in this capability is broken |
| Security | a library that the game uses has a known vulnerability or was withdrawn by its publisher |
| Coverage | tests run less than 90 percent of the lines of the game rules, or less than 73 percent of the lines for input and saving |

`make check` SHALL run the same checks on a developer's computer. It SHALL name every check that it skipped because a tool is missing; a skipped check has not passed.

A promise MUST hold for every seed named with it, so one miss fails the check. The limits are loose on purpose, because a change to the game that rolls one random number more or less gives every seed a different run. A broken promise is therefore a sign of a real change, not of chance.

#### Scenario: One seed misses a limit

- **WHEN** a change makes a new hero reach level 20 after 70 minutes with one of the five seeds, and within 1 hour with the other four
- **THEN** the balance check fails, and so does the final check

#### Scenario: A tool is missing

- **WHEN** `make check` runs on a computer without the coverage tool, and everything else passes
- **THEN** the other checks run, and coverage is listed as skipped

### Requirement: A new hero gets going within two hours

The system SHALL keep a new hero moving without any decision by the player. The check plays 2 hours of game time (72,000 ticks) from Prestige Rank 0, once with each of the seeds 1, 4, 7, 10, and 13. In every run the hero SHALL:

- enter Zone 2 or a higher zone within 45 minutes
- reach level 20 within 1 hour
- defeat at least 300 ordinary enemies, counting those in dungeons
- defeat at least 15 subzone bosses, zone bosses included
- get at least 50 items from defeated enemies
- die at most 40 times, counting every death, also one that makes the hero retreat (see combat)
- unlock at least 5 achievements

#### Scenario: Enemies become too strong

- **WHEN** a change makes a new hero need 50 minutes to enter Zone 2
- **THEN** the check fails

#### Scenario: A slow start within the limits

- **WHEN** a new hero enters Zone 2 after 40 minutes, reaches level 20 after 55 minutes, and meets the other limits
- **THEN** the check passes for that seed

#### Scenario: Bosses defeat a new hero too often

- **WHEN** a change makes a new hero lose to bosses 41 times in 2 hours, retreating each time
- **THEN** the check fails

### Requirement: The prestige loop works within six hours

The system SHALL let a hero prestige again and again and put the Prestige Ranks to use. The check plays 6 hours of game time (216,000 ticks), once with each of the seeds 1, 5, and 9. The hero starts at Prestige Rank 0 with the Stormbreaker and follows the "optimal" plan (see "A plan stands in for the player" below). In every run the hero SHALL:

- prestige at least 3 times
- earn at least 15 Prestige Ranks, and at least as many as its purchases cost
- win at least 8 challenges
- build or upgrade at least 6 Haven rooms
- unlock at least 12 achievements, counting the one for the Stormbreaker

The plan hands out 17 challenge wins with one Prestige Rank each, so the limits for challenges and for earned ranks hold almost by themselves.

#### Scenario: A room is free by mistake

- **WHEN** a change builds Haven rooms without taking their price from the hero
- **THEN** the rooms cost more than the hero earned, and the check fails

#### Scenario: Prestige stops working

- **WHEN** a change leaves the hero unable to reach the level for its third prestige within 6 hours
- **THEN** the check fails

### Requirement: Endgame systems open within thirty hours

The system SHALL let the endgame systems open the zones that depend on them. The check plays 30 hours of game time (1,080,000 ticks), once with each of the seeds 1 and 9. The hero starts at Prestige Rank 200 with the Stormbreaker and follows the "speedrun" plan. In every run the hero SHALL:

- clear Layer 25 of the Deep or a deeper one
- have cleared the Layers that open the Fracture zones up to Zone 27 or higher
- complete at least 4 Woven Patterns
- have completed the patterns that open the Loom zones up to Zone 31 or higher
- reach Ascension I or higher
- enter Zone 13 or a higher zone
- reach level 100 or higher

The plan hands out Layers and patterns on a schedule. The first four limits therefore check which zones belong to which Layers and patterns, and not that a player can earn them in 30 hours. They do not look at the Prestige Rank and the Ascension that those zones need as well (see zones).

#### Scenario: A Layer no longer opens its zones

- **WHEN** a change makes Layer 30 no longer open Zones 27 to 30
- **THEN** the check fails, although the hero clears the Layer as before

### Requirement: Every first voyage arrives

The system SHALL bring the first Act 2 crossing (see vessel-act2) to the Tree for every way of playing it. The check sails it with five crews, forty times each, with the seeds 1 to 40 and a simulated clock. On every crossing the ship SHALL find at least one road that it can take at every junction, and SHALL arrive after no fewer than 20 and no more than 200 full sea-days. More limits depend on the crew:

| Crew | Pace | Road at a junction | The player looks in | Usually adrift | Also |
|---|---|---|---|---|---|
| Thrifty | Steady | the cheapest | every 6 hours | at most 1 | the player usually finds provisions below 10 at least once |
| Hasty | Grueling | the dearest | every 6 hours | no limit | hull wear is 2 or more at the end |
| Random | Steady | any, by chance | every 6 hours | at most 1 | |
| Careful | Restful | the cheapest | every 6 hours | none | |
| Neglectful | Steady | the cheapest, with nobody at a station | every 48 hours | no limit | |

Weather and nights are luck. At most 5% of a crew's crossings SHALL miss a limit marked "usually", and none SHALL be adrift more than once beyond it.

Cheap and dear mean the price of a road in provisions. A ship is adrift when its provisions have run out. The crossings after the first one have their own limits (see "Ferry-Era Balance Envelope" in vessel-act2), which the tests check.

#### Scenario: A crew is stranded

- **WHEN** a change closes every road whose price is higher than the provisions on board, and a crew comes to a junction where it cannot pay for any road
- **THEN** the crew finds no road that it can take, and the check fails

#### Scenario: Thrift becomes too easy

- **WHEN** a change lets the thrifty crew keep 30 provisions or more on every crossing
- **THEN** the check fails

#### Scenario: One unlucky crossing

- **WHEN** one of the random crew's 40 crossings is adrift twice
- **THEN** the check passes, and it fails when three of them are

### Requirement: A simulated hero follows the rules of the game

The checks that play a hero SHALL run every tick by the rules of the running game, not by a copy of them: fights, experience, items, zones, fishing, dungeons, discoveries, and achievements. The level needed for a prestige, the prices of Haven rooms and of Ascension, and the gates of zones MUST come from the game as well.

No promise covers what a simulated hero does not go through:

- It is always in play. Time away and saving are not checked.
- Hours of play pass in seconds, so everything that follows the real clock gives almost nothing: Loom production, the Prestige Ranks from the Weave Rate, Deep missions, and Power Cores.

#### Scenario: A rule changes in the game

- **WHEN** a change doubles the HP of every enemy
- **THEN** the simulated heroes fight the stronger enemies in the next check, without a change to the check itself

#### Scenario: A system on the real clock

- **WHEN** a change halves the production of the Loom
- **THEN** the balance check still passes, because no promise covers it

### Requirement: A plan stands in for the player

In the checks for the prestige loop and the endgame, a fixed plan SHALL decide for the player. It SHALL also hand out what a player would have to earn in challenges, at the Soulforge, in the Deep, and in the Loom:

| | Optimal plan | Speedrun plan |
|---|---|---|
| Haven, known from the start | on each tick, the first room or upgrade in a fixed order that the hero can pay for; no Storm Forge | the same, with the Storm Forge last |
| Prestige, keeping the most powerful items that the Vault has room for | after 15 minutes without a new highest zone | after 6 minutes without one |
| Ascension | as soon as the hero meets the conditions | the same |
| Challenges | a win every 20 minutes, for 1 Prestige Rank and 3,000 Stormglass | a win every 10 minutes, for 1 Prestige Rank and 6,000 Stormglass |
| Soulforge | +7 on all seven slots at Prestige Rank 15 | +10 on all seven slots at Prestige Rank 10 |
| Storm Sigils | three of grade A at 3,000 Stormglass, for 3,000 | three of grade S+ at 1,500 Stormglass, for 4,000 or all there is |
| The Deep | from Prestige Rank 15 on, a Layer every hour, down to Layer 25 | from Prestige Rank 15 on, a Layer every 30 minutes, down to Layer 30 |
| The Loom | from Prestige Rank 20 on, a pattern after 1.5 times its longest hold time | from Prestige Rank 15 on, a pattern after its longest hold time |

The hold time is how long a pattern's rate has to be kept up (see loom). A pattern SHALL take at least 6 minutes. The start rank counts for the ranks in the last two rows, even when the hero has spent it.

Haven rooms, prestiges, and Ascension SHALL follow the real conditions and prices. Storm Sigils cost the Stormglass in the table, not their real price. The other rows are gifts: the hero gets them whatever it could really earn, without Soulforge attempts, missions, or Loom production.

#### Scenario: Items in the Vault

- **WHEN** the plan has built the Vault up to tier 2, and the hero prestiges with items in all seven slots
- **THEN** the hero keeps the three most powerful ones

#### Scenario: Challenge wins are a gift

- **WHEN** the 6 hour check runs
- **THEN** the hero wins a challenge every 20 minutes, 17 in all, whatever its level

#### Scenario: Haven rooms are not a gift

- **WHEN** the hero has spent its last Prestige Rank
- **THEN** no Haven room is built until a prestige or a challenge win brings a new one

### Requirement: What can be repeated

Every automatic check SHALL use fixed seeds, and two runs with the same seed SHALL give the same result, so that a failure can be looked into with the same numbers. The clock of the voyage check is simulated, and all its chance follows the seed.

A hero made inside a test SHALL be the same every time, except for its identifier, when it is made with the same seed and the same creation time. The tool that writes a test hero to a folder (see below) rolls the hero's items anew every time.

#### Scenario: Look into a failed voyage

- **WHEN** the voyage check fails for the hasty crew with seed 3, and a developer runs it again with the same seed
- **THEN** the crossing goes the same way, day by day, and fails at the same limit

#### Scenario: Make the same test hero twice

- **WHEN** a test makes the hero in mid-game twice with the same seed and the same creation time
- **THEN** both heroes have the same level, zone, and items

### Requirement: The simulation of the Deep is only a guide

The system SHALL offer a simulation of the Deep on a simulated clock, for trying out balance changes. It leads a company in one of four ways for a chosen number of hours and reports the result. It has no limits, and no automatic check runs it. Mission results, injuries, recruits, prices, and guild ranks follow the rules of the game (see deep), but it never promotes a mercenary, and these things differ:

| | Simulation | Running game |
|---|---|---|
| Events during a mission | A mission has them. Nobody answers, so they settle themselves. That can move the end of the mission, and it costs a Breakthrough up to 10 percent of its power | None |
| Squad | Has to reach the Power that the mission recommends, and most Breakthroughs from Layer 8 on need a Medic. It can be larger than 5 | Any 1 to 5 available mercenaries |
| Length of a mission | Worked out at the launch | Fixed when the mission is offered |
| Offers | Only a Breakthrough on the frontier and one Construction, on any cleared Layer, come back after a launch. The rest comes back when all offers are used up, or when no mission runs and none can start | Every offer except a Construction comes back at once, and all are drawn up again every 6 hours. Construction is offered only on the two Layers before the frontier |
| Layer 30 | A Breakthrough is on offer even while the Gateway is closed | The Gateway Expedition takes its place until the Gateway is open |
| Free Supply Runs | All that start between midnight (UTC) and the next change of the recruits, and one on Layer 1 when nothing is affordable | Only the one on the frontier Layer when nothing is affordable |
| Free recruit | A Vanguard, when at most one mercenary is available, no mission runs, and there are fewer than 50 Warband Marks | The cheapest recruit, when nobody is available, no mission runs, and no recruit is affordable |

#### Scenario: A weak squad

- **WHEN** a company has 20 Power in all, and a Breakthrough on Layer 1 recommends 25
- **THEN** the simulation does not start it, while a player in the running game could

### Requirement: Simulations leave the player's saves alone

A simulated game SHALL keep its hero in memory, and SHALL NOT read or write a save file. The tool that makes a test hero SHALL write it to the folder that `QUEST_DIR` names (see persistence). Without `QUEST_DIR` it writes to the player's own save folder, and replaces files with the same name without asking.

#### Scenario: Check next to a real save

- **WHEN** a developer who also plays the game runs all balance checks
- **THEN** the developer's own heroes and shared progress stay as they were

#### Scenario: Test hero in its own folder

- **WHEN** the tool makes a hero in mid-game with `QUEST_DIR` set to an empty folder
- **THEN** the hero is saved there, and the player's own save folder does not change
