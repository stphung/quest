# Haven: Delta

## MODIFIED Requirements

### Requirement: Vault Preserves Equipment Across Prestige

The Vault SHALL let the player carry a limited number of equipped items through a prestige reset, with the number of preservable items equal to the Vault's tier bonus: 1 at Tier 1, 3 at Tier 2, and 5 at Tier 3. Items not selected for preservation SHALL be cleared by prestige as normal, and the count of preservable items SHALL never exceed the Vault's current tier bonus. Worn God Items SHALL always be kept, SHALL NOT count toward the limit, and SHALL be shown as kept and not selectable. The player SHALL be warned about unused Vault slots only when an unselected ordinary item could still have been preserved.

#### Scenario: Preserve up to the Vault limit

- **WHEN** the player prestiges with a Tier 1 Vault and selects one equipped item to keep
- **THEN** that item remains equipped after prestige while all other equipment except worn God Items is cleared

#### Scenario: Higher tiers preserve more

- **WHEN** the Vault is at Tier 3
- **THEN** up to 5 equipped items may be preserved through a prestige reset

#### Scenario: God Items do not use Vault slots

- **WHEN** a hero wearing three God Items and four ordinary items prestiges with a Tier 3 Vault and selects all four ordinary items
- **THEN** the prestige proceeds without an unused-slot warning and all seven items remain equipped
