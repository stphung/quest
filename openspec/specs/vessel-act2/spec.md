# The Vessel — Act 2 Launch Gate & Voyage Specification

## Purpose

Define Act 2 of Quest, which is finished but switched off. After Zone 50 falls, a signal from a living branch of Yggdrasil is discovered, and burning 250,000 Prestige Ranks in a single all-or-nothing action launches the Vessel. The Vessel sails to that branch, the Tree, on the real clock (the Voyage). It then goes back for the people of the dying world, crossing after crossing (the ferry era), until nobody is left to carry. This capability owns the switch, the launch and its price, the Voyage, the ferry era, and its ending; Prestige Rank, Ascension, Woven Patterns, and Zone 50 are only gates or inputs here, the save files are described in `persistence`, and the achievements in `achievements`.

## Requirements

### Requirement: Act 2 Kill-Switch

The system SHALL keep all Act 2 presentation dark by default via a compile-time switch that is off in every released build. A runtime check SHALL treat Act 2 as enabled when that switch is on OR the environment variable `QUEST_ACT2` equals exactly `1`, and this decision SHALL be read exactly once (cached), so changing the environment variable after the process starts SHALL have no effect. While Act 2 is disabled the system SHALL surface no discovery modal, no ticker whispers, no stats-panel row, no launch hotkey, no voyage, and no path to the launch burn.

Two traces of Act 2 stay visible while it is off. Its achievements are listed as locked (see `achievements`), and from P75,000 on the text of the Loom's endless pattern speaks of the Vessel.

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

### Requirement: Saves made with Act 2 on open with it off

A hero saved with Act 2 on SHALL open when Act 2 is off, and nothing in the save SHALL be lost. A hero that has launched SHALL then play Act 1 as usual, with the Prestige Ranks that were left after the launch, and nothing of the Voyage shows. Playing Act 1 SHALL NOT change the files of the crossing and the colony.

When Act 2 is on again, the hero SHALL be back on the Voyage, and the crossing catches up with all the real time in between. Time docked at the Tree counts the same way.

#### Scenario: A launched hero opened with Act 2 off

- **WHEN** a hero that launched while holding 253,218 Prestige Ranks is opened with Act 2 off
- **THEN** the hero plays Act 1 with 3,218 Prestige Ranks
- **AND** no voyage, stats row, or launch hotkey appears

#### Scenario: Switched on again a week later

- **WHEN** a hero on a crossing is opened with Act 2 on, seven real days after it was last on the Voyage
- **THEN** about 18 more sea-days of the crossing have passed
- **AND** the ship has sailed on by herself until a decision or the Tree stopped her

### Requirement: Signal Discovery On Zone 50 Clear

The system SHALL record that the Vessel signal is discovered the first time the player defeats the Zone 50 final boss, and this record SHALL be persistent and survive prestige. This detection SHALL occur unconditionally — independent of the kill-switch — so that already-qualified players light up the instant Act 2 is enabled later; only the presentation of the discovery (ticker, modal, hotkey, stats row) SHALL be gated on Act 2 being enabled.

The ticker entry and the modal SHALL appear once, at the kill. A signal recorded while Act 2 was off SHALL NOT bring them back: once Act 2 is on, such a hero gets the stats row, the launch hotkey, and the whispers at once, but no announcement. The signal belongs to the hero, so every hero needs its own Zone 50 kill.

#### Scenario: First Zone 50 kill records the signal

- **WHEN** the player defeats the Zone 50 final boss for the first time
- **THEN** the persistent "signal discovered" state is set, regardless of whether Act 2 is enabled

#### Scenario: Detection is not gated by the kill-switch

- **WHEN** the Zone 50 final boss falls while Act 2 is disabled
- **THEN** the signal is still recorded in the save, but no discovery modal or ticker entry is shown, then or later
- **AND** the stats row, the launch hotkey, and the whispers appear as soon as Act 2 is enabled

### Requirement: Pre-Launch Whispers

The system SHALL, only while Act 2 is enabled, emit an atmospheric ticker whisper roughly every 60 seconds of accumulated play time once the signal is discovered and until the Vessel is launched. Whispers SHALL rotate deterministically (no RNG) through a fixed list of 5 messages, wrapping by index. No whisper SHALL fire before discovery or after launch. Which of the five shows depends only on the hero's play time. The time of the last whisper is not saved, so the first one comes at once after the discovery, and again each time the hero is opened.

#### Scenario: Whisper fires on the interval

- **WHEN** Act 2 is enabled, the signal is discovered, the Vessel is not launched, and at least 60 seconds of play time have elapsed since the last whisper
- **THEN** the next whisper in the rotating sequence is emitted to the ticker

#### Scenario: Whispers stop at launch

- **WHEN** the Vessel has been launched
- **THEN** no further whispers are emitted regardless of elapsed play time

### Requirement: Launch Gate Prerequisites

The system SHALL permit launching the Vessel only when ALL of the following hold: the signal has been discovered (which implies Zone 50 was cleared), the Vessel is not already launched, the player's Ascension level is at least 10 (Ascension X), the player has completed at least 28 Woven Patterns, and the player currently holds at least 250,000 Prestige Ranks. If any one condition is unmet, launch SHALL be refused.

The Woven Patterns are shared by every hero of the account (see `loom`); the other conditions are the hero's own. Zone 50 can only be entered with Ascension X and 28 Woven Patterns (see `zones`), so in normal play only the Prestige Ranks can still be missing when the signal is found.

#### Scenario: All gates met

- **WHEN** the signal is discovered, the Vessel is unlaunched, Ascension level ≥ 10, completed Woven Patterns ≥ 28, and Prestige Rank ≥ 250,000
- **THEN** the launch is permitted

#### Scenario: A single unmet gate refuses launch

- **WHEN** every gate is met except one — for example Ascension level 9, or 27 completed patterns, or a Prestige Rank of 249,999
- **THEN** the launch is refused

### Requirement: The Vessel screen and the launch confirmation

While Act 2 is on, `[V]` SHALL open the Vessel screen for a hero that has discovered the signal, also from the window that announces it. Messages that wait behind that window SHALL follow when the screen is closed. The screen SHALL list the four needs (28 Woven Patterns, Ascension X, Zone 50 cleared, 250,000 Prestige Ranks), mark each as met or not, and show how much of the 250,000 is held.

While ranks are missing, the screen SHALL estimate the days left from what the Loom earns at that moment: its Prestige Ranks per hour, rounded down, times 24. The days are rounded up. Power Cores and other sources are not counted. When the Loom earns nothing, the screen shows the missing ranks without an estimate.

Launching SHALL take two presses of Enter. The first does nothing unless every need is met; otherwise it opens a confirmation that shows the ranks before and after and says that there is no way back. The second press launches. Esc SHALL close the confirmation first and the screen second.

#### Scenario: Days left

- **WHEN** 100,000 Prestige Ranks are missing and the Loom earns 100 an hour
- **THEN** the screen says that about 42 days are left

#### Scenario: One rank short

- **WHEN** the hero holds 249,999 Prestige Ranks and the player presses Enter on the Vessel screen
- **THEN** no confirmation opens and nothing is spent

#### Scenario: Backing out of the launch

- **WHEN** the confirmation is open and the player presses Esc
- **THEN** nothing is spent and the Vessel screen stays open

### Requirement: All-Or-Nothing Launch Burn

The system SHALL, when a launch is performed and every gate is met, subtract exactly 250,000 Prestige Ranks in a single action, recalculate every bonus and stat that depends on prestige, and set the persistent "launched" state. The spend SHALL be all-or-nothing: if any gate is unmet the launch SHALL change nothing (no partial spend), and a second launch after the first SHALL be refused and leave Prestige Rank unchanged. The launch is permanent: only restoring an older save from the Time Vault takes it back (see `time-vault`).

#### Scenario: Exact burn on success

- **WHEN** a player holding 253,218 Prestige Ranks with all gates met performs the launch
- **THEN** their Prestige Rank becomes 3,218, prestige bonuses are recalculated, and the Vessel is marked launched

#### Scenario: Below-cost launch spends nothing

- **WHEN** a launch is attempted while holding fewer than 250,000 Prestige Ranks
- **THEN** no Prestige Ranks are deducted and the Vessel remains unlaunched

#### Scenario: No double launch

- **WHEN** a launch is attempted after the Vessel has already been launched
- **THEN** the launch is refused and Prestige Rank is unchanged

### Requirement: Launch Transition

The system SHALL, after the launch burn and before the first Voyage frame, play a fixed 5-beat authored narrative sequence (Farewell, Unweaving, Construction, Launch, Void) once, advanced only by Enter with no cancel path. The sequence SHALL always present the same five beats regardless of how the player reached launch. Completion SHALL set a persistent "transition played" record; while launched but not yet transition-played, the system SHALL show the transition instead of the Voyage. An interrupted transition (the game closed mid-sequence) SHALL restart at the first beat on the next run, since only the persistent completion record is durable. The Voyage then SHALL open on one page of its own, which the player closes with Enter or Space. It shows once.

#### Scenario: Transition plays once through five beats

- **WHEN** the Vessel is launched but the transition has not yet played and the player presses Enter through the sequence
- **THEN** the five beats advance in order, and after the final beat the persistent "transition played" record is set and control passes to the Voyage

#### Scenario: Interruption restarts the beats

- **WHEN** the game is closed during the transition before the final beat is read
- **THEN** on the next run the transition restarts at the first beat, because the transient beat counter is not saved

### Requirement: Act 1 stands still during the Voyage

While Act 2 is on, a hero that has launched SHALL be on the Voyage for good, and Act 1 SHALL stand still for that hero (see "What stops the ticks" in `game-loop`): no experience, items, or Prestige Ranks come in. The Voyage takes the whole screen and every key, so no Act 1 screen can be opened, among them the Haven, the Loom, the Deep, the achievements, and the Time Vault. `[Q]` on the chart SHALL save and lead back to the start screen. The account's other heroes play as before.

Opening such a hero SHALL credit nothing for the time away: no offline experience, and nothing from the Power Cores, the Deep, or the Loom.

#### Scenario: An hour at sea

- **WHEN** the Voyage stays open for one real hour
- **THEN** the hero's experience, Prestige Ranks, and items are the same as before

#### Scenario: Opened after a day away

- **WHEN** a hero on the Voyage is opened again after a day
- **THEN** only the crossing has moved on, and no welcome-back message opens

#### Scenario: Another hero of the account

- **WHEN** the player leaves the Voyage with `[Q]` and opens a hero that has not launched
- **THEN** that hero plays Act 1 as usual

### Requirement: Voyage Wall-Clock Simulation And Offline Equivalence

The system SHALL advance the Voyage in simulated wall-clock time, computing elapsed whole game-minutes since the crossing began and stepping the state one game-minute at a time until caught up, so that resolving a long absence in one step produces state bitwise-identical to resolving it in many small steps (offline equivalence, or chunking invariance). A crossing begins when its first screen opens: the maiden voyage after the launch sequence, every later one with the wormhole jump. The production clock SHALL run at 2.64 game-minutes per real-minute (a sea-day of 1,440 game-minutes passing in roughly 9 real hours, a game hour in about 23 real minutes). The maiden voyage takes about 36 to 44 sea-days at the default pace, roughly two real weeks for a player who answers every decision at once. A development override environment variable (`QUEST_VOYAGE_TIME_SCALE`, any number above zero, read once) MAY replace the production scale but SHALL NOT change the offline-equivalence property.

All hours and days in this capability are game time unless they are called real. There SHALL be no limit on the time that is caught up. When the computer's clock is set back, the crossing SHALL stand still until the clock passes the last point it had reached.

#### Scenario: Long gap equals many short ticks

- **WHEN** the Voyage is ticked once after a long real-time absence versus ticked repeatedly across many short intervals covering the same span
- **THEN** the resulting Voyage state is identical

#### Scenario: Production clock scale

- **WHEN** the Voyage runs at the production time scale
- **THEN** each game-minute passes at 2.64 game-minutes per real-minute, so a full 1,440-minute sea-day elapses in about 9 real hours

#### Scenario: Clock set back

- **WHEN** the computer's clock is set back one day while a crossing is under way
- **THEN** the crossing does not move for one real day and then goes on

### Requirement: Voyage Route And Phase Progression

The system SHALL move a single ship along a static route graph shaped as a spine with diamond branches that split at junctions and rejoin within the same chapter, ending at a single terminal waypoint (the Tree). A waypoint is called a port below; a junction is a port with more than one road out. The Voyage state SHALL always be in exactly one phase: Traveling a road, Drifting in place (the hold ran dry on a road), Holding Station at a waypoint, or Arrived at the Tree. Reaching the terminal waypoint SHALL enter the Arrived phase, and the arrival finale SHALL play exactly once per crossing. The first finale SHALL set the hero's persistent "arrived" record, the durable hook a future Act 3 keys off, the way Act 2 keys off "launched". The finale of the maiden voyage has a line for every soul aboard, reads out the names of lost souls, and ends at a closed door in the root-wall with a lamp beside it.

The finale of a ferry run SHALL be short: the page about the known ports she passed, if there is one (see "Events while away are read on return"), and one page for the landfall. If a soul was lost on this crossing, a page with the names in the hull follows. The Last Crossing's finale ends at the closed door with the lamp, because the epilogue comes back to that door.

#### Scenario: The Tree is the only sink

- **WHEN** the ship advances through the route graph
- **THEN** every maximal path terminates at the single Tree waypoint, and no other waypoint is a dead end

#### Scenario: Arrival fires the finale once

- **WHEN** the ship reaches the Tree and the finale has not yet been shown
- **THEN** the finale plays, the persistent "arrived" record is set, and the finale does not play again for this crossing

#### Scenario: The landfall of a ferry run

- **WHEN** a ferry run on which no soul was lost reaches the Tree
- **THEN** its finale has one page for the landfall and at most one more for the ports she passed

### Requirement: Ports, roads, and what each port gives

The chart SHALL have 38 ports and 45 roads in four chapters: the Shallows (I), the Drift Roads (II), the Starless Deep (III), and the Roots of Light (IV). It SHALL be the same for every crossing and every hero. Every way from the Last Harbor to the Tree leads through 26 ports: the Last Harbor, seven more in each of the first three chapters, and four in the last. It passes every soul that can join, two to four shipyards, three to seven rest stops, and three or four way-stations, and its roads add up to 39.5 to 43.5 days.

Going ashore (Enter) SHALL play the port's scene once and give the port's provisions, up to what the hold can carry, and its keepsake, a memento that is listed in the manifest and does nothing else. A scene can have extra lines for a soul aboard, the road that led there, the pace, a known rumor, or a drift on the way; they give nothing. The scene tells what the provisions on the gauge really went up by, or that the hold is full. Some ports offer more:

- a lantern, which some stories wait for (see "Named souls and their stories")
- a rest stop, which mends strain (see "Strain and hull scars")
- a shipyard, which refits or mends the ship (see "Shipyard refits and mending")
- a way-station, which sells rumors (see "Rumors")
- a gateway, which closes its chapter (see "Chapter Gateways Close Their Chapters")
- a soul who asks to board on the maiden voyage ("waits" in the table)

The days and provisions of the roads are for the Steady pace, nobody at a station, and a sound hull. The first road of a port is the one ferry runs take.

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

At a port, once its scene is read and any ask or yard offer is answered, Enter SHALL open a card for each road out, also when there is only one. Each card SHALL show the destination, the days as a rounded estimate, the whole price in provisions, the road's character words, the stops that are known or revealed by a rumor, a named threat if the road has one (always shown), the rumors about the road, and advice from souls aboard. Advice is opinion and can be wrong. The days and the price are for the present pace, crew, and hull; weather and nights are not included.

A road can be taken when the hold covers its price. The cheapest road SHALL always be open, even when the hold does not cover it; the others stay locked while the hold is too low. Taking a road SHALL close the other roads of that port for the rest of the crossing. The character words (hungry, lucky, tolled, singing, dark, kind) change nothing by themselves.

#### Scenario: A thin hold at a junction

- **WHEN** the ship stands at the Crossroads Light with 20 provisions, at the Steady pace, with nobody at the Tender and a sound hull
- **THEN** the road to the Whale Roads (24) can be chosen because it is the cheapest, and the road to the Smugglers' Slip (30) is locked
- **AND** taking the road to the Whale Roads closes the other one for the rest of the crossing

### Requirement: Pace And Provisions Hold

The system SHALL expose a single pace posture with four settings — Grueling (0.80× leg time, 1.30× provisions burn), Steady (default; 1.00× / 1.00×), Easy (1.20× / 0.90×), and Restful (slowest; 1.40× time, 0.80× burn, the thriftiest hold). The player can change the pace at any time, also between ports. It SHALL take effect at once and stay until it is changed again, and every crossing begins at Steady.

The provisions hold SHALL start full at 100 (cap 100, or 150 with the Long Hold refit; 25 more on a ferry run of a colony with a Granary) and burn only while traveling, composed from pace, crew station, hull scars, and weather. A road takes its base days times the factors of the pace, the Helm, the Storm Sail, and the Drive, and burns its base price times the factors of the pace, the Tender, and the scars. A faster ship burns the same provisions in less time.

When the hold runs dry the ship SHALL Drift in place, recovering after 36 game hours (about 13.6 real hours) with 25 provisions, or 40 with the Deep Larder refit, and sails on from the same spot. Drifting SHALL never strain a soul or scar the hull. At every junction the cheapest outgoing road SHALL cost no more than 25 provisions at the Steady pace with a sound hull, so running the hold dry always means drifting in place rather than becoming stuck.

#### Scenario: Pace trades speed for provisions

- **WHEN** the pace is set to Grueling versus Restful
- **THEN** Grueling covers a road in 0.80× the base time while burning 1.30× provisions, and Restful takes 1.40× the time while burning 0.80×

#### Scenario: Empty hold drifts and recovers

- **WHEN** provisions reach zero mid-road
- **THEN** the ship enters the Drifting phase and, after 36 game hours, recovers with provisions restored to 25 and resumes

#### Scenario: Affordability floor keeps the ship unstuck

- **WHEN** the ship arrives at any junction
- **THEN** at least one outgoing road costs no more than 25 provisions at the Steady pace with a sound hull, and that road is open even when the hold does not cover it

### Requirement: Crew, Stations, And Refits

The system SHALL support a crew of up to 7 aboard drawn from an authored roster of 8 souls (3 present at launch plus 5 recruited at waypoints), where a recruit ask SHALL block departure until answered. Asks come only on the maiden voyage, and a refusal is final. Accepting with 7 aboard first asks who steps ashore; that soul is remembered in the manifest, not lost. Souls SHALL be assignable to stations (Helm, Tender, Watch) that grant Voyage multipliers, and SHALL advance authored arcs on a rest-day timer. One soul holds a station; posting another relieves the first, and a soul at a station does not rest.

| Station | A soul there | A sound soul skilled in it |
|---|---|---|
| Helm | roads take 4% less time | roads take 8% less time |
| Tender | roads burn 5% less | roads burn 10% less |
| Watch | stands every night no other soul is named for (see "Nights and the watch") | the same, and a night costs less still |

Permanent loss SHALL occur only through authored scenes, never through any time-driven path. When the scene of the Thorn Run (port 36) would take a soul, the ship therefore waits there on every crossing until the player goes ashore.

The first 3 distinct shipyards of the maiden voyage SHALL each offer one permanent A/B refit door. Choosing one option SHALL close the other for good (see "What a new crossing starts with").

#### Scenario: Recruit ask blocks departure

- **WHEN** the ship arrives where an unmet soul waits and an ask is pending
- **THEN** departure is blocked until the ask is accepted or declined

#### Scenario: A full crew

- **WHEN** a soul asks to board with 7 aboard and the player accepts
- **THEN** the player chooses who steps ashore, or goes back to the ask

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

Each of the eight named souls SHALL have a story in four parts. A part is ready when its condition in the table is met; part 1 is ready as soon as the soul is aboard, and part 4 on entering Chapter IV. A ready part SHALL be told after the soul has rested for 2 days. Rest counts only while the soul holds no station and only for a part that is ready; a strained soul rests at half speed and a worn soul not at all (see "Strain and hull scars"). The count starts again after each part. Places visited before the soul came aboard count.

Entering Chapter IV SHALL skip every part not yet told except the last, and skipped parts give nothing. At the Tree every soul aboard SHALL tell the last part at once, so every story ends with the maiden voyage.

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

On the maiden voyage the first three shipyards on the route SHALL offer these refits, one pair per yard, in this order:

| Yard | Option A | Option B |
|---|---|---|
| first | Storm Sail: roads take 10% less time | Long Hold: the hold can carry 150 (the refit does not fill it) |
| second | Quiet Keel: the named threats cost less (see "Named threats on three roads") | Deep Larder: a drift ends with 40 provisions |
| third | Lantern Mast: the chart names what lies one road further | Mourning Colors: the Restful pace burns 0.70× instead of 0.80× |

While the hull has scars, the yard SHALL also offer to mend: all scars go, and that yard's pair closes unused. The ship cannot leave until the offer is answered. A route with only two shipyards never meets the third pair.

The yards SHALL make their offers on the maiden voyage only. What was fitted there SHALL work on every ferry run too, and a ferry run passes the yards without an offer.

With the Lantern Mast, the chart SHALL also name every port that lies one road beyond the ports it names without it.

#### Scenario: Mending instead of a refit

- **WHEN** the ship has 2 scars and the player mends at the first yard
- **THEN** the hull has no scars, and neither the Storm Sail nor the Long Hold is fitted
- **AND** the second yard offers the Quiet Keel or the Deep Larder

#### Scenario: The Lantern Mast at sea

- **WHEN** a ship with the Lantern Mast sails toward the Wandering Fair
- **THEN** the chart also names the ports at the end of the three roads that leave the Fair

#### Scenario: A longer hold comes empty

- **WHEN** the player takes the Long Hold with 60 provisions aboard
- **THEN** the hold has 60 of 150 provisions

### Requirement: Strain and hull scars

A named soul SHALL be sound, strained, or worn. A strained soul loses the extra bonus of a skilled station and rests at half speed. A worn soul loses its station, can hold none, and its story waits. A soul SHALL go one step down for:

- the third watch in a row (see "Nights and the watch")
- holding the Helm in a silence-bank at any pace but Easy, once per bank
- a squall at the Grueling pace, once per squall; it falls on the soul at the Helm, or else at the Tender, or else at the Watch

Each arrival at a rest stop SHALL mend one step for every soul that holds no station, and all of its strain on a ferry run that began after the Hearth was founded (see "Colony districts").

The hull SHALL carry up to 6 scars, and each adds 5% to the provisions burned. A scar SHALL come from sailing more than half the length of a road at the Grueling pace, from a squall at the Grueling pace (once per squall), from a named threat, and from a jump below full charge (see "Colony Ferry Loop Persistence"). Only a shipyard mends scars. The player SHALL be told the cause of every strain and every scar taken at sea. At sea, the ship's screen SHALL show the number of scars and what they cost, in a terminal of any size.

#### Scenario: Three watches in a row

- **WHEN** one soul stands three nights in a row that need a watch
- **THEN** that soul is strained, and the count starts again

#### Scenario: Rest needs a free soul

- **WHEN** the ship arrives at a rest stop with one strained soul at the Helm and another without a station
- **THEN** the soul at the Helm stays strained, and the other is sound again

#### Scenario: Grueling only at the end

- **WHEN** a road is sailed at Steady and the pace is Grueling only for the last hour before the port
- **THEN** the road leaves no scar

#### Scenario: Slowing down before the port

- **WHEN** a road is sailed at Grueling and the pace is Restful only for the last hour before the port
- **THEN** the road leaves a scar

#### Scenario: Scars cost provisions

- **WHEN** the hull has 3 scars
- **THEN** every road burns 15% more provisions

### Requirement: Named threats on three roads

Three roads SHALL carry a named threat. Its outcome SHALL be settled by the crew, the stations, the pace, and the refits the ship arrives with, never by chance, and before the port gives its provisions. The first line that fits applies:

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

A hold with fewer provisions than a threat takes gives what it has, and the scene tells how much that was. The Thorns are the only place where a soul can be lost, and ferry runs left to themselves never take that road. The name of a lost soul SHALL be carved into the hull for good (see "What a new crossing starts with").

#### Scenario: Too late to slow down

- **WHEN** the ship reaches the Ossuary Reef at the Steady pace without Sefa or the Quiet Keel, and the player sets the Restful pace before going ashore
- **THEN** the Warden still takes 15 provisions and leaves a scar

#### Scenario: The Thorns take a soul

- **WHEN** the ship reaches the Thorn Run without the Quiet Keel, with Cormac not at the Helm, a sound soul at the Helm, and a strained soul at the Watch
- **THEN** the soul at the Watch is lost

### Requirement: Nights and the watch

Every midnight that finds the ship under way SHALL settle that day's night; nights in port, adrift, or at the Tree ask nothing. The kind of each night SHALL be fixed for the whole crossing: 40% are quiet, and 15% each are cold, hungry, singing, and strange. At most one strange night comes per road; a further one counts as quiet. The player SHALL see the next three nights and can name any soul aboard for each; without a name, the soul at the Watch station stands.

| Night | Nobody stands | A soul stands | A sound soul skilled at the Watch stands |
|---|---|---|---|
| Cold | 5 provisions | 2 provisions | 1 provision |
| Hungry | 6 provisions | 3 provisions | 2 provisions |
| Singing | nothing | nothing | nothing, and a rumor |
| Strange | 3 provisions | nothing | nothing, and a rumor |

A pilgrim ship on the same road stands a night that nobody else stands (the second column), unless the pace is Grueling. A soul without a station that stands a night loses one day of its rest. A third night in a row strains the soul and starts the count again; any other night at sea ends the count, a night in port or adrift does not.

#### Scenario: A cold night

- **WHEN** a cold night comes at sea
- **THEN** it costs 5 provisions when nobody stands it, 2 with a soul, and 1 with a sound soul skilled at the Watch

#### Scenario: A night in port

- **WHEN** midnight finds the ship in a port
- **THEN** no night is settled and nothing is lost

### Requirement: Void weather

The weather SHALL follow from the crossing and the game hour alone, so it is the same whether the player is there or away. In each chapter one new weather area begins in every 30 hours, at a random hour. It lasts 48 to 119 hours and moves to a random road of its chapter every 24 hours; a road belongs to the chapter it starts in. At most two areas act on the ship at a time. The kind of an area is drawn by these chances, in parts of eight:

| Chapter | Current | Squall | Silence-bank |
|---|---|---|---|
| I | 5 | 2 | 1 |
| II | 3 | 3 | 2 |
| III | 1 | 2 | 5 |
| IV | 6 | 1 | 1 |

- A current runs with the ship or against it (even chance) and matters only at the Grueling pace. With the ship, the part of the road sailed in it takes 15% less time and provisions; against it, that part burns 15% more provisions.
- A squall costs 4 provisions a day at the Grueling pace, 2 at Steady, and 1 at Easy or Restful.
- A silence-bank at the Easy pace gives the next rumor not yet known, once per bank.

Squalls and silence-banks can also strain a soul or scar the hull (see "Strain and hull scars").

The chart SHALL draw at most 4 areas: first those on the road under the ship, then those of the chapters nearest to her. An area that is not drawn acts on its road all the same.

#### Scenario: Weather late in a crossing

- **WHEN** the ship reaches Chapter IV on day 33
- **THEN** the roads of Chapter IV have had a new weather area every 30 hours, as the roads of Chapter I have

#### Scenario: A day in a squall

- **WHEN** the ship sails one full day in a squall at the Steady pace
- **THEN** it burns 2 more provisions than in clear weather

#### Scenario: Listening in the silence

- **WHEN** the ship sails through a silence-bank at the Easy pace with three rumors known
- **THEN** the crew learns the next unknown rumor, once for that bank

### Requirement: Rumors

A rumor is a hint about a road or a port. There SHALL be eight. A known rumor SHALL show on the cards of the roads it is about, and two of them also name a stop further on that the card would not show. A rumor changes no price and no outcome, and it is kept until the crossing ends.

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

Way-stations SHALL sell one rumor per visit for 6 provisions: the first on their list that is not known yet. The Shoal Markets sell 2, 1, and 3; the Wandering Fair 4 and 5; the Pilgrims' Buoy 6 and 8; the Last Lantern 7. The offer SHALL show, once the port's scene is read, only while the way-station has a rumor to sell. When the gauge shows fewer than 6 provisions, the chart SHALL say so instead, and nothing can be bought.

Hailing a pilgrim ship, a silence-bank at the Easy pace, and a singing or strange night stood by a sound soul skilled at the Watch each give the first rumor of the table that is not known yet. Some stories give a rumor of their own (see "Named souls and their stories").

#### Scenario: Buying a rumor

- **WHEN** rumor 2 is known and the player buys at the Shoal Markets with 40 provisions
- **THEN** rumor 1 is learned and 34 provisions are left
- **AND** no second rumor is sold on this visit

### Requirement: Letters from home

On the maiden voyage each of the first 12 ports reached after the Last Harbor SHALL hand over the next of 12 letters from home, each with 5 provisions. The remaining ports of Chapters I and II bring none. The Threshold (23) SHALL hand over a last letter, again with 5 provisions. The first port after the Last Lantern (24) tells that no mail came, and none comes after that. Letters follow places, never time, and ferry runs get none.

#### Scenario: The last letter

- **WHEN** the ship reaches the Threshold on the maiden voyage
- **THEN** the last letter is handed over with 5 provisions

### Requirement: Maiden Voyage And Ferry Run Automation

The system SHALL distinguish the maiden voyage (crossing number 1) from ferry runs (crossing number greater than 1). On the maiden voyage, decisions — junctions with more than one road, recruit asks, refit doors, and the pier (the Last Harbor) — SHALL hold the ship until the player acts, while a plain mid-crossing port with no decision SHALL wait 360 game-minutes (about 2.3 real hours) and then auto-sail. On a ferry run the crossing itself SHALL remain hands-off: the ship SHALL wait 360 game-minutes at every port, the pier included, and then sail on by herself, taking the first road at a junction, or the cheapest one when the hold does not cover the first, so the crossing completes autonomously in Drive-scaled time. The player can still sail earlier, choose another road, post souls, or change the pace.

Whenever she sails by herself, the port's scene SHALL be played and paid out as if the player had gone ashore, and kept to be read later (see "Events while away are read on return"). Passengers SHALL NOT change the provisions burned on any crossing. An arrival at the Tree SHALL NOT start the next crossing: it SHALL enter the Dock phase (see "Dock Phase Entry And Exit"), and the next crossing SHALL begin only once the player commits a wormhole jump.

#### Scenario: Maiden voyage holds for decisions

- **WHEN** the maiden voyage reaches a junction offering more than one road
- **THEN** the ship holds station until the player chooses a road

#### Scenario: Ferry run navigates itself once underway

- **WHEN** a ferry run (crossing number > 1) is underway and reaches a junction, a shipyard, or the pier
- **THEN** after a port call of 360 game-minutes the ship sails on without the player, and the crossing completes on its own

#### Scenario: A thin hold at the Wandering Fair

- **WHEN** a ferry run at the Grueling pace stands at the Wandering Fair (port 12) with 20 provisions, less than the first road costs
- **THEN** after the port call the ship takes the cheapest of the three roads, to port 15

#### Scenario: Arrival no longer auto-starts the next crossing

- **WHEN** a crossing's arrival finale plays and the souls/Salvage are delivered to the Colony
- **THEN** the Voyage does not begin a new crossing automatically; the Colony enters the Dock phase and waits for the player to commit a wormhole jump

### Requirement: Events while away are read on return

What happened on the ship while the player was away SHALL be kept and read on return, one page at a time:

1. the finale, when the ship has reached the Tree
2. messages: told parts of stories, letters, every strain, scar, and mending with its cause, one page for a drift that has ended, what the landfall settled, and new achievements
3. the scenes of ports the ship played by herself, oldest first; known ports are told together on one page after them
4. the epilogue of the era, after the Last Crossing

A port is known when the hero reached it on an earlier crossing. The page about known ports SHALL say how many there were, name three or fewer, or else the first and the last, and give the sums of what really went into the hold, what threats took, the scars they left, the rumors heard, and the keepsakes. The log has every port. The page opens when the player returns (after the save is loaded, or after a gap of at least 360 game-minutes, about 2.3 real hours, with the program open). For a player who stays, and for one who returns after the landing, it is the first page of the finale. The scene of a port where the player goes ashore SHALL play in full on every crossing, and the loss of a soul SHALL never be part of the page.

In a save from before this page existed, the unread scenes of known ports SHALL be told on such a page too, except those with a threat or a loss.

Pages not yet read SHALL be saved with the crossing, so they are still there when the program was closed from outside.

The first message opens with the next key the player presses, whichever it is, and until then the chart SHALL show how many messages wait in place of its keys; every other page opens by itself once nothing else is open. A page waits until the player turns it, and no other key works until every message is read. Time at sea goes on meanwhile.

#### Scenario: Back after a day of ferry work

- **WHEN** a ferry run called at five ports while the player was away, and the hero had never been to two of them
- **THEN** the scenes of those two open one after the other, oldest first, after the messages, and then one page about the other three
- **AND** their provisions were already aboard when she sailed on

#### Scenario: Away for a whole ferry run

- **WHEN** a ferry run called at 24 known ports, and the player returns after she reached the Tree
- **THEN** the finale has two pages: the 24 ports, and the landfall

### Requirement: Colony Ferry Loop Persistence

The system SHALL persist a Colony above individual crossings, tracking souls delivered (a number that only rises) against souls remaining in a dying world of 100,000 initial souls. Each completed crossing SHALL deliver its carried passengers into the Colony, pay out Salvage, and let the dark take a per-day share of whoever still waits — so a slower crossing bleeds the waiting world longer. Salvage SHALL be spent across three yards whose levels persist between crossings: Drive (shortens every future crossing's sail time), Shipwright (grows the hold), and Ward (softens the dark's per-day toll, floored so a residual bite always remains). How the crossing and the Colony are saved, and which hero they belong to, is in `persistence`.

Immediately after a crossing's delivery the Colony SHALL enter a Dock phase during which a resource, Riftglass, accrues purely from elapsed real time docked, reaching full charge in 24 real hours at Drive level 0 and faster at higher Drive levels (the hours shrink by the same factor as a crossing's sail time), capped at 100% with no decay past full. The player MAY commit a one-way, no-undo wormhole jump at any time once docked, ending the Dock phase and beginning the next crossing. A jump committed at full Riftglass charge SHALL begin the next crossing with a full hold and a sound hull; a jump committed at a partial charge `c` (0.0–1.0) SHALL deduct 40 × (1 − c) provisions from the new crossing's full hold and set its starting scars to 3 × (1 − c), rounded to the nearest whole scar, with no randomness involved in either.

#### Scenario: A crossing delivers souls and takes a toll

- **WHEN** a crossing completes carrying passengers
- **THEN** the carried souls are added to souls-delivered and removed from souls-remaining, Salvage is paid out, and the dark removes a per-day share of the still-waiting world scaled by the crossing's duration

#### Scenario: Yard levels persist and shape future crossings

- **WHEN** Salvage is spent to raise the Drive, Shipwright, or Ward yard
- **THEN** the new level persists into subsequent crossings, shortening sail time, widening the hold, or softening the daily toll respectively

#### Scenario: Riftglass accrues from time spent docked

- **WHEN** the Colony has been docked at Drive level 0 for 24 real hours
- **THEN** its Riftglass charge, queried at that moment, is 100% (full), identical whether queried once after a long absence or repeatedly across many shorter intervals

#### Scenario: Drive level speeds Riftglass accrual

- **WHEN** two Colonies differ only in Drive level and have been docked for 12 real hours
- **THEN** the Riftglass charge is 50% at Drive level 0 and 71% at Drive level 1

#### Scenario: Full-charge jump has no penalty

- **WHEN** the player commits a wormhole jump with Riftglass charge at 100%
- **THEN** the next crossing begins with a full hold and no scars

#### Scenario: Partial-charge jump applies a deterministic provisions and hull-wear penalty

- **WHEN** the player commits a wormhole jump with Riftglass charge at 0% (an immediate jump with no Dock time)
- **THEN** the next crossing begins with 40 provisions less than a full hold and, before the Shipyard is founded, with 3 scars (of at most 6), and any charge between 0% and 100% deducts and sets these two values proportionally, with a lower charge never yielding a smaller penalty than a higher charge

### Requirement: What a landfall settles

When the finale of a crossing opens, the system SHALL settle the landfall (what the crossing brought to the Colony and what it cost) in this order and save it at once:

1. The first landfall founds the Colony with 40 Salvage.
2. The people aboard are delivered: on the maiden voyage the named souls, on a ferry run the passengers.
3. The crossing pays 3 Salvage, and 1 more for every full 60 people delivered.
4. The dark takes its share of everyone still waiting: 0.07% for each whole day of the crossing, lowered by the Ward and compounded, rounded to whole people.
5. The records are updated: crossings made, days at sea, the fastest crossing, the most people carried, and 10 light-years for each day.
6. New districts and new marks of the old world's decline are announced.

After that the Dock phase begins, or the era ends. The days SHALL run from the start of the crossing to its arrival at the Tree.

#### Scenario: The first landfall

- **WHEN** the maiden voyage arrives on day 38 with 7 souls aboard and is seen at once
- **THEN** the Colony is founded with 7 people and 43 Salvage
- **AND** the dark takes 2,626 of the 99,993 people who still wait

#### Scenario: Seen three real days later

- **WHEN** the same maiden voyage is seen three real days after its arrival
- **THEN** it counts 38 days, and the dark takes 2,626 people

### Requirement: Yards bought with Salvage

Once the Colony exists, the player SHALL be able to buy yard levels in the Reckoning (the page of the Colony, `[L]` on the chart), one level at a time: `[D]` Drive, `[C]` Shipwright, `[W]` Ward. This works at the Tree and at sea. The Drive shortens the roads of later crossings and the hours Riftglass needs, the Shipwright widens the hold for people, and the Ward lowers the share of the waiting world the dark takes each day.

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

Prices grow by 1.5 (Drive), 1.42 (Shipwright), and 1.45 (Ward) per level and are rounded to whole Salvage. Each Shipwright level holds 1.46 times as many people and has no last level. The Drive ends at level 9 and the Ward at level 7, and a yard at its limit SHALL refuse Salvage.

After the Last Crossing the yards SHALL be closed: no ship will sail again, so nothing can be bought. The Reckoning then shows them as they were built, says that they are closed, and shows no prices or keys.

The Drive and the Shipwright count from the next jump; the Ward counts from the next landfall, also for the crossing under way. A Drive level bought while docked counts for all the time already docked (12 real hours: 50% becomes 71%). The Drive shortens only the roads, not the 360 game-minutes in each of 25 ports, so a ferry run at the last level still takes about 8 sea-days, or three real days.

#### Scenario: The first Drive level

- **WHEN** the Colony has 20 Salvage and the player buys the first Drive level
- **THEN** 16 Salvage are left, and the roads of the next crossing take 70% of the time

#### Scenario: A yard at its limit

- **WHEN** the Drive is at level 9 and the player presses `[D]` in the Reckoning
- **THEN** nothing is bought and no Salvage is spent

#### Scenario: The yards after the ending

- **WHEN** the era is over, 5,000 Salvage are left, and the player presses `[D]`, `[C]`, and `[W]` in the Reckoning
- **THEN** nothing is bought, and 5,000 Salvage are left

### Requirement: Colony districts

The Colony SHALL found a district when the number of souls delivered reaches its mark, and each district adds room for more people to every later ferry run.

| District | Souls delivered | More people per run |
|---|---|---|
| Quay | 500 | 110 |
| Granary | 3,500 | 140 |
| Hearth | 10,000 | 170 |
| Shipyard | 22,000 | 210 |
| Beacon | 42,000 | 260 |
| Charthouse | 66,000 | 320 |

Four districts do more than that, from the jump after their founding on:

- The Granary adds 25 to the provisions a ferry run starts with and can hold: 125, or 175 with the Long Hold.
- With the Hearth, a rest stop SHALL mend all strain of a soul without a station, not one step.
- With the Shipyard, the hull is mended at the Tree: a jump below full charge SHALL leave no scars. It still costs provisions.
- With the Beacon, each landfall after the one that founded it SHALL raise the Drive by one level without Salvage, up to its limit, and say so.

A ferry run SHALL carry the people of the hold plus the districts, or everyone who is left if that is fewer.

#### Scenario: The Granary is founded

- **WHEN** 3,480 souls have been delivered and a landfall delivers 180 more
- **THEN** the Granary is founded
- **AND** from the next jump on, the ship starts with 125 provisions and carries 140 more people

#### Scenario: The Beacon builds drive

- **WHEN** the Beacon stands, the Drive is at level 6, and a crossing makes landfall
- **THEN** the Drive is at level 7 and no Salvage is spent
- **AND** with the Drive at level 9, a landfall changes nothing

#### Scenario: An early jump from the Shipyard

- **WHEN** the Shipyard stands and the player jumps at 0% charge
- **THEN** the next crossing begins without scars and with 40 provisions less than a full hold

### Requirement: The old world's decline

The Voyage SHALL announce the decline of the old world when 10%, 25%, 50%, 75%, and 90% of its 100,000 souls are gone, delivered or taken by the dark, each once, at the landfall that passes the mark.

The chart SHALL also draw ports as dark: the share of the 36 ports between the Last Harbor and the Tree that is dark equals the share of the world that is gone, rounded, and the order is fixed for each hero. Dark ports are only a picture; sailing, scenes, and provisions stay the same.

#### Scenario: Half the world is gone

- **WHEN** a landfall raises the number of people gone from 49,000 to 52,000
- **THEN** the 50% mark is announced
- **AND** 19 of the 36 ports are drawn as dark

### Requirement: Dock Phase Entry And Exit

The system SHALL enter the Dock phase the moment any crossing's arrival finale delivers its souls and Salvage to the Colony — unless that delivery emptied the world (the Last Crossing, which ends the era with no further Dock phase) — and SHALL remain in the Dock phase — during which the existing Reckoning (Drive/Shipwright/Ward purchases) and Record views remain reachable exactly as before — until the player commits a wormhole jump. Only one crossing MAY be in progress and only one Dock phase MAY be active at a time; committing a jump SHALL end the Dock phase and begin the next crossing in the same action. Riftglass SHALL start to charge when the player sees the landfall, so the time between the arrival and the player's return does not count. The Dock view is opened from the harbor with `[N]` and SHALL show the charge and, below full charge, the provisions and scars a jump at that moment would start with. A jump SHALL take two presses of `[J]` or Enter, and any other key SHALL take back the first and do nothing else.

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

A wormhole jump SHALL start the next crossing at once at the Last Harbor, with:

- the named souls still aboard, at the stations they held, with all strain gone
- as many passengers as the ship can take, or everyone who is left
- a full hold and a sound hull, less the price of a jump below full charge
- the Steady pace, and new weather and nights

It is still the same ship: her refits and the carved names of lost souls SHALL stay, and the ports the crew has visited SHALL stay named on the chart. The Colony keeps its people, yards, Salvage, and records. Gone are the log, the keepsakes, the rumors, the letters, the hails, the closed roads, and the record of who stepped ashore or was refused. No one asks to board again.

A soul lost on a later crossing is carved below the earlier names.

#### Scenario: The same ship sails again

- **WHEN** a ship with the Storm Sail, which lost Eir on the maiden voyage, jumps
- **THEN** her roads still take 10% less time, Eir's name is still carved in the hull, and the ports of the maiden voyage are named on the chart

#### Scenario: The second crossing begins

- **WHEN** the player jumps at full charge with six souls aboard, one of them worn, before the Granary is founded and without the Long Hold
- **THEN** the ship is at the Last Harbor with 100 provisions and no scars, and all six souls are sound
- **AND** the log, the keepsakes, and the rumors of the crossing before are gone

### Requirement: The Last Crossing Ends The Era

The system SHALL end the ferry era when the dying world's remaining souls reach zero. The arrival that empties the world SHALL be the Last Crossing: it delivers its souls and Salvage as any crossing does, and a persistent "era complete" record SHALL be set on the character — the durable gate a future Act 3 keys off, alongside the "arrived" record set by the first arrival. An authored, multi-beat era-end epilogue SHALL then play exactly once — its account conditioned on the era's own state (souls delivered, souls the dark took, crossings sailed, days at sea, districts standing) and closing on the door in the root-wall standing ajar — recorded by a persistent flag so an interrupted or reloaded era end still receives it, and never twice. It counts as played from the moment it opens. After the Last Crossing the Colony SHALL NOT enter the Dock phase and no further wormhole jump SHALL be offered; the Dock view SHALL show an authored quiet-harbor resting state with no charge or jump affordances; the arrived-harbor views (Manifest, Keepsake, Record) SHALL remain reachable, and the Record view SHALL carry a permanent era summary (the same settled account the epilogue reads).

#### Scenario: Emptying the world completes the era

- **WHEN** a crossing's delivery reduces souls-remaining to zero
- **THEN** the "era complete" record is set and persists across save/load, and the era is over

#### Scenario: The epilogue plays exactly once, reload included

- **WHEN** the era is over and the epilogue has not yet been shown — whether in the same session as the Last Crossing or on a later load
- **THEN** the multi-beat epilogue plays once, its account matching the colony's own numbers, and a repeat request returns nothing

#### Scenario: No dock after the Last Crossing

- **WHEN** the era is over and the ship stands at the Tree
- **THEN** no Dock phase is active, a jump request does nothing, the Dock view shows the quiet harbor with no charge bar or jump preview, and the Manifest, Keepsake, and Record views remain reachable

#### Scenario: The Record keeps the era's account

- **WHEN** the era is over and the player opens the Record view
- **THEN** a permanent era summary is shown (crossings, souls delivered, souls taken by the dark, days at sea, districts standing)

#### Scenario: The gate defaults closed

- **WHEN** a character save predating the ferry era is loaded
- **THEN** the era counts as not complete

### Requirement: Ferry-Era Balance Envelope

The ferry era's pacing SHALL stay inside coarse, CI-asserted bands (deterministic simulation, headroom deliberately wide so only structural regressions trip them). Under a balanced yard spend with full-charge jumps, an era SHALL complete in 15–30 crossings spanning 2.5–4.5 real months (of 30 days) and deliver at least 84% of the world's 100,000 souls. The naive extremes SHALL remain traps: a Drive-only spend SHALL save no more than 74%. Spending on the hold first SHALL save at least 82%, and at least 15 points more than a Drive-only spend. A Ward-leaning spend SHALL save at least 90%, and its era SHALL take longer than the balanced one. Jumping at full Riftglass charge SHALL never save fewer souls than always jumping at 0% charge. The balanced era SHALL found all six districts, over at least three crossings, pass all five marks of the old world's decline, and end with a crossing shorter than the first. The first voyage has its own checks (see `balance-verification`).

The simulated player posts Torvald, Eir, and Runa at the Helm, the Tender, and the Watch and keeps the Steady pace. On the maiden voyage it takes everyone aboard while there is room, the first refit of each pair, and the first open road; ferry runs sail by themselves. It sees every landfall within a game hour, spends its Salvage there by one of the rules below, and jumps at the stated charge. A rule that cannot pay for the yard it wants buys another that it can pay for. A yard at its limit sells nothing, so the rule then buys the other one. The last measurement, on 25 December 2026, always at full charge:

| Spending rule | Crossings | Real months | Souls saved |
|---|---|---|---|
| Balanced: Drive while its level is not above the Shipwright's, else Shipwright | 20 | 3.1 | 87.0% |
| Ward-leaning: Ward while its level is at most one above the lower of the other two, else balanced | 28 | 4.8 | 92.9% |
| Hold first: Shipwright while its level is at most twice the Drive's, else Drive | 18 | 3.0 | 87.7% |
| Drive only | 98 | 11.2 | 66.7% |
| Shipwright only | 14 | 7.9 | 74.3% |

#### Scenario: The balanced line holds the campaign shape

- **WHEN** a full era is simulated with the balanced spend policy and full-charge jumps
- **THEN** it completes in 15–30 crossings within 2.5–4.5 real months with ≥84% of souls delivered

#### Scenario: Skill is rewarded, not marginal

- **WHEN** full eras are simulated with a Ward-leaning spend and with a Drive-only spend
- **THEN** the Ward-leaning line delivers ≥90% of souls and the Drive-only line delivers ≤74%

#### Scenario: Room for people beats speed

- **WHEN** full eras are simulated with a hold-first spend and with a Drive-only spend
- **THEN** the hold-first line delivers ≥82% of souls, and at least 15 points more than the Drive-only line

#### Scenario: Patience at the Dock pays

- **WHEN** full eras are simulated jumping always at 100% charge and always at 0% charge
- **THEN** the full-charge era delivers at least as many souls as the 0%-charge era

### Requirement: Pilgrim Ships Have Authored Fates

The system SHALL show five authored pilgrim ships sailing cyclic scripted routes — their fates authored, not simulated; the player's choices SHALL NOT save or doom them. Exactly one ship, the Grief of Alden, SHALL go dark after her authored day (day 40, counting the first day as day 0) and stop appearing for the rest of the crossing; the other four, including the Sister Verity (a face staged for Act 3), SHALL sail on indefinitely. The routes SHALL start over with every crossing. Each ship MAY be hailed once per crossing, while she sails the same road as the Vessel, and a hail SHALL give the next rumor that is not known yet (see "Rumors").

| Ship | Days per road | Roads, by port, over and over |
|---|---|---|
| The Sister Verity | 3 | 11 to 12, 12 to 13, 14 to 19, 19 to 20, 20 to 22 |
| The Grief of Alden | 4, until day 40 | 12 to 15, 15 to 16, 16 to 19, 22 to 23 |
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

#### Scenario: Fates are weather, not consequence

- **WHEN** the player makes any in-voyage choice (routes, pace, stations, refits)
- **THEN** no pilgrim ship's fate changes

### Requirement: Act Milestones Are Recorded As Save Events

The system SHALL record the Vessel's three act milestones as Time Vault save events: the launch burn, the first arrival at the Tree, and the Last Crossing, each once (see `time-vault`).

#### Scenario: The burn is a vault moment

- **WHEN** the player confirms the launch and the burn succeeds
- **THEN** the Time Vault records a snapshot named for the launch

#### Scenario: Arrival and era end are vault moments

- **WHEN** the ship reaches the Tree for the first time, or the Last Crossing ends the era
- **THEN** the Time Vault records a snapshot named for that milestone, exactly once each

### Requirement: Chapter Gateways Close Their Chapters

Each chapter's single gateway waypoint SHALL append one authored chapter-close beat to its arrival scene, so the act's four chapter transitions are felt ceremonies rather than ordinary ports. Every maximal route SHALL see exactly the gateway beats of the chapters it crosses. The four gateways are the Shallows Gate, Drift's End, Deepgate, and the Tree, whose beat is part of the finale.

#### Scenario: A gateway arrival plays its chapter-close beat

- **WHEN** the ship's arrival scene plays at a chapter gateway waypoint
- **THEN** the scene ends with that chapter's authored close beat

### Requirement: A lost voyage or colony file

When the file of a hero's crossing or colony is damaged, or missing although the hero must have had one, the Voyage SHALL go on with what is left. It SHALL NOT make up numbers. A crossing is missing only when the hero has a colony or has been at the Tree before. A colony is missing only when the crossing is a ferry run or has made its landfall. Before that, a missing file is normal.

| Lost | The way on |
|---|---|
| the crossing, with a colony, before the end of the era | The ship is at the Tree and the finale has been told. The Dock is open; if it was not, Riftglass starts at 0%. |
| the crossing, with a colony, after the end of the era | The ship lies in the quiet harbor. |
| the crossing, without a colony | The maiden voyage starts again, without the opening text. |
| the colony, on the maiden voyage before the landfall | The voyage goes on, and the landfall founds a colony as usual. |
| the colony, at the Tree | This crossing's landfall is settled again into a new colony, and the Dock opens at 0%. Achievements do not count it again. |
| the colony, on a ferry run | A new colony of 100,000 waiting people, with nobody delivered. The people aboard are its first. |
| the colony, after the end of the era | The era stays over and the harbor stays as it was. The Reckoning says that the numbers are lost. |

With a colony, nothing in it SHALL change except the Dock that opens, so the next jump is the one the colony would have made anyway. The crew of a lost crossing are the three of the launch, whose stories have been told. The log, the chart, the refits, and the crew found on the way are gone. A new colony in the ferry era SHALL keep the Drive level that the crossing was sailed with, which is the only yard level the crossing shows.

The player SHALL read one message before anything else: which file was damaged or missing, what was kept and what is gone, the name of the damaged file in the save folder, and that the Time Vault on the start screen may have an earlier save. It SHALL be saved at once with the crossing, and not come back after it was read. If the damaged file has an older copy in the file of an older version (see `persistence`), that copy is used and the message says so.

#### Scenario: A damaged crossing in the ferry era

- **WHEN** a hero with 16 crossings made opens the game, and the voyage file is damaged
- **THEN** the message says so and names the file, the ship is at the Tree with three souls aboard, and the Colony is as it was
- **AND** a jump starts the crossing after the 16 made, not a maiden voyage

#### Scenario: The message is shown once

- **WHEN** the player has read the message, leaves the game, and opens the hero again
- **THEN** no message is shown

#### Scenario: A damaged colony at the Tree

- **WHEN** a hero opens the game at the Tree after a ferry run with 4,526 passengers and Drive level 4, and the colony file is damaged
- **THEN** a new colony has 4,526 people and Drive level 4, and the Dock is open

#### Scenario: A damaged colony after the ending

- **WHEN** the era is over and the colony file is damaged
- **THEN** no new colony is founded, and no jump is offered

### Requirement: Act 2 State Participates In Time Vault Timelines

The Act 2 files of every hero (its crossing and its colony; persistence has their names) SHALL be included in Time Vault snapshots and SHALL rewind with the timeline on restore — the vault rewinds the hero and the era together, like every other file in the save folder. A restore replaces the crossings and colonies of all heroes together. A snapshot from a version that had one voyage file for all heroes SHALL restore too, and its crossing SHALL go to the hero it belongs to. Restoring to a commit from before the launch SHALL remove the in-progress crossing files (a later launch begins a fresh crossing); restoring back to a post-launch commit SHALL return them intact and loadable. A restored crossing SHALL catch up with the real time that has passed since it was saved. The Time Vault cannot be opened from the Voyage, but it can from the start screen and from the game of a hero that is not on the Voyage.

#### Scenario: A pre-launch restore rewinds the era

- **WHEN** the timeline is restored to a commit that predates the launch
- **THEN** the hero's crossing and colony from the later timeline are no longer present, and a subsequent launch begins a fresh crossing

#### Scenario: Restoring forward returns the crossing

- **WHEN** the timeline is restored to a post-launch commit (recoverable via its commit id)
- **THEN** the voyage and colony files are restored intact and load through the real load paths

### Requirement: Voyage State Is Observed For Collection Milestones

The voyage loop SHALL surface crossing and era state to the achievement layer by idempotent observation — the voyage engine itself SHALL carry no achievement coupling. Each voyage frame SHALL report the live crossing's docked-waypoint set, hailed-pilgrim set, known-rumor count, and taken-refit count; each landfall SHALL additionally report the delivery's carried count, sea-day duration, and filled crew berths. Observations SHALL be safe to repeat (monotone within a crossing; unlock checks are one-time by the permanent-unlock contract) and SHALL occur only inside the voyage loop, preserving the invariant that no achievement path executes while the Act 2 kill-switch is off. An achievement unlocked at sea SHALL be shown as a message of the Voyage. When the game is killed, the message SHALL NOT come a second time. An achievement whose Act 1 message was still waiting at the launch SHALL be shown there too.

#### Scenario: Per-frame observation is idempotent

- **WHEN** the same voyage frame state is observed repeatedly
- **THEN** persistent unions and unlock state are unchanged after the first observation

#### Scenario: Offline-resolved progress is observed on return

- **WHEN** a crossing advances while the game is closed (ports reached by auto-sail, or rumors learned on the way) and the player returns
- **THEN** the first frame's observation folds the resolved state into the unions and unlock checks

#### Scenario: No observation while dark

- **WHEN** the Act 2 kill-switch is off
- **THEN** the voyage loop is unreachable and no collection observation or unlock can occur

### Requirement: Harbor rooms and the Reckoning

From the chart the player SHALL open the souls and their stations (`[S]`), the watch for the next three nights (`[W]`), the pace (`[T]`), the last eight entries of the log with the rumors held (`[R]`), and the Reckoning (`[L]`). `[H]` hails a ship, `[B]` buys a rumor, and `[Q]` saves and leaves. An open page, an ask, or a yard offer SHALL be answered first. The chart shows a port without a name until the crew has been there, can see it ahead on a road, has passed it by, or, while in port, holds a rumor that names it.

At the Tree, the harbor SHALL show how many people the crossing delivered (see "What a landfall settles") and how many still wait in the old world, or that no one is left, the same in a terminal of any size. The provisions and the pace are no longer shown. `[N]` opens the Dock, `[M]` the manifest, `[K]` the keepsake chart, `[R]` the whole log with the letters in full, and `[L]` the Reckoning. After the Last Crossing `[M]`, `[K]`, `[R]`, and `[L]` open the same pages from the Dock view, too, and `[Esc]` leaves it. The manifest SHALL list who came ashore, who left and where, who was lost, the keepsakes, how many letters came and from whom, how many rumors were heard, and each refit with the one that was left. The keepsake chart SHALL show the roads taken and closed; it never goes dark.

The Reckoning SHALL show the souls delivered and still waiting, the Salvage, each yard's level, next price, and next effect (only the level once the yards are closed), the districts, and the records. Before the first landfall it only says that there is no colony yet.

A page or window that is longer than the terminal SHALL still show the keys that work, down to 40x16. The up and down arrows scroll the log, the manifest, and the Reckoning. In a list to choose from, such as the roads or the souls, the chosen entry SHALL stay in view. A window's title SHALL be readable in full, and a line of keys SHALL break only between two keys.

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
