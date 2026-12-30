# Quest

Quest is a Rust idle RPG. The library owns gameplay. The terminal app draws frames, handles input and writes saves. Act I ends when the player watches the Vessel leave. Nothing follows it yet.

## Start here

1. Use a feature worktree. On a new checkout or missing dependency, follow [quest-bootstrap](.agents/skills/quest-bootstrap/SKILL.md) to install tools, run `make setup` and verify an isolated game. See [development commands and module map](README.md#development).
2. For non-trivial work, read the affected [capability specs](openspec/README.md) first. Follow the [OpenSpec workflow](openspec/README.md#working-from-specs) to propose or revise, implement, verify and archive the change. Use `openspec-explore` for read-only investigation.
3. Read `src/<module>/AGENTS.md` before changing each module, even if your client did not load it. Follow its links to the deciding code and tests. For the main loop start with [core](src/core/AGENTS.md), [input](src/input/AGENTS.md), [UI](src/ui/AGENTS.md) or [session handling](src/main_helpers/AGENTS.md).

## Keep one source for each rule

Trace behavior from the spec to the Rust function. Keep exact values in the owning spec and code. Resolve disagreements by checking intent. Mark deferred bugs as [known gaps](openspec/README.md#keeping-the-specs-true) and remove the note when fixed. Follow the [design records policy](docs/README.md#where-does-this-doc-go). Never delete archived proposals or designs.

- Pass the tick's seeded RNG through gameplay. Keep rendering read-only and deterministic. Use the UI clock.
- Preserve every existing save. Test with an isolated `QUEST_DIR` and [fixtures](.agents/skills/drive-game/SKILL.md). Never modify the compatibility corpus to make a test pass.
- For other clients, check their reviewed Quest revision first. Rust decides progression, eligibility, timing, costs, spending, rewards, balance and saves. Expose the smallest reusable typed query. Never mutate state to predict an answer, parse UI text or duplicate a rule in a client.
- A missing display field belongs in the bridge. Layout, labels and navigation belong in the client. Test and merge Rust changes here first, review any pin update separately, then wire the frame and UI. Name the source function in review and compare the query to actual gameplay at boundaries.

## Verify and deliver

Run the [targeted checks](scripts/README.md#checks-by-change) for everything touched. Exercise real behavior and review snapshot diffs before accepting them. Run `make check` before every push. Report skips. Use `make check-full` for missing tools kept under `target/`.

Consult [agent tools](scripts/README.md#agent-tools) for skills and hooks. A [named audit](scripts/README.md#audit-permissions) authorizes shipping its fixes. Otherwise use `ship` only on explicit request. Ordinary merges to main trigger the [existing release workflow](scripts/README.md#ci-and-releases), including changes destined for Unreal.
