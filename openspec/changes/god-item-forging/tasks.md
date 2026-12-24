# Tasks: God Item Forging

Each numbered section is one mergeable pull request that leaves the game working. Players see nothing new until section 5. Section 1 can start before #618. Section 5 should follow #618 so the ⚡ shown is final.

## 0. Before starting

- [ ] 0.1 Get the owner's answers to decisions 1–7 in `proposal.md` and update the delta specs to match

## 1. Requirements and ownership (no visible change)

- [ ] 1.1 Add `src/god_items/progress.rs`: requirement progress, ready and owned checks, all computed from `Achievements`; restore `GOD_ITEM_FORGE_COST = 50`
- [ ] 1.2 Add `AsprikaForged`, `SleipnirForged`, `MegingjordForged` (Progression, 100 points); bump `VARIANT_COUNT` to 257; update count tests and re-bless achievement browser snapshots
- [ ] 1.3 Grant ownership of any worn, unowned god item after character load, Time Vault restore and cloud reload, once both hero and account state are current
- [ ] 1.4 Remove the unused `TickResult::god_items_changed` and the orphan comment in `src/main.rs`
- [ ] 1.5 Tests: each requirement just below and at its threshold; repeat Master wins in one game count once; a lost Soulforge level keeps progress; `act1systems.json` gains Megingjord ownership; the v1 `achievements.json` still loads

## 2. Prestige keeps worn god items

- [ ] 2.1 Keep worn god items in `perform_prestige`, so every caller gets the rule
- [ ] 2.2 Vault input and screen: show god item slots as kept and unselectable, limit picks to ordinary items worn, skip god item slots in remembered selections
- [ ] 2.3 Tests: prestige with no Vault and with Tiers 1–3; three god items at Tier 3 need no "unused slots" confirmation; ordinary items still wiped; bonuses correct on the first tick after prestige

## 3. Wear and take off

- [ ] 3.1 Add the defaulted set-aside field to the character save and `GameState`; clear it on prestige
- [ ] 3.2 Add wear and take-off functions that move the displaced item in and out and mark derived stats for recalculation
- [ ] 3.3 Tests: round trip returns the identical item; empty slot stays empty; auto-equip fills the slot after removal and never re-wears the god item; older saves load with nothing set aside

## 4. Forge action

- [ ] 4.1 Add a forge function that checks ready, unowned and 50 ranks, then spends, unlocks and wears; change nothing on failure
- [ ] 4.2 Point the debug menu at the same function without requirements or cost, and make `fixtures::equip_god_item` reuse the wear function
- [ ] 4.3 Tests: exact cost; 49 ranks refused; second forge refused; Time Vault restore to before a forge returns ranks and removes ownership, and restoring forward brings both back

## 5. Soulforge tab (feature goes live)

- [ ] 5.1 Add the God Items tab, `Tab` switching and selection to `SoulforgeUiState` and `soulforge_input.rs`; return `NeedsSaveAllWithEvent(SaveEvent::GodItemForged(..))` on forge and a save on wear or take-off
- [ ] 5.2 Render progress, detail, stat comparison, and a confirmation showing the rank after paying and the highest zone the next prestige would allow
- [ ] 5.3 Add the ready marker on the Soulforge key, the combat-log line when a requirement is met, and the forge celebration
- [ ] 5.4 Tests: input replay for switch, forge, cancel, wear and take off, asserting each `InputResult`; overlay snapshots for locked, ready, unaffordable, owned and worn at each size tier; screenshots with `drive-game`

## 6. Balance

- [ ] 6.1 Add `--god-items` and strategy forging to the simulator, with the no-item run as baseline
- [ ] 6.2 Add the god item scenario to `--check-progression` and the seeded value-by-zone test
- [ ] 6.3 Run `balance-sim` with god items off and on and record the results in this change
- [ ] 6.4 Open the Asprika balance change (decision 7) with those results, to land before release

## 7. Docs and close-out

- [ ] 7.1 Update `CLAUDE.md` files for god_items, enhancement, haven, character, items, achievements and core, plus root "Key Constants"
- [ ] 7.2 Add a `docs/decisions.md` entry covering PR #236's removal and the decisions made here; refresh the god item notes in `docs/dossiers/act1-ascent.md`
- [ ] 7.3 Run the targeted commands in `design.md` for each area, then `make check`
