# Balance verification

## Purpose

The progression and voyage simulators play Quest without a screen. These checks set lower bounds for progress and upper bounds for some setbacks. This capability defines what each check measures, which decisions the simulator makes and which outcomes it grants. The other capabilities define the game rules themselves.

## Requirements

### Requirement: Every change is checked

Every pull request to `main` SHALL pass all six checks. A single progression seed missing any limit fails the balance check. The thresholds allow for changes to the sequence of random rolls. Locally, `make check` SHALL list any checks skipped for missing tools. `make check-full` uses its own tools in `target/check-tools`.

#### Scenario: Pull request checks

- **WHEN** a pull request targets `main`
- **THEN** the final check requires every check below to pass

| Check | Fails when |
|---|---|
| Format | the code is not in the standard format |
| Lint | the Rust linter gives a warning |
| Tests | a test fails in the full suite or the additional `QUEST_ACT2=1` run of `flag_on` tests |
| Balance | the progression check or the voyage simulator fails |
| Security | a library that the game uses has a known vulnerability or was withdrawn by its publisher |
| Coverage | line coverage falls below 90% for game logic or 73% for input, saving and tick events |

#### Scenario: One seed misses a limit

- **WHEN** a change makes a new hero reach level 20 after 70 minutes with one of the five seeds, and within 1 hour with the other four
- **THEN** the balance check fails, and so does the final check

#### Scenario: A tool is missing

- **WHEN** `make check` runs on a computer without the coverage tool, and everything else passes
- **THEN** the other checks run, and coverage is listed as skipped

### Requirement: A new hero gets going within two hours

The progression check SHALL play a new Prestige Rank 0 hero for 2 hours (72,000 ticks) without a strategy, once per seed in 1, 4, 7, 10 and 13. Each run MUST meet every early-game limit.

#### Scenario: Early-game limits

- **WHEN** the two-hour run ends
- **THEN** the run must meet every target below

| Measure | Passing result |
|---|---|
| First entry into Zone 2 or higher | Within 45 minutes |
| Level 20 | Within 1 hour |
| Ordinary enemies defeated, including dungeon fights | At least 300 |
| Subzone bosses defeated, including zone bosses | At least 15 |
| Items dropped by defeated enemies | At least 50 |
| Deaths, including those that cause a retreat (see [`combat`](../combat/spec.md)) | At most 40 |
| Achievements unlocked | At least 5 |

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

The progression check SHALL play 6 hours (216,000 ticks) with seeds 1, 5 and 9, starting at Prestige Rank 0 with the Stormbreaker and the optimal plan. The plan grants 17 challenge wins, each worth one rank. The check SHALL compare total ranks earned with the listed prices of all purchases, even if a bug makes a purchase free.

#### Scenario: Prestige and purchases

- **WHEN** the six-hour run ends
- **THEN** the run must meet every target below

| Measure | Passing result |
|---|---|
| Prestiges | At least 3 |
| Prestige Ranks earned | At least 15 |
| Ranks earned minus listed costs | Zero or more |
| Challenge wins | At least 8 |
| Haven purchases, counting each upgrade separately | At least 6 |
| Achievements unlocked, including Stormbreaker | At least 12 |

#### Scenario: A room is free by mistake

- **WHEN** a bug lets the hero buy rooms with a total price greater than the ranks earned
- **THEN** the comparison of income and spending fails even if the remaining balance is positive

#### Scenario: Prestige stops working

- **WHEN** a change leaves the hero unable to reach the level for its third prestige within 6 hours
- **THEN** the check fails

### Requirement: Endgame systems open within thirty hours

The progression check SHALL play 30 hours (1,080,000 ticks) with seeds 1 and 9, starting at Prestige Rank 200 with the Stormbreaker and the speedrun plan. It SHALL check the zone limits granted by Layers and Woven Patterns independently of Prestige Rank and Ascension gates (see [`zones`](../zones/spec.md)). The plan grants Layers and patterns on a schedule, so this run cannot measure how soon a player could earn them.

#### Scenario: Endgame thresholds

- **WHEN** the thirty-hour run ends
- **THEN** the run must meet every target below

| Measure | Passing result |
|---|---|
| Deepest Layer cleared | Layer 25 or deeper |
| Highest Fracture zone unlocked by Layers alone | Zone 27 or higher |
| Woven Patterns completed | At least 4 |
| Highest Loom zone unlocked by patterns alone | Zone 31 or higher |
| Ascension | I or higher |
| Highest zone actually entered | Zone 13 or higher |
| Highest level reached | 100 or higher |

#### Scenario: A Layer no longer opens its zones

- **WHEN** a change makes Layer 30 no longer open Zones 27 to 30
- **THEN** the check fails, although the hero clears the Layer as before

### Requirement: Every first voyage arrives

The voyage check SHALL play the first crossing with five crews, using seeds 1 through 40 for each. Every crossing MUST have a selectable road at each junction and reach the Tree in 20 to 200 full sea-days inclusive. The simulated clock advances at each check-in. A ship is adrift when it runs out of provisions. See “Ferry era balance” in [`vessel-act2`](../vessel-act2/spec.md) for the separate checks on later crossings.

#### Scenario: A crew is stranded

- **WHEN** a change closes every road whose price is higher than the provisions on board, and a crew comes to a junction where it cannot pay for any road
- **THEN** the crew finds no road that it can take, and the check fails

#### Scenario: Routes and check-ins

- **WHEN** the voyage simulator runs with its defaults
- **THEN** it plays each crew as shown below, comparing roads by their cost in provisions
- **AND** each hasty crossing must end with at least 2 hull wear

| Crew and strategy | Pace | Road at a junction | Check-in interval | Usual limit on drifts | Extra condition |
|---|---|---|---|---|---|
| Thrifty (`cheapest`) | Steady | Cheapest | 6 hours | 1 | Usually sees fewer than 10 provisions at a check-in |
| Hasty (`priciest`) | Grueling | Most expensive | 6 hours | None | Finishes with at least 2 hull wear |
| Random (`random`) | Steady | Random | 6 hours | 1 | — |
| Careful (`mourn`) | Restful | Cheapest | 6 hours | 0 | — |
| Neglectful (`neglect`) | Steady | Cheapest | 48 hours | None | Leaves all stations empty |

### Requirement: Allow for bad luck on a crossing

A crew with a drift limit SHALL never exceed it by more than one. The simulator counts a crossing once if the crew drifts more often than usual or a thrifty crew never sees fewer than 10 provisions at a check-in. The number of such crossings SHALL be at most 5% of that crew's runs, rounded down with a minimum allowance of one. This allows two of the default 40.

#### Scenario: Thrift becomes too easy

- **WHEN** a change lets the thrifty crew keep 30 provisions or more on every crossing
- **THEN** the check fails

#### Scenario: One unlucky crossing

- **WHEN** the random crew drifts twice on just one of 40 crossings and meets all other targets
- **THEN** the check passes for that crew

#### Scenario: Too many unlucky crossings

- **WHEN** the random crew drifts twice on three of 40 crossings
- **THEN** the check fails because only two crossings may exceed the usual limit

### Requirement: A simulated hero follows the rules of the game

The progression check SHALL use the game's own ticks for fights, XP, items, zones, fishing, dungeons, discoveries and achievements. It SHALL use the game's prestige requirements, prices for Haven rooms and Ascension, and zone gates. A run covers continuous play without saves or time away. The Loom, Weave Rate payouts, Deep missions and Power Cores follow real time, so hours of simulated play give these systems only seconds to progress.

#### Scenario: A rule changes in the game

- **WHEN** a change doubles the HP of every enemy
- **THEN** the simulated heroes fight the stronger enemies in the next check, without a change to the check itself

#### Scenario: A system on the real clock

- **WHEN** a change halves the production of the Loom
- **THEN** the balance check still passes, because no promise covers it

### Requirement: A plan stands in for the player

With a strategy, the simulator SHALL start with the Haven discovered, pay real prices for rooms and Ascension, and keep the strongest items the Vault holds on prestige. It grants challenge wins, enhancements, Layers and patterns without playing for them. Sigils have simulated prices. For Deep and Loom gates the higher of starting and current rank counts. Each pattern takes at least 6 minutes, based on its longest unfinished hold (see [`loom`](../loom/spec.md)).

#### Scenario: Decisions and grants by strategy

- **WHEN** the simulator runs with `--strategy casual`, `optimal` or `speedrun`
- **THEN** it uses the corresponding schedule below
- **AND** the Soulforge and sigil grants each occur once, and the highest zone for prestige resets after each prestige

| Decision or grant | Casual | Optimal | Speedrun |
|---|---|---|---|
| Haven | Seven rooms in the order below | All except the Storm Forge | Optimal order, then the Storm Forge |
| Prestige once eligible, after no new highest zone for | 30 minutes | 15 minutes | 6 minutes |
| Ascension | As soon as eligible | As soon as eligible | As soon as eligible |
| Challenge wins | Novice every hour, 500 Stormglass | Journeyman every 20 minutes, 1 rank and 3,000 Stormglass | Master every 10 minutes, 1 rank and 6,000 Stormglass |
| Soulforge, all seven slots | +4 at P20 | +7 at P15 | +10 at P10 |
| Storm Sigils | Two C at 5,000 Stormglass for 2,000 | Three A at 3,000 for 3,000 | Three S+ at 1,500 for 4,000 or the remaining balance if less |
| Deep, by rank and time per Layer | P20, 2 hours each through Layer 12 | P15, 1 hour each through Layer 25 | P15, 30 minutes each through Layer 30 |
| Loom, by rank and multiple of longest remaining hold time | P25, 3× | P20, 1.5× | P15, 1× |

#### Scenario: Items in the Vault

- **WHEN** the plan has built the Vault up to tier 2, and the hero prestiges with items in all seven slots
- **THEN** the hero keeps the three most powerful ones

#### Scenario: Challenge wins are a gift

- **WHEN** the six-hour check runs
- **THEN** the plan awards a win every 20 minutes from minute 20 through minute 340, for 17 wins regardless of level

### Requirement: Choose Haven upgrades in order

On each tick a plan SHALL buy the first eligible room or upgrade it can afford in its own list. A plan may skip a room whose prerequisites are missing. The casual plan checks Hearthstone, Bedroom, Garden, Library, Fishing Dock, Workshop and Vault in that order.

#### Scenario: Optimal and speedrun priorities

- **WHEN** a plan checks the full list
- **THEN** it considers Hearthstone, Armory, Bedroom, Training Yard, Garden, Trophy Hall, Library, Watchtower, Fishing Dock, Alchemy Lab, Workshop, War Room and Vault in order
- **AND** only the speedrun plan then considers the Storm Forge

#### Scenario: Haven rooms are not a gift

- **WHEN** the hero has spent its last Prestige Rank
- **THEN** no Haven room is built until a prestige or a challenge win brings a new one

### Requirement: What can be repeated

For a given game build the progression and voyage checks SHALL reproduce their results with the same seeds. The voyage check uses a simulated clock. A test fixture made twice with the same seed and creation time SHALL be identical except for the hero identifier. The command-line fixture generator rolls items anew each time.

#### Scenario: Look into a failed voyage

- **WHEN** the voyage check fails for the hasty crew with seed 3, and a developer runs it again with the same seed
- **THEN** the crossing goes the same way, day by day, and fails at the same limit

#### Scenario: Make the same test hero twice

- **WHEN** a test makes the hero in mid-game twice with the same seed and the same creation time
- **THEN** both heroes have the same level, zone, and items

### Requirement: The simulation of the Deep is only a guide

The Deep simulator SHALL run a company on a simulated clock for a chosen number of hours with `rush`, `farm`, `balanced` or `infrastructure`. By default it runs 168 hours with seed 42, the balanced strategy, a Rank 1 guild, 50 Warband Marks and no cleared Layers. It uses the game's mission results, injuries, recruits, costs and guild ranks but never promotes a mercenary. No progression gate depends on this simulation.

#### Scenario: Where the simulation differs from play

- **WHEN** the simulator chooses and launches missions
- **THEN** the following differences from [`deep`](../deep/spec.md) apply

| Rule | Simulation | Running game |
|---|---|---|
| Events during a mission | Check-ins resolve automatically. They can move the end of the mission and cost a Breakthrough up to 10% of its power | None |
| Squad | Must meet recommended Power. A generated Breakthrough from Layer 8 needs a Medic. A replacement supplied by the simulator waives that rule. More than 5 may go | Any 1 to 5 available mercenaries |
| Length of a mission | Worked out at the launch | Fixed when the mission is offered |
| Offers | Restores the frontier Breakthrough and, except for rush, can add one Construction on the first cleared Layer with room to build. Redraws when empty or when idle and unable to launch | Every offer except a Construction comes back at once, and all are drawn up again every 6 hours. Construction is offered only on the two Layers before the frontier |
| Layer 30 | A Breakthrough is on offer even while the Gateway is closed | The Gateway Expedition takes its place until the Gateway is open |
| Free Supply Runs | Adds a Layer 1 run if no refreshed offer fits both the Marks and total roster Power | Only the one on the frontier Layer when nothing is affordable |
| Free recruit | A Common Vanguard with room on the roster, at most one mercenary available, no active mission and fewer than 50 Marks | The cheapest recruit, when nobody is available, no mission runs, and no recruit is affordable |

#### Scenario: A weak squad

- **WHEN** a company has 20 Power in all, and a Breakthrough on Layer 1 recommends 25
- **THEN** the simulation does not start it, while a player in the running game could

### Requirement: Simulations leave the player's saves alone

Simulators SHALL keep their heroes in memory without reading or writing player saves. The fixture generator (`mkstate`) writes to the normal save directory unless `QUEST_DIR` overrides it (see [`persistence`](../persistence/spec.md)). It SHALL replace a hero with the same save name without asking, including removal of that hero's crossing and colony under the usual deletion rules. It can also write the Loom, voyage and colony fixtures on request.

#### Scenario: Check next to a real save

- **WHEN** a developer who also plays the game runs all balance checks
- **THEN** the developer's own heroes and shared progress stay as they were

#### Scenario: Test hero in its own folder

- **WHEN** the tool makes a hero in mid-game with `QUEST_DIR` set to an empty folder
- **THEN** the hero is saved there, and the player's own save folder does not change
