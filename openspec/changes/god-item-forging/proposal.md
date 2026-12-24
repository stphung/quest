# God Item Forging

> **Status: proposal for issue #235.** Every product choice below is a recommendation awaiting the owner's decision. The delta specs describe the recommended set. If a decision changes, update them before implementing.

## Why

The three god items (Asprika, Sleipnir, Megingjord) are finished except that no player can get one. Only the debug menu creates them, and debug mode disables saving. PR #236 removed the first attempt at tracking because it was unused code with no agreed design, and left discovery and forging to #235.

An equipped god item is also lost on prestige unless a Vault slot saves it, so an unlock without a persistence rule would hand out an item that disappears hours later.

## Decisions for the owner

| # | Question | Recommendation | Main alternative | What the player notices |
|---|---|---|---|---|
| 1 | Requirements | Keep the original three. Master wins must be in three **different** games | Spread them over Zones 11, 20 and 30 | Sleipnir and Megingjord arrive before the Zone 10 boss, while they are strongest. Spreading them out delivers them when a good Legendary is nearly as strong |
| 2 | Forge cost | 50 Prestige Ranks each, as originally designed | Free once the requirement is met | Forging is a real choice against Haven and the Soulforge, and the lower rank limits which zones the next run can reach. Free forging hands veterans up to three items at once |
| 3 | Forge flow | A second tab in the Soulforge | Storm Forge in Haven | One key (`S`) shows progress and forges. The Storm Forge would lock all three behind Vault, War Room and 25 more ranks |
| 4 | Prestige | Permanent. Worn god items stay worn and use no Vault slot | Must be saved in the Vault | No accidental loss. With all three worn, Vault Tier 3 keeps the entire loadout |
| 5 | Account or character | Account-wide: forge once, every hero can wear it | Each hero pays its own 50 ranks | A new hero starts about three times faster |
| 6 | Unequipping | Yes, free and lossless. The replaced item is set aside and comes back | Locked on once equipped | Late-game players can wear a better Legendary without destroying either item |
| 7 | Asprika's strength | Ship it unchanged here, and settle a buff in its own change before release | Hold Asprika back until it is buffed | Asprika alone currently makes a hero about 4–8% *slower* at killing. Its removed +100% Offline XP bonus is the natural fix |

Evidence and reasoning are in `design.md`.

## What Changes

- A god item is **ready** when its requirement is met, and existing accounts qualify retroactively:
  - **Asprika**: one completed Expanse cycle.
  - **Sleipnir**: Master wins in three different challenge games, plus any slot having reached +7.
  - **Megingjord**: any slot having reached +9.
- The Soulforge gains a God Items tab showing progress, forging, and wear/take-off controls.
- Forging costs 50 Prestige Ranks, is account-wide and permanent, and records a `GodItemForged` Time Vault snapshot.
- Prestige keeps worn god items without using Vault slots.
- Wearing a god item sets the displaced item aside. Taking it off restores that item.
- Three achievements (254 → 257) record ownership, following the Stormbreaker precedent, so there is no new save file.
- A hero already wearing a god item the account does not own is granted ownership on load.
- The simulator can forge and wear god items, so CI covers balance with them in play.

## Non-goals

- God item stats, passives and new god items. Decision 7 needs a separate change.
- The ⚡ power score. #618 pins god items to the top of the scale. This change only displays `Item::power()`.
- A general inventory. Only the single item displaced from a god item's slot is set aside.
- God items affecting the Act 2 voyage, or Temple Trials (#98) as a discovery route.
- Fixing Time Vault and cloud reload for the Deep and Loom (#828).

## Balance / progression impact

Wearing all three raised kills by about 2.2x in a 60-hour run from P0, and brought the first Expanse cycle forward from 42–49 hours to 33–35 hours. That run gives the hero the items from the first tick, so it is an upper bound. Sleipnir accounts for most of it. The effect fades with depth: at Zone 50 with +10 slots, each item loses to a good Legendary slightly more often than it wins.

No existing constant changes. The `--check-progression` scenarios stay as they are and gain one with god items.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `god-items`: requirements, forging, ownership, wearing, prestige, and adoption of existing items.
- `enhancement`: the God Items tab in the Soulforge.
- `haven`: worn god items do not count against the Vault.
- `character-progression`: prestige no longer wipes worn god items.
- `persistence`: where ownership and set-aside items are stored.
- `achievements`: three forging achievements, 254 → 257.

## Impact

- Code: `src/god_items/`, `src/enhancement/types.rs`, `src/input/{soulforge_input,prestige_input}.rs`, `src/ui/{soulforge_scene,soulforge_slots,haven_scene}.rs`, `src/character/{prestige_actions,manager,persistence}.rs`, `src/core/{game_state,game_state_serde}.rs`, `src/achievements/`, `src/main_helpers/`, `src/utils/debug_menu.rs`, `src/bin/simulator/`.
- Saves: one new defaulted character field and three new achievement ids. No migration.
- Depends on #618 only for the ⚡ number shown in the tab.
