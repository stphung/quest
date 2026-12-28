# The Haven

## Purpose

The Haven is an account-wide base. Heroes spend Prestige Ranks (PR) to build and upgrade rooms along two branches. The rooms improve combat, XP, loot, fishing, offline progress and challenge discovery. The Vault preserves gear through prestige and the Storm Forge lets the account forge Stormbreaker.

## Requirements

### Requirement: Share the Haven across the account

The game SHALL save the Haven separately from individual characters. Discovery and room tiers SHALL survive prestige and changes of hero. After any hero discovers the Haven, all Act 1 heroes SHALL be able to use it and receive its bonuses at any Prestige Rank. A hero on the Voyage has no access to Act 1 screens (see [`vessel-act2`](../vessel-act2/spec.md)).

#### Scenario: Haven survives prestige

- **WHEN** a character prestiges (resetting level, zone, and equipment)
- **THEN** the Haven's discovered status and all built room tiers are retained unchanged

#### Scenario: Haven shared across characters

- **WHEN** the player switches to a different character on the same account
- **THEN** the same Haven (discovery status and room tiers) applies to that character

#### Scenario: New hero benefits at once

- **WHEN** the Haven has Armory at Tier 2 and the player creates a new hero at Prestige Rank 0
- **THEN** the new hero can open the Haven and gets the +10% combat damage from its first fight

### Requirement: Open the Haven during play

After discovery, H SHALL open the Haven during Act 1 play (see [`terminal-interface`](../terminal-interface/spec.md)). The start screen shows the number of rooms built and cannot open the Haven (see [`character-roster`](../character-roster/spec.md)). Combat, XP and drops SHALL continue behind the open Haven. Up and Down select a room. Esc or H closes the room list.

#### Scenario: Haven not discovered yet

- **WHEN** the player presses the Haven key before any hero has discovered the Haven
- **THEN** nothing opens

#### Scenario: Game runs behind the Haven

- **WHEN** the Haven is open for a minute during a fight
- **THEN** the hero has kept fighting for that minute

#### Scenario: Room count and bonus highlights

- **WHEN** the player opens the Haven at 80×30 with only the Hearthstone and Bedroom built
- **THEN** the summary counts both rooms and highlights the Hearthstone's offline XP bonus
- **AND** selecting the Bedroom shows its recovery bonus in the room details without changing the highlights

### Requirement: Discover the Haven

While the Haven is undiscovered, the game SHALL make an independent roll on each eligible tick at P10 or above. A uniform roll in [0, 1) below `0.000014 + (rank − 10) × 0.000007` SHALL discover the Haven. Discovery is impossible below P10. A dungeon, fishing session or challenge minigame blocks the roll. The game SHALL save discovery permanently.

#### Scenario: Below the prestige threshold

- **WHEN** the player is below Prestige Rank 10
- **THEN** the discovery chance is 0 and the Haven can never be discovered

#### Scenario: Discovery chance scales with rank

- **WHEN** the player is at Prestige Rank 10
- **THEN** the per-tick discovery chance is 0.000014
- **AND** at Prestige Rank 12 it is 0.000028, higher than at Rank 10

#### Scenario: Discovery becomes certain

- **WHEN** a hero at P500,000 gets an eligible roll
- **THEN** the threshold exceeds 1 and discovery is certain

#### Scenario: Discovery is suppressed during active content

- **WHEN** a dungeon, fishing session, or challenge minigame is active
- **THEN** no Haven discovery roll is attempted that tick

#### Scenario: Discovery persists

- **WHEN** the discovery roll succeeds on a given tick
- **THEN** the Haven is marked discovered and stays discovered across future ticks and sessions

### Requirement: Unlock rooms along two branches

The Haven SHALL have exactly 14 rooms. Hearthstone opens a combat branch starting at Armory and a quality-of-life branch starting at Bedroom. Each room SHALL unlock when every listed parent reaches at least Tier 1. The two capstones, War Room and Vault, each require both parents. Storm Forge requires both capstones.

#### Scenario: Check a room’s prerequisites

- **WHEN** the player selects a room
- **THEN** the game checks exactly the parents in that room’s row

| Room | Parents |
|------|---------|
| Hearthstone | None |
| Armory | Hearthstone |
| Training Yard | Armory |
| Trophy Hall | Armory |
| Watchtower | Training Yard |
| Alchemy Lab | Trophy Hall |
| War Room | Watchtower and Alchemy Lab |
| Bedroom | Hearthstone |
| Garden | Bedroom |
| Library | Bedroom |
| Fishing Dock | Garden |
| Workshop | Library |
| Vault | Fishing Dock and Workshop |
| Storm Forge | War Room and Vault |

#### Scenario: Root is always available

- **WHEN** a freshly discovered Haven has no rooms built
- **THEN** Hearthstone is unlocked and buildable, but its children (Armory, Bedroom) are locked

#### Scenario: Child requires parent at Tier 1

- **WHEN** Hearthstone is built to Tier 1
- **THEN** Armory and Bedroom become unlocked, while deeper rooms remain locked

#### Scenario: Capstone requires both parents

- **WHEN** only one of War Room's parents (Watchtower or Alchemy Lab) is built
- **THEN** War Room remains locked until both parents are built to at least Tier 1

#### Scenario: Storm Forge requires both capstones

- **WHEN** the player attempts to build Storm Forge
- **THEN** it is unlocked only after both War Room and Vault are built to at least Tier 1

### Requirement: Build or upgrade one tier

The hero in play SHALL pay for each build from the hero’s own Prestige Rank, even below P10. The cost lowers all bonuses tied to rank (see [`character-progression`](../character-progression/spec.md)). An affordable, unlocked room below its limit SHALL advance by one tier on purchase. Locked, maxed or unaffordable rooms SHALL cost nothing and stay unchanged. The limit is Tier 3 except for Fishing Dock (4) and Storm Forge (1).

#### Scenario: Successful build deducts cost and raises tier

- **WHEN** the player builds an unlocked, non-maxed room they can afford
- **THEN** the room's tier increases by 1 and its cost is subtracted from the prestige-rank balance

#### Scenario: Only the hero in play pays

- **WHEN** a hero at Prestige Rank 12 upgrades Armory from Tier 1 to Tier 2, which costs 3
- **THEN** that hero drops to Prestige Rank 9
- **AND** every other hero keeps its rank and gets the better bonus

#### Scenario: Insufficient prestige ranks

- **WHEN** the player attempts to build a room whose cost exceeds their prestige-rank balance
- **THEN** the build fails, the tier is unchanged, and no prestige ranks are spent

#### Scenario: Cannot build a locked or maxed room

- **WHEN** the player attempts to build a room that is locked or already at its maximum tier
- **THEN** the build fails and no prestige ranks are spent

### Requirement: Confirm and save a build

Enter SHALL ask for confirmation only if the selected room can be built or upgraded and paid for now. Enter again SHALL complete the purchase if still possible. Esc SHALL cancel it for free and H SHALL close the Haven. The game SHALL save a successful build or upgrade immediately with a Time Vault snapshot (see [`time-vault`](../time-vault/spec.md)).

#### Scenario: Cancel a build

- **WHEN** a hero with 3 PR selects Armory at Tier 1, presses Enter, then Esc
- **THEN** Armory remains at Tier 1 and the hero keeps all 3 PR

#### Scenario: Confirm a room purchase

- **WHEN** a hero with 1 PR selects an unbuilt Hearthstone and presses Enter twice
- **THEN** Hearthstone rises to Tier 1 and the hero has 0 PR
- **AND** the build is saved with a snapshot

### Requirement: Room costs by depth and tier

A room’s next tier SHALL cost the number of Prestige Ranks for its depth and target tier. Fishing Dock has a special fourth tier and Storm Forge has a single fixed price.

#### Scenario: Price the next tier

- **WHEN** the player selects a room below its maximum tier
- **THEN** the cost in PR comes from the room’s row and the target tier’s column

| Room group (depth) | Rooms | T1 | T2 | T3 | T4 |
|--------------------|-------|----|----|----|----|
| Root (0) | Hearthstone | 1 | 2 | 3 | — |
| Branch (1) | Armory, Bedroom | 1 | 3 | 5 | — |
| Mid-tree (2–3) | Training Yard, Trophy Hall, Watchtower, Alchemy Lab, Garden, Library, Workshop | 2 | 4 | 6 | — |
| Capstone (4) | War Room, Vault | 3 | 5 | 7 | — |
| Fishing Dock | Fishing Dock | 2 | 4 | 6 | 10 |
| Storm Forge | Storm Forge | 25 | — | — | — |

#### Scenario: Root and capstone costs differ

- **WHEN** building Hearthstone Tier 1 versus War Room Tier 1
- **THEN** Hearthstone Tier 1 costs 1 prestige rank and War Room Tier 1 costs 3 prestige ranks

#### Scenario: Fishing Dock fourth tier is special

- **WHEN** upgrading Fishing Dock to Tier 4
- **THEN** the cost is exactly 10 prestige ranks

#### Scenario: Storm Forge single-tier cost

- **WHEN** building Storm Forge
- **THEN** it costs exactly 25 prestige ranks and cannot be upgraded further

### Requirement: Room bonuses by tier

Every built room SHALL grant the bonus for its current tier. Tier 0 grants nothing. The amounts in each row are the full benefit at that tier.

#### Scenario: Read the current room bonus

- **WHEN** a room is built or upgraded
- **THEN** its benefit becomes the value for its new tier in this table

| Room | Bonus | T1 | T2 | T3 | T4 |
|------|-------|----|----|----|----|
| Hearthstone | Offline XP | +25% | +50% | +100% | — |
| Armory | Combat damage | +5% | +10% | +25% | — |
| Training Yard | XP from kills | +5% | +10% | +30% | — |
| Trophy Hall | Mob drop rate | +5% | +10% | +15% | — |
| Watchtower | Crit chance | +5% | +10% | +20% | — |
| Alchemy Lab | Speed of HP recovery after a kill | +25% | +50% | +100% | — |
| War Room | Double-strike chance | +10% | +20% | +35% | — |
| Bedroom | Duration of HP recovery after a kill | −15% | −30% | −50% | — |
| Garden | Fishing-timer reduction | −10% | −20% | −40% | — |
| Library | Challenge discovery rate | +20% | +30% | +50% | — |
| Fishing Dock | Double-fish chance and, at T4, a higher fishing rank cap | +25% | +50% | +100% | +100%, +10 rank |
| Workshop | Item rarity | +10% | +15% | +25% | — |
| Vault | Equipped items preserved on prestige | 1 | 3 | 5 | — |
| Storm Forge | Stormbreaker forging enabled | enabled | — | — | — |

#### Scenario: Bonus scales with tier

- **WHEN** Armory is at Tier 1, then Tier 2, then Tier 3
- **THEN** its combat damage bonus is +5%, then +10%, then +25%

#### Scenario: Unbuilt room grants nothing

- **WHEN** a room is at Tier 0 (unbuilt)
- **THEN** it contributes a bonus value of 0

#### Scenario: Fishing Dock fourth tier changes the bonus

- **WHEN** Fishing Dock reaches Tier 4
- **THEN** it grants +10 maximum fishing rank in addition to its Tier 3 double-fish chance, raising the fishing-rank cap from 30 to 40

### Requirement: Pass the current bonuses to each system

Each bonus type SHALL come from one room. The game SHALL compute bonuses from the current tiers and pass them explicitly to each consuming system. A consumer SHALL NOT read global Haven state to determine a bonus. A new or upgraded room SHALL take effect on the next game tick.

#### Scenario: Consumer receives the bonus as a parameter

- **WHEN** a consuming system (such as item drops, combat, XP, offline progression, or fishing) needs a Haven bonus
- **THEN** the relevant bonus value is passed to it as an explicit input and the consumer does not query Haven state itself

#### Scenario: Bonuses reflect current tiers

- **WHEN** a room is upgraded to a higher tier
- **THEN** the recomputed bonus set reflects the new tier's magnitude for that bonus type

### Requirement: Apply each room’s bonus

A room’s bonus SHALL apply only to the listed activities. The named capabilities define the calculations, including any Storm Sigils. Alchemy Lab and Bedroom shorten recovery after a kill, which still restores full HP. Trophy Hall and Workshop SHALL leave boss drops unchanged. The Vault and Storm Forge have separate rules below.

#### Scenario: Match an activity to its Haven bonuses

- **WHEN** the game calculates a benefit outside the Vault or Storm Forge
- **THEN** it uses the listed rooms for that activity and the named capability’s calculation

| Room | Where the bonus applies | Calculation in |
|------|-------------------------|----------------|
| Hearthstone | XP for offline time | [`game-loop`](../game-loop/spec.md) |
| Armory | The damage of the hero's attacks | [`combat`](../combat/spec.md) |
| Training Yard | XP from every kill, bosses included. Excludes fishing, challenges, dungeon completion bonuses and offline XP | [`character-progression`](../character-progression/spec.md) |
| Trophy Hall | The chance that an ordinary enemy drops an item, on top of the 25% that prestige gives | [`items`](../items/spec.md) |
| Watchtower | The critical-hit chance, in percentage points. What goes above 100% adds to critical damage | [`combat`](../combat/spec.md) |
| Alchemy Lab | The time HP recovery takes after a kill | [`combat`](../combat/spec.md) |
| War Room | The chance that an attack strikes twice | [`combat`](../combat/spec.md) |
| Bedroom | The time HP recovery takes after a kill | [`combat`](../combat/spec.md) |
| Garden | Waiting, reeling and all casts after the first in each session | [`fishing`](../fishing/spec.md) |
| Library | The chance to discover a challenge | [`challenges`](../challenges/spec.md) |
| Fishing Dock | The chance to catch two fish at once and, at Tier 4, the fishing-rank cap | [`fishing`](../fishing/spec.md) |
| Workshop | The rarity of items from mobs and from dungeon treasure rooms | [`items`](../items/spec.md) |

#### Scenario: Combat consumes damage/crit/double-strike

- **WHEN** Armory, Watchtower, and War Room are built
- **THEN** the player's combat damage, crit chance, and double-strike chance are increased by those rooms' bonuses

#### Scenario: Recovery is faster, not larger

- **WHEN** Alchemy Lab and Bedroom are built and the hero wins a fight
- **THEN** recovery takes less than the 2.5 seconds it takes without them
- **AND** the hero is at full HP when it ends, as without the two rooms

#### Scenario: Drop bonuses do not reach bosses

- **WHEN** Trophy Hall and Workshop are built
- **THEN** mob drops receive the drop-rate and item-rarity bonuses
- **AND** items from dungeon treasure rooms receive the item-rarity bonus
- **AND** boss drops use their fixed rates, unaffected by these Haven bonuses

#### Scenario: The first cast uses its full timer

- **WHEN** a hero with a Tier 3 Garden and no other fishing bonuses rolls a 10-tick first cast and a 10-tick later cast
- **THEN** the first cast takes 10 ticks and the later cast takes 6

### Requirement: Keep equipped items through prestige

The Vault SHALL let the player preserve up to 1, 3 or 5 equipped items at Tier 1, 2 or 3 respectively. On confirming prestige, the player SHALL choose which equipped items to keep within that limit. All unselected equipment is cleared. See [`character-progression`](../character-progression/spec.md) for how the choice works and how the game remembers it next time.

#### Scenario: Preserve up to the Vault limit

- **WHEN** the player prestiges with a Tier 1 Vault and selects one equipped item to keep
- **THEN** that item remains equipped after prestige while all other equipment is cleared

#### Scenario: Higher tiers preserve more

- **WHEN** the Vault is at Tier 3
- **THEN** up to 5 equipped items may be preserved through a prestige reset

### Requirement: Forge Stormbreaker once per account

Building Storm Forge requires both capstones and costs 25 PR. With it built, the account SHALL be able to forge Stormbreaker once, provided any hero has caught the Storm Leviathan and the current hero has at least 25 PR. Forging SHALL charge that hero another 25 PR and save immediately. The Zone 10 final boss requires Stormbreaker. Once forged, it lets every hero damage that boss, takes no equipment slot and survives prestige.

#### Scenario: Building Storm Forge

- **WHEN** both War Room and Vault are built and the player has at least 25 prestige ranks
- **THEN** Storm Forge can be built for 25 prestige ranks, enabling Stormbreaker forging

#### Scenario: Forging gated by Leviathan and prestige

- **WHEN** the player attempts to forge Stormbreaker
- **THEN** forging is allowed only if the Storm Leviathan has been caught and the player is at Prestige Rank 25 or higher
- **AND** an attempt without either one spends nothing and forges nothing

#### Scenario: Forging costs 25 more prestige ranks

- **WHEN** a hero at Prestige Rank 30 forges the Stormbreaker at a built Storm Forge, with the Storm Leviathan caught
- **THEN** the hero drops to Prestige Rank 5
- **AND** every hero on the account can now damage the Zone 10 final boss

#### Scenario: Another hero pays for the forge

- **WHEN** hero A caught the Storm Leviathan and hero B with 25 PR selects the built Storm Forge
- **THEN** Enter opens the forge confirmation and a second Enter spends hero B’s 25 PR
- **AND** both heroes can damage the final boss of Zone 10 and neither can forge Stormbreaker a second time
