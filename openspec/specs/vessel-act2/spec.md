# The Vessel and the Voyage (Act 2)

## Purpose

Act 2 is switched off by default. After Zone 50, a hero can spend 250,000 Prestige Ranks to launch the Vessel and sail to a living branch of Yggdrasil, the Tree. The Voyage follows the real clock. The hero then ferries people from the dying world to the Tree until nobody remains. This spec covers the launch, crossings, colony and ending. See [`persistence`](../persistence/spec.md) for the save files and [`achievements`](../achievements/spec.md) for the milestones.

[Enable Act 2](#requirement-switching-on-act-2) · [Launch](#requirement-launch-conditions) · [Time at sea](#requirement-time-at-sea-and-away) · [Routes](#requirement-crossing-the-route) · [Provisions](#requirement-pace-and-provisions) · [Crew](#requirement-crew-and-stations) · [Watches](#requirement-nights-and-the-watch) · [Colony](#requirement-the-colony-between-crossings) · [Last Crossing](#requirement-the-last-crossing) · [File recovery](#requirement-a-lost-voyage-or-colony-file)

## Requirements

### Requirement: Switching on Act 2

Released builds SHALL ship with Act 2 off. The game SHALL enable it if the compiled switch is on or `QUEST_ACT2` is exactly `1`, and keep that first decision for the rest of the process. With Act 2 off, there is no launch or Voyage. The achievement browser and the Loom's Eternal Weave still hint at what lies ahead.

#### Scenario: Dark by default

- **WHEN** the game runs in a released build and `QUEST_ACT2` is not set
- **THEN** no whispers, discovery modal, stats row, hotkey, voyage, or launch path appears

#### Scenario: Runtime preview override

- **WHEN** the process starts with the environment variable `QUEST_ACT2=1`
- **THEN** Act 2 presentation is enabled for that process even though the release ships with Act 2 off

#### Scenario: Any other value counts as off

- **WHEN** the process starts with `QUEST_ACT2=true` or `QUEST_ACT2=0`
- **THEN** Act 2 stays off

#### Scenario: Override is read once

- **WHEN** `QUEST_ACT2` is changed after the runtime check has already been evaluated once
- **THEN** the enabled/disabled decision does not change for the remainder of the process

#### Scenario: Signs of Act 2 while it is off

- **WHEN** the player opens the achievement browser with Act 2 off
- **THEN** Act II and its achievements are visible, including any earned while it was on
- **AND** none of them can be earned while it is off (see [`achievements`](../achievements/spec.md))

#### Scenario: The Eternal Weave names the Vessel

- **WHEN** a hero reads the Eternal Weave in the Loom, with Act 2 on or off
- **THEN** at P50,000–124,999 the text hints at the journey without naming the Vessel
- **AND** at P125,000–249,999 it says “The Vessel waits”
- **AND** from P250,000 it says “The Vessel is ready”

### Requirement: Opening a save with Act 2 off

A hero saved with Act 2 on SHALL keep all progress when opened with it off. A hero who launched then plays Act 1 with the ranks left after the launch. Act 1 SHALL leave the crossing and colony files alone. When Act 2 is enabled again, the hero returns to the Voyage and the crossing or dock catches up with the real time in between.

#### Scenario: A launched hero opened with Act 2 off

- **WHEN** a hero that launched while holding 253,218 Prestige Ranks is opened with Act 2 off
- **THEN** the hero plays Act 1 with 3,218 Prestige Ranks
- **AND** no voyage, stats row, or launch hotkey appears

#### Scenario: Switched on again a week later

- **WHEN** a hero on a crossing is opened with Act 2 on, seven real days after it was last on the Voyage
- **THEN** the crossing clock has advanced about 18½ sea-days at normal speed
- **AND** the ship has sailed on by herself until a decision or the Tree stopped her

### Requirement: Discovering the signal

Defeating the Zone 50 final boss for the first time SHALL record the signal for that hero, even with Act 2 off. The record survives prestige. With Act 2 on, a normal kill announces the discovery once in the ticker and a window. Turning Act 2 on later SHALL NOT replay the announcement.

#### Scenario: First Zone 50 kill records the signal

- **WHEN** the player defeats the Zone 50 final boss for the first time
- **THEN** that hero permanently discovers the signal whether Act 2 is on or off

#### Scenario: Discovery during a Chrono Surge

- **WHEN** the hero first defeats the Zone 50 final boss during a Chrono Surge
- **THEN** the hero keeps the signal
- **AND** the Surge shows no discovery window or ticker entry and neither is replayed afterward (see [`stormglass`](../stormglass/spec.md))

#### Scenario: Discovery while Act 2 is off

- **WHEN** the Zone 50 final boss falls while Act 2 is disabled
- **THEN** the signal is still recorded in the save, but no discovery modal or ticker entry is shown, then or later
- **AND** enabling Act 2 makes the stats row and launch key available and allows whispers

### Requirement: Whispers before launch

After discovery and before launch, with Act 2 on, the game SHALL check for a whisper every non-fishing tick. A whisper is due at least 60 seconds of play time after the previous one. The last whisper time starts at zero on load. The five messages rotate by completed minutes of play modulo 5, starting at index 0. A Chrono Surge advances the timer without showing the ticker.

#### Scenario: Whisper fires on the interval

- **WHEN** a normal combat tick finds the signal recorded, Act 2 on, the ship unlaunched and at least 60 seconds of play time since the last whisper
- **THEN** the ticker shows the message for the current minute

#### Scenario: First whisper after discovery or load

- **WHEN** a hero has found the signal, has played at least 60 seconds and has no whisper time recorded since loading
- **THEN** the first eligible tick outside a Surge gives a whisper
- **AND** at 420 seconds of play the message is number 3 of 5, even if earlier minutes were missed

#### Scenario: Whispers stop at launch

- **WHEN** the Vessel has been launched
- **THEN** no further whispers are emitted regardless of elapsed play time

### Requirement: Launch conditions

Launch SHALL require a hero who has found the signal, has never launched, has Ascension X or higher and holds at least 250,000 Prestige Ranks. The account must have completed at least 28 Woven Patterns (see [`loom`](../loom/spec.md)). These patterns and Ascension X are already needed for Zone 50 (see [`zones`](../zones/spec.md)), so in normal play only ranks can still be missing after discovery.

#### Scenario: All gates met

- **WHEN** the signal is discovered, the Vessel is unlaunched, Ascension level ≥ 10, completed Woven Patterns ≥ 28, and Prestige Rank ≥ 250,000
- **THEN** the launch is permitted

#### Scenario: A single unmet gate refuses launch

- **WHEN** every gate is met except one — for example Ascension level 9, or 27 completed patterns, or a Prestige Rank of 249,999
- **THEN** the launch is refused

### Requirement: The Vessel screen and the launch confirmation

With Act 2 on and the signal found, `[V]` SHALL open the Vessel screen. It shows progress toward 250,000 ranks and which conditions are met. Enter SHALL offer confirmation only when all four are met. The confirmation shows the ranks before and after and warns that launch is permanent. A second Enter rechecks the conditions and launches. Esc closes the confirmation first, then the screen.

#### Scenario: Opening the screen from the discovery

- **WHEN** the player presses `[V]` in the signal announcement
- **THEN** the Vessel screen shows the Zone 50 clear, Ascension X, 28 Woven Patterns and 250,000 ranks
- **AND** closing the screen without launching lets any waiting messages follow

#### Scenario: Estimating the time until launch

- **WHEN** ranks are missing
- **THEN** the screen rounds the Loom's rank income to the nearest whole rank per hour and multiplies by 24 (see [`loom`](../loom/spec.md))
- **AND** it divides the shortfall by that daily income and rounds the days up, ignoring Power Cores and other income
- **AND** if the hourly rate rounds to zero, the screen shows the shortfall without an estimate

#### Scenario: Days left

- **WHEN** 100,000 Prestige Ranks are missing and the Loom earns 100 an hour
- **THEN** the screen says that about 42 days are left

#### Scenario: One rank short

- **WHEN** the hero holds 249,999 Prestige Ranks and the player presses Enter on the Vessel screen
- **THEN** no confirmation opens and nothing is spent

#### Scenario: Backing out of the launch

- **WHEN** the confirmation is open and the player presses Esc
- **THEN** nothing is spent and the Vessel screen stays open

### Requirement: Spending ranks to launch

A successful launch SHALL spend exactly 250,000 Prestige Ranks at once, recalculate prestige bonuses, mark derived stats for refresh and permanently record the launch. Any failed attempt, including a second launch, SHALL change nothing. Only restoring a save from before launch in the Time Vault can undo it (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: Exact burn on success

- **WHEN** a player holding 253,218 Prestige Ranks with all gates met performs the launch
- **THEN** their Prestige Rank becomes 3,218, prestige bonuses are recalculated, and the Vessel is marked launched

#### Scenario: Below-cost launch spends nothing

- **WHEN** a launch is attempted while holding fewer than 250,000 Prestige Ranks
- **THEN** no Prestige Ranks are deducted and the Vessel remains unlaunched

#### Scenario: No double launch

- **WHEN** a launch is attempted after the Vessel has already been launched
- **THEN** the launch is refused and Prestige Rank is unchanged

### Requirement: Launch sequence

Between the burn and the Voyage, the game SHALL play the same five scenes once, in order, however the hero reached launch. Only Enter advances the sequence. There is no cancel key. The game saves completion after the last scene. The Voyage then opens with a single introductory page, dismissed with Enter or Space.

#### Scenario: Transition plays once through five beats

- **WHEN** the Vessel is launched but the transition has not yet played and the player presses Enter through the sequence
- **THEN** Farewell, Unweaving, Construction, Launch and Void appear in order
- **AND** after Void the game records completion and opens the Voyage

#### Scenario: Interruption restarts the beats

- **WHEN** the game is closed during the transition before the final beat is read
- **THEN** on the next run the transition restarts at the first scene

### Requirement: Act 1 stands still during the Voyage

With Act 2 on, a launched hero SHALL stay on the Voyage. It takes all input and pauses Act 1, including XP, equipment and rank gains (see [`game-loop`](../game-loop/spec.md)). There is no access to the Haven, Loom, Deep, achievements, Time Vault or other Act 1 screens. `[Q]` on the chart saves and returns to the start screen. Other heroes can play as usual.

#### Scenario: An hour at sea

- **WHEN** the Voyage stays open for one real hour
- **THEN** the hero's experience, Prestige Ranks, and items are the same as before

#### Scenario: Opened after a day away

- **WHEN** a hero on the Voyage is opened again after a day
- **THEN** the crossing catches up without an Act 1 welcome-back message
- **AND** the hero receives no offline XP or gains from Power Cores, the Deep or the Loom

#### Scenario: Another hero of the account

- **WHEN** the player leaves the Voyage with `[Q]` and opens a hero that has not launched
- **THEN** that hero plays Act 1 as usual

### Requirement: Time at sea and away

The Voyage SHALL catch up all elapsed real time since the crossing began, one whole game-minute at a time, with no limit. The maiden crossing starts when the Voyage opens after the launch sequence. Each later crossing starts on the jump. The ship waits if the clock moves backward. Hours and days below are game time unless marked real.

#### Scenario: Long gap equals many short ticks

- **WHEN** two identical crossings advance over the same span, one in a single update and the other in small steps, with the same decisions at the same times
- **THEN** the ship, crew, supplies and events reach the same state
- **AND** returning after a long gap can change when the player reads the news (see “Events while away are read on return”)

#### Scenario: Production clock scale

- **WHEN** the Voyage runs at the production time scale
- **THEN** 2.64 game-minutes pass per real minute, about 23 real minutes per game hour and 9 real hours per 1,440-minute sea-day
- **AND** with prompt decisions at the default pace the maiden voyage takes about 36–44 sea-days, roughly two real weeks

#### Scenario: Testing a faster crossing

- **WHEN** `QUEST_VOYAGE_TIME_SCALE` is first read
- **THEN** a finite positive value replaces 2.64 for that process and any other value leaves the normal rate in place
- **AND** the same catch-up rule applies, while the Dock still uses real time

#### Scenario: Clock set back

- **WHEN** the computer's clock is set back one day while a crossing is under way
- **THEN** the crossing does not move for one real day and then goes on

### Requirement: Crossing the route

A single ship SHALL follow a fixed route from the Last Harbor to the Tree. Branches split at junctions (ports with more than one way out) and rejoin within the same chapter. The ship is always traveling a road, drifting on it after running dry, holding station in port or resting at the Tree. Reaching the Tree ends the crossing and opens its finale once.

#### Scenario: All routes lead to the Tree

- **WHEN** the ship follows any sequence of roads
- **THEN** it reaches the Tree without encountering another dead end

#### Scenario: The finale plays once

- **WHEN** the ship reaches the Tree and the finale has not yet been shown
- **THEN** the finale plays and cannot play a second time on that crossing

#### Scenario: The first arrival

- **WHEN** the maiden voyage reaches the Tree
- **THEN** the hero keeps a permanent record of arrival for a future Act 3
- **AND** the finale gives every soul aboard a line, reads out the names of lost souls and ends at a closed door in the root-wall with a lamp beside it

#### Scenario: The landfall of a ferry run

- **WHEN** a ferry run reaches the Tree without losing a soul or ending the era
- **THEN** its finale has one page for the landfall and at most one earlier page for the known ports passed while unattended

#### Scenario: A loss on a ferry run

- **WHEN** a soul was lost during the current ferry run
- **THEN** the page after the landfall reads the names in the hull, including earlier losses

#### Scenario: The lamp on the Last Crossing

- **WHEN** a landfall empties the old world
- **THEN** even if no soul was lost, the finale ends with a page about the lamp by the closed door
- **AND** the epilogue returns to that door

### Requirement: Ports, roads, and what each port gives

Every crossing SHALL use the same 38 ports and 45 roads. Enter takes the player ashore. Each scene pays once, up to the hold's capacity, and says how much the gauge rose or that the hold is full. Keepsakes appear in the manifest and have no other effect. Extra lines for a soul, road, pace, rumor or drift give no reward.

#### Scenario: A complete route

- **WHEN** the ship travels from the Last Harbor to the Tree
- **THEN** it visits 26 ports, the Last Harbor plus seven more in the Shallows (I), seven in the Drift Roads (II), seven in the Starless Deep (III) and four in the Roots of Light (IV)
- **AND** every route passes all five recruits, 2–4 shipyards, 3–7 rest stops and 3–4 way-stations
- **AND** base sailing time totals 39.5–43.5 days

#### Scenario: Reading the route and port offers

- **WHEN** the ship visits a port and the player checks the roads out
- **THEN** the scene and roads follow the table, with each road listed by destination, base days, base provisions and any threat
- **AND** the base figures assume Steady pace, empty stations, a sound hull and no speed or burn bonuses
- **AND** on a ferry run the first listed road is the default, subject to the hold (see “Sailing without the player”)
- **AND** “waits” marks a maiden voyage recruit, lanterns count toward stories and rest stops heal strain
- **AND** shipyards offer refits or repairs, way-stations sell rumors and gateways close chapters

| Port | Name | Chapter | Offers | Provisions | Roads out |
|---|---|---|---|---|---|
| 0 | The Last Harbor | I | - | 0 | 1 (1 d, 12) |
| 1 | The Lightship Vigil | I | lantern, keepsake, Maren waits | 12 | 2 (1 d, 12) |
| 2 | The Shoal Markets | I | way-station | 25 | 3 (1.5 d, 14); 5 (1.5 d, 16) |
| 3 | The Drowned Choir | I | Sefa waits | 14 | 4 (1 d, 13) |
| 4 | Graywater Anchorage | I | shipyard | 18 | 7 (1.5 d, 15) |
| 5 | The Kelp Meadows | I | rest stop, Sefa waits | 18 | 6 (1 d, 12) |
| 6 | The Tollgate | I | - | 12 | 7 (1.5 d, 18) |
| 7 | Candlewick Light | I | lantern | 18 | 8 (1.5 d, 15); 9 (1.5 d, 20, the Ossuary Warden) |
| 8 | The Salt Orchard | I | rest stop, keepsake | 18 | 10 (1 d, 14) |
| 9 | The Ossuary Reef | I | - | 0 | 10 (1 d, 14) |
| 10 | The Shallows Gate | I | lantern, gateway | 16 | 11 (2 d, 20) |
| 11 | First Drift | II | rest stop | 16 | 12 (1 d, 15) |
| 12 | The Wandering Fair | II | way-station, keepsake | 25 | 13 (2 d, 24); 15 (1.5 d, 18); 17 (2.5 d, 28) |
| 13 | The Mirrorcalm | II | - | 18 | 14 (1.5 d, 18) |
| 14 | Saint Elm's Rest | II | shipyard, rest stop, Ysolt waits | 18 | 19 (2 d, 24) |
| 15 | The Hungry Narrows | II | - | 12 | 16 (1.5 d, 20) |
| 16 | The Beacon Graveyard | II | lantern, Ysolt waits | 18 | 19 (2 d, 26) |
| 17 | The Long Meander | II | - | 20 | 18 (1.5 d, 20) |
| 18 | The Pilgrims' Buoy | II | way-station, Ysolt waits | 22 | 19 (1.5 d, 22) |
| 19 | The Crossroads Light | II | lantern | 18 | 20 (2 d, 24); 21 (2 d, 30) |
| 20 | The Whale Roads | II | keepsake, Cormac waits | 18 | 22 (1.5 d, 20) |
| 21 | The Smugglers' Slip | II | Cormac waits | 26 | 22 (1.5 d, 18) |
| 22 | Drift's End | II | shipyard, gateway | 20 | 23 (2.5 d, 30) |
| 23 | The Threshold | III | - | 22 | 24 (1 d, 20) |
| 24 | The Last Lantern | III | way-station, lantern | 25 | 25 (3 d, 24, the Silence); 27 (2 d, 34) |
| 25 | The Silence | III | - | 14 | 26 (1.5 d, 22) |
| 26 | The Choir of Bones | III | Brother Wren waits | 18 | 29 (2 d, 30) |
| 27 | The Cold Shelf | III | - | 15 | 28 (1.5 d, 26) |
| 28 | The Sleepers' Trench | III | Brother Wren waits | 18 | 29 (2 d, 32) |
| 29 | The Ember Hold | III | shipyard, rest stop, keepsake | 22 | 30 (2.5 d, 25); 31 (2 d, 36) |
| 30 | The Starless Reach | III | - | 15 | 32 (2 d, 30) |
| 31 | The Gloaming Shallows | III | rest stop | 18 | 32 (1.5 d, 28) |
| 32 | Deepgate | III | lantern, gateway | 18 | 33 (3 d, 40) |
| 33 | First Light | IV | - | 20 | 34 (1.5 d, 25) |
| 34 | The Root Shallows | IV | rest stop | 18 | 35 (2 d, 25); 36 (1 d, 40, the Thorns) |
| 35 | The Bloom Fields | IV | keepsake | 18 | 37 (2 d, 35) |
| 36 | The Thorn Run | IV | - | 5 | 37 (1.5 d, 30) |
| 37 | The Roots of Light (the Tree) | IV | gateway | 0 | none |

#### Scenario: Provisions stop at a full hold

- **WHEN** the hold has 90 of 100 provisions and the player goes ashore at the Shoal Markets, which give 25
- **THEN** the hold has 100 provisions

#### Scenario: A port gives once

- **WHEN** the scene of a port has been played on this crossing
- **THEN** going ashore there again gives nothing more

### Requirement: Choosing a road

After the port scene and any request or yard offer, Enter SHALL show every way out, even a single road. Up and Down select a card, Enter takes an open road and Esc returns to the chart. The cheapest road always stays open. Other roads require enough provisions to cover the rounded price. Leaving closes the alternatives for this crossing.

#### Scenario: Comparing road cards

- **WHEN** the player opens the cards
- **THEN** each shows its destination, estimated days and whole provisions at the present pace, crew, refits, Drive and hull condition, excluding weather and nights
- **AND** each shows its known stops, any named threat, relevant rumors and any stops they reveal
- **AND** crew advice can be wrong and the words hungry, lucky, tolled, singing, dark and kind have no effect by themselves

#### Scenario: A gauge rounded up

- **WHEN** a road other than the cheapest costs 30 provisions and the hold contains 29.8
- **THEN** the gauge reads 30 but the road stays locked because the actual supply falls short

#### Scenario: A thin hold at a junction

- **WHEN** the ship has played the Crossroads Light scene and has 20 provisions at Steady pace, with no Tender and a sound hull
- **THEN** the road to the Whale Roads (24) can be chosen because it is the cheapest, and the road to the Smugglers' Slip (30) is locked
- **AND** taking the road to the Whale Roads closes the other one for the rest of the crossing

### Requirement: Pace and provisions

Every crossing SHALL begin at Steady pace. The player can change it with `[T]`, Up or Down and Enter, even at sea. The change lasts until the next selection or crossing. The maiden voyage starts with a full hold of 100 provisions. Long Hold raises capacity to 150. A ferry from a colony with a Granary gains another 25 capacity (see “What a new crossing starts with”).

#### Scenario: Crossing a road in clear weather

- **WHEN** the player sets a pace
- **THEN** it changes the remaining sailing time and burn immediately by these factors

| Pace | Road time | Provisions |
|---|---|---|
| Grueling | 0.80× | 1.30× |
| Steady | 1.00× | 1.00× |
| Easy | 1.20× | 0.90× |
| Restful | 1.40× | 0.80×, or 0.70× with Mourning Colors |

#### Scenario: Speed and the cost of a road

- **WHEN** the ship travels a road
- **THEN** base time is multiplied by pace, Helm, Storm Sail and Drive
- **AND** base provisions are multiplied by pace, Tender and hull scars, with weather applied along the way
- **AND** only travel burns provisions, so extra speed alone spends the same provisions in less time

#### Scenario: Pace trades speed for provisions

- **WHEN** the pace is set to Grueling versus Restful
- **THEN** compared with the base road, Grueling takes 0.80× as long and burns 1.30× as much, while Restful without Mourning Colors takes 1.40× as long and burns 0.80× as much

#### Scenario: Empty hold drifts and recovers

- **WHEN** provisions reach zero mid-road
- **THEN** the ship drifts in place for 36 game hours (about 13.6 real hours) and resumes from that spot with 25 provisions, or 40 with Deep Larder
- **AND** drifting never strains a soul or scars the hull

#### Scenario: Affordability floor keeps the ship unstuck

- **WHEN** the ship arrives at any junction
- **THEN** at least one outgoing road costs no more than 25 provisions at the Steady pace with a sound hull, and that road is open even when the hold does not cover it

### Requirement: Crew and stations

The ship SHALL have room for 7 of 8 named souls. Three start aboard and five ask to join during the maiden voyage only. Each request blocks departure. `[A]` or Enter accepts and `[D]` declines for good. Each station holds one soul. Posting a replacement releases the previous occupant to rest. A posted soul cannot rest.

#### Scenario: Assigning a station

- **WHEN** the player opens `[S]`, chooses a soul aboard with Up or Down and presses Enter repeatedly
- **THEN** a sound or strained soul cycles through rest, Helm, Tender, Watch and back to rest
- **AND** the post gives the following bonus, with the stronger effect only for a sound soul skilled at that post

| Station | A soul there | A sound soul skilled in it |
|---|---|---|
| Helm | roads take 4% less time | roads take 8% less time |
| Tender | roads burn 5% less | roads burn 10% less |
| Watch | stands each watch unless another soul is named | pays less on cold and hungry nights and can learn rumors (see “Nights and the watch”) |

#### Scenario: Recruit ask blocks departure

- **WHEN** the ship arrives where an unmet soul waits and an ask is pending
- **THEN** departure is blocked until the ask is accepted or declined

#### Scenario: A full crew

- **WHEN** a soul asks to board with 7 aboard and the player accepts
- **THEN** Up and Down select who steps ashore and Enter confirms, or Esc returns to the request
- **AND** the manifest remembers a soul who stepped ashore separately from those lost

#### Scenario: Refit doors are one-way

- **WHEN** the player picks one option of a shipyard's A/B refit door
- **THEN** that refit is applied permanently and the alternate option is closed

#### Scenario: Loss is authored-only

- **WHEN** the Voyage advances on its wall-clock timer with no authored loss scene triggered
- **THEN** no soul is ever marked permanently lost by a time-driven path

#### Scenario: Away at the Thorn Run

- **WHEN** the ship reaches the Thorn Run while the player is away, and the Thorns would take a soul
- **THEN** she stays there and nobody is lost until the player goes ashore

### Requirement: Named souls and their stories

Each soul SHALL have four story parts. Each needs 2 days of rest after it becomes ready. Only time off station counts, at half speed if strained and zero if worn. Rest starts over after each part. Entering Chapter IV skips untold parts without their rewards and makes the last part ready. At the Tree, every soul aboard tells any remaining last part, ending the story on the maiden voyage.

#### Scenario: Finding a soul and hearing the story

- **WHEN** a soul joins the crew
- **THEN** part 1 is ready immediately and earlier visits count toward the later conditions in the table
- **AND** the indicated station skill applies while sound and each rumor is earned by hearing the listed part

| Soul | Joins | Skilled at | Part 2 is ready | Part 3 is ready | Gives |
|---|---|---|---|---|---|
| Torvald | at launch | Helm | in Chapter II | in Chapter III | part 3: rumor 7 |
| Eir | at launch | Tender | after a shipyard | in Chapter III | - |
| Runa | at launch | Watch | after a lantern | in Chapter III | part 2: rumor 1 |
| Maren | port 1 | Watch | after a lantern | in Chapter III | - |
| Sefa | port 3 or 5 | - | after the Ossuary Reef (9) | in Chapter III | part 2: rumor 3 |
| Ysolt | port 14, 16, or 18 | Tender | after a rest stop | in Chapter III | - |
| Cormac | port 20 or 21 | Helm | in Chapter III | after a way-station | part 3: rumor 6 |
| Brother Wren | port 26 or 28 | - | after a rest stop | after Deepgate (32) | - |

#### Scenario: Rest tells a story

- **WHEN** Runa has seen a lantern, has told part 1, holds no station, and is sound
- **THEN** part 2 of her story is told after 2 days of rest
- **AND** it comes no closer while she stands at the Watch

#### Scenario: The last chapter cuts stories short

- **WHEN** the ship enters Chapter IV and a soul has told only part 1
- **THEN** parts 2 and 3 are skipped and give nothing
- **AND** part 4 comes after 2 days of rest or at the Tree, whichever is first

### Requirement: Shipyard refits and mending

On the maiden voyage the first three distinct shipyards SHALL each offer one pair of permanent refits. The ship waits until the player chooses `[A]` or `[B]`, or `[M]` to remove all scars if any exist. Mending spends the offer and closes both choices. Refits carry over to every ferry run (see “What a new crossing starts with”).

#### Scenario: Offers in the order the ship visits the yards

- **WHEN** the maiden voyage visits a shipyard
- **THEN** the first, second and third visits offer these pairs in order, regardless of route
- **AND** a route with only two yards never offers the third pair

| Yard | Option A | Option B |
|---|---|---|
| first | Storm Sail: roads take 10% less time | Long Hold: the hold can carry 150 (the refit does not fill it) |
| second | Quiet Keel: the named threats cost less (see "Named threats on three roads") | Deep Larder: a drift ends with 40 provisions |
| third | Lantern Mast: the chart names what lies one road further | Mourning Colors: the Restful pace burns 0.70× instead of 0.80× |

#### Scenario: Passing a yard on a ferry run

- **WHEN** a ferry run reaches a shipyard
- **THEN** the fitted refits still work, and the yard offers neither a new pair nor mending

#### Scenario: Mending instead of a refit

- **WHEN** the ship has 2 scars and the player mends at the first yard
- **THEN** the hull has no scars, and neither the Storm Sail nor the Long Hold is fitted
- **AND** the second yard offers the Quiet Keel or the Deep Larder

#### Scenario: The Lantern Mast at sea

- **WHEN** a ship with the Lantern Mast sails toward the Wandering Fair
- **THEN** the chart names ports one road beyond those visible without the Mast, including the three destinations beyond the Fair

#### Scenario: A longer hold comes empty

- **WHEN** the player takes the Long Hold with 60 provisions aboard
- **THEN** the hold has 60 of 150 provisions

### Requirement: Strain and hull scars

A soul SHALL progress from sound to strained to worn. Strain removes the extra station bonus and halves rest speed. A worn soul loses its post, cannot take another and makes no story progress. Rest stops heal unposted souls by one step, or fully on a ferry run begun with the Hearth (see “Colony districts”). The game SHALL explain each strain and scar taken at sea.

#### Scenario: A silence-bank at the Helm

- **WHEN** a silence-bank meets the ship at any pace except Easy
- **THEN** the soul at the Helm takes one step of strain, at most once per bank

#### Scenario: A squall at Grueling

- **WHEN** the ship meets a squall at Grueling
- **THEN** it strains the first occupied post in the order Helm, Tender, Watch, once per squall

#### Scenario: Scars on the hull

- **WHEN** the ship sails more than half a road's length at Grueling or meets a squall at Grueling
- **THEN** it takes one scar for each such road and one per such squall, up to 6 scars in all
- **AND** named threats and early jumps can also leave scars (see “Named threats on three roads” and “Riftglass and the cost of jumping”)
- **AND** each scar adds 5% to road burn, with the count and cost shown at sea at every terminal size
- **AND** only a shipyard can remove scars during a crossing

#### Scenario: Three watches in a row

- **WHEN** one soul stands three nights in a row that need a watch
- **THEN** that soul gains one step of strain unless already worn, and the count starts again

#### Scenario: Rest needs a free soul

- **WHEN** the ship arrives at a rest stop with one strained soul at the Helm and another without a station
- **THEN** the soul at the Helm stays strained, and the other is sound again

#### Scenario: Grueling only at the end

- **WHEN** the ship sails a road at Steady until the last hour, then switches to Grueling, with no squall or threat
- **THEN** the road leaves no scar

#### Scenario: Slowing down before the port

- **WHEN** the ship sails a road at Grueling until the last hour, then switches to Restful after covering more than half the distance at Grueling
- **THEN** the road leaves a scar if the hull has fewer than 6

#### Scenario: Scars cost provisions

- **WHEN** the hull has 3 scars
- **THEN** every road burns 15% more provisions

### Requirement: Named threats on three roads

Three roads SHALL carry named threats. The crew, stations, pace and refits at arrival determine the outcome, without chance. The scene applies it before the port supplies the ship. The Thorns are the only way to lose a soul. A ferry left to herself takes the other road.

#### Scenario: Meeting a threat

- **WHEN** the ship reaches one of the three threatened ports
- **THEN** the first matching row for that threat determines the outcome
- **AND** the scene takes at most the provisions left in the hold and reports the actual toll
- **AND** a lost soul's name is carved into the hull permanently (see “What a new crossing starts with”)

| Threat (road) | When | Result |
|---|---|---|
| The Ossuary Warden (7 to 9) | Sefa is aboard | no cost, and a keepsake |
| The Ossuary Warden | Quiet Keel, or the pace is Easy or Restful | 15 provisions |
| The Ossuary Warden | otherwise | 15 provisions and 1 scar |
| The Silence (24 to 25) | a soul aboard holds no station, or Quiet Keel | no cost |
| The Silence | otherwise | 10 provisions |
| The Thorns (34 to 36) | Cormac holds the Helm | no cost, and a keepsake |
| The Thorns | Quiet Keel | 10 provisions and 1 scar |
| The Thorns | a soul holds a station | the most strained of them is lost (if equal: Helm, then Tender, then Watch) |
| The Thorns | otherwise | 20 provisions and 1 scar |

#### Scenario: Too late to slow down

- **WHEN** the ship reaches the Ossuary Reef at Steady without Sefa or Quiet Keel, with at least 15 provisions and fewer than 6 scars, and the player changes to Restful before going ashore
- **THEN** the Warden still takes 15 provisions and leaves a scar

#### Scenario: The Thorns take a soul

- **WHEN** the player goes ashore at the Thorn Run after arriving without Quiet Keel, with a sound soul other than Cormac at the Helm, no Tender and a strained soul at the Watch
- **THEN** the Thorns take the soul at the Watch

### Requirement: Nights and the watch

At midnight while traveling, the ship SHALL settle that day's night. Each crossing fixes a draw for each day, with 40% quiet and 15% each cold, hungry, singing or strange. Only the first strange night per road counts. The rest are quiet. Only a soul aboard may take a crew watch.

Known gap: A soul named for a coming night can still stand that watch after stepping ashore or being lost to the Thorns. The game clears the station but keeps the assignment for that night.

#### Scenario: Posting a watch

- **WHEN** the player opens `[W]`, selects one of the next three nights with Up or Down and presses Enter
- **THEN** each press cycles through the souls aboard and back to the default, the soul at the Watch station if any
- **AND** a soul without a station loses up to one day of accumulated rest for standing a night

#### Scenario: A night that needs a watch

- **WHEN** a night at sea is not quiet
- **THEN** the watch determines the cost and any rumor as follows
- **AND** if no soul stands, a pilgrim ship on the same road gives the “A soul stands” result unless the pace is Grueling

| Night | Nobody stands | A soul stands | A sound soul skilled at the Watch stands |
|---|---|---|---|
| Cold | 5 provisions | 2 provisions | 1 provision |
| Hungry | 6 provisions | 3 provisions | 2 provisions |
| Singing | nothing | nothing | nothing, and a rumor |
| Strange | 3 provisions | nothing | nothing, and a rumor |

#### Scenario: Consecutive watches

- **WHEN** a soul stands a third watch in a row
- **THEN** the soul takes one step of strain and the count resets
- **AND** a quiet night or a watch the soul misses at sea breaks the run, while a night in port, adrift or at the Tree does nothing

#### Scenario: A cold night

- **WHEN** a cold night comes at sea
- **THEN** it costs 5 provisions when nobody stands it, 2 with a soul, and 1 with a sound soul skilled at the Watch

#### Scenario: A night in port

- **WHEN** midnight finds the ship in a port
- **THEN** no night is settled and nothing is lost

### Requirement: Void weather

Weather SHALL depend only on the crossing and the game hour, even while away. In every chapter, one area begins at a random hour of each 30-hour period. It lasts 48–119 hours and moves to a random road of its chapter every 24 hours. Roads belong to the chapter where they start. At most two areas affect the ship at once.

#### Scenario: Weather by chapter

- **WHEN** a weather area forms
- **THEN** the chapter determines the chances of each kind in parts of eight

| Chapter | Current | Squall | Silence-bank |
|---|---|---|---|
| I | 5 | 2 | 1 |
| II | 3 | 3 | 2 |
| III | 1 | 2 | 5 |
| IV | 6 | 1 | 1 |

#### Scenario: Sailing in a current

- **WHEN** the ship meets a current, which runs with or against her with equal chance
- **THEN** only Grueling is affected
- **AND** sailing with the current takes 15% less time and provisions for that stretch
- **AND** sailing against it costs 15% more provisions for that stretch

#### Scenario: Weather on the chart

- **WHEN** more than four areas are active
- **THEN** the chart draws at most four, first those on the ship's road and then those in the nearest chapters
- **AND** an area can still affect the ship even when it is off the chart

#### Scenario: Weather late in a crossing

- **WHEN** the ship reaches Chapter IV on day 33
- **THEN** the roads of Chapter IV have had a new weather area every 30 hours, as the roads of Chapter I have

#### Scenario: A day in a squall

- **WHEN** the ship sails one full day in a squall at the Steady pace
- **THEN** it burns 2 more provisions than in clear weather
- **AND** a full day costs 4 extra at Grueling or 1 at Easy or Restful
- **AND** squalls and silence-banks can also cause strain or scars (see “Strain and hull scars”)

#### Scenario: Listening in the silence

- **WHEN** the ship sails through a silence-bank at the Easy pace with three rumors known
- **THEN** the crew learns the next unknown rumor, once for that bank

### Requirement: Rumors

The ship SHALL keep each of eight rumors until the crossing ends. They reveal information without changing prices or outcomes. After a way-station scene, `[B]` buys the first unknown rumor on its list for 6 provisions, once per visit. The offer disappears when there is nothing to sell. If the gauge shows fewer than 6, the chart explains the shortage and blocks the purchase.

#### Scenario: A rumor on the road card

- **WHEN** the crew knows a rumor and the player compares roads
- **THEN** the rumor appears on the listed cards and, for rumors 2 and 5, reveals the additional stop

| No. | About | Shows on the road | Adds the stop |
|---|---|---|---|
| 1 | the Tollgate | 6 to 7 | - |
| 2 | the Graywater yards | 2 to 3 | Graywater Anchorage |
| 3 | the Ossuary Warden | 7 to 9 | - |
| 4 | Saint Elm's Rest | 12 to 13 | - |
| 5 | the Hungry Narrows | 12 to 15 | the Beacon Graveyard |
| 6 | the whales | 19 to 20 | - |
| 7 | the Sleepers' Trench | 24 to 27 | - |
| 8 | the Ember Hold | 26 to 29 and 28 to 29 | - |

#### Scenario: A way-station has rumors to sell

- **WHEN** the crew visits a way-station
- **THEN** the Shoal Markets offer rumors 2, 1 and 3 in that order, the Wandering Fair 4 then 5, the Pilgrims' Buoy 6 then 8, and the Last Lantern 7

#### Scenario: Rumors found at sea

- **WHEN** the crew hails a pilgrim ship, listens to a silence-bank at Easy, or a sound Watch specialist stands a singing or strange night
- **THEN** the crew learns the first unknown rumor in the table, if any
- **AND** a soul's story can grant a specific rumor instead (see “Named souls and their stories”)

#### Scenario: Buying a rumor

- **WHEN** rumor 2 is known and the player buys at the Shoal Markets with 40 provisions
- **THEN** rumor 1 is learned and 34 provisions are left
- **AND** no second rumor is sold on this visit

### Requirement: Letters from home

On the maiden voyage each of the first 12 ports reached after the Last Harbor SHALL give the next of 12 letters from home. Each brings 5 provisions, up to the hold's capacity. Mail follows places, regardless of time. Ferry runs get no letters.

#### Scenario: The last letter

- **WHEN** the ship reaches the Threshold on the maiden voyage
- **THEN** the last letter is handed over with 5 provisions

#### Scenario: The end of the mail

- **WHEN** the maiden voyage has received its first 12 letters
- **THEN** the remaining ports in Chapters I and II bring none
- **AND** after the last letter at the Threshold (23), the first port past the Last Lantern (24) announces that no mail came
- **AND** no further letters arrive

### Requirement: Sailing without the player

The maiden voyage (crossing 1) SHALL wait for the player at the Last Harbor, junctions, boarding requests and refit offers. At other stops the ship sails on after 360 game-minutes (about 2.3 real hours). Ferry runs (crossing 2 onward) also sail from the pier and choose roads automatically. On every crossing the ship waits at the Thorn Run if the scene would cost a life.

#### Scenario: A port call without a decision

- **WHEN** the player leaves the ship in a port that permits automatic departure
- **THEN** at the end of the call the ship plays any unplayed scene, takes the payout and saves the news for later (see “Events while away are read on return”)
- **AND** she takes the first listed road if open after the payout, otherwise the cheapest
- **AND** the player can sail sooner, choose a different open road, post souls or change the pace
- **AND** passengers never add to provisions burned

#### Scenario: Maiden voyage holds for decisions

- **WHEN** the maiden voyage reaches a junction offering more than one road
- **THEN** the ship holds station until the player chooses a road

#### Scenario: Ferry run navigates itself once underway

- **WHEN** a ferry run reaches a junction, shipyard or the pier
- **THEN** after 360 game-minutes the ship sails on without the player
- **AND** left entirely to herself she reaches the Tree, with the time at sea shortened by the Drive

#### Scenario: A thin hold at the Wandering Fair

- **WHEN** a ferry at Grueling has 20 provisions after the Wandering Fair scene (port 12), a sound hull and no Tender
- **THEN** the first road costs 31, so the ship takes the cheapest road to port 15

#### Scenario: The Fair fills the hold before departure

- **WHEN** the same ferry arrives with 20 provisions before the scene
- **THEN** the scene adds 25 and the ship takes the first road to port 13

#### Scenario: Arrival no longer auto-starts the next crossing

- **WHEN** the finale delivers souls and Salvage and people still wait in the old world
- **THEN** the ship enters the Dock phase and waits for the player to commit a jump
- **AND** if nobody remains the era ends instead

### Requirement: Events while away are read on return

The Voyage SHALL keep unread events with the crossing and show them one at a time. Sailing continues while the player reads. Closing a scene or message saves at once. The epilogue alone counts as read when it opens.

#### Scenario: Reading news on return

- **WHEN** the player returns to find unread events
- **THEN** the game presents them in the following order

1. The finale if the ship reached the Tree. An interrupted port scene goes to the front of the unread scenes to start again.
2. Messages about stories, letters, each strain, scar and mending with its cause, one page for a completed drift, the landfall and new achievements.
3. Scenes of new ports, oldest first, then one page about known ports unless already included in the finale.
4. The epilogue after the Last Crossing.

#### Scenario: Turning pages

- **WHEN** messages wait on the chart
- **THEN** the count replaces the keys and any key opens the first message
- **AND** Enter, Space or Esc closes a message and shows the next
- **AND** a scene opens automatically when its turn comes. Enter or Space advances it and Esc skips the rest
- **AND** other commands wait until the open pages and messages are cleared

#### Scenario: Passing known ports

- **WHEN** the ship sails on by herself from ports reached on earlier crossings
- **THEN** one page counts those ports except the Last Harbor, naming all if there are at most three or just the first and last otherwise
- **AND** it totals actual provisions stowed, tolls, scars from threats, rumors and keepsakes, while the log names every port
- **AND** the page appears on loading the save or after a gap of at least 360 game-minutes (about 2.3 real hours) with the game open
- **AND** if the player stays or returns after arrival, any remaining summary opens the ferry finale

#### Scenario: A full port scene

- **WHEN** the player goes ashore
- **THEN** the full scene plays even on a repeat visit, and a soul's loss is never folded into a summary
- **AND** in an older save with individual unread scenes, only known ports with the usual payout can be grouped, leaving threats and losses to be read in full

#### Scenario: Back after a day of ferry work

- **WHEN** a ferry run called at five ports after the pier while the player was away, and the hero had never been to two of them
- **THEN** the scenes of those two open one after the other, oldest first, after the messages, and then one page about the other three
- **AND** their provisions were already aboard when she sailed on

#### Scenario: Away for a whole ferry run

- **WHEN** a ferry run passes 24 known ports after the pier, loses nobody and leaves people waiting, and the player returns after arrival
- **THEN** its finale has two pages, the 24 ports and the landfall

### Requirement: The colony between crossings

Each hero's colony SHALL track the number delivered from a world of 100,000 souls and the number still waiting. Deliveries only increase the colony's population. Salvage buys permanent Drive, Shipwright and Ward levels. Longer crossings leave the dark more time to claim those still waiting. See [`persistence`](../persistence/spec.md) for how the game saves each hero's crossing and colony.

#### Scenario: A crossing delivers souls and takes a toll

- **WHEN** a crossing completes carrying passengers
- **THEN** the carried souls join the colony, the crossing pays Salvage and the dark takes its share from those left behind (see “What a landfall settles”)

#### Scenario: Yard levels persist and shape future crossings

- **WHEN** Salvage is spent to raise the Drive, Shipwright, or Ward yard
- **THEN** the new level persists into subsequent crossings, shortening sail time, widening the hold, or softening the daily toll respectively

### Requirement: Riftglass and the cost of jumping

While docked, Riftglass SHALL charge in proportion to real time, up to 100% with no decay. Filling it takes 24 real hours times the Drive's road time factor. A jump at charge `c` from 0 to 1 costs 40 × (1 − c) provisions from a full hold and gives 3 × (1 − c) scars, rounded to the nearest whole scar. A colony with a Shipyard prevents all starting scars. Neither cost is random.

#### Scenario: Riftglass accrues from time spent docked

- **WHEN** the Colony has been docked at Drive level 0 for 24 real hours
- **THEN** the Riftglass is full whether checked once at the end or repeatedly along the way

#### Scenario: Drive level speeds Riftglass accrual

- **WHEN** two Colonies differ only in Drive level and have been docked for 12 real hours
- **THEN** the Dock shows 50% charge at Drive level 0 and 71% at level 1

#### Scenario: Full-charge jump has no penalty

- **WHEN** the player commits a wormhole jump with Riftglass charge at 100%
- **THEN** the next crossing begins with a full hold and no scars

#### Scenario: Jumping early

- **WHEN** the player commits a wormhole jump with Riftglass charge at 0% (an immediate jump with no Dock time)
- **THEN** the ship starts 40 provisions below capacity and with 3 scars before the Shipyard is founded
- **AND** waiting for more charge can only reduce or leave unchanged either penalty

### Requirement: What a landfall settles

When the finale opens, the game SHALL settle and save the landfall immediately. Only whole days from the start of the crossing to arrival at the Tree count. The Dock opens if anyone still waits. Otherwise the era ends.

#### Scenario: Settling a crossing in order

- **WHEN** the ship makes landfall
- **THEN** the colony applies these steps in order

1. Found the colony with 40 Salvage at the first landfall. At later landfalls, apply the free Drive level if the Beacon already stands and the Drive has room.
2. Deliver the named souls aboard on the maiden voyage or the passengers on a ferry run.
3. Pay 3 Salvage plus 1 per full 60 people delivered.
4. Take the dark's share of those still waiting, 0.07% per whole day before Ward reductions, compounded and rounded to whole people at the end.
5. Count the crossing, record one night and 10 light-years per whole day and update the fastest crossing and most people carried.
6. Announce the landfall, any free Drive level, new districts and newly reached marks of the old world's decline.

#### Scenario: The first landfall

- **WHEN** the maiden voyage arrives on day 38 with 7 souls aboard and is seen at once
- **THEN** the Colony is founded with 7 people and 43 Salvage
- **AND** the dark takes 2,626 of the 99,993 people who still wait

#### Scenario: Seen three real days later

- **WHEN** the same maiden voyage is seen three real days after its arrival
- **THEN** it counts 38 days, and the dark takes 2,626 people

### Requirement: Yards bought with Salvage

Once the colony exists, the Reckoning (`[L]`) SHALL sell one yard level at a time at sea or in harbor. `[D]` buys Drive, `[C]` Shipwright and `[W]` Ward. The Drive stops at level 9 and the Ward at 7. The Shipwright has no final level. A yard at its limit refuses Salvage.

#### Scenario: Buying a level

- **WHEN** the player buys enough levels to reach a row in the table
- **THEN** each price is the Salvage for that level alone and the new effects are as shown, with capacity before district bonuses
- **AND** prices grow from the first level by factors of 1.5 for Drive, 1.42 for Shipwright and 1.45 for Ward, rounded to whole Salvage from the unrounded price
- **AND** base capacity grows from 180 by 1.46 per level, rounded after compounding
- **AND** road time and charge time use 0.70 per Drive level down to 5% of base, and the daily toll uses 0.72 per Ward level down to 12% of base

| Level | Drive: price | Time on the roads | Real hours to full charge | Shipwright: price | People in the hold | Ward: price | The dark's share per day |
|---|---|---|---|---|---|---|---|
| 0 | - | 100% | 24.0 | - | 180 | - | 0.0700% |
| 1 | 4 | 70% | 16.8 | 5 | 263 | 5 | 0.0504% |
| 2 | 6 | 49% | 11.8 | 7 | 384 | 7 | 0.0363% |
| 3 | 9 | 34.3% | 8.2 | 10 | 560 | 11 | 0.0261% |
| 4 | 14 | 24.0% | 5.8 | 14 | 818 | 15 | 0.0188% |
| 5 | 20 | 16.8% | 4.0 | 20 | 1,194 | 22 | 0.0135% |
| 6 | 30 | 11.8% | 2.8 | 29 | 1,743 | 32 | 0.0098% |
| 7 | 46 | 8.2% | 2.0 | 41 | 2,545 | 46 | 0.0084% |
| 8 | 68 | 5.8% | 1.4 | 58 | 3,716 | - | - |
| 9 | 103 | 5.0% | 1.2 | 83 | 5,426 | - | - |
| 10 | - | - | - | 117 | 7,921 | - | - |
| 11 | - | - | - | 167 | 11,565 | - | - |
| 12 | - | - | - | 237 | 16,885 | - | - |

#### Scenario: Buying during a crossing

- **WHEN** the player buys yard levels at sea
- **THEN** Drive and Shipwright change sailing time and passenger capacity from the next jump
- **AND** Ward applies at the next landfall, including the crossing already under way

#### Scenario: Buying Drive while docked

- **WHEN** the colony buys its first Drive level after 12 real hours docked
- **THEN** the new rate applies to all 12 hours and the displayed charge rises from 50% to 71%

#### Scenario: The fastest Drive still takes time

- **WHEN** the ship sails unattended at Drive level 9
- **THEN** only road time shrinks, leaving 360 game-minutes in each of 25 ports
- **AND** the run still takes about 8 sea-days, or three real days

#### Scenario: The first Drive level

- **WHEN** the Colony has 20 Salvage and the player buys the first Drive level
- **THEN** 16 Salvage are left, and the roads of the next crossing take 70% of the time

#### Scenario: A yard at its limit

- **WHEN** the Drive is at level 9 and the player presses `[D]` in the Reckoning
- **THEN** nothing is bought and no Salvage is spent

#### Scenario: The yards after the ending

- **WHEN** the era is over, 5,000 Salvage are left, and the player presses `[D]`, `[C]`, and `[W]` in the Reckoning
- **THEN** nothing is bought, and 5,000 Salvage are left
- **AND** the Reckoning marks the yards closed and shows their final levels without prices or purchase keys

### Requirement: Colony districts

The colony SHALL found each district when delivered souls reach its threshold. Every district increases passenger capacity from the next jump. A ferry takes the base hold plus all district bonuses or everyone left, whichever is smaller.

#### Scenario: Founding districts

- **WHEN** a landfall reaches one or more of these totals
- **THEN** each newly reached district adds the listed room to later crossings

| District | Souls delivered | More people per run |
|---|---|---|
| Quay | 500 | 110 |
| Granary | 3,500 | 140 |
| Hearth | 10,000 | 170 |
| Shipyard | 22,000 | 210 |
| Beacon | 42,000 | 260 |
| Charthouse | 66,000 | 320 |

#### Scenario: Sailing from a colony with special districts

- **WHEN** a ferry departs after a district has been founded
- **THEN** the Granary adds 25 to provisions capacity, for 125 or 175 with Long Hold, before any early jump cost
- **AND** the Hearth lets rest stops heal all strain on each soul without a station
- **AND** the Shipyard prevents starting scars at any charge while keeping the provisions cost
- **AND** the Beacon adds one free Drive level at each later landfall up to its limit and announces each increase

#### Scenario: The Granary is founded

- **WHEN** 3,480 souls have been delivered and a landfall delivers at least 180 more
- **THEN** the Granary is founded
- **AND** from the next jump on the ship can carry 140 more people and starts with 125 provisions at full charge without Long Hold

#### Scenario: The Beacon builds Drive

- **WHEN** the Beacon stands, the Drive is at level 6, and a crossing makes landfall
- **THEN** the Drive is at level 7 and no Salvage is spent
- **AND** with the Drive at level 9, the Beacon leaves its level unchanged

#### Scenario: An early jump from the Shipyard

- **WHEN** the Shipyard stands and the player jumps at 0% charge
- **THEN** the next crossing begins without scars and with 40 provisions less than a full hold

### Requirement: The old world's decline

The Voyage SHALL announce each mark once at the landfall when the share of people gone, delivered or taken by the dark, reaches 10%, 25%, 50%, 75% or 90%. The chart darkens the same share of the 36 ports between the Last Harbor and the Tree, rounded to the nearest port, in a fixed order for that hero. Sailing, scenes and provisions stay the same.

#### Scenario: Half the world is gone

- **WHEN** a landfall raises the number of people gone from 49,000 to 52,000
- **THEN** the 50% mark is announced
- **AND** 19 of the 36 ports are drawn as dark

### Requirement: Docking and jumping

The colony SHALL dock when the player sees a landfall that leaves people waiting. Time between arrival and the player's return earns no charge. The ship stays docked until the player commits a one-way wormhole jump at any charge. The jump ends the Dock phase and begins the next crossing in the same action. A hero can have only one crossing or one Dock phase at a time.

#### Scenario: Checking the cost of a jump

- **WHEN** the player opens the Dock with `[N]` from the harbor
- **THEN** it shows the Riftglass charge and, below full charge, the starting provisions and scars for a jump now
- **AND** the Record and Reckoning remain accessible

#### Scenario: Backing out of a jump

- **WHEN** the player presses `[J]` or Enter in the Dock
- **THEN** another `[J]` or Enter commits the jump
- **AND** any other key cancels the confirmation and does nothing else

#### Scenario: Arrival enters Dock

- **WHEN** a crossing's arrival finale finishes delivering to the Colony and souls remain in the dying world
- **THEN** the Colony's Dock phase becomes active, Riftglass starts to charge from 0%, and the player can open the Dock view from the harbor

#### Scenario: Yard purchases remain available while docked

- **WHEN** the Colony is in the Dock phase
- **THEN** the player can still spend Salvage on the Drive, Shipwright, and Ward yards exactly as when not docked

#### Scenario: Committing a jump ends the Dock phase

- **WHEN** the player commits a wormhole jump while docked
- **THEN** the Dock phase ends and the next crossing begins immediately in the same action, with no way to return to the ended Dock phase

#### Scenario: The Last Crossing never docks

- **WHEN** a crossing's delivery empties the world
- **THEN** the Dock phase is not entered and no jump is offered

### Requirement: What a new crossing starts with

A jump SHALL start a new crossing at the Last Harbor with Steady pace, new weather and nights and a full hold and sound hull less any early jump cost. The crew still aboard keep their stations, lose all strain and take as many passengers as capacity and the remaining population allow. No one asks to board again.

#### Scenario: A new log on the same ship

- **WHEN** the ship jumps
- **THEN** the refits, carved names and charted ports remain, and the colony keeps its people, yards, Salvage and records
- **AND** new losses are carved below earlier names
- **AND** the new crossing starts without the earlier log, keepsakes, rumors, letters, hails, closed roads or record of souls who stepped ashore or were refused

#### Scenario: The same ship sails again

- **WHEN** a ship with the Storm Sail, which lost Eir on the maiden voyage, jumps
- **THEN** her roads still take 10% less time, Eir's name is still carved in the hull, and the ports of the maiden voyage are named on the chart

#### Scenario: The second crossing begins

- **WHEN** the player jumps at full charge with six souls aboard, one of them worn, before the Granary is founded and without the Long Hold
- **THEN** the ship is at the Last Harbor with 100 provisions and no scars, and all six souls are sound
- **AND** the log, the keepsakes, and the rumors of the crossing before are gone

### Requirement: The Last Crossing

The landfall that empties the old world SHALL settle souls and Salvage as usual, end the ferry era and permanently mark the hero's completion for a future Act 3. A one-time epilogue follows the finale, messages and unread scenes. The ship rests in the quiet harbor with no further Dock phase or jump.

#### Scenario: Emptying the world completes the era

- **WHEN** a crossing's delivery reduces souls-remaining to zero
- **THEN** the "era complete" record is set and persists across save/load, and the era is over

#### Scenario: The epilogue plays exactly once, reload included

- **WHEN** the era is over and the epilogue has not yet been shown — whether in the same session as the Last Crossing or on a later load
- **THEN** the epilogue recounts the colony's people delivered, people taken by the dark, crossings, days at sea and districts
- **AND** it ends with the door in the root-wall ajar
- **AND** the colony records it as played as soon as it opens, so interruption or reload after that point never replays it

#### Scenario: No dock after the Last Crossing

- **WHEN** the era is over and the ship stands at the Tree
- **THEN** no Dock phase is active, a jump request does nothing, the Dock view shows the quiet harbor with no charge bar or jump preview, and the Manifest, Keepsake, and Record views remain reachable

#### Scenario: The Record keeps the era's account

- **WHEN** the era is over and the player opens the Record view
- **THEN** a permanent summary shows the same crossings, souls delivered, souls taken by the dark, days at sea and districts as the epilogue

#### Scenario: The gate defaults closed

- **WHEN** a character save predating the ferry era is loaded
- **THEN** the era counts as not complete

### Requirement: Ferry era balance

The automated balance checks SHALL compare deterministic ferry eras at the normal clock rate. Count 30 real days per month, converting whole sea-days to real time and adding the hours docked. The checks cover the pace of a balanced era, the trade between speed and lives saved, and the value of waiting at the Dock. See [`balance-verification`](../balance-verification/spec.md) for the maiden voyage checks.

#### Scenario: Comparing yard spending at full charge

- **WHEN** the simulated player starts each crossing at Steady with Torvald at the Helm, Eir at the Tender and Runa at the Watch
- **AND** on the maiden voyage accepts recruits until full, takes the first refit of each pair and chooses the first open road
- **AND** lets ferry runs sail themselves, checks in every game hour, spends Salvage at each landfall and jumps at full charge
- **THEN** each spending rule gives a repeatable result, with the following measurements on 25 December 2026
- **AND** a rule using multiple yards falls back to another affordable yard when the preferred yard is too expensive or at its limit
- **AND** a single-yard rule stops spending instead

| Spending rule | Crossings | Real months | Souls saved |
|---|---|---|---|
| Balanced: Drive while its level is not above the Shipwright's, else Shipwright | 20 | 3.1 | 87.0% |
| Ward-leaning: Ward while its level is at most one above the lower of the other two, else balanced | 28 | 4.8 | 92.9% |
| Hold first: Shipwright while its level is at most twice the Drive's, else Drive | 18 | 3.0 | 87.7% |
| Drive only | 98 | 11.2 | 66.7% |
| Shipwright only | 14 | 7.9 | 74.3% |

#### Scenario: Duration of a balanced era

- **WHEN** a full era is simulated with the balanced spend policy and full-charge jumps
- **THEN** it completes in 15–30 crossings within 2.5–4.5 real months with at least 84% of souls delivered
- **AND** the final crossing is shorter than the first
- **AND** the records meet Heavy Lading and The Swift Passage (see [`achievements`](../achievements/spec.md))

#### Scenario: Districts and the old world

- **WHEN** the separate colony growth check starts with 6 people, simulates 32 days per crossing and spends at each landfall by the balanced rule
- **THEN** all six districts appear over at least three distinct crossings and all five decline marks appear once in order
- **AND** passenger capacity never shrinks and ends above five times its value at the start of the second crossing

#### Scenario: Spending on the Ward saves more people

- **WHEN** full eras at full charge use the Ward-leaning and Drive-only rules
- **THEN** the Ward-leaning era saves at least 90% and takes longer than the balanced era
- **AND** the Drive-only era saves at most 74%

#### Scenario: Room for people beats speed

- **WHEN** full eras at full charge use the hold-first and Drive-only rules
- **THEN** the hold-first era saves at least 82%, at least 15 percentage points more than Drive only

#### Scenario: Patience at the Dock pays

- **WHEN** two balanced eras jump always at 100% charge or always at 0%
- **THEN** the full-charge era delivers at least as many souls as the immediate jumps

### Requirement: Pilgrim ships

Five pilgrim ships SHALL follow fixed repeating routes from day 0 of each crossing. The player's choices never alter their fates. Only the Grief of Alden goes dark, after day 40. The other four, including the Sister Verity, continue indefinitely. Each ship can be hailed with `[H]` once per crossing while sailing the same road, giving the next unknown rumor if any remain.

#### Scenario: Where to meet a pilgrim

- **WHEN** a crossing begins
- **THEN** each ship starts at its first listed road and advances after the listed number of days, cycling back to the first road while still sailing

| Ship | Days per road | Roads, by port, over and over |
|---|---|---|
| The Sister Verity | 3 | 11 to 12, 12 to 13, 14 to 19, 19 to 20, 20 to 22 |
| The Grief of Alden | 4, through day 40 | 12 to 15, 15 to 16, 16 to 19, 22 to 23 |
| The Wager | 2 | 19 to 21, 21 to 22, 17 to 18, 12 to 17 |
| The Psalm | 3 | 2 to 3, 2 to 5, 7 to 8, 10 to 11, 11 to 12 |
| The Held Breath | 5 | 24 to 25, 25 to 26, 29 to 30, 30 to 32, 24 to 27 |

#### Scenario: Hailing the Psalm

- **WHEN** the Vessel sails from the Shoal Markets to the Drowned Choir on day 2 and the player hails the Psalm
- **THEN** the next unknown rumor is learned
- **AND** the Psalm cannot be hailed again on this crossing

#### Scenario: One authored darkening

- **WHEN** the voyage passes the Grief of Alden's authored final day
- **THEN** she no longer appears on any road, and the other four pilgrim ships still sail their scripts

#### Scenario: The player's choices leave the ships' fates unchanged

- **WHEN** the player makes any in-voyage choice (routes, pace, stations, refits)
- **THEN** no pilgrim ship's fate changes

### Requirement: Milestones in the Time Vault

The Time Vault SHALL record the launch burn, the first arrival at the Tree and the Last Crossing as named save events, each once (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: The burn is a vault moment

- **WHEN** the player confirms the launch and the burn succeeds
- **THEN** the Time Vault records a snapshot named for the launch

#### Scenario: Arrival and era end are vault moments

- **WHEN** the ship reaches the Tree for the first time, or the Last Crossing ends the era
- **THEN** the Time Vault records a snapshot named for that milestone, exactly once each

### Requirement: Chapter gateways

Every route SHALL pass the same four gateways, the Shallows Gate, Drift's End, Deepgate and the Tree. The first three end their full port scenes with the closing lines of their chapters. The last chapter closes within the maiden voyage finale.

#### Scenario: A gateway arrival plays its chapter-close beat

- **WHEN** the full arrival scene plays at the Shallows Gate, Drift's End or Deepgate
- **THEN** the final paragraph closes that chapter

#### Scenario: Closing the last chapter

- **WHEN** the maiden voyage arrives at the Tree
- **THEN** the last chapter closes before the lines for the souls aboard
- **AND** later ferry runs use their shorter finale instead (see “Crossing the route”)

### Requirement: A lost voyage or colony file

The Voyage SHALL recover what survives a damaged or missing save without inventing totals. Expect a crossing file once the hero has a colony or has reached the Tree. Expect a colony after landfall or on a ferry run. Earlier absences are normal.

Known gap: If only the crossing file is lost after exactly one landfall, the harbor reports the three original crew as the people delivered, even if more came ashore. The colony keeps its true population.

#### Scenario: Opening a save with lost progress

- **WHEN** a required file is missing or damaged and no usable older copy remains
- **THEN** the surviving files determine where the hero continues according to the table

| Lost | The way on |
|---|---|
| the crossing, with a colony, before the end of the era | The ship is at the Tree with the finale already told. The Dock keeps its charge or opens at 0% if it was closed. |
| the crossing, with a colony, after the end of the era | The ship lies in the quiet harbor. |
| the crossing and any colony | The maiden voyage starts again without the opening text, even if the hero reached the Tree before. |
| the colony, on the maiden voyage before the landfall | The voyage goes on, and the landfall founds a colony as usual. |
| the colony, with a settled landfall before the ending | Settle this crossing again into a new colony and open the Dock at 0%. Achievements do not count the delivery again. |
| the colony, on a ferry run before settlement | A new colony starts with 100,000 waiting and nobody delivered. The passengers aboard will be the first. |
| the colony alone, after the end of the era | The era stays over, the ship stays in the harbor and the Reckoning says that the numbers are lost. |

#### Scenario: What survives a recovery

- **WHEN** only the colony survives
- **THEN** it keeps its progress, including the next crossing number, apart from opening the Dock if necessary
- **AND** only the three original souls remain aboard with their stories complete, without the previous log, chart, refits or recruits

#### Scenario: Recovering the Drive from the voyage

- **WHEN** a surviving ferry run needs a new colony
- **THEN** it keeps the Drive level it sailed with, the only yard level the crossing records

#### Scenario: A damaged file has an older copy

- **WHEN** the hero's damaged file has a readable copy in the shared file of an older version (see [`persistence`](../persistence/spec.md))
- **THEN** the game uses the hero's older copy and says so

#### Scenario: Explaining recovery

- **WHEN** the game recovers a crossing or colony
- **THEN** it saves one message with the crossing immediately and puts it ahead of other waiting messages
- **AND** the message explains what was damaged or missing, what survived, what was lost, where any damaged files were kept and how to look for an earlier save in the Time Vault on the start screen

#### Scenario: A damaged crossing in the ferry era

- **WHEN** a hero with 16 crossings made opens the game, and the voyage file is damaged
- **THEN** the message says so and names the file, the ship is at the Tree with three souls aboard, and the Colony is as it was
- **AND** the next jump begins crossing 17

#### Scenario: The message is shown once

- **WHEN** the player has read the message, leaves the game, and opens the hero again
- **THEN** no message is shown

#### Scenario: A damaged colony at the Tree

- **WHEN** a hero opens the game at the Tree after a ferry run with 4,526 passengers and Drive level 4, and the colony file is damaged
- **THEN** a new colony has 4,526 people and Drive level 4, and the Dock is open

#### Scenario: A damaged colony after the ending

- **WHEN** the era is over and only the colony file is damaged
- **THEN** no new colony is founded, and no jump is offered

### Requirement: Restoring a Voyage in the Time Vault

Time Vault snapshots SHALL include every hero's crossing and colony (see [`persistence`](../persistence/spec.md)). Restoring a timeline rewinds all heroes and their colonies together. A restored crossing catches up with elapsed real time since its save. Open the Time Vault from the start screen or from a hero playing Act 1. The Voyage has no Time Vault screen.

#### Scenario: Restoring an older shared save

- **WHEN** the player restores a snapshot from a version with one voyage file shared by all heroes
- **THEN** only the hero who owns the crossing resumes it

#### Scenario: A pre-launch restore rewinds the era

- **WHEN** the timeline is restored to a commit that predates the launch
- **THEN** the hero's crossing and colony from the later timeline are no longer present, and a subsequent launch begins a fresh crossing

#### Scenario: Restoring forward returns the crossing

- **WHEN** the timeline is restored to a post-launch commit (recoverable via its commit id)
- **THEN** the crossing and colony files return intact and open normally

### Requirement: Tracking achievements at sea

Only the active Voyage SHALL report the current crossing's visited ports, hailed ships, known rumor count and fitted refit count to [`achievements`](../achievements/spec.md) each frame. Landfall also reports souls delivered, whole sea-days and occupied crew berths. The Voyage tracks progress independently of awards. Repeated checks cannot duplicate unlocks.

#### Scenario: An achievement message survives interruption

- **WHEN** the player earns an achievement at sea or an Act 1 achievement message is still pending at launch
- **THEN** the Voyage shows the achievement as a message
- **AND** reopening the game preserves an unread message without adding a duplicate or replaying one already dismissed

#### Scenario: Repeated checks of the same crossing

- **WHEN** the game checks the same ports, hails, rumors and refits on consecutive frames
- **THEN** previously visited ports and hailed ships still count, and no achievement unlocks twice

#### Scenario: Progress while away

- **WHEN** the player returns after the ship reached ports or learned rumors on her own
- **THEN** the first frame credits the progress to the account and checks for new unlocks

#### Scenario: No progress checks with Act 2 off

- **WHEN** Act 2 is switched off
- **THEN** the game cannot open the Voyage, count new collections or unlock Act 2 achievements

### Requirement: Harbor rooms and the Reckoning

The chart SHALL offer `[S]` for souls and stations, `[W]` for the next three watches, `[T]` for pace, `[L]` for the Reckoning and `[Q]` to save and leave. At sea `[R]` shows the last eight log entries and rumors held. `[H]` hails a ship and `[B]` buys a rumor when available. Open pages, boarding requests and refit offers take priority.

#### Scenario: Reading the chart

- **WHEN** the player looks at a port on the chart
- **THEN** it stays unnamed until visited, seen ahead on a road, passed by or revealed in port by a rumor
- **AND** ports charted on earlier crossings remain named

#### Scenario: Rooms at the Tree

- **WHEN** the player reaches the harbor
- **THEN** the crossing's delivery and the people still waiting, or the news that nobody is left, replace provisions and pace at every terminal size
- **AND** `[N]` opens the Dock, `[M]` the manifest, `[K]` the keepsake chart, `[R]` the full log with letters in full and `[L]` the Reckoning
- **AND** the same four room keys work from the Dock before and after the Last Crossing when no jump confirmation is open
- **AND** Esc or `[N]` leaves the Dock, while Esc in a room returns to the harbor

#### Scenario: Reading the ship's records

- **WHEN** the player opens the manifest
- **THEN** it lists who arrived, who left and where, who was lost, keepsakes, letters by count and sender, rumors heard and refits with the alternatives left behind
- **AND** the keepsake chart shows the roads taken and closed without darkening ports, and the arrow keys pan the chart

#### Scenario: Reading the colony's records

- **WHEN** the colony exists and the player opens the Reckoning
- **THEN** it shows delivered and waiting souls, Salvage, districts and records
- **AND** each yard shows its level and, while open and available, the next price and effect

#### Scenario: Reading a long page in a small terminal

- **WHEN** a page or window exceeds the available room in a terminal as small as 40×16
- **THEN** its full title and working keys stay visible, with key lines wrapping only between keys
- **AND** Up and Down scroll the log, manifest and Reckoning
- **AND** choice lists such as roads and souls keep the selected entry in view

#### Scenario: The harbor after a ferry run

- **WHEN** a ferry run has landed 810 people and the Colony counts 49,253 still waiting
- **THEN** the harbor says that 810 came ashore and that 49,253 still wait

#### Scenario: The Reckoning before the first landfall

- **WHEN** the player presses `[L]` on the maiden voyage
- **THEN** the page says that the colony is not yet founded, and nothing can be bought

#### Scenario: The Reckoning on the smallest terminal

- **WHEN** the player opens the Reckoning of a colony in a 40x16 terminal
- **THEN** the page shows its keys and as much from the top as there is room for
- **AND** the down arrow scrolls on to the districts and the records

#### Scenario: The manifest remembers what was left

- **WHEN** the ship reaches the Tree after the player took the Quiet Keel and refused Sefa at the Drowned Choir
- **THEN** the manifest lists the Quiet Keel with the Deep Larder as the refit that was left
- **AND** it lists Sefa as having stayed behind at the Drowned Choir
