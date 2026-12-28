## MODIFIED Requirements

### Requirement: Fit a minigame into its panel

The minigame SHALL use the full width in all layouts. If the board will not fit, show the game, required panel size, available panel size and an Esc forfeit hint. The [`challenges`](../challenges/spec.md) capability defines the forfeit controls.

#### Scenario: Check the space for a board

- **WHEN** the game compares a minigame's panel to its minimum size
- **THEN** both dimensions must meet the minimum below

| Minigame | Minimum columns × rows |
|---|---|
| Chess | 46 × 23 |
| Nine Men's Morris | 27 × 16 |
| Gomoku | 31 × 18 |
| Trap Detection (Minesweeper) | 22 × 13 |
| Rune Deciphering | 26 × 10 |
| Go | 27 × 14 |
| Serpent's Path | 30 × 19 |
| Skyward Gauntlet | 30 × 12 |
| Containment Breach | 38 × 24 |
| Sigil Surge | 36 × 18 |
| Sigil Matrix | 30 × 18 |
| Shard Fusion | 56 × 19 |
| Runic Lights | (4 × grid size + 6) × (2 × grid size + 6) |
| Vault Warden | (2 × vault width + 6) × (vault height + 6), up to 66 × 23 |

#### Scenario: Chess on 80 columns

- **WHEN** a game of Chess is open in an 80x30 terminal
- **THEN** the complete board and controls appear

#### Scenario: Master Runic Lights

- **WHEN** a 6×6 board needs room in a small layout
- **THEN** the panel needs 30 columns and 18 rows
