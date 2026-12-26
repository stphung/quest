# Fishing

## Purpose

The hero discovers fishing spots, earns XP and equipment, and advances through 40 ranks. Rarer catches become more likely with rank. Fishing is the only way to catch the Storm Leviathan and meet the account's catch requirement for forging the Stormbreaker.

## Requirements

### Requirement: Find a fishing spot after an ordinary kill

After an ordinary overworld kill the hero SHALL have a 5% chance to find a spot at any Prestige Rank, unless the kill found a dungeon first. Boss kills, kills inside a dungeon and an active fishing session exclude the roll. Discovery SHALL start fishing immediately. The ticker announces the find during normal play. All 8 spots are equally likely and differ only in name, which the game does not display.

#### Scenario: Spot found after a kill

- **WHEN** an ordinary overworld kill reveals no dungeon and the 5% fishing roll succeeds
- **THEN** a new fishing session begins at a randomly selected spot, and the ticker says that a fishing spot was found

#### Scenario: No discovery while already fishing

- **WHEN** the hero is already fishing
- **THEN** no new discovery roll occurs and the existing session continues undisturbed

#### Scenario: No discovery inside a dungeon

- **WHEN** a hero defeats an ordinary enemy in a dungeon
- **THEN** there is no fishing discovery roll

#### Scenario: Boss kills do not roll

- **WHEN** the hero defeats a subzone boss or a zone boss
- **THEN** no fishing-spot roll is made for that kill

#### Scenario: The dungeon takes priority

- **WHEN** an ordinary kill reveals a dungeon
- **THEN** the hero enters it and skips the fishing roll for that kill

### Requirement: Cast, wait and reel until the quota is met

The game SHALL choose a quota of 3–8 fish uniformly. Each reel follows three phases, each with a fresh uniform duration in whole ticks. Before bonuses, one cycle takes 2–12.5 seconds, averaging 7.25 seconds. The hero SHALL land the catch at the end of Reeling, then check the quota once for the whole reel. Below quota a new cast begins. A double catch can finish one fish over quota.

#### Scenario: Time a reel before bonuses

- **WHEN** a session starts or the hero casts again
- **THEN** these phases run in order with both endpoints included

| Phase | Ticks | Seconds |
|---|---|---|
| Casting | 5–15 | 0.5–1.5 |
| Waiting for a bite | 10–80 | 1.0–8.0 |
| Reeling in | 5–30 | 0.5–3.0 |

#### Scenario: Phase progression for one fish

- **WHEN** a session is in the Casting phase and the phase timer reaches zero
- **THEN** the session advances to the Waiting phase with a freshly rolled duration, then to Reeling, and catches a fish when the Reeling timer expires

#### Scenario: Session ends when quota is met

- **WHEN** a completed reel brings the number of fish caught up to or past the session's quota of 3 to 8 fish
- **THEN** the session ends and no further catches occur at that spot

### Requirement: Sessions run without player input

Fishing SHALL run automatically. In normal play the player cannot start, skip or cancel a session. Prestige ends it. Sessions are never saved, so loading a hero after a restart or a Time Vault restore also ends the session. Every fish SHALL pay out when caught. An early end costs only the fish still to come.

#### Scenario: Game closed in the middle of a session

- **WHEN** the player closes the game after catching 3 fish of a 6-fish quota
- **THEN** the hero keeps the experience and the fish counts from those 3 fish
- **AND** the next time the hero is loaded there is no fishing session, and combat goes on

### Requirement: Pause combat while fishing

The hero SHALL never fight and fish in the same tick. While a fishing session is active, combat, the health recovery that follows a kill, and the arrival of the next enemy SHALL wait until it is over (see [`game-loop`](../game-loop/spec.md) for what else waits).

#### Scenario: Fishing suspends combat

- **WHEN** a tick runs while a fishing session is active
- **THEN** the fishing session is advanced and no combat is resolved for that tick

#### Scenario: Wounded hero finds a spot

- **WHEN** a hero with 40 of 100 HP left finds a fishing spot with the kill that ended a fight
- **THEN** the hero stays at 40 HP for the whole session, and starts to recover when it ends

#### Scenario: Play time still credited while fishing

- **WHEN** ten ticks elapse during an active fishing session
- **THEN** one second of play time is credited even though no combat occurred

### Requirement: Roll catch rarity from fishing rank

Only fishing rank SHALL change catch rarity odds. Each step at ranks 6, 11, 16, 21, 26, 31 and 36 moves 2 percentage points from Common to Uncommon (+1), Rare (+0.5), Epic (+0.3) and Legendary (+0.2). Common stays above its 10% floor at every rank.

#### Scenario: Roll a fish at a given rank

- **WHEN** the hero catches a fish
- **THEN** the odds follow the hero's fishing rank when Reeling ends, before counting any fish from that reel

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

#### Scenario: Base odds at rank 1

- **WHEN** a fish rarity is rolled at fishing rank 1
- **THEN** the odds are 60 percent Common, 25 percent Uncommon, 10 percent Rare, 4 percent Epic, and 1 percent Legendary

#### Scenario: Rarer fish at high rank

- **WHEN** a fish rarity is rolled at fishing rank 40
- **THEN** the odds are 46 percent Common, 32 percent Uncommon, 13.5 percent Rare, 6.1 percent Epic, and 2.4 percent Legendary

#### Scenario: First shift comes at rank 6

- **WHEN** a hero moves from fishing rank 5 to rank 6
- **THEN** the chance of a Legendary fish rises from 1 to 1.2 percent, after staying the same for ranks 1 through 5

### Requirement: Show the name and rarity of the catch

In ordinary play the ticker SHALL identify each fish caught. Each rarity has five equally likely names for ordinary catches. A Storm Leviathan catch gets its own announcement.

Known gap: The ticker calls an Uncommon fish “Magic”, using the name of its equipment rarity. Its XP and drop chance still follow the Uncommon row.

#### Scenario: An Uncommon fish on the line

- **WHEN** the hero reels in a Trout
- **THEN** the ticker identifies it as an Uncommon catch

### Requirement: Award XP and count each catch

Each catch SHALL award character XP from a uniform whole number in its rarity range, multiplied by the prestige multiplier and rounded down. Charisma and other XP bonuses do not apply (see [`character-progression`](../character-progression/spec.md)). Resolve level-ups after the reel. Each fish counts toward the hero's total and, if Legendary, the Legendary count. Only catches below the current rank cap SHALL add progress toward the next fishing rank.

#### Scenario: Roll base XP for a fish

- **WHEN** the hero lands an ordinary fish
- **THEN** the game rolls XP in its row before applying prestige, including both endpoints

| Rarity | Base XP |
|---|---|
| Common | 50–100 |
| Uncommon | 150–250 |
| Rare | 400–600 |
| Epic | 1,000–1,500 |
| Legendary | 3,000–5,000 |

#### Scenario: Experience scaled by prestige

- **WHEN** the hero catches a fish while at a prestige rank above zero
- **THEN** the fish's base experience is multiplied by the prestige multiplier and added to character experience, triggering level-ups if the threshold is crossed

#### Scenario: Progress halts at the rank cap but the tally continues

- **WHEN** the hero catches a fish while already at the effective maximum fishing rank
- **THEN** the total fish caught count increases but progress toward the next rank does not

### Requirement: Advance through 40 fishing ranks

Each hero SHALL start at rank 1 and keep rank and progress through prestige (see [`character-progression`](../character-progression/spec.md)). On reaching a requirement below the cap, the hero SHALL gain a rank, carry over excess fish and receive a rank-up message. Without challenge rewards or time at the cap, reaching rank 30 takes 23,000 fish and reaching rank 40 takes 451,000.

#### Scenario: Move through the eight fishing tiers

- **WHEN** the hero advances by catches alone with the necessary ranks open
- **THEN** each rank costs the listed number of fish to leave and each tier begins at the listed total

| Tier | Ranks | Fish needed at each rank | Total fish to reach the tier |
|---|---|---|---|
| Novice | 1–5 | 100 | 0 |
| Apprentice | 6–10 | 200 | 500 |
| Journeyman | 11–15 | 400 | 1,500 |
| Expert | 16–20 | 800 | 3,500 |
| Master | 21–25 | 1,500 | 7,500 |
| Grandmaster | 26–30 | 2,000 | 15,000 |
| Mythic | 31–35 | 4,000, 6,000, 10,000, 16,000, 25,000 | 25,000 |
| Transcendent | 36–40 | 40,000, 65,000, 100,000, 160,000 for ranks 36–39 | 86,000 |

#### Scenario: Rank up with carryover

- **WHEN** progress toward the next rank reaches or exceeds the current rank's fish requirement and the hero is below the effective maximum rank
- **THEN** the rank increases by one, the requirement is subtracted, any surplus carries into the next rank, and a rank-up message is reported

### Requirement: Raise the rank cap with the Fishing Dock

The maximum fishing rank SHALL be 30 until the Haven's Tier 4 Fishing Dock raises it by 10 to 40. Neither catches nor challenge rewards can raise the hero above the current limit. A rank awarded by [`challenges`](../challenges/spec.md) SHALL leave fish progress unchanged. Awarded ranks over the limit pay Stormglass instead.

#### Scenario: Capped at 30 without the Haven bonus

- **WHEN** the hero reaches rank 30 without the Fishing Dock tier 4 bonus
- **THEN** the rank cannot advance to 31 no matter how many more fish are caught

#### Scenario: Extended to 40 with Fishing Dock tier 4

- **WHEN** the Fishing Dock tier 4 bonus of +10 maximum rank is active
- **THEN** the effective maximum fishing rank becomes 40 and progression may continue past rank 30

#### Scenario: A challenge grants a rank

- **WHEN** a rank 5 hero with 90 fish toward the next rank wins one fishing rank
- **THEN** the hero is rank 6 with 90 of the 200 fish needed for rank 7

### Requirement: Roll an item for every catch

Each catch SHALL roll an item at the current zone's level, 10 times its number. Chances are 5% for Common or Uncommon, 15% for Rare, 35% for Epic and 75% for Legendary. The item matches the fish's rarity except that an Uncommon fish gives a Magic item. See [`items`](../items/spec.md) for slots, stats, equipment and salvage.

#### Scenario: Legendary catch usually drops loot

- **WHEN** the hero catches a Legendary fish
- **THEN** an item drop is rolled at 75 percent, and any dropped item is Legendary rarity at the current zone's item level

#### Scenario: Common catch rarely drops loot

- **WHEN** the hero catches a Common fish
- **THEN** an item drop is rolled at only 5 percent, and any dropped item is Common rarity

### Requirement: Shorten fishing phases with bonuses

The first cast SHALL always use its full duration. Waiting, Reeling and every later cast SHALL first use the sum of the Garden and fishing speed sigil reductions, then the God Item reduction on the time left. Round down to whole ticks after each step with a minimum of 1 tick, including at 100% or more. See [`haven`](../haven/spec.md), [`stormglass`](../stormglass/spec.md) and [`god-items`](../god-items/spec.md) for bonus amounts.

#### Scenario: Timer reductions stack multiplicatively

- **WHEN** a phase duration is reduced by both a Garden bonus and a god-item bonus
- **THEN** the reductions apply one after the other (multiplicatively) and the final duration is never below 1 tick
- **AND** an 80-tick wait with a 40 percent Garden bonus and a 50 percent god-item bonus becomes 48 ticks, then 24

#### Scenario: Garden and sigil reductions are added

- **WHEN** an 80-tick wait is reduced by a 40 percent Garden bonus and a 20 percent fishing-speed sigil
- **THEN** it is shortened by 60 percent, to 32 ticks

#### Scenario: Only the first cast is exempt

- **WHEN** the first cast and the next cast each roll 10 ticks with a 40% Garden reduction and no other speed bonus
- **THEN** the first lasts 10 ticks and the second lasts 6

### Requirement: Resolve both fish on a double catch

Each reel SHALL have the Fishing Dock's chance to land two fish (see [`haven`](../haven/spec.md)). Each fish rolls rarity, XP, loot and any eligible Leviathan chance separately. Both SHALL use the fishing rank when Reeling ends. The first fish's encounter and lure changes apply to the second fish. The game checks rank advancement only after both fish. Both count toward the fish the spot holds.

#### Scenario: Double catch on one reel

- **WHEN** the Fishing Dock double-fish chance succeeds on a reel
- **THEN** two fish are caught in that reel, each with its own rarity, XP, item and eligible hunt rolls

#### Scenario: A double catch crosses a rank boundary

- **WHEN** the hero at rank 5 has 99 fish toward rank 6 and lands two fish with one fish left in the session
- **THEN** both fish use rank 5 odds, the hero reaches rank 6 with 1 fish carried over, and the session ends one fish above quota

#### Scenario: The first fish finishes the encounters

- **WHEN** a rank 40 hero lands two Legendary fish and the first brings encounter 10
- **THEN** the second fish has a 25% chance to be the Storm Leviathan on the same reel

### Requirement: Meet the Storm Leviathan ten times

Only Legendary catches at fishing rank 40 or higher SHALL roll for the Storm Leviathan. Each hero tracks encounters separately and keeps them through prestige. The chances for encounters 1–10 in order SHALL be 5%, 3%, 4%, 5%, 4%, 3%, 2%, 1.5%, 1% and 0.8%. Success advances the count by one. The beast escapes and the hero still lands an ordinary Legendary fish. Without a Storm Lure the ten encounters take about 498 Legendary catches on average.

#### Scenario: No Leviathan below rank 40

- **WHEN** a Legendary fish is caught while the fishing rank is below 40
- **THEN** no Storm Leviathan encounter or catch can occur

#### Scenario: Progressive escape

- **WHEN** a Legendary fish is caught at rank 40 with fewer than 10 encounters recorded and the current encounter's chance roll succeeds
- **THEN** the Leviathan appears and escapes, and the encounter counter increases by one
- **AND** the hero lands an ordinary Legendary fish, with its usual experience and item roll

### Requirement: Catch the Storm Leviathan

After encounter 10 each eligible Legendary catch SHALL have a 25% base chance to land the Storm Leviathan. A miss yields an ordinary Legendary fish. A success pays 10,000–15,000 base XP, counts as Legendary for totals and loot, marks the catch for that hero and meets the account's catch requirement for the Storm Forge (see [`haven`](../haven/spec.md)). The encounter count SHALL stay at 10 and later catches keep the same base chance.

#### Scenario: Catch after ten encounters

- **WHEN** a Legendary fish is caught at rank 40 with all 10 encounters complete and the 25 percent catch roll succeeds
- **THEN** the Storm Leviathan is caught, 10,000 to 15,000 experience times the prestige multiplier is awarded, and the account meets the catch requirement for forging the Stormbreaker

#### Scenario: Leviathan caught again

- **WHEN** a hero who has already caught the Storm Leviathan catches another Legendary fish at rank 40
- **THEN** there is a 25 percent chance that it is the Storm Leviathan again, for the same experience

### Requirement: Track encounters and misses with a Storm Lure

While active, a Storm Lure SHALL add tracking and miss bonuses to encounter odds. Every encounter with a lure consumes it and adds 1.5 percentage points of permanent tracking for future lures. Unassisted encounters add nothing. Each Legendary miss with a lure adds 0.5 points up to 10 and leaves the lure active. An encounter or a new purchase resets the miss bonus. See [`stormglass`](../stormglass/spec.md) for price and eligibility.

#### Scenario: Lure raises the odds and is consumed on an encounter

- **WHEN** the Storm Lure is active and a Legendary catch produces a Leviathan encounter
- **THEN** the encounter fires with the boosted chance, the lure is consumed, the tracking bonus grows by 1.5 percentage points, and the miss ramp resets to zero

#### Scenario: Miss ramp accumulates on failed legendaries

- **WHEN** the hero has fewer than 10 encounters, a Storm Lure is active and a Legendary catch yields no encounter
- **THEN** the miss-ramp bonus increases by 0.5 percentage points, up to a cap of 10, improving the odds of the next attempt
- **AND** the lure stays active

#### Scenario: First lure starts with no bonus

- **WHEN** a hero who had 3 encounters without a lure buys a first Storm Lure and catches a Legendary fish
- **THEN** the chance of encounter 4 on that catch is the plain 5 percent
- **AND** if it does not come, the next Legendary catch has a 5.5 percent chance

#### Scenario: Second lure keeps the tracking bonus only

- **WHEN** a hero's first lure brought an encounter after 6 misses, and the hero buys a second lure
- **THEN** the second lure starts with a bonus of 1.5 points from tracking and none from the miss ramp

### Requirement: Honor an old lure after encounter ten

The hero SHALL be unable to buy a lure after encounter 10. If an older save already has one active, the game SHALL add both bonuses to the 25% catch chance, capped at 100%. The next Legendary catch uses up the lure even on a miss, except that a lure with zero bonus stays active until the hero catches the Leviathan.

#### Scenario: A lure from an older save

- **WHEN** a hero has 10 encounters and a saved active lure with 3 points of tracking and 2 of miss bonus
- **THEN** the next Legendary catch has a 30% chance to land the Leviathan and consumes the lure either way

### Requirement: Leviathan notices pause the game

A Leviathan encounter SHALL queue a notice showing encounters out of 10. A failed catch roll gets a notice only with a positive lure bonus. Both notices show whether a lure was consumed. While open they SHALL stop game ticks until Enter closes them (see [`terminal-interface`](../terminal-interface/spec.md)). Chrono Surge counts encounters without showing notices during or after the surge (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Encounter notice holds the game

- **WHEN** a hero's third encounter happens in normal play
- **THEN** a notice shows 3 of 10 encounters, and fishing waits until the player presses Enter
- **AND** any other key leaves the notice open

#### Scenario: Encounter during a Chrono Surge

- **WHEN** an encounter happens during a Chrono Surge
- **THEN** the encounter count rises by one and no notice is shown

#### Scenario: Two encounters on one reel

- **WHEN** both fish on a double catch produce encounters during ordinary play
- **THEN** both count and the reel produces one notice showing the latest count

### Requirement: Show fishing rank and session progress

Below rank 40 the fishing screen SHALL show rank and progress toward the next rank. At the current cap it SHALL say what raises the cap instead. At 80×30 or larger a separate strip SHALL show the rank name, number caught out of the quota and the current phase even during the hunt. Smaller layouts omit that strip.

#### Scenario: A hero at the initial cap

- **WHEN** a hero fishes at rank 30 without a Tier 4 Fishing Dock
- **THEN** the gauge says that Tier 4 of the Fishing Dock raises the limit to 40, and names no next rank or fish count

### Requirement: Show the Leviathan hunt and trophy

At rank 40 the hunt SHALL replace both rank and progress in the header. It shows encounters out of 10 and, with an active lure, the bonus or the full catch chance after encounter 10. Once any hero lands the Leviathan, every rank 40 hero SHALL see their rank above a completed trophy. The trophy does not change anyone's hunt rolls.

Known gap: At 80×30 the fishing panel cuts off the end of the lure percentage and trophy line.

#### Scenario: Hunt in progress

- **WHEN** a rank 40 hero with 4 encounters and a Storm Lure worth 6.5 points is fishing, and no hero has caught the Leviathan
- **THEN** the screen shows 4 of 10 encounters and a lure bonus of 6.5 percent

#### Scenario: Another hero has finished the hunt

- **WHEN** a rank 40 hero with 2 encounters is fishing, and another hero on the account has caught the Storm Leviathan
- **THEN** the screen shows the hunt as finished, although this hero has only 2 encounters
