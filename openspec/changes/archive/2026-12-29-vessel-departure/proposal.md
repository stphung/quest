## Why

Act I had no ending a player could reach. A hero who cleared Zone 50, finished the Loom and reached Ascension X had nothing to mark it. The Vessel gives the act a close without taking anything from the hero, so play goes on.

## What Changes

- Make the Vessel the end of Act I. Defeating the Zone 50 final boss records a signal, and whispers follow until the departure is watched.
- Add the Vessel screen on `[V]`. It lists four conditions: 28 Woven Patterns, Ascension X, the signal and 250,000 Prestige Ranks.
- Let the player watch five departure scenes once the conditions hold. Nothing is spent, the hero stays and plays on, and the scenes can be watched again at any time.
- Name `[V]` in the key hints from the medium layout up, and in a row of the hero panel from the large layout up.
- Fit the signal message and the Vessel screen at 40 columns by 16 rows.
- Skip achievement names the game does not know when loading an account file, so one unknown name no longer starts the account over.

## Capabilities

### New Capabilities

- `vessel` holds the signal, the whispers, readiness, the Vessel screen and the departure.

### Modified Capabilities

- `terminal-interface` opens the Vessel screen with `[V]` and names the key in the main view.
- `persistence` saves the first full watch of the departure.
- `achievements` skips names it does not know on load.

## Non-goals

- What follows Act I. Issue [#997](https://github.com/stphung/quest/issues/997) holds one design for it.
- Changes to the Unreal client. It needs its own review at the next pin update.

## Balance and pacing

Act I pacing is unchanged: the progression check plays the same game. The 250,000 Prestige Ranks are a threshold and not a price, so reaching the end costs the hero nothing. A hero who is ready and then spends ranks has to earn them back before the first watch. At its peak the Loom pays one rank every 11 seconds, so the wait is about 32 days.

## Impact

The hero file gains one optional field for the watched departure. Players see the signal message, the whispers, the `[V]` hint and the Vessel screen. Unreal's bridge compiles Quest's source and has to follow at its next pin update.
