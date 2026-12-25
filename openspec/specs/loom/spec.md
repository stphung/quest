# The Loom — Resource Production Specification

## Purpose

Define the Loom of Worlds, a late-game resource-production and crafting system in which six fixed Extractor nodes feed buildable Shuttle nodes through a direct-pull network to combine base resources into higher-tier materials. Sustained production rates satisfy Woven Patterns, whose completion gates Ascension VII-X, unlocks the Loom zone bands, expands Shuttle capacity, and, once all 28 patterns are complete, converts Weave Rate into Prestige Ranks. The Loom belongs to the account: every hero shares it, and neither a prestige nor an ascension changes it (see persistence). This capability owns production, Shuttles, and patterns; it references Ascension, Prestige Rank, and zone unlocks only as consumers or gates.

## Requirements

### Requirement: Loom Discovery And Activation

The system SHALL keep the Loom undiscovered until The Deep has been discovered AND its Gateway (Deep Layer 30) has been opened, at which point the Loom SHALL become discovered exactly once. On discovery the system SHALL seed the full sequence of 29 Woven Patterns (28 completable plus 1 eternal), set the active pattern to the first pattern, and unlock only the Ember Spindle Extractor, leaving the other five Extractors locked until the neighbor-unlock process reaches them.

#### Scenario: Discovery fires when the Gateway opens

- **WHEN** The Deep is discovered and its Gateway at Layer 30 is opened while the Loom is not yet discovered
- **THEN** the Loom becomes discovered, the 29-pattern sequence is created with the first pattern active, and the Ember Spindle is the only unlocked Extractor
- **AND** a popup announces the new system

#### Scenario: Discovery does not repeat

- **WHEN** the discovery trigger is evaluated again after the Loom is already discovered
- **THEN** the Loom state is left unchanged and existing pattern progress is preserved

### Requirement: Extractors and the order they unlock

The system SHALL provide six fixed Extractors arranged in a cycle, each producing one base resource. The position after 6 is 1 again:

| Position | Extractor | Resource |
|---|---|---|
| 1 | Ember Spindle | Ember |
| 2 | Reflection Lens | Reflection |
| 3 | Void Condenser | Void Essence |
| 4 | Memory Archive | Memory |
| 5 | Silence Well | Silence |
| 6 | Resonance Forge | Resonance |

A locked Extractor SHALL gain unlock progress in real time while an Extractor next to it in the cycle is unlocked and has a buffer at least 50% full, and SHALL unlock at 2 hours of progress. When both neighbors qualify, both SHALL count, so the unlock takes 1 hour. Progress SHALL pause while no neighbor qualifies and SHALL never be lost. An Extractor that is being upgraded SHALL still count while its buffer is at least 50% full. The Loom screen SHALL show only unlocked Extractors.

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

### Requirement: Extractor Base Production And Upgrades

An unlocked, non-upgrading Extractor SHALL produce its base resource at 25 units/hr at level 1, multiplied by `1 + (level - 1) × 0.5`, capped at level 20 (262.5 units/hr). Production SHALL accumulate into the node's buffer up to a capacity of ten hours of production at the current rate. Starting an upgrade SHALL consume 50% of the buffer's capacity (and SHALL be refused if the current buffer holds less than that amount), begin a lockout of `level × 2 hours`, using the level before the upgrade, during which the node produces nothing, and on completion raise the node's level by one. The measured rate of its resource SHALL drop to 0 as soon as the upgrade starts. The stored amount SHALL stay as it is when the capacity grows. The system SHALL also refuse to upgrade an Extractor that is already being upgraded.

#### Scenario: Level scales the production rate

- **WHEN** an unlocked Extractor at level 1 produces its native resource
- **THEN** it produces at 25 units/hr, and at level 3 it produces at 50 units/hr (25 × 2.0)

#### Scenario: Upgrade drains buffer and halts production

- **WHEN** a level-2 Extractor with at least half its buffer capacity begins an upgrade
- **THEN** 50% of its buffer capacity is consumed, a 4-hour lockout begins, and the node produces nothing until the lockout ends and its level becomes 3

#### Scenario: Upgrade refused without enough buffer

- **WHEN** an upgrade is attempted but the current buffer is below 50% of capacity
- **THEN** the upgrade does not start and the node keeps producing at its current level

#### Scenario: Level 20 is the maximum

- **WHEN** an Extractor finishes its upgrade from level 19, which takes 38 hours
- **THEN** it produces 262.5 units/hr, its buffer holds up to 2,625 units, and it cannot be upgraded again

### Requirement: Buffers store output and never stop production

Every Extractor and every finished Shuttle SHALL store its own output in a buffer. A Shuttle's buffer SHALL hold 500 units; the size of an Extractor's buffer is given above. When a buffer is full, production SHALL go on and SHALL still count toward the measured rate, and the amount that does not fit SHALL be lost. Buffers SHALL be spent only on Extractor upgrades and Shuttle builds. Shuttles SHALL NOT draw their inputs from buffers, and patterns SHALL NOT use up stored resources.

#### Scenario: A full buffer still counts for patterns

- **WHEN** the Ember Spindle at level 1 has a full buffer of 250 units while the active pattern needs 25 Ember/hr
- **THEN** the buffer stays at 250, the measured rate stays 25 units/hr, and the pattern keeps advancing

#### Scenario: Shuttles leave stored resources alone

- **WHEN** a Forged Light Shuttle uses the Ember Spindle as a source
- **THEN** the amount stored in the Ember Spindle still rises by its full production

### Requirement: Recipe Registry And Production Tiers

The system SHALL define exactly 7 recipes. Each combines two different resources into one output that no other recipe makes, and yields 1.0 unit of output for one unit of each input. Tier 1 combines base resources into confluences, Tier 2 combines a confluence with a base resource into a reaction product, and Tier 3 combines two Tier 2 products into Woven Reality:

| Tier | Input A | Input B | Output |
|---|---|---|---|
| 1 | Ember | Void Essence | Forged Light |
| 1 | Memory | Silence | Echo Glass |
| 1 | Silence | Resonance | Stillborn Song |
| 2 | Stillborn Song | Ember | Condensed Ember |
| 2 | Forged Light | Memory | Ember Echo |
| 2 | Echo Glass | Void Essence | Purified Void |
| 3 | Purified Void | Ember Echo | Woven Reality |

The player SHALL choose from a list of every recipe in the unlocked tiers. There are no hidden recipes and nothing to find by experiment. Reflection SHALL NOT be an input of any recipe; only patterns ask for it.

#### Scenario: Seven recipes across three tiers

- **WHEN** the recipes of all three tiers are counted
- **THEN** Tier 1 has 3 recipes, Tier 2 has 3 recipes, Tier 3 has 1 recipe, for 7 total, and each output resource is produced by exactly one recipe

#### Scenario: Recipes are listed, not discovered

- **WHEN** the player starts a build with 8 completed patterns
- **THEN** all 3 Tier 1 recipes and all 3 Tier 2 recipes are listed, including ones never built before

#### Scenario: Woven Reality is terminal

- **WHEN** the Tier 3 recipe runs
- **THEN** it produces Woven Reality, which is never consumed as an input by any recipe

### Requirement: Direct-Pull Shuttle Processing

The system SHALL, each tick, drive Shuttle production by having every operational Shuttle pull directly from its declared source nodes rather than through discrete pipe objects. When multiple Shuttles share a source, the source's current production rate SHALL be split equally among its consumers (`share = source_rate / consumer_count`). A Shuttle under construction SHALL NOT take a share, and a share that a Shuttle cannot use SHALL NOT go to the others. An input with several sources SHALL receive the sum of its shares. A source that is being upgraded has a rate of 0. A Shuttle's output rate SHALL equal `min(total_pull_a, total_pull_b) × recipe_amount`, and there SHALL be no per-tier intake cap gating throughput. Shuttles SHALL be processed in tier order (Tier 1, then Tier 2, then Tier 3) so lower-tier output is available to higher-tier consumers within the same tick. Extractors SHALL be valid sources for any Shuttle tier, while a Shuttle SHALL be a valid source only for consuming Shuttles of strictly higher tier.

#### Scenario: Output limited by the scarcer input

- **WHEN** a Shuttle pulls input A at 10/hr and input B at 6/hr for a recipe whose amount is 1.0
- **THEN** its output rate is 6/hr (the minimum of the two pulls times the recipe amount)

#### Scenario: Shared source split among consumers

- **WHEN** two finished Shuttles both pull from the same level-1 Extractor, which produces 25 units/hr
- **THEN** each receives 12.5 units/hr, however full that Extractor's buffer is

#### Scenario: Several sources add up

- **WHEN** one input of a Shuttle has two sources that each give it 20 units/hr
- **THEN** that input receives 40 units/hr

#### Scenario: Upgrading a source stops the Shuttles that depend on it

- **WHEN** the only source of one of a Shuttle's inputs is an Extractor that starts an upgrade
- **THEN** the Shuttle produces nothing until that upgrade is complete

#### Scenario: Tier ordering of source eligibility

- **WHEN** a Tier 2 Shuttle declares its sources
- **THEN** Extractors and Tier 1 Shuttles are valid sources, but Tier 2 or Tier 3 Shuttles are rejected

### Requirement: Shuttle Building And Tier Gates

The system SHALL allow a Shuttle to be built only when it is locked to a valid recipe, the recipe's tier is unlocked by completed pattern count (Tier 1 at 1 pattern, Tier 2 at 8 patterns, Tier 3 at 15 patterns), all declared sources are valid for the recipe's tier, the player is below the Shuttle capacity limit, and the input-A build cost can be paid (Tier 1 = 250, Tier 2 = 150, Tier 3 = 100 units of the input-A resource). One buffer SHALL pay the whole cost: the Extractor that makes the resource, or else a finished Shuttle that makes it. Amounts in several buffers SHALL NOT be added together. A newly built Shuttle SHALL enter construction for a tier-based duration (Tier 1 = 2 hours, Tier 2 = 4 hours, Tier 3 = 6 hours) during which it does not produce, and SHALL become operational when construction completes. Its recipe and its sources SHALL stay fixed; to change them the player demolishes the Shuttle and builds a new one.

#### Scenario: Tier locked by pattern count

- **WHEN** a build is attempted for a Tier 2 recipe with fewer than 8 completed patterns
- **THEN** the build is rejected as tier-locked

#### Scenario: Build cost paid and construction begins

- **WHEN** a Tier 1 Shuttle is built with at least 250 units of its input-A resource in one buffer
- **THEN** 250 units are deducted and the Shuttle enters a 2-hour construction period before producing

#### Scenario: Insufficient resources

- **WHEN** a build is attempted without enough input-A resource in any single buffer to cover the tier's cost
- **THEN** the build is rejected and no Shuttle is created

#### Scenario: A level-1 Extractor must be full to pay for a Tier 1 Shuttle

- **WHEN** the player wants a Forged Light Shuttle and the Ember Spindle is at level 1, where its buffer holds at most 250 units
- **THEN** the build succeeds only when that buffer is completely full

### Requirement: Choosing the sources of a Shuttle

A build SHALL go through four steps: the recipe, the sources for input A, the sources for input B, and a confirmation. The player SHALL choose at least one source for each input and MAY choose several. The choices SHALL be the unlocked Extractor that makes the resource and every Shuttle of a lower tier that makes it, including Shuttles still under construction. Choosing a recipe SHALL stop the build with a message when the Shuttle limit is reached or when nothing makes one of the inputs. Before the first pattern is complete, a build SHALL only show that one pattern is needed. The player SHALL be able to cancel at every step at no cost.

#### Scenario: An input without a source stops the build

- **WHEN** the player chooses the Forged Light recipe while the Void Condenser is still locked
- **THEN** the build stops with a message that nothing produces Void Essence, and nothing is spent

#### Scenario: A source that is not finished yet

- **WHEN** the player builds a Woven Reality Shuttle with a finished Purified Void Shuttle that holds at least 100 units and an Ember Echo Shuttle that is still under construction as its sources
- **THEN** the build is accepted, and the Woven Reality Shuttle starts to produce once both it and the Ember Echo Shuttle are finished

### Requirement: Demolish a Shuttle

The player SHALL be able to demolish any Shuttle, finished or under construction, after a second press of the same key confirms it; any other key SHALL cancel. The Shuttle and everything in its buffer SHALL be gone, and nothing SHALL be refunded. Its place under the capacity limit SHALL be free at once. Every other Shuttle that used it as a source SHALL lose that source, and an input left without a source SHALL stop that Shuttle's production.

#### Scenario: Demolishing a Shuttle that feeds another

- **WHEN** a Forged Light Shuttle holds 300 units and is the only Forged Light source of an Ember Echo Shuttle, and the player demolishes it
- **THEN** the Forged Light Shuttle and its 300 units are gone, and no Ember or Void Essence is returned
- **AND** the Ember Echo Shuttle stays but produces nothing

### Requirement: Shuttle Capacity Limit

The system SHALL cap the number of Shuttles the player may have according to completed pattern count: 0 patterns allow 0 Shuttles, 1-3 allow 1, 4-7 allow 2, 8-11 allow 3, 12-14 allow 4, and 15 or more allow the maximum of 5. Shuttles under construction SHALL count. A build SHALL be rejected when the current Shuttle count already meets or exceeds this limit.

#### Scenario: Capacity grows with patterns

- **WHEN** the player has completed 8 patterns
- **THEN** the Shuttle capacity is 3

#### Scenario: Capacity refuses builds at the limit

- **WHEN** the player is at the Shuttle capacity for their pattern count and attempts another build
- **THEN** the build is rejected as at-capacity

### Requirement: Shuttles cannot be upgraded

Every Shuttle SHALL stay at level 1, whatever the hero's Ascension level, and the game SHALL offer no way to upgrade one. A Shuttle's output SHALL grow only when its inputs grow: by upgrading the Extractors behind it, by choosing more sources when it is built, or by having fewer Shuttles share those sources.

#### Scenario: The upgrade key does nothing on a Shuttle

- **WHEN** a hero at Ascension X selects a Shuttle that holds 500 units and presses the key that upgrades an Extractor
- **THEN** the Shuttle's level, buffer, and output stay as they were

#### Scenario: More output comes from the Extractors

- **WHEN** a Forged Light Shuttle is the only user of the Ember Spindle and the Void Condenser, and both go from level 1 to level 3
- **THEN** its output goes from 25 to 50 units/hr

### Requirement: Woven Pattern Structure

The system SHALL define 29 Woven Patterns: 28 completable patterns plus 1 eternal pattern. Each pattern SHALL carry one or more requirements, each demanding a specific resource sustained at or above a required rate (units/hr) for a required duration. The completable-pattern total reported to the player SHALL be 28 (excluding the eternal pattern), and the completed-pattern count SHALL likewise exclude the eternal pattern. The patterns SHALL be worked in this fixed order, and the player SHALL NOT be able to choose or skip one:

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

Patterns 1-8 SHALL be shown as Chapter I, The Awakening (64 hours in total), 9-16 as Chapter II, The Deepening (236 hours), and 17-28 as Chapter III, The Unraveling (534 hours).

The list, with its rates and hours, SHALL be written into the Loom's save file at discovery. A later change to these numbers SHALL reach only Looms discovered after it, unless the save version is raised, which resets every older Loom (see persistence).

#### Scenario: Total and completable counts

- **WHEN** the pattern sequence is created
- **THEN** there are 29 patterns in total, the displayed Woven Pattern total is 28, and all 28 completable patterns fully completed yields a completed count of 28

#### Scenario: Multi-requirement pattern

- **WHEN** a pattern has multiple resource requirements
- **THEN** each requirement tracks its own sustained progress and completes independently, and the pattern completes only when every requirement is complete

#### Scenario: New numbers do not reach a Loom that was already discovered

- **WHEN** a game update changes how many hours a pattern takes, and the save version stays the same
- **THEN** a player who discovered the Loom before the update keeps the old hours

### Requirement: Simultaneous Sustain Progression

The system SHALL advance a pattern's requirement timers only when ALL of that pattern's incomplete requirements simultaneously meet or exceed their rate thresholds, measured over a 20-second rolling window. Only the active pattern SHALL advance. The measured rate of a resource SHALL be its total production, including what Shuttles use, averaged over the last 20 seconds, or over the time so far when the game has run for less. It SHALL NOT depend on how long a tick takes. If any required rate drops below its threshold, no timers SHALL advance, but sustained progress SHALL only pause and never decay. A requirement SHALL complete when its sustained time reaches its required duration; when all requirements complete, the pattern SHALL complete and the active pattern SHALL advance to the next uncompleted pattern.

#### Scenario: All rates required at once

- **WHEN** a two-requirement pattern has only one of its two required resources at threshold
- **THEN** neither requirement's timer advances

#### Scenario: Resources used by Shuttles still count

- **WHEN** the active pattern needs 25 Ember/hr, the Ember Spindle produces 25, and a Shuttle uses all of it
- **THEN** the Ember requirement is met

#### Scenario: Progress pauses without decay

- **WHEN** a requirement has accumulated sustained time and its rate then falls below threshold
- **THEN** the accumulated time is retained unchanged until the rate recovers

#### Scenario: Pattern completion advances the active pattern

- **WHEN** the final incomplete requirement of the active pattern reaches its duration
- **THEN** the pattern is marked complete and the active pattern becomes the next uncompleted pattern

### Requirement: Eternal Pattern Never Completes

The system SHALL treat the 29th (eternal) pattern as a perpetual endgame sink whose requirement timers advance while its rate is met but whose requirements and pattern are never marked complete, and which is excluded from all pattern counts and from the all-patterns-complete condition.

#### Scenario: Eternal pattern excluded from counts

- **WHEN** every pattern including the eternal one is force-marked complete
- **THEN** the completed-pattern count is 28, not 29

#### Scenario: All-patterns-complete ignores the eternal pattern

- **WHEN** all 28 completable patterns are complete but the eternal pattern is not
- **THEN** the all-patterns-complete condition is satisfied

### Requirement: Pattern Milestones Gate Ascension And Zones

The system SHALL recognize pattern-completion milestones at 4, 8, 16, 22, and 28 completed patterns. The number of completed patterns SHALL be one of the gates of Ascension VII to X (see `ascension`) and of the Loom zones (see `zones`). Reaching the 28-pattern milestone SHALL also turn on the conversion of Weave Rate into Prestige Ranks.

#### Scenario: Ascension VII pattern gate

- **WHEN** Ascension VII eligibility is checked
- **THEN** it requires 8 completed patterns, and VIII/IX/X require 16/22/28 respectively

#### Scenario: Loom zone cap follows pattern count

- **WHEN** the player has completed 16 patterns
- **THEN** the Loom zone cap is zone 42, and reaching 28 patterns raises it to zone 50

#### Scenario: 28-pattern milestone enables conversion

- **WHEN** the 28th completable pattern completes
- **THEN** the Final Weave milestone is reached and Weave-Rate-to-Prestige-Rank conversion becomes active

### Requirement: Milestone popup

The system SHALL show a popup, and add a line to the log, each time the completed count reaches a milestone. The popup SHALL give the count out of 28 and the names of the four Loom zones tied to the milestone; the other gates of those zones still apply (see zones). When the milestone allows an Ascension level that the hero does not have yet (VII at 8 patterns, VIII at 16, IX at 22, X at 28), it SHALL also show that level's multiplier and cost. The popup for 28 patterns SHALL also announce the conversion of Weave Rate into Prestige Ranks. A milestone reached while the hero is fishing SHALL be announced when the fishing ends, and one reached while the game was closed SHALL be announced after a hero is loaded.

#### Scenario: Eighth pattern at Ascension VI

- **WHEN** a hero at Ascension VI completes the 8th pattern
- **THEN** the popup shows 8 of 28 patterns, the names of Zones 35-38, and Ascension VII with its 96x multiplier and 1,500 PR cost

#### Scenario: A pattern between milestones

- **WHEN** the 5th pattern completes
- **THEN** no milestone popup appears

### Requirement: Weave Rate To Prestige Rank Conversion

The system SHALL, only after all 28 completable patterns are complete, convert the current Weave Rate (the measured Woven Reality production rate in units/hr) into Prestige Ranks per hour using the self-multiplying formula `PR/hr = round(WR × (1 + WR/100))`, yielding roughly 1:1 at low rates and about 2.3× near the maximum. The highest true rate is 131.25 units/hr, with every Extractor at level 20 and the five Shuttles that lead to Woven Reality; it yields 304 PR/hr. A Weave Rate that is zero, negative, or non-finite SHALL yield 0 PR/hr. Conversion SHALL grant whole Prestige Ranks over real elapsed wall-clock time based on that rate, with elapsed time capped at 7 days to bound offline accrual. The time beyond 7 days SHALL be lost, not paid later.

One Prestige Rank SHALL be granted every `3600 ÷ PR/hr` seconds, rounded down to a whole second and never less than 1 second, so the hero can receive slightly more than the PR/hr shown. The clock SHALL start when the 28th pattern completes, or when a hero is loaded if that happened while the game was closed. The ranks SHALL go to the hero being played. The time since the last grant SHALL be paid at the rate measured when it is paid, including time when the game was closed.

#### Scenario: Conversion inactive before all patterns complete

- **WHEN** fewer than 28 completable patterns are complete
- **THEN** no Prestige Ranks are granted from Weave Rate regardless of Woven Reality production

#### Scenario: Self-multiplying formula

- **WHEN** the Weave Rate is 10 units/hr
- **THEN** the conversion yields 11 PR/hr; at 50 it yields 75 PR/hr; at 131 it yields 303 PR/hr

#### Scenario: Ranks arrive one at a time

- **WHEN** the Weave Rate stays at 50 units/hr, which yields 75 PR/hr
- **THEN** the hero being played gains 1 Prestige Rank every 48 seconds

#### Scenario: Rounding pays slightly more than the shown rate

- **WHEN** the Weave Rate stays at the maximum of 131.25 units/hr, which yields 304 PR/hr
- **THEN** the hero gains 1 Prestige Rank every 11 seconds, about 327 per hour

#### Scenario: Time with the game closed is paid

- **WHEN** the conversion is active, the game is closed for 8 hours, and the Weave Rate is 50 units/hr when a hero is loaded again
- **THEN** that hero gains 600 Prestige Ranks for those 8 hours

#### Scenario: Ten days away

- **WHEN** the conversion is active, the game is closed for 10 days, and the Weave Rate is 50 units/hr when a hero is loaded again
- **THEN** that hero gains 12,600 Prestige Ranks for 7 days, and the other 3 days are never paid

#### Scenario: Non-positive or invalid rate yields nothing

- **WHEN** the Weave Rate is 0, negative, or non-finite
- **THEN** the conversion yields 0 PR/hr

### Requirement: Wall-Clock Timing And Surge Exclusion

The system SHALL run all Loom timers — Shuttle construction, Extractor upgrade lockouts, neighbor unlocking, pattern sustain durations, and Weave-Rate conversion accrual — on real wall-clock time rather than tick-accelerated time, and SHALL skip Loom processing entirely during a Chrono Surge so that surge acceleration does not advance Loom timers. The Loom SHALL have one clock for the whole account, saved in `loom.json`, that says up to which moment it has been credited. Every tick SHALL credit the real time since that moment, at most 7 days, and move the clock to the present, so that no time is credited twice or left out, whichever hero is in play. The real seconds that a Chrono Surge takes are credited after it. The conversion counts from its last grant instead.

If the computer's clock shows an earlier time than the Loom's, nothing SHALL be credited and the Loom SHALL go on from the earlier time. Save files that are replaced during play SHALL restart the Loom's clock at the present (see time-vault). A `loom.json` from a version that did not save the clock SHALL be read as credited up to the latest save of any hero that has been played, because the Loom was saved together with that hero, or up to the moment the file was written if that is earlier.

Outside a Chrono Surge, the Loom SHALL run on every game tick, also while the hero fishes, explores a dungeon, or plays a minigame.

#### Scenario: Chrono Surge does not accelerate the Loom

- **WHEN** a Chrono Surge is active
- **THEN** the Loom is not ticked and its construction, upgrade, and sustain timers do not advance from the surge

#### Scenario: Timers measured in real time

- **WHEN** wall-clock time elapses between ticks
- **THEN** Loom timers advance by the real elapsed seconds

#### Scenario: The computer's clock is set backwards

- **WHEN** the computer's clock is set back by 3 days
- **THEN** the Loom is credited nothing at that moment, and goes on as usual afterwards

#### Scenario: First start after an update

- **WHEN** a `loom.json` without a clock is loaded, one hero was last saved yesterday, and another one a week ago
- **THEN** the Loom is credited with 1 day, whichever of them is opened

#### Scenario: Fishing does not stop the Loom

- **WHEN** the hero fishes for 10 minutes
- **THEN** production, construction, upgrades, and pattern progress all advance by those 10 minutes

### Requirement: Loom progress while the game is closed

When a hero is loaded, the system SHALL credit the Loom with the time since the Loom's own clock, at most 7 days, whatever the hero's own time away is. Time on the start screen counts too. Shuttle construction, Extractor upgrades, Extractor and Shuttle production, the unlocking of Extractors, and pattern progress SHALL advance by that time, simulated in steps of 10 seconds at the true production rates. Several patterns MAY complete one after another. Time that the computer spends asleep while a hero is in play SHALL count in the same way, however short it is. After more than 60 seconds away, the combat log SHALL say that the Loom produced resources and, if any patterns were completed, how many (no screen shows that log today, see `terminal-interface`).

#### Scenario: A pattern completes while away

- **WHEN** First Thread needs 1 more hour, the Ember Spindle and the Silence Well each produce 25 units/hr, and the game is closed for 2 hours
- **THEN** First Thread is complete when a hero is loaded, and Still Waters has 1 of its 2 hours
- **AND** the combat log reports 1 completed pattern

#### Scenario: Long absence

- **WHEN** the game is closed for 10 days
- **THEN** the Loom advances by 7 days

#### Scenario: An upgrade finishes overnight

- **WHEN** an Extractor's upgrade from level 1 needs 2 more hours, and the game is closed for 8 hours
- **THEN** the Extractor is at level 2 when a hero is loaded, and has produced 37.5 units/hr for 6 hours

#### Scenario: A second hero does not bring more time

- **WHEN** one hero was played until a minute ago, and the player opens a second hero who was last saved a week ago
- **THEN** the Loom advances by 1 minute, not by a week

#### Scenario: Laptop closed overnight

- **WHEN** the computer sleeps for 8 hours with a hero in play
- **THEN** the Loom advances by 8 hours
