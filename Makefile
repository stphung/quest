# Development helpers for Quest

# Keep this pin in sync with the generated OpenSpec skills in .agents/skills/.
# After bumping it, run make openspec-setup and then openspec update.
OPENSPEC_VERSION := 2.4.2

.PHONY: check check-full fmt lint test build audit all clean install setup openspec-setup coverage coverage-html coverage-check run

# Run the PR checks locally, skipping any whose tool isn't installed
check:
	@./scripts/ci-checks.sh

# Run every PR check. The tools go in target/check-tools, not on the machine;
# `make clean` clears them. Needs rustup.
check-full: export RUSTUP_HOME = $(CURDIR)/target/check-tools/rustup
check-full: export RUSTUP_TOOLCHAIN = stable
check-full: export PATH := $(CURDIR)/target/check-tools/bin:$(PATH)
check-full:
	@echo "Getting the check tools (kept in target/check-tools)..."
	@rustup --quiet toolchain install stable --profile minimal -c rustfmt -c clippy -c llvm-tools --no-self-update
	@cargo install --quiet --locked --root target/check-tools cargo-llvm-cov cargo-audit
	@./scripts/ci-checks.sh

# Auto-fix formatting
fmt:
	@cargo fmt

# Just run clippy
lint:
	@cargo clippy --all-targets -- -D warnings

# Just run tests
test:
	@cargo test

# Format and build
build:
	@cargo fmt
	@cargo build --all-targets

# Build release and install to ~/.local/bin (with macOS codesigning)
install:
	@cargo build --release
	@mkdir -p ~/.local/bin
	@cp target/release/quest ~/.local/bin/quest
	@if [ "$$(uname)" = "Darwin" ]; then \
		codesign -s - -f ~/.local/bin/quest; \
		echo "Installed and signed: ~/.local/bin/quest"; \
	else \
		echo "Installed: ~/.local/bin/quest"; \
	fi

# Just security audit
audit:
	@cargo audit --deny yanked

# Run the game
run:
	@cargo run

# Test coverage summary (requires: cargo install cargo-llvm-cov)
coverage:
	@cargo llvm-cov --lib --summary-only

# Test coverage HTML report (opens in browser)
coverage-html:
	@cargo llvm-cov --lib --html --open

# Enforce the coverage minimums (game logic, and input and saving)
coverage-check:
	@./scripts/coverage-check.sh

# Clean build artifacts
clean:
	@cargo clean

# Set up development environment (git hooks, OpenSpec CLI, etc.)
setup: openspec-setup
	@git config core.hooksPath scripts/hooks
	@echo "Git hooks configured. Pre-commit will now run every check in scripts/ci-checks.sh."

# Upgrade standalone copies in place. Use npm for new or npm-managed installs.
# Keep Git hook setup available if the CLI cannot be installed.
openspec-setup:
	@if [ "$$(openspec --version 2>/dev/null)" = "$(OPENSPEC_VERSION)" ]; then \
		echo "OpenSpec CLI $(OPENSPEC_VERSION) already installed."; \
		exit 0; \
	fi; \
	if openspec version --json 2>/dev/null | grep -Eq '"scope":[[:space:]]*"standalone"'; then \
		openspec install $(OPENSPEC_VERSION); \
	elif command -v npm >/dev/null 2>&1; then \
		npm install --global --engine-strict @fission-ai/openspec@$(OPENSPEC_VERSION); \
	fi; \
	if [ "$$(openspec --version 2>/dev/null)" = "$(OPENSPEC_VERSION)" ]; then \
		echo "OpenSpec CLI $(OPENSPEC_VERSION) installed."; \
	else \
		echo "Warning: OpenSpec CLI $(OPENSPEC_VERSION) is unavailable on PATH. See openspec/README.md for installation options." >&2; \
	fi

all: check
