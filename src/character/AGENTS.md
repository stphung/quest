# Characters and prestige

Start with [roster rules](../../openspec/specs/character-roster/spec.md), [progression](../../openspec/specs/character-progression/spec.md) or [save compatibility](../../openspec/specs/persistence/spec.md).

- [CharacterManager](manager.rs) [lists heroes](persistence.rs) and distinguishes heroes from account files by header. A visible header can mask a failed full load. Check [name collisions](name_validation.rs) on creation and rename. Write every save, including new files, through [write_save_file](../core/save_file.rs). Preserve the old file on failure and check offline time after reload.
- In [prestige actions](prestige_actions.rs), check eligibility before confirmation. Exercise both normal reset and Vault preservation. Respect account progress, retained character fields and the Deep reset hook. Change benefits in [combat bonuses](combat_bonuses.rs) or [tiers](tiers.rs) and show them in [confirmation](../ui/prestige_confirm.rs).
- For an attribute, update [Attributes and enumeration](attributes.rs), [calculation](calculation.rs), [level distribution and caps](../core/xp.rs), item bonuses and scoring, and the stats panel.

**Verify** with `cargo test --test character_tests --test save_compat_tests`. Test a failed write, an old hero and a prestige with kept gear. Run progression checks for balance changes.
