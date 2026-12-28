# Released game findings from #939

Checked against c830e259. The numbers below are the audit IDs. All cloud checks use local repositories in disposable folders.

| IDs | Disposition | Evidence |
| --- | --- | --- |
| 30, 31, 32 | Fixed | Shared pre-crit hit and incoming damage calculations. Fight tests cover Ascension, damage bonuses, defense, critical chance and compact numbers. Reviewed 80×30 and wider snapshots. |
| 33, 34 | Fixed | Kill XP includes equipped attributes and account bonuses. The next-rank hint describes rank eligibility. |
| 35, 36 | Fixed | Region and pattern notices show zone gates and price the next Ascension. Snapshots cover 40×16 and 80×40. |
| 37 | Fixed | The prestige dialog includes the zone reset, fishing and available Vault slots. Both choices fit at 40×16. |
| 38, 39 | Fixed | Challenge screens hide unrelated hints. In-play messages accept their advertised keys. Replays cover H, S, G, D, L, U, A and achievement sections. |
| 40, 41 | Fixed | Zone 10 is named in the ticker. Fishing and dungeon snapshots omit the waiting overworld boss. |
| 42 | Already addressed | #940 separated the Haven and sigil credits. |
| 44, 45 | Fixed | The ticker calls the fish Uncommon. Input replays cover a passive rank during both prestige confirmations. |
| 47, 48 | Fixed | Haven achievements exclude Storm Forge in the description. Soul Tithe explains the missing PR. |
| 50 | Fixed | A discovery just before payment previously reduced the roll below three choices. The confirmation now rechecks eligibility and the pick avoids duplicate challenges. |
| 51 | Fixed | #940 corrected the amount. Deep screens now identify full-success rewards. |
| 52 | Already addressed | The current forecast shares resolution odds. Added tests for no full success below 75% and explicit numeric chances. A live Breakthrough showed no full success at 14/25 and 90% at 30/25. |
| 53, 54, 55, 56 | Fixed | Deep reports reflect actual outcomes, familiarity and mercenary levels. Deploy distinguishes recommendations and the guild shows the price. Reviewed Deep snapshots. Result tests cover the Enter hint with one and five mercenaries and injury and level text at 40 columns. |
| 57, 58, 59, 60 | Fixed | Infrastructure descriptions and Watchtower limits match their effects. Input replays cover cancellation and squad limits. |
| 61, 62, 63 | Fixed | Power Core countdown uses the remaining seconds. Layer views distinguish the frontier from cleared and unreached layers. |
| 64, 65 | Fixed | Achievement descriptions specify clearing a layer or succeeding on a Breakthrough. |
| 67, 68, 71, 72, 73 | Fixed | The build flow shows shortages, cancellation and the absolute capacity limit. Upgrade time identifies stopped production. A pattern at 99.9% lacks a completion checkmark. |
| 75 | Fixed | Go had prior work in #940. Full-width boards and compact controls cover the remaining games. Verified 80×30 Chess, Rune, Containment, Serpent, Sigil Surge and Sigil Matrix in the running game. The control row spans both panels when the board column is too narrow. |
| 76, 77, 78 | Fixed | Rune hints describe sorted feedback. Small boards show the forfeit confirmation. Vault Warden warns that R loses with no restarts left, preserving the rule. |
| 79, 80, 81 | Fixed | Result tests cover the player passing in Go, Chess draws and a Rune forfeit before guessing. |
| 83 | Fixed | Apprentice seed 5227 generated an already solved board. Redraw without reducing scramble difficulty. |
| 84, 85, 86 | Fixed | Offline levels reach achievements immediately. The browser uses local time and accepts both angle brackets during play. |
| 88, 89 | Fixed | Manual uploads snapshot first on both entry paths. Tests check local remote contents, index lock refusal, failed writes for all six files, and background save completion. A blocked achievements file in a running game left the save clock unchanged and showed the ticker warning. |
| 90, 91, 92, 94, 97, 99 | Fixed | Vault dialogs and snapshots describe linking, loading a branch, deletion scope and conflicts. The active branch omits the switch action. |
| 95, 96, 100 | Fixed | Typing tests cover sanitized collisions and case-only renames. Reserved malformed account files stay out of the roster. A selected damaged hero remains visible and only offers deletion. |
| 98 | Fixed | A disposable command that accepts input then exits with failure now reports a clipboard error. |
| 66, 70 | Fixed separately | #957 removed the one-hour claim. #956 explains the starting extractor and how to unlock missing sources. |
| 43, 74, 82 | Fixed separately | #960 explains the seven-day offline XP cap. #958 corrects four Loom stories. #959 clarifies that Sigil Matrix mistakes carry no penalty. |
| 93 | Fixed | Snapshot labels identify one hero when recorded. Restore warns that it replaces all heroes and shared progress, including at 40×16 and for unnamed snapshots. A two-hero restore test checks both levels and shared progress through another save. |
| 46, 49, 87 | Fixed separately | #965 distinguishes Haven rooms from bonus highlights. #961 shows the Stormglass payout on a failed enhancement. #962 includes dungeon Elites in the Boss Hunter description. |
| 69 | Tracked separately | The Loom mentions the Vessel at 125,000 PR and says it is ready at 250,000 PR. While launch is disabled, the wording depends on whether the story should foreshadow it. Leave that choice to the narrative owner. |
| 101–126 | Deferred | Act II remains disabled and on hold under #734. No held god-item work under #235. |

## Mission selection follow-up

If the offer changes while the player picks a squad, Deploy asks them to choose again. Replays cover a price change and a different mission at the same price and position. On the old handler the second case returned `NeedsSave`. Now it returns `Continue`, keeps the Marks and squad available and launches only after a fresh selection.

## Save reliability follow-up

A blocked `achievements.json` used to send the player to the roster with a snapshot containing only the hero. A failed exit save now reports the error, keeps the hero and pending challenges in play and holds any queued milestone until a complete save succeeds. Tests block each of the six files in turn. In disposable games at 40×16 and 120×40, retrying after removing the obstruction recorded both the hero and achievements, including progress made after the failure.
