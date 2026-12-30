# Archived changes

The record of why Quest is built the way it is. What each system does now is in
[`openspec/specs/`](../../specs/). Read these for the reasons behind it.

There are two kinds of folder here:

- **Dated folders** (`2026-*`) are changes made with OpenSpec. Each has a `proposal.md`, a
  `design.md`, the spec changes it made and its build plan.
- **The other 82** were put together from the 187 design and plan documents that existed
  before OpenSpec. `design.md` holds the original text, and `proposal.md` says which
  capability it belongs to. Each big system is one folder with many documents in its
  `design.md`, such as `the-deep/`, `the-vessel-act2/` and `loom/`.

**Never delete a `design.md` or `proposal.md` here.** Build plans (`tasks.md`) can go once
their change has shipped. The plans of the 82 older folders were removed on 2026-12-24, and
their last versions are in commit
[`4f2134f`](https://github.com/stphung/quest/tree/4f2134f/openspec/changes/archive).

OpenSpec does not list or validate these changes. Older documents name files that have since
moved or gone. Where one names a `CLAUDE.md`, read the `AGENTS.md` in the same folder. The
main decisions are collected in [`docs/decisions.md`](../../../docs/decisions.md).

## Index by capability

### Across capabilities

- [`2026-12-26-keep-screen-promises/`](2026-12-26-keep-screen-promises/) makes 29 promises on the screens true, in combat, the Loom, the Deep, challenges and the Haven.
- [`2026-12-26-document-shipped-game-rules/`](2026-12-26-document-shipped-game-rules/) covers all 25 capabilities, including large ranks, save timestamps, combat displays and challenge results.

### `achievements`

- [`2026-07-14-achievement-browser-acts/`](2026-07-14-achievement-browser-acts/)
- [`2026-07-14-act2-collection-achievements/`](2026-07-14-act2-collection-achievements/)
- [`achievement-new-badges/`](achievement-new-badges/)
- [`character-titles/`](character-titles/)
- [`extended-combat-milestones/`](extended-combat-milestones/)
- [`fishing-dungeon-milestones/`](fishing-dungeon-milestones/)
- [`sys-arch-2-analysis/`](sys-arch-2-analysis/)

### `challenges`

- [`chess-minigame/`](chess-minigame/)
- [`flappy-bird/`](flappy-bird/)
- [`go-challenge/`](go-challenge/)
- [`gomoku/`](gomoku/)
- [`minesweeper/`](minesweeper/)
- [`minesweeper-visuals/`](minesweeper-visuals/)
- [`nine-mens-morris/`](nine-mens-morris/)
- [`rune-deciphering/`](rune-deciphering/)
- [`runic-lights/`](runic-lights/)
- [`shard-fusion/`](shard-fusion/)
- [`snake-challenge/`](snake-challenge/)
- [`vault-warden/`](vault-warden/)

### `character-progression`

- [`character-system/`](character-system/)
- [`prestige-multiplier-rebalance/`](prestige-multiplier-rebalance/)
- [`stat-system/`](stat-system/)

### `combat`

- [`3d-ascii-combat/`](3d-ascii-combat/)
- [`combat-balance/`](combat-balance/)
- [`combat-fitness/`](combat-fitness/)
- [`monster-graphics-ux-spec/`](monster-graphics-ux-spec/)

### `deep`

- [`the-deep/`](the-deep/)

### `enhancement`

- [`enhancement-system/`](enhancement-system/)
- [`soulforge-scene-fx/`](soulforge-scene-fx/)

### `fishing`

- [`fishing-scene-atmosphere/`](fishing-scene-atmosphere/)
- [`fishing-system/`](fishing-system/)
- [`halfblock-fishing-boat/`](halfblock-fishing-boat/)
- [`sys-arch-1-analysis/`](sys-arch-1-analysis/)

### `game-loop`

- [`decoupled-timers/`](decoupled-timers/)
- [`improve-time-estimates/`](improve-time-estimates/)

### `god-items`

- [`god-items/`](god-items/)
- [`sleipnir-speed-bonuses/`](sleipnir-speed-bonuses/)

### `haven`

- [`haven/`](haven/)
- [`haven-scene-fx/`](haven-scene-fx/)

### `items`

- [`2026-12-24-item-power-roll-quality/`](2026-12-24-item-power-roll-quality/)
- [`auto-equip-power/`](auto-equip-power/)
- [`item-power/`](item-power/)
- [`item-system/`](item-system/)
- [`item-tier-system/`](item-tier-system/)
- [`legacy-runes/`](legacy-runes/)

### `loom`

- [`loom/`](loom/)

### `stormglass`

- [`chrono-surge-mission-acceleration/`](chrono-surge-mission-acceleration/)
- [`sigil-matrix/`](sigil-matrix/)
- [`sigil-panel-layout/`](sigil-panel-layout/)
- [`sigil-roll-animation/`](sigil-roll-animation/)
- [`sigils-in-equipment/`](sigils-in-equipment/)
- [`storm-leviathan-timing/`](storm-leviathan-timing/)

### `time-vault`

- [`2026-12-29-remove-time-vault/`](2026-12-29-remove-time-vault/) retires timelines and GitHub sync while preserving local saves.
- [`cloud-sync/`](cloud-sync/)
- [`git-history-persistence/`](git-history-persistence/)
- [`time-vault-ux/`](time-vault-ux/)
- [`vault-remember-picks/`](vault-remember-picks/)

### `vessel-act2`

- [`2026-07-05-act2-dock-wormhole-crossing/`](2026-07-05-act2-dock-wormhole-crossing/)
- [`2026-07-12-act2-era-pacing-3mo/`](2026-07-12-act2-era-pacing-3mo/)
- [`2026-07-12-act2-release-hardening/`](2026-07-12-act2-release-hardening/)
- [`2026-07-13-act2-era-epilogue/`](2026-07-13-act2-era-epilogue/)
- [`2026-07-13-act2-release-polish/`](2026-07-13-act2-release-polish/)
- [`the-vessel-act2/`](the-vessel-act2/)

### `zones`

- [`fracture-zone-backgrounds/`](fracture-zone-backgrounds/)
- [`postgame-zones/`](postgame-zones/)
- [`six-fracture-chapters/`](six-fracture-chapters/)
- [`zone-background-scenes/`](zone-background-scenes/)
- [`zone-progression/`](zone-progression/)
- [`zone-system/`](zone-system/)

### Tooling, interface and architecture

- [`auto-update/`](auto-update/)
- [`balance-simulator/`](balance-simulator/)
- [`balance-tuning/`](balance-tuning/)
- [`credits-screen/`](credits-screen/)
- [`debug-menu/`](debug-menu/)
- [`debug-menu-character-tab/`](debug-menu-character-tab/)
- [`debug-menu-shortening-mockups/`](debug-menu-shortening-mockups/)
- [`loot-ticker/`](loot-ticker/)
- [`meta-audit-skill/`](meta-audit-skill/)
- [`pat-update-flow/`](pat-update-flow/)
- [`perf-audit-skill/`](perf-audit-skill/)
- [`pr-checks/`](pr-checks/)
- [`responsive-ui/`](responsive-ui/)
- [`scaffold-wiring/`](scaffold-wiring/)
- [`structural-overhaul/`](structural-overhaul/)
- [`terminal-idle-rpg/`](terminal-idle-rpg/)
- [`ticker-m-s-only/`](ticker-m-s-only/)
- [`ticker-slo-speed/`](ticker-slo-speed/)
- [`title-screen-stats/`](title-screen-stats/)
- [`unified-right-panel/`](unified-right-panel/)
- [`unified-status-strip/`](unified-status-strip/)
- [`wiki-link-feature/`](wiki-link-feature/)
