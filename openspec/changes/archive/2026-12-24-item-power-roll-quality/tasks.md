# Tasks — Item Power From Base and Roll Quality

## 1. Score

- [x] 1.1 Pin the generator's seeded output, then extract its ranges, scaling and rounding into shared functions
- [x] 1.2 Replace the weighted sum with base power × roll quality; remove the affix weights
- [x] 1.3 Pin god items to the top of the scale and count passives as oversized affixes
- [x] 1.4 Size the Vault screen's power column to its contents

## 2. Tests

- [x] 2.1 Tier order, bounded luck, median by zone, god item ceiling, reference items
- [x] 2.2 Unknown affixes, out-of-range values, malformed items

## 3. Verification + docs

- [x] 3.1 Item tests, reviewed snapshot diffs, full `cargo test`, fmt, clippy
- [x] 3.2 Progression check, and simulator comparison on the same seeds
- [x] 3.3 `src/items/CLAUDE.md`, `docs/decisions.md`, dossier, spec sync and archive
