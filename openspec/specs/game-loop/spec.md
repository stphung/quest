# Game loop and idle progress

## Purpose

During ordinary play, ticks move the hero through the world without input. This spec describes their order, which screens stop them, how Quest counts time away and when it saves or checks for updates. Individual systems describe their own real-time timers.

## Requirements

### Requirement: Advance play in 100 ms ticks

Ordinary play SHALL process at most one tick every 100 ms, about 10 per second. Each advances game time by exactly 0.1 seconds. Start the wait after the previous tick and never replay missed ticks. A Chrono Surge runs ticks in batches (see [`stormglass`](../stormglass/spec.md)). The Loom, Deep missions, Power Cores and Voyage also follow the real clock.

#### Scenario: Steady progression at ten ticks per second

- **WHEN** the game is running normally and 100 milliseconds have elapsed since the last tick
- **THEN** one tick advances game time by 0.1 seconds
- **AND** roughly 10 ticks are processed over one real second of steady play

#### Scenario: No tick before the interval elapses

- **WHEN** fewer than 100 milliseconds have passed since the previous tick
- **THEN** no ordinary tick runs yet

#### Scenario: A stall is not made up

- **WHEN** the computer stalls and 3 seconds pass between two ticks
- **THEN** one tick is processed, worth 0.1 seconds of game time, and the missed ticks are not run later

### Requirement: Run systems in a fixed order

Quest SHALL resolve each tick in the order below. Changes from an earlier step can affect a later one on the same tick. A fishing session takes a shorter path. The order matters even when no panel for that system is open.

#### Scenario: Full tick outside fishing

- **WHEN** a hero completes a tick without taking the fishing path
- **THEN** the following steps run in order, subject to the Chrono Surge exceptions in stormglass

1. Combine Haven and Storm Sigil bonuses.
2. Advance any computer opponent's turn, then roll for a new challenge unless surging.
3. Refresh the hero's stats and maximum HP.
4. Advance the current dungeon and resolve room events.
5. Check for Loom discovery. For an existing Loom, process real time and eligible rank payouts outside a surge.
6. Check for an active fishing session. A fishing tick ends early as described below.
7. Resolve combat, recovery and rewards, including XP, items and possible dungeon or fishing discoveries. Age hit indicators.
8. Spawn a replacement enemy when eligible.
9. Count play time and collect newly unlocked achievements.
10. Check Haven discovery, then Soulforge discovery. Defeating a boss can discover the Deep during combat.
11. Resolve Deep missions, apply pending Fracture and Woven Pattern unlocks, then refresh the visible zone limits.
12. Pay Power Cores and count passive Prestige Rank gains toward achievements.
13. If Act 2 is enabled, check for a Vessel whisper (see [`vessel-act2`](../vessel-act2/spec.md)).
14. Release the achievement message for display if it is due (see [`achievements`](../achievements/spec.md)).

#### Scenario: Bonuses stay current

- **WHEN** a tick runs
- **THEN** the hero's derived stats and maximum HP reflect current equipment, attributes, and active bonuses before combat is resolved

### Requirement: Spawn the next enemy after combat

An enemy SHALL appear only when the hero has no opponent and is no longer recovering. In a dungeon an uncleared combat, elite or boss room determines the opponent. In the overworld, use the current zone and subzone and any pending boss (see [`combat`](../combat/spec.md) and [`zones`](../zones/spec.md)).

#### Scenario: Idle combat tick with no enemy present

- **WHEN** a tick runs outside a dungeon while no fishing session is active and the hero has no current enemy and is not regenerating
- **THEN** a new enemy is spawned for the current zone so battling can continue

#### Scenario: Dungeon room without a fight

- **WHEN** a tick runs while the hero stands in a dungeon's entrance, in a treasure room, or in a cleared room
- **THEN** no enemy appears

### Requirement: Count played seconds

Every 10 ticks SHALL add one second of play time and reset the partial count to zero. Fishing and Chrono Surge ticks count. The partial count starts at zero when a hero opens. Time away adds no play time.

#### Scenario: One second credited every ten ticks

- **WHEN** 10 ticks have been processed since the last second was credited
- **THEN** total play time increases by exactly 1 second and the tick counter resets to zero

#### Scenario: An incomplete second

- **WHEN** the hero returns to the roster after nine ticks of an unfinished second
- **THEN** no extra second carries into the next session

### Requirement: Award XP for activity

Quest SHALL award XP for defeats and the other activities listed in [`character-progression`](../character-progression/spec.md). Processing a tick does not itself grant XP. See that capability for amounts and level gains, and “Calculate offline XP” below for time away.

#### Scenario: Defeating an enemy grants experience

- **WHEN** an enemy is defeated during a combat tick
- **THEN** the hero gains the experience in that same tick, together with any levels it pays for

#### Scenario: Idle tick without a kill grants nothing

- **WHEN** a tick resolves combat but no enemy dies
- **THEN** the hero's experience total is unchanged

### Requirement: End a fishing tick before combat

When fishing is active at the fishing step, Quest SHALL process the session, count play time, age hit indicators and record passive rank gains and achievements, then end the tick. Skip combat, HP recovery, Haven and Soulforge discovery, Deep results, region announcements, Power Cores, Vessel whispers and achievement pop-ups. The Loom may already have paid ranks. Real-time deadlines keep running.

#### Scenario: Active fishing suspends combat

- **WHEN** a tick runs while a fishing session is active
- **THEN** the fishing session is advanced and combat is not processed for that tick
- **AND** play time is still accounted for the tick

#### Scenario: A Deep mission ends during fishing

- **WHEN** a Deep mission reaches its end time while the hero is fishing
- **THEN** its result arrives with the first tick after the fishing session

#### Scenario: Last catch of a session

- **WHEN** the fishing step ends the session on the tenth tick of a second
- **THEN** play time increases by one second and combat waits for the next tick

### Requirement: What stops the ticks

Ordinary ticks SHALL continue behind menus, system screens, challenges and messages. There is no pause key. The two Storm Leviathan messages (encounter and failed catch) SHALL stop ticks until Enter, while autosaves continue. No Act 1 ticks run on the roster or its forms, during an enabled Act 2 voyage, or while the computer or program is suspended.

#### Scenario: Fighting goes on behind a screen

- **WHEN** the player keeps the Haven screen open for one minute
- **THEN** the ticks of that minute run as usual and the hero can earn XP and items

#### Scenario: A Storm Leviathan message holds the game

- **WHEN** the message for a Storm Leviathan encounter is open for one minute
- **THEN** no tick runs in that minute
- **AND** the game goes on when the player presses Enter

### Requirement: Autosave every 30 seconds

Start a 30-second autosave timer when play begins. Quest SHALL restart the timer at each interval and refresh the time used to detect suspension, even if a previous background save is still running. Ordinary event saves do not postpone it. See [`persistence`](../persistence/spec.md) for the files and debug exception. During a Voyage only the crossing autosaves. Crediting a suspension also restarts the timer.

#### Scenario: Autosave fires every thirty seconds

- **WHEN** 30 seconds have elapsed since the last autosave and the game is not in debug mode
- **THEN** state is written to disk in the background and the recorded last-save timestamp is updated to the current time

#### Scenario: Overlapping saves are avoided

- **WHEN** an autosave interval elapses but the previous background save has not finished
- **THEN** this autosave is skipped, and the next one is due 30 seconds later

### Requirement: Check for a new release

Quest SHALL start a background release check at startup and another on opening a hero. During Act 1 choose a new, uniformly random wait of 600–1,200 whole seconds (15 minutes ±5) from each check's start. A failure does not shorten it. Never overlap recurring checks. Finding an update stops them until the next hero opens. No further checks start on a Voyage. See [`self-update`](../self-update/spec.md) for the result.

#### Scenario: Jittered background check

- **WHEN** the current jittered interval (between 10 and 20 minutes) has elapsed, no check is currently running, and no update has yet been found
- **THEN** a new background update check is started and the next interval is re-randomized within the 10 to 20 minute range

#### Scenario: A check fails

- **WHEN** an update check fails because there is no network
- **THEN** the game goes on, and the next check starts 10 to 20 minutes after the failed one started

### Requirement: Recognize time away

On opening an Act 1 hero, Quest SHALL credit offline XP only after more than 60 seconds since the last save, including time on the roster or with another hero. Cap credited time at 7 days (604,800 seconds). Reset the hero's in-memory time to now. Replacing files during play gives no offline credit (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: Reopening immediately grants nothing

- **WHEN** a hero is opened 60 seconds or less after its last save
- **THEN** no offline experience is granted and no levels are gained

#### Scenario: Long absence is capped at seven days

- **WHEN** the game is reopened after being closed for 14 days
- **THEN** offline XP is credited as though only 7 days had elapsed

#### Scenario: Clock set backwards

- **WHEN** the hero's last save is later than the current clock
- **THEN** the game grants no offline XP

### Requirement: Calculate offline XP

Use one estimated kill per 5 seconds at 25% efficiency. Each is worth 300 ticks at the hero's XP rate from [`character-progression`](../character-progression/spec.md). Add the Hearthstone and Offline XP sigil percentages, then apply that bonus once. Quest SHALL keep fractional kills, round the final XP down and use ordinary leveling. Kill-only bonuses do not apply.

#### Scenario: Away for an hour

- **WHEN** a hero with a rate of 1 XP per tick and no offline bonuses returns after 3,600 seconds
- **THEN** 180 estimated kills pay 54,000 XP before level costs

#### Scenario: Two bonuses are added together

- **WHEN** the Hearthstone gives +50 percent offline experience and the Storm Sigils give +20 percent
- **THEN** the hero gains 1.7 times the offline experience of a hero without bonuses

#### Scenario: One second over the threshold

- **WHEN** a hero with a rate of 1 and no offline bonus returns after 61 seconds
- **THEN** 3.05 estimated kills pay 915 XP

### Requirement: Use the returning hero's stats and current account bonuses

The offline rate SHALL use the hero's saved rank, attributes, equipment and sigils with the account's current Soulforge levels and Hearthstone. Apply the same rate to the whole absence. Pay any accumulated Power Core ranks after calculating XP.

#### Scenario: Another hero improved the Hearthstone

- **WHEN** the Hearthstone reached Tier 2 midway through a one-hour absence and the returning hero has no other bonuses and a rate of 1
- **THEN** the full hour gets the 50% bonus and pays 81,000 XP

#### Scenario: A Power Core finished while away

- **WHEN** a P0 hero with a rate of 1 and no offline bonuses opens after one hour with a Core rank due
- **THEN** the hour pays 54,000 XP at P0 and then the hero receives the rank

### Requirement: What moves on while the game is closed

On opening an Act 1 hero, Quest SHALL also process real elapsed time for Power Cores, Deep missions, mercenaries and offers, and the Loom under each system's rules. Offline kills yield no items, Stormglass, zone victories or discoveries. An active dungeon waits. For a launched hero with Act 2 enabled, only the voyage moves forward, with no Act 1 offline XP (see [`vessel-act2`](../vessel-act2/spec.md)).

#### Scenario: Back after a night

- **WHEN** a hero in the middle of a dungeon is opened again after 8 hours
- **THEN** 8 hours of offline experience are credited and Deep missions that ended meanwhile have their results
- **AND** the hero stands in the same dungeon room, with the same items as before

### Requirement: Time the computer spends asleep

In Act 1, a gap of more than 60 seconds since the last autosave time check SHALL count in full as time away. Accumulate such gaps while the welcome or Time Vault is open. On credit, award offline XP, reset tick and autosave timers and save immediately outside debug mode. Queue the welcome during a real-time minigame. Power Cores and Deep missions catch up on the next eligible tick. The Loom and Voyage use their own clocks.

#### Scenario: Laptop closed for two hours

- **WHEN** the player closes a laptop with a hero in play and opens it again after 2 hours
- **THEN** 2 hours of offline experience are credited and the welcome-back message appears

#### Scenario: Asleep with the Time Vault open

- **WHEN** the computer sleeps for 2 hours while the Time Vault is open, and the player closes the Time Vault 5 minutes after waking it
- **THEN** 2 hours of offline experience are credited and the welcome-back message appears

#### Scenario: Short nap

- **WHEN** the computer sleeps for 20 seconds, right after an autosave
- **THEN** no offline experience is credited and the hero fights on

#### Scenario: Power Core due after sleep

- **WHEN** a Core finishes a cycle while the computer sleeps with a hero in play
- **THEN** the welcome reports the offline XP and the next eligible tick awards the rank separately

### Requirement: Welcome-back message

After offline XP, Quest SHALL show the full absence in hours and minutes, effective rate, combined offline bonus if positive, XP, levels gained and any Core ranks paid on load. Omit Deep and Loom activity. Ticks continue. Any key dismisses the message and has no other effect.

Known gap: The screen labels the entire bonus “Haven”, even when part or all of it came from Storm Sigils.

#### Scenario: Away longer than the cap

- **WHEN** a hero is opened after 10 days
- **THEN** the message says that the player was away for 240 hours, and the experience in it is worth 7 days

#### Scenario: Offline bonus from a sigil alone

- **WHEN** the hero has a 20% Offline XP sigil and no Hearthstone bonus
- **THEN** the effective rate is 30% and the bonus is 20% from the sigil

### Requirement: Leave play or recover from a sudden exit

Leaving a hero SHALL save progress under the rules in [`persistence`](../persistence/spec.md). Normal quit is from the roster (see [`character-roster`](../character-roster/spec.md)). Ctrl+C acts like C. A closed terminal, signal or crash does not trigger a final save. Progress since the last successful save is lost, normally at most 30 seconds. See [`diagnostics`](../diagnostics/spec.md) for terminal cleanup.

#### Scenario: Terminal window closed

- **WHEN** the player closes the terminal window 20 seconds after the last autosave, and nothing else was saved since
- **THEN** the progress of those 20 seconds is lost, and the time from the last autosave on counts as time away when the hero is opened again

### Requirement: What a random seed controls

Each tick SHALL use the caller's random source for chance outcomes. With identical initial state, actions, seed and clock readings the same sequence of ticks SHALL give the same results. Normal play uses fresh randomness. Tests and simulators can fix the seed. Loom, Deep, Power Cores and the timing of achievement messages can still differ if the real clock differs.

#### Scenario: Two runs with the same seed

- **WHEN** a simulator plays the same two hours of a new hero twice with the same seed
- **THEN** both runs have the same fights, drops, and discoveries

#### Scenario: The running game

- **WHEN** a player opens the same save twice
- **THEN** fights, drops and discoveries can differ between the two runs
