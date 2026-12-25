# Act 1: The Ascent — Design Dossier

> Last refreshed: 2026-12-24 @ 7dacfb8 | Sources: the Act 1 specs in
> `openspec/specs/`, checked against the code on the same day; the per-module
> `AGENTS.md` files; `docs/decisions.md`; and simulator runs (the progression
> check, three plans played for 100 hours, and twelve more 100-hour runs that
> recorded every change of equipment)

> This dossier covers Act 1: the climb through 50 zones and every system that
> hangs off it. The specs in `openspec/specs/` say what each system does, one
> by one. This is the view across them, from the player's side: how they feel
> as one arc, where they hold each other up, and where they don't. The story
> across acts is in [`world-and-narrative.md`](world-and-narrative.md). The
> sections below describe the game as it is now, and
> [Refresh History](#refresh-history) says what changed.

## The Player's Experience

A new hero starts at Level 1 in Zone 1, the Meadow, and the game begins
without being asked. The hero fights whatever comes, earns XP with every kill,
and puts on better equipment as it drops. Ten kills bring the boss of the
subzone, and beating the boss opens the next one. Nothing durable can be lost.
A hero who dies to an ordinary enemy tries again, and after three deaths in a
row steps back. A hero who dies to a boss steps back at once. The first hour is
pure ascent: levels, equipment, bigger numbers, new places.

**Prestige** is the first big idea. It resets level, attributes, equipment and
zones, and in return the hero gets a Prestige Rank. Ranks raise XP and add
damage, defense, HP and critical chance. They are also money: the Haven, the
Soulforge, the Stormbreaker and Ascension are all paid for in ranks, and a hero
who spends them is weaker until they are earned back. Every later choice in the
act comes down to this question: keep the strength, or buy something with it?

Zone 10 ends in a wall. Its last boss takes no damage at all until the player
has forged the **Stormbreaker**, and that quest leads sideways into two other
systems. The hero has to reach the top fishing rank, meet the Storm Leviathan
ten times, and then land it. The Haven has to be built up to its last room, the
Storm Forge, and that room needs both branches of the Haven finished. It is the
longest quest of the act.

Behind Zone 10 lies **the Expanse**, a zone that starts over each time it is
finished. Beating its last boss at Prestige Rank 15 or higher opens **the
Deep**, and the game changes shape. The Deep sends mercenaries on missions that
take hours of real time, whether the game is open or not. From here on,
several frontiers move at once, and each one opens another:

- Breakthroughs in the Deep open Ascension, the Power Cores, and, together with
  Prestige Rank, the Fracture zones.
- At Layer 30 a three-day mission, the Gateway Expedition, opens **the Loom**,
  a network of machines that weaves patterns.
- Finished patterns open the higher Ascension levels and, together with
  Ascension and Prestige Rank, the Loom zones.
- When all 28 patterns are done, the Loom turns its output into Prestige Ranks.

Around the climb there is always something else. Dungeons and fishing spots
interrupt the fighting by themselves. Fourteen challenge minigames wait in a
menu for a player who wants to use skill. Spare items turn into Stormglass,
which buys a jump forward in time, permanent bonuses, or another challenge.
Achievements and titles count across all heroes, and the Time Vault takes a
snapshot at every milestone, so a hero can always go back.

The act ends in Zone 50. Beating it brings a signal from a dying branch of the
world tree, and with it the way into Act 2: 250,000 Prestige Ranks, burned in a
single action. That act is built, but switched off for now.

## Design Intent

The headings in quotes are entries in `docs/decisions.md`.

- **Active play is worth two to three times as much as waiting** ("Playing
  actively beats waiting by two to three times"). Progress may slow down but
  never stops, and every prestige should feel like a jump in power. The entry
  sets a pace for the first milestones, which the Balance Evidence below
  measures against.
- **Prestige has diminishing returns** ("Prestige multiplies XP with
  diminishing returns"). Exponential formulas made late cycles shorter than
  early ones. The chosen curve keeps each cycle a real climb, so the loop of
  wall, reset and power holds at every stage.
- **The first run is hard on purpose** ("The first run is hard on purpose").
  The struggle in Zone 1 teaches that prestige is the way forward.
- **A prestige takes the equipment** ("Prestige takes the hero's equipment").
  Each cycle is a real new start, and keeping a few items is a perk that the
  Haven's Vault has to earn.
- **Zones are hard, not adaptive** ("Enemy strength depends on the zone, never
  on the hero"). Enemies used to grow with the hero, and then nothing the hero
  did gave real power. Now a zone is hard for a hero who comes early and easy
  for one who comes back strong.
- **Ten zones first, then fifty** ("Ten zones first, then fifty"). The first
  ten make a complete story. The later ones exist to give the Deep, Ascension
  and the Loom something to open.
- **Stormbreaker is a quest, not a drop** ("Stormbreaker is forged, not
  found"). A player can plan for a goal and can do nothing about a random drop.
- **The Soulforge improves the slot** ("The Soulforge improves the slot, not
  the item"). Improving an item that the next prestige takes away would feel
  like a punishment.
- **Missions run on real time** ("Missions run on real time, and being away
  costs nothing extra"). Hours and days give the Deep a rhythm of its own, and
  nobody is punished for leaving.
- **The Loom grows beside combat** ("The Loom grows beside combat, not instead
  of it"). It gives back Prestige Ranks and zones, and the player moves from
  fighting to building at their own speed.
- **Challenges wait** ("Challenges wait in a menu"). They need attention and
  their prizes are large, so none ever starts by itself.

The motifs that [`world-and-narrative.md`](world-and-narrative.md) names
(rebirth, the Storm, the endless) began as Act 1's own vocabulary.

## Mechanics & Constants

### Time
The game moves in small fixed steps, ten a second, and most systems count
those steps. Four follow the real clock instead: the Deep, the Power Cores, the
Loom, and the Act 2 voyage. That split decides what happens while the player is
away:

- Closed, the hero earns XP at a quarter of the normal rate, for at most seven
  days. No items, no zones, no discoveries.
- Closed, the Deep, the Power Cores and the Loom go on, the Loom for at most
  seven days.
- **Chrono Surge**, bought with Stormglass, plays hours of the game in seconds.
  It moves Deep missions along as well, but not the Loom or the Power Cores.

### Combat
The hero and the enemy trade hits on their own timers. A hit grows in a fixed
order: equipment and Haven percentages, then a flat bonus from prestige, then
the Ascension multiplier. The enemy's defense comes off after that, and a hit
never does less than 1 damage.

What happens after a defeat depends on the place:

- To an ordinary enemy: the same fight again. The third death in a row, or 30
  seconds without a winner, sends the hero back to the last safe zone.
- To a boss: straight back to the last safe zone. A boss that is not beaten in
  60 seconds enrages and ends the fight.
- In a dungeon: the hero leaves it and loses nothing else.

The last safe zone is the highest zone in which the hero has beaten any boss.
That is often the zone the hero is already in, which matters below.

**Frontier Backoff** repairs a problem that this rule makes. A hero who dies in
a new zone goes back, beats the old zone's boss again, and walks straight into
the same death. After a retreat caused by a death, the game keeps the hero in
the safe zone for a while, longer each time.

**Power Level** is the one number that sums up a hero: the square root of
damage per second times effective HP. It rewards balance. It is not the power
of an item, which only compares items with each other.

### XP and levels
- Nearly all XP comes from kills. Fish, a dungeon's boss, and challenges won
  before Stormglass is found add a little.
- Each level costs more than the one before.
- A level gives three attribute points at random. The highest value they can
  reach rises with Prestige Rank, so reaching the limit is a nudge to prestige.

### Prestige
- Each rank asks for a higher level than the last, without an end.
- What stays: the Haven, the Soulforge, achievements, fishing rank, Ascension,
  Stormglass and Storm Sigils, the Deep, the Loom and the Power Cores.
- Ranks also come from challenges, Power Cores and the finished Loom. In the
  late game these bring far more than prestige itself.
- The rank names stop at 20. Every rank after that is called "Eternal",
  although the last zones ask for 50,000.

### Zones
Fifty zones in four parts, each with its own kind of gate:

- **Zones 1–10**: Prestige Rank opens them two at a time, and the Stormbreaker
  guards the last boss.
- **Zone 11, the Expanse**: starts over each time it is finished, and is where
  a hero waits for the next gate.
- **Fracture zones, 12–30**: six regions. Each needs a Layer of the Deep and a
  Prestige Rank.
- **Loom zones, 31–50**: five chapters. Each needs finished patterns and a
  Prestige Rank, and from the second chapter on an Ascension level.

The Fracture is the steeper climb. Its enemies grow 1.6 times stronger with
every zone, against 1.25 times in the Loom zones.

### Items
- An item's level follows the zone it came from. Its rarity and its tier
  (T0–T9) are separate rolls, so a common item can have the best tier.
- Ordinary enemies drop up to Epic. Legendary items come from bosses, from
  Treasure rooms, and from Legendary fish.
- There is no inventory. A better item goes on by itself, and every other item
  is gone, or becomes Stormglass.
- "Better" means a higher power number without making the hero weaker. Power
  counts every kind of bonus alike, so an upgrade must also keep the hero's
  damage times HP at least as high.

### Soulforge
- Improves the seven equipment slots from +0 to +10, for Prestige Ranks.
- The first four levels always succeed. After that the odds fall, and a failure
  costs levels.
- **Soul Tithe** pays more for a sure success from +5 on.

### Ascension
- Ten permanent levels that multiply damage, defense and HP.
- The first six double the hero each time and need Layers of the Deep. The last
  four grow by half and need finished Woven Patterns.
- This is where power from the Deep hands over to power from the Loom.

### The Deep
- A company of mercenaries goes down numbered Layers. Each Layer falls to one
  **Breakthrough**, and smaller missions earn **Warband Marks** and knowledge of
  the Layer on the way.
- Marks pay for missions, recruits, guild ranks and buildings. They stay in the
  Deep, so it runs an economy of its own.
- It is the only system that can take something for good: a mercenary can be
  lost on a mission that goes wrong, even in part.
- Breakthroughs on six Layers open a region of the Fracture and a Power Core
  each.
- Everything in the Deep survives prestige.

### The Loom
- **Extractors** make raw materials, and **Shuttles** combine them into finer
  ones.
- A **Woven Pattern** is finished by keeping the right output up for long
  enough. There are 28, plus the **Eternal Weave**, which is never finished so
  that the network keeps a purpose.
- Once all 28 are done, output turns into Prestige Ranks by a formula that
  multiplies itself: the more the Loom makes, the more each unit is worth.

### Power Cores
- Six cores under the Deep, each paying whole Prestige Ranks at its own pace:
  48 a day with all of them.
- A new core pays nothing until its first cycle is over.

### The Haven
- A home base for the whole account, with 14 rooms in two branches, one for
  combat and one for comfort. Each room improves another system.
- It is paid for in Prestige Ranks, so it competes with everything else that
  costs ranks.
- Its last room, the Storm Forge, makes the Stormbreaker.

### Stormglass
Spare items turn into Stormglass, which belongs to one hero and survives
prestige. It buys four things:

- **Invoke Challenge**: a challenge now, out of three to choose from.
- **Chrono Surge**: hours of play in seconds.
- **Storm Lure**: better odds of meeting the Storm Leviathan. It is not a
  guarantee, and it is no longer sold after the tenth encounter.
- **Storm Sigils**: permanent bonuses in up to five slots. Five of the twelve
  kinds are on sale each day, the same five for everybody.

### Fishing
- Fishing spots appear by chance after a kill, and the hero fishes until the
  session is over.
- Forty ranks. The last ten need the top level of the Haven's Fishing Dock.
- At rank 40, Legendary catches can bring the Storm Leviathan. It has to be met
  ten times before it can be caught. The odds of a meeting go up and down on
  purpose, so that the hunt feels like a story and not like a countdown.

### Dungeons
- A dungeon opens by chance after a kill. The hero explores it alone, finds the
  key on the elite, and leaves the boss for last.
- Treasure rooms can hold Legendary items.

### Challenges, achievements, Time Vault
- Fourteen minigames, each in four difficulties. Quick ones turn up more often
  than long ones, and giving up always takes two presses of Esc.
- Achievements and titles belong to the account. A player picks one title to
  show.
- The Time Vault keeps every snapshot in a git repository and can sync with one
  on GitHub, which is private unless the player makes it public.

### God Items
Three artifacts from Norse myth, each with one strong passive. No player can
get one: the way to forge them was designed and is on hold (#235).

### How each system is found

| System | Found by | From |
|---|---|---|
| Dungeons, fishing | a chance on every ordinary kill | the start |
| Challenges | a small chance at every moment | Prestige Rank 1 |
| The Haven | the same, growing with the rank | Prestige Rank 10 |
| The Soulforge | the same, growing with the rank | Prestige Rank 15 |
| Stormglass | the first item that is not worn | Prestige Rank 15 |
| The Deep | beating the last boss of the Expanse | Prestige Rank 15 |
| The Loom | the Gateway Expedition | Layer 30 of the Deep |

## Interrelations

```
 Combat ──► XP ──► level ──► PRESTIGE ──► Prestige Rank ──► stronger hero ──► Combat
    │                                        ▲   │
    ├─► items ──► equipment                  │   └─ spent on ─► Haven, Soulforge,
    │      └─ spare ones ─► Stormglass       │                  Stormbreaker, Ascension
    ├─► dungeons                             │
    └─► fishing ─► Storm Leviathan ─┐        ├── challenges
                                    ▼        ├── Power Cores ◄─┐
             Haven ─► Storm Forge ─► Stormbreaker              │
                                    │        └── the Loom,     │
                                    ▼            once finished │
                             Zone 10 ─► the Expanse            │
                                          │                    │
                                          ▼                    │
                                       THE DEEP ─ Layers ──────┤
                                          │                    ├─► Ascension I–VI
                          Layer 30: the Gateway                └─► Fracture zones 12–30
                                          │                        (and Prestige Rank)
                                          ▼
                                       THE LOOM ─ patterns ─┬─► Ascension VII–X
                                                            └─► Loom zones 31–50
                                                                (and Ascension, Prestige Rank)

 Zone 50 + 28 patterns + Ascension X + 250,000 Prestige Ranks ─► the Vessel (Act 2)
```

- **Prestige Rank is the hub.** Almost every system earns it, spends it or asks
  for it, and it is the hero's strength at the same time. No other part of the
  game has as many connections.
- **Stormbreaker is the best braid.** It is the one place where three separate
  systems (fishing, the Haven and prestige) have to meet for a single goal.
- **The Deep and the Loom are a relay.** The Deep opens Ascension and zones up
  to a point, hands over at the Gateway, and the Loom opens the rest.
- **The Deep keeps to itself.** Its mercenaries and Warband Marks help nothing
  outside. What leaves it are Layers. In the other direction, only a Chrono
  Surge reaches in.
- **Stormglass is the player's say in timing.** It is made from things that
  would be thrown away, and most of what it buys decides when something happens.
- **God Items are a dead end for now.** They work in combat, but nothing in
  the game leads to them.
- **Out to Act 2**: the launch of the Vessel is the only way out. What happens
  after it is in `openspec/specs/vessel-act2/spec.md`.

## Balance Evidence

Measured on 2026-12-24 at 7dacfb8. Two runs with the same seed were alike but
not equal, so read these as sizes, not as exact values.

### The progression check

It passes. Its limits are loose on purpose, about half of what a normal run
reaches.

| Check | Limits | Measured |
|---|---|---|
| New hero, 2 hours, 5 seeds | Zone 2 within 45 min, Level 20 within 1 h, 300 kills, 15 bosses, 50 items, at most 40 deaths | Zone 2 after 11–22 min, Level 20 after 19–21 min, 697–748 kills, 41–53 bosses, 163–187 items, 19–24 deaths (counted later the same day, see below) |
| Prestige loop, 6 hours, 3 seeds | 3 prestiges, 15 ranks earned, 6 Haven rooms built or upgraded | 14–15 prestiges, 27–31 ranks, 15 rooms built or upgraded |
| Endgame, 30 hours from rank 200, 2 seeds | Layer 25, 4 patterns, Ascension I, Zone 13, Level 100 | Layer 30, 6 patterns, Ascension II, Zone 17, Level 1,154–1,162 |

The simulator used to miss every death that makes the hero retreat. It counts
them now, and the limit went from 20 to 40 deaths for that reason. The table of a
hundred hours below is older, so its deaths leave them out.

In the last two checks a plan plays for the player and hands out challenge wins,
Layers and patterns. They show that the systems open each other, not how long a
player needs for them.

### Pace of the first milestones

| Milestone | Goal | Measured |
|---|---|---|
| First prestige | 30–60 min | Possible after about 5 min (Level 10). A casual player who prestiges when progress stops does it after 40–48 min |
| Haven, Stormbreaker | 8–12 hours, 2–4 weeks | Not measured: the simulator starts with the Haven, and nobody has timed the quest |

### A hundred hours from rank 300, seed 1

| Plan | Level | Rank at the end | Layer | Patterns | Ascension | Highest zone | Kills | Deaths |
|---|---|---|---|---|---|---|---|---|
| Casual | 449 | 114 | 12 | 6 of 28 | II | 17 | 64,825 | 79 |
| Optimal | 157 | 30 | 25 | 8 of 28 | IV | 19 | 81,120 | 45 |
| Speedrun | 2,602 | 298 | 30 | 10 of 28 | IV | 26 | 106,926 | 18,600 |

- **Spending costs zones.** The optimal plan spent 574 ranks and ended at rank
  30, which is too low to enter the zones its Layers had opened. The speedrun
  plan spent as much, but earned it back with twice as many challenge wins.
- **Nobody reaches the Loom zones.** All three had the patterns for the first
  chapter, but it also asks for rank 2,000. That fits its place as a goal for
  the very end.
- **Prestige fades out up here.** The three plans prestiged only 3 to 11 times
  in 100 hours. At rank 298 the next prestige asks for Level 4,420.

### Equipment that makes a hero weaker

Twelve speedrun runs of 100 hours recorded every change of equipment:

| | |
|---|---|
| Items put on in place of another one | 4,744 |
| Lowered the damage of a hit | 36% |
| Halved it or worse | 5% |
| Worst single change | one fifteenth of the damage before |

In eight of these runs kills were counted by the hour. Three heroes won no
fight at all in the last 5, 17 and 18 hours. A fourth won fewer than a tenth of
the usual number for 11 hours. They had reached Zones 25 and 26, lost most of
their damage to "better" items, and then died in the first subzone again and
again. Stepping back didn't help, because the last safe zone was the zone they
were already in. That broke the rule that progress never stops. See Open
Questions.

## Fun Assessment

Scored on 2026-12-24 against the seven heuristics that every dossier uses. No
score has changed since the last time.

| # | Heuristic | Score | Evidence |
|---|---|---|---|
| 1 | Visible next goal | 4/5 | The next boss, the next zone and what it asks for, the next level, the next Layer and the next pattern are all on screen as numbers. One point off, because most systems are found by an unseen roll: a player can't tell that the Haven is close, or that there is one. |
| 2 | Wall → reset → power | 5/5 | The whole prestige curve is built for this loop, and it holds: 14–15 prestiges in the first 6 hours of a planned run, with the first one well placed for a casual player. It thins out at high ranks, where challenges and Power Cores take over. The heroes that got stuck were a bug, not a wall, and it is fixed. |
| 3 | Discovery cadence | 5/5 | Eight systems are found in their own ways, at different ranks, and each plays differently. No other part of the game opens so much. |
| 4 | Cross-system braiding | 5/5 | The strongest in the game. Prestige Rank connects nearly everything, and Stormbreaker, the Gateway and the gates of the late zones make systems open each other on purpose. |
| 5 | Decision density | 2/5 | Idle by design. The hero fights, retreats, explores, fishes and changes equipment without a question. The real decisions are what to spend ranks on, what to send into the Deep, how to wire the Loom, and the minigames. |
| 6 | Anticipation instruments | 2/5 | There are countdowns (missions, Power Cores, patterns) but little that builds up to a moment. The hunt for the Storm Leviathan, in ten steps, comes closest. Act 2 was designed to be strong here instead. |
| 7 | Stakes and texture | 2/5 | A death costs nearly nothing, and a prestige is the player's choice. Only the Deep can take something for good, a mercenary. The world is rich in names and pictures, but they carry no consequences. |

Low scores on 5 to 7 are deliberate. Act 1 is about power: growth without end,
engines and loot. Act 2 was designed as its opposite, a bounded journey with
people, choices and losses.

## Open Questions & Decision History

Questions for the whole game are in
[`docs/open-questions.md`](../open-questions.md), and bugs are the "Known gap"
paragraphs in the specs. The ones here come from looking across Act 1.

1. **Automatic equipping could stop progress.** Decided on 2026-12-24: an
   upgrade that makes the hero weaker is refused. See
   [`docs/decisions.md`](../decisions.md). The numbers under "Equipment that
   makes a hero weaker" are from before that change.
2. **Is the first prestige too early?** Level 10 takes about five minutes, and
   the game shows at once that a prestige is possible. The goal was half an hour
   or more. A player who waits until progress stops still lands in the goal, but
   nothing says to wait.
3. ~~**The time limit on a fight that nobody wins was in no spec.**~~
   **Resolved (2026-12-24)**: `combat` has it under "End a stalemate".
4. ~~**Two docs called the Storm Lure a guarantee.**~~ **Resolved (#834)**: it
   raises the odds, and all docs say so.
5. ~~**The four newest minigames have no recorded reason for how often they
   turn up.**~~ **Resolved (2026-12-24)**: `docs/decisions.md` has the rule
   ("Quick games turn up more often"), and the four sit in the middle of the list.
6. ~~**God Items had a lower power number than good drops.**~~ **Resolved
   (#618)**: they now score above every possible drop.
7. **Rank names stop at 20.** Still open, and now in
   [`docs/open-questions.md`](../open-questions.md).

## Refresh History

- **2026-12-24 @ 7dacfb8**: rewritten in plainer words after all Act 1 specs
  were checked against the code. New balance numbers, including the finding
  about equipment that makes a hero weaker. Corrected: a Prestige Rank is spent
  and can fall, the Gateway opens the Loom, Legendary items have three sources,
  and heroes around rank 300 prestige rarely (an earlier table showed the final
  rank as a number of prestiges). Named what earlier versions
  only described: Chrono Surge, Invoke Challenge, Soul Tithe, the Eternal Weave.
- **2026-07-20**: checked in a docs audit. The commit it was refreshed at could
  not be found any more.
- **2026-07-08**: stale constants fixed in a docs audit.
- **2026-07-05**: first version (#678), then rewritten to lead with concepts
  instead of numbers (#679, #680).

## Sources

- Specs in `openspec/specs/`: `game-loop`, `combat`, `character-progression`,
  `zones`, `items`, `enhancement`, `ascension`, `deep`, `loom`, `power-cores`,
  `fishing`, `dungeon`, `haven`, `stormglass`, `challenges`, `achievements`,
  `god-items`, `time-vault`, `balance-verification`
- `src/*/AGENTS.md`, and `docs/decisions.md`
- `openspec/changes/archive/` for the designs behind the decisions
- Balance: `cargo run --release --bin simulator -- --check-progression`; the
  same program with `--ticks 3600000 --prestige 300 --stormbreaker` and each
  `--strategy`; and a copy of it that prints every change of equipment with the
  hero's damage before and after
