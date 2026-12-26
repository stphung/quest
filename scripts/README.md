# Scripts

These run with Rust and what a machine usually has. None of them installs a
tool on the machine.

| Script | What it does | Needs |
|--------|--------------|-------|
| `ci-checks.sh` | The PR checks (`make check`, and the pre-commit hook). Skips a check whose tool is missing and lists it at the end | Rust. Optional: rustfmt, clippy, cargo-audit, cargo-llvm-cov, Python 3 |
| `coverage-check.sh` | The coverage minimums, for game logic and for input and saving. The only copy of those settings | cargo-llvm-cov |
| `drive.py` | Plays the real game: presses keys, checks the screen and the links it opens, takes screenshots. Never touches real saves, the browser or the clipboard | Python 3. PNGs need Chrome or Chromium |
| `screenshot.sh` | Turns a captured screen into a PNG | Python 3, Chrome or Chromium. tmux only to capture a tmux pane |
| `record.sh` | Records a tmux pane as a video | tmux, ffmpeg, Python 3, Chromium |
| `ansi2html.py` | Converts a captured screen to HTML, for the two above | Python 3 |
| `audit-eval-log.sh`, `audit-eval-check.sh` | Record the runs of an audit skill, and say when the `meta-audit` skill is due. Each has a `.test.sh` | jq |
| `fmt-hook.sh` | Formats the code after an edit by a coding agent (set in `.claude/settings.json` and `.codex/config.toml`) | rustfmt |
| `hooks/pre-commit` | Runs `ci-checks.sh` before a commit. `make setup` turns it on | Rust |

`make check-full` runs every check in `ci-checks.sh` with its own copies of the
tools, kept in `target/check-tools`. It needs rustup.

## Changing a check

`.github/workflows/ci.yml` has its own copy of these commands, so change both
files together. Coverage is the exception: both call `coverage-check.sh`.
