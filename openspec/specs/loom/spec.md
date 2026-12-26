# The Loom and resource production

## Purpose

The Loom of Worlds turns six base resources into more complex materials. Extractors and Shuttles sustain the rates required by Woven Patterns. Patterns increase Shuttle capacity, help unlock zones and Ascension tiers VII–X, and eventually let the hero earn Prestige Ranks from Woven Reality.

[Controls](#requirement-navigate-the-loom-graph) · [Extractors](#requirement-six-extractors-in-a-cycle) · [Recipes](#requirement-seven-recipes-in-three-tiers) · [Shuttles](#requirement-build-a-shuttle-of-an-unlocked-tier) · [Patterns](#requirement-woven-patterns-in-order) · [Rank income](#requirement-convert-the-weave-rate-into-prestige-ranks) · [Time away](#requirement-share-one-real-time-clock-across-the-account)

## Requirements

### Requirement: Discover the Loom through the Gateway

Once the account discovers the Deep and opens the Layer 30 Gateway, the next Loom check SHALL discover the Loom exactly once. It SHALL create 28 completable patterns and one eternal pattern, activate the first and unlock only the Ember Spindle. The account shares the Loom. Neither prestige nor Ascension changes its progress (see [`persistence`](../persistence/spec.md)).

#### Scenario: Discovery fires when the Gateway opens

- **WHEN** The Deep is discovered and its Gateway at Layer 30 is opened during ordinary play while the Loom is undiscovered
- **THEN** the next Loom check discovers it, the 29-pattern sequence is created with the first pattern active, and the Ember Spindle is the only unlocked Extractor
- **AND** a pop-up announces the new system

#### Scenario: Discovery does not repeat

- **WHEN** the discovery trigger is evaluated again after the Loom is already discovered
- **THEN** the Loom state is left unchanged and existing pattern progress is preserved

#### Scenario: Switch heroes after discovery

- **WHEN** one hero has upgraded the Ember Spindle to level 3 and another Act 1 hero opens the Loom
- **THEN** the Ember Spindle is still level 3 with the account’s progress intact

### Requirement: Navigate the Loom graph

L SHALL open the discovered Loom during Act 1 play. Up and Down SHALL wrap within the current column. Left and Right SHALL follow the vertically closest connection upstream or downstream. Without such a connection, selection moves to the closest row in the next occupied column in that direction. Esc closes the graph.

#### Scenario: Follow a connected source

- **WHEN** a Shuttle has one incoming connection from the column on its left and the player presses Left
- **THEN** selection moves to that source

#### Scenario: Wrap within the Extractor column

- **WHEN** the top Extractor is selected and the player presses Up
- **THEN** selection moves to the bottom Extractor

### Requirement: Six Extractors in a cycle

Each Extractor SHALL produce one base resource. Positions 6 and 1 are adjacent. The graph SHALL show only unlocked Extractors.

| Position | Extractor | Resource |
|---|---|---|
| 1 | Ember Spindle | Ember |
| 2 | Reflection Lens | Reflection |
| 3 | Void Condenser | Void Essence |
| 4 | Memory Archive | Memory |
| 5 | Silence Well | Silence |
| 6 | Resonance Forge | Resonance |

#### Scenario: Neighbors of the first Extractor

- **WHEN** only the Ember Spindle is unlocked
- **THEN** its neighbors in the cycle are the Reflection Lens and the Resonance Forge
- **AND** only the Ember Spindle appears among the graph’s Extractors

### Requirement: Unlock neighboring Extractors

A locked Extractor SHALL unlock after 2 hours of progress. Each unlocked neighbor with a buffer at least half full contributes one hour per real hour, even while upgrading. Two qualifying neighbors halve the wait. Progress SHALL pause without a qualifying neighbor and resume without loss.

#### Scenario: First neighbors unlock together

- **WHEN** the Ember Spindle is the only unlocked Extractor, at level 1 with an empty buffer, and the player leaves it alone
- **THEN** its buffer reaches 125 of 250 units after 5 hours
- **AND** the Reflection Lens and the Resonance Forge both unlock 2 hours after that and begin producing

#### Scenario: Two neighbors halve the wait

- **WHEN** a locked Extractor has both of its neighbors unlocked, each with a buffer at least 50% full
- **THEN** it unlocks after 1 hour

#### Scenario: Progress pauses without a qualifying neighbor

- **WHEN** a locked Extractor has 1.5 hours of progress and its only unlocked neighbor drops below 50% because the player spent its buffer on an upgrade
- **THEN** the progress stays at 1.5 hours and continues once that buffer is at least 50% full again

### Requirement: Extractor output and capacity

An unlocked Extractor that is producing SHALL generate `25 × (1 + (level − 1) × 0.5)` units per hour. Level 1 produces 25 units/hr and level 20, the maximum, produces 262.5. Its buffer SHALL hold ten hours of output at its current level.

#### Scenario: Level scales the production rate

- **WHEN** an unlocked Extractor at level 1 produces its native resource
- **THEN** it produces at 25 units/hr, and at level 3 it produces at 50 units/hr (25 × 2.0)

#### Scenario: Level 20 is the maximum

- **WHEN** an Extractor finishes its upgrade from level 19, which takes 38 hours
- **THEN** it produces 262.5 units/hr, its buffer holds up to 2,625 units, and it cannot be upgraded again

### Requirement: Upgrade an Extractor

U SHALL spend half the selected Extractor’s buffer capacity to start an upgrade. The game SHALL refuse if the Extractor is already upgrading, is at level 20 or holds less than the price. Production and the measured rate of that resource SHALL immediately fall to zero for `2 × current level` hours. At completion the level rises by one and capacity grows without changing the amount stored.

#### Scenario: Upgrade drains buffer and halts production

- **WHEN** a level-2 Extractor with at least half its buffer capacity begins an upgrade
- **THEN** 50% of its buffer capacity is consumed, a 4-hour lockout begins, and the node produces nothing until the lockout ends and its level becomes 3

#### Scenario: Upgrade refused without enough buffer

- **WHEN** an upgrade is attempted but the current buffer is below 50% of capacity
- **THEN** the upgrade does not start and the node keeps producing at its current level

#### Scenario: The stored amount survives a capacity change

- **WHEN** a level-1 Extractor starts an upgrade with 250 units stored
- **THEN** it spends 125 units and stops producing for 2 hours
- **AND** at level 2 its capacity rises to 375 units and it keeps the remaining 125

### Requirement: Buffers store output without limiting production

Every Extractor and finished Shuttle SHALL store its own output. A Shuttle holds 500 units. A full buffer SHALL discard overflow without stopping production or lowering the measured rate. Only Extractor upgrades and Shuttle builds spend stored resources. Shuttles use current production as input, and patterns measure rates without consuming the stored amounts.

#### Scenario: A full buffer still counts for patterns

- **WHEN** the Ember Spindle at level 1 has a full buffer of 250 units while the active pattern needs 25 Ember/hr
- **THEN** the buffer stays at 250, the measured rate stays 25 units/hr, and the pattern keeps advancing

#### Scenario: Shuttles leave stored resources alone

- **WHEN** a Forged Light Shuttle uses the Ember Spindle as a source
- **THEN** the amount stored in the Ember Spindle still rises by its full production

### Requirement: Seven recipes in three tiers

Each recipe SHALL combine one unit each of two different inputs into one unit of its unique output. Tier 1 combines base resources into confluences. Tier 2 combines a confluence and a base resource into a reaction product. Tier 3 combines two reaction products into Woven Reality. Only patterns require Reflection.

#### Scenario: Look up a recipe

- **WHEN** the player selects an output
- **THEN** the recipe uses the tier and ordered inputs in that output’s row

| Tier | Input A | Input B | Output |
|---|---|---|---|
| 1 | Ember | Void Essence | Forged Light |
| 1 | Memory | Silence | Echo Glass |
| 1 | Silence | Resonance | Stillborn Song |
| 2 | Stillborn Song | Ember | Condensed Ember |
| 2 | Forged Light | Memory | Ember Echo |
| 2 | Echo Glass | Void Essence | Purified Void |
| 3 | Purified Void | Ember Echo | Woven Reality |

#### Scenario: Seven recipes across three tiers

- **WHEN** the recipes of all three tiers are counted
- **THEN** Tier 1 has 3 recipes, Tier 2 has 3 recipes, Tier 3 has 1 recipe, for 7 total, and each output resource is produced by exactly one recipe

#### Scenario: Woven Reality is terminal

- **WHEN** the Tier 3 recipe runs
- **THEN** it produces Woven Reality, which is never consumed as an input by any recipe

### Requirement: Browse every unlocked recipe

B SHALL open the build menu. Before the first completed pattern it explains that one pattern is needed. Otherwise it SHALL start on Tier 1, listing every recipe in that tier, even at capacity. Left and Right cycle through unlocked tiers, Up and Down select a recipe and Enter chooses it. No recipe requires experimentation or prior use.

#### Scenario: Browse two tiers after eight patterns

- **WHEN** the player starts a build with 8 completed patterns
- **THEN** the list shows all 3 Tier 1 recipes, including any never built before
- **AND** Right switches to the 3 Tier 2 recipes and Right again returns to Tier 1

#### Scenario: No patterns complete

- **WHEN** the player presses B before finishing the first pattern
- **THEN** a message explains the requirement and no build starts

### Requirement: Share each source’s current production

Each finished Shuttle SHALL pull directly from its chosen sources each tick. A source SHALL split its current rate equally among its finished consumers. Shuttles under construction take no share. Unused shares go to waste. Several sources for one input contribute the sum of their shares. An upgrading Extractor contributes zero.

#### Scenario: Shared source split among consumers

- **WHEN** two finished Shuttles both pull from the same level-1 Extractor, which produces 25 units/hr
- **THEN** each receives 12.5 units/hr, however full that Extractor's buffer is

#### Scenario: Several sources add up

- **WHEN** one input of a Shuttle has two sources that each give it 20 units/hr
- **THEN** that input receives 40 units/hr

#### Scenario: Upgrading a source stops the Shuttles that depend on it

- **WHEN** the only source of one of a Shuttle's inputs is an Extractor that starts an upgrade
- **THEN** the Shuttle produces nothing until that upgrade is complete

#### Scenario: One consumer cannot use its share

- **WHEN** two finished Shuttles share a source producing 25 units/hr and one has no second input
- **THEN** each still gets 12.5 units/hr of that source
- **AND** the idle Shuttle’s unused share is lost

### Requirement: Process Shuttles from lower to higher tiers

A Shuttle SHALL produce `min(total input A rate, total input B rate) × recipe amount` with no tier intake cap. Each tick SHALL process Tiers 1, 2 and 3 in order so downstream Shuttles can use fresh output in the same tick. An Extractor may supply any tier that calls for its resource. A Shuttle can supply only higher tiers.

#### Scenario: Output limited by the scarcer input

- **WHEN** a Shuttle pulls input A at 10/hr and input B at 6/hr for a recipe whose amount is 1.0
- **THEN** its output rate is 6/hr (the minimum of the two pulls times the recipe amount)

#### Scenario: Tier ordering of source eligibility

- **WHEN** a Tier 2 Shuttle declares its sources
- **THEN** Extractors and Tier 1 Shuttles are valid sources, but Tier 2 or Tier 3 Shuttles are rejected

### Requirement: Build a Shuttle of an unlocked tier

A build SHALL require a valid recipe, an unlocked tier, valid sources for both inputs, room under the Shuttle limit and payment in input A. Tiers 1, 2 and 3 unlock at 1, 8 and 15 completed patterns respectively. They cost 250, 150 and 100 units and take 2, 4 and 6 hours respectively. A new Shuttle SHALL start producing only once finished. Changing its recipe or sources requires demolition and a new build.

#### Scenario: Tier locked by pattern count

- **WHEN** a build is attempted for a Tier 2 recipe with fewer than 8 completed patterns
- **THEN** the build is rejected as tier-locked

#### Scenario: Build cost paid and construction begins

- **WHEN** a Tier 1 Shuttle is built with at least 250 units of its input-A resource in one buffer
- **THEN** 250 units are deducted and the Shuttle enters a 2-hour construction period before producing

### Requirement: Pay from a single buffer

One buffer SHALL cover the entire input A cost. The game checks the matching unlocked Extractor first, then finished Shuttles producing that resource. It SHALL debit the first buffer with enough, whether or not that source is selected. Smaller balances cannot be combined.

#### Scenario: Insufficient resources

- **WHEN** a build is attempted without enough input-A resource in any single buffer to cover the tier's cost
- **THEN** the build is rejected and no Shuttle is created

#### Scenario: A level-1 Extractor must be full to pay for a Tier 1 Shuttle

- **WHEN** the player wants a Forged Light Shuttle and the Ember Spindle is at level 1, where its buffer holds at most 250 units
- **THEN** the build succeeds only when that buffer is completely full

#### Scenario: Two partial buffers cannot pay together

- **WHEN** two finished Forged Light Shuttles hold 90 units each and the player tries to build Ember Echo
- **THEN** neither can cover the 150-unit price alone, so both balances stay at 90

### Requirement: Choose sources and confirm the build

After the recipe, the player SHALL select sources for A, then B, then confirm. Each input needs one or more matching sources. The game SHALL offer the unlocked Extractor or every matching lower-tier Shuttle, including unfinished ones. Up and Down move the cursor, Space toggles a source, Enter proceeds and Esc cancels any step for free. Choosing a recipe at capacity or without a source for either input SHALL stop the build with a message.

#### Scenario: An input without a source stops the build

- **WHEN** the player chooses the Forged Light recipe while the Void Condenser is still locked
- **THEN** the build stops with a message that nothing produces Void Essence, and nothing is spent

#### Scenario: A source that is not finished yet

- **WHEN** the player builds a Woven Reality Shuttle with a finished Purified Void Shuttle that holds at least 100 units and an Ember Echo Shuttle that is still under construction as its sources
- **THEN** the build is accepted, and the Woven Reality Shuttle starts to produce once both it and the Ember Echo Shuttle are finished

#### Scenario: Cancel at the last step

- **WHEN** the player has selected both inputs and presses Esc at confirmation
- **THEN** the graph reopens without a new Shuttle or any cost

### Requirement: Demolish a Shuttle

Pressing D twice on a Shuttle SHALL demolish it, even under construction. Any other second key cancels demolition and performs its normal action. Demolition SHALL clear the buffer with no refund, immediately free a place and remove the source from every consumer. A Shuttle whose input loses its last source SHALL stop producing.

#### Scenario: Demolishing a Shuttle that feeds another

- **WHEN** a Forged Light Shuttle holds 300 units and is the only Forged Light source of an Ember Echo Shuttle, and the player demolishes it
- **THEN** the Forged Light Shuttle and its 300 units are gone, and no Ember or Void Essence is returned
- **AND** the Ember Echo Shuttle stays but produces nothing

#### Scenario: Leave without demolishing

- **WHEN** the player presses D once on an unfinished Shuttle and then Esc
- **THEN** the Loom closes and construction continues

### Requirement: Shuttle capacity by completed pattern count

The limit SHALL count both finished Shuttles and those under construction. With no completed patterns the limit is 0. It rises to 1 for 1–3 patterns, 2 for 4–7, 3 for 8–11, 4 for 12–14 and 5 for 15 or more. Builds SHALL be refused at or above the limit.

#### Scenario: Capacity grows with patterns

- **WHEN** the player has completed 8 patterns
- **THEN** the Shuttle capacity is 3

#### Scenario: Capacity refuses builds at the limit

- **WHEN** the player is at the Shuttle capacity for their pattern count and attempts another build
- **THEN** the game refuses the build and explains that the limit has been reached

### Requirement: Shuttles stay at level 1

Every Shuttle SHALL stay at level 1 at every Ascension tier. The game SHALL offer no Shuttle upgrades. Raising the limiting input’s rate can raise output. The player can improve the Extractors behind it, select more sources at build time or reduce the number of other Shuttles sharing the same sources.

#### Scenario: The upgrade key does nothing on a Shuttle

- **WHEN** a hero at Ascension X selects a Shuttle that holds 500 units and presses the key that upgrades an Extractor
- **THEN** the Shuttle's level, buffer, and output stay as they were

#### Scenario: More output comes from the Extractors

- **WHEN** a Forged Light Shuttle is the only user of the Ember Spindle and the Void Condenser, and both go from level 1 to level 3
- **THEN** its output goes from 25 to 50 units/hr

### Requirement: Woven Patterns in order

The Loom SHALL work through 29 patterns in the fixed order below. Players cannot choose or skip patterns. For each pattern, the Loom SHALL require all listed resources at their minimum hourly rates for the listed duration. Only the 28 completable patterns count toward the displayed total or completed count.

#### Scenario: Check the active pattern’s targets

- **WHEN** the next Woven Pattern becomes active
- **THEN** its position determines the resources, rates and duration in this table

| # | Pattern | Units/hr needed, all at the same time | Hours |
|---|---|---|---|
| 1 | First Thread | Ember 25 | 2 |
| 2 | Still Waters | Silence 25 | 2 |
| 3 | Echoing Halls | Memory 25 | 4 |
| 4 | Harmonic Pulse | Resonance 25 | 4 |
| 5 | Mirror and Void | Reflection 35, Void Essence 35 | 6 |
| 6 | Full Circle | each of the six base resources 30 | 10 |
| 7 | The Catalyst | Forged Light 22 | 16 |
| 8 | Echo of Flame | Echo Glass 20, Stillborn Song 18 | 20 |
| 9 | Forged in Fire | Forged Light 35 | 16 |
| 10 | Glass Resonance | Echo Glass 30, Forged Light 25 | 16 |
| 11 | The Unsung | Stillborn Song 35, Resonance 50 | 24 |
| 12 | Void Distillation | Purified Void 20 | 24 |
| 13 | Crossed Streams | Forged Light 30, Purified Void 18 | 24 |
| 14 | The Asymmetry | Condensed Ember 20, Ember Echo 18 | 36 |
| 15 | Pressure Test | Forged Light 45, Echo Glass 35 | 36 |
| 16 | Three Confluences | Forged Light 40, Echo Glass 40, Stillborn Song 40 | 60 |
| 17 | The Amplifier | Forged Light 60 | 18 |
| 18 | Purified Cascade | Purified Void 35, Forged Light 35 | 24 |
| 19 | Resonance Cascade | Stillborn Song 50, Resonance 75 | 24 |
| 20 | First Weave | Woven Reality 15 | 30 |
| 21 | The Unraveling | Woven Reality 25, Purified Void 20 | 36 |
| 22 | Grand Harmony | each of the six base resources 62.5, Forged Light 25, Echo Glass 25 | 36 |
| 23 | The Knot | Condensed Ember 30, Ember Echo 25 | 36 |
| 24 | Strange Alchemy | Ember Echo 30, Purified Void 30, Stillborn Song 35 | 42 |
| 25 | Refined Purpose | Woven Reality 25, Ember Echo 20, Reflection 75 | 48 |
| 26 | The Flood | Woven Reality 40, Ember 100 | 48 |
| 27 | Everything Flows | Forged Light 60, Echo Glass 55, Stillborn Song 50, Condensed Ember 25, Purified Void 20 | 72 |
| 28 | Mended Loom | Woven Reality 50, Ember Echo 30, Reflection 125 | 120 |
| 29 | The Eternal Weave | Woven Reality 1 | never completes |

#### Scenario: Total and completable counts

- **WHEN** the pattern sequence is created
- **THEN** there are 29 patterns in total, the displayed Woven Pattern total is 28, and all 28 completable patterns fully completed yields a completed count of 28

#### Scenario: Multi-requirement pattern

- **WHEN** a pattern has multiple resource requirements
- **THEN** each requirement tracks its own sustained progress and completes independently, and the pattern completes only when every requirement is complete

### Requirement: Chapters and saved pattern requirements

Patterns 1–8 SHALL appear as Chapter I, The Awakening (64 hours), 9–16 as Chapter II, The Deepening (236 hours) and 17–28 as Chapter III, The Unraveling (534 hours). The game SHALL save all patterns, rates and hours at discovery. Balance changes affect newly discovered Looms only, unless a save version increase resets older Looms (see [`persistence`](../persistence/spec.md)).

#### Scenario: New numbers do not reach a Loom that was already discovered

- **WHEN** a game update changes how many hours a pattern takes, and the save version stays the same
- **THEN** a player who discovered the Loom before the update keeps the old hours

#### Scenario: Move to the next chapter

- **WHEN** the account completes Echo of Flame, pattern 8
- **THEN** Forged in Fire starts Chapter II

### Requirement: Measure total production over real time

For each resource the Loom SHALL average all production, including what Shuttles use, over the most recent samples covering 20 seconds or the available time if shorter. It retains at most 200 samples. The rate SHALL use the actual time represented by each sample and round to six decimal places in units/hr. Measurement starts fresh on load and uses the first sample immediately.

#### Scenario: Resources used by Shuttles still count

- **WHEN** the active pattern needs 25 Ember/hr, the Ember Spindle produces 25, and a Shuttle uses all of it
- **THEN** the Ember requirement is met

#### Scenario: A short first sample after load

- **WHEN** the first sample spans 10 seconds and produces 0.125 units
- **THEN** the measured rate is 45 units/hr

### Requirement: Sustain all unfinished requirements together

Only the active pattern SHALL advance. Its unfinished timers SHALL run together only while every unfinished requirement meets its threshold. A finite rate of at least `required × 0.999999` qualifies to allow for rounding. Lower rates pause every timer without erasing progress. Each requirement finishes at its own duration. Once all finish, the Loom SHALL mark the pattern complete and activate the next one.

#### Scenario: All rates required at once

- **WHEN** a two-requirement pattern has only one of its two required resources at threshold
- **THEN** neither requirement's timer advances

#### Scenario: Progress pauses without decay

- **WHEN** a requirement has accumulated sustained time and its rate then falls below threshold
- **THEN** the accumulated time is retained unchanged until the rate recovers

#### Scenario: Pattern completion advances the active pattern

- **WHEN** the final incomplete requirement of the active pattern reaches its duration
- **THEN** the pattern is marked complete and the active pattern becomes the next uncompleted pattern

#### Scenario: A rounding difference at the threshold

- **WHEN** a requirement of 25 units/hr is the only one left and the measured rate is 24.999999
- **THEN** the timer advances

### Requirement: The Eternal Weave never completes

The 29th pattern’s timer SHALL advance while its rate is met, but neither the pattern nor its requirement SHALL ever complete or count toward the 28. Its panel SHALL display the Weave Rate conversion and text that changes with the current hero’s Prestige Rank. The Vessel text follows [`vessel-act2`](../vessel-act2/spec.md), even while Act 2 is off.

#### Scenario: Eternal pattern excluded from counts

- **WHEN** every pattern including the eternal one is force-marked complete
- **THEN** the completed-pattern count stays at 28

#### Scenario: All-patterns-complete ignores the eternal pattern

- **WHEN** all 28 completable patterns are complete but the eternal pattern is not
- **THEN** the all-patterns-complete condition is satisfied

#### Scenario: Continue producing after the final ordinary pattern

- **WHEN** The Eternal Weave sustains 1 Woven Reality per hour for another day
- **THEN** its timer advances by a day and the completed count remains 28

### Requirement: Pattern milestones open Ascension tiers and zones

The system SHALL recognize pattern-completion milestones at 4, 8, 16, 22, and 28 completed patterns. The number of completed patterns SHALL be one of the gates of Ascension VII to X (see [`ascension`](../ascension/spec.md)) and of the Loom zones (see [`zones`](../zones/spec.md)). Reaching the 28-pattern milestone SHALL also turn on the conversion of Weave Rate into Prestige Ranks.

#### Scenario: Ascension VII pattern gate

- **WHEN** Ascension VII eligibility is checked
- **THEN** it requires 8 completed patterns, and VIII/IX/X require 16/22/28 respectively

#### Scenario: Loom zone cap follows pattern count

- **WHEN** the player has completed 16 patterns
- **THEN** the Loom zone cap is zone 42, and reaching 28 patterns raises it to zone 50

#### Scenario: 28-pattern milestone enables conversion

- **WHEN** the 28th completable pattern completes
- **THEN** the Final Weave milestone is reached and the Weave Rate starts earning Prestige Ranks

### Requirement: What a milestone announces

During ordinary play each milestone SHALL add a ticker entry and a pop-up showing the count out of 28 and the four associated zone names. Other zone gates still apply (see [`zones`](../zones/spec.md)). If the hero has yet to earn the relevant Ascension tier (VII at 8, VIII at 16, IX at 22, X at 28), the pop-up SHALL show its multiplier and cost. At 28 it SHALL also announce conversion of Weave Rate into Prestige Ranks.

#### Scenario: Eighth pattern at Ascension VI

- **WHEN** a hero at Ascension VI completes the 8th pattern
- **THEN** the pop-up shows 8 of 28 patterns, the names of Zones 35-38, and Ascension VII with its 96x multiplier and 1,500 PR cost

#### Scenario: A pattern between milestones

- **WHEN** the 5th pattern completes
- **THEN** no milestone pop-up appears

### Requirement: When a milestone is announced

The game SHALL queue milestones earned while fishing or away. It SHALL announce them after fishing ends or after the next Act 1 hero loads, once normal announcements can resume (see [`terminal-interface`](../terminal-interface/spec.md)).

#### Scenario: A milestone during fishing

- **WHEN** the eighth pattern completes during a fishing session
- **THEN** the milestone waits until fishing ends

#### Scenario: A milestone reached offline

- **WHEN** the account reaches 16 patterns while the game is closed
- **THEN** the announcement waits for the next Act 1 hero

### Requirement: Convert the Weave Rate into Prestige Ranks

Only after 28 completions SHALL the Loom convert its measured Woven Reality per hour (WR) into `PR/hr = round(WR × (1 + WR/100))`. The ratio rises from about 1:1 at low rates to 2.3× near the maximum. Level 20 Extractors and the five Shuttles leading to Woven Reality can reach 131.25 units/hr, yielding 304 PR/hr. A zero, negative or non-finite rate SHALL yield 0 PR/hr.

#### Scenario: Conversion inactive before all patterns complete

- **WHEN** fewer than 28 completable patterns are complete
- **THEN** no Prestige Ranks are granted from Weave Rate regardless of Woven Reality production

#### Scenario: Self-multiplying formula

- **WHEN** the Weave Rate is 10 units/hr
- **THEN** the conversion yields 11 PR/hr
- **AND** rates of 50 and 131 yield 75 and 303 PR/hr respectively

#### Scenario: Non-positive or invalid rate yields nothing

- **WHEN** the Weave Rate is 0, negative, or non-finite
- **THEN** the conversion yields 0 PR/hr

### Requirement: Start the conversion clock and pay whole ranks

The first ordinary Act 1 tick with all 28 patterns complete SHALL start the conversion clock if it has no start time or lies in the future. At a positive rate the hero in play SHALL receive 1 PR for each full `3600 ÷ PR/hr` seconds since the last grant, rounding the interval down to a minimum of 1 second. The remaining seconds count toward the next grant.

#### Scenario: Ranks arrive one at a time

- **WHEN** the Weave Rate stays at 50 units/hr, which yields 75 PR/hr
- **THEN** the hero being played gains 1 Prestige Rank every 48 seconds

#### Scenario: Rounding pays slightly more than the formula

- **WHEN** the Weave Rate stays at the maximum of 131.25 units/hr, for which the formula yields 304 PR/hr
- **THEN** the hero gains 1 Prestige Rank every 11 seconds, and the Loom shows the 327 PR/hr that this makes

#### Scenario: The last pattern completes while away

- **WHEN** Mended Loom finishes during offline progress and the clock has never started
- **THEN** the first ordinary tick starts the conversion clock
- **AND** the hero receives no PR for the preceding absence

### Requirement: Pay elapsed time at the current rate

The game SHALL pay for all elapsed time since the last grant at the rate measured on the paying Act 1 tick, whether the game was open, closed or without production. It SHALL wait until the measured rate is steady, about 20 seconds after production changes. At most 7 days count, and any excess is lost for good. While production is paused, the Loom SHALL say that the time is paid when weaving resumes.

#### Scenario: Time with the game closed is paid

- **WHEN** the conversion is active, the game is closed for 8 hours, and the Weave Rate is 50 units/hr on the first normal tick after loading an Act 1 hero
- **THEN** that hero gains 600 Prestige Ranks for those 8 hours

#### Scenario: Ten days away

- **WHEN** the conversion is active, the game is closed for 10 days, and the Weave Rate is 50 units/hr on the first normal tick after loading an Act 1 hero
- **THEN** that hero gains 12,600 Prestige Ranks for 7 days, and the other 3 days are never paid

#### Scenario: Resume after a pause in production

- **WHEN** the clock started an hour ago, there have been no payments and the Weave Rate becomes steady at 50 units/hr
- **THEN** the active hero receives 75 PR at that rate

#### Scenario: An upgrade costs the same with the game open or closed

- **WHEN** the last upgrade stops the weaving for 38 hours, and afterwards the Weave Rate is 131.25 units/hr
- **THEN** the hero gains about 12,436 Prestige Ranks for that time, whether the game was open or closed when the upgrade ended

### Requirement: Share one real-time clock across the account

The Loom SHALL record its last credited time in `loom.json`. Each ordinary Act 1 tick SHALL credit elapsed real time once, up to 7 days, and move the clock to the present. This applies during fishing, dungeons and minigames. The clock governs production, construction, upgrades, neighboring unlocks and pattern progress. Conversion counts from its last grant. A hero on the Voyage leaves this time for the next Act 1 hero (see [`vessel-act2`](../vessel-act2/spec.md)).

#### Scenario: Timers measured in real time

- **WHEN** wall-clock time elapses between ticks
- **THEN** Loom timers advance by the real elapsed seconds

#### Scenario: Fishing does not stop the Loom

- **WHEN** the hero fishes for 10 minutes
- **THEN** production, construction, upgrades, and pattern progress all advance by those 10 minutes

#### Scenario: The Voyage leaves the Loom for the next hero

- **WHEN** a hero spends an hour on the Voyage and then the player switches to an Act 1 hero
- **THEN** the Loom receives that hour once, on the Act 1 hero’s load

### Requirement: Chrono Surge skips Loom timers

A Chrono Surge SHALL still check whether the Gateway permits Loom discovery. It SHALL skip Loom production, timers and PR grants. The next ordinary tick credits the real time that passed for a running Loom, with no credit for simulated surge time (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Chrono Surge does not accelerate the Loom

- **WHEN** a Chrono Surge is active
- **THEN** the surge advances none of the Loom’s construction, upgrade or sustain timers

#### Scenario: A new Loom during a surge

- **WHEN** the Gateway is open and an undiscovered Loom gets its first check during a surge
- **THEN** the account discovers the Loom without a pop-up
- **AND** the surge gives no extra production

### Requirement: Recover or reset the account clock

If the system clock goes backward the Loom SHALL credit nothing and continue from the earlier time. Replacing active saves SHALL restart the Loom and any active conversion clock at the present (see [`time-vault`](../time-vault/spec.md)). For older `loom.json` files without a clock, the game SHALL use the latest save of a hero with recorded play time, capped at the Loom file’s own timestamp. With no played hero the clock starts now.

#### Scenario: The computer's clock is set backwards

- **WHEN** the computer's clock is set back by 3 days
- **THEN** the Loom is credited nothing at that moment, and goes on as usual afterwards

#### Scenario: First start after an update

- **WHEN** a `loom.json` without a clock is loaded, one hero was last saved yesterday, another one a week ago and the Loom file was written yesterday
- **THEN** the Loom is credited with 1 day, whichever of them is opened

#### Scenario: Ignore a hero who has never played

- **WHEN** a clockless Loom was saved with a played hero yesterday and a new hero created today still has zero play time
- **THEN** the new hero’s creation time leaves the day of Loom progress intact

### Requirement: Loom progress while the game is closed

Loading an Act 1 hero SHALL credit the time since the Loom’s own clock, capped at 7 days, regardless of the hero’s absence. Time on the start screen and any computer sleep count too. Steps of up to 10 seconds SHALL advance construction, upgrades, Extractor and Shuttle production, unlocks and pattern timers at their actual rates. Several patterns can finish in succession.

#### Scenario: A pattern completes while away

- **WHEN** First Thread needs 1 more hour, the Ember Spindle and the Silence Well each produce 25 units/hr, and the game is closed for 2 hours
- **THEN** First Thread is complete when an Act 1 hero is loaded, and Still Waters has 1 of its 2 hours

#### Scenario: Long absence

- **WHEN** the game is closed for 10 days
- **THEN** the Loom advances by 7 days

#### Scenario: An upgrade finishes overnight

- **WHEN** an Extractor's upgrade from level 1 needs 2 more hours, and the game is closed for 8 hours
- **THEN** the Extractor is at level 2 when an Act 1 hero is loaded, and has produced 37.5 units/hr for 6 hours

#### Scenario: A second hero does not bring more time

- **WHEN** one Act 1 hero was played until a minute ago, and the player opens a second Act 1 hero who was last saved a week ago
- **THEN** the Loom advances by 1 minute

#### Scenario: Laptop closed overnight

- **WHEN** the computer sleeps for 8 hours with an Act 1 hero in play
- **THEN** the Loom advances by 8 hours
