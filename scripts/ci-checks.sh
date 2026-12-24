#!/bin/bash
# Runs the PR checks locally (`make check`, and the pre-commit hook).
# .github/workflows/ci.yml runs the same commands on every PR. The two are
# separate, so change both together.
#
# Needs only Rust. This script never installs anything: a check whose tool is
# missing is skipped and listed at the end, and GitHub still runs it on the PR.

set -e  # Exit on first error

SKIPPED=""
skip() {
    echo "⏭️  Skipped: $1"
    echo ""
    SKIPPED="$SKIPPED   - $1"$'\n'
}

echo "🔍 Running CI checks..."
echo ""

# Ask each tool for its version instead of looking for the command: rustup
# leaves a cargo-fmt command in place even when rustfmt isn't installed.
echo "📝 1/6 Checking formatting..."
if cargo fmt --version &> /dev/null; then
    cargo fmt --check
    echo "✅ Format check passed"
    echo ""
else
    skip "formatting (rustfmt is not installed)"
fi

echo "🔎 2/6 Running clippy..."
if cargo clippy --version &> /dev/null; then
    cargo clippy --all-targets --quiet -- -D warnings
    echo "✅ Clippy passed"
    echo ""
else
    skip "clippy (clippy is not installed)"
fi

echo "🧪 3/6 Running tests..."
cargo test --quiet
# Screenshot-pipeline converter and game driver (used by the drive-game skill)
if command -v python3 &> /dev/null; then
    python3 "$(dirname "$0")/ansi2html.py" --self-test
    python3 "$(dirname "$0")/drive.py" --self-test
else
    skip "game driver self-tests (python3 is not installed; GitHub doesn't run these)"
fi
# Act 2 flag-ON smoke tests: the flag_on_* tests self-skip while
# dark-shipped, so this fresh process (OnceLock caches the flag ON) is
# what actually runs them. Mirrored in .github/workflows/ci.yml (test job).
QUEST_ACT2=1 cargo test --quiet flag_on
echo "✅ Tests passed"
echo ""

echo "🎮 4/6 Running progression check (simulator)..."
cargo run --release --quiet --bin simulator -- --check-progression
# Act 2 voyage balance gate: every strategy reaches the Tree inside the
# pacing envelope. Mirrored in .github/workflows/ci.yml (balance job).
cargo run --release --quiet --bin voyage_simulator
echo "✅ Progression check passed"
echo ""

echo "🔒 5/6 Running security audit..."
if cargo audit --version &> /dev/null; then
    cargo audit --deny yanked --quiet
    echo "✅ Audit passed"
    echo ""
else
    skip "security audit (cargo-audit is not installed)"
fi

echo "📊 6/6 Checking game logic coverage (≥90% lines)..."
if cargo llvm-cov --version &> /dev/null; then
    cargo llvm-cov --lib --summary-only --quiet \
        --ignore-filename-regex "(ui/|utils/updater|utils/build_info|tick_events|history/|deep/persistence|enhancement/persistence)" \
        --fail-under-lines 90
    echo "✅ Coverage check passed"
    echo ""
else
    skip "coverage (cargo-llvm-cov is not installed)"
fi

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if [ -z "$SKIPPED" ]; then
    echo "✅ All CI checks passed!"
else
    echo "✅ Every check that ran passed. Skipped here:"
    printf '%s' "$SKIPPED"
    echo "   GitHub runs these on every PR unless noted."
fi
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
