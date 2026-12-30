# Vessel and Voyage

Read the relevant [Act 2 requirements](../../openspec/specs/vessel-act2/spec.md). Keep [ACT2_ENABLED](mod.rs) false in committed builds. Set `QUEST_ACT2=1` **before** starting a preview or test process. The switch is cached.

- Record signal discovery regardless of the switch. While disabled, hide entry, hotkeys and prompts. Keep locked achievement teasers visible and unearnable. Check launch eligibility and the single irreversible spend together. An interrupted [transition](transition.rs) restarts without charging again.
- [VoyageState::tick](voyage.rs) must produce identical state after one long absence or many small steps. Preserve seeded weather, nights and the arrival time cutoff. Skip normal hero catch-up at sea. Keep a [route](route.rs) affordable after drift recovery and block departure until required choices resolve.
- Settle threats on arrival and apply the stored outcome in the scene once. Only `ThornsTake` permanently loses a soul. Preserve chapter endings, arrival letters and explicit jump confirmation. Check full-frame panels on small terminals and use [render_page and render_window](../ui/voyage_scene.rs) to keep keys visible.
- Save the voyage, colony and hero before delivery achievements. Check observation after each tick and persistence of queued achievement pages.

## Recovery

Use [open_crossing](recovery.rs) to distinguish missing and damaged files. Keep saves keyed by character ID across renames and remove them with the hero. Before writing, preserve unreadable data with a unique non-JSON backup suffix. Give new saved fields compatible defaults. Recover a missing colony from landfall where allowed. Never reopen a completed era.

**Verify** the [Vessel checks](../../scripts/README.md#vessel-checks), including the default switch, flag-on tests, snapshots and simulator. Exercise interrupted launch, repeated arrival, old saves and damaged-file recovery.
