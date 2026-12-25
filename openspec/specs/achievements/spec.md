# Achievements, Titles & Milestones Specification

## Purpose

The achievement system tracks account-level milestones a player reaches while playing any character — combat kills, leveling, prestige, zone and fracture-zone clears, challenges, fishing, dungeons, enhancement, Haven, the Deep, Ascension, Power Cores, the Loom, and the Act 2 voyage. Each achievement is a permanent, once-only unlock earned when its condition is met. Unlocking achievements accumulates an achievement score and can grant selectable character titles displayed alongside the hero's name. This capability defines how achievements are unlocked, how progress and milestones are tracked, how scoring works, which achievements change the game, how titles are earned and shown, what the achievement browser shows, and how all of it persists across characters and prestige.

## Requirements

### Requirement: Account-Level Persistence Across Characters and Prestige

The system SHALL store all achievement state — unlocked achievements, progress, aggregate counters, the selected title, and the global UI border style — in a single account-level record that is separate from any per-character save. Aggregate counters (total kills, bosses, fish, dungeons, minigame wins, highest prestige rank, highest level, highest fishing rank, zones cleared, Expanse cycles, Deep missions, deepest Deep Layer, highest guild rank) SHALL accumulate across every character on the account, and unlocked achievements SHALL never be cleared by prestiging, switching characters, or creating a new character. If the account record is missing or cannot be parsed, the system SHALL start from a fresh empty state rather than failing. The record SHALL also hold the Act 2 totals: souls delivered, crew lost, waypoints docked at, and pilgrim ships hailed. Only the debug menu can change the border style (see `diagnostics`), so normal play always shows the default one.

#### Scenario: Progress survives prestige and character switches

- **WHEN** a character prestiges or the player switches to a different character
- **THEN** previously unlocked achievements remain unlocked and the aggregate counters retain their accumulated values

#### Scenario: Missing or corrupt record loads fresh

- **WHEN** the achievement record file is absent or contains unreadable data
- **THEN** the system loads a default state with no unlocked achievements and all counters at zero

### Requirement: Permanent One-Time Unlock Contract

The system SHALL treat each achievement as a binary latch: it transitions from locked to unlocked exactly once, the first time its condition is satisfied, and stays unlocked permanently thereafter. On the transition the system SHALL record the unlock timestamp and the name of the character that triggered it (today the name is missing for Storm's End and for Guild Ranks 2 to 5). Re-satisfying the same condition later SHALL have no effect and SHALL NOT produce a duplicate unlock or a repeat notification.

#### Scenario: First satisfaction unlocks

- **WHEN** an achievement's condition is met while it is still locked
- **THEN** it becomes unlocked, its unlock time and triggering character name are recorded, and it is queued for notification

#### Scenario: Repeat satisfaction is a no-op

- **WHEN** the condition for an already-unlocked achievement is met again
- **THEN** the achievement stays unlocked with its original timestamp and no new notification is generated

### Requirement: Cumulative-Counter Milestone Unlocks

The system SHALL unlock tiered achievement series by comparing running counters against ordered thresholds, unlocking every threshold at or below the current counter value. The kill series (Slayer I–XV) SHALL trigger at 100; 500; 1,000; 5,000; 10,000; 50,000; 100,000; 500,000; 1,000,000; 2,500,000; 10,000,000; 50,000,000; 100,000,000; 500,000,000; and 1,000,000,000 kills. The boss series (Boss Hunter I–XV) SHALL trigger at 1; 10; 50; 100; 500; 1,000; 5,000; 10,000; 25,000; 75,000; 250,000; 750,000; 2,500,000; 5,000,000; and 10,000,000 bosses. Level milestones SHALL trigger at levels 10, 25, 50, 100, 150, 200, 250, 500, 750, 1,000, 1,500, 2,000, 3,000, 5,000, 7,500, 10,000, 20,000, and 100,000. Fish-catch milestones SHALL trigger at 1; 100; 1,000; 10,000; 100,000; 500,000; 1,000,000; 5,000,000; 10,000,000; 50,000,000; and 100,000,000 fish. Dungeon-completion milestones SHALL trigger at 1; 10; 50; 100; 1,000; 5,000; 10,000; 25,000; 100,000; 500,000; and 1,000,000 dungeons. Fishing-rank milestones SHALL trigger at ranks 10, 20, 30, and 40, and the Grand Champion milestone at 100 total minigame wins. For any tier not yet unlocked, the system SHALL record current-versus-target progress toward its threshold.

Every kill by any hero SHALL count toward the kill series, bosses included. Subzone bosses, zone bosses, and the Elites and bosses of dungeons SHALL count toward the boss series. Every fish SHALL count, so a double catch counts as two. Every minigame win SHALL count toward Grand Champion, repeats included. A level or fishing-rank milestone SHALL unlock when a single hero reaches it. The progress shown toward it is that of the hero who was loaded or advanced last, so it can drop when a weaker hero is played.

Known gap: today the end of every fishing session adds one fish too many to the count, and the Storm Leviathan is not counted.

#### Scenario: Crossing the first kill threshold

- **WHEN** the account's cumulative kill count reaches 100
- **THEN** the first-tier kill achievement unlocks and higher tiers remain locked with progress tracked toward their thresholds

#### Scenario: Progress recorded before unlock

- **WHEN** a counter is below a tier's threshold
- **THEN** the system stores the counter as current progress against that threshold without unlocking the tier

### Requirement: Single-Event Discovery and Completion Unlocks

The system SHALL unlock certain achievements on a single discrete event rather than a cumulative count, including: catching the Storm Leviathan; forging the Stormbreaker; defeating the final boss of Zone 10 (Storm's End); completing individual zone clears for zones 1–10; completing fracture zones 12–30; completing a cycle of the Expanse (Beyond Infinity); discovering Haven, the Soulforge, the Deep, and the Loom; losing a mercenary for the first time; completing the first breakthrough; and opening the Gateway. Each such achievement SHALL unlock the first time its event fires and SHALL be independent of the others.

A zone SHALL count as cleared when its zone boss falls, whether the hero then moves on or stays. The final boss of Zone 10 SHALL unlock two achievements: the one for clearing Zone 10, and Storm's End. A cycle of the Expanse SHALL count as completed when the zone boss of Zone 11 falls. Zones 31 to 50 SHALL have no achievements of their own.

#### Scenario: Discovery unlocks on first occurrence

- **WHEN** the Loom of Worlds is discovered for the first time
- **THEN** the Loom discovery achievement unlocks

#### Scenario: Zone clear unlocks its specific achievement

- **WHEN** all subzones of a given zone (1–10 or fracture zone 12–30) are cleared
- **THEN** that zone's completion achievement unlocks and unrelated zone achievements stay locked

#### Scenario: Final boss of Zone 10 unlocks two achievements

- **WHEN** a hero beats the final boss of Zone 10 for the first time
- **THEN** the achievement for clearing Zone 10 and Storm's End both unlock

### Requirement: Cross-System Milestone Achievements

The system SHALL grant milestone achievements tied to endgame systems using their native progression values. Ascension milestones (I–X) SHALL unlock at ascension levels 1 through 10. Deep Layer milestones SHALL unlock when the deepest layer cleared by a Breakthrough is at least 5, 10, 15, 20, 25, and 26 (the Void). Deep mission milestones SHALL unlock at 1, 10, 25, 50, and 100 completed missions, whatever the outcome of the missions. Deep guild-rank milestones SHALL unlock at guild ranks 2, 3, 4, and 5. Power Core milestones (I–VI) SHALL unlock when the deepest layer cleared is at least 3, 7, 12, 18, 25, and 30. Loom pattern milestones SHALL unlock at 1, 4, 8, 16, 22, and 28 completed Woven Patterns. Enhancement milestones SHALL unlock at reaching +1, +5, +6, +7, +8, +9, and +10 on any equipment slot, at +4 on all seven slots, at +7 on all seven slots, and at 100 total enhancement attempts.

Haven milestones SHALL unlock when every room of the Haven has reached Tier 1, Tier 2, and Tier 3. The Storm Forge, which has a single tier, SHALL NOT count. Each of the 14 challenge minigames SHALL have four achievements, one for a win at each difficulty tier. A win SHALL unlock only the achievement of the tier that was played.

#### Scenario: Ascension level grants its milestone

- **WHEN** a character ascends to ascension level 3
- **THEN** the third Ascension milestone unlocks

#### Scenario: Power Core milestone tied to Deep depth

- **WHEN** a Breakthrough clears layer 7 of the Deep
- **THEN** the second Power Core milestone unlocks

#### Scenario: Win at Master leaves the lower tiers locked

- **WHEN** a player who has never won Gomoku wins it at Master
- **THEN** the Master achievement for Gomoku unlocks, and the three for the lower tiers stay locked

### Requirement: Prestige Milestones Use an Account High-Water Mark

The system SHALL evaluate prestige milestone achievements against the account's highest prestige rank ever reached, not the current spendable rank. Because prestige rank is also a currency that can be spent (on Ascension, Haven, enhancement, and other sinks), the current rank may drop below a milestone already earned; the system SHALL keep such milestones unlocked and SHALL NOT regress recorded progress toward higher milestones when the current rank falls. Prestige milestones SHALL trigger at ranks 1 (First Prestige), 5, 10, 15, 20, 25, 30, 40, 50, 70, 90, 100 (Eternal), 150, 200, 300, 500, 700, 1,000, and 10,000.

#### Scenario: Spending prestige does not revoke milestones

- **WHEN** a player reaches a high prestige rank, then spends prestige rank down below a previously earned milestone
- **THEN** the earned milestones stay unlocked and progress toward higher milestones reflects the highest rank ever reached

#### Scenario: Milestone unlocks at the account peak

- **WHEN** the account's highest prestige rank reaches 100
- **THEN** the Eternal prestige milestone unlocks

### Requirement: Retroactive Synchronization on Character Load

The system SHALL retroactively unlock all achievements whose milestones a loaded character has already passed, covering level, prestige, fishing rank, fish count, zone completions (derived from the subzone bosses the hero has defeated since its last prestige), ascension level, the discovery and the enhancement milestones of the Soulforge, Deep discovery/guild-rank/layer (which brings the first breakthrough and the Power Cores with it), Haven discovery and per-tier room completion, and Loom discovery and pattern completion. When reconciling counters, the system SHALL take the maximum of the stored value and the incoming value so a lower character-side count never decreases an already-higher account counter.

The other achievements SHALL unlock only while their event happens, so a load does not catch up on them: kills, bosses, dungeons, minigame wins, Deep missions, the first lost mercenary, the Gateway, the Storm Leviathan, the Stormbreaker, and Storm's End. An achievement caught up on load SHALL be recorded with the time of the load and the name of the loaded hero.

#### Scenario: Loading a progressed character backfills milestones

- **WHEN** a character at level 120 and prestige 17 is loaded
- **THEN** all level milestones up to 100 and all prestige milestones up to rank 15 are unlocked, while higher, unreached milestones remain locked

#### Scenario: Sync never lowers a higher counter

- **WHEN** the account already records a higher fish count than the loaded character's save reports
- **THEN** the account counter is left unchanged and the corresponding high-count achievements remain unlocked

### Requirement: Achievement Categories, Count, and Scoring

The system SHALL define 254 achievements, each assigned to one of twelve browsing categories grouped under two acts — Act I · The Ascent (Combat, Level, Prestige, Progression, Challenges, Exploration, The Deep, Loom, Stats) and Act II · The Crossing (The Voyage, The Ferry, The Era) — and one point value drawn from a tiered scale of 5, 10, 25, 50, 100, 250, and 500 points. One achievement is off that scale today: Vault Warden at Journeyman is worth 15. The achievement browser SHALL present an act selector above the category tabs, showing unlocked/total and the points for each act, with tab cycling scoped to the selected act and a single key toggling acts; while Act 2 is switched off (see `vessel-act2`) and Act I is selected, the Act II label SHALL be dimmed. The achievement score SHALL be computed as the sum of the point values of all currently unlocked achievements, and the system SHALL also expose the unlocked/total count overall and per category and an overall unlock percentage. The score SHALL rise only as new achievements unlock and SHALL equal zero when none are unlocked.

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

While Act 2 is off, no player can earn its 14 achievements, but they SHALL still count in the totals. The most a player can reach is then 240 of 254 achievements and 31,860 of 32,960 points.

Known gap: the act selector does not show the points today.

#### Scenario: Score is the sum of unlocked points

- **WHEN** two achievements worth 5 and 25 points are unlocked and no others
- **THEN** the achievement score is 30

#### Scenario: Category counts reflect unlocks

- **WHEN** two Combat achievements are unlocked
- **THEN** the Combat category reports two unlocked out of its total, and categories with no unlocks report zero

#### Scenario: Acts partition the categories

- **WHEN** the browser's act selector is toggled
- **THEN** only the selected act's category tabs are shown, every category belongs to exactly one act, and cycling wraps within the act

### Requirement: Points of each achievement

Each achievement SHALL be worth the points below, listed in the order of its milestones. "Vessel Act Milestones" gives the points of the Act 2 achievements.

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

Points and titles SHALL have no effect on play. Eight achievements SHALL do more, and they SHALL do it for every hero of the account:

- Storm Leviathan is needed to forge the Stormbreaker (see `haven`).
- The Stormbreaker lets a hero beat the final boss of Zone 10 (see `zones`).
- Power Core I to VI each switch on one Power Core (see `power-cores`).

#### Scenario: One hero forges for all

- **WHEN** one hero forges the Stormbreaker
- **THEN** every hero of the account can beat the final boss of Zone 10

#### Scenario: Power Core starts with its achievement

- **WHEN** the achievement Power Core II unlocks
- **THEN** the second Power Core starts to fill and earns 3 Prestige Ranks per day

### Requirement: Browse every achievement

The A key SHALL open the achievement browser, in play and on the start screen, and A or Esc SHALL close it. Tab SHALL switch between the acts, Left and Right SHALL change the category, and Up and Down SHALL move through the list. The browser SHALL show the account's score, the highest possible score, and the share reached in percent.

Every achievement SHALL be listed at all times, unlocked or not: none is secret. The list SHALL mark the ones that are unlocked, the ones that are new, and the ones that grant a title or a Power Core. For the selected achievement the browser SHALL show the points and the description. If it is unlocked, the browser SHALL also show when, and by which hero. If it is locked and has recorded progress, the browser SHALL show how far the account has come. Woven Patterns, Soulforge attempts, and Ferryman have no recorded progress.

#### Scenario: Locked achievements are listed

- **WHEN** a player without any achievement opens the Combat category
- **THEN** all 30 achievements are listed as locked, each with its points and its description

#### Scenario: New achievements are marked once

- **WHEN** the player opens the browser after two achievements have unlocked, closes it, and opens it again
- **THEN** both are marked as new the first time and not the second time

### Requirement: Show account totals on the Stats page

The Stats category SHALL hold no achievements. It SHALL show totals of the whole account instead:

- kills, bosses, and kills per boss
- the highest level, the highest Prestige Rank with its tier, and the completed cycles of the Expanse
- fish caught, the highest fishing rank with its tier, completed dungeons, and minigame wins
- attempts, successes, and failures at the Soulforge, the highest enhancement level reached, and the level of each slot
- completed Deep missions, the deepest layer cleared, and the guild rank
- which of zones 1 to 10 are cleared, and the tiers at which each minigame has been won
- the score, and the unlocked and total count of each Act I category

Known gap: loading a hero who has beaten the zone boss of the Expanse since its last prestige adds one more cycle to the count each time today.

#### Scenario: Two heroes, one total

- **WHEN** one hero of an account has killed 300 enemies and another 200
- **THEN** the Stats page shows 500 kills, whichever hero is in play

### Requirement: Titles Earned From Achievements

The system SHALL let a player earn a title from each of 65 achievements, where unlocking the achievement makes its title available. The player MAY select at most one active title, stored account-wide, which is displayed as a comma-separated suffix after the character's name (for example, "Hero, Everlasting") in the stats panel and on the start screen. Only titles from unlocked achievements SHALL be selectable, and on load the system SHALL clear the selected title if its achievement is not unlocked or no longer grants a title.

The T key in the achievement browser SHALL open the list of titles, which holds only the unlocked ones. Enter SHALL choose a title, and Backspace SHALL remove the chosen one. Every hero of the account SHALL show the chosen title.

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
| All rooms of the Haven at Tier 3 | Architect |
| Guild rank 5, Deep Layer 26, 100 Deep missions, Gateway | Overlord, Voidtouched, Oathsworn, Unbinder |
| Every Star a Harbor (Act II) | Wayfarer |

The game SHALL also show the icon of the best achievement of a series as a badge: Slayer and Boss Hunter on the combat panel of the medium layout, zones 1 to 11 beside the current subzone, the Prestige category on the prestige section of the stats panel, fishing ranks on the fishing panel, and the Haven on its own screen. The stats panel SHALL show the icon of the achievement behind the chosen title.

#### Scenario: Unlocked achievement grants a selectable title

- **WHEN** an achievement that maps to a title is unlocked
- **THEN** that title becomes available for selection and, if chosen, appears after the character name

#### Scenario: Invalid selected title is cleared on load

- **WHEN** the account loads with a selected title whose achievement is not unlocked
- **THEN** the selected title is cleared and no title is displayed

### Requirement: Batched Unlock Notifications

The system SHALL batch achievements unlocked in close succession into a single notification burst using a 500-millisecond accumulation window that begins at the first unlock in a batch; the batched set becomes ready to display as a modal only after the window elapses. The system SHALL additionally track unviewed unlocks as a pending-notification badge count that is cleared when the player opens the achievement browser, and SHALL surface each newly unlocked achievement once for event logging. Notification-tracking state SHALL be transient and SHALL NOT be persisted to disk.

The pop-up for one achievement SHALL show its name, description, and points. `terminal-interface` says how it waits for its turn, how several pop-ups are joined into one, and which keys close it. It SHALL also wait until a fishing session is over (see `game-loop`). Each unlock during play SHALL also add a line to the combat log and an entry to the ticker. During a Chrono Surge neither the line nor the pop-up appears (see `stormglass`), but the badge still counts.

#### Scenario: Rapid unlocks batch into one modal

- **WHEN** several achievements unlock within 500 milliseconds of each other
- **THEN** they accumulate together and are presented as a single modal burst once the window elapses

#### Scenario: Opening the browser clears the pending badge

- **WHEN** the player opens the achievement browser with unviewed unlocks pending
- **THEN** the pending-notification count is cleared

#### Scenario: Fishing delays the pop-up

- **WHEN** an achievement unlocks in the middle of a fishing session
- **THEN** its line appears in the combat log at once, and the pop-up appears after the session

### Requirement: Vessel Act Milestones

The system SHALL track fourteen account-level Vessel achievements in Act II's subsections:

- **The Voyage** — The Burn (launch the Vessel, 50 pts); The Roots of Light (first arrival at the Tree, 50 pts); Every Star a Harbor (dock at all 38 charted waypoints, cumulative across crossings via a persisted account-level waypoint union, 100 pts, grants the **Wayfarer** title); Company on the Road (hail all 5 pilgrim ships, cumulative across crossings via a persisted account-level hail union, 50 pts); Ear to the Water (know all 8 rumors at once within a single crossing, 50 pts); Three Doors Opened (take a refit at all three shipyard doors in one crossing — never spending a door on hull mending, 25 pts).
- **The Ferry** — Ferryman I/II/III (1,000 / 10,000 / 50,000 lifetime souls delivered to one colony, 25 / 50 / 100 pts); The Full Table (make landfall with all seven crew berths filled, 50 pts); Heavy Lading (deliver 2,500 or more souls in a single crossing, 25 pts).
- **The Era** — The Last Crossing (complete the ferry era, 250 pts); The Covenant Kept (complete the era with no crew soul ever lost, driven by a persisted lifetime lost-souls counter that only authored loss scenes can increment, 250 pts); The Swift Passage (complete a crossing in 8 sea-days or fewer — inclusive, the drive-heavy floor is exactly 8, 25 pts).

Collection completion targets SHALL derive from the authored content constants (waypoint, pilgrim, rumor, refit-door, and crew-berth counts) rather than duplicated literals, so authored growth widens the target instead of completing it early. The two tuned thresholds (2,500 souls; 8 sea-days) SHALL be named constants whose reachability inside the ferry-era balance envelope is pinned by the era-harness tests. These achievements SHALL remain visible in the browser and its counts even while Act 2 is dark-shipped — the kill-switch gates entry into the act, not the existence of its milestones (a deliberate teaser) — but SHALL be unearnable while dark, since every way to earn them lies behind the kill-switch.

#### Scenario: The launch unlocks The Burn

- **WHEN** the player performs the all-or-nothing launch burn
- **THEN** The Burn unlocks once, account-wide

#### Scenario: Souls tiers follow the lifetime counter

- **WHEN** a crossing's delivery raises lifetime souls delivered across 1,000, 10,000, or 50,000
- **THEN** the corresponding Ferryman tier unlocks

#### Scenario: The covenant is judged at era end

- **WHEN** the Last Crossing completes
- **THEN** The Last Crossing unlocks, and The Covenant Kept unlocks only if no crew soul was ever lost across the era

#### Scenario: Waypoint and pilgrim unions accumulate across crossings

- **WHEN** the vessel docks at waypoints or hails pilgrim ships across several crossings whose per-crossing logs reset at each departure
- **THEN** the persisted unions retain every waypoint docked and ship hailed, and Every Star a Harbor / Company on the Road unlock when their unions cover all 38 waypoints / all 5 ships

#### Scenario: Single-crossing collections judge the live crossing

- **WHEN** a single crossing holds all 8 rumors at once, or has taken a refit at all three shipyard doors
- **THEN** Ear to the Water / Three Doors Opened unlock at that moment, and a later crossing's reset state does not revoke them

#### Scenario: Landfall records judge the delivery

- **WHEN** a crossing makes landfall carrying 2,500 or more souls, in 8 sea-days or fewer, or with all seven berths filled
- **THEN** Heavy Lading / The Swift Passage / The Full Table unlock respectively, each once

#### Scenario: Visible but unearnable while dark

- **WHEN** the achievement browser lists Act II's subsections with the Act 2 kill-switch off
- **THEN** the Vessel achievements appear (locked), and no gameplay path can unlock them

