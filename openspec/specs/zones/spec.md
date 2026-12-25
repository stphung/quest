# Zones & World Progression Specification

## Purpose

Define how the hero advances through the game world: a fixed 50-zone structure divided into subzones, boss-gated forward movement, the Zone 10 Stormbreaker weapon gate and the infinitely cycling Expanse, and the two endgame zone bands: Deep-unlocked Fracture zones (12-30) and Woven-Pattern-unlocked Loom zones (31-50). The hero moves on its own; the player cannot choose a zone. This capability also fixes the numeric unlock gates and per-zone prestige requirements. Enemy stats and fights belong to the combat capability, and the level of the items found in a zone belongs to the items capability. The internals of the Deep and Loom are owned by other capabilities and referenced here only as unlock sources.

## Requirements

### Requirement: Fifty-Zone World Structure

The system SHALL provide exactly 50 zones, each identified by a zone ID from 1 to 50 and containing an ordered list of subzones, where the last subzone of every zone holds that zone's zone boss. A newly created character SHALL start in Zone 1, Subzone 1 with Zones 1 and 2 unlocked and no bosses defeated.

Every subzone SHALL have its own name, its own named boss, and a short description that the player sees, 235 subzones in all. Zones 12-30 are the Fracture zones, in six regions. Zones 31-50 are the Loom zones, in five chapters. A region or chapter opens as a whole.

| Zones | Region or chapter | Zone names in order | Subzones in each zone |
|---|---|---|---|
| 1-4 | None | Meadow, Dark Forest, Mountain Pass, Ancient Ruins | 3 |
| 5-10 | None | Volcanic Wastes, Frozen Tundra, Crystal Caverns, Sunken Kingdom, Floating Isles, Storm Citadel | 4 |
| 11 | None | The Expanse | 4 |
| 12-14 | Red Fault | Splintered Rim, Ember Ravine, Heart of the Fault | 5 |
| 15-17 | Mirror Scar | Shard Fields, Refraction Steps, Hall of Second Suns | 5 |
| 18-20 | Black Mouth | Ashen Verge, Throat of the World, The Black Mouth | 5 |
| 21-23 | Hollow Throne | Sunken Processional, The Pale Archive, The Hollow Throne | 5 |
| 24-26 | Wailing Reach | The Stillborn Sea, Resonance Fault, The Wailing Reach | 5 |
| 27-30 | Origin Wound | The Scar Root, Echoing Abyss, Threshold of Silence, The Origin Wound | 5 |
| 31-34 | Thread Wilds | Threadbare Wastes, Spindle Hollow, The Weft Expanse, Heart of the Thread Wilds | 5 |
| 35-38 | Woven Frontier | Loom's Edge, Shuttle Run, The Pattern Gate, Heart of the Woven Frontier | 5 |
| 39-42 | The Unraveling | Frayed Reaches, The Loose Ends, Tangle of Fates, Heart of the Unraveling | 5 |
| 43-46 | Grand Design | The Blueprint Halls, Architect's Loom, Tapestry of Stars, Heart of the Grand Design | 5 |
| 47-50 | Final Weave | The Last Shuttle, Reality's Seam, The World Loom, The Origin Thread | 5 |

#### Scenario: Fresh character starting location

- **WHEN** a new character is created
- **THEN** the current location is Zone 1, Subzone 1
- **AND** Zones 1 and 2 are unlocked while Zone 3 and beyond are locked
- **AND** the defeated-boss set is empty

#### Scenario: Final subzone carries the zone boss

- **WHEN** the player reaches the last subzone of a zone
- **THEN** that subzone's boss is the zone boss (zone-completing), and all earlier subzone bosses are non-zone bosses

### Requirement: Subzone Boss Spawning And Kill Tracking

The system SHALL count enemy kills within the current subzone and, upon reaching 10 kills, flag the subzone boss to spawn as the next enemy. While the boss fight is active, further kills SHALL NOT increment the counter. Only ordinary enemies defeated in the overworld SHALL count; kills in a dungeon and time spent away from the game SHALL NOT.

The kill counter SHALL reset to 0 when the subzone boss is defeated, when the boss enrages, when the hero retreats, and on prestige. The `combat` capability says when a hero retreats: after a death to a boss, after the third death in a row to an ordinary enemy, and after a stalemate. A single death to an ordinary enemy and a death in a dungeon SHALL NOT reset the counter.

#### Scenario: Boss spawns on the tenth kill

- **WHEN** the player accumulates 10 kills in the current subzone
- **THEN** the boss-fight flag is set and the subzone's named boss is spawned
- **AND** the kills-until-boss count reads 0

#### Scenario: Kills do not accumulate during a boss fight

- **WHEN** an additional enemy is killed while the boss-fight flag is already set
- **THEN** the kill counter stays at 10 and no second boss is queued

#### Scenario: Boss defeat resets the counter

- **WHEN** the subzone boss is defeated
- **THEN** the kill counter is reset to 0 and the boss-fight flag is cleared, so a full 10 kills are needed before the next boss

#### Scenario: Death during a boss fight resets progress

- **WHEN** the player dies while fighting the subzone boss
- **THEN** the hero retreats, the kill counter is reset to 0, and the boss-fight flag is cleared, requiring the full 10 kills before a boss appears again

#### Scenario: One death to an ordinary enemy keeps progress

- **WHEN** a hero with 7 kills in a subzone dies once to an ordinary enemy and then defeats it
- **THEN** the kill counter is 8

#### Scenario: Dungeon kills do not count

- **WHEN** a hero with 7 kills in a subzone finds a dungeon and defeats 12 enemies in it
- **THEN** the kill counter is still 7 after the dungeon

### Requirement: Subzone Access And Advancement

The system SHALL move the hero through the subzones of a zone in order, without input from the player. The player SHALL NOT be able to choose a zone or subzone or to travel to one, even when it is unlocked. Defeating a non-final subzone boss SHALL advance the player to the next subzone within the same zone, and that is the only way into a later subzone.

A hero SHALL enter every zone at Subzone 1. A retreat, a boss enrage, a prestige, and a cycle (completing a zone that the hero cannot leave yet, see the next requirement) SHALL also put the hero in Subzone 1. From there the hero SHALL defeat each subzone boss again, with 10 kills before each, even when that boss has been defeated before.

#### Scenario: Later subzone requires the previous boss

- **WHEN** a hero is in Subzone 2 of a zone and has not defeated its boss
- **THEN** the hero cannot move on to Subzone 3, however many ordinary enemies it defeats

#### Scenario: Bosses must be defeated again after a retreat

- **WHEN** a hero dies to the boss of Subzone 3 and retreats to Subzone 1 of the same zone
- **THEN** the hero must defeat the bosses of Subzones 1 and 2 again before it is back in Subzone 3

#### Scenario: Non-final subzone boss advances the subzone

- **WHEN** the player defeats a non-final subzone boss
- **THEN** the current subzone advances by one within the same zone

### Requirement: Zone Advancement Prestige And Boss Gate

The system SHALL advance the player to the next zone only when the current zone's final (zone) boss is defeated AND the gates of the next zone are met at that moment. The gates are the next zone's prestige requirement and, from Zone 12 on, the Deep, Woven Pattern, and Ascension gates below. If the zone boss falls but a gate is not met, the player SHALL remain in the current zone. The frontier backoff (see "Frontier Death-Loop Backoff") can keep the hero in the current zone as well.

| Zone just completed | Gates of the next zone met | A gate is not met |
|---|---|---|
| 1-9 | Next zone, Subzone 1 | Same zone, same final subzone; the player is told the prestige rank that is needed |
| 10 | Zone 11, Subzone 1, at any prestige rank | Not possible |
| 11-49 | Next zone, Subzone 1 | Same zone, Subzone 1 (a cycle) |
| 50 | There is no next zone | Same zone, Subzone 1 (a cycle) |

A gate that opens later SHALL NOT move the hero by itself; the hero moves on the next time it defeats the zone boss. The prestige rank held at that moment counts, so a hero that has spent ranks and fallen below the requirement stays, even if it had entered the next zone before. Zones 12 and 31 are the exception: once unlocked, they stay open until the next prestige.

Known gap: Zones 12 and 31 do not open today when the missing prestige ranks come from a challenge, a Power Core, or the Loom. The hero keeps starting Zone 11 or 30 again until the next prestige, ascension, opened Fracture region, or completed Woven Pattern.

#### Scenario: Zone completes and advances when prestige allows

- **WHEN** the player defeats a zone boss and holds at least the next zone's prestige requirement
- **THEN** the next zone is unlocked and becomes the current zone at Subzone 1

#### Scenario: Zone completes but is prestige-gated

- **WHEN** the player defeats the zone boss of one of Zones 1-9 but lacks the next zone's prestige requirement
- **THEN** the player stays in the final subzone of the current zone and the outcome reports the required prestige rank for the next zone
- **AND** the same zone boss appears again after 10 more kills

#### Scenario: Spent ranks close the way forward

- **WHEN** a hero at P5 enters Zone 3, spends 2 prestige ranks, retreats to Zone 2, and defeats the Zone 2 boss again
- **THEN** the hero stays in Zone 2 and is told that the next zone needs P5

### Requirement: Per-Zone Prestige Requirements

The system SHALL gate zone unlocking by prestige rank using these exact minimums: Zones 1-2 require P0; Zones 3-4 require P5; Zones 5-6 require P10; Zones 7-8 require P15; Zones 9-10 require P20; Zone 11 (The Expanse) requires P25; Zones 12-14 require P50; Zones 15-17 require P75; Zones 18-20 require P100; Zones 21-23 require P150; Zones 24-26 require P200; Zones 27-30 require P300; Zones 31-34 require P2,000; Zones 35-38 require P5,000; Zones 39-42 require P15,000; Zones 43-46 require P30,000; Zones 47-50 require P50,000. The P25 of Zone 11 SHALL NOT hold back a hero that completes Zone 10 (see "Zone 10 Completion And The Expanse Cycle").

#### Scenario: Zone 3 prestige boundary

- **WHEN** the player has defeated Zone 2's final boss
- **THEN** Zone 3 cannot be unlocked at P4 but can be unlocked at exactly P5

#### Scenario: Endgame band prestige minimums

- **WHEN** evaluating the highest bands
- **THEN** a Fracture zone in Zones 27-30 requires P300 and a Loom zone in Zones 47-50 requires P50,000, on top of their other gates (one of which has a known gap, see "Loom Zones Triple-Gated By Patterns, Ascension, And Prestige")

### Requirement: Zone 10 Stormbreaker Weapon Gate

The system SHALL block defeat of the Zone 10 (Storm Citadel) final boss unless the player has forged the Stormbreaker (tracked by the Stormbreaker achievement). Without Stormbreaker the hero's attacks on this boss do nothing (see the `combat` capability), so the fight ends with the hero's death or the boss's enrage. If damage reflection takes the boss to 0 HP, the hero SHALL get the XP for the kill, but the boss SHALL NOT count as defeated: the hero stays in the final subzone and needs 10 more kills before the boss appears again. The gate SHALL apply only to Zone 10's final subzone boss, not to Zone 10's earlier subzone bosses nor to any other zone's boss.

#### Scenario: Blocked without Stormbreaker

- **WHEN** the player fights the Zone 10 final boss without the Stormbreaker achievement
- **THEN** no attack of the hero does any damage
- **AND** the boss is not recorded as defeated, whichever way the fight ends, and Zone 11 stays closed

#### Scenario: Allowed with Stormbreaker

- **WHEN** the player fights the Zone 10 final boss and holds the Stormbreaker achievement
- **THEN** the weapon gate does not block the fight

#### Scenario: Gate does not affect other bosses

- **WHEN** the player fights a non-final Zone 10 subzone boss, or any boss in a zone other than Zone 10, without Stormbreaker
- **THEN** the weapon gate does not apply

### Requirement: Zone 10 Completion And The Expanse Cycle

The system SHALL, upon defeating the Zone 10 final boss (with Stormbreaker), unlock the Storm's End achievement, unlock Zone 11 (The Expanse), and move the player into Zone 11 at Subzone 1. This SHALL happen at any prestige rank. Defeating Zone 11's zone boss SHALL cycle back to Subzone 1 indefinitely while no Fracture zones are unlocked; once the first Fracture region is open (Fracture cap above 11) and Zone 12 is unlocked, defeating Zone 11's boss SHALL instead advance to Zone 12. The first cycle at P15 or higher also reveals the Deep (see the `deep` capability).

#### Scenario: Storm's End on Zone 10 completion

- **WHEN** the player defeats the Zone 10 final boss with Stormbreaker
- **THEN** the Storm's End achievement unlocks, Zone 11 unlocks, and the player is moved to Zone 11, Subzone 1

#### Scenario: Zone 11 opens below P25

- **WHEN** a hero that has fallen to P3 by spending ranks on the Stormbreaker defeats the Zone 10 final boss
- **THEN** the hero moves to Zone 11, Subzone 1

#### Scenario: Expanse cycles when no Fracture is open

- **WHEN** the player defeats the Zone 11 boss and the Fracture zone cap is 11 or lower
- **THEN** the player returns to Zone 11, Subzone 1 (Expanse cycle)

#### Scenario: Expanse advances to Zone 12 when Fracture is open

- **WHEN** the player defeats the Zone 11 boss, the Fracture zone cap is above 11, and Zone 12 is unlocked
- **THEN** the player advances into Zone 12 at Subzone 1

### Requirement: Fracture Zones Unlocked By Deep Layers

The system SHALL unlock Fracture zones 12-30 region by region as Deep Layer breakthroughs raise the Fracture zone cap, with each zone also honoring its prestige requirement: Deep Layer 3 opens Zones 12-14 (P50); Layer 7 opens Zones 15-17 (P75); Layer 12 opens Zones 18-20 (P100); Layer 18 opens Zones 21-23 (P150); Layer 25 opens Zones 24-26 (P200); Layer 30 opens Zones 27-30 (P300). The cap is the last zone of the newest open region, and 11 before the first one opens. It belongs to the account, so every hero shares it and a prestige does not lower it. Defeating the boss of the current Fracture cap zone SHALL cycle it back to Subzone 1, while non-cap Fracture zones advance forward. Zone 30 is the last Fracture zone: the hero moves on from there only once Zone 31 is unlocked, and cycles until then. Apart from these gates and their enemies, whose stats the `combat` capability gives, Fracture zones SHALL follow the same rules as every other zone.

#### Scenario: Red Fault opens at Deep Layer 3

- **WHEN** the Deep reaches a Layer 3 breakthrough and the player holds P50
- **THEN** Zones 12, 13, and 14 become unlocked and Zone 15 stays locked

#### Scenario: Full Fracture band at cap 30

- **WHEN** the Fracture cap is 30 and prestige is at least P300
- **THEN** every zone from 12 through 30 is unlocked and Zone 31 remains locked by this gate

#### Scenario: Prestige still gates within an opened cap

- **WHEN** the Fracture cap is 20 but the player holds only P50
- **THEN** Zones 12-14 unlock while Zones 15 and above stay locked until P75 and beyond are reached

#### Scenario: Cap zone cycles instead of advancing

- **WHEN** the player defeats the zone boss of the current Fracture cap zone and no Loom zone beyond it is unlocked
- **THEN** the zone returns to Subzone 1 (Fracture cycle) rather than advancing

### Requirement: Loom Zones Triple-Gated By Patterns, Ascension, And Prestige

The system SHALL unlock Loom zones 31-50 only when all three gates (completed Woven Patterns, Ascension tier, and prestige rank) are satisfied, per chapter: Zones 31-34 require 4 patterns, no Ascension requirement, and P2,000; Zones 35-38 require 8 patterns, Ascension VII, and P5,000; Zones 39-42 require 16 patterns, Ascension VIII, and P15,000; Zones 43-46 require 22 patterns, Ascension IX, and P30,000; Zones 47-50 require 28 patterns, Ascension X, and P50,000. The Loom cap is the last zone whose pattern count is met. Defeating the boss of the current Loom cap zone SHALL cycle it back to Subzone 1. Zone 50 is the last zone and always cycles; the first time its boss falls, the game records the signal that leads to Act 2 (see the `vessel-act2` capability).

Known gap: the Ascension gate does not hold today for a hero who walks from one chapter into the next. Defeating the zone boss of Zone 34, 38, 42, or 46 moves the hero on when the patterns and the prestige rank are enough, whatever the Ascension tier.

#### Scenario: First Loom chapter unlocks

- **WHEN** the player has completed 4 Woven Patterns and holds P2,000 (no Ascension requirement)
- **THEN** Zones 31-34 unlock and Zone 35 stays locked

#### Scenario: Ascension gate blocks the second chapter

- **WHEN** the player has 28 patterns and P50,000 but only Ascension VI
- **THEN** Zones 31-34 unlock but Zone 35 remains locked until Ascension VII is reached

#### Scenario: Prestige gate within the pattern cap

- **WHEN** the pattern count would allow up to Zone 50 but prestige is only P2,000
- **THEN** only Zones 31-34 unlock and Zone 35 and beyond stay locked

#### Scenario: Loom cap zone cycles

- **WHEN** the player defeats the zone boss of the current Loom cap zone
- **THEN** the zone returns to Subzone 1 (Loom-zone cycle)

### Requirement: Prestige Reset Of Progression

The system SHALL, on prestige reset, return the player to Zone 1, Subzone 1, clear all defeated bosses and kill tracking, clear death-retreat memory, and recompute the unlocked set to include every zone with ID at most 30 whose prestige requirement is met by the new rank. Loom zones (31+) SHALL NOT be unlocked by the reset itself and are re-synced afterward against their pattern, Ascension, and prestige gates. An unlocked zone is one the hero may enter once it gets there: the hero still starts at Zone 1 and SHALL defeat every boss on the way again, and a Fracture zone in the unlocked set still needs its Deep Layer.

#### Scenario: Reset returns to the start and keeps prestige-eligible zones

- **WHEN** the player prestiges to a rank of P5
- **THEN** the current location is Zone 1, Subzone 1 with an empty defeated-boss set
- **AND** Zones 1-4 are unlocked (P0 and P5 zones) while Zone 5 (P10) is not

#### Scenario: Zone 1 always survives reset

- **WHEN** a prestige reset occurs at any rank
- **THEN** Zone 1 is unlocked and is the current zone

### Requirement: Frontier Death-Loop Backoff

The system SHALL, when a zone-boss defeat would otherwise advance the player into a zone that recently caused a death-loop retreat, instead cycle the current zone back to Subzone 1 and consume one cooldown cycle, up to a capped number of cycles (maximum 8) that grows with repeated retreats. A death-loop retreat is a retreat caused by death: one death to a boss, or the third death in a row to an ordinary enemy (see the `combat` capability). Stalemates and boss enrages SHALL NOT count. The number of cooldown cycles SHALL equal the number of death-loop retreats in a row from the same zone, and a retreat from another zone SHALL start the count again at 1. The backoff SHALL be cleared when the player defeats any boss in the recorded retreat zone or on prestige reset, and SHALL only affect the specific zone that was retreated from. It is not saved, so loading the hero again also clears it.

Known gap: the backoff has no effect between Zones 10 and 11 today. A hero who keeps dying in Zone 11 goes straight back into it each time it completes Zone 10.

#### Scenario: Backoff cycles instead of advancing into a killer zone

- **WHEN** the player has recorded death-loop retreats from the next zone and then defeats the current zone's boss
- **THEN** the current zone cycles to Subzone 1 and one cooldown cycle is consumed rather than advancing forward

#### Scenario: Second retreat in a row costs two cycles

- **WHEN** a hero retreats from Zone 6 to Zone 5 for the second time in a row, without having defeated a boss in Zone 6
- **THEN** the next two times it completes Zone 5 it starts Zone 5 again, and the third time it enters Zone 6

#### Scenario: Backoff clears once the zone is survived

- **WHEN** the player defeats a boss in the zone previously retreated from
- **THEN** the death-retreat memory is cleared and normal advancement resumes

#### Scenario: Backoff is scoped to the retreated zone

- **WHEN** a retreat was recorded for a distant zone unrelated to the current frontier
- **THEN** advancing from the current zone into its normal next zone is unaffected
