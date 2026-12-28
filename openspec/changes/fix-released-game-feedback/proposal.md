## Why

Players plan around mission odds, prices, progression gates and the state of their saves. Issue #939 identifies places where the terminal hides this information or promises a different result.

## What Changes

- Show current odds and rewards, give challenge boards enough space and align controls with prompts.
- Correct released game feedback and guard actions whose prerequisites changed during confirmation.
- Snapshot manual uploads and report successful saves only.

## Capabilities

### Modified Capabilities

- `deep` covers mission forecasts and squad selection.
- `terminal-interface` covers board space and feedback.
- `time-vault` covers manual uploads.

## Impact

Rust game, tests and affected behavioral specs. Keep balance, existing save formats and disabled content unchanged.
