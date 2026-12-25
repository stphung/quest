# Open questions

Questions nobody has decided yet, and gaps in the tests. When a question is decided, move the
answer to [`decisions.md`](decisions.md). When a gap is closed, delete its line.

Bugs we know about are not listed here. Where the game falls short of a spec, that spec has a
paragraph that starts with "Known gap". To list them all:

```bash
grep -rn "Known gap" openspec/specs
```

Last checked against the code on 2026-12-24.

## Questions about the game

- **Should automatic equipping look at damage?** It goes by power alone, and power counts every
  bonus alike. In twelve simulator runs of 100 hours, 36% of the upgrades lowered the damage of a
  hit, and 5% halved it or worse. Some heroes became so weak that they won no fight for the rest
  of the run.
- **What should drop bonuses do later on?** An ordinary enemy drops an item at most 25% of the
  time, and a hero reaches that limit at Prestige Rank 10. That is also the first rank at which
  the Haven can be found, so its Trophy Hall only helps a hero below rank 10, for example one who
  has spent ranks. The Drop Rate sigil has the same limit.
- **Should a Chrono Surge say what it found?** A surge shows no messages, and its summary lists
  only kills, levels, items and missions. A hero can find the Haven or open a Fracture region
  during one without a word.
- **Should prestige titles keep changing?** From rank 20 on, every rank is called "Eternal", and
  the endgame now reaches tens of thousands of ranks.
- **What should an achievement be worth?** Points don't always rise with difficulty. Level 1,500
  gives 500 points, but Levels 2,000 and 3,000 give 250. Zone 20 gives 250, but Zones 21 and 22
  give 25. Vault Warden on Journeyman gives 15, while every other minigame gives 50.

## Questions about the Deep

- **What is it for after Layer 30?** The Gateway there opens the Loom. The Breakthrough that
  follows opens the last Fracture Zones and the last Power Core. Layers go on without end, but
  nothing new waits in them.
- **Should the Abyss (Layers 19–25) play differently?** Today it plays like the
  Layers above it, except that its first Layer starts out mapped.
- **Is the start too slow?** A new guild has one mission slot until it breaks through Layer 3.
- **How far should mercenaries grow?** They gain a level on their 5th mission and on every second
  one after it, without an end. The help page describes a much slower climb that stops at level
  20.
- **Should a Layer be lost for building?** A Layer can only get buildings until the guild has
  cleared two more. What is missing then can never be built.

## Questions about Act 2, which is switched off

- **Should the ship keep its refits after a jump?** A jump forgets them today, along with the carved
  names of lost souls and the names on the chart. The first design said the ship stays the same, but
  the achievements were planned as if refits start over.
- **How long should the ferry era last?** The balance test aims at about three months, but its player
  stops buying halfway. One who keeps buying is done in 2.4 months, so correcting the test would make
  it fail.

## Finish or remove?

These parts are written, but nothing in the game uses them:

- check-in events, where the player makes a choice part-way through a mission of the Deep
- a free Supply Run each day, and a short first mission for a new guild called "First Orders"
- light and severe injuries (every injury is moderate)
- the rule that a deep Breakthrough needs a Medic (the screen says so, but nothing enforces it)
- travel back to an earlier zone
- the combat log (it is still written, but no screen has shown it since #213)

## Things players can't see

- What a Deep building costs is shown only when launching its construction mission, not next
  to what it does.
- Arcanists join the recruit pool at guild rank 2 and Saboteurs at rank 3. The game never
  says so.

## Gaps in the tests

- The balance check notices a slower or harder game, not an easier one.
- No combat test uses an Ascension multiplier above 1.
- Some level-up tests would pass even if the XP were never applied.
- No test covers the later Loom Zone limits: Ascension VIII to X, and prestige ranks 15,000,
  30,000 and 50,000.
- Many screens have no snapshot: Ascension, achievements, titles, the challenge menu,
  character select, the prestige and discovery dialogs, and in the Deep the roster,
  recruits, mission launch, results and help.
- Minigame snapshots show only a fresh game, never a win, a loss or giving up.
- A few achievement tests compare against the real clock and can fail if the computer stalls
  for half a second.
- The save files that tests load come from one version of the game only.
- Nothing runs the benchmarks automatically.
