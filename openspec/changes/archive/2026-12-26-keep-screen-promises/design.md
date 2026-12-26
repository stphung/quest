# Design: keep what the screens promise

## Change the game or the words?

Each finding got one of two fixes. If the game can keep the promise without upsetting the pace, the game changes, because players already paid for the bonus or planned around it. If it can't, the words change. "Upsetting the pace" was judged by the simulators, or by calculation where they can't see a change.

## Combat and items

### Crit above 100% becomes damage, but only from bonuses

Most heroes reach 100% crit from Dexterity and gear, so the Watchtower and the Sigil of Precision did little. Each point that the Watchtower, sigils and prestige put above 100% now adds 0.01 to the critical multiplier. They can add 75 points together (20, five sigils of 8, and 15), so a base multiplier of 2 rises to 2.75 at most.

**Turned down**: counting every point above 100%. That was built first, and the real game then showed a hero with "Crit 254% (×5.87)". Dexterity has no limit late in the game, so damage would have run away. Also turned down: only showing the total, which would leave a bought bonus useless.

### Drop bonuses go on top of the prestige limit

`min(15% + 1% × rank, 25%) × (1 + bonus)`. The limit is for prestige. Applying it to the total made the Trophy Hall useless from P10, which is when the Haven opens.

### Timers keep the rest of a tick

The hero's attack and recovery timers keep what is left over when they fire, up to one tick. Before, every interval was rounded up to 0.1 seconds, so 86% of Swiftness rolls did nothing. Enemies still round up, because nothing the player reads promises otherwise, and changing them would make every fight harder.

### Measured

| Change | Run | Kills | Items | XP and zones |
|---|---|---|---|---|
| Crit | P10–P15, 8–12 h, 60 seeds | +1.2% at most | +1.3% at most | no clear effect |
| Drops and timers | P10, 8 h, 60 seeds | +3.7% | +12.9% | no clear effect |
| Drops and timers | P15, 12 h, 60 seeds | +4.7% | +13.9% | no clear effect |

## The Loom

An Extractor upgrade can pause the last pattern, and Prestige Ranks with it. The time was paid later, but a game left open paid it at the first tiny rate after the pause: 38 PR for a 38-hour upgrade, against 11,405 PR with the game closed. Payment now waits until the measured rate is steady, about 20 seconds, and then pays the whole time at that rate. Reaching the Vessel's 250,000 PR takes 38 to 40 days for everybody, where it took 39 with the game closed and 47 with it open.

**Turned down**: paying nobody for paused time, which would add 9 days for players who close the game.

**Accepted**: a player with a low Loom can stop weaving, upgrade everything, and have up to 7 days paid at the higher rate. In a simulation at level 7 that gave 25,200 PR instead of 21,487 (+17%), before the cost of rebuilding the Shuttle. Closing the game already allowed this.

The screens show 327 PR/hr at the top, not 303, because ranks are paid at a whole number of seconds.

## The Deep

| Rule | Size | Why not more |
|---|---|---|
| A Scout or Saboteur saves time | 10%, once per squad | 15% for each brings Layer 30 up to 10 days forward |
| 150% of the recommended Power saves time | 10%, on missions that can fail | Safe runs would always have it |
| The recommended class adds Power | 10% | |
| Expertise adds Marks | 0.5% a point, best member only | The whole squad would give 34% more Marks |
| A Vanguard lowers harm | by a fifth | |
| A Medic turns a loss into an injury | | Medics still get no share of the 20% less harm, as before |

A mission's time is worked out at launch, so listed offers follow new Outposts. Opening the Gateway clears Layer 30, also in saves where it was open already.

The simulator now launches missions with the game's own code. All rules together, over 100 seeds with the game always open (Marks and losses after 54 days):

| Strategy | Layer 30, before | After | Marks | Mercenaries lost |
|---|---:|---:|---:|---|
| Balanced | day 60.2 | day 54.7 | +23% | 1.27 → 0.48 |
| Infrastructure | day 64.7 | day 57.4 | +24% | 1.00 → 0.46 |
| Rush | day 112.5 | day 101.9 | +30% | 1.28 → 0.38 |

The offers refill after every launch, so every strategy but `rush` now puts off a mission it launched on the same Layer in the last 6 hours. Otherwise it would repeat its favorite forever.

## Stormglass for fishing ranks

A rank above the hero's limit pays 1,000 Stormglass, about 7% more on an average Master win (calculated). **Turned down**: leaving the reward off the list at the limit, which makes some wins worth less than others.

## Only the words

| Screen | What keeping the promise would do |
|---|---|
| Go, "most territory wins" | Without White's 6 points, a player as strong as the computer wins 56%, not 20% |
| Skyward Gauntlet's gaps | A test player that wins 60–75% would win 0–24% |

The others either had correct rules and wrong words, or gain too little to be worth a change.

## Where the words live

Texts and numbers that explain a rule sit beside it as public functions, such as `combat::logic::crit_stats`, `deep::squad` and `deep::texts`. Screens only print them, so the two can't drift apart again. The Unreal version builds on the same crate and can call them too (quest-unreal#80).
