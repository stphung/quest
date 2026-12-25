# Power Cores — Passive PR Generation Specification

## Purpose

Define the Power Cores system: six passive generators that award Prestige Rank (PR) over real wall-clock time once unlocked. Each core unlocks at a specific Deep Layer milestone (the same layers that gate Fracture zones), produces PR at a fixed daily rate by completing discrete fill cycles, and accrues while the game is closed as well as while it runs. This capability owns the per-core rates, the unlock gates, the fill/grant timing, and the offline catch-up rules; The Deep is referenced only as the unlock source and Prestige Rank only as the output.

## Requirements

### Requirement: Six Power Cores With Fixed Generation Rates

The system SHALL define exactly six Power Cores, each with a fixed display name and a fixed Prestige-Rank-per-day (PR/day) generation rate, ordered by ascending rate. The rates SHALL be exactly:

| Power Core | Name | PR/day |
|------------|--------------|--------|
| I | Red Fault | 2 |
| II | Mirror Scar | 3 |
| III | Black Mouth | 5 |
| IV | Hollow Throne | 8 |
| V | Wailing Reach | 12 |
| VI | Origin Wound | 18 |

Each successive core's PR/day rate SHALL be greater than or equal to the preceding core's rate.

#### Scenario: Core roster and rates

- **WHEN** the set of Power Cores is enumerated
- **THEN** there are exactly six cores named Red Fault, Mirror Scar, Black Mouth, Hollow Throne, Wailing Reach, and Origin Wound
- **AND** their PR/day rates are 2, 3, 5, 8, 12, and 18 respectively
- **AND** the rates are non-decreasing from core I through core VI

### Requirement: Deep-Layer Unlock Gating

The system SHALL unlock each Power Core through a Deep Layer milestone, and only unlocked cores SHALL generate Prestige Rank. The mapping of Deep Layer to core SHALL be exactly: layer 3 → core I, layer 7 → core II, layer 12 → core III, layer 18 → core IV, layer 25 → core V, layer 30 → core VI. A core whose milestone has not been reached SHALL never grant PR, regardless of elapsed time.

#### Scenario: Core activates at its Deep Layer

- **WHEN** a Breakthrough clears the Deep Layer that unlocks a given Power Core
- **THEN** that Power Core becomes active and begins generating Prestige Rank passively

#### Scenario: Locked cores never generate

- **WHEN** a Power Core's unlock milestone has not been reached
- **THEN** no Prestige Rank is granted for that core even if a full fill duration or more has elapsed

### Requirement: Combined Maximum Passive Output

Combined passive Power Core output SHALL be the sum of the rates of the unlocked cores. With all six unlocked that is 48 PR/day (2 + 3 + 5 + 8 + 12 + 18), the most Power Cores can give. There is no separate limit: every completed cycle is paid, also after a long time away.

#### Scenario: All six cores active

- **WHEN** all six Power Cores are unlocked and generating
- **THEN** the total passive output is exactly 48 PR/day

#### Scenario: Partial unlock output

- **WHEN** only cores I and II are unlocked (2 PR/day and 3 PR/day)
- **THEN** the combined passive output is 5 PR/day

### Requirement: Fill-Cycle Accrual Model

The system SHALL grant Prestige Rank in whole units of one PR per completed fill cycle, where a core's fill duration in seconds equals 86400 divided by its PR/day rate. PR SHALL NOT accrue continuously or fractionally; a core grants nothing until at least one full fill duration has elapsed since its last grant. The per-core fill durations SHALL be:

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

### Requirement: First-Cycle Initialization On Unlock

The system SHALL treat a newly unlocked core (one with no recorded grant timestamp) by initializing its timer to the current time without granting Prestige Rank, so that the core's first PR is earned one full fill duration after activation rather than immediately. A missing or zero grant timestamp SHALL be interpreted as "never granted." When the Breakthrough finished while the game was closed, the first cycle SHALL start when a hero is next in play, not when the mission ended.

#### Scenario: First processing after unlock

- **WHEN** a core is processed for the first time after unlocking and has no prior grant timestamp
- **THEN** its grant timestamp is set to the current time
- **AND** no Prestige Rank is granted on that first processing
- **AND** the change is persisted so the first cycle counts from the unlock moment

#### Scenario: Core unlocked while the game was closed

- **WHEN** the Layer 3 Breakthrough ended 10 hours before the player opens the game again
- **THEN** the Red Fault core gives its first Prestige Rank 12 hours after the hero is loaded, not 2 hours after

### Requirement: Multi-Cycle Batching And Remainder Carryover

The system SHALL award one Prestige Rank for each fill cycle that completed since a core's last grant, so that when several cycles elapse between processings they are all counted. After granting, the core's grant timestamp SHALL advance by exactly the duration of the completed cycles (fill duration multiplied by the number of completed cycles), preserving any leftover partial-cycle time toward the next grant.

#### Scenario: Multiple elapsed cycles counted individually

- **WHEN** three full fill durations have elapsed for an active core since its last grant
- **THEN** 3 Prestige Rank is granted in that processing
- **AND** the grant timestamp advances by three fill durations, carrying the remaining partial time forward

### Requirement: Offline Passive Accrual

The system SHALL accrue Power Core Prestige Rank while the game is closed and pay every cycle that completed, all at once, when a hero is next loaded, using the same fill-cycle math as live play. There SHALL be no minimum and no limit on the time away, while offline XP stops at 7 days. The welcome-back message SHALL show the total whenever that message appears (see the `game-loop` capability); otherwise the Prestige Rank is added without a message. Cycles that completed while the game was closed add no lines to the combat log.

#### Scenario: Grants applied on load after downtime

- **WHEN** a character with an active core is loaded after enough real time has passed for two fill cycles
- **THEN** 2 Prestige Rank is added on load
- **AND** the welcome-back message shows the total of 2, with no combat log line for each cycle

#### Scenario: A month away

- **WHEN** all six cores have just paid out and no hero is loaded for 30 days
- **THEN** 1,440 Prestige Rank is added on load, 48 for each of the 30 days

#### Scenario: Offline processing initializes an uninitialized core

- **WHEN** offline catch-up encounters an active core that has no prior grant timestamp
- **THEN** it sets the timestamp to the current time and grants no Prestige Rank for that core

### Requirement: Passive PR Applied To Prestige Rank

The system SHALL add each Power Core grant to the character's Prestige Rank using saturating addition (so the count never overflows), and after any grant occurs it SHALL recalculate prestige-derived bonuses and mark derived stats for refresh so subsequent combat reflects the higher Prestige Rank. A grant is not a prestige: it resets nothing, and the hero's lifetime prestige count stays the same.

#### Scenario: Prestige Rank increases and bonuses refresh

- **WHEN** one or more Power Cores grant Prestige Rank in a processing pass
- **THEN** the character's Prestige Rank increases by the total granted amount
- **AND** prestige bonuses are recalculated and derived stats are flagged for refresh

### Requirement: Core clocks belong to the account

Power Cores SHALL belong to the account, not to one hero. An unlocked core SHALL stay unlocked for every hero and through every prestige. Each core SHALL have one clock for the whole account, saved in `deep.json`, and SHALL pay a completed cycle only once, to the hero who is in play or being loaded at that moment. A prestige SHALL NOT stop or restart a clock. The `time-vault` capability describes what happens to the clocks when other save files are put in place.

#### Scenario: Two heroes on one account

- **WHEN** all six cores paid out 24 hours ago, and the player loads hero A and right after that hero B
- **THEN** hero A gains 48 Prestige Rank
- **AND** hero B gains nothing for those 24 hours

#### Scenario: Prestige in the middle of a cycle

- **WHEN** the Red Fault core is 6 hours into its 12-hour cycle and the hero prestiges
- **THEN** the core still pays 1 Prestige Rank 6 hours later

### Requirement: Cores follow real time only

Power Cores SHALL measure real time only, so a Chrono Surge (see the `stormglass` capability) SHALL NOT speed them up. Grants SHALL wait while the hero is fishing and while a Storm Leviathan window is open. The clocks keep running in the meantime, so every cycle that came due is paid right afterwards and nothing is lost.

#### Scenario: Cycle completes while the hero is fishing

- **WHEN** a core's cycle completes during a fishing session
- **THEN** its Prestige Rank is granted as soon as the session is over

#### Scenario: Chrono Surge

- **WHEN** a core has 3 hours left and the player runs a 4-hour Chrono Surge
- **THEN** the core grants nothing for the surge and still has almost 3 hours left

### Requirement: Power Core display

Once The Deep is discovered, the Deep panel (shown on the main screen of larger terminals) SHALL list all six Power Cores with their PR/day. A locked core SHALL show the Deep Layer that unlocks it. An unlocked core SHALL show how full its cycle is and the time left until its next Prestige Rank. The panel SHALL also show the combined PR/day of the unlocked cores. Each Prestige Rank granted while a hero is in play SHALL add a combat log line and a ticker entry that name the core. The window that announces a new Fracture region (see the `deep` capability) SHALL name the core that was unlocked with it and its PR/day.

#### Scenario: Two cores unlocked

- **WHEN** cores I and II are unlocked
- **THEN** the panel shows a combined 5 PR/day and the progress of both cores
- **AND** it shows the other four as locked, with layers 12, 18, 25, and 30

#### Scenario: Grant while a hero is in play

- **WHEN** the Red Fault core completes a cycle during normal play
- **THEN** the combat log and the ticker each get one entry that names Red Fault
