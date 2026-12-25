# Stormglass — Currency & Storm Sigils Specification

## Purpose

Define the Stormglass system: a character-level soft currency earned passively from gameplay and spent at the Stormglass Exchange. This capability owns how Stormglass is discovered, earned, and spent (Invoke Challenge, Chrono Surge, Storm Lure, and Storm Sigils), the permanent percentage bonuses granted by etched Storm Sigils, and the deterministic daily rotation that governs which sigil effects can be etched each calendar day. Other systems (drops, dungeons, Soulforge, challenges, fishing, prestige) are referenced only as sources or consumers of the currency.

## Requirements

### Requirement: Stormglass Currency Discovery And Persistence

Stormglass SHALL be a per-character currency balance (not account-level) that persists across prestige resets. The currency SHALL be discovered the first time a non-equipped item is salvaged while the character is at prestige rank 15 or higher; a character below prestige rank 15 who has not yet discovered Stormglass SHALL neither salvage nor accrue it. Once discovered, salvage and all other earning SHALL apply regardless of the character's current prestige rank, except during a Chrono Surge, which earns none.

A dungeon treasure cache SHALL also pay out at prestige rank 15 or higher before discovery, but only a salvage SHALL count as the discovery.

#### Scenario: Discovery on first salvage at prestige 15+

- **WHEN** a character at prestige rank 15 or higher salvages a non-equipped item drop for the first time
- **THEN** Stormglass becomes discovered
- **AND** the salvage value is added to the balance and a discovery/salvage notification is surfaced

#### Scenario: No accrual before discovery below prestige 15

- **WHEN** a non-equipped item drops for a character below prestige rank 15 that has not discovered Stormglass
- **THEN** no Stormglass is awarded and Stormglass remains undiscovered

#### Scenario: Earning goes on after the rank drops

- **WHEN** a character that discovered Stormglass at prestige rank 15 spends prestige ranks and drops to rank 5
- **THEN** items it does not equip are still salvaged for Stormglass

#### Scenario: Cache pays before discovery

- **WHEN** a character at prestige rank 15 that has not discovered Stormglass enters a treasure room in a Small dungeon and equips the item it finds there
- **THEN** 5 Stormglass is added to the balance
- **AND** Stormglass stays undiscovered until the first salvage

#### Scenario: Balance survives prestige

- **WHEN** a character with a Stormglass balance performs a prestige reset
- **THEN** the Stormglass balance and discovered state are retained

### Requirement: Currency Earning Sources

The system SHALL award Stormglass from four sources with fixed values. An item that the hero finds and does not equip SHALL be salvaged (see `items`), which awards by rarity: Common 1, Magic 1, Rare 3, Epic 8, Legendary 25. The item that a better one replaces SHALL NOT be salvaged. Dungeon treasure caches SHALL award by dungeon size: Small 5, Medium 15, Large 30, Epic 50, Legendary 75. Each treasure room SHALL pay its cache once, when the hero first enters it (see `dungeon`), on top of any salvage of the item found there. Failed Soulforge enhancements SHALL award a consolation by target enhancement level, once Stormglass has been discovered: levels 1–4 award 0 (they cannot fail), and levels 5–10 award 5, 10, 15, 25, 40, 75 respectively. Challenge minigames SHALL award Stormglass only when won, in an amount set by the game and its difficulty; if Stormglass is not yet discovered, a win SHALL give XP in its place. `challenges` has both amounts.

#### Scenario: Salvage value by rarity

- **WHEN** a non-equipped Legendary item is salvaged
- **THEN** 25 Stormglass is awarded

#### Scenario: Dungeon treasure cache by size

- **WHEN** a treasure room is entered in a Large dungeon with Stormglass active
- **THEN** 30 Stormglass is awarded

#### Scenario: Soulforge failure consolation

- **WHEN** an enhancement attempt targeting level 8 fails
- **THEN** 25 Stormglass is awarded, and a level 1–4 failure (which cannot happen) would award 0

#### Scenario: Challenge reward before discovery

- **WHEN** a challenge that grants Stormglass is won but Stormglass has not been discovered
- **THEN** no Stormglass is awarded and the character gets XP instead

### Requirement: Stormglass Exchange Spending Options And Storm Lure

The Stormglass Exchange SHALL open only while a hero is in play and only once that hero has discovered Stormglass (`terminal-interface` lists the key). It SHALL offer exactly four spending options: Invoke Challenge, Chrono Surge, Storm Sigils, and Storm Lure. Selecting an option that costs currency SHALL be blocked when the balance is below the required amount, and any successful purchase SHALL deduct its cost from the balance. Storm Lure SHALL cost 50,000 Stormglass and, on purchase, activate a consumable that raises the odds of a Storm Leviathan encounter (see the `fishing` capability); it SHALL only be purchasable when the balance is at least 50,000, no Storm Lure is already active, the character has had fewer than 10 Leviathan encounters and has not caught the Storm Leviathan, and the character's fishing rank is at least 40. What other heroes have caught does not matter. The same conditions SHALL be checked again when the purchase is confirmed. While the lure is unavailable for any reason other than the balance, selecting it SHALL show why.

Every purchase SHALL ask for confirmation first, and declining SHALL cost nothing. Chrono Surge is the exception: it SHALL start as soon as the player picks a length they can pay for.

A purchase SHALL be saved to disk as soon as it is paid for, before any roll is shown, so that closing the game neither refunds it nor undoes a roll. Chrono Surge is again the exception: its cost SHALL be saved together with the progress it buys. The three choices of an Invoke Challenge, an etch, or a reroll SHALL NOT be saved, so closing the game before the pick forfeits it.

The choices a roll offers SHALL belong to the character that paid for them. When the save files under a running game are replaced, or a character is loaded, the system SHALL close the Exchange and discard any roll or choices in it. When nothing is replaced, the Exchange SHALL stay as it is.

#### Scenario: Four exchange options

- **WHEN** the Stormglass Exchange is opened
- **THEN** the menu presents Invoke Challenge, Chrono Surge, Storm Sigils, and Storm Lure

#### Scenario: Declining costs nothing

- **WHEN** the player selects a sigil slot unlock and declines at the confirmation
- **THEN** no Stormglass is deducted and the slot stays locked

#### Scenario: Insufficient balance blocks purchase

- **WHEN** the player selects an option whose cost exceeds the current Stormglass balance
- **THEN** the purchase does not proceed and no currency is deducted

#### Scenario: Storm Lure purchase gated

- **WHEN** the player has 50,000+ Stormglass, fishing rank 40+, no active lure, and at most 9 Leviathan encounters
- **THEN** the Storm Lure can be purchased, deducting 50,000 Stormglass and activating the lure

#### Scenario: Storm Lure blocked by unmet gate

- **WHEN** any of the requirements is unmet (rank below 40, a lure already active, all 10 Leviathan encounters done, the character has already caught the Leviathan, or insufficient balance)
- **THEN** Storm Lure cannot be purchased

#### Scenario: Closing the game does not undo a purchase

- **WHEN** the player pays for an Invoke Challenge, a sigil slot, an etch, a reroll or a Storm Lure, and the game is killed right after
- **THEN** the Stormglass is still spent when the game starts again, along with whatever the purchase had changed by then

#### Scenario: Closing the game during a pick

- **WHEN** the player pays 25,000 Stormglass to reroll a sigil and the game is closed before the pick
- **THEN** the slot is empty and the 25,000 Stormglass is gone when the game starts again
- **AND** the three choices are not offered again

#### Scenario: A cloud pull lands during a roll

- **WHEN** the player has paid for a sigil roll or an Invoke Challenge and not picked yet, and a cloud pull replaces the save files
- **THEN** the Exchange closes, the choices are gone, and the character has the Stormglass and sigils from the pulled save

#### Scenario: A cloud pull finds nothing new during a roll

- **WHEN** a cloud pull completes without changing the active timeline while a paid roll or its choices are on screen
- **THEN** the Exchange stays open and the player can still pick

#### Scenario: Hero is not in the pulled save

- **WHEN** a cloud pull removes the hero while a paid roll or its choices are on screen, and the player then loads another character
- **THEN** the Exchange is closed and the other character cannot pick from the roll

### Requirement: Invoke Challenge Spending

Invoke Challenge SHALL cost 3,000 Stormglass and, on purchase, present three distinct randomly selected challenge types drawn from all 14 challenge types, excluding any challenge already pending in the player's challenge menu. The choices SHALL be revealed over about 4 seconds, and any key SHALL show them at once. The player SHALL pick one of the three. The pick SHALL join the pending challenges without a discovery roll, and the challenge menu SHALL open so the player can choose a difficulty and start it. Pending challenges are not saved (see `challenges`), so closing the game before the pick is played loses it, and the Stormglass paid for it. The option SHALL be unavailable unless at least three challenge types are available (not already pending). Forfeiting the pick after purchase SHALL need a confirmation and SHALL forfeit the spent 3,000 Stormglass.

Known gap: Runic Lights, the fourteenth challenge type, is not in the pool today, so it can only be discovered.

#### Scenario: Invoke presents three choices

- **WHEN** the player pays 3,000 Stormglass to Invoke Challenge and at least three non-pending challenge types exist
- **THEN** three distinct challenge types are offered
- **AND** choosing one adds it to the pending challenges and opens the challenge menu

#### Scenario: Blocked when fewer than three available

- **WHEN** fewer than three invokable challenge types are available (the rest are already pending)
- **THEN** Invoke Challenge cannot be started

### Requirement: Chrono Surge Spending

Chrono Surge SHALL offer four fixed tiers that fast-forward simulated game ticks in exchange for Stormglass, at exactly: 9,000 ticks for 500 Stormglass ("15 minutes"), 36,000 ticks for 2,000 Stormglass ("1 hour"), 144,000 ticks for 8,000 Stormglass ("4 hours"), and 288,000 ticks for 16,000 Stormglass ("8 hours"), where 10 ticks equal one simulated second. At the start of each surge the system SHALL roll for an overcharge proc whose chance (as a percentage) equals the summed value of all etched Sigil of Overcharge bonuses; on a successful proc the surge's tick count SHALL be multiplied by 1.5.

A surge and its summary SHALL belong to the character that paid for them. When the save files under a running game are replaced, the system SHALL stop a running surge before it applies any more ticks, and SHALL close an open surge summary. When nothing is replaced, the surge SHALL keep running.

#### Scenario: Purchasing a surge tier

- **WHEN** the player selects the 4-hour Chrono Surge tier with at least 8,000 Stormglass
- **THEN** 8,000 Stormglass is deducted and a surge of 144,000 ticks begins

#### Scenario: Overcharge extends the surge

- **WHEN** a Chrono Surge starts and the overcharge proc succeeds (its chance driven by the total Sigil of Overcharge bonus)
- **THEN** the surge runs 1.5 times its base tick count and is flagged as overcharged

#### Scenario: A cloud pull lands during a surge

- **WHEN** a cloud pull replaces the save files while a Chrono Surge is running
- **THEN** the surge stops without a summary, and the character has exactly the Stormglass, level, and progress from the pulled save

#### Scenario: A cloud pull lands while a surge summary is open

- **WHEN** a cloud pull replaces the save files while the summary of a finished surge is on screen
- **THEN** the summary closes, because the pulled character does not have the progress it lists

#### Scenario: A cloud pull finds nothing new during a surge

- **WHEN** a cloud pull completes without changing the active timeline while a Chrono Surge is running
- **THEN** the surge runs to its end and shows its summary

### Requirement: What a Chrono Surge advances

A Chrono Surge SHALL run the ordinary game for every tick bought, on the hero in play. Fights, XP, item drops, dungeons, fishing, play time, and chance discoveries SHALL happen as they do in normal play, apart from these differences:

| Part of the game | During a surge |
|------------------|----------------|
| Stormglass | None is earned. The balance after the surge equals the balance right after paying |
| Challenges | None are discovered |
| Loom | Stands still (see `loom`) |
| Power Cores | Follow the real clock, so the surge adds nothing (see `power-cores`) |
| Deep missions | Move forward along with the surge; other Deep timers do not (see `deep`) |
| Announcements | Discoveries, Storm Leviathan encounters, and achievements still count, but nothing announces them. Only the pop-up of an achievement from the last half second, or from a fishing session that goes on, still opens afterwards |

The surge SHALL play out on screen in about 7 seconds, whichever length was bought. Esc SHALL skip the rest of the show and run the remaining ticks without it, and other keys SHALL do nothing until the surge ends. A summary SHALL then list the kills, levels gained, items equipped, and any Deep missions completed. The result SHALL be saved to disk when the surge ends, with a snapshot (see `time-vault`).

Known gaps: the ticks that run after Esc do not move Deep missions today, and a kill that gives several levels at once counts as one level in the summary.

#### Scenario: No Stormglass from a surge

- **WHEN** a character with 20,000 Stormglass buys the 4-hour surge for 8,000 and unwanted items drop during it
- **THEN** the balance is 12,000 when the surge ends

#### Scenario: Skipping the show

- **WHEN** the player presses Esc during a surge
- **THEN** every remaining tick still runs, and the summary comes without the rest of the show

### Requirement: Storm Sigil Slots

Storm Sigils SHALL provide up to five sigil slots that persist through prestige and are character-level. All slots SHALL start locked, and slots SHALL be unlocked in order at fixed escalating Stormglass costs of 25,000, 50,000, 100,000, 200,000, and 400,000 (a 2× exponential curve). Unlocking a slot SHALL deduct its cost and increase the unlocked-slot count by one; once all five are unlocked no further unlock SHALL be offered.

#### Scenario: Sequential slot unlock costs

- **WHEN** a character with three slots unlocked unlocks the next slot
- **THEN** 200,000 Stormglass is deducted and four slots become unlocked

#### Scenario: All slots unlocked

- **WHEN** all five slots are unlocked
- **THEN** no further slot-unlock action is available

### Requirement: Sigil Etch And Reroll

Etching an empty unlocked slot and rerolling an already-etched slot SHALL each cost 25,000 Stormglass and present a pick-one-of-three screen of freshly rolled sigils drawn from the current day's rotation pool. Rerolling SHALL destroy the slot's existing sigil at the moment the cost is paid. Selecting a choice SHALL place that sigil in the target slot, save it, and add a Time Vault snapshot labeled with the sigil's name and grade; forfeiting the pick SHALL need a confirmation and SHALL leave the slot empty while the 25,000 Stormglass remains spent.

Each of the three choices SHALL roll its effect and its value on its own, so the same effect can be offered more than once. The choices SHALL be revealed over about 4 seconds, and any key SHALL show them at once. An etched sigil SHALL stay active until its slot is rerolled.

#### Scenario: Etch an empty slot

- **WHEN** the player pays 25,000 Stormglass to etch an empty unlocked slot and selects one of the three offered sigils
- **THEN** the chosen sigil is placed in that slot and its bonus applies from the next game tick

#### Scenario: Same effect offered twice

- **WHEN** two of the three choices roll the Damage effect
- **THEN** both are offered, each with its own value and grade

#### Scenario: Reroll destroys before replacing

- **WHEN** the player pays 25,000 Stormglass to reroll an etched slot
- **THEN** the existing sigil is immediately removed and three new choices are offered

#### Scenario: Forfeiting a pick forfeits the currency

- **WHEN** the player forfeits the pick-one-of-three screen after paying
- **THEN** the slot remains empty and the 25,000 Stormglass is not refunded

### Requirement: Sigil Effect Types And Bonus Aggregation

The system SHALL define exactly twelve sigil effect types, each with a fixed value range: XP 5–25%, Damage 3–15%, Damage Reduction 1–5%, Crit Chance 2–8%, Drop Rate 2–10%, Max HP 3–15%, Fishing Speed 5–25%, Offline XP 5–20%, Attack Speed 2–10%, Double Strike 1–5%, Regen Delay 2–10%, and Chrono Overcharge 5–20%. The aggregate bonus for each effect SHALL be the sum of the values of every etched sigil of that effect (multiple sigils of the same effect stack additively), and these aggregated bonuses SHALL apply to combat and other systems for as long as the sigils stay etched.

#### Scenario: Effect value ranges enforced

- **WHEN** a Damage Reduction sigil is rolled
- **THEN** its value falls within 1–5%

#### Scenario: Same-effect sigils stack additively

- **WHEN** two etched sigils grant XP bonuses of 10% and 15%
- **THEN** the aggregated XP bonus is 25%

### Requirement: Where each sigil effect applies

Each sigil effect SHALL change what this table says, and nothing else apart from the hero's Power Level, which counts most of the combat effects (see `character-progression`). The capability in the last column describes the exact calculation, including the Haven rooms, god items, and gear that add to the same bonus.

| Sigil | Effect | What it changes | Calculation in |
|-------|--------|-----------------|----------------|
| Sigil of Wisdom | XP | XP from every kill, bosses included; not XP from other activities or offline time | `character-progression` |
| Sigil of Fury | Damage | The damage of the hero's attacks | `combat` |
| Sigil of the Bulwark | Damage Reduction | The damage the hero takes from a hit | `combat` |
| Sigil of Precision | Crit Chance | The critical-hit chance, in percentage points | `combat` |
| Sigil of Fortune | Drop Rate | The chance that an ordinary enemy drops an item, within the limit that `items` sets | `items` |
| Sigil of Vitality | Max HP | The hero's maximum HP | `ascension` |
| Sigil of the Tide | Fishing Speed | Casting, waiting, and reeling times | `fishing` |
| Sigil of Echoes | Offline XP | XP for offline time | `game-loop` |
| Sigil of Swiftness | Attack Speed | The time between the hero's attacks | `combat` |
| Sigil of the Twin Strike | Double Strike | The chance that an attack strikes twice | `combat` |
| Sigil of Renewal | Regen Delay | The time HP recovery takes after a kill | `combat` |
| Sigil of Overcharge | Chrono Overcharge | The chance that a Chrono Surge is overcharged | Chrono Surge Spending, above |

#### Scenario: One sigil changes one thing

- **WHEN** a character with 300 maximum HP and no sigils etches a 10% Sigil of Vitality
- **THEN** its maximum HP is 330 from the next game tick
- **AND** its damage, XP, item drops, and HP recovery time stay the same

### Requirement: Sigil Value Roll And Grading

Each sigil SHALL be rolled from a single uniform value in [0,1) mapped through the exponential curve (e^(3p) − 1) / (e^3 − 1) into the effect's [min,max] range, rounded to one decimal place and clamped to the range, so low rolls compress near the minimum and high rolls stretch toward the maximum. The same uniform value SHALL determine one of twenty-one grades across seven letter tiers (F, E, D, C, B, A, S, each with minus/plain/plus variants) by percentile, where higher percentiles yield higher grades. The lowest uniform value for each grade SHALL be:

| Letter | Minus | Plain | Plus |
|--------|-------|-------|------|
| S | 0.95 | 0.96 | 0.985 |
| A | 0.80 | 0.85 | 0.92 |
| B | 0.60 | 0.67 | 0.75 |
| C | 0.40 | 0.47 | 0.55 |
| D | 0.20 | 0.27 | 0.35 |
| E | 0.10 | 0.13 | 0.17 |
| F | 0 | 0.03 | 0.07 |

So 5% of rolls get an S grade of some kind, and 1.5% get S+.

#### Scenario: High roll yields high value and grade

- **WHEN** a sigil is rolled with a uniform value near 1.0
- **THEN** its value is near the effect's maximum and its grade is S or S+

#### Scenario: Low roll yields low value and grade

- **WHEN** a sigil is rolled with a uniform value near 0.0
- **THEN** its value is near the effect's minimum and its grade is F−

#### Scenario: Middling roll sits low in the range

- **WHEN** an XP sigil (5–25%) is rolled with a uniform value of 0.5
- **THEN** its value is 8.6% and its grade is C

### Requirement: Daily Sigil Rotation

Each calendar day SHALL make exactly five of the twelve sigil effect types available for etching and rerolling, chosen deterministically so the same day always yields the same five distinct types with no duplicates. The active day SHALL be the current UTC calendar date (the pool changes at UTC midnight), and etch/reroll rolls SHALL only draw from that day's five available effect types. Every character on every account SHALL get the same five on the same day. Each day SHALL be drawn on its own, so an effect can come back on the next day, or stay away for many. The sigil list SHALL show the day's five effects and the time left until the change.

#### Scenario: Five distinct effects per day

- **WHEN** the daily sigil pool is computed for a given day
- **THEN** it contains exactly five distinct sigil effect types

#### Scenario: Deterministic and calendar-driven

- **WHEN** the pool is computed twice for the same UTC calendar day
- **THEN** both computations yield the identical set of five effects

#### Scenario: Etch draws only from the daily pool

- **WHEN** the player etches or rerolls a sigil
- **THEN** every offered choice is one of the five effect types in the current day's rotation
