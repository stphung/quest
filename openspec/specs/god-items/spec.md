# God Items Specification

## Purpose

God Items are three Norse-mythology-themed endgame artifacts (Asprika, Sleipnir, Megingjord) that sit at the very top of the item rarity ladder, above Epic and Legendary. Each is a fixed, hand-authored piece — not a procedural drop — that grants a powerful combat passive plus attribute bonuses and a shared experience affix, and one of them also grants a suite of non-combat quality-of-life bonuses. Because they occupy the unique God (Mythic) rarity, they are shielded from the normal auto-equip replacement logic so a stronger ordinary item can never displace them. Players cannot get one in normal play yet: only the debug menu creates them.

## Requirements

### Requirement: God Rarity Tier

The system SHALL define a God (Mythic) rarity that ranks strictly above every ordinary rarity, forming the ordering Common < Magic < Rare < Epic < Legendary < God, and SHALL reserve this rarity exclusively for God Items. The God rarity SHALL be displayed to the player with the label "God".

#### Scenario: God outranks Legendary

- **WHEN** the rarity of a God Item is compared against a Legendary item
- **THEN** the God Item ranks higher (God is the maximum rarity, one step above Legendary)

#### Scenario: God rarity display label

- **WHEN** a God Item's rarity is rendered
- **THEN** it is labeled "God" (all ordinary items use their own labels: Common, Magic, Rare, Epic, Legendary)

### Requirement: God Item Roster and Identity

The system SHALL provide exactly three God Items, each occupying a distinct equipment slot, each created at God (Mythic) rarity with item level 100 and quality tier 9 (the maximum), and each carrying a single XP Gain affix of +40%:

- **Asprika**: Armor slot; grants +40 Constitution and +20 Wisdom.
- **Sleipnir**: Boots slot; grants +40 Dexterity and +20 Wisdom.
- **Megingjord**: Ring slot; grants +40 Strength and +20 Constitution.

The attributes and the XP Gain affix act like those of any other item (see `items`, which also says which of them do nothing yet).

#### Scenario: Asprika identity

- **WHEN** Asprika is created
- **THEN** it is a God-rarity Armor with item level 100, tier 9, +40 Constitution, +20 Wisdom, and a +40% XP Gain affix

#### Scenario: Sleipnir identity

- **WHEN** Sleipnir is created
- **THEN** it is a God-rarity Boots item with item level 100, tier 9, +40 Dexterity, +20 Wisdom, and a +40% XP Gain affix

#### Scenario: Megingjord identity

- **WHEN** Megingjord is created
- **THEN** it is a God-rarity Ring with item level 100, tier 9, +40 Strength, +20 Constitution, and a +40% XP Gain affix

### Requirement: Combat Passives

Each God Item SHALL grant exactly one unique combat passive while equipped:

- **Asprika: Divine Bulwark** reduces incoming enemy damage by 30%, applied after the player's own defense is subtracted, with the resulting hit never falling below 1 damage. The Damage Reduction of Storm Sigils is added to the 30%.
- **Sleipnir: Windborne** increases the player's attack speed by 100%, shortening the effective player attack interval. It is added to the attack speed from affixes and Storm Sigils.
- **Megingjord: Giant's Might** increases the player's damage by 150%, applied as an early multiplier to base damage. The Haven Armory and the Damage of Storm Sigils then multiply the result as one separate step (see `combat`).

#### Scenario: Divine Bulwark reduces damage post-defense

- **WHEN** the player takes an enemy hit while Asprika is equipped
- **THEN** the post-defense damage is multiplied by (1 − 0.30) and floored at a minimum of 1

- **WHEN** the player also has 5% Damage Reduction from Storm Sigils
- **THEN** the post-defense damage is multiplied by (1 − 0.35) instead

#### Scenario: Windborne speeds up attacks

- **WHEN** Sleipnir is equipped and nothing else raises the player's attack speed
- **THEN** the player's attack interval is 0.75 seconds instead of 1.5

- **WHEN** affixes and Storm Sigils add another 25% attack speed
- **THEN** the interval is about 0.67 seconds (1.5 ÷ 2.25)

#### Scenario: Giant's Might amplifies damage early

- **WHEN** the player's outgoing damage is computed while Megingjord is equipped
- **THEN** base damage is multiplied by (1 + 1.50) at the early-damage stage, before subsequent percentage damage bonuses

### Requirement: Non-Combat Bonuses

Sleipnir SHALL additionally grant three non-combat quality-of-life bonuses while equipped: Swiftstrider (50% reduction to post-encounter HP regen delay), Swiftfoot (50% reduction to dungeon room movement timers), and NimbleHands (50% reduction to fishing phase timers). Swiftstrider SHALL be added to the Regen Delay reduction of Storm Sigils, and that sum SHALL multiply with the Haven Bedroom. NimbleHands SHALL multiply with the Garden (see `fishing`), and SHALL NOT shorten the first cast of a fishing session. Asprika and Megingjord SHALL grant no non-combat bonuses.

#### Scenario: Sleipnir grants all three quality-of-life bonuses

- **WHEN** Sleipnir is equipped
- **THEN** HP regen delay, dungeon movement timers, and fishing phase timers are each reduced by 50%

#### Scenario: Sleipnir alone halves the usual waits

- **WHEN** Sleipnir is equipped and nothing else shortens these timers
- **THEN** HP recovers in 1.25 seconds after a kill instead of 2.5
- **AND** the hero enters a new dungeon room after 1.25 seconds instead of 2.5, and passes through a cleared one in 0.4 instead of 0.8

#### Scenario: Asprika and Megingjord have no non-combat bonuses

- **WHEN** Asprika or Megingjord is equipped
- **THEN** no regen, dungeon-speed, or fishing bonus is contributed by that item

### Requirement: Simultaneous Equipping and Concurrent Effects

Because the three God Items occupy three different equipment slots (Armor, Boots, Ring), the system SHALL allow all three to be equipped at the same time, and SHALL apply every equipped God Item's attribute bonuses, combat passive, and non-combat bonuses concurrently. A God Item that is not equipped SHALL give nothing.

Known gap: after a hero is loaded, the combat passives and the non-combat bonuses stay off until the next level-up, equipped enemy drop, or Prestige Rank from a Power Core or the Loom.

#### Scenario: All three equipped at once

- **WHEN** Asprika, Sleipnir, and Megingjord are all equipped
- **THEN** Divine Bulwark, Windborne, Giant's Might, all three Sleipnir quality-of-life bonuses, and all attribute bonuses are all active together

#### Scenario: Only equipped God Items count

- **WHEN** Megingjord is the only God Item equipped
- **THEN** Giant's Might applies, while the damage taken, the attack speed, and the regen, dungeon, and fishing timers do not change

### Requirement: Auto-Equip Protection

The system SHALL never allow the automatic loot-equip logic to replace an equipped God (Mythic) item with an item of any lower rarity, regardless of the incoming item's power score.

#### Scenario: Higher-power Legendary cannot displace a God Item

- **WHEN** a lower-rarity item (for example a Legendary) with a higher intrinsic power score is auto-equip evaluated against a slot holding a God Item
- **THEN** the God Item is kept and the incoming item is not equipped

### Requirement: Lose a God Item on prestige unless the Vault keeps it

On prestige the system SHALL treat a God Item like any other equipped item: it is lost unless the player keeps it with the Haven Vault (see `haven`). A lost God Item SHALL NOT come back on its own.

#### Scenario: God Item left out of the Vault

- **WHEN** a hero wearing Sleipnir prestiges and keeps only the Weapon with the Vault
- **THEN** Sleipnir is gone and the Boots slot is empty

#### Scenario: God Item kept by the Vault

- **WHEN** a hero wearing Sleipnir prestiges and keeps the Boots with the Vault
- **THEN** the hero starts the new run at level 1 with Sleipnir equipped

### Requirement: Enhance a God Item's attributes but not its passives

The Soulforge level of a slot SHALL scale the attributes of the God Item in it, like those of any other item (see `enhancement`). It SHALL NOT change the God Item's combat passive or its non-combat bonuses.

#### Scenario: Megingjord in a +10 slot

- **WHEN** Megingjord is equipped in a Ring slot at +10 (2.50x)
- **THEN** it gives +100 Strength and +50 Constitution, and Giant's Might stays at 150%

### Requirement: God Items Top the Power Scale

The system SHALL score every God Item's base power at the last zone's drop level (item level 500) and tier T9, whatever item level and tier the item itself carries, so that every God Item scores above the best possible drop from any zone. A God Item's passive SHALL count toward its roll quality as one extra affix of the matching type (Divine Bulwark as Damage Reduction, Windborne as Attack Speed, Giant's Might as Damage), judged against that affix's highest roll at the God Item's own item level and allowed to exceed a perfect roll; total roll quality SHALL still be capped at 1. This SHALL affect only the power score, not the God Item's stats.

#### Scenario: God Items outscore every drop

- **WHEN** the three God Items are scored
- **THEN** Asprika scores 2304, Megingjord 2564, and Sleipnir 2600, all above the 1733 of a perfect Zone 50 T9 Legendary

#### Scenario: God Item from a save without a tier

- **WHEN** a God Item saved before tiers existed loads with the default tier T1
- **THEN** its power score is still above every possible drop

### Requirement: God Item Acquisition

The system SHALL grant a God Item only through its dedicated forge action, which creates the item and places it directly into its equipment slot; no procedural drop, discovery roll, or player-facing unlock gate produces a God Item. The forge action SHALL be offered only in the debug menu, which exists only when the game is started with `--debug`. A hero's progress is not saved in that mode, so a God Item forged there is gone when the game closes. The forge action SHALL replace whatever is in the slot, and SHALL refuse to re-create a God Item that is already equipped.

#### Scenario: No God Item in normal play

- **WHEN** the game is started without `--debug`
- **THEN** nothing the player does gives a God Item

#### Scenario: Forging equips the God Item directly

- **WHEN** a God Item's forge action is invoked and that item is not already equipped
- **THEN** the God Item is created and placed into its slot (Asprika → Armor, Sleipnir → Boots, Megingjord → Ring)
- **AND** the item that was in the slot is gone

#### Scenario: Forging an already-equipped God Item is refused

- **WHEN** a God Item's forge action is invoked while that same God Item is already equipped in its slot
- **THEN** the action makes no change and reports that the item is already equipped
