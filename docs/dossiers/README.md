# System Dossiers

Living design-understanding documents, one per game system, refreshed
manually as systems change.

A dossier is the refreshable answer to "what is this system, how does it
interrelate, how is it balanced, and is it fun". It is written from the
player's side, its facts are checked against the specs and the code, and its
balance claims come from simulator runs.
Each carries a `Last refreshed: <date> @ <sha>` header so refreshes can diff
against what landed since.

Dossiers' factual sections (Mechanics & Constants, Interrelations) are in
`doc-audit`'s scope, so stale facts surface in doc audits and get re-verified
by `meta-audit` transitively. Judgment sections (Balance Evidence, Fun
Assessment) are dated snapshots that need a manual refresh, not caught by the
audits.

Dossiers complement, not replace:
- `openspec/specs/` — the source of truth for what a system *does* now
- `openspec/changes/archive/` — point-in-time design intent per shipped change
  (what a system was *meant* to be, with its proposal/design/tasks)
- `docs/decisions.md` — the log of resolved design decisions
- `src/<module>/AGENTS.md` — implementation-eye documentation for developers
