# Game Loop & Idle Progression Specification

## Purpose

The game loop is the heartbeat that advances every gameplay system on a fixed cadence while the hero battles automatically, so an idle player keeps making progress without input. It defines how often the world updates, what a single update does, what stops the updates, how the game persists itself and checks for updates in the background, how time spent away from the game is credited, and what happens when the game ends. It also says which chance results a random seed controls and which it does not, because the headless simulators and many tests run with a fixed seed.

## Requirements

### Requirement: Fixed-Cadence Tick Loop

The system SHALL advance gameplay in discrete ticks at a fixed interval of 100 milliseconds, giving a rate of at most 10 ticks per second, and each tick SHALL treat elapsed game time as exactly 0.1 seconds regardless of real wall-clock drift. A new tick SHALL only be processed once at least 100 milliseconds have passed since the previous tick ended. Late ticks SHALL NOT be made up, so a slow or stalled computer runs the game more slowly. The one exception is a Chrono Surge, which runs many ticks at once (see stormglass).

Some systems follow the real clock instead of counting ticks: the Loom, Deep missions, Power Cores, and the Act 2 voyage. Their own capabilities describe them.

#### Scenario: Steady progression at ten ticks per second

- **WHEN** the game is running normally and 100 milliseconds have elapsed since the last tick
- **THEN** exactly one tick is processed, advancing all active systems by 0.1 seconds of game time
- **AND** roughly 10 ticks are processed over one real second of steady play

#### Scenario: No tick before the interval elapses

- **WHEN** fewer than 100 milliseconds have passed since the previous tick
- **THEN** no new tick is processed and game state is left unchanged until the interval is reached

#### Scenario: A stall is not made up

- **WHEN** the computer stalls and 3 seconds pass between two ticks
- **THEN** one tick is processed, worth 0.1 seconds of game time, and the missed ticks are not run later

### Requirement: Single-Tick System Advancement

The system SHALL, on each tick, advance the active systems in this order:

1. Bring the Haven and Storm Sigil bonuses up to date.
2. Let the computer opponent of an open challenge think, then roll for finding a new challenge. A Chrono Surge skips the roll.
3. Bring the hero's stats and maximum HP up to date.
4. Move an active dungeon run forward.
5. Move the Loom forward.
6. Move an active fishing session forward. If there is one, the tick ends here.
7. Fight: attacks, HP recovery, and everything a kill brings, such as experience, items, and finding a dungeon or a fishing spot.
8. Bring in the next enemy when there is none and the hero is not recovering HP.
9. Count play time.
10. Roll for finding the Haven, then for finding the Soulforge.
11. Move Deep missions forward, and open the zones that a Breakthrough or a completed Woven Pattern has unlocked.
12. Grant Prestige Ranks from Power Cores.
13. Open the pop-up for new achievements when it is due (see achievements).

In a dungeon, step 8 SHALL bring in an enemy only in a combat, elite, or boss room that is not cleared yet.

Known gap: two changes to the hero count late today: an item put on in a Treasure room (see items), and the bonuses of God Items after a hero is loaded (see god-items).

#### Scenario: Idle combat tick with no enemy present

- **WHEN** a tick runs outside a dungeon while no fishing session is active and the hero has no current enemy and is not regenerating
- **THEN** a new enemy is spawned for the current zone so battling can continue

#### Scenario: Dungeon room without a fight

- **WHEN** a tick runs while the hero stands in a dungeon's entrance, in a treasure room, or in a cleared room
- **THEN** no enemy appears

#### Scenario: Bonuses stay current

- **WHEN** a tick runs
- **THEN** the hero's derived stats and maximum HP are recomputed from current equipment, attributes, and active bonuses before combat is resolved

### Requirement: Play-Time Accounting

The system SHALL count ticks and credit one second of accumulated play time for every 10 ticks processed, resetting the running tick count to zero each time a second is credited. Ticks spent fishing and ticks run by a Chrono Surge SHALL count too, so play time measures game time and not time on the clock.

#### Scenario: One second credited every ten ticks

- **WHEN** 10 ticks have been processed since the last second was credited
- **THEN** total play time increases by exactly 1 second and the tick counter resets to zero

### Requirement: Experience comes from deeds, not from waiting

The system SHALL NOT grant experience for the passing of ticks. While the game runs, experience SHALL come only from defeated enemies and from the other deeds that the character-progression capability lists. That capability also owns the amounts and how experience turns into levels. Time away from the game is credited separately (see the offline progression requirement below).

#### Scenario: Defeating an enemy grants experience

- **WHEN** an enemy is defeated during a combat tick
- **THEN** the hero gains the experience in that same tick, together with any levels it pays for

#### Scenario: Idle tick without a kill grants nothing

- **WHEN** a tick resolves combat but no enemy dies
- **THEN** the hero's experience total is unchanged

### Requirement: Fishing And Combat Are Mutually Exclusive

The system SHALL, when a fishing session is active during a tick, advance the fishing session and skip automatic combat for that tick, still accounting play time and crediting any passive rewards produced earlier in the tick. Everything that comes later in the tick order SHALL wait until the session is over: HP recovery, finding the Haven or the Soulforge, the results of Deep missions, Prestige Ranks from Power Cores, and the pop-up for new achievements. Deep missions and Power Cores follow the real clock, so the wait costs them nothing.

#### Scenario: Active fishing suspends combat

- **WHEN** a tick runs while a fishing session is active
- **THEN** the fishing session is advanced and combat is not processed for that tick
- **AND** play time is still accounted for the tick

#### Scenario: A Deep mission ends during fishing

- **WHEN** a Deep mission reaches its end time while the hero is fishing
- **THEN** its result arrives with the first tick after the fishing session

### Requirement: What stops the ticks

The system SHALL keep ticking while menus, system screens, challenges, and messages are open, so the hero fights on behind them. There is no pause key. Only these SHALL stop the ticks:

- The two Storm Leviathan messages, one for an encounter and one for a failed catch. The game waits until the player closes the message with Enter. Autosaves go on meanwhile.
- The start screen and the screens for creating, renaming, or deleting a hero, because no hero is in play.
- An Act 2 voyage. While Act 2 is switched on, a hero that has launched the Vessel is on the voyage, and no ticks run for that hero (see vessel-act2).
- A computer that sleeps, or a program that the operating system has suspended (see "Time the computer spends asleep" below).

#### Scenario: Fighting goes on behind a screen

- **WHEN** the player keeps the Haven screen open for one minute
- **THEN** the ticks of that minute run as usual, and the hero gains experience and items meanwhile

#### Scenario: A Storm Leviathan message holds the game

- **WHEN** the message for a Storm Leviathan encounter is open for one minute
- **THEN** no tick runs in that minute
- **AND** the game goes on when the player presses Enter

### Requirement: Periodic Autosave

The system SHALL persist all game and account state to disk on a recurring interval of 30 seconds, counted from the last autosave. Saves made for other reasons do not postpone it; the persistence capability lists them. On each autosave the system SHALL synchronize the recorded last-save timestamp to the current time so that active play is not later mistaken for offline time, and SHALL avoid starting a new background save while a previous one is still running. Autosave file writes SHALL be suppressed in debug mode. During an Act 2 voyage the autosave SHALL write only the voyage.

#### Scenario: Autosave fires every thirty seconds

- **WHEN** 30 seconds have elapsed since the last autosave and the game is not in debug mode
- **THEN** state is written to disk in the background and the recorded last-save timestamp is updated to the current time

#### Scenario: Overlapping saves are avoided

- **WHEN** an autosave interval elapses but the previous background save has not finished
- **THEN** this autosave is skipped, and the next one is due 30 seconds later

### Requirement: Periodic Update Check

The system SHALL check for a newer release in the background on a jittered recurring interval centered on 15 minutes with a plus-or-minus 5 minute jitter, producing an effective interval uniformly distributed between 10 and 20 minutes. The system SHALL re-randomize the interval after each check, and SHALL NOT start a new check while one is already in flight or after an update has already been found.

The first check SHALL start as soon as the program starts, for the start screen, and another one as soon as a hero is opened. After an update has been found, the checks stop until a hero is opened again. A failed check SHALL NOT be repeated early: the next one comes when the interval has passed. No further checks start during an Act 2 voyage. The self-update capability owns what a check reports.

#### Scenario: Jittered background check

- **WHEN** the current jittered interval (between 10 and 20 minutes) has elapsed, no check is currently running, and no update has yet been found
- **THEN** a new background update check is started and the next interval is re-randomized within the 10 to 20 minute range

#### Scenario: A check fails

- **WHEN** an update check fails because there is no network
- **THEN** the game goes on, and the next check starts 10 to 20 minutes after the failed one started

### Requirement: Offline Progression

The system SHALL, when a hero is opened more than 60 seconds after its last save, credit experience for the time elapsed since the recorded last-save timestamp. Time on the start screen and time spent with another hero count as time away. Elapsed time SHALL be capped at 7 days (604800 seconds). The system SHALL simulate kills at an estimated rate of one kill every 5 seconds reduced to 25 percent of the online rate, award the average per-kill experience (equivalent to 300 ticks) scaled by the hero's passive rate for each simulated kill, and increase the result by the offline-experience percentages of the Haven's Hearthstone and of the Storm Sigils, added together. The rate SHALL be the one the hero had at the last save: Prestige Ranks that Power Cores granted meanwhile are added afterwards. It SHALL then apply the resulting experience with normal leveling and reset the last-save timestamp to the current time. If the elapsed time is 60 seconds or less, or the clock shows an earlier time than the last save, no experience SHALL be granted. Save files that are replaced during play, for example by a restore, credit nothing either (see time-vault).

#### Scenario: Away for an hour

- **WHEN** the game is reopened after being closed for 1 hour
- **THEN** offline experience is credited as (3600 ÷ 5) × 0.25 simulated kills times the average per-kill experience times the passive rate and any offline bonus, and the hero levels up accordingly

#### Scenario: Long absence is capped at seven days

- **WHEN** the game is reopened after being closed for 14 days
- **THEN** offline progress is credited as though only 7 days had elapsed

#### Scenario: Reopening immediately grants nothing

- **WHEN** a hero is opened 60 seconds or less after its last save
- **THEN** no offline experience is granted and no levels are gained

#### Scenario: Two bonuses are added together

- **WHEN** the Hearthstone gives +50 percent offline experience and the Storm Sigils give +20 percent
- **THEN** the hero gains 1.7 times the offline experience of a hero without bonuses

### Requirement: What moves on while the game is closed

When a hero is opened, the system SHALL also bring the systems that follow the real clock up to date: Power Cores (see power-cores), Deep missions with the mercenaries and the mission pool (see deep), the Loom (see loom), and an Act 2 voyage (see vessel-act2). Nothing else SHALL move on while the game is closed: the hero finds no items, earns no Stormglass, clears no zones, and discovers nothing. A dungeon run waits where the hero left it.

#### Scenario: Back after a night

- **WHEN** a hero in the middle of a dungeon is opened again after 8 hours
- **THEN** 8 hours of offline experience are credited and Deep missions that ended meanwhile have their results
- **AND** the hero stands in the same dungeon room, with the same items as before

### Requirement: Time the computer spends asleep

While a hero is in play, the system SHALL notice when the computer has slept or the operating system has suspended the program: more than 60 seconds have then passed since the last autosave. It SHALL credit that time as offline experience by the rules above, show the welcome-back message, and save at once. Power Cores and Deep missions follow the real clock and catch up with the next tick, and `loom` says what the Loom gains. An Act 2 voyage follows the real clock and needs none of this.

Time asleep that is noticed while the welcome-back message or the Time Vault is open SHALL be credited when it closes.

Known gap: that time is lost today when the welcome-back message or the Time Vault stays open until the next autosave.

#### Scenario: Laptop closed for two hours

- **WHEN** the player closes a laptop with a hero in play and opens it again after 2 hours
- **THEN** 2 hours of offline experience are credited and the welcome-back message appears

#### Scenario: Short nap

- **WHEN** the computer sleeps for 20 seconds, right after an autosave
- **THEN** nothing is credited and the hero fights on

### Requirement: Welcome-back message

The system SHALL show a message whenever offline experience was credited. It SHALL list the time away, the offline rate in percent, the offline bonus in percent if there is one, the experience gained, the levels gained if any, and the Prestige Ranks from Power Cores if any. The time away SHALL be the full time, even when only 7 days of it were credited. The message does not list what happened in the Deep or the Loom. Any key SHALL close it and do nothing else. The hero fights on behind it.

#### Scenario: Away longer than the cap

- **WHEN** a hero is opened after 10 days
- **THEN** the message says that the player was away for 240 hours, and the experience in it is worth 7 days

### Requirement: Leaving the game and sudden ends

The system SHALL save everything when the player leaves a running hero (see persistence), and the player SHALL be able to end the program only from the start screen (see character-roster). It SHALL NOT save when it is ended in another way, such as closing the terminal window, a signal from the operating system, or a crash. All progress since the last save is then lost, which is normally at most 30 seconds. The diagnostics capability owns what happens to the terminal. Ctrl+C has no special meaning in the game: it counts as the C key.

#### Scenario: Terminal window closed

- **WHEN** the player closes the terminal window 20 seconds after the last autosave, and nothing else was saved since
- **THEN** the progress of those 20 seconds is lost, and the time from the last autosave on counts as time away when the hero is opened again

### Requirement: What a random seed controls

The system SHALL take every chance result of a tick from one source of random numbers that the caller supplies, so that two runs from the same starting state and the same seed give the same results. The running game SHALL supply a source that is seeded freshly every time. The headless simulators SHALL supply one with a fixed seed, and tests can do the same.

What follows the real clock can still differ: the Loom, Deep missions, Power Cores, and the moment when the pop-up for new achievements appears.

Known gap: some chance results do not follow the seed today. These are an enemy's name, its HP and damage (up to 10 percent up or down), the size and layout of a dungeon, and the quality and bonuses of the items in its treasure rooms. They also change how many random numbers a fight uses. Two runs with the same seed are therefore alike but not equal, and a check that plays the game has to leave room for the difference (see balance-verification).

#### Scenario: Two runs with the same seed

- **WHEN** a simulator plays the same two hours of a new hero twice with the same seed
- **THEN** both runs have the same fights, drops, and discoveries

#### Scenario: The running game

- **WHEN** a player opens the same save twice
- **THEN** the fights, drops, and discoveries that follow are different each time
