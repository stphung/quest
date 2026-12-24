# Design — Item Power From Base and Roll Quality

## Decisions

### Base power × roll quality (issue #618, Design 1)

`power = rarity base × ilvl multiplier × tier multiplier × (1 + 0.25 × roll quality)`

The 0.25 is the largest bonus that keeps tiers in order. T6 is worth 0.80 of T9, so a perfect T6 reaches 0.80 × 1.25 = 1.00, exactly the floor of a T9.

**Alternatives considered** (from the issue): normalizing affixes in place leaves the T6-over-T9 inversion and scores Asprika too low; an impact model against a reference hero is the most truthful but must track every combat formula.

### Missing affixes count as zero

The issue left affix-count luck open. Quality divides by the most rolls the rarity can have, not by the rolls present. Averaging only the rolls present would let a weak fifth affix lower an item's score, so auto-equip could reject an item that is better in every stat. The cost is that the issue's reference item B (four affixes) scores 180 where the issue's table says 184. Item D scores 1,010 against the table's 999 under either rule.

The attribute total counts as one roll, judged against three perfect boosts, which reproduces the issue's figures for A, C and E.

### God items pinned to the top (issue #618, option a)

Base power uses item level 500 and T9 for Mythic items. Pinning the tier as well as the item level matters for old saves, where a missing tier loads as T1. The pin is one match arm in `scoring::power_scale`; removing it gives option (b), god items scored at their own item level.

Passives count as oversized affixes, uncapped individually, which spreads the three between 2,304 and 2,600. Even with no rolls at all a Mythic scores 2,080, above the 1,733 ceiling for drops.

### One source for roll ranges

The generator's ranges, scaling and rounding moved into small functions that both `generate_*` and `max_*` call. A test pins the generator's output for a fixed seed, taken before the change.

### Odd items

Each roll is clamped to 0–1, unknown affixes add nothing, and an item level above 500 scores as 500. A corrupt or legacy item can therefore never leave its rarity's normal range.

## Simulator comparison

The simulator is not fully deterministic for a fixed seed, so these are means over the same seeds before and after, with the standard error of the difference.

| Run | Metric | Before | After | SE |
|---|---|---:|---:|---:|
| P0, no strategy, 2h, seeds 1–30 | Level | 43.0 | 43.0 | 0.2 |
| | Kills | 721 | 734 | 10 |
| | Minutes to Zone 2 | 18.2 | 18.4 | 1.1 |
| | Minutes to level 20 | 21.5 | 21.3 | 0.6 |
| P0, optimal, 6h, seeds 1–30 | PR earned | 29.8 | 29.5 | 0.3 |
| | Kills | 2,529 | 2,553 | 15 |
| | Retreats | 42.9 | 46.1 | 0.9 |
| P200, speedrun, 30h, seeds 1–12 | Level | 1,074 | 1,119 | 13 |
| | Kills | 32,913 | 36,302 | 537 |
| | Deaths | 1.4 | 3.3 | 1.0 |
| | Retreats | 23.4 | 40.0 | 7.7 |
| | Highest zone | 16.9 | 16.9 | 0.1 |
