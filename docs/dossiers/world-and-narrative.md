# Dossier: World and narrative

Last refreshed: 2026-12-24 @ 4f2134f

> This dossier holds the story and world design that spans more than one act. What each
> act does now is in the capability specs under `openspec/specs/`. Why each feature was
> built the way it was is in `openspec/changes/archive/`.

## Cosmology

Quest sits in a Norse frame. The world-tree **Yggdrasil** is literal: its
branches are worlds, and the game is a journey up, through, and between them.
The three god items are Norse artifacts (Asprika, the Æsir's armor; Sleipnir,
the eight-legged; Megingjord, the belt of giant strength). Endgame currencies
and systems keep the register: the Storm, the Deep, the Loom (of Worlds),
Ascension, the Vessel.

## The arc across acts

| Act | Shape | Verb | Status |
|-----|-------|------|--------|
| **Act 1: The Ascent** | 50 zones, bosses, the Stormbreaker gate at Z10, the endless **Expanse**, then the Fracture (12–30) and Loom (31–50) bands | *Climb* | Shipped. Dossier: [`act1-ascent.md`](act1-ascent.md) |
| **Act 2: The Crossing** | Clear Z50 and a signal arrives from a dying branch of Yggdrasil. Burn 250,000 PR to launch **the Vessel**. The **Voyage** carries souls across the dark toward the Tree, then the ferry era brings the rest of the world after them | *Cross, ferry* | Built and tested, but switched off. On hold |
| **Acts 3 and 4** | None yet | None yet | Not designed |

The felt motion of the game changes partway. Act 1 is a **climb** (up 50 zones),
the Deep is a **descent** (down numbered Layers to the Gateway), and Act 2 is a
**crossing** (outward, across the dark). Each re-frames the same hero against a
larger scale.

## Recurring motifs

- **Rebirth cycles.** Prestige is death and return: a run resets, Prestige Rank
  persists. Ascension is a further shedding. The story treats each cycle as a
  deliberate sacrifice for permanence.
- **Souls and the ferryman.** Act 2 makes the hero a ferryman of souls across
  the dark. The "reckoning" and "going dark" beats are its emotional core.
- **Going dark.** Letters home thin out and stop as the Vessel gets further from
  the shore: distance as loss of contact.
- **The Storm.** Stormglass, Storm Sigils, the Storm Leviathan, Stormbreaker:
  weather as threshold and reward throughout Act 1.
- **The endless.** The Expanse cycles forever, and its last stretch is called "The
  Endless". Infinity is both the progression engine and the dread.

## Design guardrails

- Idle first: story arrives through automatic play and overlays, and never waits
  behind input the player has to give.
- Numbers are narrative: the big gates (250,000 PR, 28 patterns, Ascension X) feel
  momentous because they cost real progress.
- When unsure, ship it switched off. Act 2 lives behind `ACT2_ENABLED` and
  `QUEST_ACT2`, and a new act can start the same way.

## Open narrative questions

- What is at the Tree: a destination, or a new threshold?
- Does the colony from Act 2 become the home of the next act?
- Does "going dark" pay off? Is contact made again, or never?
- What is the next act's verb? Climb, descend and cross are taken.
- Does Ragnarök belong in a final act?

An early concept for Acts 3 and 4 answered some of these. It was removed when work on it
stopped: see "On hold" in [`docs/README.md`](../README.md).

## Sources

- Act 1, from the player's side: [`act1-ascent.md`](act1-ascent.md)
- Act 2, what it does: `openspec/specs/vessel-act2/spec.md`
- Act 2, why it was built that way: `openspec/changes/archive/the-vessel-act2/` and the
  dated `act2-*` changes next to it
- Act 1 systems: the capability specs under `openspec/specs/`
