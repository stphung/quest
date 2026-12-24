#!/usr/bin/env bash
# Capture a tmux pane as a PNG screenshot (colors preserved).
#
# Usage: scripts/screenshot.sh <tmux-session> <output.png>
#        scripts/screenshot.sh --ansi <screen.ansi> <COLSxROWS> <output.png>
#
# Pipeline: tmux capture-pane -e (ANSI) -> ansi2html.py -> headless Chromium.
# The --ansi form starts from an already captured screen and needs no tmux;
# scripts/drive.py uses it.
# Chromium is resolved from $CHROMIUM, the Playwright install, PATH, or the
# macOS Chrome app.
set -euo pipefail

USAGE="usage: screenshot.sh <tmux-session> <output.png> | --ansi <screen.ansi> <COLSxROWS> <output.png>"
ANSI_FILE=""
if [[ "${1:-}" == "--ansi" ]]; then
    ANSI_FILE="${2:?$USAGE}"
    SIZE="${3:?$USAGE}"
    OUT="${4:?$USAGE}"
else
    SESSION="${1:?$USAGE}"
    OUT="${2:?$USAGE}"
fi
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

CHROMIUM="${CHROMIUM:-}"
if [[ -z "$CHROMIUM" ]]; then
    for candidate in /opt/pw-browsers/chromium chromium chromium-browser google-chrome \
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"; do
        if command -v "$candidate" >/dev/null 2>&1; then
            CHROMIUM="$candidate"
            break
        fi
    done
fi
if [[ -z "$CHROMIUM" ]]; then
    echo "error: no chromium binary found (set \$CHROMIUM)" >&2
    exit 1
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# Pane size -> pixel size (14px mono glyphs are ~8.5px wide, 17.5px tall,
# plus the 12px padding on each side of the <pre>). Some glyphs used by the
# game (compass/weather symbols, emoji) fall back to a font whose line height
# exceeds the plain-text 17.5px assumption, so add slack or the bottom rows
# get clipped by the fixed-size screenshot viewport (no scrolling to save us).
if [[ -n "$ANSI_FILE" ]]; then
    COLS="${SIZE%x*}"
    ROWS="${SIZE#*x}"
else
    read -r COLS ROWS < <(tmux display-message -p -t "$SESSION" '#{pane_width} #{pane_height}')
fi
WIDTH=$(((COLS * 85 + 5) / 10 + 24))
HEIGHT=$(((ROWS * 175 + 5) / 10 + 24 + 100))

if [[ -n "$ANSI_FILE" ]]; then
    cp "$ANSI_FILE" "$WORK/screen.ansi"
else
    tmux capture-pane -e -p -t "$SESSION" > "$WORK/screen.ansi"
fi
python3 "$SCRIPT_DIR/ansi2html.py" "$WORK/screen.ansi" > "$WORK/screen.html"

"$CHROMIUM" --headless --disable-gpu --no-sandbox --hide-scrollbars \
    --force-device-scale-factor=2 --user-data-dir="$WORK/profile" \
    --window-size="$WIDTH,$HEIGHT" \
    --screenshot="$WORK/screen.png" \
    "file://$WORK/screen.html" 2>/dev/null

mkdir -p "$(dirname "$OUT")"
mv "$WORK/screen.png" "$OUT"
echo "Wrote $OUT (${COLS}x${ROWS} pane @ ${WIDTH}x${HEIGHT}px)"
