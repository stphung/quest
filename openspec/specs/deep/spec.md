# The Deep and mercenary expeditions

## Purpose

In the Deep, the account’s guild hires mercenaries and spends Warband Marks to send squads on real-time missions. Breakthroughs open deeper Layers, higher guild ranks, Fracture zones and Power Cores. The Gateway at Layer 30 leads to the Loom.

[Layers](#requirement-layers-tiers-and-the-frontier) · [Guild ranks](#requirement-guild-rank-and-capacity) · [Mercenaries](#requirement-mercenary-archetypes-and-effective-stats) · [Missions](#requirement-mission-types-and-risk) · [Infrastructure](#requirement-build-lasting-infrastructure) · [Outcomes](#requirement-roll-the-mission-outcome) · [Rewards](#requirement-base-warband-marks-by-mission) · [Gateway](#requirement-the-gateway-at-layer-30) · [Controls](#requirement-navigate-the-deep)

## Requirements

### Requirement: Discover the Deep and start a guild

The Deep SHALL stay hidden until a hero at Prestige Rank 15 or higher defeats the Avatar of Infinity in The Endless, the final subzone of Zone 11. That kill SHALL unlock it once without a random roll. In ordinary play a window SHALL announce discovery. The guild receives 50 Warband Marks, three Common mercenaries (a Vanguard, a Scout and a Medic), the first recruits and Layer 1 offers. No mission starts automatically.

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

### Requirement: Share the guild and its progress

The account SHALL keep the entire guild in `deep.json` across prestige and character switches. This includes mercenaries, running missions, uncollected results, offers, recruits, Warband Marks, guild rank, cleared Layers, familiarity and infrastructure. After discovery any Act 1 hero SHALL have access, regardless of Prestige Rank.

#### Scenario: Prestige preserves operational state

- **WHEN** the player prestiges after building up mercenaries, marks, and cleared Layers
- **THEN** the roster, Warband Marks, cleared Layers, familiarity, and infrastructure all carry forward unchanged

#### Scenario: A second hero uses the same guild

- **WHEN** a hero at prestige rank 0 is loaded on an account that has already discovered The Deep
- **THEN** that hero can open The Deep and finds the same mercenaries, Warband Marks, and running missions

### Requirement: Record each generation

Prestige SHALL advance the generation counter and append the account’s running totals for Marks earned, missions completed and mercenaries lost, together with the deepest cleared Layer and Gateway status. The totals never reset. Only the ten most recent records remain in the save. The game SHALL leave other guild progress intact and keep the records out of the player interface.

#### Scenario: Generation advance on prestige

- **WHEN** a prestige occurs
- **THEN** the generation counter increments, a generation record (Marks earned, missions completed, mercenaries lost, deepest Layer cleared, and whether the Gateway is open) is appended, and the record history retains at most the 10 most recent generations

### Requirement: Layers, tiers and the frontier

Layers SHALL start at 1 and continue indefinitely through The Shallows (1–3), The Warrens (4–7), The Hollows (8–12), The Sunken Reach (13–18), The Abyss (19–25) and The Void (26+). The frontier SHALL be the first uncleared Layer. If all reached Layers are clear, it is one past the deepest cleared Layer.

#### Scenario: Frontier is the first uncleared Layer

- **WHEN** Layers 1 and 2 are cleared and Layer 3 is not
- **THEN** the frontier is Layer 3, and Construction is only offered on Layers 1 and 2

#### Scenario: The Void has no last Layer

- **WHEN** the guild has cleared Layers 1 through 30
- **THEN** Layer 31 in The Void becomes the frontier

### Requirement: Clear Layers with Breakthroughs

Only a successful Breakthrough SHALL clear a Layer, except Layer 30, which opening the Gateway clears (see “Open the Gateway with a successful expedition”). The deepest Layer reached SHALL mean the deepest Layer cleared. Clearing Layer 18 SHALL raise Layer 19 to at least 25 familiarity (Mapped), preserving any higher value.

#### Scenario: Breakthrough clears a Layer

- **WHEN** a Breakthrough mission on the frontier Layer resolves as a Success
- **THEN** that Layer is marked cleared and, if it is deeper than any before, the game records it as the deepest Layer cleared

#### Scenario: Abyss entry bonus

- **WHEN** Layer 18 is cleared
- **THEN** Layer 19's familiarity is raised to at least 25 (Mapped) unless it was already higher

### Requirement: Guild rank and capacity

The guild SHALL start at Rank 1. Each rank sets the roster limit, base simultaneous missions and the required Layer and price for promotion to that rank. At Rank 1, clearing Layer 3 SHALL grant the second mission slot immediately, before promotion.

#### Scenario: Look up guild limits and promotion costs

- **WHEN** the player checks a guild rank
- **THEN** the following limits, cleared Layer requirements and prices apply

| Rank | Guild | Roster | Base missions | Required Layer | Cost in Marks |
|---|---|---|---|---|---|
| 1 | Freelancers | 5 | 1 | None | 0 |
| 2 | Company | 7 | 2 | 3 | 200 |
| 3 | Battalion | 9 | 2 | 7 | 500 |
| 4 | Legion | 12 | 3 | 13 | 1,200 |
| 5 | Vanguard | 15 | 4 | 19 | 3,000 |

#### Scenario: Early concurrency bonus at Rank 1

- **WHEN** a Rank 1 guild has cleared Layer 3
- **THEN** its effective concurrent-mission limit is 2 instead of the base 1

### Requirement: Upgrade the guild

On the Roster tab, G SHALL spend the next rank’s price and apply its limits immediately. A higher rank improves new recruit pools. Current recruits remain on offer until the next refresh. The game SHALL refuse without cost if the guild is at Rank 5, lacks Marks or has yet to clear the required Layer.

#### Scenario: Valid guild upgrade

- **WHEN** a Rank 1 guild has cleared Layer 3 and holds at least 200 Warband Marks and requests an upgrade
- **THEN** the guild becomes a Rank 2 Company, spends 200 Marks and raises its roster limit from 5 to 7
- **AND** the mission limit stays at 2 because clearing Layer 3 already granted the second slot

#### Scenario: Upgrade blocked by unmet Layer requirement

- **WHEN** a Rank 1 guild attempts to upgrade without Layer 3 cleared
- **THEN** the upgrade is rejected with a message naming Layer 3 and no Marks are spent

#### Scenario: Current recruits keep their quality

- **WHEN** the player promotes the guild while Common recruits remain on offer
- **THEN** those recruits stay on offer and the next pool uses the new rank

### Requirement: Mercenary archetypes and effective stats

The base stats (Power, Resilience, Expertise) SHALL be Vanguard (14, 12, 4), Scout (8, 10, 12), Arcanist (10, 6, 14), Medic (6, 14, 10) and Saboteur (10, 8, 12). Each level above 1 SHALL add 3 effective Power and 2 effective Resilience. Power determines outcomes. Resilience reduces the risk of harm and SHALL count up to 40. The highest Expertise in the squad raises the Marks. Mercenaries cannot be dismissed. Recruit offers, promotions and help SHALL say that Resilience counts up to 40.

#### Scenario: Effective power scales with level

- **WHEN** a Vanguard with Power 14 reaches level 3
- **THEN** its effective Power is 14 + (3−1)×3 = 20

### Requirement: What a class does for its squad

A class SHALL help its squad in the way this table lists, at most once per squad however many members share it. The Recruit tab SHALL show the effect of a candidate’s class.

| Class | Effect |
|---|---|
| Vanguard | harm is 20% less likely for everybody in the squad |
| Scout, Saboteur | the mission takes 10% less time, also with both of them |
| Arcanist | no special effect; its Expertise is the highest |
| Medic | nobody is lost, and harm is 20% less likely for everybody but Medics |

#### Scenario: A Scout and a Saboteur together

- **WHEN** a Scout and a Saboteur go on a mission of 9 hours that they can’t overpower
- **THEN** it takes 8 hours and 6 minutes, the same as with one of them

### Requirement: Recover from an injury

An injured mercenary SHALL be unavailable for missions. Recovery SHALL take a random 8–12 hours of real time, or 12–16 hours if a Medic prevented a loss. It SHALL count from the end of the mission, whether or not the game was open. Injuries heal while the game is closed. Emergency recovery can return one mercenary earlier.

#### Scenario: Injured mercenary recovers on wall-clock time

- **WHEN** a mercenary is injured with a recovery time and that wall-clock time later passes
- **THEN** the mercenary returns to Available status without needing any mission to run

#### Scenario: A mission ends overnight

- **WHEN** an Act 1 hero returns 10 hours after a mission ended in which a member was injured
- **THEN** at most 2 hours of an ordinary recovery are left, and a member who needed less than 10 hours is already available

### Requirement: Mercenary quality and starting stats

Each mercenary SHALL be Common, Uncommon, Rare or Elite. Quality adds points to all stats and extra points to primary stats. A Vanguard favors Power and Resilience, a Scout or Medic favors Resilience and Expertise, and an Arcanist or Saboteur favors Expertise. After those additions each starting stat SHALL vary independently by up to 10% either way, rounded to a whole number with a minimum of 1.

#### Scenario: Add quality bonuses

- **WHEN** the game creates a mercenary
- **THEN** it adds the quality’s all-stat bonus plus its extra bonus to each primary stat before random variation

| Quality | Added to all three stats | Extra for main stats |
|---|---|---|
| Common | 0 | 0 |
| Uncommon | 2 | 2 |
| Rare | 4 | 2 |
| Elite | 8 | 4 |

### Requirement: Promote one quality at a time

P on the Roster tab SHALL offer the next quality to an eligible mercenary, even while injured or on a mission. Enter confirms. The price SHALL be fixed per mercenary and target quality in steps of 5 Marks. Promotion adds the difference between the two quality rows. Failure to meet any requirement SHALL leave Marks and stats unchanged. Elite is the maximum.

#### Scenario: Check a promotion

- **WHEN** the player requests the next quality
- **THEN** the mercenary must meet the lifetime mission minimum and the guild must meet the rank and price in that row

| Promotion to | Missions completed in total | Guild rank | Cost in Warband Marks |
|---|---|---|---|
| Uncommon | 3 | 2 | 160–260 |
| Rare | 6 | 3 | 260–400 |
| Elite | 12 | 4 | 400–600 |

#### Scenario: Promotion raises the stats

- **WHEN** a Common Vanguard with Power 14, Resilience 12, and Expertise 4 is promoted to Uncommon
- **THEN** its stats become 18, 16, and 6

#### Scenario: Promotion refused by guild rank

- **WHEN** a Common mercenary has completed 3 missions but the guild is Rank 1
- **THEN** the promotion is refused and no Warband Marks are spent

### Requirement: Mercenary levels

Each mercenary SHALL start at level 1. Every mission completed by a surviving squad member SHALL count, regardless of type or outcome. A mercenary at level N reaches level N+1 on its `(3 + 2N)`th mission since joining. Level 2 takes 5 missions, level 3 takes 7 and level 4 takes 9. Only missions grant levels and there is no maximum.

#### Scenario: First level

- **WHEN** a level 1 mercenary completes its 5th mission, and all five were Supply Runs
- **THEN** it reaches level 2, which adds 3 to its effective Power and 2 to its effective Resilience

#### Scenario: A failed mission still counts

- **WHEN** a squad member is injured in a mission that ends in Failure
- **THEN** that mission still counts as one of its completed missions

### Requirement: Generate recruit pools by guild rank

The guild rank when a recruit pool is drawn SHALL set its size, quality odds and available archetypes. Each eligible archetype SHALL be equally likely. The next Deep update SHALL replace the pool if it is empty or at least 24 hours old.

#### Scenario: Draw a fresh pool

- **WHEN** the guild needs a new pool
- **THEN** the current guild rank determines how many recruits to draw and the odds and archetypes for each recruit

| Guild rank | Recruits | Common | Uncommon | Rare | Elite | Archetypes |
|---|---|---|---|---|---|---|
| 1 | 3 | 100% | 0% | 0% | 0% | Vanguard, Scout, Medic |
| 2 | 4 | 60% | 40% | 0% | 0% | the same and Arcanist |
| 3 | 4 | 30% | 50% | 20% | 0% | all five |
| 4 | 5 | 0% | 40% | 50% | 10% | all five |
| 5 | 5 | 0% | 20% | 50% | 30% | all five |

#### Scenario: Rank-gated archetype availability

- **WHEN** the guild is Rank 1
- **THEN** the recruit pool contains only Vanguard, Scout, and Medic candidates

#### Scenario: Hiring the last recruit

- **WHEN** the player hires the last recruit in the pool
- **THEN** the pool refills on the next Deep update, after fishing if the hero is fishing

### Requirement: Hire mercenaries with Warband Marks

Hiring SHALL cost 50–80 Marks for a Common recruit, 80–130 for Uncommon, 130–200 for Rare and 200–300 for Elite, rounded to the nearest 5. The emergency recruit can be free. Hiring SHALL fail without payment when the roster is full or Marks are insufficient. Lost mercenaries do not count against capacity.

#### Scenario: Full roster

- **WHEN** a Rank 1 guild already has 5 mercenaries and the player tries to hire another
- **THEN** nobody is hired and no Warband Marks are spent

#### Scenario: Hire a recruit

- **WHEN** the guild has room and 100 Marks and hires a recruit priced at 80
- **THEN** the recruit joins the roster and the guild has 20 Marks left

### Requirement: Mission types and risk

The Deep SHALL offer six mission types with the following purposes and risks.

| Mission type | Risk to the squad | What it does |
|---|---|---|
| Supply Run | none | earns Marks |
| Construction | none | builds one piece of infrastructure |
| Recon | low | earns Marks and familiarity |
| Expedition | medium | earns the most Marks |
| Breakthrough | high | clears the frontier Layer |
| Gateway Expedition | high | opens the Gateway and clears Layer 30 |

#### Scenario: Match a mission to the goal

- **WHEN** the player wants to clear a frontier other than Layer 30
- **THEN** a Breakthrough is the only mission that can clear that Layer

### Requirement: Recommended squad Power

Each offer SHALL recommend Power according to its Layer and mission type. The Gateway Expedition uses the Breakthrough value. From Layer 26 on, let `n = Layer − 25`. Supply Run and Construction require `265 + 25n`, Recon `395 + 35n`, Expedition `525 + 45n` and Breakthrough `700 + 60n` for a Power ratio of 1. These are recommendations and never block launch.

Each offer also recommends one class. On a mission that can fail, a squad with that class in it SHALL count as having 10% more Power, rounded down.

#### Scenario: Read the Power recommendation

- **WHEN** a mission is offered on Layers 1 through 25
- **THEN** the game recommends the Power in the matching row and mission column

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

#### Scenario: Bring the recommended class

- **WHEN** a Layer 5 Expedition recommends 70 Power and a Vanguard, and a Vanguard with 96 effective Power goes alone
- **THEN** the squad counts as 105 Power, which is 150% of the recommended Power

#### Scenario: Void power threshold scaling

- **WHEN** a Breakthrough is offered on Layer 26
- **THEN** its recommended squad Power threshold is 700 + 60×1 = 760

### Requirement: Mission duration

Base duration SHALL depend on the Layer’s tier. Multiply the base seconds by the familiarity, Outpost and Bridge factors, then discard fractional seconds. The squad then changes it: a Scout or Saboteur SHALL take 10% off, and on a mission that can fail at least 150% of the recommended Power SHALL take 10% off the rest. The duration SHALL be worked out at launch and stay fixed from then on. Gateway Expeditions SHALL take exactly 72 hours regardless of modifiers and squad. A free emergency Supply Run takes at least 3 hours.

#### Scenario: Read the base duration

- **WHEN** the game creates an ordinary offer before applying any modifiers
- **THEN** the tier and type set its duration in hours

| Tier | Supply Run | Recon | Construction | Expedition | Breakthrough |
|---|---|---|---|---|---|
| The Shallows | 1 | 1 | 2 | 3 | 4 |
| The Warrens | 2 | 3 | 6 | 9 | 12 |
| The Hollows | 3 | 5 | 10 | 15 | 20 |
| The Sunken Reach | 4 | 6 | 12 | 18 | 24 |
| The Abyss | 5 | 8 | 16 | 24 | 32 |
| The Void | 6 | 10 | 20 | 30 | 40 |

#### Scenario: Effective duration combines modifiers

- **WHEN** a mission runs on a Layer with an Outpost (−25%) and Familiar (−30%) familiarity, and 5 shallower Layers have a Bridge (−2% each)
- **THEN** its base tier duration is multiplied by 0.75, 0.70, and 0.90
- **AND** a Gateway Expedition stays fixed at 72 hours regardless of any modifier

#### Scenario: A strong squad with a Scout

- **WHEN** a squad with a Scout and 150% of the recommended Power is picked for an Expedition of 9 hours
- **THEN** the launch screen shows 7 hours and 17 minutes, and the mission takes that long

#### Scenario: An Outpost is finished while a mission runs

- **WHEN** an Outpost is finished on a Layer where a Recon is running
- **THEN** that Recon keeps its end time, and later missions there are shorter

### Requirement: Gain familiarity on each Layer

Each Layer’s familiarity SHALL stay between 0 and 100 and never decrease. Every completed mission adds familiarity regardless of outcome. Supply Runs add 2, Recon and Construction add 5, and Expeditions, Breakthroughs and Gateway Expeditions add 15. The current band SHALL affect duration and Mark rewards on that Layer. The Layers tab SHALL show both effects of the current band.

#### Scenario: Apply the familiarity band

- **WHEN** the game calculates a duration or a Mark reward affected by familiarity
- **THEN** the current band gives the adjustment in this table

| Band | Familiarity | Mission duration | Marks |
|---|---|---|---|
| Unknown | 0–24 | no change | no change |
| Mapped | 25–49 | −15% | no change |
| Familiar | 50–74 | −30% | ×1.10 |
| Mastered | 75–100 | −45% | ×1.25 |

#### Scenario: Familiarity accrues and caps

- **WHEN** a Layer at familiarity 95 completes an Expedition (+15)
- **THEN** its familiarity becomes 100 after applying the cap

### Requirement: Offers on the frontier and the previous two Layers

The offer window SHALL include the frontier and up to two preceding Layers. Each offers a Supply Run, Recon and Expedition. Cleared Layers also offer Construction for each missing piece that is not already being built. The frontier offers a Breakthrough unless the Gateway Expedition takes its place (see “The Gateway at Layer 30”). A Layer leaving the window SHALL stop offering new missions. The Layers tab SHALL name the Layer whose clearing ends the missions on a selected cleared Layer, and say so on a Layer that gets none any more. Such a Layer SHALL show no durations.

#### Scenario: Offers right after discovery

- **WHEN** The Deep has just been discovered
- **THEN** Layer 1 offers exactly four missions, a Supply Run, Recon, Expedition and Breakthrough

#### Scenario: Offers with two cleared Layers behind the frontier

- **WHEN** the frontier is Layer 5, and Layers 3 and 4 have no infrastructure
- **THEN** there are 18 offers in all
- **AND** Layers 3, 4 and 5 each offer a Supply Run, Recon and Expedition, Layers 3 and 4 each offer four Constructions and Layer 5 offers one Breakthrough

#### Scenario: A Construction is running

- **WHEN** the player launches the Construction of an Outpost on Layer 3
- **THEN** no Outpost is offered on Layer 3 while it runs, and the other three pieces stay on offer

#### Scenario: A Layer leaves the offer window

- **WHEN** Layer 3 has no Bridge built or under construction and Layer 5 is cleared, so the frontier becomes Layer 6
- **THEN** Layer 3 has no more offers and the guild can no longer start its Bridge

#### Scenario: Read how long a building is of use

- **WHEN** the player selects cleared Layer 4 while Layer 5 is the frontier
- **THEN** the Layers tab says that missions there end once Layer 6 is cleared

### Requirement: Refresh and replace mission offers

An offer SHALL set price, recommended Power and one recommended class when drawn. The class is chosen at random among those that suit the tier. The duration of an offer SHALL follow the Layer’s familiarity and infrastructure at all times, so that the Deploy tab, the Layers tab and the launch agree. The game SHALL refill offers on launch and frontier changes, allowing identical missions to run together except duplicate Construction. All offers are redrawn every 6 hours or when there are none.

#### Scenario: Repeat a mission while the first is running

- **WHEN** a guild sends a squad on Recon and still has a free mission slot
- **THEN** the same Layer offers another Recon immediately

#### Scenario: Familiarity rises while an offer is open

- **WHEN** an ordinary mission is offered at Unknown familiarity and the Layer becomes Mapped
- **THEN** that offer takes 15% less time at once, without being redrawn

### Requirement: Build lasting infrastructure

Each cleared Layer SHALL support one Outpost, Supply Cache, Watchtower and Bridge. Construction can start only while the Layer is in the offer window and the piece is missing. When the mission ends the piece SHALL be added permanently, even if the Layer has since left the window. Prestige keeps all infrastructure.

#### Scenario: Build rejected on uncleared Layer

- **WHEN** a Layer has not been cleared
- **THEN** no Construction is offered there and no infrastructure can be added

#### Scenario: No duplicate infrastructure

- **WHEN** a Layer already has an Outpost
- **THEN** a second Outpost cannot be added to it

#### Scenario: A running Construction leaves the offer window

- **WHEN** a Bridge is already under construction on Layer 3 when Layer 6 becomes the frontier
- **THEN** the work finishes normally and Layer 3 gains the Bridge

### Requirement: Infrastructure prices and benefits

Prices SHALL use the Layer number L. An Outpost costs `85 + 6L` Marks and shortens missions there by 25%. A Supply Cache costs `110 + 7L` and adds 75% to Supply Run Marks there. A Watchtower costs `100 + 6L` and grants 40 familiarity at once. A Bridge costs `140 + 7L` and shortens missions on deeper Layers by 2%, up to 30% for 15 Bridges. All stay for good, but only a Bridge helps once its Layer gets no more offers. The Layers tab and the offer SHALL show what a piece does, where and until when.

#### Scenario: Watchtower grants familiarity on build

- **WHEN** the Construction of a Watchtower ends on a cleared Layer at familiarity 30
- **THEN** the infrastructure is recorded and that Layer's familiarity rises to 75 with 5 from the mission and 40 from the Watchtower

#### Scenario: Cap the Bridge discount

- **WHEN** a new Recon offer has 16 Bridges on shallower Layers
- **THEN** the Bridges reduce its duration by 30%
- **AND** the offer of another Bridge says that it is of no use

### Requirement: Choose an available squad

The game SHALL allow 1–5 Available mercenaries per squad. Enter on a Deploy offer opens squad selection if there is a free mission slot. Up and Down move the cursor and Space toggles a member. Left and Right do not switch tabs here. Enter with an empty squad SHALL leave the mission unstarted. Esc returns to the offers. The screen SHALL show the time, Power, chance of success and Marks for the squad picked so far, and the mission SHALL get these. The forecast SHALL allow the player to proceed below the recommended Power or without the suggested archetype.

#### Scenario: A weak squad can still be sent

- **WHEN** the player picks a squad with 10 effective Power for a Layer 1 Breakthrough, which recommends 25
- **THEN** the screen says that it can’t succeed and fails with a chance of 50%
- **AND** confirming spends 325 Warband Marks and starts the mission

#### Scenario: Concurrent-mission limit enforced

- **WHEN** the number of active missions already equals the effective concurrent limit
- **THEN** the game prevents a new launch and explains that all mission slots are in use
- **AND** it names what brings the next slot: Layer 3 for a Rank 1 guild that has not cleared it, Guild Rank 4 up to Rank 3, Guild Rank 5 at Rank 4, and nothing at Rank 5

#### Scenario: Back out of squad selection

- **WHEN** the player selects an available mercenary with Space and presses Esc
- **THEN** the Deploy list reappears with no Marks spent or mercenary assigned

### Requirement: Pay for and launch a mission

Normal launch prices in Marks SHALL use the Layer number L. Supply Run costs `5 + L`, Recon `30 + L`, Expedition `80 + 3L`, Breakthrough and Gateway Expedition `300 + 25L`, and Construction its build price. An unaffordable mission SHALL remain on offer. On success, Enter SHALL charge the price, assign the squad, set the end time from the shown duration and open Active. The player cannot recall the squad.

#### Scenario: Launch rejected for too few Marks

- **WHEN** the player has 82 Warband Marks and tries to launch a Layer 1 Expedition, which costs 83
- **THEN** the launch is rejected, no Marks are spent, and the offer stays in the list

#### Scenario: Launch a Recon

- **WHEN** the player confirms a valid squad for Layer 2 Recon priced at 32 Marks
- **THEN** the guild spends 32 Marks, the squad goes on mission and Active shows the running mission

### Requirement: Resolve missions on the real clock

Each mission SHALL use a UTC end time and run without mid-mission decisions. The game SHALL resolve a mission when a Deep update finds its end time has passed. Overdue missions SHALL resolve in the order they ended, as of their end times. Loading an Act 1 hero SHALL resolve all of them by the same rules and refresh offers and recruits. Results wait in a queue for review. The warband log retains at most the ten most recent outcomes.

#### Scenario: Mission completes while game is closed

- **WHEN** a mission's end time passed while the game was not running and an Act 1 hero is loaded
- **THEN** the game applies the outcome and rewards and queues the result for review

#### Scenario: Tick detects a completed mission

- **WHEN** a Deep update runs at or after an active mission’s end time
- **THEN** the mission is resolved that tick and its result is queued for review

### Requirement: When Deep updates wait

The Deep SHALL process missions only for Act 1 heroes. While a hero fishes or a Storm Leviathan window is open, checks wait and mission end times stay unchanged. All overdue missions SHALL resolve when processing resumes. A hero on the Voyage leaves them for the account’s next Act 1 hero (see [`vessel-act2`](../vessel-act2/spec.md)).

#### Scenario: Mission ends while the hero is fishing

- **WHEN** a mission's end time passes during a fishing session
- **THEN** the mission is resolved as soon as the session is over

#### Scenario: A hero on the Voyage leaves missions waiting

- **WHEN** a mission ends before a player loads a hero on the Voyage
- **THEN** its result waits for an Act 1 hero to load

### Requirement: Advance running missions during a Chrono Surge

Each batch of Chrono Surge ticks SHALL move the start and end times of running missions earlier by the simulated duration, but no end time before the present, even when the animation is skipped. The summary counts missions made due this way. Their results SHALL wait for the next eligible Deep update. Injury recovery, offer refreshes and recruit pools follow real time (see [`stormglass`](../stormglass/spec.md)).

#### Scenario: Chrono Surge finishes a mission

- **WHEN** a mission and an injury each have 3 hours left and the player lets a 4-hour Chrono Surge play to its end
- **THEN** the mission is due by the time the surge ends
- **AND** the injury still has almost 3 hours left

#### Scenario: A mission becomes due in the last batch

- **WHEN** the last batch of a surge brings a mission to its end
- **THEN** the summary counts it and the next Deep update resolves it

### Requirement: Collect mission results

At resolution, Marks, familiarity, levels, injuries and losses SHALL take effect immediately. The mission slot and surviving uninjured members become available at once. Results SHALL wait indefinitely. The Deep shows them one at a time. Only Enter collects the current result. Every other key, including Esc, is ignored until all are collected. Ordinary play SHALL announce completions in the ticker, except during a Chrono Surge.

#### Scenario: Two results are waiting

- **WHEN** two missions have finished and the player opens The Deep
- **THEN** the first result is shown, then the second after the first is collected
- **AND** the other Deep screens can be used only after both are collected

#### Scenario: A finished mission frees its slot

- **WHEN** a guild with a limit of 1 mission has a finished mission whose result is not collected yet
- **THEN** that mission no longer counts toward the limit

### Requirement: Roll the mission outcome

Supply Runs and Construction SHALL always succeed. Other missions SHALL divide total effective squad Power, with the bonus for the recommended class, by the recommended Power when resolving the mission. A promotion during a mission counts. Expertise does not affect the odds.

#### Scenario: Resolve a mission with risk

- **WHEN** the squad’s Power ratio is known for a Recon, Expedition, Breakthrough or Gateway Expedition
- **THEN** the game rolls one of the three outcomes with these probabilities

| Ratio | Success | Partial Success | Failure |
|---|---|---|---|
| 1.5 or more | 95% | 5% | 0% |
| 1.0 to below 1.5 | 60% + 25% × ratio, at most 90% | the rest | 0% |
| 0.75 to below 1.0 | 30% | 50% | 20% |
| below 0.75 | 0% | 50% | 50% |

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

### Requirement: Injuries and permanent losses

Only Partial Success or Failure on a risky mission SHALL trigger a harm roll for each member. Multiply the base chance by `1 − min(effective Resilience, 40) ÷ 100`. With any Medic, multiply again by 0.80 for non-Medics only. With any Vanguard, multiply again by 0.80 for everybody. A harmed member SHALL be lost with probability 5% on Partial Success or the listed chance on Failure. Otherwise the member is injured. With any Medic in the squad, a loss SHALL become an injury of 12–16 hours instead. Lost mercenaries leave the roster after all waiting results are collected.

#### Scenario: Check each squad member for harm

- **WHEN** a risky mission ends in Partial Success or Failure
- **THEN** the game uses the base harm chance for that outcome and rolls for permanent loss only if the member was harmed

| Mission type | Harmed on Partial Success | Harmed on Failure | Lost if harmed on Failure |
|---|---|---|---|
| Recon | 25% | 50% | 25% |
| Expedition | 35% | 65% | 35% |
| Breakthrough or Gateway Expedition | 45% | 80% | 45% |

#### Scenario: Chance of harm in a failed Expedition

- **WHEN** an Expedition with a Medic in the squad ends in Failure, and a Vanguard in it has effective Resilience 20
- **THEN** that Vanguard is harmed with a chance of 65% × 0.80 × 0.80 × 0.80 = 33.3%
- **AND** if harmed, it is injured for 12–16 hours with a chance of 35% and for 8–12 hours otherwise, but never lost

#### Scenario: Success harms nobody

- **WHEN** a Breakthrough ends in Success
- **THEN** no squad member is injured or lost

#### Scenario: Multiple Medics protect the same squad

- **WHEN** two Medics and a Scout return from a failed Recon
- **THEN** the Scout gets one 0.80 Medic factor and both Medics receive only their own Resilience reduction

### Requirement: Base Warband Marks by mission

The game SHALL award Marks at resolution. Construction always pays 0. A Gateway Expedition uses the Breakthrough reward. For Layers 26 and deeper, let `n = Layer − 25`. Base rewards SHALL be `210 + 10n` for Supply Run, `295 + 15n` for Recon, `730 + 35n` for Expedition and `281 + 13n` for Breakthrough or Gateway Expedition.

#### Scenario: Look up the base reward

- **WHEN** a mission on Layers 1–25 resolves
- **THEN** the game takes its base reward from the matching row and mission column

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

#### Scenario: Construction yields no Marks

- **WHEN** a Construction mission completes
- **THEN** it awards 0 Warband Marks (its value is the infrastructure it builds)

#### Scenario: Rewards at the start of The Void

- **WHEN** an Expedition on Layer 26 resolves
- **THEN** the base reward is 730 + 35 × 1 = 765 Marks

### Requirement: Apply reward modifiers in order

The game SHALL multiply base Marks by the Supply Cache factor (1.75 for Supply Runs only), then the Layer’s familiarity bonus before this mission’s gain (1.10 Familiar, 1.25 Mastered), then the outcome (1.00 Success, 0.60 Partial Success, 0.20 Failure), then random variation of up to 15% either way, then 0.5% more for each point of Expertise of the member with the most. Round to the nearest whole Mark and add it to both balance and lifetime earnings.

#### Scenario: Outcome scales the reward

- **WHEN** two otherwise-identical Expeditions resolve, one Success and one Failure
- **THEN** the Failure awards about 20% of the Success's Marks

#### Scenario: Supply Cache boosts only Supply Runs

- **WHEN** a Supply Cache exists on a Layer
- **THEN** Supply Run Mark rewards there are multiplied by 1.75 while Expedition and other rewards are unaffected

#### Scenario: Only the best Expertise counts

- **WHEN** a squad with members of 40 and 20 Expertise earns Marks
- **THEN** it gets 20% more Marks than a squad without Expertise

#### Scenario: Use familiarity before awarding the mission’s gain

- **WHEN** a Layer 1 Expedition succeeds at familiarity 45 with no random adjustment
- **THEN** it awards 130 Marks at Mapped familiarity
- **AND** its 15 familiarity raises the Layer to Familiar for later rewards

### Requirement: Sources and uses of Warband Marks

Warband Marks SHALL come only from the 50 granted at discovery and from mission rewards. They SHALL be spent only on launching missions (Construction included), hiring recruits, promoting mercenaries, and raising guild rank. Marks are never refunded and cannot be turned into another currency. A mission SHALL give the hero no XP, items, Stormglass, or Prestige Rank.

#### Scenario: Reward of a finished Expedition

- **WHEN** an Expedition is resolved as a Success
- **THEN** the player gains Warband Marks, familiarity on that Layer, and one completed mission for each squad member who is not lost
- **AND** the hero's XP, items, Stormglass, and Prestige Rank do not change

### Requirement: Recover from a shortage of Marks

If no offer is affordable, the frontier Supply Run SHALL become free and take at least 3 hours. It stays free until launched or until offers are replaced. The game has no daily free Supply Run. With no mission running, nobody available and every recruit unaffordable, the cheapest recruit SHALL become free.

#### Scenario: Not enough Marks for any mission

- **WHEN** the frontier is Layer 1 and the player has 3 Warband Marks, while the cheapest offer costs 6
- **THEN** the Layer 1 Supply Run costs nothing and takes 3 hours instead of 1

#### Scenario: Nobody is left

- **WHEN** the whole roster has been lost and the player has 20 Warband Marks, while the cheapest recruit costs 50
- **THEN** the cheapest recruit can be hired for free

### Requirement: Recover when everyone is injured

When no mission is running, nobody is available and all results are collected, the next Deep update SHALL immediately return the injured mercenary closest to recovery to Available status.

#### Scenario: Everyone is injured

- **WHEN** all mercenaries are injured, no mission is running, and all results are collected
- **THEN** the mercenary with the least recovery time left becomes available at once

### Requirement: Fracture regions and Power Cores

Clearing Layers 3, 7, 12, 18, 25 and 30 SHALL raise the account’s Fracture zone cap, announce the region in ordinary play and unlock its namesake core. In order these are Red Fault, Mirror Scar, Black Mouth, Hollow Throne, Wailing Reach and Origin Wound. The cap never decreases. See [`zones`](../zones/spec.md) for bounds and other gates, [`power-cores`](../power-cores/spec.md) for rates and [`ascension`](../ascension/spec.md) for tiers tied to these Layers.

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

From frontier Layer 30 until the Gateway opens, the Gateway Expedition SHALL take the place of the Layer 30 Breakthrough. Its offer SHALL remain available even if a saved frontier has advanced beyond the ordinary offer window. It costs 1,050 Warband Marks, recommends 1,000 Power and takes exactly 72 hours regardless of familiarity or infrastructure.

#### Scenario: Gateway Expedition offered at Layer 30

- **WHEN** the frontier reaches Layer 30 and the Gateway has not been opened
- **THEN** a Gateway Expedition mission becomes available and runs for a fixed 72 hours

#### Scenario: An older guild passed Layer 30 with the Gateway closed

- **WHEN** a saved guild has frontier Layer 34 and a closed Gateway
- **THEN** the Layer 30 Gateway Expedition stays on offer outside the ordinary three-Layer window
- **AND** Layer 34 has no Breakthrough on offer, and the Layers tab says to open the Gateway first

### Requirement: Open the Gateway with a successful expedition

Only Success on a Gateway Expedition SHALL open the Gateway permanently for the account and enable the Loom (see [`loom`](../loom/spec.md)). It SHALL also clear Layer 30 with everything that brings, once: the Origin Wound region, its Power Core and the achievements. An account with an open Gateway whose frontier is still Layer 30, from a time when that needed its own Breakthrough, SHALL get this on the next Deep update or load. Partial Success or Failure leaves a closed Gateway available for another attempt at full price.

#### Scenario: Gateway opens on success

- **WHEN** a Gateway Expedition resolves as a Success with Layer 30 still the frontier
- **THEN** the Gateway is marked opened and remains open thereafter across prestiges
- **AND** Layer 30 is cleared, Zones 27–30 open for heroes who meet the other gates, and Layer 31 offers its Breakthrough

#### Scenario: An older guild opened the Gateway but never cleared Layer 30

- **WHEN** a save with an open Gateway and frontier Layer 30 is loaded
- **THEN** Layer 30 is cleared without a mission, with its region, Power Core and achievements
- **AND** this does not happen again on later loads

#### Scenario: Gateway stays closed after a partial success

- **WHEN** a Gateway Expedition resolves as a Partial Success
- **THEN** the Gateway stays closed and another Gateway Expedition can be launched for 1,050 Warband Marks

### Requirement: Navigate the Deep

After discovery D SHALL open the Deep on Layers in Act 1. Esc closes a tab outside selection and confirmation. Pending results take priority. Left and Right SHALL cycle through Layers, Active, Deploy, Roster and Recruit outside squad selection. `?` toggles the current tab’s help. Layers shows familiarity and infrastructure, durations where missions still go, and the mission that clears the frontier. Active shows running missions and recent outcomes. Deploy offers missions and squad selection. Roster and Recruit manage mercenaries.

#### Scenario: The Deep is not discovered

- **WHEN** the player presses D before The Deep is discovered
- **THEN** nothing opens, and neither the D entry nor the Deep panel is shown

#### Scenario: Cycle back to Layers

- **WHEN** the player is on Recruit without results waiting and presses Right
- **THEN** the Layers tab opens

### Requirement: Show mission status on the main screen

The D key hint SHALL mark running missions and use a different mark for waiting results. On larger terminals the Deep panel SHALL show guild rank, Warband Marks, running missions against the limit, time to the next finish, the frontier Layer and counts of mercenaries available, on mission and injured.

#### Scenario: Results came in while the game was closed

- **WHEN** an Act 1 hero is loaded and a mission finished while the game was closed
- **THEN** the D entry in the key list shows that a result is waiting

#### Scenario: A mission is running

- **WHEN** the guild has one mission running out of two allowed and no results waiting
- **THEN** the D hint marks a running mission and the large panel shows 1 of 2
