# docs/

What the game does now is written down in [`openspec/specs/`](../openspec/README.md). Start
non-trivial work there, with the `openspec-propose` skill. This folder holds what those specs leave out:
why things are the way they are, design that spans several systems, and what is still open.

## What's here

| Path | What it is |
|------|------------|
| [`decisions.md`](decisions.md) | Decisions that were made, and why |
| [`open-questions.md`](open-questions.md) | Questions nobody has decided yet, and gaps in the tests |
| [`dossiers/`](dossiers/) | Design across systems, from the player's side: Act 1, and the world and story |
| [`storyboards/`](storyboards/) | The Act 1 storyboard, published at <https://stphung.github.io/quest/docs/storyboards/> |

## Where does this doc go?

| Kind of thing | Home | How long it lives |
|---|---|---|
| What the game does now | `openspec/specs/` | Kept true with every change |
| Design for one change | that change's `design.md` | Moves to `openspec/changes/archive/` when it ships, and stays there |
| Build plan for one change | that change's `tasks.md` | Can be deleted once the change has shipped |
| Design across several systems, or the world and story | `dossiers/` | Refreshed when those systems change |
| A decision and the reason for it | `decisions.md` | Stays |
| An open question, or a gap in the tests | `open-questions.md` | Until it is decided or closed |
| A bug that makes the game fall short of a spec | A "Known gap" paragraph in that spec, with the number of its issue if there is one | Until the bug is fixed |
| Screenshots for a pull request | Nowhere: link them by commit, then remove them (see the `drive-game` skill) | Until the next commit |
| Letters, scenes and other text players read | The code | It is content, not documentation |

Keep documents only for work in progress and for what has shipped. When work goes on hold,
note where it stands on its GitHub issue, delete its design documents, and add a row below.

When a design note and a spec disagree, the spec is right: it is kept true, and the note is not.
When a spec and the code disagree, one of them has a bug. "Keeping the specs true" in
[`openspec/README.md`](../openspec/README.md) says what to do.

## On hold

Nobody is working on these, so their documents were removed on 2026-12-24. The last
versions are in commit [`4f2134f`](https://github.com/stphung/quest/tree/4f2134f).

| Work | Where it stands | Documents in that commit |
|---|---|---|
| Act 2, the Vessel and the Voyage | Built and tested, but switched off. What it does is in [`vessel-act2`](../openspec/specs/vessel-act2/spec.md) | [Dossier](https://github.com/stphung/quest/blob/4f2134f/docs/dossiers/act2-pilgrimage.md), [storyboard](https://github.com/stphung/quest/blob/4f2134f/docs/storyboards/act2-the-crossing.html), [ideas for more depth](https://github.com/stphung/quest/blob/4f2134f/docs/explorations/2026-07-05-act2-systems-braiding.md) |
| Acts 3 and 4 | An early concept, nothing built | [Story concept](https://github.com/stphung/quest/blob/4f2134f/docs/explorations/2026-07-05-act-3-4-story-arc.md) |
| Forging god items ([#235](https://github.com/stphung/quest/issues/235)) | Designed, not merged | [Change folder](https://github.com/stphung/quest/tree/4f2134f/openspec/changes/god-item-forging) |
