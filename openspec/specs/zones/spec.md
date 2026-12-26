# Zones and world progression

## Purpose

The hero travels automatically through 50 zones. This spec covers the bosses, Prestige Ranks and account progress needed to move on, and when the hero must repeat a zone. See [`combat`](../combat/spec.md) for enemy stats and fights, [`items`](../items/spec.md) for loot, [`deep`](../deep/spec.md) for Layer breakthroughs and [`loom`](../loom/spec.md) for Woven Patterns.

[Zone list](#requirement-the-50-zones) · [Bosses](#requirement-ten-ordinary-kills-bring-out-a-boss) · [Prestige gates](#requirement-prestige-gates-before-the-fracture) · [Stormbreaker](#requirement-stormbreaker-and-the-storm-citadel) · [Fracture regions](#requirement-fracture-regions-opened-by-the-deep) · [Loom chapters](#requirement-loom-chapters-opened-by-woven-patterns) · [Frontier backoff](#requirement-frontier-backoff-after-a-death)

## Requirements

### Requirement: The 50 zones

The world SHALL have 50 numbered zones and 235 subzones. Each subzone has a name, a short description shown in the zone panel and a named boss. The last boss in each zone is its zone boss. A new hero SHALL start in Zone 1, Subzone 1 with only Zones 1 and 2 unlocked and no bosses defeated. The six Fracture regions cover Zones 12–30 and the five Loom chapters cover Zones 31–50.

#### Scenario: Following the route through the world

- **WHEN** a hero progresses from Meadow to The Origin Thread
- **THEN** the hero encounters these zones in order, with the indicated number of subzones in each

| Zones | Region or chapter | Zone names in order | Subzones in each zone |
|---|---|---|---|
| 1–4 | None | Meadow, Dark Forest, Mountain Pass, Ancient Ruins | 3 |
| 5–10 | None | Volcanic Wastes, Frozen Tundra, Crystal Caverns, Sunken Kingdom, Floating Isles, Storm Citadel | 4 |
| 11 | None | The Expanse | 4 |
| 12–14 | Red Fault | Splintered Rim, Ember Ravine, Heart of the Fault | 5 |
| 15–17 | Mirror Scar | Shard Fields, Refraction Steps, Hall of Second Suns | 5 |
| 18–20 | Black Mouth | Ashen Verge, Throat of the World, The Black Mouth | 5 |
| 21–23 | Hollow Throne | Sunken Processional, The Pale Archive, The Hollow Throne | 5 |
| 24–26 | Wailing Reach | The Stillborn Sea, Resonance Fault, The Wailing Reach | 5 |
| 27–30 | Origin Wound | The Scar Root, Echoing Abyss, Threshold of Silence, The Origin Wound | 5 |
| 31–34 | Thread Wilds | Threadbare Wastes, Spindle Hollow, The Weft Expanse, Heart of the Thread Wilds | 5 |
| 35–38 | Woven Frontier | Loom's Edge, Shuttle Run, The Pattern Gate, Heart of the Woven Frontier | 5 |
| 39–42 | The Unraveling | Frayed Reaches, The Loose Ends, Tangle of Fates, Heart of the Unraveling | 5 |
| 43–46 | Grand Design | The Blueprint Halls, Architect's Loom, Tapestry of Stars, Heart of the Grand Design | 5 |
| 47–50 | Final Weave | The Last Shuttle, Reality's Seam, The World Loom, The Origin Thread | 5 |

#### Scenario: Fresh character starting location

- **WHEN** a new character is created
- **THEN** the current location is Zone 1, Subzone 1
- **AND** Zones 1 and 2 are unlocked while Zone 3 and beyond are locked
- **AND** the hero has defeated no bosses

#### Scenario: Final subzone carries the zone boss

- **WHEN** the player reaches the last subzone of a zone
- **THEN** the boss there is the only one that can complete the zone

### Requirement: Ten ordinary kills bring out a boss

Only ordinary overworld kills in the current subzone SHALL count toward its boss. The tenth kill makes the named boss the next overworld opponent. The count SHALL stay at 10 until the boss fight ends or progress resets. Dungeon kills and simulated kills during time away never add to it. No second boss can be waiting.

#### Scenario: The tenth kill

- **WHEN** a hero with 9 kills defeats another ordinary overworld enemy
- **THEN** the hero gets the ordinary kill rewards and has zero kills left until the boss
- **AND** the boss appears after the hero finishes recovering, if no other activity intervenes

#### Scenario: A dungeon delays the boss

- **WHEN** the tenth kill reveals a dungeon and the hero defeats the enemies inside
- **THEN** the count stays at 10 and only the original subzone boss awaits the hero's return
- **AND** dying in the dungeon also leaves that boss waiting

#### Scenario: Fishing delays the boss

- **WHEN** the tenth kill reveals a fishing spot
- **THEN** the hero finishes fishing and recovering before fighting the boss

#### Scenario: A hero returns from time away

- **WHEN** the hero was saved with 9 kills and earns XP from simulated kills on opening the save
- **THEN** the hero still needs 1 ordinary overworld kill to face the boss

### Requirement: Reset the subzone kill count

The count SHALL return to zero after an overworld boss defeat, enrage, retreat or prestige. The first two consecutive deaths to ordinary enemies and a death in a dungeon preserve progress. The [`combat`](../combat/spec.md) capability defines when death or a stalemate causes a retreat.

#### Scenario: Boss defeat resets the counter

- **WHEN** the subzone boss falls
- **THEN** the hero needs 10 fresh kills before the next boss, even when the hero stays in the same subzone

#### Scenario: Death during a boss fight resets progress

- **WHEN** the hero dies fighting an overworld boss
- **THEN** the hero retreats and must earn 10 kills again

#### Scenario: A dungeon stalemate loses progress

- **WHEN** the tenth kill reveals a dungeon and a fight there reaches its time limit
- **THEN** the hero retreats with zero kills and the waiting boss is gone

#### Scenario: One death to an ordinary enemy keeps progress

- **WHEN** a hero with 7 kills in a subzone dies once to an ordinary enemy and then defeats it
- **THEN** the kill counter is 8

#### Scenario: Dungeon kills do not count

- **WHEN** a hero with 7 kills in a subzone finds a dungeon and defeats 12 enemies in it
- **THEN** the kill counter is still 7 after the dungeon

### Requirement: Travel through subzones

The hero SHALL travel automatically. The player cannot choose a destination, even one already unlocked. Entry into a zone, retreat, boss enrage, prestige and a cycle through the same zone all start at Subzone 1. Each non-final boss defeat SHALL advance the hero by one subzone. This is the only way forward, so a return visit requires another 10 ordinary kills and a boss victory in each subzone.

#### Scenario: Later subzone requires the previous boss

- **WHEN** a hero is in Subzone 2 of a zone and has not defeated its boss
- **THEN** the hero cannot move on to Subzone 3, however many ordinary enemies it defeats

#### Scenario: Bosses must be defeated again after a retreat

- **WHEN** a hero dies to the boss of Subzone 3 and retreats to Subzone 1 of the same zone
- **THEN** the hero must defeat the bosses of Subzones 1 and 2 again before it is back in Subzone 3

#### Scenario: Non-final subzone boss advances the subzone

- **WHEN** the player defeats a non-final subzone boss
- **THEN** the current subzone advances by one within the same zone

### Requirement: Where a zone victory leads

The hero SHALL move to the next zone only on defeating the current zone's final boss. A zone victory counts as a clear even if the hero stays (see [`achievements`](../achievements/spec.md)). Frontier backoff can first require a repeat of the current zone. Otherwise the next zone's gates at the moment of victory SHALL decide where the hero goes. A gate opening later requires another victory.

#### Scenario: A zone boss falls without frontier backoff

- **WHEN** the hero clears a zone and has no delay before the next zone
- **THEN** the next fight takes place according to these rules

| Zone just completed | All gates met | A gate is unmet |
|---|---|---|
| 1–9 | Next zone, Subzone 1 | Same final subzone, with the required Prestige Rank shown |
| 10 | Zone 11, Subzone 1 at any rank | No further gate once the boss falls |
| 11–49 | Next zone, Subzone 1 | Same zone, Subzone 1 (a cycle) |
| 50 | Same zone, Subzone 1 (a cycle) | No next zone |

#### Scenario: Zone completes and advances when prestige allows

- **WHEN** a hero at P5 defeats the Zone 2 boss without frontier backoff
- **THEN** the next zone is unlocked and becomes the current zone at Subzone 1

#### Scenario: Zone completes but is prestige-gated

- **WHEN** a hero without frontier backoff clears a zone in Zones 1–9 below the rank needed for the next zone
- **THEN** the player stays in the final subzone of the current zone and the outcome reports the required prestige rank for the next zone
- **AND** the same zone boss appears again after 10 more kills

### Requirement: Prestige gates before the Fracture

The hero's current Prestige Rank SHALL meet the next zone's requirement when crossing into Zones 2–10, even after a previous visit. The P25 listed for The Expanse applies when recalculating unlocks on prestige and when applying Storm's End to a hero's unlocks. Clearing Zone 10 SHALL open The Expanse at any rank. The tables for Fracture regions and Loom chapters give the ranks for Zones 12–50.

#### Scenario: Unlocks by rank through Zone 11

- **WHEN** a prestige reset recalculates the hero's unlocked zones
- **THEN** these are the minimum ranks for the first eleven zones

| Zones | Minimum Prestige Rank |
|---|---|
| 1–2 | P0 |
| 3–4 | P5 |
| 5–6 | P10 |
| 7–8 | P15 |
| 9–10 | P20 |
| 11 | P25 |

#### Scenario: Zone 3 prestige boundary

- **WHEN** the hero defeats Zone 2's final boss without frontier backoff
- **THEN** the hero stays in Zone 2 at P4 and can enter Zone 3 at exactly P5

#### Scenario: Spent ranks close the way forward

- **WHEN** a hero enters Zone 3 at P5, spends 2 ranks, retreats to Zone 2 after a stalemate and defeats the Zone 2 boss again
- **THEN** the hero stays in Zone 2's final subzone and is told that Zone 3 needs P5

### Requirement: Entering the first Fracture and Loom zones

On a clear of Zone 11 or 30 without frontier backoff, the game SHALL check for newly earned ranks, including those from challenges, Power Cores and the Loom. Once unlocked, Zones 12 and 31 SHALL keep their rank eligibility until the next prestige even if the hero spends ranks. Their Layer and pattern requirements still apply. Later steps in either band check the hero's current rank again.

#### Scenario: A rank earned without prestige opens Zone 12

- **WHEN** a hero at P49 with Red Fault open earns 1 rank from a challenge, a Power Core or the Loom, then defeats the Zone 11 boss
- **THEN** the hero moves on to Zone 12, Subzone 1

#### Scenario: A rank earned without prestige opens Zone 31

- **WHEN** a hero with 4 completed Woven Patterns earns 1 rank from a Power Core at P1,999 and clears Zone 30
- **THEN** the hero enters Zone 31, Subzone 1

#### Scenario: Spending ranks after unlocking Zone 12

- **WHEN** a hero with Red Fault open unlocks Zone 12 at P50, spends 1 rank and then clears Zone 11
- **THEN** the hero enters Zone 12 at P49
- **AND** clearing Zone 12 at that rank starts Zone 12 again because Zone 13 needs P50

#### Scenario: Spending ranks after unlocking Zone 31

- **WHEN** a hero with 4 completed patterns unlocks Zone 31 at P2,000, spends 1 rank and then clears Zone 30
- **THEN** the hero enters Zone 31 at P1,999 and needs P2,000 to advance to Zone 32

### Requirement: Stormbreaker and the Storm Citadel

Only the final boss of Zone 10 SHALL require Stormbreaker. Forging it unlocks the account's Stormbreaker achievement, which lets every hero fight that boss normally. Without it the boss blocks the hero's attacks (see [`combat`](../combat/spec.md)). Death or enrage ends the encounter as usual. Even if reflection kills the boss, the hero SHALL gain no zone clear, boss item or passage to Zone 11.

#### Scenario: Blocked without Stormbreaker

- **WHEN** the player fights the Zone 10 final boss without the Stormbreaker achievement
- **THEN** no attack of the hero does any damage
- **AND** the fight cannot grant passage to Zone 11

#### Scenario: Reflection kills the boss without Stormbreaker

- **WHEN** reflected damage takes the final boss of Zone 10 to zero HP before the account has forged Stormbreaker
- **THEN** the hero gains kill XP and credit toward kill and boss totals (see [`achievements`](../achievements/spec.md))
- **AND** the boss drops no item and stays undefeated for zone progress
- **AND** the hero stays in the final subzone and needs 10 more kills before the boss reappears

#### Scenario: Allowed with Stormbreaker

- **WHEN** the player fights the Zone 10 final boss and holds the Stormbreaker achievement
- **THEN** the weapon gate does not block the fight

#### Scenario: Gate does not affect other bosses

- **WHEN** the player fights a non-final Zone 10 subzone boss, or any boss in a zone other than Zone 10, without Stormbreaker
- **THEN** the weapon gate does not apply

#### Scenario: The Storm Citadel boss waits outside a dungeon

- **WHEN** the tenth kill in Zone 10's final subzone reveals a dungeon before the account has forged Stormbreaker
- **THEN** the hero can damage every dungeon enemy, including the dungeon boss
- **AND** the Storm Citadel boss still blocks attacks when the hero returns

### Requirement: Storm's End and The Expanse

A victory over the final boss of Zone 10 SHALL unlock Storm's End and Zone 11, even when frontier backoff delays travel. Otherwise the hero enters Zone 11 immediately. On clearing The Expanse the hero SHALL start it again at Subzone 1 until Red Fault is open and the hero has unlocked Zone 12. The first cycle at P15 or higher reveals the Deep (see [`deep`](../deep/spec.md)).

#### Scenario: Storm's End on Zone 10 completion

- **WHEN** the player defeats the Zone 10 final boss with Stormbreaker and no frontier backoff
- **THEN** the Storm's End achievement unlocks, Zone 11 unlocks, and the player is moved to Zone 11, Subzone 1

#### Scenario: Zone 11 opens below P25

- **WHEN** a hero at P3 after forging Stormbreaker defeats the Zone 10 final boss for the first time
- **THEN** the hero moves to Zone 11, Subzone 1

#### Scenario: Expanse cycles when no Fracture is open

- **WHEN** the player defeats the Zone 11 boss and the Fracture zone cap is 11 or lower
- **THEN** the player returns to Zone 11, Subzone 1 (Expanse cycle)

#### Scenario: Expanse advances to Zone 12 when Fracture is open

- **WHEN** the player defeats the Zone 11 boss, Red Fault is open, Zone 12 is unlocked and no frontier backoff applies
- **THEN** the player advances into Zone 12 at Subzone 1

### Requirement: Fracture regions opened by the Deep

Each listed Deep Layer breakthrough SHALL open an entire Fracture region for the account. The Fracture cap starts at Zone 11 and rises to the last zone of each open region. Prestige never lowers it. Each hero also needs the region's rank to unlock it. The last open zone SHALL cycle until the next becomes available. After Zone 30 that means unlocking Zone 31. Other subzone and combat rules still apply.

#### Scenario: A breakthrough opens another region

- **WHEN** the account completes one of these breakthroughs
- **THEN** heroes meeting the corresponding Prestige Rank can progress through the region

| Deep Layer | Region | Zones | Minimum Prestige Rank |
|---|---|---|---|
| 3 | Red Fault | 12–14 | P50 |
| 7 | Mirror Scar | 15–17 | P75 |
| 12 | Black Mouth | 18–20 | P100 |
| 18 | Hollow Throne | 21–23 | P150 |
| 25 | Wailing Reach | 24–26 | P200 |
| 30 | Origin Wound | 27–30 | P300 |

#### Scenario: Red Fault opens at Deep Layer 3

- **WHEN** the Deep reaches a Layer 3 breakthrough and the player holds P50
- **THEN** Zones 12, 13, and 14 become unlocked and Zone 15 stays locked

#### Scenario: Full Fracture band at cap 30

- **WHEN** the Fracture cap is 30 and prestige is at least P300
- **THEN** the hero meets the Layer and rank requirements for Zones 12–30 and still needs the separate Loom gates for Zone 31

#### Scenario: Prestige still gates within an opened cap

- **WHEN** the Fracture cap reaches Zone 20 for a hero who has never risen above P50
- **THEN** Zones 12–14 unlock while Zones 15 and above stay locked until P75 and beyond are reached

#### Scenario: Cap zone cycles instead of advancing

- **WHEN** the hero clears the last open Fracture zone and cannot enter the next zone
- **THEN** the hero starts the same zone again at Subzone 1

### Requirement: Loom chapters opened by Woven Patterns

The account's completed Woven Patterns SHALL set the Loom cap at the last zone of the highest chapter whose pattern requirement is met. Before 4 patterns no Loom zone opens. To unlock a chapter the hero SHALL also meet its Ascension and prestige requirements. Ascension is checked for every step within a chapter as well as on entry. The cap zone always cycles. Zone 50 is the end of the route.

#### Scenario: A chapter comes within reach

- **WHEN** the account completes enough Woven Patterns to open a chapter
- **THEN** these are the minimums for the chapter's zones

| Completed patterns | Chapter | Zones | Ascension | Prestige Rank |
|---|---|---|---|---|
| 4 | Thread Wilds | 31–34 | None | P2,000 |
| 8 | Woven Frontier | 35–38 | VII | P5,000 |
| 16 | The Unraveling | 39–42 | VIII | P15,000 |
| 22 | Grand Design | 43–46 | IX | P30,000 |
| 28 | Final Weave | 47–50 | X | P50,000 |

#### Scenario: Three patterns still leave the hero in Zone 30

- **WHEN** a hero at P2,000 clears Zone 30 with 3 completed Woven Patterns
- **THEN** the hero starts Zone 30 again at Subzone 1 and must clear it again after the fourth pattern

#### Scenario: First Loom chapter unlocks

- **WHEN** the player has completed 4 Woven Patterns and holds P2,000 (no Ascension requirement)
- **THEN** Zones 31–34 unlock and Zone 35 stays locked

#### Scenario: Ascension gate blocks the second chapter

- **WHEN** the player has 28 patterns and P50,000 but only Ascension VI
- **THEN** Zones 31–34 unlock but Zone 35 remains locked until Ascension VII is reached

#### Scenario: Ascension gate holds when walking on

- **WHEN** a hero with 28 patterns, P50,000, and Ascension VI defeats the zone boss of Zone 34
- **THEN** the hero starts Zone 34 again at Subzone 1 and must defeat that boss again after reaching Ascension VII

#### Scenario: An older save is already past an Ascension gate

- **WHEN** a hero at P50,000 and Ascension VI with 28 patterns loads in Zone 36 and clears it
- **THEN** the hero starts Zone 36 again at Subzone 1
- **AND** after reaching Ascension VII and clearing Zone 36 again, the hero enters Zone 37

#### Scenario: Prestige gate within the pattern cap

- **WHEN** the account has enough patterns for Zone 50 but the hero has only reached P2,000
- **THEN** only Zones 31–34 unlock and Zone 35 and beyond stay locked

#### Scenario: Loom cap zone cycles

- **WHEN** the player defeats the zone boss of the current Loom cap zone
- **THEN** the zone returns to Subzone 1 (Loom-zone cycle)

#### Scenario: The last zone

- **WHEN** the hero defeats Zone 50's final boss for the first time
- **THEN** the hero returns to Zone 50, Subzone 1 and records the Vessel signal even with Act 2 switched off (see [`vessel-act2`](../vessel-act2/spec.md))

### Requirement: Zone progress on prestige

Prestige SHALL return the hero to Zone 1, Subzone 1, clearing boss victories, kills, any waiting boss and frontier backoff. The game SHALL mark all zones through 30 whose rank requirement the new rank meets as unlocked, then apply the Loom pattern, Ascension and rank gates for Zones 31–50. The hero must still beat every boss on the route and meet each Fracture region's Deep Layer requirement.

#### Scenario: Reset returns to the start and keeps prestige-eligible zones

- **WHEN** the player prestiges to a rank of P5
- **THEN** the current location is Zone 1, Subzone 1 with no bosses defeated
- **AND** Zones 1–4 are unlocked (P0 and P5 zones) while Zone 5 (P10) is not

#### Scenario: Zone 1 always survives reset

- **WHEN** a prestige reset occurs at any rank
- **THEN** Zone 1 is unlocked and is the current zone

#### Scenario: A prestige unlock cannot bypass a Layer

- **WHEN** a hero prestiges to P50 before the account reaches the Layer 3 breakthrough
- **THEN** Zones 12–14 meet their rank requirement but the hero still cycles in Zone 11 until Red Fault opens

### Requirement: Frontier backoff after a death

A retreat caused by death SHALL delay reentry into that zone by one cycle per consecutive death retreat from it, up to 8 cycles. This applies after death to a boss or a third consecutive death to an ordinary enemy (see [`combat`](../combat/spec.md)). Stalemates and enrages do not add cycles. A death retreat from another zone starts a new count at 1. Defeating any boss in the recorded zone, loading the hero or prestiging SHALL clear the count and remaining delay.

#### Scenario: The delay stops growing after eight retreats

- **WHEN** the first boss in Zone 6 forces a ninth consecutive retreat to Zone 5
- **THEN** the hero must repeat Zone 5 eight times before a victory there can lead back to Zone 6

### Requirement: Frontier backoff before other gates

While any delay remains, clearing the zone immediately before the recorded zone SHALL consume one cycle and return the hero to Subzone 1 of the zone just cleared. This happens before checking the usual gates for movement. The ticker names the zone the hero is regrouping for. Other destinations are unaffected.

#### Scenario: A death retreat and a missing rank

- **WHEN** a hero enters Zone 3 at P5, spends 2 ranks and dies to its first boss, triggering a first retreat to Zone 2
- **THEN** clearing Zone 2 at P3 first consumes the delay and returns the hero to Zone 2, Subzone 1
- **AND** the next clear at P3 leaves the hero in the final subzone and reports that Zone 3 needs P5

#### Scenario: Backoff consumes one cycle

- **WHEN** the hero clears the current zone with a delay still in effect for the next zone
- **THEN** the hero returns to Subzone 1 of the current zone and consumes one cycle of the delay

#### Scenario: Second retreat in a row costs two cycles

- **WHEN** a hero at P10 dies to the first boss of Zone 6 for the second time in a row
- **THEN** the next two victories in Zone 5 each start Zone 5 again, and the third leads to Zone 6

#### Scenario: Backoff holds between Zones 10 and 11

- **WHEN** a hero has just retreated from Zone 11 to Zone 10 after a first death to a boss and completes Zone 10
- **THEN** the clear counts for Storm's End and opens Zone 11, but the hero starts Zone 10 again
- **AND** the hero enters Zone 11 on the next Zone 10 victory

#### Scenario: Backoff clears once the zone is survived

- **WHEN** the player defeats a boss in the zone previously retreated from
- **THEN** the count and delay reset and normal advancement resumes

#### Scenario: Backoff is scoped to the retreated zone

- **WHEN** the most recent death retreat was from Zone 5 and the hero clears Zone 1
- **THEN** the hero advances to Zone 2 without a delay
