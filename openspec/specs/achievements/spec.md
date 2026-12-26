# Achievements, titles and milestones

## Purpose

Track what the account earns across all its heroes, which milestones affect play, and how the player sees progress, scores, titles and unlocks in both acts.

[Counters](#requirement-count-kills-catches-dungeons-and-wins) · [On load](#requirement-catch-up-on-a-heros-milestones-at-load) · [Scoring](#requirement-score-achievements-across-both-acts) · [Gameplay effects](#requirement-achievements-that-change-the-game) · [Titles](#requirement-earn-and-select-a-title) · [Act II](#requirement-vessel-act-milestones)

## Requirements

### Requirement: Keep one record for all heroes

All heroes SHALL share one achievement record, separate from their saves. It holds unlocks, progress, account totals and records, the chosen title and the border style. Only the debug menu can change the default border (see [`diagnostics`](../diagnostics/spec.md)). Creating, switching or prestiging a hero SHALL preserve this record. If it is missing or unreadable, the game SHALL start with an empty record.

#### Scenario: Progress survives prestige and character switches

- **WHEN** a character prestiges or the player switches to a different character
- **THEN** previously unlocked achievements remain unlocked and the aggregate counters retain their accumulated values

#### Scenario: Missing or corrupt record loads fresh

- **WHEN** the achievement record file is absent or contains unreadable data
- **THEN** the system loads a default state with no unlocked achievements and all counters at zero

### Requirement: Unlock an achievement once

When the account first meets a condition, the game SHALL unlock the achievement permanently, record the time and the hero's name, and queue a notification. Meeting it again SHALL leave the original record intact and produce no further notification.

#### Scenario: First satisfaction unlocks

- **WHEN** an achievement's condition is met while it is still locked
- **THEN** it becomes unlocked, its unlock time and triggering character name are recorded, and it is queued for notification

#### Scenario: Repeat satisfaction is a no-op

- **WHEN** the condition for an already-unlocked achievement is met again
- **THEN** the achievement stays unlocked with its original timestamp and no new notification is generated

### Requirement: Count kills, catches, dungeons and wins

The game SHALL add all heroes' kills, bosses, catches, completed dungeons and challenge wins. Every boss counts as a kill. Bosses include subzone and zone bosses, dungeon Elites and dungeon bosses. Simulated kills for offline XP do not count. A double catch counts twice. Repeat wins count. Every tier at or below the total SHALL unlock, and each locked tier SHALL track the current and target counts.

#### Scenario: Account totals reach a threshold

- **WHEN** an account total reaches or passes one or more thresholds in its row
- **THEN** each corresponding achievement unlocks, including any lower tier still locked

| Series | Account totals |
|---|---|
| Slayer I–XV | 100 / 500 / 1,000 / 5,000 / 10,000 / 50,000 / 100,000 / 500,000 / 1,000,000 / 2,500,000 / 10,000,000 / 50,000,000 / 100,000,000 / 500,000,000 / 1,000,000,000 kills |
| Boss Hunter I–XV | 1 / 10 / 50 / 100 / 500 / 1,000 / 5,000 / 10,000 / 25,000 / 75,000 / 250,000 / 750,000 / 2,500,000 / 5,000,000 / 10,000,000 bosses |
| Fish caught | 1 / 100 / 1,000 / 10,000 / 100,000 / 500,000 / 1,000,000 / 5,000,000 / 10,000,000 / 50,000,000 / 100,000,000 |
| Dungeons completed | 1 / 10 / 50 / 100 / 1,000 / 5,000 / 10,000 / 25,000 / 100,000 / 500,000 / 1,000,000 |
| Grand Champion | 100 wins |

#### Scenario: Crossing the first kill threshold

- **WHEN** the account's cumulative kill count reaches 100
- **THEN** the first-tier kill achievement unlocks and higher tiers remain locked with progress tracked toward their thresholds

#### Scenario: Progress recorded before unlock

- **WHEN** a counter is below a tier's threshold
- **THEN** the system stores the counter as current progress against that threshold without unlocking the tier

#### Scenario: The Stormbreaker gate holds after a reflected kill

- **WHEN** reflected damage takes the last boss of Zone 10 to zero HP without the Stormbreaker
- **THEN** Slayer and Boss Hunter each gain one, but Zone 10 stays uncleared (see [`zones`](../zones/spec.md))

### Requirement: Track levels and fishing ranks per hero

The game SHALL unlock every level and fishing rank milestone a hero reaches and keep the account's highest values. Progress toward locked tiers SHALL follow the hero most recently loaded or advanced. It can fall when a weaker hero plays.

Known gap: Levels gained from offline XP, including after sleep, reach the achievement record only on another level-up or load. Prestiging first can lose the milestone.

#### Scenario: One hero passes several milestones

- **WHEN** a single hero reaches a level or fishing rank in the table
- **THEN** the account earns that tier and any lower tiers still locked

| Series | Milestones |
|---|---|
| Level | 10, 25, 50, 100, 150, 200, 250, 500, 750, 1,000, 1,500, 2,000, 3,000, 5,000, 7,500, 10,000, 20,000, 100,000 |
| Fishing rank | 10, 20, 30, 40 |

#### Scenario: A weaker hero takes over

- **WHEN** the account's highest level is 120 and the player loads a level 25 hero
- **THEN** the level 100 achievement stays unlocked and progress toward 150 shows 25 of 150

### Requirement: Count discoveries and first events

The first discovery of the Haven, Soulforge, Deep or Loom SHALL unlock its own achievement. The first catch of the Storm Leviathan, forging of the Stormbreaker, loss of a mercenary, successful Breakthrough and opening of the Gateway SHALL each unlock a separate achievement.

#### Scenario: Discovery unlocks on first occurrence

- **WHEN** the Loom of Worlds is discovered for the first time
- **THEN** the Loom discovery achievement unlocks

### Requirement: Count zone clears even when the hero stays

Each zone boss defeated SHALL count as a clear even when a gate or frontier backoff keeps the hero there. Zones 1–10 and 12–30 each grant an achievement. Zone 10 also grants Storm's End. Each clear of Zone 11 counts as an Expanse cycle, with Beyond Infinity on the first. Zones 31–50 grant no zone achievements.

#### Scenario: Zone clear unlocks its specific achievement

- **WHEN** the zone boss of a given zone (1–10 or fracture zone 12–30) falls
- **THEN** that zone's completion achievement unlocks and unrelated zone achievements stay locked

#### Scenario: Final boss of Zone 10 unlocks two achievements

- **WHEN** a hero beats the final boss of Zone 10 for the first time
- **THEN** the achievement for clearing Zone 10 and Storm's End both unlock

#### Scenario: A cycle leads into a Fracture zone

- **WHEN** the hero defeats the Zone 11 boss and advances to Zone 12
- **THEN** the Expanse cycle total still rises by one

### Requirement: Earn milestones in the Deep

Across all heroes the game SHALL track completed missions, highest guild rank and deepest layer cleared by Breakthrough. Every completed mission counts regardless of outcome. It SHALL unlock every milestone at or below those values, including Power Cores.

#### Scenario: The guild advances

- **WHEN** the account reaches a value below
- **THEN** it earns the corresponding milestone in that series

| Series | Thresholds |
|---|---|
| Completed missions | 1, 10, 25, 50, 100 |
| Guild rank | 2, 3, 4, 5 |
| Deep Layers | 5, 10, 15, 20, 25, 26 (the Void) |
| Power Cores I–VI | Layers 3, 7, 12, 18, 25, 30 |

#### Scenario: Power Core milestone tied to Deep depth

- **WHEN** a Breakthrough clears layer 7 of the Deep
- **THEN** the second Power Core milestone unlocks

### Requirement: Earn milestones through Ascension and the Loom

Each Ascension from I through X SHALL grant its own achievement. Completing 1, 4, 8, 16, 22 and 28 Woven Patterns SHALL grant one achievement each.

#### Scenario: Ascension level grants its milestone

- **WHEN** a character ascends to ascension level 3
- **THEN** the third Ascension milestone unlocks

#### Scenario: Two new pattern milestones

- **WHEN** the Loom goes from 3 to 8 completed Woven Patterns
- **THEN** the achievements for 4 and 8 both unlock

### Requirement: Earn milestones in the Haven and Soulforge

Haven building achievements SHALL require all rooms except the single-tier Storm Forge at Tier 1, 2 and 3 respectively. The Soulforge SHALL grant achievements for +1, +5, +6, +7, +8, +9 and +10 on any slot, +4 and +7 on all seven slots, and 100 attempts including failures.

#### Scenario: The Fishing Dock has another tier

- **WHEN** every room except the Storm Forge reaches at least Tier 3 and the Fishing Dock is at Tier 3
- **THEN** Haven Architect unlocks even with the Storm Forge unbuilt

#### Scenario: The hundredth attempt fails

- **WHEN** the account's hundredth enhancement attempt fails
- **THEN** Persistent Hammering unlocks

### Requirement: Earn one challenge achievement per difficulty

Each of the 14 minigames SHALL grant a separate achievement for each of the four difficulties. When the player closes a winning result (see [`challenges`](../challenges/spec.md)), only the difficulty played SHALL count for that game's achievements. Every win also counts toward Grand Champion.

#### Scenario: Win at Master leaves the lower tiers locked

- **WHEN** a player who has never won Gomoku wins it at Master
- **THEN** the Master achievement for Gomoku unlocks, and the three for the lower tiers stay locked

### Requirement: Use the highest Prestige Rank on the account

Prestige milestones and progress SHALL use the highest rank any hero has held. Spending ranks on Ascension, the Haven, enhancement or other purchases SHALL leave that record intact. Ranks earned through challenges, Power Cores and the Loom count alongside manual prestige. The thresholds are 1 (First Prestige), 5, 10, 15, 20, 25, 30, 40, 50, 70, 90, 100 (Eternal), 150, 200, 300, 500, 700, 1,000 and 10,000.

#### Scenario: Spending prestige does not revoke milestones

- **WHEN** a player reaches a high prestige rank, then spends prestige rank down below a previously earned milestone
- **THEN** the earned milestones stay unlocked and progress toward higher milestones reflects the highest rank ever reached

#### Scenario: Milestone unlocks at the account peak

- **WHEN** the account's highest prestige rank reaches 100
- **THEN** the Eternal prestige milestone unlocks

### Requirement: Catch up on a hero's milestones at load

Loading a hero SHALL check the saved level, Prestige Rank, fishing rank, fish count and all Ascensions reached. Account totals and records SHALL keep the greater of the stored and incoming values. A zone achievement requires every subzone boss of that zone in the hero's record since prestige. A recovered unlock SHALL carry the loaded hero's name and the time of loading.

#### Scenario: Loading a progressed character backfills milestones

- **WHEN** a character at level 120 and prestige 17 is loaded
- **THEN** all level milestones up to 100 and all prestige milestones up to rank 15 are unlocked, while higher, unreached milestones remain locked

#### Scenario: Sync never lowers a higher counter

- **WHEN** the account already records a higher fish count than the loaded character's save reports
- **THEN** the account counter is left unchanged and the corresponding high-count achievements remain unlocked

#### Scenario: Loading a completed Expanse

- **WHEN** the loaded hero has defeated every subzone boss of Zone 11
- **THEN** Beyond Infinity unlocks and the cycle count rises to at least one
- **AND** loading that save again adds no cycles or zone clears

### Requirement: Recover account milestones from other systems

On load the game SHALL check the discoveries and milestones of the Haven, Soulforge and Loom, plus Deep discovery, rank and depth, including the first Breakthrough and Power Cores. Saved totals alone SHALL NOT grant kills, bosses, dungeons, challenge wins or Deep missions. The first lost mercenary, Gateway, Storm Leviathan, Stormbreaker and Storm's End also need the event itself.

#### Scenario: Restoring Deep progress

- **WHEN** the saved Deep has reached Layer 7 by Breakthrough and the achievement record is missing
- **THEN** the first Breakthrough, Layer 5 and both eligible Power Core achievements unlock

#### Scenario: Restoring a Zone 10 clear

- **WHEN** a hero has beaten every subzone boss of Zone 10 but has no achievement record
- **THEN** the Zone 10 achievement unlocks and Storm's End still needs the boss to fall in play

### Requirement: Score achievements across both acts

The score SHALL start at zero and add each unlocked achievement's points once. The game SHALL report counts overall and by category, and the percentage unlocked. Its 254 achievements span twelve categories in Act I · The Ascent and Act II · The Crossing. With Act 2 off (see [`vessel-act2`](../vessel-act2/spec.md)), its 14 achievements stay in the totals. A fresh account can then earn at most 240 of 254 and 31,860 of 32,960 points.

#### Scenario: Count every achievement once

- **WHEN** the browser totals each act's categories
- **THEN** each category contributes the following number of achievements and available points

| Act | Category | What it holds | Achievements | Points |
|---|---|---|---|---|
| I | Combat | Kills and bosses | 30 | 4,760 |
| I | Level | Levels | 18 | 4,080 |
| I | Prestige | Prestige Ranks and Ascension | 29 | 6,765 |
| I | Progression | Zones, the Stormbreaker, and the Soulforge | 43 | 4,600 |
| I | Challenges | Minigames | 57 | 3,010 |
| I | Exploration | Fishing, dungeons, and the Haven | 31 | 3,935 |
| I | The Deep | The Deep and the Power Cores | 25 | 3,765 |
| I | Loom | The Loom | 7 | 945 |
| I | Stats | Totals of the account, no achievements | 0 | 0 |
| II | The Voyage | Travels of the Vessel | 6 | 325 |
| II | The Ferry | Souls delivered | 5 | 250 |
| II | The Era | End of the ferry era, and speed | 3 | 525 |
| | Total | | 254 | 32,960 |

#### Scenario: Score is the sum of unlocked points

- **WHEN** two achievements worth 5 and 25 points are unlocked and no others
- **THEN** the achievement score is 30

#### Scenario: Category counts reflect unlocks

- **WHEN** two Combat achievements are unlocked
- **THEN** the Combat category reports two unlocked out of its total, and categories with no unlocks report zero

### Requirement: Points of each achievement

Each achievement SHALL award the points in its series, in milestone order. The scale is 5, 10, 25, 50, 100, 250 and 500, with one exception of 15 for Vault Warden at Journeyman. Act II awards are listed under “Vessel act milestones”.

#### Scenario: Credit an Act I achievement

- **WHEN** the account earns an Act I achievement for the first time
- **THEN** its score rises by the corresponding amount in the table

| Achievements | Points |
|---|---|
| Slayer I–XV; Boss Hunter I–XV | 5, 5, 10, 10, 25, 25, 50, 50, 100, 100, 250, 250, 500, 500, 500 each |
| Levels 10 to 100,000 | 5, 5, 10, 10, 25, 25, 50, 100, 100, 250, 500, 250, 250, 500, 500, 500, 500, 500 |
| Prestige Ranks 1 to 10,000 | 5, 10, 25, 50, 50, 50, 50, 100, 100, 250, 250, 500, 250, 250, 500, 500, 500, 500, 500 |
| Ascension I–X | 25, 50, 50, 100, 100, 250, 250, 500, 500, 500 |
| Zones 1 to 10 | 5, 5, 10, 10, 25, 25, 50, 50, 100, 100 |
| The Stormbreaker; Storm's End; Beyond Infinity | 250; 250; 500 |
| Fracture zones 12 to 30 | 25, 25, 50, 50, 50, 100, 100, 100, 250, 25, 25, 50, 50, 50, 100, 100, 100, 100, 500 |
| Soulforge: discovery; +1, +5, +6, +7, +8, +9, +10 on a slot | 10; 10, 25, 50, 100, 100, 250, 500 |
| Soulforge: +4 on all slots; +7 on all slots; 100 attempts | 50; 250; 25 |
| A minigame at Novice, Apprentice, Journeyman, Master | 10, 25, 50, 100 |
| Chess and Go, at the same four tiers | 10, 25, 50, 250 |
| Vault Warden, at the same four tiers | 5, 10, 15, 25 |
| Grand Champion | 250 |
| Fish caught, 1 to 100,000,000 | 5, 5, 10, 25, 50, 100, 100, 100, 250, 500, 500 |
| Fishing ranks 10 to 40; Storm Leviathan | 10, 25, 50, 100; 250 |
| Dungeons, 1 to 1,000,000 | 5, 5, 10, 25, 25, 50, 50, 100, 250, 500, 500 |
| Haven: discovery; all rooms at Tier 1, 2, 3 | 10; 25, 50, 250 |
| The Deep: discovery; first breakthrough; first lost mercenary; Gateway | 10; 25; 10; 500 |
| Deep missions, 1 to 100 | 10, 25, 50, 100, 250 |
| Deep Layers 5 to 26 | 25, 50, 100, 250, 500, 500 |
| Guild ranks 2 to 5 | 25, 50, 100, 250 |
| Power Cores I–VI | 10, 25, 50, 100, 250, 500 |
| Loom: discovery; 1 to 28 Woven Patterns | 10; 10, 25, 50, 100, 250, 500 |

#### Scenario: First dungeon

- **WHEN** an account completes its first dungeon
- **THEN** the achievement for one dungeon unlocks and the score rises by 5

### Requirement: Achievements that change the game

Points and titles SHALL have no effect on play. Eight achievements SHALL directly enable benefits for every hero. Storm Leviathan allows forging the Stormbreaker (see [`haven`](../haven/spec.md)), which lets a hero beat the final boss of Zone 10. Power Cores I–VI each switch on one Power Core (see [`power-cores`](../power-cores/spec.md)). Storm's End also marks Zone 11 unlocked when account unlocks are applied at P25 or above, without moving the hero there (see [`zones`](../zones/spec.md)).

#### Scenario: One hero forges for all

- **WHEN** one hero forges the Stormbreaker
- **THEN** every hero of the account can beat the final boss of Zone 10

#### Scenario: Power Core starts with its achievement

- **WHEN** the achievement Power Core II unlocks
- **THEN** the second Power Core starts to fill and earns 3 Prestige Ranks per day

#### Scenario: A second hero with Storm's End

- **WHEN** another hero on the account prestiges to P25 after Storm's End unlocks
- **THEN** Zone 11 appears among the hero's unlocked zones and the hero still starts in Zone 1

### Requirement: Navigate acts and categories

A SHALL open the browser on the start screen or in the main view. A or Esc closes it. Tab switches acts. Left and Right cycle through categories within an act. On the start screen, `,` or `<` also goes left and `.` or `>` goes right. Up and Down move through the list. The act selector above the tabs SHALL show unlocked and total counts and points per act. When Act 2 is off and Act I is selected, the Act II label dims.

#### Scenario: Acts partition the categories

- **WHEN** the browser's act selector is toggled
- **THEN** only the selected act's category tabs are shown, every category belongs to exactly one act, and cycling wraps within the act

### Requirement: Browse every achievement

The browser SHALL show the score, maximum score and percentage of points earned. Every achievement SHALL be listed, with marks for unlocked and new entries, titles and Power Cores. The selected entry shows points and description. An unlocked entry shows when and by whom. A locked entry shows recorded progress if available. Woven Patterns, Soulforge attempts and Ferryman have no progress bars.

#### Scenario: Locked achievements are listed

- **WHEN** a player without any achievement opens the Combat category
- **THEN** all 30 achievements are listed as locked, with points and description for the selected entry

#### Scenario: New achievements are marked once

- **WHEN** the player opens the browser after two achievements have unlocked, closes it, and opens it again
- **THEN** both are marked as new the first time and not the second time

### Requirement: Show account totals on the Stats page

Stats SHALL show account totals and records in place of achievements. Up and Down SHALL scroll the page.

#### Scenario: Read records across all heroes

- **WHEN** the player opens Stats in Act I
- **THEN** the page shows these records and totals

| Section | Account records |
|---|---|
| Combat | Kills, bosses and whole kills per boss, or N/A before the first boss |
| Progression | Highest level, highest Prestige Rank and its tier, level and prestige achievement counts, completed Expanse cycles |
| Fishing | Fish caught, highest fishing rank and its tier |
| Dungeons & Challenges | Dungeons completed and minigame wins |
| Enhancement | Attempts, successes, failures, highest enhancement reached, current level of each slot |
| The Deep | Completed missions, deepest layer cleared, highest guild rank |
| Zones Cleared | Clears of Zones 1–10 |
| Challenges Mastered | Winning difficulties for each minigame and total wins |
| Achievements | Score and maximum, unlock count and percentage, unlocked and total counts for each Act I category with achievements |

#### Scenario: Two heroes, one total

- **WHEN** one hero of an account has killed 300 enemies and another 200
- **THEN** the Stats page shows 500 kills, whichever hero is in play

### Requirement: Earn and select a title

Each of 65 achievements SHALL grant a title. In the browser, T opens the earned titles, Up and Down move, Enter selects one, Backspace clears the choice and Esc returns without changing it. Every hero on the account SHALL display the chosen title after their name on the start screen and in the stats panel, as in “Hero, Everlasting”. Loading SHALL clear a title whose achievement is locked or no longer grants it.

#### Scenario: A title becomes available

- **WHEN** the account earns a listed achievement
- **THEN** the title in the same position in its row joins the choices for every hero

| Achievements | Titles |
|---|---|
| Levels 100, 250, 750, 1,500, 2,000, 5,000, 10,000, 20,000, 100,000 | Centurion, Legendary, Demigod, Transcendent, Ascendant, Worldshaper, Godmarch, Infinite, Unfathomable |
| Prestige Ranks 10, 25, 50, 100, 200, 500, 1,000, 10,000 | Silver-Forged, Diamond-Forged, Emerald-Forged, Everlasting, Aeonforged, Voidforged, Boundless, Omegaforged |
| Ascension I, III, VI, X | Ascended I, Ascended III, Ascended VI, Ascended X |
| Slayer V, X, XIII, XIV, XV | Battleborn, Destroyer, Harbinger, Reaper, Annihilator |
| Boss Hunter V, X, XIII, XIV, XV | Throneseeker, Dreadbane, Titan Breaker, Worldender, Godslayer |
| Storm's End, Beyond Infinity, Zone 30 | Stormborn, Voidwalker, Scar Mender |
| +4 on all slots, +7 on all slots, +8, +9, +10 | Tempered Soul, Radiant Soul, Emberforged, Flameforged, Soulforged |
| Grand Champion | Grand Champion |
| Master at Chess, Go, Morris, Gomoku, Minesweeper, Rune Deciphering, Skyward Gauntlet, Serpent's Path, Containment Breach, Sigil Surge, Sigil Matrix | Grandmaster, Sovereign, Millwright, Five-Stone Sage, Trapbreaker, Runeweaver, Skypiercer, Serpent Lord, Warden, Sigil Savant, Logician |
| 10,000,000; 50,000,000; and 100,000,000 fish | Leviathan's Rival, Poseidon's Hand, Lord of the Deep |
| Storm Leviathan, fishing rank 40 | Leviathan Slayer, Master Angler |
| 100,000; 500,000; and 1,000,000 dungeons | Labyrinth Lord, Abyss Walker, Undying Delver |
| All Haven rooms except the Storm Forge at Tier 3 | Architect |
| Guild rank 5, Deep Layer 26, 100 Deep missions, Gateway | Overlord, Voidtouched, Oathsworn, Unbinder |
| Every Star a Harbor (Act II) | Wayfarer |

#### Scenario: Unlocked achievement grants a selectable title

- **WHEN** an achievement that maps to a title is unlocked
- **THEN** that title becomes available for selection and, if chosen, appears after the character name

#### Scenario: Invalid selected title is cleared on load

- **WHEN** the account loads with a selected title whose achievement is not unlocked
- **THEN** the selected title is cleared and no title is displayed

### Requirement: Show achievement badges

The game SHALL show the highest earned badge in each series. The medium combat panel shows Slayer and Boss Hunter. The stats panel shows the Zones 1–11 badge beside the current subzone, the Prestige category badge in its prestige section and the chosen title's achievement icon in the header. Fishing shows the fishing rank badge with the rank. The Haven has its own badge.

#### Scenario: The chosen title comes from another hero

- **WHEN** a hero selects Godslayer and the player switches heroes
- **THEN** the next hero's stats header shows the title with the Boss Hunter XV icon

### Requirement: Batch unlock notifications during Act I

The first unlock SHALL start a 500 ms window. One pop-up groups the unlocks and waits for the window and any fishing session to finish (see [`game-loop`](../game-loop/spec.md)). A single unlock shows its name, description and points. Each unlock during ordinary play also gets a ticker entry. See [`terminal-interface`](../terminal-interface/spec.md) for queuing, joining and dismissal, and [`stormglass`](../stormglass/spec.md) for exceptions during Chrono Surge.

#### Scenario: Rapid unlocks batch into one modal

- **WHEN** several achievements unlock within 500 milliseconds of each other
- **THEN** they accumulate together and are presented as a single modal burst once the window elapses

#### Scenario: Fishing delays the pop-up

- **WHEN** an achievement unlocks in the middle of a fishing session
- **THEN** its entry appears in the ticker at once, and the pop-up appears after the session

### Requirement: Mark unseen achievements

The badge SHALL count unseen unlocks, including those earned during Chrono Surge. Opening the browser SHALL clear the badge and mark those achievements as new until the browser closes. The badge, new marks and Act I notification queues SHALL NOT persist to disk.

#### Scenario: Opening the browser clears the pending badge

- **WHEN** the player opens the achievement browser with unviewed unlocks pending
- **THEN** the pending-notification count is cleared

### Requirement: Announce achievements at sea

At sea the game SHALL queue one Voyage message per unlock, including achievements still waiting when the Vessel launched. Each message gives the achievement's name and description. The game SHALL save these messages with the Voyage and avoid duplicates on reload (see [`vessel-act2`](../vessel-act2/spec.md)). Landfall queues its messages immediately.

#### Scenario: An achievement waits at launch

- **WHEN** an Act I achievement is still waiting to be announced when the hero launches
- **THEN** the player receives it as a message of the Voyage

### Requirement: Vessel act milestones

All fourteen Vessel achievements SHALL be visible while Act 2 is off, and only gameplay with Act 2 on can earn them. The Voyage, The Ferry and The Era each contribute to the account. Collection sizes SHALL follow the charted waypoints, pilgrim ships, rumors, refit doors and crew berths in the game.

#### Scenario: Record an Act II achievement

- **WHEN** the hero first meets one of the conditions in the table
- **THEN** the account earns the corresponding achievement and points

| Category | Achievement | Condition | Points |
|---|---|---|---|
| The Voyage | The Burn | Launch the Vessel | 50 |
| The Voyage | The Roots of Light | First arrival at the Tree | 50 |
| The Voyage | Every Star a Harbor | Dock at all 38 waypoints across crossings, earning Wayfarer | 100 |
| The Voyage | Company on the Road | Hail all 5 pilgrim ships across crossings | 50 |
| The Voyage | Ear to the Water | Know all 8 rumors at once in a crossing | 50 |
| The Voyage | Three Doors Opened | Take a refit at all three shipyard doors in one crossing, spending none on hull mending | 25 |
| The Ferry | Ferryman I, II, III | Deliver 1,000 / 10,000 / 50,000 souls to a single colony over its lifetime | 25 / 50 / 100 |
| The Ferry | The Full Table | Make landfall with all seven berths filled | 50 |
| The Ferry | Heavy Lading | Deliver at least 2,500 souls in one crossing | 25 |
| The Era | The Last Crossing | Finish the ferry era | 250 |
| The Era | The Covenant Kept | Finish the era with no recorded crew loss on the account | 250 |
| The Era | The Swift Passage | Finish a crossing in 8 sea-days or fewer | 25 |

#### Scenario: The launch unlocks The Burn

- **WHEN** the player performs the all-or-nothing launch burn
- **THEN** The Burn unlocks once, account-wide

#### Scenario: Visible but unearnable while dark

- **WHEN** a fresh account's achievement browser lists Act II's subsections with the Act 2 kill-switch off
- **THEN** the Vessel achievements appear (locked), and no gameplay path can unlock them

### Requirement: Keep the ferry records across heroes

At each landfall the account SHALL keep the highest lifetime delivery total of any one colony for Ferryman. It SHALL add crew souls lost on that crossing to a separate lifetime total across all heroes. Only authored loss scenes can add losses. The Last Crossing SHALL include its own losses before checking The Covenant Kept.

#### Scenario: Souls tiers follow the lifetime counter

- **WHEN** a crossing's delivery raises a colony's lifetime deliveries across 1,000, 10,000, or 50,000
- **THEN** the corresponding Ferryman tier unlocks

#### Scenario: The covenant is judged at era end

- **WHEN** the Last Crossing completes
- **THEN** The Last Crossing unlocks, and The Covenant Kept unlocks only if no crew soul was ever lost on the account across all completed crossings

#### Scenario: Two separate colonies

- **WHEN** two heroes have each delivered 600 souls to their own colony and no other hero has sailed
- **THEN** the account's record is 600 and Ferryman I stays locked

### Requirement: Distinguish lifetime collections from crossing records

The account SHALL retain every waypoint docked at and pilgrim ship hailed across crossings. Rumors and refit doors SHALL count only within one crossing. At landfall the game SHALL check that crossing's delivery, duration and occupied berths. Heavy Lading and The Swift Passage SHALL use named thresholds whose reachability the ferry-era tests verify. The fastest Drive route takes exactly 8 sea-days.

#### Scenario: Waypoint and pilgrim unions accumulate across crossings

- **WHEN** the vessel docks at waypoints or hails pilgrim ships across several crossings whose per-crossing logs reset at each departure
- **THEN** the persisted unions retain every waypoint docked and ship hailed, and Every Star a Harbor / Company on the Road unlock when their unions cover all 38 waypoints / all 5 ships

#### Scenario: Single-crossing collections judge the live crossing

- **WHEN** a single crossing holds all 8 rumors at once, or has taken a refit at all three shipyard doors
- **THEN** Ear to the Water / Three Doors Opened unlock at that moment, and a later crossing's reset state does not revoke them

#### Scenario: Landfall records judge the delivery

- **WHEN** a crossing makes landfall carrying 2,500 or more souls, in 8 sea-days or fewer, or with all seven berths filled
- **THEN** Heavy Lading / The Swift Passage / The Full Table unlock respectively, each once
