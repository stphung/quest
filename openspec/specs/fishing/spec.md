# Fishing Specification

## Purpose

Fishing is a parallel idle-progression track in which the hero discovers fishing spots, runs timed catch sessions, and advances through 40 fishing ranks that raise catch rarity. It grants character experience and occasional equipment drops, and it is the sole path to the Storm Leviathan — the climactic catch required before the Stormbreaker can be forged. Fishing runs on the same fixed tick loop as combat but is mutually exclusive with it: on any given tick the hero is either fighting or fishing, never both.

## Requirements

### Requirement: Fishing Spot Discovery

The system SHALL roll for the discovery of a new fishing spot each time the hero defeats an ordinary enemy in the open world, with a 5 percent chance per kill. Defeating a subzone boss or a zone boss SHALL NOT roll for a spot. A discovery SHALL be suppressed when a fishing session is already active, when the hero is inside a dungeon, or when a dungeon was discovered on the same kill. On discovery the system SHALL immediately begin a new fishing session at a randomly chosen spot and announce the spot by name (the ticker says only that a spot was found today). Each of the 8 spots SHALL be equally likely, and they differ only in name. There SHALL be no prestige-rank requirement to discover fishing.

#### Scenario: Spot found after a kill

- **WHEN** the hero defeats an ordinary enemy while not fishing and not in a dungeon, and the 5 percent discovery roll succeeds
- **THEN** a new fishing session begins at a randomly selected spot and a discovery message naming that spot is reported

#### Scenario: No discovery while already fishing

- **WHEN** a fishing-spot discovery is rolled while a fishing session is already active
- **THEN** no new spot is discovered and the existing session continues undisturbed

#### Scenario: No discovery inside a dungeon

- **WHEN** a fishing-spot discovery is rolled while the hero is inside a dungeon
- **THEN** no fishing spot is discovered

#### Scenario: Boss kills do not roll

- **WHEN** the hero defeats a subzone boss or a zone boss
- **THEN** no fishing-spot roll is made for that kill

### Requirement: Fishing Session Structure

The system SHALL create each fishing session at one of 8 named spots with a randomly chosen quota of 3 to 8 fish (inclusive) to catch, each number equally likely. A session SHALL cycle each fish through three phases in order — Casting, then Waiting for a bite, then Reeling in — with each phase running a randomly rolled duration: Casting 5 to 15 ticks (0.5 to 1.5 seconds), Waiting 10 to 80 ticks (1.0 to 8.0 seconds), and Reeling 5 to 30 ticks (0.5 to 3.0 seconds). Every duration in a range SHALL be equally likely, so before any bonus a fish takes 2 to 12.5 seconds, and 7.25 seconds on average. A fish SHALL be caught at the end of the Reeling phase, after which the session SHALL either start a new Casting phase for the next fish or, once the quota is met, end with the spot reported as depleted. The quota SHALL be checked once per reel, so a reel that lands two fish can end the session one fish over it.

#### Scenario: Phase progression for one fish

- **WHEN** a session is in the Casting phase and the phase timer reaches zero
- **THEN** the session advances to the Waiting phase with a freshly rolled duration, then to Reeling, and catches a fish when the Reeling timer expires

#### Scenario: Session ends when quota is met

- **WHEN** a catch brings the number of fish caught up to the session's quota of 3 to 8 fish
- **THEN** the session ends, the spot is reported as depleted, and no further catches occur at that spot

### Requirement: Sessions run without player input

The system SHALL run a fishing session from start to finish by itself. In normal play the player SHALL NOT be able to start, skip, or cancel a session. Prestiging SHALL end it. A session SHALL NOT be saved, so it also ends whenever the hero is loaded from a save file again, for example after the game is closed or a Time Vault snapshot is restored. Each fish SHALL pay out at the moment it is caught, so an early end costs only the fish not yet caught.

#### Scenario: Game closed in the middle of a session

- **WHEN** the player closes the game after catching 3 fish of a 6-fish quota
- **THEN** the hero keeps the experience and the fish counts from those 3 fish
- **AND** the next time the hero is loaded there is no fishing session, and combat goes on

### Requirement: Fishing And Combat Mutual Exclusivity

The hero SHALL never fight and fish in the same tick. While a fishing session is active, combat, the health recovery that follows a kill, and the arrival of the next enemy SHALL wait until it is over (see `game-loop` for what else waits).

#### Scenario: Fishing suspends combat

- **WHEN** a tick runs while a fishing session is active
- **THEN** the fishing session is advanced and no combat is resolved for that tick

#### Scenario: Wounded hero finds a spot

- **WHEN** a hero with 40 of 100 HP left finds a fishing spot with the kill that ended a fight
- **THEN** the hero stays at 40 HP for the whole session, and starts to recover when it ends

#### Scenario: Play time still credited while fishing

- **WHEN** ten ticks elapse during an active fishing session
- **THEN** one second of play time is credited even though no combat occurred

### Requirement: Catch Rarity Rolling

The system SHALL assign every catch a rarity of Common, Uncommon, Rare, Epic, or Legendary using base probabilities of 60, 25, 10, 4, and 1 percent respectively. At ranks 6, 11, 16, 21, 26, 31, and 36 the system SHALL shift these odds by −2 percentage points Common, +1 Uncommon, +0.5 Rare, +0.3 Epic, and +0.2 Legendary, cumulatively, so higher ranks yield rarer fish. Fishing rank SHALL be the only thing that changes these odds:

| Fishing rank | Common | Uncommon | Rare | Epic | Legendary |
|---|---|---|---|---|---|
| 1–5 | 60% | 25% | 10% | 4% | 1% |
| 6–10 | 58% | 26% | 10.5% | 4.3% | 1.2% |
| 11–15 | 56% | 27% | 11% | 4.6% | 1.4% |
| 16–20 | 54% | 28% | 11.5% | 4.9% | 1.6% |
| 21–25 | 52% | 29% | 12% | 5.2% | 1.8% |
| 26–30 | 50% | 30% | 12.5% | 5.5% | 2% |
| 31–35 | 48% | 31% | 13% | 5.8% | 2.2% |
| 36–40 | 46% | 32% | 13.5% | 6.1% | 2.4% |

Common SHALL also never fall below a floor of 10 percent, but no rank comes near it.

#### Scenario: Base odds at rank 1

- **WHEN** a fish rarity is rolled at fishing rank 1
- **THEN** the odds are 60 percent Common, 25 percent Uncommon, 10 percent Rare, 4 percent Epic, and 1 percent Legendary

#### Scenario: Rarer fish at high rank

- **WHEN** a fish rarity is rolled at fishing rank 40
- **THEN** the odds are 46 percent Common, 32 percent Uncommon, 13.5 percent Rare, 6.1 percent Epic, and 2.4 percent Legendary

#### Scenario: First shift comes at rank 6

- **WHEN** a hero moves from fishing rank 5 to rank 6
- **THEN** the chance of a Legendary fish rises from 1 to 1.2 percent, after staying the same for ranks 1 through 5

### Requirement: Catch Rewards And Progress

The system SHALL award character experience for each caught fish based on its rarity — Common 50 to 100, Uncommon 150 to 250, Rare 400 to 600, Epic 1,000 to 1,500, and Legendary 3,000 to 5,000 — multiplied by the hero's prestige multiplier and rounded down before being added to character experience, resolving any resulting level-ups. Every amount in a range SHALL be equally likely. The multiplier leaves out Charisma, and no other bonus applies to fish (see `character-progression`). Each catch SHALL increment the total fish caught count, and Legendary catches SHALL additionally increment the legendary catch count. Progress toward the next fishing rank SHALL increment only while the current rank is below the effective maximum rank; total fish caught SHALL always increment regardless of rank cap.

#### Scenario: Experience scaled by prestige

- **WHEN** the hero catches a fish while at a prestige rank above zero
- **THEN** the fish's base experience is multiplied by the prestige multiplier and added to character experience, triggering level-ups if the threshold is crossed

#### Scenario: Progress halts at the rank cap but the tally continues

- **WHEN** the hero catches a fish while already at the effective maximum fishing rank
- **THEN** the total fish caught count increases but progress toward the next rank does not

### Requirement: Fishing Rank Progression

The system SHALL provide 40 fishing ranks grouped into 8 named tiers, advancing the rank whenever accumulated progress reaches the fish requirement for the current rank, with any excess carried over to the next rank. The fish needed to leave each rank SHALL be:

| Tier | Ranks | Fish needed at each rank | Total fish to reach the tier |
|---|---|---|---|
| Novice | 1–5 | 100 | 0 |
| Apprentice | 6–10 | 200 | 500 |
| Journeyman | 11–15 | 400 | 1,500 |
| Expert | 16–20 | 800 | 3,500 |
| Master | 21–25 | 1,500 | 7,500 |
| Grandmaster | 26–30 | 2,000 | 15,000 |
| Mythic | 31–35 | 4,000; 6,000; 10,000; 16,000; 25,000 | 25,000 |
| Transcendent | 36–40 | 40,000; 65,000; 100,000; 160,000 for ranks 36–39 | 86,000 |

Reaching rank 30 therefore takes 23,000 fish in all, and reaching rank 40, the last one, takes 451,000. The effective maximum rank SHALL be 30 by default, raised to 40 only when the Haven Fishing Dock tier 4 bonus grants +10, and the rank SHALL never exceed this effective maximum. Every hero has a fishing rank and progress of their own, which prestige keeps (see `character-progression`). Some challenge wins also raise the rank (see `challenges`, which also says where the maximum does not hold today). A rank won this way SHALL leave the progress toward the next rank as it was.

#### Scenario: Rank up with carryover

- **WHEN** progress toward the next rank reaches or exceeds the current rank's fish requirement and the hero is below the effective maximum rank
- **THEN** the rank increases by one, the requirement is subtracted, any surplus carries into the next rank, and a rank-up message is reported

#### Scenario: Capped at 30 without the Haven bonus

- **WHEN** the hero reaches rank 30 without the Fishing Dock tier 4 bonus
- **THEN** the rank cannot advance to 31 no matter how many more fish are caught

#### Scenario: Extended to 40 with Fishing Dock tier 4

- **WHEN** the Fishing Dock tier 4 bonus of +10 maximum rank is active
- **THEN** the effective maximum fishing rank becomes 40 and progression may continue past rank 30

### Requirement: Item Drops From Catches

The system SHALL roll for an equipment drop on every catch, with a drop chance determined by the fish's rarity: 5 percent for Common and Uncommon, 15 percent for Rare, 35 percent for Epic, and 75 percent for Legendary. A dropped item's rarity SHALL match the fish rarity, mapping Common to Common, Uncommon to Magic, Rare to Rare, Epic to Epic, and Legendary to Legendary, and its item level SHALL be derived from the hero's current zone (10 times the zone id). The `items` capability covers the item's slot and stats, and what happens to it afterward.

#### Scenario: Legendary catch usually drops loot

- **WHEN** the hero catches a Legendary fish
- **THEN** an item drop is rolled at 75 percent, and any dropped item is Legendary rarity at the current zone's item level

#### Scenario: Common catch rarely drops loot

- **WHEN** the hero catches a Common fish
- **THEN** an item drop is rolled at only 5 percent, and any dropped item is Common rarity

### Requirement: Haven And God-Item Fishing Bonuses

The system SHALL apply Haven bonuses to fishing when present: the Garden bonus SHALL reduce Casting, Waiting, and Reeling phase durations by a percentage; the Fishing Dock bonus SHALL grant a percentage chance to catch two fish instead of one on a single reel; and the Fishing Dock tier 4 bonus SHALL raise the maximum fishing rank by 10. The fishing-speed Storm Sigils SHALL be added to the Garden reduction. God-item fishing timer reduction SHALL stack multiplicatively with that sum, and every reduced phase duration SHALL be at least 1 tick. Each of the two steps SHALL round down to a whole tick, and a sum of 100 percent or more SHALL give a 1-tick phase. The first Casting phase of a session is rolled when the spot is found, and no bonus shortens it. When a double catch occurs, each of the two fish SHALL independently roll its own rarity, experience, item drop, and Storm Leviathan chance. The size of each bonus is set in `haven`, `stormglass`, and `god-items`.

#### Scenario: Timer reductions stack multiplicatively

- **WHEN** a phase duration is reduced by both a Garden bonus and a god-item bonus
- **THEN** the reductions apply one after the other (multiplicatively) and the final duration is never below 1 tick
- **AND** an 80-tick wait with a 40 percent Garden bonus and a 50 percent god-item bonus becomes 48 ticks, then 24

#### Scenario: Garden and sigil reductions are added

- **WHEN** an 80-tick wait is reduced by a 40 percent Garden bonus and a 20 percent fishing-speed sigil
- **THEN** it is shortened by 60 percent, to 32 ticks

#### Scenario: Double catch on one reel

- **WHEN** the Fishing Dock double-fish chance succeeds on a reel
- **THEN** two fish are caught in that reel, each independently rolled for rarity, experience, item drop, and Storm Leviathan chance

### Requirement: Storm Leviathan Hunt

The system SHALL make the Storm Leviathan available only at fishing rank 40 or higher and only on Legendary catches. The hunt SHALL require 10 progressive encounters before the beast can be caught, each Legendary catch rolling against the encounter's fixed chance in sequence: 5, 3, 4, 5, 4, 3, 2, 1.5, 1, and 0.8 percent for encounters 1 through 10. Each successful roll SHALL count as an encounter in which the Leviathan appears and escapes, incrementing the encounter counter; the hero SHALL still land an ordinary Legendary fish on that catch. Without a Storm Lure, the 10 encounters take about 498 Legendary catches on average. After all 10 encounters are complete, each subsequent Legendary catch SHALL have a 25 percent chance to catch the Storm Leviathan, awarding 10,000 to 15,000 experience times the prestige multiplier, marking the Leviathan as caught, and unlocking the ability to forge the Stormbreaker at the Storm Forge (see `haven`). When that roll fails, the hero SHALL land an ordinary Legendary fish. The Leviathan SHALL count as a Legendary fish in the hero's catch counts and in the item roll. Every hero has an encounter count of their own, and prestige does not reset it. The count SHALL stay at 10 after a catch, so each later Legendary catch by that hero has the same 25 percent chance to land the Leviathan again.

#### Scenario: No Leviathan below rank 40

- **WHEN** a Legendary fish is caught while the fishing rank is below 40
- **THEN** no Storm Leviathan encounter or catch can occur

#### Scenario: Progressive escape

- **WHEN** a Legendary fish is caught at rank 40 with fewer than 10 encounters recorded and the current encounter's chance roll succeeds
- **THEN** the Leviathan appears and escapes, and the encounter counter increases by one
- **AND** the hero lands an ordinary Legendary fish, with its usual experience and item roll

#### Scenario: Catch after ten encounters

- **WHEN** a Legendary fish is caught at rank 40 with all 10 encounters complete and the 25 percent catch roll succeeds
- **THEN** the Storm Leviathan is caught, 10,000 to 15,000 experience times the prestige multiplier is awarded, and Stormbreaker forging becomes available

#### Scenario: Leviathan caught again

- **WHEN** a hero who has already caught the Storm Leviathan catches another Legendary fish at rank 40
- **THEN** there is a 25 percent chance that it is the Storm Leviathan again, for the same experience

### Requirement: Storm Lure Assistance

The system SHALL support an optional Storm Lure — a Stormglass consumable — that improves the Storm Leviathan hunt while active (see `stormglass` for its price and when it can be bought). When the lure is active the system SHALL add a bonus, in percentage points, to both the encounter chance and the post-encounter catch chance. The bonus SHALL be the sum of two parts:

- **Tracking**: 1.5 points for each encounter that came while a lure was active. It SHALL be permanent and carry over to later lures. An encounter without a lure SHALL add nothing, so a hero's first lure starts with no tracking bonus.
- **Miss ramp**: 0.5 points for each Legendary catch that brings no encounter while the lure is active, up to 10 points. It SHALL go back to zero when an encounter comes and when a new lure is bought.

The lure SHALL be used up by the encounter it brings. A Legendary catch that brings no encounter SHALL NOT use it up. Lure purchases SHALL be disabled once all 10 encounters are done. A lure already active at that point, from a save made before this limit, SHALL keep its effect on the catch chance, and the next Legendary catch SHALL use it up whether or not it lands the Leviathan. The one exception is a lure whose bonus is still 0, which stays active until the Leviathan is caught.

#### Scenario: Lure raises the odds and is consumed on an encounter

- **WHEN** the Storm Lure is active and a Legendary catch produces a Leviathan encounter
- **THEN** the encounter fires with the boosted chance, the lure is consumed, the tracking bonus grows by 1.5 percentage points, and the miss ramp resets to zero

#### Scenario: Miss ramp accumulates on failed legendaries

- **WHEN** the Storm Lure is active and a Legendary catch yields no encounter
- **THEN** the miss-ramp bonus increases by 0.5 percentage points, up to a cap of 10, improving the odds of the next attempt
- **AND** the lure stays active

#### Scenario: First lure starts with no bonus

- **WHEN** a hero who had 3 encounters without a lure buys a first Storm Lure and catches a Legendary fish
- **THEN** the chance of encounter 4 on that catch is the plain 5 percent
- **AND** if it does not come, the next Legendary catch has a 5.5 percent chance

#### Scenario: Second lure keeps the tracking bonus only

- **WHEN** a hero's first lure brought an encounter after 6 misses, and the hero buys a second lure
- **THEN** the second lure starts with a bonus of 1.5 points from tracking and none from the miss ramp

### Requirement: Leviathan notices pause the game

The system SHALL show a notice for a Leviathan encounter, with the number of encounters so far out of 10. It SHALL also show one when the Leviathan gets away from a catch roll that had a lure bonus. Each notice SHALL say if a lure was used up. A catch roll that fails without a lure bonus SHALL give no notice. While one of these notices is open no game tick SHALL run, so fishing and combat stand still. Only Enter SHALL close it. During a Chrono Surge (see `stormglass`) encounters SHALL count as usual, but SHALL NOT bring a notice then or later.

Known gap: the notice for the 10th encounter says today that the beast is defeated, although it still has to be caught.

#### Scenario: Encounter notice holds the game

- **WHEN** a hero's third encounter happens in normal play
- **THEN** a notice shows 3 of 10 encounters, and fishing waits until the player presses Enter
- **AND** any other key leaves the notice open

#### Scenario: Encounter during a Chrono Surge

- **WHEN** an encounter happens during a Chrono Surge
- **THEN** the encounter count rises by one and no notice is shown

### Requirement: Rank and hunt progress on the fishing screen

While a session is active the system SHALL show the hero's fishing rank and the progress toward the next rank. On a terminal of at least 80x30 it SHALL also show the fish caught out of the quota and the name of the current phase; smaller terminals leave these two out. At rank 40 the hunt SHALL take the place of the rank progress: it SHALL show how many of the 10 encounters are done and, while a Storm Lure is active, the lure's bonus. Once all 10 encounters are done, an active lure SHALL show the full catch chance instead. After any hero on the account has caught the Storm Leviathan, every hero at rank 40 SHALL see a finished hunt there, even one with encounters still to go.

#### Scenario: Hunt in progress

- **WHEN** a rank 40 hero with 4 encounters and a Storm Lure worth 6.5 points is fishing, and no hero has caught the Leviathan
- **THEN** the screen shows 4 of 10 encounters and a lure bonus of 6.5 percent

#### Scenario: Another hero has finished the hunt

- **WHEN** a rank 40 hero with 2 encounters is fishing, and another hero on the account has caught the Storm Leviathan
- **THEN** the screen shows the hunt as finished, although this hero has only 2 encounters
