# Keep what the screens promise

## Why

An audit compared every screen, message and key hint with the code behind it. In 100 places the released game told players something that wasn't true, or left out something they needed to know (#938, #939). Players paid for bonuses that did nothing, such as the Trophy Hall from P10 on, or planned around perks that didn't exist, such as faster missions with a Scout.

## What changes

The first 29 findings, tracked in #938.

**The game now does what it says**

- Prestige Ranks from the Loom: time paused by an Extractor upgrade pays the same whether the game was open or closed.
- Crit that the Watchtower, sigils and prestige put above 100% adds to critical damage, and the main screen shows the total.
- The Trophy Hall and the Drop Rate sigils count on top of the 25% that prestige gives.
- Attack speed and shorter recovery count in full, not only in steps of a tenth of a second.
- Fishing ranks that don't fit under the limit pay Stormglass.
- Aiming works on the opening pages of Containment Breach and Sigil Surge.
- The Deep: Scouts, Saboteurs, Medics and Vanguards have the perks the Recruit tab lists. Overpowered squads are faster, the recommended class helps, Expertise raises Marks, listed offers follow new buildings, injuries heal from the end of the mission, and opening the Gateway clears Layer 30.

**The words now say what the game does**, for 16 findings where changing the game would break the balance or isn't worth it: Go's scoring, Skyward Gauntlet's gaps, Double Fish, mission slots, Resilience, the zone gate line, closed Deep Layers, Overcharge, fishing rank 30, familiarity, Kill XP, Fishing Time, the Loom's real PR/hr, Bridges, Sigil Matrix and the offline rate.

## Specs

`combat`, `items`, `loom`, `deep`, `challenges`, `fishing`, `haven`, `stormglass`, `character-progression`, `terminal-interface`, `game-loop`, `zones`.

## Balance and pacing

Every change to the game was measured or calculated first, and each is small. The numbers are in [design.md](design.md). Where keeping a promise would have broken the pacing, the words changed instead.

## Non-goals

- The other 97 findings, which are in #939.
- New perks, bonuses or screens beyond what was already promised.
- The Unreal version, which follows in its own repository.
