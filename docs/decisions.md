# Decisions

Why the game is the way it is. Each entry says what was decided, why, and what was turned
down. Current numbers live in the specs named under each heading. A number appears here only
when it explains the decision.

When a decision changes, rewrite its entry and say what changed. Don't add a second one.

## Pacing and progression

Specs: [`game-loop`](../openspec/specs/game-loop/spec.md),
[`character-progression`](../openspec/specs/character-progression/spec.md)

### Playing actively beats waiting by two to three times

Time away should count, but good choices (when to prestige, minigames, the Haven) should be
about two to three times as fast. Progress may slow down but never stops, and every prestige
should feel like a real jump in power. The pace to aim for:

| Milestone | Target | It should feel like |
|---|---|---|
| First prestige | 30–60 minutes | "I get it now" |
| Haven | 8–12 hours | "New system!" |
| Stormbreaker | 2–4 weeks | "Finally!" |

**Why**: these targets are the yardstick for every balance change. Some constants reach
through the whole economy: the tick length, XP per kill, the levels each zone and prestige
needs, and the top fishing rank. Run the simulator before changing those. Fish weights,
names and dungeon room types are safe to adjust.

**Turned down**: leaving the pace implied by the constants, since nobody could then say
whether a change helps.

### XP comes mostly from kills, at the keyboard or away

Nearly all XP comes from defeating enemies. Fish, the boss of a dungeon, and challenges won
before Stormglass is found add a little. Offline time is credited as simulated kills at a
quarter of the normal rate. A level costs `100 × level^1.5` XP.

**Why**: combat stays the engine of progress, and time away follows the same curve as play,
only slower. An exponent of 1.5 keeps early levels quick and high levels slow. It is the
strongest pacing lever in the game: 1.3 makes prestige cycles trivial, and 1.7 or more is a
grind.

**Turned down**: XP for time passed, which would have made fighting feel pointless.

### Prestige multiplies XP with diminishing returns

The multiplier is `1 + 0.5 × rank^0.7`.

| Formula | Rank 10 | Rank 20 | Rank 30 |
|---|---|---|---|
| `1.5^rank` | 57.7x | 3,325x | 191,751x |
| `1.2^rank` | 6.2x | 38.3x | 237x |
| `1 + 0.5 × rank^0.7` (chosen) | 3.5x | 5.1x | 6.4x |

**Why**: the first prestige is a clear step (+50%), and later ones still take real time. With
either exponential formula, late cycles become shorter than early ones.

### The first run is hard on purpose

Before the first prestige a hero gets no prestige bonuses in combat, so Zone 1 is a struggle.
After it, the same zone is clearly easier.

**Why**: the difficulty teaches that prestige is the way forward. In the first run
nobody is truly stuck, because level 10 is within reach even while losing often.

**Turned down**: making the first run easy, which would hide the main loop and take away the
reason to prestige.

### Prestige bonuses in combat are flat

Prestige adds flat damage, defense, HP and critical chance, worked out from the rank alone.
Flat damage goes in after the Haven's percentage and before the critical hit.

**Why**: when these were designed, enemies scaled with the hero's own stats, so any bonus
that raised those stats was cancelled out. Enemies no longer scale that way, but flat bonuses
have stayed: they give rank 1 a real edge without running away at high ranks. Adding them
before the critical hit makes critical hits better for prestiged heroes. The critical bonus
is capped (at 10% first, then 15%, because rank 20 already reached the first cap).

**Turned down**: percentages that multiply with the Haven's, which grow without limit.

### Attributes are random, under a cap that rises with prestige

Each level gives three points at random among the attributes below the cap, which is
`20 + 5 × rank`. Charisma raises the prestige multiplier, so all six attributes matter.

**Why**: heroes differ without the player making a choice at every level. Reaching the cap is
a gentle nudge to prestige.

**Turned down**: choosing points by hand, which is too fussy for an idle game, and a fixed
cap, which removes the nudge. Because attributes are random, nothing else in the game should
depend on how they are spread.

### Prestige takes the hero's equipment

All seven slots are cleared. The Haven's Vault can keep one, three or five items.

**Why**: a prestige should feel like a new start, and kept equipment would make the early
zones trivial. Keeping some is a perk to earn.

### A promise on the screen is kept (2026-12-26)

When a screen promises something the game doesn't do, the game changes, unless that would upset
the pace. Then the words change. Bonuses are never cut to match the old behavior. The first 29
cases are in #938 and the rest in #939.

**Why**: players pay for bonuses and plan around perks. The Trophy Hall did nothing from rank 10,
and a Scout's faster missions didn't exist.

**What it brought**: crit that bonuses put above 100% adds to critical damage, drop bonuses count
on top of the 25% that prestige gives, the Loom pays for paused time whether the game is open or
closed, and every class in the Deep has its perk. The numbers are in the change's
[design](../openspec/changes/archive/2026-12-26-keep-screen-promises/design.md).

**Turned down**: counting all crit above 100%. Dexterity has no limit, so damage would run away.

## Combat and zones

Specs: [`combat`](../openspec/specs/combat/spec.md),
[`zones`](../openspec/specs/zones/spec.md),
[`ascension`](../openspec/specs/ascension/spec.md)

### Enemy strength depends on the zone, never on the hero

Every zone has fixed enemy stats, and bosses multiply them. Dungeon enemies use the zone where
the dungeon was found. A hit always does at least 1 damage.

**Why**: enemies used to scale with the hero's HP. Levels, equipment and prestige then gave no
real power, and zone bosses were close to unbeatable (about 0.1% of attempts). With fixed
stats, a zone is hard when you arrive early and easy when you come back strong. The first
targets were to win about 95% of ordinary fights, 60–70% against subzone bosses, and 30–40%
against zone bosses.

**Turned down**: smaller multipliers on hero-based stats, which kept the same problem, and
percentage-based defense, since flat subtraction with a minimum fits the small numbers better.

### Fix balance with numbers first

The beta's five balance problems were all fixed by changing constants: tougher early zones, a
gentler climb from Zone 7 to 10, larger prestige bonuses and stronger dungeon enemies. The
zone changes went out before the prestige changes.

**Why**: the rules were right and the numbers were wrong. Changing one group at a time showed
what each change did.

### Losing to a boss costs all ten kills

A hero who loses to a boss goes back to the highest zone with a beaten boss, and needs all ten
kills again.

**Why**: this is where things ended up rather than what was planned. A softer version, with
five kills for a second try, was designed because zone bosses are meant to be lost often. It
was never built, and the full reset has stayed.

### A hero who keeps dying steps back

After three deaths in a row, or 30 seconds without beating an ordinary enemy, the hero returns
to a safer zone. If deaths caused the retreat, the game remembers that zone and keeps the hero
out for longer each time, up to eight boss defeats. Beating a boss there, or a prestige, clears
the memory.

**Why**: without the first rule a hero dies in place forever. With only the first rule, the
hero beats the safe zone's boss, moves forward and dies again, over and over (#576). Slow
fights are left out of the memory because the hero survives them, and holding the hero back
for those slowed leveling near the Loom Zones.

### Ten zones first, then fifty

The first design had 20 zones, each with a forged weapon as its gate. The game shipped with ten
zones and the endless Expanse, because 20 needed about ten times the enemies, art and weapons.
Zones 12–30 (the Fracture) came later, opened by the Deep, and Zones 31–50 later still, opened
by the Loom.

**Why**: ten zones make a complete story, with Stormbreaker as its end. The later zones exist
to give the Deep, Ascension and the Loom something to open: progress in one system always pays
off in another. In the Fracture enemies grow 1.6 times per zone, steep enough that a hero needs
Ascension to keep up. The hero moves on by itself and stays in the highest zone that is open.

**Turned down**: level caps, and eight zones opened by level. Letting the player travel back to
an earlier zone was planned and written, but no key was ever given to it.

### Stormbreaker is forged, not found

The weapon that opens the end of Zone 10 takes a catch (the Storm Leviathan), a building (the
Haven's Storm Forge) and Prestige Ranks.

**Why**: a random drop is a bad gate, because the player can do nothing about it. The quest
gives a goal to plan for and ties three systems together.

### Ascension is permanent and opened by the Deep

A hero buys Ascension with Prestige Ranks. It multiplies damage, defense and HP alike, and it
survives prestige. The first six levels each need a layer of the Deep. The next four need Woven
Patterns.

**Why**: the Fracture's climb needs a permanent answer, and tying it to the Deep means it has to
be earned. Power doubles for six levels and then grows by half, so the late game doesn't run
away. Multiplying all three stats keeps fights feeling the same instead of making one stat huge.

### One number for a hero's strength

Power is the square root of damage per second times effective HP.

**Why**: strength comes from so many places that players and developers both need one number to
compare. This one rewards balance: 1,000 damage with 1,000 HP beats 2,000 damage with 100 HP.

### Enemies are pixel art at a fixed size

The first design drew combat as a dungeon in first person. The enemy grew as the hero lost
ground and shrank as the hero won, and shaking and flashing could each be switched off. A
simple sprite with a combat log replaced it, and then pixel art with each zone's colors.

**Why**: a sprite is easier to read at a glance. The colors show which zone you are in, and a
crown marks a boss. No screen showed the log after #213, so it was removed in December 2026:
the ticker carries the news, and damage floats over the fighters.

## Items and Soulforge

Specs: [`items`](../openspec/specs/items/spec.md),
[`enhancement`](../openspec/specs/enhancement/spec.md),
[`god-items`](../openspec/specs/god-items/spec.md)

### Auto-equip goes by the power players see, unless it weakens the hero

A new item replaces the old one when its power number is higher and the hero's damage times HP
doesn't fall.

**Why**: the first version weighed items by the hero's own attributes, and sometimes put on the
item with the lower number. It looked like a bug, and since attributes are random there was
little to gain. Going by power alone had a worse problem: power counts every bonus alike, so an
upgrade could cost most of the damage. In simulator runs of 100 hours, 5 of 24 fast heroes then
won no fight for hours. With the check none did, and every way to play won more fights.

**Turned down**: equipping whatever makes the hero strongest, since the number would go down
again; giving damage and HP more weight in power, which changes every number and still lets an
upgrade weaken a hero; and sending a losing hero back further, which only treats the symptom.

### Power is what an item could be, times how well it rolled

Power comes from rarity, item level and tier, plus up to 25% for good rolls. Each roll is judged
against the best that item could have had. God items count as if they came from the last zone
(#618, replacing #272 and #332).

**Why**: adding up raw values mostly measured which bonuses an item had, so a tier 6 item could
beat a tier 9 one. With luck limited to 25%, a tier 9 item never scores below a tier 6 one. God
items are never replaced automatically, so their number should say they are the best.

**Turned down**: fixing the weights in the old sum, since tiers still swapped places, and
simulating each item on a sample hero, which would have to follow every change to combat.

### XP Gain bonuses add up

The XP Gain bonuses of all items are added together, then multiply the XP from kills and time
away once. Wisdom and Charisma from items count like the hero's own (#881).

**Why**: these bonuses did nothing at first. When they were made to work, each one
multiplied the last, as Damage % does. A hero has seven slots, and an item can hold the bonus more
than once, so the total ran away. A typical full Legendary set from Zone 50 gave 7.7 times the XP,
and one set in ten gave more than 28 times. In the simulator, an endgame hero reached level 300 in
about a quarter of the time.

**Turned down**: letting them multiply, for that reason.

### The Soulforge improves the slot, not the item

Improvements belong to a slot, stay through prestige, and count for every hero on the account.

**Why**: prestige takes the items, so improving an item would feel like a punishment. The first
four levels always succeed. After that the odds fall and a failure costs levels, so it moves
from a safe investment to a gamble, and gives late players somewhere to spend Prestige Ranks. It
uses the same currency as the Haven so that the two compete.

## Fishing, the Haven and Stormglass

Specs: [`fishing`](../openspec/specs/fishing/spec.md),
[`haven`](../openspec/specs/haven/spec.md),
[`stormglass`](../openspec/specs/stormglass/spec.md)

### Forty fishing ranks, with the last ten behind the Haven

The design had 30. The last ten need the top level of the Fishing Dock.

**Why**: the Storm Leviathan needs rank 40. That puts real fishing behind Stormbreaker and makes
the last Fishing Dock level worth building.

### What the Haven's rooms do changed on the way

| Room | Designed | Shipped | Why |
|---|---|---|---|
| War Room | Faster attacks | A chance to strike twice | More exciting, and leaves the timing alone |
| Fishing Dock | More fishing XP | A chance of two fish, and a higher top rank | Gives fishing more depth |
| Vault | 1, 2 or 3 items | 1, 3 or 5 items | A better reward for investing |
| Cost | Prestige Ranks and fishing ranks | Prestige Ranks only | Simpler |

### The Haven and the Soulforge are found on their own rolls

Each has its own chance on every tick, separate from challenges.

**Why**: with one shared roll, finding one would delay the others. The Soulforge starts at rank
15 so that players have a Haven first.

### Stormglass gives spare items a use

Items a hero doesn't wear turn into Stormglass. It buys a challenge, a jump forward in time
(Chrono Surge), permanent bonuses (Storm Sigils) and a lure for the Storm Leviathan.

**Why**: late players find many items they don't need, and Stormglass gives them a say in when
things happen. The lure stops being sold after ten encounters, because its job is to bring the
Leviathan and it did nothing after that (#834).

**Turned down**: a minimum bonus for every lure. By then each legendary fish already has a 25%
chance to land the Leviathan.

### Chrono Surge moves Deep missions by the same time

A second of surge takes a second off every mission. The surge doesn't finish missions itself:
the normal tick notices that their time is up.

**Why**: a surge should mean "time passed" for a mission too, and using the normal path keeps the
report screen and the loot. The Loom, the Power Cores and the Deep's other timers keep to the real
clock.

**Turned down**: a separate rate for missions, and finishing them inside the surge.

## Challenges

Spec: [`challenges`](../openspec/specs/challenges/spec.md)

### Challenges wait in a menu

A challenge never starts by itself, unlike fishing and dungeons. It waits in a list, the player
picks the difficulty, and an unfinished game is lost on quitting.

**Why**: these games need attention, and the prizes are large, so starting one by accident would
be hostile. Chess came first and set the pattern for the rest. Winning gives Prestige Ranks
without the reset, which makes finding one exciting.

**Turned down**: starting at once, prizes of XP or items (XP is paid only until Stormglass is
found), and saving games in progress.

### Quick games turn up more often

Short, familiar games have the highest chance, and long board games the lowest.

**Why**: most players have a few minutes. The first six games were weighted by how well known
they were. When the list grew to ten, length became the rule, and Rune Deciphering took first
place at about two minutes.

### Each board game gets the opponent that suits it

Chess, Nine Men's Morris and Gomoku look ahead move by move. Go plays out random games
(Monte Carlo tree search).

**Why**: Go has around 80 moves at each turn and no simple way to score a position, so looking
ahead doesn't work. Chess uses the `chess-engine` crate, which saves writing the rules for
castling, en passant and draws, and has no dependencies of its own.

### Containment Breach gives three lives

A hazard hitting a growing wall costs a life and the wall, but not the ground already won. When a
wall is finished, every area without a hazard is captured.

**Why**: losing everything to one unlucky bounce is frustrating, and three lives match Skyward
Gauntlet. Checking for hazards is simpler than working out who owns which area.

### Giving up works the same everywhere

The first Esc asks, the second gives up, and any other key goes back to the game. Rewards also
go through one shared piece of code.

**Why**: each game used to do this its own way. One pattern makes games easier to add and
harder to get wrong. The `add-challenge` skill has the full list of steps.

## Achievements and titles

Spec: [`achievements`](../openspec/specs/achievements/spec.md)

### Titles belong to the account, and the player picks one

Only some achievements give a title. It shows after the hero's name, but not in combat, where
the kill badge goes, and not in file names.

**Why**: achievements belong to the account, so titles do too. A short list keeps them special,
and players should decide what to show off.

**Turned down**: a title for every achievement, and showing the newest one automatically.

### "NEW" lasts until the list is closed

Achievements unlocked since the last visit are marked new once, and the mark is never saved.

**Why**: the game already keeps a list of unlocks the player hasn't seen, so a second record
would only be more to save.

**Turned down**: marking by date, which is vague.

## The Deep and the Loom

Specs: [`deep`](../openspec/specs/deep/spec.md), [`loom`](../openspec/specs/loom/spec.md)

### Missions run on real time, and being away costs nothing extra

A mission takes hours whether or not the game is open, and ends the same way either way. A
mission that goes wrong, even in part, can cost mercenaries.

**Why**: hours and days give the Deep a rhythm of its own next to combat, and an idle game must
not punish people for leaving. Check-ins, where the player makes a choice part-way through a
mission, were designed by the same rule: a missed one takes the safe choice and never costs a
mercenary. They are written but not connected.

**Turned down**: missions measured in game ticks, and penalties for missed events.

### Everything in the Deep survives prestige

The guild, its layers, its buildings, its mercenaries and its Warband Marks all stay. Only a
count of generations goes up.

**Why**: the design planned for each prestige to send a new generation, with new mercenaries and
no Marks, building on what the last one left. The game shipped without that reset.

The Deep is also found in a different way than planned: by beating the Endless at rank 15 or
higher, not by chance.

### The Gateway takes three days, whatever you do

The mission that opens the Loom always takes 72 hours. Nothing in the Deep shortens it. Only a
Chrono Surge does.

**Why**: entering the endgame should be a deliberate step. Any discount would let players make it
trivial.

### The Loom grows beside combat, not instead of it

Combat goes on while the Loom grows, and the Loom gives back Prestige Ranks and zones. Combat, the
Haven and the Deep were also meant to help the Loom early on, until it outgrew them. That help was
never built.

**Why**: players move from fighting to building at their own speed. The first design passed
six resources around a cycle. What shipped is simpler: the six Extractors each make one resource,
each Shuttle pulls directly from its sources, and finishing every pattern turns the Loom's output
into Prestige Ranks.

**Turned down**: switching combat off when the Loom opens, and permanent flat bonuses from the
older systems, which would distort the Loom's own balance.

## Saves, history and updates

Specs: [`persistence`](../openspec/specs/persistence/spec.md),
[`time-vault`](../openspec/specs/time-vault/spec.md),
[`self-update`](../openspec/specs/self-update/spec.md)

### Each hero is one readable JSON file

Files are named after the hero, with a separate ID inside that survives a rename. The game allows
three heroes, and deleting one means typing its name.

**Why**: JSON can be read, repaired and copied, and the files are too small for a binary format to
matter. Typing the name prevents losing months of play by accident.

**Turned down**: one file for all heroes or a separate index, which can drift apart, and lock
files, since two copies of the game rarely run at once.

A save is written to a temporary file first, which then replaces the old one, so that a crash can't
destroy the last good save (#884). A checksum was also planned and never built.

### Each hero has its own crossing and colony (2026-12-25)

Act 2 keeps them in `voyage-<hero ID>.json` and `colony-<hero ID>.json` (#888). Before, one
`voyage.json` and one `colony.json` served all heroes, so a second launch replaced the first
crossing.

An old file belongs to the hero whose ID is written in it. No guess is needed: every version of
Act 2 wrote that ID. The game reads the file for that hero only, and removes it once the hero's own
file is saved. If no hero has the ID, or the file is damaged, it stays where it is.

**Why**: the ID never changes, so a rename moves nothing, and heroes with similar names can't meet
in one file (#838). Loading changes nothing on disk, so debug mode and a game with Act 2 switched
off leave old files alone. The files lie next to the others in the save folder, where the Time
Vault, the cloud and the backups before an update already pick them up.

**Turned down**: hero names in the file names, which must follow every rename. One file with all
crossings, where one damaged spot loses them all. The crossing inside the hero's file, which would
put a hero at risk whenever the format of the Voyage changes. Giving an old file without a known
owner to the hero that is played next, which could hand it to the wrong one.

### Save history is a git repository

The Time Vault commits the save files when something important happens. Players can look back,
restore, and branch.

**Why**: players put months into a hero. Git already does history, branches and comparison.

### Restoring adds a snapshot

A restore puts the old state on top of the timeline as a new snapshot (#843). Later snapshots stay
in the list, and the restore can itself be undone.

**Why**: restoring used to rewind the timeline. It then looked older than the cloud copy, and the
next automatic pull undid the restore.

**Turned down**: overwriting the cloud with the rewound timeline, which deletes history there and
leaves other computers in conflict.

### Cloud saves use the player's own GitHub repository

There is no Quest server. The repository is private unless the player makes it public. The access
token stays on the computer in a file git ignores. A pull never throws progress away by itself:
when two computers have both moved on, the player chooses, and "Keep both" loses nothing. Network
trouble never stops play.

**Why**: it reuses the save history, so there is nothing new to run or trust. Every machine starts
the same way, with a local history that is then connected, so there is one path to get right.

**Turned down**: a server of our own, uploading on a timer, and always settling a conflict one way.

### Updates install only when asked

The game says when a newer version exists and installs it only when the player runs `quest update`.
It copies the saves first and stops if that fails.

**Why**: starting must be fast and must never change anything by surprise. A failed check
during play stays quiet. The start screen and `quest update` say why it failed. Versions
are named by commit, because the project has no version numbers.

### Debug mode still updates the time of the last save

Debug mode doesn't save the hero, but it keeps the "last saved" time current.

**Why**: the game compares that time with the clock to notice that the computer was asleep. When
debug mode skipped it, every minute of play looked like time away.

## Act 2: the Vessel

Switched off for now. Spec: [`vessel-act2`](../openspec/specs/vessel-act2/spec.md)

### Launching burns 250,000 Prestige Ranks at once

The player saves up and burns them in a single action. Nothing is set aside along the way.

**Why**: it makes one dramatic moment instead of many small ones, and the hero keeps full strength
until then. It is also the simplest version: there is nothing extra to save.

**Turned down**: a fuel tank to fill, and holding back Prestige Ranks during the wait.

The act stays behind a switch, but the game already records who has seen the signal at Zone 50, so
those players can start as soon as it is turned on.

### The wait for the launch is about a month, by arithmetic

At its peak the Loom pays one Prestige Rank every 11 seconds, so 250,000 take about 764 hours, or 32
days. They keep coming while the game is closed, for up to seven days at a time, so the wait needs
about five visits.

**Why this is written down**: it was mistaken for an open question and nearly held up a release. The
balance simulator can't answer it, because it doesn't let real time pass. A passing simulator run
says nothing about this wait.

### Nothing harms a soul while you are away

Souls are lost only in written scenes, after the player has seen the danger and chosen the road. A
test checks that time away never changes who is aboard. A lost soul is remembered on the hull.

**Why**: Act 2 promises that stepping away is safe, so a test holds it to that. A loss should be a
choice with a price, not bad luck.

**Turned down**: dice, and removing someone without a word.

### Eight souls, seven places

Three souls board at launch and five are met on the way. Every route meets all five. Each soul is
good at one station, or at none, and their stories move forward only on days they rest.

**Why**: a player who says yes to everyone has to say one goodbye. One skill per soul is easy to
follow, and rest makes story and coverage compete. No route should mean fewer people.

**Turned down**: levels, equipment, upkeep, and invented souls.

### A third shipyard replaced Hope

The ferry era had a Hope gauge. In simulated play it sat at its maximum in 24 of 25 runs, so it
never mattered. It was removed, and a third yard, Ward, now slows how many the dark takes each day
(#654).

**Why**: with a daily toll, all three yards help. Drive shortens the days, Shipwright cuts the
number of crossings, and Ward lowers the toll.

**Turned down**: tuning or redesigning a gauge nobody read.

### Saving more souls takes longer, and that is fine

Spending evenly saves about 87% of the world in about three months. Leaning on Ward saves about 93%
in about five (decided 2026-07-04, measured again 2026-12-25).

**Why**: "go slower, save more" is a clear choice, and a test holds both results in place. If real
players find five months too long, change what Ward costs (`WARD_COST_GROWTH`).

### The ferry era should last about three months

A landfall pays one Salvage for every 60 people, half as much as before (2026-12-25).

**Why**: the simulated player behind the old numbers stopped buying halfway through the era. One who
keeps buying was done in 2.4 months, below the limit of 2.5. Most Salvage comes from the full holds
near the end, so paying less for people slows down just that part. With 60, the result stays inside
every limit for 30 different first voyages and for either choice of refits.

**Turned down**: a smaller hold, because then seven Shipwright levels no longer carry the 2,500
people that an achievement asks for. Also a lower limit in the test.

### After a jump it is still the same ship

Refits, the names carved in the hull, and the ports named on the chart stay for good. Shipyards make
their offers on the maiden voyage only (2026-12-25).

**Why**: a refit is a door that closes another one for good, so losing both after one crossing made
the choice mean little. Ferry runs sail by themselves, and an offer that nobody is there to answer
would stop them.

**Turned down**: offering the refits again on every ferry run, and letting the ship choose.

### The districts keep their promises

The Hearth heals all strain at a rest stop, the Shipyard mends the scars of an early jump, and the
Beacon raises the Drive by one level at each landfall (2026-12-25).

**Why**: the game already promised all three. The smallest effect that makes a promise true was
chosen, so the length of the era hardly changes. The Beacon helps those who bought little Drive: with
even spending, the Drive is at its limit before the Beacon stands.

**Turned down**: scars that stay on the ship until the Shipyard is built, which would punish early
crossings, and a Beacon that goes beyond the Drive's limit, which would shorten the era.

### More than half a road at the Grueling pace leaves a scar

It is measured by distance, not time (2026-12-25).

**Why**: looking only at the pace on arrival, or asking for the whole road, lets a player avoid the
scar by slowing down just before the port.

### The Lantern Mast shows names, nothing more

It names the ports one road beyond those the chart already names (2026-12-25).

**Why**: that is what its text says. It helps to choose a road, and changes no price.

### Bad luck may cost one more drift

The voyage check sails 40 crossings per crew instead of 5. Up to 5% of them may be adrift once more
than usual (2026-12-25).

**Why**: the old check allowed no exception, but looked at only five seeds, and it failed on others.
In 2,000 crossings the crew that picks roads by chance was adrift twice in 1.5% of them, almost
always behind the Thorn Run, whose card warns that it costs the hold. That is a fair price for a
risky road. More seeds find a real change for the worse more often than five without exceptions.

**Turned down**: more provisions near the end, which would take the squeeze out of the last chapter.

### The old world's decline marks the ferry era

Five moments mark how much of the dying world is gone, next to the new colony's districts.

**Why**: later crossings show little that is new. That was first accepted as a quiet victory lap,
then changed the same day in favor of building something. The moments follow the souls left behind,
so they fall on different crossings depending on how the player spends.

### The launch plays as five scenes

Farewell, Unweaving, Construction, Launch and Void, one Enter apart. If the game closes halfway, they
start again.

**Why**: it is the biggest moment of the act and happens once. A single screen was kept at first, and
replaced the same day.

### Act 2's achievements show while it is off (2026-07-13)

They sit in the list, locked, and can't be earned yet.

**Why**: the switch keeps players out of Act 2. It doesn't have to hide that something is coming.
Hiding them was built and then undone, and a test keeps them visible. If players read them as a
broken promise, hiding them is one commit back in history.

## How it is built

Specs: [`game-loop`](../openspec/specs/game-loop/spec.md),
[`balance-verification`](../openspec/specs/balance-verification/spec.md)

### The game tick knows nothing about the screen

One function runs a tick and returns a list of what happened. The game turns that list into ticker
messages and effects, and the caller decides when to save.

**Why**: the simulator and the tests run exactly the same rules as the game. The tick takes the
random number generator as a parameter so that tests can use a seed.

### One simulator, running the real game

It calls the same tick as the game, and uses the game's own functions to prestige, ascend and win
challenges. Three kinds of player (casual, optimal and speedrun) stand in for real ones.

**Why**: a second copy of the rules would drift. The change in Prestige Ranks around each
step shows what the hero earned. What it spent is counted by price, so a purchase that the game
forgets to charge for makes the check fail.

**Turned down**: a separate program, computer players for the minigames, and rolling every Soulforge
attempt, which tests luck and not balance.

### A new hero may die 40 times in two hours (2026-12-24)

The progression check used to allow 20 deaths. It now counts every death, also one that makes the hero
retreat, and allows 40.

**Why**: the game did not get harder. The check never saw the deaths that cause a retreat, which are
nearly all of them for a new hero, so it reported about none. With all of them counted, seeds 1 to 40
give 8 to 24 deaths. The limit leaves room above that, like the others.

**Turned down**: keeping 20 and making the start of the game easier.
