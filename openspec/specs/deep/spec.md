# The Deep — Mercenary Expeditions Specification

## Purpose

The Deep is an endgame system, found at prestige rank 15 or higher, in which the player hires a company of mercenaries and sends them on missions down through the numbered Layers of a vast underground structure. Missions take real hours or days and keep running while the game is closed. Clearing Layers with Breakthrough missions opens Fracture zones, Power Cores, and higher guild ranks, and Layer 30 holds the Gateway that leads to later endgame content. This capability governs discovery, Layers, missions, mercenaries, Warband Marks (the currency of the Deep), guild rank, and what each Layer unlocks.

## Requirements

### Requirement: Discovery Gate and Starter Setup

The system SHALL keep The Deep undiscovered and inaccessible until the player defeats the last boss of Zone 11 (the Avatar of Infinity, in the subzone The Endless) for the first time while at prestige rank 15 or higher. Discovery SHALL be a deterministic consequence of that boss kill, with no per-tick random roll. On discovery the system SHALL announce The Deep in a window, mark it discovered, create a starter roster of 3 Common-quality mercenaries (one Vanguard, one Scout, and one Medic), create the first mission offers and the first recruits, and grant 50 Warband Marks. No mission is started for the player.

#### Scenario: Endless killed below the prestige gate

- **WHEN** the player defeats the last boss of Zone 11 while below prestige rank 15
- **THEN** The Deep remains undiscovered and no roster, missions, or marks are created

#### Scenario: First qualifying Endless kill

- **WHEN** the player defeats the last boss of Zone 11 for the first time at prestige rank 15 or higher and The Deep is not yet discovered
- **THEN** The Deep is marked discovered, and the player has 50 Warband Marks, mission offers on Layer 1, and 3 recruits to choose from
- **AND** the 3 starter mercenaries are all available, because no mission is running

#### Scenario: Already discovered

- **WHEN** the last boss of Zone 11 is defeated again after The Deep is already discovered
- **THEN** discovery does not run a second time and the existing roster, marks, and pools are left unchanged

### Requirement: Cross-Prestige Persistence and Generations

The system SHALL keep all Deep state across prestige resets: mercenaries, active missions, uncollected results, mission offers, recruits, Warband Marks, guild rank, Layer clears, familiarity (how well each Layer is known), and infrastructure. None of it is wiped when the player prestiges. All of it SHALL belong to the account and be saved in one file, `deep.json`. Every hero therefore uses the same guild, and once The Deep is discovered any hero can open it, whatever their prestige rank. On each prestige the system SHALL only advance the generation counter and add a generation record to that file. A record holds the account's totals up to that moment, because the totals are never reset. Records are not shown in the game.

Known gap: after a prestige, The Deep opens with a farewell window today that lists every mercenary as fallen or retired. They are all still there.

#### Scenario: Prestige preserves operational state

- **WHEN** the player prestiges after building up mercenaries, marks, and cleared Layers
- **THEN** the roster, Warband Marks, cleared Layers, familiarity, and infrastructure all carry forward unchanged

#### Scenario: Generation advance on prestige

- **WHEN** a prestige occurs
- **THEN** the generation counter increments, a generation record (Marks earned, missions completed, mercenaries lost, deepest Layer cleared, and whether the Gateway is open) is appended, and the record history retains at most the 10 most recent generations

#### Scenario: A second hero uses the same guild

- **WHEN** a hero at prestige rank 0 is loaded on an account that has already discovered The Deep
- **THEN** that hero can open The Deep and finds the same mercenaries, Warband Marks, and running missions

### Requirement: Layer Frontier, Clearing, and Tiers

The system SHALL model The Deep as 1-based numbered Layers grouped into tiers: The Shallows (1–3), The Warrens (4–7), The Hollows (8–12), The Sunken Reach (13–18), The Abyss (19–25), and The Void (26+, with no last Layer). A Layer SHALL be cleared only by completing a successful Breakthrough mission on it, which also updates the deepest-Layer-reached marker (the deepest Layer cleared so far). The frontier SHALL be the first uncleared Layer, or deepest-reached + 1 when all reached Layers are cleared. Clearing Layer 18 SHALL additionally grant Layer 19 at least Mapped (25) familiarity without lowering any higher existing value.

#### Scenario: Breakthrough clears a Layer

- **WHEN** a Breakthrough mission on the frontier Layer resolves as a Success
- **THEN** that Layer is marked cleared and, if it is deeper than any before, the deepest-Layer-reached marker is raised to it

#### Scenario: Frontier is the first uncleared Layer

- **WHEN** Layers 1 and 2 are cleared and Layer 3 is not
- **THEN** the frontier is Layer 3, and Construction is only offered on Layers 1 and 2

#### Scenario: Abyss entry bonus

- **WHEN** Layer 18 is cleared
- **THEN** Layer 19's familiarity is raised to at least 25 (Mapped) unless it was already higher

### Requirement: Guild Rank Progression and Capacity

The system SHALL define five guild ranks, each fixing the roster capacity, the base concurrent-mission cap, and the Layer breakthrough required to unlock it: Rank 1 Freelancers (roster 5, 1 concurrent, no requirement), Rank 2 Company (7, 2, Layer 3), Rank 3 Battalion (9, 2, Layer 7), Rank 4 Legion (12, 3, Layer 13), Rank 5 Vanguard (15, 4, Layer 19). Upgrading SHALL cost 200 Warband Marks (1→2), 500 (2→3), 1200 (3→4), or 3000 (4→5), and SHALL be rejected (with marks untouched) when at max rank, when the required Layer is not cleared, or when marks are insufficient. As an early bonus, a Rank 1 guild that has cleared Layer 3 SHALL gain one extra concurrent-mission slot (effective cap 2) before formally reaching Rank 2. New limits SHALL apply at once. A higher rank also brings better recruits, but recruits already on offer SHALL stay as they are until the next refresh.

#### Scenario: Valid guild upgrade

- **WHEN** a Rank 1 guild has cleared Layer 3 and holds at least 200 Warband Marks and requests an upgrade
- **THEN** the rank becomes Rank 2, 200 marks are deducted, and roster capacity and concurrent-mission cap rise to their Rank 2 values

#### Scenario: Upgrade blocked by unmet Layer requirement

- **WHEN** a Rank 1 guild attempts to upgrade without Layer 3 cleared
- **THEN** the upgrade is rejected with a Layer-requirement error and no marks are spent

#### Scenario: Early concurrency bonus at Rank 1

- **WHEN** a Rank 1 guild has cleared Layer 3
- **THEN** its effective concurrent-mission limit is 2 instead of the base 1

### Requirement: Mercenary Roster, Archetypes, and Injuries

The system SHALL populate the roster with mercenaries of five archetypes whose base (Power, Resilience, Expertise) stats are Vanguard (14,12,4), Scout (8,10,12), Arcanist (10,6,14), Medic (6,14,10), and Saboteur (10,8,12). A mercenary's effective Power SHALL be its Power + (level−1)×3, and its effective Resilience SHALL be its Resilience + (level−1)×2. Power decides how missions end and Resilience lowers the chance of being hurt. Expertise is shown to the player but changes no result. An injured mercenary cannot be sent on a mission. An injury SHALL last a random 8–12 hours of wall-clock time and heal on its own, also while the game is closed, so an injured roster can never soft-lock. Mercenaries cannot be dismissed.

#### Scenario: Effective power scales with level

- **WHEN** a Vanguard with Power 14 reaches level 3
- **THEN** its effective Power is 14 + (3−1)×3 = 20

#### Scenario: Injured mercenary recovers on wall-clock time

- **WHEN** a mercenary is injured with a recovery time and that wall-clock time later passes
- **THEN** the mercenary returns to Available status without needing any mission to run

### Requirement: Mercenary quality and promotion

Every mercenary SHALL have a quality: Common, Uncommon, Rare, or Elite. Quality SHALL add points to the archetype's base stats, with extra points for the archetype's main stats:

| Quality | Added to all three stats | Extra for main stats |
|---|---|---|
| Common | 0 | 0 |
| Uncommon | 2 | 2 |
| Rare | 4 | 2 |
| Elite | 8 | 4 |

The main stats are Power and Resilience for a Vanguard, Resilience and Expertise for a Scout or a Medic, and Expertise for an Arcanist or a Saboteur. When a mercenary is created, each stat SHALL then vary at random by up to 10% either way, rounded to a whole number and never below 1.

The player SHALL be able to promote a mercenary one quality at a time, after confirming it. The mercenary gains the difference between the two rows above. A promotion SHALL be refused, at no cost, unless all of these are met:

| Promotion to | Missions completed in total | Guild rank | Cost in Warband Marks |
|---|---|---|---|
| Uncommon | 3 | 2 | 160–260 |
| Rare | 6 | 3 | 260–400 |
| Elite | 12 | 4 | 400–600 |

The cost SHALL be fixed for each mercenary and quality, in steps of 5, so waiting does not change it. A mercenary can be promoted while injured or on a mission.

#### Scenario: Promotion raises the stats

- **WHEN** a Common Vanguard with Power 14, Resilience 12, and Expertise 4 is promoted to Uncommon
- **THEN** its stats become 18, 16, and 6

#### Scenario: Promotion refused by guild rank

- **WHEN** a Common mercenary has completed 3 missions but the guild is Rank 1
- **THEN** the promotion is refused and no Warband Marks are spent

### Requirement: Mercenary levels

A mercenary SHALL start at level 1 and gain levels only by completing missions. Every squad member who is not lost SHALL be credited with one completed mission, whatever the mission type and outcome. A mercenary at level N SHALL reach level N+1 on its (3+2N)th completed mission, counted since it joined: level 2 on the 5th, level 3 on the 7th, level 4 on the 9th, and so on. There is no maximum level.

#### Scenario: First level

- **WHEN** a level 1 mercenary completes its 5th mission, and all five were Supply Runs
- **THEN** it reaches level 2, which adds 3 to its effective Power and 2 to its effective Resilience

#### Scenario: A failed mission still counts

- **WHEN** a squad member is injured in a mission that ends in Failure
- **THEN** that mission still counts as one of its completed missions

### Requirement: Recruit pool and hiring

The system SHALL offer a pool of recruits the player can hire for Warband Marks. The guild rank at the moment the pool is drawn up SHALL decide how many there are, their quality, and their archetypes:

| Guild rank | Recruits | Common | Uncommon | Rare | Elite | Archetypes |
|---|---|---|---|---|---|---|
| 1 | 3 | 100% | 0% | 0% | 0% | Vanguard, Scout, Medic |
| 2 | 4 | 60% | 40% | 0% | 0% | the same and Arcanist |
| 3 | 4 | 30% | 50% | 20% | 0% | all five |
| 4 | 5 | 0% | 40% | 50% | 10% | all five |
| 5 | 5 | 0% | 20% | 50% | 30% | all five |

Each archetype open to that rank SHALL be equally likely. A recruit SHALL cost 50–80 Marks if Common, 80–130 if Uncommon, 130–200 if Rare, and 200–300 if Elite, rounded to the nearest 5. The pool SHALL be replaced once it is 24 hours old, and at once when its last recruit is hired. Hiring SHALL be refused when the roster is full, not counting lost mercenaries, or when the player has too few Marks.

#### Scenario: Rank-gated archetype availability

- **WHEN** the guild is Rank 1
- **THEN** the recruit pool contains only Vanguard, Scout, and Medic candidates

#### Scenario: Hiring the last recruit

- **WHEN** the player hires the last recruit in the pool
- **THEN** a new pool of recruits appears at once

#### Scenario: Full roster

- **WHEN** a Rank 1 guild already has 5 mercenaries and the player tries to hire another
- **THEN** nobody is hired and no Warband Marks are spent

### Requirement: Mission Types, Power Thresholds, Durations, and Familiarity

The system SHALL offer six mission types:

| Mission type | Risk to the squad | What it does |
|---|---|---|
| Supply Run | none | earns Marks |
| Construction | none | builds one piece of infrastructure |
| Recon | low | earns Marks and familiarity |
| Expedition | medium | earns the most Marks |
| Breakthrough | high | clears the frontier Layer |
| Gateway Expedition | high | opens the Gateway at Layer 30 |

Each mission SHALL carry a recommended squad Power from this table. A Gateway Expedition uses the Breakthrough value.

| Layer | Supply Run and Construction | Recon | Expedition | Breakthrough |
|---|---|---|---|---|
| 1 | 10 | 15 | 20 | 25 |
| 2 | 15 | 20 | 30 | 40 |
| 3 | 20 | 30 | 40 | 55 |
| 4 | 25 | 40 | 55 | 75 |
| 5 | 30 | 50 | 70 | 95 |
| 6 | 40 | 60 | 85 | 115 |
| 7 | 50 | 75 | 100 | 130 |
| 8 | 55 | 85 | 115 | 155 |
| 9 | 65 | 100 | 135 | 180 |
| 10 | 75 | 115 | 155 | 205 |
| 11 | 85 | 130 | 175 | 230 |
| 12 | 95 | 145 | 195 | 260 |
| 13 | 110 | 165 | 220 | 295 |
| 14 | 125 | 185 | 250 | 330 |
| 15 | 140 | 210 | 280 | 370 |
| 16 | 155 | 230 | 310 | 410 |
| 17 | 170 | 255 | 340 | 450 |
| 18 | 185 | 280 | 370 | 495 |
| 19 | 155 | 230 | 310 | 410 |
| 20 | 165 | 250 | 335 | 445 |
| 21 | 180 | 270 | 360 | 480 |
| 22 | 195 | 290 | 390 | 520 |
| 23 | 210 | 320 | 425 | 565 |
| 24 | 235 | 350 | 470 | 625 |
| 25 | 265 | 395 | 525 | 700 |

For Layers 26 and deeper, with n = Layer−25, the four columns SHALL be 265+25n, 395+35n, 525+45n, and 700+60n.

The base duration in hours SHALL depend on the tier:

| Tier | Supply Run | Recon | Construction | Expedition | Breakthrough |
|---|---|---|---|---|---|
| The Shallows | 1 | 1 | 2 | 3 | 4 |
| The Warrens | 2 | 3 | 6 | 9 | 12 |
| The Hollows | 3 | 5 | 10 | 15 | 20 |
| The Sunken Reach | 4 | 6 | 12 | 18 | 24 |
| The Abyss | 5 | 8 | 16 | 24 | 32 |
| The Void | 6 | 10 | 20 | 30 | 40 |

A Gateway Expedition SHALL always last 72 hours. Squad Power SHALL NOT change a mission's duration.

Each Layer SHALL have a familiarity from 0 to 100, which shortens missions and raises Mark rewards on that Layer:

| Band | Familiarity | Mission duration | Marks |
|---|---|---|---|
| Unknown | 0–24 | no change | no change |
| Mapped | 25–49 | −15% | no change |
| Familiar | 50–74 | −30% | ×1.10 |
| Mastered | 75–100 | −45% | ×1.25 |

Completing a mission SHALL grant familiarity on its Layer, whatever the outcome: Supply Run 2, Recon 5, Construction 5, Expedition 15, Breakthrough 15, and Gateway Expedition 15, capped at 100. Familiarity never falls.

#### Scenario: Effective duration combines modifiers

- **WHEN** a mission runs on a Layer with an Outpost (−25%) and Familiar (−30%) familiarity, and 5 shallower Layers have a Bridge (−2% each)
- **THEN** its base tier duration is multiplied by 0.75, 0.70, and 0.90
- **AND** a Gateway Expedition stays fixed at 72 hours regardless of any modifier

#### Scenario: Familiarity accrues and caps

- **WHEN** a Layer at familiarity 95 completes an Expedition (+15)
- **THEN** its familiarity becomes 100 (capped), not 110

#### Scenario: Void power threshold scaling

- **WHEN** a Breakthrough is offered on Layer 26
- **THEN** its recommended squad Power threshold is 700 + 60×1 = 760

### Requirement: Mission offers and their refresh

The system SHALL offer missions only in the offer window: the frontier Layer and the two Layers before it, or fewer when the frontier is Layer 1 or 2. Every Layer in the window, the frontier included, SHALL offer one Supply Run, one Recon, and one Expedition. Every cleared Layer in the window SHALL also offer one Construction for each infrastructure type it still lacks. The frontier SHALL offer one Breakthrough, except where the Gateway Expedition takes its place (see "The Gateway at Layer 30"). A Layer that has left the window has no offers, so infrastructure it still lacks can no longer be built.

An offer's cost, recommended Power, and duration SHALL be set when the offer appears. The list SHALL be topped up as soon as an offer is taken or the frontier moves. A Supply Run, Recon, Expedition, Breakthrough, or Gateway Expedition is offered again as soon as it is launched, so the same mission can run twice at the same time. A Construction SHALL NOT be offered again while the same piece is being built. All offers SHALL be drawn up again every 6 hours, which brings their durations up to date.

Each offer SHALL recommend one archetype, picked at random from those that suit the tier. Following the advice changes no result.

Known gap: a Construction is offered again at once today. Launching it a second time costs the full price and adds nothing. While a Construction runs, the game also saves all its files on every tick, ten times a second.

#### Scenario: Offers right after discovery

- **WHEN** The Deep has just been discovered
- **THEN** there are 4 offers, all on Layer 1: a Supply Run, a Recon, an Expedition, and a Breakthrough

#### Scenario: Offers with two cleared Layers behind the frontier

- **WHEN** the frontier is Layer 5, and Layers 3 and 4 have no infrastructure
- **THEN** there are 18 offers: a Supply Run, a Recon, and an Expedition on each of Layers 3, 4, and 5, four Constructions on each of Layers 3 and 4, and one Breakthrough on Layer 5

#### Scenario: A Layer leaves the offer window

- **WHEN** Layer 3 has no Bridge and Layer 5 is cleared, so the frontier becomes Layer 6
- **THEN** Layer 3 has no more offers, and its Bridge can no longer be built

### Requirement: Infrastructure Construction

The system SHALL allow up to four distinct infrastructure types to be built, one of each, on a cleared Layer while it is in the offer window, persisting across prestiges: Outpost (−25% mission duration on that Layer), Supply Cache (Supply Runs on that Layer yield +75% Marks), Watchtower (grants +40 familiarity immediately on build), and Bridge (−2% mission duration on every deeper Layer, adding up to −30% at 15 Bridges). A piece SHALL be added when its Construction mission ends. Build costs in Warband Marks SHALL scale with Layer depth: Outpost 85+6×Layer, Supply Cache 110+7×Layer, Watchtower 100+6×Layer, Bridge 140+7×Layer. Building SHALL be rejected if the Layer is not cleared or if that infrastructure type is already present.

#### Scenario: Watchtower grants familiarity on build

- **WHEN** the Construction of a Watchtower ends on a cleared Layer at familiarity 30
- **THEN** the infrastructure is recorded and that Layer's familiarity rises to 75: 5 for the mission and 40 for the Watchtower

#### Scenario: Build rejected on uncleared Layer

- **WHEN** a Layer has not been cleared
- **THEN** no Construction is offered there and no infrastructure can be added

#### Scenario: No duplicate infrastructure

- **WHEN** a Layer already has an Outpost
- **THEN** a second Outpost cannot be added to it

### Requirement: Squad Assignment and Mission Launch

The system SHALL let the player send a squad of 1 to 5 mercenaries, chosen from those who are Available. It SHALL reject the launch when the squad is empty, when the effective concurrent-mission limit is already reached, or when Warband Marks are insufficient for the launch cost. A squad below the recommended Power SHALL still be allowed to go: the screen shows the expected result, and the player decides. Launch costs SHALL be Supply Run 5+Layer, Recon 30+Layer, Expedition 80+3×Layer, Breakthrough/Gateway 300+25×Layer, and Construction equal to the infrastructure build cost. On launch the system SHALL deduct the cost, set each assigned mercenary to on-mission, and compute the mission's wall-clock end time from the duration on the offer. A launched mission cannot be called back.

Known gap: the squad screen says today that a Breakthrough on Layer 8 or deeper requires a Medic, which is not true.

#### Scenario: A weak squad can still be sent

- **WHEN** the player picks a squad with 10 effective Power for a Layer 1 Breakthrough, which recommends 25
- **THEN** the screen says the mission is likely to fail
- **AND** confirming spends 325 Warband Marks and starts the mission

#### Scenario: Launch rejected for too few Marks

- **WHEN** the player has 82 Warband Marks and tries to launch a Layer 1 Expedition, which costs 83
- **THEN** the launch is rejected, no Marks are spent, and the offer stays in the list

#### Scenario: Concurrent-mission limit enforced

- **WHEN** the number of active missions already equals the effective concurrent limit
- **THEN** any further launch is rejected with a concurrent-limit error

### Requirement: Wall-Clock Progression and Offline Resolution

The system SHALL run missions on real wall-clock time using UTC timestamps, so missions advance even while the game is closed. The live tick SHALL NOT simulate mission progress; it SHALL only detect completed missions by comparing the current time to each mission's end time. When a hero is loaded, the system SHALL resolve every mission that finished while the game was closed, by the same rules as during play, and bring the mission offers and recruits up to date. Completed missions SHALL move into a pending-results queue for the player to review, and the warband log SHALL retain at most the 10 most recent mission outcomes.

Known gap: the mission screen counts down to a check-in event today, and none ever comes. Such events, in which the player makes a choice part-way through a mission, are written but not connected.

#### Scenario: Mission completes while game is closed

- **WHEN** a mission's end time passed while the game was not running and the game is reopened
- **THEN** offline resolution resolves the mission, applies its outcome and rewards, and places it in the pending-results queue

#### Scenario: Tick detects a completed mission

- **WHEN** the current wall-clock time reaches or passes an active mission's end time
- **THEN** the mission is resolved that tick and its result is queued for review

### Requirement: What pauses and speeds up missions

The system SHALL process The Deep only while a hero is in play. Processing SHALL wait while the hero is fishing and while a Storm Leviathan window is open. Missions keep their end times, so everything that came due in the meantime is handled as soon as processing resumes. A Chrono Surge (see the `stormglass` capability) SHALL bring the end time of every running mission closer by the time the surge simulates. It SHALL NOT speed up injuries, mission offers, or the recruit pool. `stormglass` names what a skipped surge misses.

#### Scenario: Mission ends while the hero is fishing

- **WHEN** a mission's end time passes during a fishing session
- **THEN** the mission is resolved as soon as the session is over

#### Scenario: Chrono Surge finishes a mission

- **WHEN** a mission and an injury each have 3 hours left and the player lets a 4-hour Chrono Surge play to its end
- **THEN** the mission is complete when the surge ends
- **AND** the injury still has almost 3 hours left

### Requirement: Collecting results

A mission's Marks, familiarity, levels, injuries, and losses SHALL take effect at the moment the mission is resolved, and its slot and unhurt squad members are free again at once. The result SHALL then wait until the player collects it, with no time limit. While results are waiting, opening The Deep SHALL show them one at a time, and Enter collects the one shown. Every other key in The Deep is ignored until all are collected, Esc included. A mission resolved during play, except during a Chrono Surge, SHALL also be announced in the ticker, and in the combat log with its type and outcome.

#### Scenario: Two results are waiting

- **WHEN** two missions have finished and the player opens The Deep
- **THEN** the first result is shown, then the second after the first is collected
- **AND** the other Deep screens can be used only after both are collected

#### Scenario: A finished mission frees its slot

- **WHEN** a guild with a limit of 1 mission has a finished mission whose result is not collected yet
- **THEN** that mission no longer counts toward the limit

### Requirement: Mission Outcome Determination

The system SHALL treat Supply Run and Construction missions as always Success. For the other, risk-bearing missions it SHALL divide the squad's total effective Power by the mission's recommended Power and roll the outcome from that ratio:

| Ratio | Success | Partial Success | Failure |
|---|---|---|---|
| 1.5 or more | 95% | 5% | 0% |
| 1.0 to below 1.5 | 60% + 25% × ratio, at most 90% | the rest | 0% |
| 0.75 to below 1.0 | 30% | 50% | 20% |
| below 0.75 | 0% | 50% | 50% |

Power SHALL be measured when the mission is resolved, so a promotion during the mission counts. Archetypes and Expertise SHALL NOT change the odds.

#### Scenario: Overpowered squad

- **WHEN** a risk-bearing mission's power ratio is 1.5 or greater
- **THEN** the outcome is Success roughly 95% of the time and otherwise Partial Success (never Failure)

#### Scenario: Squad exactly at the recommended Power

- **WHEN** the power ratio is 1.0
- **THEN** the outcome is Success 85% of the time and otherwise Partial Success

#### Scenario: Underpowered squad

- **WHEN** the power ratio is below 0.75
- **THEN** the outcome is only ever Partial Success or Failure, never a full Success

#### Scenario: Safe mission auto-succeeds

- **WHEN** a Supply Run or Construction mission resolves
- **THEN** its outcome is Success regardless of squad power

### Requirement: Injuries and losses after a mission

The system SHALL check every squad member for harm when a Recon, Expedition, Breakthrough, or Gateway Expedition ends in Partial Success or Failure. A Success, a Supply Run, or a Construction SHALL harm nobody. The base chances SHALL be:

| Mission type | Harmed on Partial Success | Harmed on Failure | Lost if harmed on Failure |
|---|---|---|---|
| Recon | 25% | 50% | 25% |
| Expedition | 35% | 65% | 35% |
| Breakthrough or Gateway Expedition | 45% | 80% | 45% |

The chance of harm SHALL be multiplied by 1 − (effective Resilience ÷ 100), counting at most 40 Resilience. When the squad has a Medic, it SHALL also be multiplied by 0.80 for every member who is not a Medic. A harmed member SHALL be lost for good with the chance in the last column, or 5% on a Partial Success, and is otherwise injured. A lost mercenary SHALL leave the roster once every waiting result has been collected.

#### Scenario: Chance of harm in a failed Expedition

- **WHEN** an Expedition with a Medic in the squad ends in Failure, and a Vanguard in it has effective Resilience 20
- **THEN** that Vanguard is harmed with a chance of 65% × 0.80 × 0.80 = 41.6%
- **AND** if harmed, it is lost with a chance of 35% and injured otherwise

#### Scenario: Success harms nobody

- **WHEN** a Breakthrough ends in Success
- **THEN** no squad member is injured or lost

### Requirement: Warband Marks Rewards

The system SHALL award Warband Marks on mission completion, starting from this base value. A Gateway Expedition uses the Breakthrough value, and Construction always earns 0.

| Layer | Supply Run | Recon | Expedition | Breakthrough |
|---|---|---|---|---|
| 1 | 35 | 50 | 130 | 70 |
| 2 | 40 | 55 | 140 | 75 |
| 3 | 40 | 60 | 155 | 80 |
| 4 | 45 | 65 | 170 | 86 |
| 5 | 50 | 70 | 185 | 93 |
| 6 | 55 | 80 | 200 | 99 |
| 7 | 60 | 85 | 215 | 105 |
| 8 | 65 | 95 | 235 | 113 |
| 9 | 70 | 100 | 255 | 120 |
| 10 | 75 | 110 | 275 | 128 |
| 11 | 80 | 115 | 295 | 135 |
| 12 | 90 | 125 | 315 | 143 |
| 13 | 95 | 135 | 340 | 150 |
| 14 | 100 | 145 | 365 | 159 |
| 15 | 110 | 155 | 390 | 168 |
| 16 | 115 | 165 | 415 | 176 |
| 17 | 125 | 175 | 440 | 185 |
| 18 | 130 | 185 | 470 | 195 |
| 19 | 140 | 200 | 500 | 205 |
| 20 | 150 | 210 | 530 | 215 |
| 21 | 160 | 225 | 560 | 225 |
| 22 | 170 | 235 | 590 | 235 |
| 23 | 180 | 250 | 625 | 246 |
| 24 | 190 | 265 | 660 | 258 |
| 25 | 200 | 280 | 695 | 269 |

For Layers 26 and deeper, with n = Layer−25, the four columns SHALL be 210+10n, 295+15n, 730+35n, and 281+13n.

The base value SHALL then be multiplied, in order, by: ×1.75 for a Supply Cache (Supply Runs only), the familiarity Mark multiplier (Familiar ×1.10, Mastered ×1.25, using the familiarity from before this mission's own gain), the outcome multiplier (Success ×1.0, Partial Success ×0.60, Failure ×0.20), and a random variance of up to 15% either way. The result SHALL be rounded to a whole number. Earned Marks SHALL be added to the balance and counted toward lifetime totals.

#### Scenario: Outcome scales the reward

- **WHEN** two otherwise-identical Expeditions resolve, one Success and one Failure
- **THEN** the Failure awards about 20% of the Success's Marks

#### Scenario: Supply Cache boosts only Supply Runs

- **WHEN** a Supply Cache exists on a Layer
- **THEN** Supply Run Mark rewards there are multiplied by 1.75 while Expedition and other rewards are unaffected

#### Scenario: Construction yields no Marks

- **WHEN** a Construction mission completes
- **THEN** it awards 0 Warband Marks (its value is the infrastructure it builds)

### Requirement: Sources and uses of Warband Marks

Warband Marks SHALL come only from the 50 granted at discovery and from mission rewards. They SHALL be spent only on launching missions (Construction included), hiring recruits, promoting mercenaries, and raising guild rank. Marks are never refunded and cannot be turned into another currency. A mission SHALL give the hero no XP, items, Stormglass, or Prestige Rank.

#### Scenario: Reward of a finished Expedition

- **WHEN** an Expedition is resolved as a Success
- **THEN** the player gains Warband Marks, familiarity on that Layer, and one completed mission for each squad member who is not lost
- **AND** the hero's XP, items, Stormglass, and Prestige Rank do not change

### Requirement: A way out when the guild is stuck

The system SHALL make sure that a player who is out of Marks or out of healthy mercenaries can still send a mission:

- When no offer is affordable, the Supply Run on the frontier Layer SHALL become free and take at least 3 hours. It stays free until it is launched or all offers are drawn up again.
- When no mission is running, nobody is available, and no recruit is affordable, the cheapest recruit SHALL become free.
- When no mission is running, nobody is available, and every result has been collected, the injured mercenary closest to recovery SHALL become available at once.

#### Scenario: Not enough Marks for any mission

- **WHEN** the frontier is Layer 1 and the player has 3 Warband Marks, while the cheapest offer costs 6
- **THEN** the Layer 1 Supply Run costs nothing and takes 3 hours instead of 1

#### Scenario: Everyone is injured

- **WHEN** all mercenaries are injured, no mission is running, and all results are collected
- **THEN** the mercenary with the least recovery time left becomes available at once

#### Scenario: Nobody is left

- **WHEN** the whole roster has been lost and the player has 20 Warband Marks, while the cheapest recruit costs 50
- **THEN** the cheapest recruit can be hired for free

### Requirement: Layer Breakthroughs Unlock Fracture Zones and Power Cores

The system SHALL, when a Breakthrough clears one of the milestone Layers 3, 7, 12, 18, 25, or 30, raise the account-level Fracture zone cap, announce the corresponding Fracture region in a window, and unlock the Power Core of the same name: Red Fault, Mirror Scar, Black Mouth, Hollow Throne, Wailing Reach, and Origin Wound, in this order. The cap SHALL only ever increase. `zones` says which zones each Layer opens and what else they need, `power-cores` what each core gives, and `ascension` which Ascension tiers need the same Layers.

#### Scenario: First fracture unlock

- **WHEN** Layer 3 is cleared and the current Fracture cap is 11
- **THEN** the cap rises to 14, a window announces the Red Fault region, and the Red Fault Power Core becomes active

#### Scenario: Non-milestone breakthrough

- **WHEN** a Layer that is not 3, 7, 12, 18, 25, or 30 is cleared
- **THEN** no Fracture zone unlock and no Power Core unlock occur

#### Scenario: Cap never regresses

- **WHEN** a breakthrough would set a cap no higher than the current one
- **THEN** the Fracture zone cap is left unchanged

### Requirement: The Gateway at Layer 30

The system SHALL make a Gateway Expedition available once the frontier reaches Layer 30 (the Gateway Layer) and the Gateway is not yet opened. It SHALL cost 1,050 Warband Marks, recommend 1,000 squad Power, and last a fixed 72 hours regardless of infrastructure or familiarity. While the Gateway is closed, the Gateway Expedition SHALL take the place of the Layer 30 Breakthrough, so Layer 30 can only be cleared after the Gateway is open. Only a Success SHALL open the Gateway, once and for the whole account. After a Partial Success or a Failure the Gateway stays closed and the player can try again at full price. An open Gateway leads to the Loom (see the `loom` capability). It does not clear Layer 30. Once it is open, the Layer 30 Breakthrough SHALL be offered in place of the Gateway Expedition.

Known gap: a Gateway Expedition that is still on offer when the Gateway opens stays in the list today, until all offers are drawn up again. Until then the Layer 30 Breakthrough is missing, and launching the old offer costs 1,050 Warband Marks for nothing.

#### Scenario: Gateway Expedition offered at Layer 30

- **WHEN** the frontier reaches Layer 30 and the Gateway has not been opened
- **THEN** a Gateway Expedition mission becomes available and runs for a fixed 72 hours

#### Scenario: Gateway opens on success

- **WHEN** a Gateway Expedition resolves as a Success
- **THEN** the Gateway is marked opened and remains open thereafter across prestiges
- **AND** Layer 30 is still uncleared and needs its own Breakthrough

#### Scenario: Gateway stays closed after a partial success

- **WHEN** a Gateway Expedition resolves as a Partial Success
- **THEN** the Gateway stays closed and another Gateway Expedition can be launched for 1,050 Warband Marks

### Requirement: The Deep screen

Once discovered, The Deep SHALL open with D from the main screen and close with Esc. Left and Right SHALL switch between five tabs: Layers (each Layer's familiarity, infrastructure, and mission durations), Active (running missions and recent outcomes), Deploy (mission offers and squad choice), Roster (mercenaries), and Recruit. On the Roster tab, P SHALL promote the selected mercenary after a confirmation, and G SHALL raise the guild rank at once. `?` SHALL open and close a help page for the current tab. The main screen SHALL mark the D entry in its key list while missions are running, and with a different mark while results are waiting. The Deep panel, which the main screen has room for on larger terminals only, SHALL show guild rank, Warband Marks, missions running against the limit, the time until the next one ends, how many mercenaries are available, on a mission, or injured, and the frontier Layer.

Known gap: the help pages describe an older plan for The Deep. They say that a prestige takes the mercenaries and Marks, that a Breakthrough earns Prestige Rank, that archetypes other than the Medic have effects, that injuries can be light or severe, and that level 20 is the maximum. Their numbers for familiarity, Supply Caches, leveling, and quality are out of date as well.

#### Scenario: Results came in while the game was closed

- **WHEN** a hero is loaded and a mission finished while the game was closed
- **THEN** the D entry in the key list shows that a result is waiting

#### Scenario: The Deep is not discovered

- **WHEN** the player presses D before The Deep is discovered
- **THEN** nothing opens, and neither the D entry nor the Deep panel is shown
