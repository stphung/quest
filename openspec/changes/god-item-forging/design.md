# Design: God Item Forging

## Context

What the code does today:

- `perform_prestige` (`src/character/prestige_actions.rs`) replaces equipment with an empty set. `perform_prestige_with_vault` puts back the slots picked in the Vault.
- There is no inventory. Anything displaced from a slot is gone.
- `auto_equip_if_better` (`src/items/scoring.rs`) never replaces a Mythic item with a lower rarity.
- Prestige Rank is per hero and is also currency. Haven, Soulforge levels and achievements are account-wide.
- Stormbreaker is the closest precedent. Its ownership *is* the `TheStormbreaker` achievement, and `haven_input.rs` spends the ranks and unlocks it.
- `SaveEvent::GodItemForged` exists and nothing emits it. `TickResult::god_items_changed` is read in two places and never set.

**History.** PR #236 removed 806 lines of milestone tracking and `god_items.json` as unused, deferring the flow to #235. Its body and the archived `god-items` design are the only record: `docs/decisions.md` has no entry on god item acquisition or on that removal. The last task adds one. The removed code already required three *distinct* Master game types, and priced each forge at 50 Prestige Ranks.

## Evidence

Measured on 2026-12-24 at commit `8b4f777`, with the repo's simulator plus a throwaway copy that equips god items. Task 6.1 makes the pace runs repeatable.

### When each requirement is reached

| Requirement | Finding | Verdict |
|---|---|---|
| Soulforge +7, any slot | About 21 ranks at best play (22 by Soul Tithe, 35 expected by gambling). The Soulforge itself needs P15, then about 2 hours on average at P15 or 0.3 at P25 | Easy, and any Megingjord owner has already done it |
| Soulforge +9, any slot | 132 ranks by Soul Tithe, about 350 expected by gambling | A real but reachable spend |
| Three Master wins | One challenge appears about every 2 hours from P1 and the player picks the difficulty. There are 14 games | The only skill gate. A player who ignores minigames never gets Sleipnir |
| One Expanse cycle | 42–49 hours in the simulator from P0, **with Stormbreaker given for free** | Close behind entering Zone 11. The real gate is Stormbreaker |

**Rank income.** The simulator's "optimal" player earned a cumulative 21 ranks by hour 4–5, 71 by hour 15–17, and 181 (a +9 plus one forge) by hour 46–48. That player first *held* P15 at hour 37, because Haven absorbs ranks as fast as they arrive. So Sleipnir is roughly a day-two or day-three item in simulated online time, and Megingjord follows a day or more later, depending on what the player gives up.

**Asprika is last by a wide margin.** The Expanse needs Stormbreaker, which needs fishing rank 40. Ranks 30 to 40 take 676,000 fish. A P25 hero with a maxed Haven caught 2,400–4,600 fish in 24 simulated hours, which puts fishing alone at roughly 150–280 days online. Challenge rewards of +1 or +2 fishing ranks are the practical route: 5–10 wins in the games that give them. Sleipnir's fishing bonus raises the daily catch to 5,300–6,800, so it is most useful *before* Stormbreaker.

This gap is an existing pacing question: `docs/decisions.md` targets Stormbreaker at 2–4 weeks. This change does not alter it.

**Nothing is impossible or accidental.** The Expanse cycle is automatic for anyone in Zone 12 or beyond, since Deep discovery comes from the same boss. Players past Zone 11 will usually find Asprika ready on their first launch.

### How much the bonuses matter by zone

God item compared with the best of ten Legendary drops for that slot, using the game's stat code. Median of 201 rolls. "Wins" is how often the god item gives the higher combined damage and survival.

| Item | Zone 10, +0 | Zone 30, +0 | Zone 50, +0 | Zone 50, +10 | Wins: Z10 +0 / Z30 +0 / Z50 +10 |
|---|---|---|---|---|---|
| Megingjord, damage | 2.42x | 1.77x | 1.24x | 0.95x | 100% / 89% / 45% |
| Sleipnir, damage | 1.66x | 1.40x | 1.39x | 0.93x | 99% / 73% / 43% |
| Asprika, effective HP | 1.41x | 1.33x | 1.37x | 1.33x | 90% / 56% / 44% |
| Asprika, damage | 0.88x | 0.78x | 0.83x | 0.57x | |

Three effects cause the decline:

1. Drops scale with zone, up to 17.3x base values. God items stay at item level 100.
2. Soulforge levels multiply attributes and affixes but not god item passives, so a +10 slot favours Legendaries.
3. Giant's Might multiplies only base damage. Flat damage from Prestige Rank is added afterwards and dominates in Loom zones.

XP is the exception. The +40% XP affix *is* scaled by the slot, so at Zone 50 each item still gives about 1.3x XP at +0 and 1.8x or more at +10.

*Assumptions:* hero attributes, rank and Ascension per zone are estimates (Zone 50 uses 450 in each attribute, P50,000, Ascension X). Haven damage, crit and double strike are at maximum. Defense is left out, which slightly understates Sleipnir and overstates Asprika.

### Effect on pace

Simulated 60-hour runs with items worn from the first tick and kept through prestige. An upper bound, because no player has them at P0.

| Worn | Kills, P0 optimal (3 seeds) | Kills, P200 speedrun (2 seeds) | First Expanse cycle, P0 |
|---|---|---|---|
| None | 46,300–47,300 | 64,000–66,700 | 42–49 h |
| Asprika | **−6% to −8%** | **−4% to −6%** | 41–50 h |
| Megingjord | +17% to +25% | +2% to +8% | 39–40 h |
| Sleipnir | +69% to +84% | +56% to +63% | 37–44 h |
| All three | +118% to +127% | +79% to +83% | 33–35 h |

All three also raised prestiges from 68–70 to 98–99 and fish from about 10,000 to 23,000 in the P0 runs. Highest zone barely moved in either set, because Prestige Rank and Deep layers gate zones, not combat power. A brand-new hero without a strategy went from about 700 kills and level 43 in two hours to about 2,200 kills and level 68.

*Limits:* the simulator awards challenges on a timer, compresses Deep and Loom progress, applies Soulforge levels for free, and never reached the Loom zones here. Zones 31–50 rest on the stat comparison only.

## Goals / Non-Goals

**Goals:** a player can see, earn, forge, wear and remove each god item; nothing earned is lost by accident; existing saves load unchanged; CI covers balance with god items.

**Non-Goals:** changing god item stats, the ⚡ formula (#618), or adding an inventory.

## Decisions

### D1. Requirements: keep the original three

- **Asprika:** `BeyondInfinity` unlocked.
- **Sleipnir:** at least three `*Master` challenge achievements unlocked, and `SoulforgeSavant` (+7) unlocked.
- **Megingjord:** `SoulforgeGrandmaster` (+9) unlocked.

All are permanent account records, so losing a Soulforge level later does not undo progress, and existing players get full credit.

*Main alternative:* one item at each of Zones 11, 20 and 30. It spreads rewards across 50 zones, but the table shows Megingjord falling from 2.42x to 1.77x damage by Zone 30, and later requirements only make sense with stats that scale.

*Consequence:* the unlock order is Sleipnir, Megingjord, Asprika. +7 adds little on its own, so Master wins are Sleipnir's real test.

*Counting repeat wins in one game* was rejected. Saves record only which games were beaten at Master, so a win counter would start at zero for everyone.

### D2. Cost: 50 Prestige Ranks each

This is the original price. It is about 12–15 hours of simulated income, and it competes with Ascension I (35) and Soulforge levels.

*Main alternative:* free. Veterans would claim up to three items on first launch with no choice to make.

*Consequence:* spending ranks lowers the hero's rank-based bonuses. Zones already unlocked stay open until the next prestige, which recalculates access from the lower rank. That applies to every prestige-gated zone, not just the late ones: a hero who pays at P62 and prestiges at P12 starts the next run at P13, capped at Zone 6 until they climb back. Every large rank purchase already works this way. The confirmation must show the rank after paying and the highest zone the next prestige would allow.

### D3. Forge flow: a tab in the Soulforge

`S` opens the Soulforge as now. `Tab` switches between Enhance and God Items. All three requirements are visible as soon as the Soulforge is discovered, with no separate discovery roll.

Two of the three requirements are Soulforge levels, the screen already shows Prestige Rank and has forging animations, and the original design placed forging there.

*Main alternatives:* the **Storm Forge** needs both the War Room and Vault plus 25 ranks, so Sleipnir and Megingjord would wait for a room built for something else. A **separate screen** needs another key and discovery flow for three rows.

```
┌ ⚒ The Soulforge  [Prestige Ranks: 62] ────────────────────┐
│  Enhance   ▸God Items◂                             [Tab]  │
│                                                           │
│ ▶ Sleipnir     Boots of the Eight-Legged        READY     │
│   Megingjord   Belt of Giant Strength           +8 / +9   │
│   Asprika      Armor of the Æsir                0 / 1     │
│                                                           │
│   Windborne: +100% attack speed                           │
│   +40 DEX  +20 WIS  +40% XP                    ⚡ (#618)  │
│   ✓ Master wins in 3 different games   (Chess, Go, Rune)  │
│   ✓ Any slot has reached +7                               │
│   Forge: 50 Prestige Ranks (62 → 12)                      │
│                                                           │
│ [↑/↓] Select   [Enter] Forge   [Esc] Close                │
└───────────────────────────────────────────────────────────┘
```

An owned item shows `Worn` or `Not worn`, and `Enter` toggles it. The detail area then compares damage, effective HP and XP against the other item for that slot. The comparison matters because #618 pins god items to the top of ⚡, while the evidence shows a good Legendary can be better from about Zone 30.

**Notices.** Meeting a requirement adds a combat-log line, and the Soulforge key shows a marker while any item is ready and unforged. The marker is computed from current state, so nothing new is saved and returning players see it at once. Forging shows the normal achievement celebration.

**Tone.** This should feel like finishing a legend, not buying an upgrade: one strike of the hammer, no failure chance, the item's name and title alone on screen.

### D4. Prestige: permanent, outside the Vault

`perform_prestige` itself keeps any worn item with a `god_item_id`. Every caller goes through it (confirm dialog, Vault, simulator), so the rule cannot be missed on one path.

The Vault screen lists worn god items as "kept", not selectable. The most a player can pick becomes the smaller of the Vault limit and the ordinary items worn. Otherwise a hero with three god items and Vault Tier 3 could never fill five slots, and would get the "unused slots" warning every time. Remembered Vault selections skip god item slots.

*Main alternative:* god items use Vault slots. With account ownership and free re-equipping, that would cost a menu visit, not an item, so it adds chores without stakes. Re-forging each time would cost 50 ranks per cycle and nobody would use it.

*Consequence:* with all three worn, Vault Tier 2 keeps six of seven slots and Tier 3 keeps everything. A prestige then resets level and zone but no gear. The owner should be comfortable with that.

### D5. Ownership: account-wide

Forged once by any hero, wearable by every hero. The hero who forges pays.

*Main alternative:* requirements are shared but each hero pays 50 ranks. It protects the early game for second heroes, but conflicts with Stormbreaker, Haven and Soulforge levels, which are all account-wide.

*Consequence:* a second hero can wear all three at level 1 and starts about three times faster. Zone access stays gated by prestige. If that feels too fast in play, a minimum rank to wear them is a small addition.

### D6. Unequipping: free and lossless

Wearing a god item moves the displaced item into a per-hero set-aside place for that slot. Taking the god item off puts it back. If nothing was set aside, the slot is empty until the next drop.

- While a god item is worn, drops for that slot are handled as today and do not touch the set-aside item.
- Prestige clears set-aside items, as it clears ordinary equipment.
- Once a god item is off, auto-equip works normally and never puts it back on.

*Main alternatives:* **locked on**, the original design, which traps late-game players in a weaker item. **Swap without setting aside** is simpler, but trying a god item would destroy a Legendary that may have taken days to find.

### D7. Asprika needs a buff, separately

Asprika's armor slot gives up damage affixes, so it lowers kill speed in both run types. It originally granted +100% Offline XP, which is gone from the current item, and nothing replaced it.

Recommendation: ship the forge flow with Asprika unchanged, and restore Offline XP in its own balance change before release. It suits an idle game and does not add to the online speed that Sleipnir already dominates. Until then the comparison panel tells players what they are buying, and removing it is free.

*Main alternative:* hide Asprika until buffed, which leaves a visible gap in a set of three.

### D8. Storage: achievements, not a new file

Ownership is three new `AchievementId`s: `AsprikaForged`, `SleipnirForged` and `MegingjordForged` (Progression, 100 points each).

*Why:* it is how Stormbreaker works; achievements are always written, and are already reloaded after a Time Vault restore and cloud sync. A new `god_items.json` would need wiring into each reload path, which is exactly what was missed for the Deep and Loom in #828, and would be one more file whose parse failure silently wipes progress.

*Cost:* an older game build reading a newer `achievements.json` cannot parse the unknown ids and resets achievements. This is already true of every release that adds an achievement, but matters for players syncing two machines on different versions. A separate file would avoid it.

Set-aside items are a new `#[serde(default)]` field on the character save.

## Save scenarios

| Situation | Behaviour |
|---|---|
| Existing save, no god item | Loads unchanged. Progress is computed from existing achievements |
| Save wearing a god item the account does not own | Ownership is granted on load, free. The item is not removed |
| Debug-forged items | `--debug` has disabled saving since before god items existed, so these should be rare: hand-edited saves, fixtures and the committed `act1systems.json`. The same rule covers them |
| Crash between writing the hero and account files | If the hero was written first, they wear the item and paid, and the same rule restores ownership |
| Time Vault restore to before a forge | Ownership, item and the 50 ranks all roll back together |
| Restore or timeline switch to after a forge | All come back together |
| Second hero | Sees the item as owned and not worn, and can wear it at once |
| Deleting the hero who forged it | Ownership stays with the account |
| Corrupt `achievements.json` | Ownership resets with every other achievement, and returns for any item a loaded hero is wearing |

The ownership check runs after both the hero and account files are loaded, including after a restore, where the hero is currently loaded first.

## Balance test plan

1. **Simulator support.** `--god-items` equips a chosen set, and strategies forge when requirements and 50 ranks allow, paying the cost.
2. **CI scenario.** One new `--check-progression` scenario with all three worn from P0, asserting that it still progresses and that kills stay under 3x the no-item run for the same seed (observed 2.2x). Existing scenarios are untouched.
3. **Value by zone.** A seeded library test reproduces the comparison at Zones 10, 30 and 50 with wide bounds, so a later change to drops or passives that moves god items sharply fails visibly.
4. **Deep endgame.** Run the `balance-sim` skill with god items off and on, since CI runs stop well short of Zone 50.
5. **After #618.** Confirm each god item's ⚡ is above every possible drop, and that the comparison panel uses real stats, not ⚡.

If Sleipnir's pace proves too high in play, reduce Swiftstrider first: shorter recovery between fights is a likely driver of its kill gain (assumption, not isolated).

## Verification by area

| Area | Command |
|---|---|
| God items, prestige | `cargo test --test misc_tests --test character_tests --test haven_tests` |
| Achievements, saves | `cargo test --test achievement_tests --test save_compat_tests --test history_tests` |
| Input | `cargo test input::replay_tests`, asserting the returned `InputResult` |
| UI | `cargo test snapshot`, `cargo test overlay_snapshot`, then the `drive-game` skill |
| Balance | `cargo run --release --bin simulator -- --check-progression` |

## Risks

- **⚡ disagrees with real strength.** After #618 a god item always shows the highest ⚡ but can be the weaker choice late on. The comparison panel is the mitigation.
- **Mixed versions over cloud sync** can reset achievements (D8). Not new, but the stakes rise.
- **Vault Tier 3 plus three god items** removes gear loss from prestige (D4).
- **Sleipnir overshadows the others.** It gives most of the pace gain and is the earliest and cheapest.

## Assumptions

- The simulator's "optimal" profile stands in for an engaged player. Offline time is not modelled.
- Reach times are game-running hours, not calendar days.
- #618 lands as its Design 1 with god items pinned to the top.
- `BeyondInfinity` is set for every account that has completed a cycle. It is not recalculated on load, so an account missing it needs one more cycle.
