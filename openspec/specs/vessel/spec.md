# The Vessel

## Purpose

The Vessel is where Act I ends. A signal reaches the hero after Zone 50. Once four conditions hold, the player can watch the Vessel leave the dying branch. Watching costs nothing: the hero stays, keeps playing and can watch the departure again. Nothing follows the departure yet.

[Signal](#requirement-discover-the-signal) · [Whispers](#requirement-whisper-until-the-departure-is-watched) · [Ready](#requirement-make-the-vessel-ready) · [Vessel screen](#requirement-show-the-vessel-screen) · [Departure](#requirement-watch-the-departure)

## Requirements

### Requirement: Discover the signal

Defeating the Zone 50 final boss for the first time SHALL record the signal for that hero. The record survives prestige and Ascension. A normal kill SHALL announce it once, with “A signal from beyond” in the ticker and a message titled “A Signal From Beyond” that offers V for the Vessel screen. A window too small for the whole message keeps its news and its keys.

#### Scenario: First Zone 50 kill records the signal

- **WHEN** the hero defeats the Zone 50 final boss for the first time
- **THEN** the hero permanently has the signal
- **AND** the ticker entry appears and the message waits its turn (see [`terminal-interface`](../terminal-interface/spec.md))

#### Scenario: Discovery during a Chrono Surge

- **WHEN** the hero first defeats the Zone 50 final boss during a Chrono Surge
- **THEN** the hero keeps the signal
- **AND** the Surge shows no message or ticker entry and neither is replayed afterward (see [`stormglass`](../stormglass/spec.md))

#### Scenario: A hero who already has the signal

- **WHEN** the player opens a hero whose save already records the signal
- **THEN** the Vessel key, the hero panel row and the whispers are there
- **AND** the message is not shown again

#### Scenario: The message on the smallest terminal

- **WHEN** the message opens at 40 columns by 16 rows
- **THEN** it shows “The Origin Thread lies quiet.”, the sentence about the living branch and “[V] The Vessel  [Enter] Dismiss”
- **AND** it leaves out the two sentences about the Loom

### Requirement: Whisper until the departure is watched

While the hero has the signal and has not watched the departure to its end, the game SHALL check for a whisper on every tick outside fishing. A whisper is due at least 60 seconds of play time after the previous one. The last whisper time starts at zero on load. The five messages rotate by completed minutes of play modulo 5, starting at index 0. A Chrono Surge advances the timer without showing the ticker.

#### Scenario: Whisper fires on the interval

- **WHEN** a normal combat tick finds the signal recorded, the departure unwatched and at least 60 seconds of play time since the last whisper
- **THEN** the ticker shows the message for the current minute

#### Scenario: First whisper after discovery or load

- **WHEN** a hero has found the signal, has played at least 60 seconds and has no whisper time recorded since loading
- **THEN** the first eligible tick outside a Surge gives a whisper
- **AND** at 420 seconds of play the message is number 3 of 5, even if earlier minutes were missed

#### Scenario: Whispers stop once the departure was watched

- **WHEN** the hero has watched the departure to its end
- **THEN** no further whispers are emitted regardless of elapsed play time

### Requirement: Make the Vessel ready

The Vessel SHALL be ready while the hero has the signal, has Ascension X or higher and holds at least 250,000 Prestige Ranks, and the account has completed at least 28 Woven Patterns (see [`loom`](../loom/spec.md)). The game checks this whenever it is shown or used, so spending ranks can end it. Zone 50 already needs the patterns and Ascension X (see [`zones`](../zones/spec.md)), so in normal play only ranks can be missing.

#### Scenario: All four conditions hold

- **WHEN** a hero with the signal, Ascension X and 250,000 Prestige Ranks plays on an account with 28 Woven Patterns
- **THEN** the Vessel is ready

#### Scenario: One rank short

- **WHEN** the same hero holds 249,999 Prestige Ranks
- **THEN** the Vessel is not ready

#### Scenario: Ranks spent before watching

- **WHEN** a ready hero who has not watched the departure spends ranks and holds 240,000
- **THEN** the Vessel is no longer ready until the hero holds 250,000 again

### Requirement: Show the Vessel screen

V SHALL open the Vessel screen for a hero with the signal, from the main view or from the signal message. Esc closes it. Until the departure was watched, the screen lists the four conditions with a mark and the current value, a bar of the ranks toward 250,000 and a line about rank income. It SHALL offer Enter only while the departure can be watched. From the medium layout up the main view names the key in its hints, and from the large layout up also in a row of the hero panel.

#### Scenario: A hero still gathering ranks

- **WHEN** a hero with Ascension X, 28 Woven Patterns and 120,000 Prestige Ranks opens the screen
- **THEN** three conditions carry a check mark and “The weave is strong enough” a cross with “P120,000 / 250,000”
- **AND** the bar reads 48% and the only key is “[Esc] Return to the dying branch”

#### Scenario: The line about rank income

- **WHEN** the hero needs 130,000 more ranks
- **THEN** the line reads “130,000 PR remain · the Loom is quiet” while the Weave Rate pays no ranks
- **AND** with the Loom paying 42 ranks an hour it reads “Income ~1,008 PR/day · the weave will be ready in ~129 days”, rounding the days up

#### Scenario: The Vessel is ready

- **WHEN** a ready hero opens the screen
- **THEN** the bar reads READY and the keys are “[Enter] Watch the departure” and “[Esc] Not yet”
- **AND** the screen says “Nothing is spent. Your hero stays here and plays on.”

#### Scenario: After the departure was watched

- **WHEN** a hero who watched the departure opens the screen
- **THEN** it says “You have watched the Vessel leave this dying branch.” and repeats that nothing is spent
- **AND** the keys are “[Enter] Watch the departure again” and “[Esc] Close”

#### Scenario: The smallest terminal

- **WHEN** the screen opens at 40 columns by 16 rows
- **THEN** it leaves out the ship and its two lines of story, and shows each condition by its value alone
- **AND** every key and the sentence about nothing being spent stay on screen

#### Scenario: The row in the hero panel

- **WHEN** a hero with the signal is in the main view at 80 columns by 30 rows or larger
- **THEN** the hero panel shows “✦ The branch withers... [V] Vessel”
- **AND** it shows “✦ The Vessel awaits [V] Vessel” once the departure was watched

### Requirement: Watch the departure

Enter on the Vessel screen SHALL start the departure while the Vessel is ready, and always for a hero who watched it before. Five scenes cover the whole terminal: Farewell, Unweaving, Construction, Launch and Void. Enter moves on, and after Void returns to the Vessel screen. Esc returns at once. Every other key is ignored. Ticks go on behind it and messages wait. Nothing is spent, reset or taken from the hero.

#### Scenario: Watching it to the end

- **WHEN** a ready hero with 250,005 Prestige Ranks presses Enter on the Vessel screen and then on each of the five scenes
- **THEN** the Vessel screen returns and the hero still has 250,005 ranks, Ascension X, all 28 Woven Patterns and the same zone
- **AND** the game records that the departure was watched and saves at once

#### Scenario: Leaving early

- **WHEN** the player presses Esc during Unweaving
- **THEN** the Vessel screen returns and the departure does not count as watched
- **AND** the next viewing starts at Farewell

#### Scenario: Watching it again

- **WHEN** a hero who watched the departure and now holds 12 Prestige Ranks presses Enter on the Vessel screen
- **THEN** the departure plays again and changes nothing

#### Scenario: Not ready

- **WHEN** a hero who never watched the departure and holds 249,999 Prestige Ranks presses Enter on the Vessel screen
- **THEN** nothing happens

#### Scenario: What each scene shows

- **WHEN** scene 3 is on screen
- **THEN** the upper left reads “3 / 5 — Construction” and the save status keeps the upper right
- **AND** the row above the bottom reads “[Enter] Continue   [Esc] Leave”, or “[Enter] Return   [Esc] Leave” on Void
- **AND** at 40 columns by 16 rows every word of the scene is still shown
