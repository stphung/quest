# Power Cores and passive Prestige Ranks

## Purpose

Six Power Cores unlock as the account clears the Deep. Each awards Prestige Ranks (PR) at a fixed rate in real time, including time away from the game.

## Requirements

### Requirement: Six Power Cores and their daily rates

The six Power Cores SHALL have the following names and rates in Prestige Ranks per day, ordered from lowest to highest.

| Power Core | Name | PR/day |
|------------|--------------|--------|
| I | Red Fault | 2 |
| II | Mirror Scar | 3 |
| III | Black Mouth | 5 |
| IV | Hollow Throne | 8 |
| V | Wailing Reach | 12 |
| VI | Origin Wound | 18 |

#### Scenario: Core roster and rates

- **WHEN** the set of Power Cores is enumerated
- **THEN** there are exactly six cores named Red Fault, Mirror Scar, Black Mouth, Hollow Throne, Wailing Reach, and Origin Wound
- **AND** their PR/day rates are 2, 3, 5, 8, 12, and 18 respectively
- **AND** the rates are non-decreasing from core I through core VI

### Requirement: Deep Layers that unlock cores

Clearing Layers 3, 7, 12, 18, 25 and 30 in [`deep`](../deep/spec.md) SHALL unlock cores I, II, III, IV, V and VI respectively. A locked core SHALL grant no PR regardless of elapsed time.

#### Scenario: Core activates at its Deep Layer

- **WHEN** a Breakthrough clears the Deep Layer that unlocks a given Power Core
- **THEN** that Power Core becomes active and begins generating Prestige Rank passively

#### Scenario: Locked cores never generate

- **WHEN** a Power Core's unlock milestone has not been reached
- **THEN** no Prestige Rank is granted for that core even if a full fill duration or more has elapsed

### Requirement: Combined daily rate

The total rate SHALL be the sum of the unlocked cores’ rates. All six together produce 48 PR/day (2 + 3 + 5 + 8 + 12 + 18). The game SHALL pay every completed cycle, however long the player was away.

#### Scenario: All six cores active

- **WHEN** all six Power Cores are unlocked and generating
- **THEN** the total passive output is exactly 48 PR/day

#### Scenario: Partial unlock output

- **WHEN** only cores I and II are unlocked (2 PR/day and 3 PR/day)
- **THEN** the combined passive output is 5 PR/day

### Requirement: One rank per full cycle

A core SHALL grant exactly one whole PR per cycle of `86400 ÷ PR/day` seconds. An incomplete cycle pays nothing until it finishes.

| Power Core | PR/day | Fill duration |
|------------|--------|-----------------------|
| I | 2 | 43200 s (12 h) |
| II | 3 | 28800 s (8 h) |
| III | 5 | 17280 s (4.8 h) |
| IV | 8 | 10800 s (3 h) |
| V | 12 | 7200 s (2 h) |
| VI | 18 | 4800 s (~1.33 h) |

#### Scenario: Grant after a full fill cycle

- **WHEN** the wall-clock time elapsed since a core's last grant reaches or exceeds its fill duration
- **THEN** exactly 1 Prestige Rank is granted per completed cycle

#### Scenario: No grant before a full cycle

- **WHEN** the elapsed time since the last grant is less than the core's fill duration
- **THEN** no Prestige Rank is granted and the core's grant timestamp is unchanged

### Requirement: Start the first cycle on activation

A core with a missing or zero grant timestamp SHALL start its first cycle when the game first processes it. The game SHALL record the current time and award nothing until a full cycle elapses. A Breakthrough that finished while the game was closed activates its core when the next Act 1 hero plays.

#### Scenario: First processing after unlock

- **WHEN** a core is processed for the first time after unlocking and has no prior grant timestamp
- **THEN** its grant timestamp is set to the current time
- **AND** no Prestige Rank is granted on that first processing
- **AND** the change is persisted so the first cycle counts from that first check

#### Scenario: Core unlocked while the game was closed

- **WHEN** the Layer 3 Breakthrough ended 10 hours before the player opens the game again
- **THEN** the Red Fault core gives its first Prestige Rank 12 hours after the next Act 1 hero is loaded

### Requirement: Pay whole cycles and keep the remaining time

The game SHALL pay all full cycles since a core’s last grant together. It SHALL advance the core’s timestamp by exactly the duration of those cycles, keeping all leftover time toward the next cycle.

#### Scenario: Multiple elapsed cycles counted individually

- **WHEN** three full fill durations have elapsed for an active core since its last grant
- **THEN** 3 Prestige Rank is granted in that processing
- **AND** the grant timestamp advances by three fill durations, carrying the remaining partial time forward

#### Scenario: A partial cycle carries over

- **WHEN** Red Fault was last paid 38 hours ago
- **THEN** it awards 3 PR for 36 hours
- **AND** the next PR is due in 10 hours

### Requirement: Collect ranks on loading an Act 1 hero

When an Act 1 hero loads, the game SHALL pay all completed cycles at the same rate as during play, with no minimum time away or seven-day cap. Offline XP uses the previous rank. The welcome-back message SHALL include the PR total whenever it appears (see [`game-loop`](../game-loop/spec.md)). Otherwise the payment is silent. Offline grants SHALL add no ticker entries.

#### Scenario: Grants applied on load after downtime

- **WHEN** an Act 1 hero with an active core returns after two full cycles and sees the welcome-back message
- **THEN** 2 Prestige Rank is added on load
- **AND** the welcome-back message shows the total of 2, with no ticker entry for each cycle

#### Scenario: A month away

- **WHEN** all six cores have just paid out and no hero is loaded for 30 days
- **THEN** 1,440 Prestige Rank is added on load, 48 for each of the 30 days

#### Scenario: Offline processing initializes an uninitialized core

- **WHEN** offline catch-up encounters an active core that has no prior grant timestamp
- **THEN** it sets the timestamp to the current time and grants no Prestige Rank for that core

### Requirement: Apply ranks without resetting the hero

Each payment SHALL raise the hero’s Prestige Rank by the total earned, stopping at the largest representable rank to prevent overflow. The game SHALL recalculate prestige bonuses and refresh derived stats for subsequent combat. A payment SHALL leave the hero’s lifetime prestige count and all progress intact.

#### Scenario: Prestige Rank increases and bonuses refresh

- **WHEN** one or more Power Cores grant Prestige Rank in a processing pass
- **THEN** the character's Prestige Rank increases by the total granted amount
- **AND** prestige bonuses are recalculated and derived stats are flagged for refresh

### Requirement: Core clocks belong to the account

Each unlock and clock SHALL persist across prestige and character switches in the account’s `deep.json`. Prestige SHALL leave ongoing cycles untouched. The game SHALL pay a cycle only once, to the Act 1 hero in play or being loaded. A hero on the Voyage leaves it for the next Act 1 hero (see [`vessel-act2`](../vessel-act2/spec.md)). See [`time-vault`](../time-vault/spec.md) for replaced saves.

#### Scenario: Two heroes on one account

- **WHEN** all six cores paid out 24 hours ago, and the player loads Act 1 hero A and immediately switches to Act 1 hero B
- **THEN** hero A gains 48 Prestige Rank
- **AND** hero B gains nothing for those 24 hours

#### Scenario: Prestige in the middle of a cycle

- **WHEN** the Red Fault core is 6 hours into its 12-hour cycle and the hero prestiges
- **THEN** the core still pays 1 Prestige Rank 6 hours later

#### Scenario: A hero on the Voyage cannot collect

- **WHEN** a core has a completed cycle when the player opens a hero on the Voyage and then an Act 1 hero
- **THEN** only the Act 1 hero receives the payment

### Requirement: Cores follow real time only

Power Cores SHALL measure real time only, so a Chrono Surge (see the [`stormglass`](../stormglass/spec.md) capability) SHALL NOT speed them up. Grants SHALL wait while the hero is fishing and while a Storm Leviathan window is open. The clocks keep running in the meantime, so every cycle that came due is paid right afterwards and nothing is lost.

#### Scenario: Cycle completes while the hero is fishing

- **WHEN** a core's cycle completes during a fishing session
- **THEN** its Prestige Rank is granted as soon as the session is over

#### Scenario: Chrono Surge

- **WHEN** a core has 3 hours left and the player runs a 4-hour Chrono Surge
- **THEN** the core grants nothing for the surge and still has almost 3 hours left

### Requirement: Power Core display

After the Deep is discovered, its panel on larger terminals SHALL list each core’s PR/day and the combined rate of unlocked cores. Locked cores SHALL show their required Layer. Active cores SHALL show cycle progress and time left or “Ready” when due.

Known gap: With 1–59 seconds left, the panel adds a minute. At 30 seconds it shows `1m 30s`. The core still pays on time.

#### Scenario: Two cores unlocked

- **WHEN** cores I and II are unlocked
- **THEN** the panel shows a combined 5 PR/day and the progress of both cores
- **AND** it shows the other four as locked, with layers 12, 18, 25, and 30

#### Scenario: Final minute of a cycle

- **WHEN** a core has 30 seconds left
- **THEN** the countdown shows 30 seconds remaining

### Requirement: Announce unlocks and payments

The window announcing a new Fracture region SHALL name the newly unlocked core and its daily rate (see [`deep`](../deep/spec.md)). Each PR awarded in ordinary play SHALL add a ticker entry naming the core. Chrono Surge skips the individual entries even if a cycle completes in real time during the surge.

#### Scenario: Grant while a hero is in play

- **WHEN** the Red Fault core completes a cycle during normal play
- **THEN** the ticker gets one entry that names Red Fault

#### Scenario: First core unlock

- **WHEN** the game announces the Red Fault region after the Layer 3 Breakthrough
- **THEN** the announcement names the Red Fault core and its 2 PR per day
