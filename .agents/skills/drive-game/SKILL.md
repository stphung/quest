---
name: drive-game
description: Play the real game from a script against fixture save states, check what is on screen, and inspect PNG screenshots or short video recordings to verify your own changes before handing them back. Use PROACTIVELY after any change to src/ui/ or to what a key press does, when asked to "screenshot the game", "record the game", "show me the change/transition/animation", "drive the game", or before opening a PR that touches UI.
---

# Drive the Game

Run the actual game binary against an isolated, pre-built save state, send real
keystrokes, check the real rendered screen, and capture color PNG screenshots
to embed in PRs. `scripts/drive.py` does all of this with only Python 3 (plus
Chrome or Chromium for PNGs). Video recording also needs tmux and ffmpeg; if
they are missing, capture frames instead of installing them.

## Building blocks

| Piece | What it does |
|-------|-------------|
| `QUEST_DIR` env var | Redirects all save I/O (`src/core/paths.rs`) to any directory — never touches `~/.quest` |
| `mkstate` binary | Writes character save fixtures for named scenarios into `QUEST_DIR` |
| `--debug` flag | Disables saves, enables debug menu (backtick key) with content jumps: trigger dungeons, fishing, all challenges, Deep, god items, stormglass grants |
| `scripts/drive.py` | Runs the game in a pseudo-terminal, presses keys, checks the screen, saves screenshots. Exits 1 and prints the screen at the first failed step |
| `scripts/screenshot.sh` | ANSI capture → HTML → headless-Chromium PNG (colors + emoji preserved). `drive.py` calls it for `shot:*.png`; it can also capture a tmux pane |
| `scripts/record.sh` | Same pipeline, sampled repeatedly over time and encoded with ffmpeg into a video — for transitions/animations a single screenshot can't show |

## Fixture scenarios (`mkstate --list`)

- `fresh` — level 1 at Zone 1, nothing discovered
- `midgame` — level 45, P5, Zone 8, rare/epic gear, stormglass
- `endgame` — level 80, P25, Ascension III, Zone 11 (The Expanse), Stormbreaker
- `boss` — midgame with the subzone boss spawning on the first tick
- `custom` — fresh character shaped entirely by override flags

Every scenario accepts override flags, so arbitrary states compose from the
command line without editing code:

```bash
mkstate custom --level 60 --prestige 12 --zone 9 --subzone 3 --gear epic --boss-ready
mkstate midgame --zone 3 --attrs 25 --stormglass 100
```

Flags: `--name --level --prestige --ascension --attrs --zone --subzone
--gear <rarity> --ilvl --stormglass --fishing-rank --leviathan-encounters
--leviathan-caught --storm-lure --stormbreaker --boss-ready`
`--loom-patterns <n>` and `--loom-finished <level>` also write a `loom.json`, and
`--vessel-signal`, `--vessel-ready` and `--vessel-seen` set up
the Vessel (run `mkstate --help` for details).

The other account-level systems (Haven, Deep, enhancement) start
undiscovered — so `--zone` beyond 11 is not honored without Deep state. Use the debug menu to trigger account systems, or extend
`src/bin/mkstate.rs` with a new scenario/flag when a state can't be reached.

## Recipe

```bash
FX=$(mktemp -d)                                   # isolated save dir
cargo build
QUEST_DIR=$FX ./target/debug/mkstate midgame --name Hero

scripts/drive.py --saves "$FX" --size 160x45 ./target/debug/quest -- \
    wait:Hero key:Enter sleep:1 key:Enter \
    key:g "wait:Stormglass Exchange" sleep:0.6 "key:Down*3" \
    "expect:Storm Lure" print: shot:"$FX/exchange.png"
```

The first Enter picks the hero, the second dismisses the popup that follows.
Run `scripts/drive.py --help` for every step (`key type wait gone expect absent
opened sleep print shot exit`). Pass game flags after the binary: `./target/debug/quest
--debug -- ...`, then `` 'key:`' `` opens the debug menu.

`--saves` is required and `~/.quest` is refused, so a check can't touch a
player's progress. The game also gets stand-ins for the browser and clipboard,
so `key:w` and `key:!` open no window. Check the link with `opened:quest/wiki`.

Notes:
- After selecting a character, an offline-progress modal usually appears —
  press Enter to dismiss. Loading a fixture may also pop a retroactive
  "Achievements Unlocked" modal; dismiss it before screenshotting.
- Prefer `wait:TEXT` to `sleep:`. Use a short `sleep:` only while something
  animates, such as an overlay opening.
- `expect:` and `absent:` match within one screen row, so pick text that doesn't wrap.
- Test responsive layouts with `--size 80x24` and `--size 200x50`.
- Runs don't share anything but the save folder. Give each its own `mktemp -d`
  and run them at the same time.

## Checking a fix

1. Build the unfixed game too (a worktree at `origin/main`) and play the same
   steps in both. The old game must fail at the step that shows the bug. If it
   passes, or fails earlier for another reason such as reworded text, the check
   proves nothing about the fix.
2. Play the neighboring cases as well: the last value that should still work, and
   each other reason the action can be refused.
3. When the change affects what is saved, leave the hero with `key:Esc` (without
   `--debug`, which turns saving off) and read `$FX/hero.json`.

## Self-verification loop (the primary use)

You can see the PNGs: open the file with your image tool (`Read` in Claude Code,
`view_image` in Codex) and inspect the actual rendering. So after ANY UI change, close the loop yourself instead of
assuming the code is right:

```
1. Make the UI change
2. cargo build
3. scripts/drive.py to the affected scene, ending in shot:$FX/check.png
4. Open $FX/check.png
5. LOOK: did the change render as intended? Alignment, truncation,
   colors, overlap with modals/panels, artifacts at panel borders?
6. If wrong: fix, go to 2. If right: capture the final PR screenshot.
```

Iteration tips:
- For fast checks mid-loop, skip the PNG: `expect:` and `print:` show text and
  layout instantly. Use the PNG when color, emoji width, or
  visual polish matters — and always for the final look.
- Verify at two pane sizes before calling it done (`--size 80x24` smallest
  supported, `--size 200x50` large) — responsive bugs hide in the size you
  didn't try.
- For animated/transient UI (combat effects, ticker, modals), either capture
  2-3 frames a second apart and open each, or use `scripts/record.sh` to get
  the whole transition as one video — better for judging pacing/smoothness,
  not just presence of frames. Extract a frame to inspect with
  `ffmpeg -i clip.webm -vf "select=eq(n\,N)" -vframes 1 -update 1 frame.png`
  (needs `-update 1` for a single-image output), then open the PNG.
- Don't stop at "it compiles and the screenshot looks plausible" — check the
  specific pixels/cells your change was supposed to affect, and at least one
  neighboring panel for accidental layout shifts.

## Recording a transition (needs tmux and ffmpeg)

```bash
tmux new-session -d -s quest -x 160 -y 45 "QUEST_DIR=$FX ./target/debug/quest --debug"
sleep 3
tmux send-keys -t quest Enter                     # drive with send-keys
scripts/record.sh quest transition.webm 4 8       # 4s @ 8fps, sampled while the game runs
tmux kill-session -t quest
```

Trigger the transition from a backgrounded subshell while `record.sh` samples.
Without tmux or ffmpeg, save `.ansi` frames in one run and convert them after.
A `.png` shot holds up the steps while Chrome renders, so it can't time frames.

```bash
scripts/drive.py --saves "$FX" --size 160x45 ./target/debug/quest -- \
    wait:Hero key:Enter sleep:1 key:Enter key:g \
    shot:"$FX/1.ansi" sleep:0.2 shot:"$FX/2.ansi" sleep:0.2 shot:"$FX/3.ansi"
for n in 1 2 3; do scripts/screenshot.sh --ansi "$FX/$n.ansi" 160x45 "$FX/$n.png"; done
```

## Embedding screenshots (or recordings) in a PR

GitHub's API can't upload attachments, so commit the files to the PR branch,
link them by commit SHA, and remove them in the next commit:

```bash
mkdir -p docs/screenshots
scripts/drive.py --saves "$FX" ./target/debug/quest -- <steps> shot:docs/screenshots/<feature>-after.png
scripts/record.sh quest docs/screenshots/<feature>-transition.webm 4 8
git add docs/screenshots && git commit -m "Add UI screenshots for the PR"
sha=$(git rev-parse HEAD)
git rm -rq docs/screenshots && git commit -m "Remove UI screenshots (linked from the PR)"
```

Push both commits together. Link to `$sha`, not the branch name: a branch link
breaks when the branch is deleted, but GitHub keeps every commit of a PR, so a
SHA link still works after a squash merge. `main` never collects the images.

```markdown
![combat after change](https://raw.githubusercontent.com/stphung/quest/<sha>/docs/screenshots/<feature>-after.png)

https://github.com/stphung/quest/raw/<sha>/docs/screenshots/<feature>-transition.webm
```

GitHub renders `.webm`/`.mp4` links as an inline player in PRs/issues for
files uploaded via drag-and-drop; for files committed to the repo and linked
by raw URL it may just show as a clickable download instead — check how it
actually renders once posted, and fall back to a couple of `record.sh`
frames as PNGs (via `screenshot.sh` or the `ffmpeg -vf select=...` trick
above) if the video doesn't preview inline. Keep clips to a few seconds.

Capture before/after pairs when changing existing UI: screenshot/record
`main`'s rendering first (in a worktree), then your change, same
pane size.

## When to use

- After a change to what a key press does, or to what is saved — see "Checking a fix".
- After EVERY change to `src/ui/` — run the self-verification loop before
  considering the change done, then attach at least one screenshot to the PR.
- When working on a transition or animation specifically (combat ticker,
  modal fade, progress bar fill, overlay open/close) — a screenshot only
  proves one frame is correct; use `scripts/record.sh` to confirm the
  in-between frames actually look right and attach the clip to the PR.
- To reproduce/verify UI bug reports: build the closest fixture, drive to the
  scene, compare against the report.
- Sanity-checking rendering at multiple terminal sizes.
