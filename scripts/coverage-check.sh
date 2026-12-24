#!/bin/bash
# Fails when too little of the code is covered by tests. Needs cargo-llvm-cov.
# Used by `make check`, `make coverage-check` and .github/workflows/ci.yml, so
# the settings below are the only copy.
#
# Usage: scripts/coverage-check.sh [lib|bin]    (both when left out)
#
# lib: the game logic in the library crate.
# bin: the code only the game binary has: input handling, saving and combat log
#      events. Tests under tests/ can't reach it, so it has its own minimum.
set -euo pipefail

LIB_MIN=90
LIB_SKIP='ui/|utils/updater|utils/build_info|tick_events|history/|deep/persistence|enhancement/persistence'

# The minimum sits just under the real number, so a drop fails. Raise it when
# coverage improves.
BIN_MIN=73
# Skips the library modules, which the binary compiles again, and the files that
# draw screens or run a screen's own loop.
BIN_SKIP='src/(achievements|ascension|challenges|character|combat|core|deep|dungeon|enhancement|fishing|god_items|haven|history|items|loom|power_cores|stormglass|ui|utils|vessel|zones)/|src/(main|fixtures)\.rs|main_helpers/(achievements|character_screens|chrono_surge|overlay|scene|update)\.rs'

check() { # <what> <minimum> <files to skip> <cargo target flags...>
    local what=$1 min=$2 skip=$3
    shift 3
    echo "Coverage of $what (at least $min% of lines):"
    cargo llvm-cov "$@" --summary-only --quiet --ignore-filename-regex "($skip)" --fail-under-lines "$min"
}

case "${1:-all}" in
    lib) check "game logic" "$LIB_MIN" "$LIB_SKIP" --lib ;;
    bin) check "input and saving" "$BIN_MIN" "$BIN_SKIP" --bin quest ;;
    all) "$0" lib && "$0" bin ;;
    *) echo "usage: coverage-check.sh [lib|bin]" >&2; exit 2 ;;
esac
