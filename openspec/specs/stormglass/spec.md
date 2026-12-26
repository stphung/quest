# Stormglass and Storm Sigils

## Purpose

A hero earns Stormglass through salvage, dungeon treasure, failed Soulforge attempts and challenge victories. The Exchange sells challenges, fast-forwarded play, lasting Storm Sigils and the Storm Lure. Each day brings a new selection of sigil effects.

[Earnings](#requirement-salvage-and-dungeon-treasure) · [Exchange](#requirement-open-the-exchange-and-confirm-a-purchase) · [Storm Lure](#requirement-buy-a-storm-lure) · [Challenges](#requirement-offer-three-distinct-challenges) · [Chrono Surge](#requirement-chrono-surge-prices-and-overcharge) · [Sigils](#requirement-unlock-storm-sigil-slots-in-order) · [Effect ranges](#requirement-sigil-ranges-and-stacking) · [Daily rotation](#requirement-rotate-the-sigil-pool-at-utc-midnight)

## Requirements

### Requirement: Discover Stormglass through salvage

Each hero SHALL keep a separate balance and discovery status through prestige. Before discovery, no Stormglass is earned below P15. From P15 the first salvage SHALL unlock Stormglass. Treasure caches can pay before discovery at that rank but cannot unlock it. After discovery all four sources SHALL pay at any rank. A Chrono Surge earns none.

#### Scenario: Discovery on first salvage at prestige 15+

- **WHEN** a character at prestige rank 15 or higher salvages a non-equipped item drop for the first time
- **THEN** Stormglass becomes discovered
- **AND** the salvage value is added to the balance and the game announces the discovery and the salvage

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

### Requirement: Salvage and dungeon treasure

An eligible hero SHALL salvage newly found items left unequipped (see [`items`](../items/spec.md)). Common and Magic items give 1 each, Rare 3, Epic 8 and Legendary 25. Replacing an equipped item pays nothing for the old one. A treasure room SHALL pay once on first entry, in addition to any salvage. Small, Medium, Large, Epic and Legendary dungeons pay 5, 15, 30, 50 and 75 respectively (see [`dungeon`](../dungeon/spec.md)).

#### Scenario: Salvage value by rarity

- **WHEN** a non-equipped Legendary item is salvaged
- **THEN** 25 Stormglass is awarded

#### Scenario: Dungeon treasure cache by size

- **WHEN** a treasure room is entered in a Large dungeon with Stormglass active
- **THEN** 30 Stormglass is awarded

#### Scenario: Treasure and salvage add together

- **WHEN** a hero who has discovered Stormglass enters a new Large dungeon treasure room and leaves its Rare item unequipped
- **THEN** the hero receives 33 Stormglass, 30 from the cache and 3 from salvage

### Requirement: Soulforge failures and challenge wins

After discovery a failed Soulforge attempt SHALL pay 5, 10, 15, 25, 40 or 75 Stormglass for targets +5 through +10 respectively. Targets +1 through +4 cannot fail and pay 0 (see [`enhancement`](../enhancement/spec.md)). A challenge SHALL pay Stormglass only on victory after discovery. A win before discovery pays XP. The game and difficulty set both rewards (see [`challenges`](../challenges/spec.md)).

#### Scenario: Soulforge failure consolation

- **WHEN** a hero who has discovered Stormglass fails an enhancement targeting +8
- **THEN** the hero receives 25 Stormglass

#### Scenario: Challenge reward before discovery

- **WHEN** a challenge that grants Stormglass is won but Stormglass has not been discovered
- **THEN** no Stormglass is awarded and the character gets XP instead

### Requirement: Open the Exchange and confirm a purchase

G SHALL open the Exchange only during Act 1 play for a hero who has discovered Stormglass (see [`terminal-interface`](../terminal-interface/spec.md)). It SHALL offer exactly Invoke Challenge, Chrono Surge, Storm Sigils and Storm Lure. Up and Down move the selection. Enter opens it and Esc goes back. The hero SHALL pay only for affordable purchases. Y confirms and N or Esc declines for free. Choosing an affordable surge duration starts it immediately.

#### Scenario: Four exchange options

- **WHEN** the Stormglass Exchange is opened
- **THEN** the menu presents Invoke Challenge, Chrono Surge, Storm Sigils, and Storm Lure

#### Scenario: Declining costs nothing

- **WHEN** the player selects a sigil slot unlock and declines at the confirmation
- **THEN** no Stormglass is deducted and the slot stays locked

#### Scenario: Insufficient balance blocks purchase

- **WHEN** the player selects an option whose cost exceeds the current Stormglass balance
- **THEN** the purchase does not proceed and no currency is deducted

### Requirement: Buy a Storm Lure

A Storm Lure SHALL cost 50,000 Stormglass and raise the chance of a Storm Leviathan encounter (see [`fishing`](../fishing/spec.md)). Selection and confirmation SHALL require the price, fishing rank 40 or higher, no active lure, fewer than 10 encounters and no catch by this hero. Other heroes’ catches do not count. The menu SHALL explain unmet fishing requirements. A purchase activates the lure and closes the Exchange.

#### Scenario: Storm Lure purchase gated

- **WHEN** the player has 50,000+ Stormglass, fishing rank 40+, no active lure, no Leviathan catch and at most 9 encounters
- **THEN** the Storm Lure can be purchased, deducting 50,000 Stormglass and activating the lure

#### Scenario: Storm Lure blocked by unmet gate

- **WHEN** any of the requirements is unmet (rank below 40, a lure already active, all 10 Leviathan encounters done, the character has already caught the Leviathan, or insufficient balance)
- **THEN** Storm Lure cannot be purchased

#### Scenario: The tenth encounter happens during confirmation

- **WHEN** a hero has the tenth Leviathan encounter while deciding whether to buy a lure, then presses Y
- **THEN** the Exchange returns to the menu without charging for a lure

### Requirement: Save purchases before revealing choices

The game SHALL save each payment and its immediate effects before showing a roll. Chrono Surge instead saves the cost with the progress bought. The three choices offered by Invoke Challenge, etching and rerolling SHALL remain outside the save. Closing the game loses any unclaimed choice and leaves the payment spent.

#### Scenario: Closing the game does not undo a purchase

- **WHEN** the player pays for an Invoke Challenge, a sigil slot, an etch, a reroll or a Storm Lure, and the game is killed right after
- **THEN** the Stormglass is still spent when the game starts again, along with whatever the purchase had changed by then

#### Scenario: Closing the game during a pick

- **WHEN** the player pays 25,000 Stormglass to reroll a sigil and the game is closed before the pick
- **THEN** the slot is empty and the 25,000 Stormglass is gone when the game starts again
- **AND** the three choices are not offered again

### Requirement: Keep rolls with the paying hero

Loading a hero or replacing the active save files during play SHALL close the Exchange and discard its rolls and choices. If a cloud pull leaves the active save untouched, all Exchange state SHALL stay as it was.

#### Scenario: A cloud pull lands during a roll

- **WHEN** the player has paid for a sigil roll or an Invoke Challenge and not picked yet, and a cloud pull replaces the save files
- **THEN** the Exchange closes, the choices are gone, and the character has the Stormglass and sigils from the pulled save

#### Scenario: A cloud pull finds nothing new during a roll

- **WHEN** a cloud pull completes without changing the active timeline while a paid roll or its choices are on screen
- **THEN** the Exchange stays open and the player can still pick

#### Scenario: Hero is not in the pulled save

- **WHEN** a cloud pull removes the hero while a paid roll or its choices are on screen, and the player then loads another character
- **THEN** the Exchange is closed and the other character cannot pick from the roll

### Requirement: Offer three distinct challenges

Invoke Challenge SHALL cost 3,000 Stormglass and draw three distinct types at random from the 14, excluding pending ones. Fewer than three eligible types SHALL block payment. A pick SHALL never duplicate a pending challenge.

Known gap: Discovery continues in the Exchange. A discovery before Y can leave fewer than three choices for the full price. A discovery after payment can put an offered type in the menu, where picking it adds a duplicate.

#### Scenario: Invoke presents three choices

- **WHEN** the player pays 3,000 Stormglass to invoke a challenge and at least three non-pending challenge types exist
- **THEN** three distinct challenge types are offered
- **AND** choosing one adds it to the pending challenges and opens the challenge menu

#### Scenario: Blocked when fewer than three available

- **WHEN** fewer than three invokable challenge types are available (the rest are already pending)
- **THEN** Invoke Challenge cannot be started

#### Scenario: A discovery changes eligibility

- **WHEN** three types are available when confirmation opens and another challenge arrives before Y
- **THEN** the Exchange declines the purchase and the hero keeps all 3,000 Stormglass

#### Scenario: An offered challenge arrives while choosing

- **WHEN** the hero discovers an offered type before selecting it
- **THEN** the menu holds at most one copy of that type

### Requirement: Add the chosen challenge to the menu

Choosing a type SHALL add it to the pending list without another discovery roll, close the Exchange and open the challenge menu at the first entry. The player still chooses a challenge and its difficulty. Pending entries are unsaved, so closing the game before play loses the challenge and its price (see [`challenges`](../challenges/spec.md)).

#### Scenario: Another challenge was already waiting

- **WHEN** a hero whose only pending challenge is Chess invokes and selects Sigil Matrix
- **THEN** the menu opens with Chess selected and Sigil Matrix waiting at the end
- **AND** no minigame starts until the player accepts one

### Requirement: Reveal paid choices and confirm forfeits

Invoke Challenge SHALL reveal its choices after 4.2 seconds and a sigil roll after 4 seconds. The reveal SHALL ignore keys for the first 200 ms. After that, any key skips just the reveal. Up and Down select a choice and Enter accepts. Esc at the choices asks to forfeit. Enter confirms without refund and any other key cancels the forfeit. A confirmed forfeit closes the Exchange for a challenge or returns to the slot list for a sigil.

#### Scenario: Ignore an early key

- **WHEN** the player presses Enter 100 ms into an Invoke Challenge roll
- **THEN** the reveal continues

#### Scenario: Skip a reveal without choosing

- **WHEN** the player presses Esc 200 ms into an etch
- **THEN** all choices appear without starting a forfeit

#### Scenario: Forfeit an invoked challenge

- **WHEN** the player presses Esc and then Enter at the challenge choices
- **THEN** the Exchange closes with no challenge added and the 3,000 Stormglass spent

#### Scenario: Return to the choices

- **WHEN** the player presses Esc twice at the sigil choices
- **THEN** the same three choices are still available

### Requirement: Chrono Surge prices and overcharge

Chrono Surge SHALL run 10 ticks per simulated second. Each surge rolls once for overcharge with a percentage chance equal to the sum of all etched Sigils of Overcharge. Overcharge SHALL multiply the purchased ticks by 1.5 at no extra cost.

#### Scenario: Choose a duration

- **WHEN** the player chooses a Chrono Surge duration
- **THEN** the game charges the price and starts with the base tick count in that row

| Duration | Stormglass | Base ticks |
|---|---|---|
| 15 minutes | 500 | 9,000 |
| 1 hour | 2,000 | 36,000 |
| 4 hours | 8,000 | 144,000 |
| 8 hours | 16,000 | 288,000 |

#### Scenario: Purchasing a surge tier

- **WHEN** the player selects the 4-hour Chrono Surge tier with at least 8,000 Stormglass and no overcharge
- **THEN** 8,000 Stormglass is deducted and a surge of 144,000 ticks begins

#### Scenario: Overcharge extends the surge

- **WHEN** a Chrono Surge starts and the overcharge roll succeeds
- **THEN** the surge runs 1.5 times its base tick count and is flagged as overcharged

### Requirement: Keep the surge with the paying hero

Replacing the active save files during play SHALL stop a running surge before any more ticks are applied and close any open summary. A cloud pull that leaves the active timeline unchanged SHALL allow the surge to finish.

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

The paying hero SHALL receive ordinary ticks for combat, XP, drops, dungeons, fishing, play time and chance discoveries, subject to the exceptions below. The game SHALL apply each exception whether the player watches the surge or skips its animation.

#### Scenario: Apply the surge exceptions

- **WHEN** a Chrono Surge runs
- **THEN** each system follows the rule in its row for the duration of the surge

| Part of the game | During a surge |
|------------------|----------------|
| Stormglass | None is earned. The balance after the surge equals the balance right after paying |
| Challenges | None are discovered |
| Loom | Discovery can occur. Timers and PR payments wait for normal play (see [`loom`](../loom/spec.md)) |
| Power Cores | Follow the real clock, so the surge adds nothing (see [`power-cores`](../power-cores/spec.md)) |
| Deep missions | Running missions advance by the simulated time. Other Deep timers follow real time (see [`deep`](../deep/spec.md)) |
| Announcements | Discoveries, Storm Leviathan encounters, and achievements still count, but nothing announces them. Only the pop-up of an achievement from the last half second, or from a fishing session that goes on, still opens afterwards |

#### Scenario: No Stormglass from a surge

- **WHEN** a character with 20,000 Stormglass buys the 4-hour surge for 8,000 and unwanted items drop during it
- **THEN** the balance is 12,000 when the surge ends

#### Scenario: A Gateway opens early in a surge

- **WHEN** a Deep mission opens the Gateway and the surge has more ticks left
- **THEN** the next tick can discover the Loom without a discovery window
- **AND** no simulated time is credited to its timers

### Requirement: Finish a surge and report its results

The animation SHALL take about 7 seconds for any tier. Esc SHALL run all remaining ticks without the animation. Other keys have no effect until it ends. The summary SHALL show kills, levels gained and items equipped, plus any Deep missions brought due by acceleration. The game SHALL save the result with a Time Vault snapshot (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: Skipping the show

- **WHEN** the player presses Esc during a surge
- **THEN** every remaining tick still runs, and the summary comes without the rest of the show

#### Scenario: Count multiple levels and sources of equipment

- **WHEN** one kill grants three levels and the hero equips one item each from an enemy, a treasure room and fishing
- **THEN** the summary counts all three levels and all three equipped items

### Requirement: Unlock Storm Sigil slots in order

Each hero SHALL start with five locked sigil slots. Unlocking each successive slot SHALL cost twice the previous price, starting at 25,000 Stormglass and continuing at 50,000, 100,000, 200,000 and 400,000. Each purchase opens one slot. After the fifth the game SHALL stop offering unlocks. Slots and etched sigils survive prestige.

#### Scenario: Sequential slot unlock costs

- **WHEN** a character with three slots unlocked unlocks the next slot
- **THEN** 200,000 Stormglass is deducted and four slots become unlocked

#### Scenario: All slots unlocked

- **WHEN** all five slots are unlocked
- **THEN** no further slot-unlock action is available

### Requirement: Etch or reroll a sigil

Etching an empty unlocked slot or rerolling an etched one SHALL cost 25,000 Stormglass. Each purchase SHALL produce three independent rolls for effect and value from the day’s pool. Effects may repeat. An etched sigil stays active until rerolled. Paying for a reroll SHALL remove it immediately. A confirmed forfeit leaves the slot empty and the price spent.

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

### Requirement: Apply and save the chosen sigil

Choosing a sigil SHALL place it in the target slot and apply its bonus from the next game tick. The game SHALL save it and record a Time Vault snapshot labeled with its short name and grade (see [`time-vault`](../time-vault/spec.md)). Enter or Esc at the result returns to the slot list.

#### Scenario: Record the chosen grade

- **WHEN** the player chooses an A-grade Sigil of Fury and dismisses the result
- **THEN** the slot contains that Sigil of Fury
- **AND** the snapshot identifies the choice as `Fury (A)`

### Requirement: Sigil ranges and stacking

The twelve effects SHALL have fixed ranges. Kill XP gives 5–25%, Damage 3–15%, Damage Reduction 1–5%, Crit Chance 2–8%, Drop Rate 2–10%, Max HP 3–15%, Fishing Time 5–25% less, Offline XP 5–20%, Attack Speed 2–10%, Double Strike 1–5%, Regen Delay 2–10% and Chrono Overcharge 5–20%. For each effect, the bonus SHALL be the sum of its values across all currently etched sigils.

#### Scenario: Effect value ranges enforced

- **WHEN** a Damage Reduction sigil is rolled
- **THEN** its value falls within 1–5%

#### Scenario: Same-effect sigils stack additively

- **WHEN** two etched sigils grant Kill XP bonuses of 10% and 15%
- **THEN** the aggregated Kill XP bonus is 25%

### Requirement: Where each sigil effect applies

Sigils SHALL affect only the activities listed for them and the hero’s Power Level, which counts most combat effects (see [`character-progression`](../character-progression/spec.md)). The named capability defines the calculation and the interaction with Haven rooms, God Items and gear.

#### Scenario: Read what a Sigil of Overcharge does

- **WHEN** a 12% Sigil of Overcharge is selected in the choice of three or in the slot list, or has just been etched
- **THEN** the screen says that there is a 12.0% chance that a Chrono Surge runs 50% longer

#### Scenario: Apply each effect to the correct activity

- **WHEN** a hero has an etched sigil
- **THEN** the game applies its bonus to the activity in that sigil’s row

| Sigil | Effect | What it changes | Calculation in |
|-------|--------|-----------------|----------------|
| Sigil of Wisdom | Kill XP | Only XP from kills during play, including bosses | [`character-progression`](../character-progression/spec.md) |
| Sigil of Fury | Damage | The damage of the hero's attacks | [`combat`](../combat/spec.md) |
| Sigil of the Bulwark | Damage Reduction | The damage the hero takes from a hit | [`combat`](../combat/spec.md) |
| Sigil of Precision | Crit Chance | The critical-hit chance, in percentage points. What goes above 100% adds to critical damage | [`combat`](../combat/spec.md) |
| Sigil of Fortune | Drop Rate | The chance that an ordinary enemy drops an item, on top of the 25% that prestige gives | [`items`](../items/spec.md) |
| Sigil of Vitality | Max HP | The hero's maximum HP | [`ascension`](../ascension/spec.md) |
| Sigil of the Tide | Fishing Time (shorter) | Waiting, reeling and all casts after the first in each session | [`fishing`](../fishing/spec.md) |
| Sigil of Echoes | Offline XP | XP for offline time | [`game-loop`](../game-loop/spec.md) |
| Sigil of Swiftness | Attack Speed | The time between the hero's attacks | [`combat`](../combat/spec.md) |
| Sigil of the Twin Strike | Double Strike | The chance that an attack strikes twice | [`combat`](../combat/spec.md) |
| Sigil of Renewal | Regen Delay | The time HP recovery takes after a kill | [`combat`](../combat/spec.md) |
| Sigil of Overcharge | Chrono Overcharge | The chance that a Chrono Surge is overcharged | Chrono Surge prices and overcharge, above |

#### Scenario: One sigil changes one thing

- **WHEN** a character with 300 maximum HP and no sigils etches a 10% Sigil of Vitality
- **THEN** its maximum HP is 330 from the next game tick
- **AND** its damage, XP, item drops, and HP recovery time stay the same

### Requirement: Roll a sigil’s value

A sigil SHALL use a single uniform roll `p` in [0, 1) for both value and grade. The value is `min + (max − min) × (e^(3p) − 1) / (e^3 − 1)`, rounded to one decimal place and clamped to the effect’s range. Low rolls cluster near the minimum and high rolls stretch toward the maximum.

#### Scenario: High roll yields high value and grade

- **WHEN** a sigil is rolled with a uniform value near 1.0
- **THEN** its value is near the effect's maximum and its grade is S or S+

#### Scenario: Low roll yields low value and grade

- **WHEN** a sigil is rolled with a uniform value near 0.0
- **THEN** its value is near the effect's minimum and its grade is F−

#### Scenario: Middling roll sits low in the range

- **WHEN** an XP sigil (5–25%) is rolled with a uniform value of 0.5
- **THEN** its value is 8.6% and its grade is C

### Requirement: Grade the same roll

The grade SHALL be the highest of 21 grade thresholds that the same roll reaches. Each of the seven letter grades has minus, plain and plus variants. The S tier covers 5% of rolls, including 1.5% that earn S+.

#### Scenario: Look up a grade by percentile

- **WHEN** the game grades a rolled sigil
- **THEN** each cell gives the inclusive lower bound for that variant

| Letter | Minus | Plain | Plus |
|--------|-------|-------|------|
| S | 0.95 | 0.96 | 0.985 |
| A | 0.80 | 0.85 | 0.92 |
| B | 0.60 | 0.67 | 0.75 |
| C | 0.40 | 0.47 | 0.55 |
| D | 0.20 | 0.27 | 0.35 |
| E | 0.10 | 0.13 | 0.17 |
| F | 0 | 0.03 | 0.07 |

#### Scenario: An exact grade boundary

- **WHEN** the roll is 0.985
- **THEN** the grade is S+

### Requirement: Rotate the sigil pool at UTC midnight

Each UTC calendar date SHALL determine exactly five distinct effects from the twelve. Every account and hero SHALL see the same five on that date. The list shows them and the time until the next UTC midnight. Each day is drawn independently, so an effect can repeat tomorrow or stay away for many days. Etching and rerolling SHALL draw only from the pool in effect at payment.

#### Scenario: Five distinct effects per day

- **WHEN** the daily sigil pool is computed for a given day
- **THEN** it contains exactly five distinct sigil effect types

#### Scenario: Deterministic and calendar-driven

- **WHEN** the pool is computed twice for the same UTC calendar day
- **THEN** both computations yield the identical set of five effects

#### Scenario: Etch draws only from the daily pool

- **WHEN** the player etches or rerolls a sigil
- **THEN** every offered choice is one of the five effect types in the current day's rotation

#### Scenario: Midnight during a roll

- **WHEN** the hero pays for a roll before UTC midnight and views its choices after midnight
- **THEN** the paid choices still come from the earlier pool
- **AND** a new purchase uses the new day’s pool
