# Vessel

Read the [Vessel requirements](../../openspec/specs/vessel/spec.md). The Vessel ends Act I: a signal after Zone 50, a screen on `[V]` and a departure the player can watch. Nothing follows it yet.

- [can_launch](mod.rs) is the one answer to "is the Vessel ready". Other clients call it too, so keep its name and its four conditions. Use `departure_available` to decide whether Enter plays the scenes and `departure_done` to stop the whispers.
- The [departure](departure.rs) spends nothing and changes nothing but `vessel_departure_seen`. Only Enter on the last scene sets it, and only the first time asks for a save. Esc leaves it unset.
- Keep the signal and the watched departure through prestige and Ascension.

**Verify** with the [Vessel checks](../../scripts/README.md#checks-by-change). Drive a ready hero (`mkstate --vessel-ready`), a hero with the signal only and a hero who watched it (`--vessel-seen`), at 40x16 too: every key and the sentence about nothing being spent must stay on screen.
