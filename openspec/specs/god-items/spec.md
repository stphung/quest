# God Items

## Purpose

Asprika, Sleipnir and Megingjord are fixed artifacts from Norse mythology. Each combines attributes, an XP Gain affix and a combat passive. Sleipnir also shortens three kinds of timers. Only the debug menu can create these items.

## Requirements

### Requirement: God rarity

The game SHALL reserve God (Mythic) rarity for God Items and label it “God”. The rarity order SHALL be Common < Magic < Rare < Epic < Legendary < God.

#### Scenario: God outranks Legendary

- **WHEN** the rarity of a God Item is compared against a Legendary item
- **THEN** the God Item ranks higher (God is the maximum rarity, one step above Legendary)

#### Scenario: God rarity display label

- **WHEN** a God Item's rarity is rendered
- **THEN** it is labeled "God" while the other labels remain Common, Magic, Rare, Epic and Legendary

### Requirement: Slots, attributes and XP Gain

The game SHALL provide exactly three God Items, each at item level 100 and the maximum tier T9 with a single +40% XP Gain affix. Attributes and XP Gain follow [`items`](../items/spec.md).

#### Scenario: Asprika identity

- **WHEN** Asprika is created
- **THEN** it fits the Armor slot and gives +40 Constitution and +20 Wisdom

#### Scenario: Sleipnir identity

- **WHEN** Sleipnir is created
- **THEN** it fits the Boots slot and gives +40 Dexterity and +20 Wisdom

#### Scenario: Megingjord identity

- **WHEN** Megingjord is created
- **THEN** it fits the Ring slot and gives +40 Strength and +20 Constitution

### Requirement: Divine Bulwark reduces incoming damage

Asprika’s unique combat passive SHALL reduce damage after defense by 30%, plus the Damage Reduction from Storm Sigils. A hit SHALL still deal at least 1 damage (see [`combat`](../combat/spec.md)).

#### Scenario: Divine Bulwark reduces damage after defense

- **WHEN** the hero wears Asprika and has no other damage reduction
- **THEN** the post-defense damage is multiplied by (1 − 0.30) and floored at a minimum of 1

#### Scenario: Divine Bulwark stacks with a sigil

- **WHEN** the hero wears Asprika and has 5% Damage Reduction from Storm Sigils
- **THEN** post-defense damage is multiplied by (1 − 0.35) with a minimum hit of 1

### Requirement: Windborne speeds up attacks

Sleipnir’s unique combat passive SHALL add 100 percentage points to the attack speed bonus from affixes and Storm Sigils. The attack interval uses the combined speed (see [`combat`](../combat/spec.md)).

#### Scenario: Windborne speeds up attacks

- **WHEN** Sleipnir is equipped and nothing else raises the player's attack speed
- **THEN** the 1.5-second attack interval falls to 0.75 seconds and the hero attacks every 8 combat ticks

#### Scenario: Windborne stacks with other speed bonuses

- **WHEN** the hero wears Sleipnir and affixes and Storm Sigils add another 25% attack speed
- **THEN** the attack interval is about 0.67 seconds (1.5 ÷ 2.25) and the hero attacks every 7 combat ticks

### Requirement: Giant’s Might increases base damage

Megingjord’s unique combat passive SHALL raise base damage by 150%. The Haven Armory and Storm Sigil damage bonuses then multiply that result together in a separate step (see [`combat`](../combat/spec.md)).

#### Scenario: Giant's Might amplifies damage early

- **WHEN** the player's outgoing damage is computed while Megingjord is equipped
- **THEN** base damage is multiplied by (1 + 1.50) at the early-damage stage, before subsequent percentage damage bonuses

### Requirement: Sleipnir shortens recovery, movement and fishing

Sleipnir SHALL shorten three waits. Swiftstrider adds 50 percentage points to Storm Sigil Regen Delay reduction before applying the Haven Bedroom bonus. Swiftfoot halves [`dungeon`](../dungeon/spec.md) movement thresholds. NimbleHands halves [`fishing`](../fishing/spec.md) phase timers after the combined Garden and sigil reduction, except for each session’s first cast. Asprika and Megingjord grant no timer reductions.

#### Scenario: Sleipnir grants all three timer reductions

- **WHEN** Sleipnir is equipped
- **THEN** it supplies a 50% reduction to HP recovery time, dungeon movement and fishing timers after the first cast

#### Scenario: Sleipnir alone halves the usual waits

- **WHEN** Sleipnir is equipped and nothing else shortens these timers
- **THEN** the recovery threshold falls from 2.5 to 1.25 seconds and recovery ends on the 13th combat tick
- **AND** entering a new room takes 13 movement ticks and crossing a cleared one takes 4

#### Scenario: Asprika and Megingjord grant no timer reductions

- **WHEN** Asprika or Megingjord is equipped
- **THEN** no regen, dungeon-speed, or fishing bonus is contributed by that item

#### Scenario: The first cast keeps its full duration

- **WHEN** a hero wearing Sleipnir finds a fishing spot with a 10-tick first cast and no other fishing bonuses
- **THEN** the first cast takes 10 ticks
- **AND** a later cast rolled at 10 ticks takes 5

### Requirement: Equip all three items together

All three items SHALL fit at the same time in Armor, Boots and Ring. Each SHALL grant its attributes, XP Gain, combat passive and any timer reductions only while equipped. The effects of all equipped God Items SHALL apply together.

#### Scenario: All three equipped at once

- **WHEN** Asprika, Sleipnir, and Megingjord are all equipped
- **THEN** Divine Bulwark, Windborne, Giant's Might, Sleipnir’s three timer reductions, all attributes and all three XP Gain affixes apply together

#### Scenario: Only equipped God Items count

- **WHEN** Megingjord is the only God Item equipped
- **THEN** Giant's Might applies, while the damage taken, the attack speed, and the regen, dungeon, and fishing timers do not change

### Requirement: Protect equipped God Items from ordinary drops

Automatic equipment changes SHALL keep an equipped God Item against any lower rarity, even if the incoming item has a higher power score. An incoming God Item SHALL always fit its slot (see [`items`](../items/spec.md)).

#### Scenario: Higher-power Legendary cannot displace a God Item

- **WHEN** the game compares a Legendary with a higher intrinsic power score to an equipped God Item
- **THEN** the God Item is kept and the incoming item is not equipped

### Requirement: Keep a God Item through prestige with the Vault

Prestige SHALL clear a God Item like any other equipped item unless the player preserves its slot with the Haven Vault (see [`haven`](../haven/spec.md)). A lost God Item SHALL NOT come back on its own.

#### Scenario: God Item left out of the Vault

- **WHEN** a hero wearing Sleipnir prestiges and keeps only the Weapon with the Vault
- **THEN** Sleipnir is gone and the Boots slot is empty

#### Scenario: God Item kept by the Vault

- **WHEN** a hero wearing Sleipnir prestiges and keeps the Boots with the Vault
- **THEN** the hero starts the new run at level 1 with Sleipnir equipped

### Requirement: Soulforge enhancements scale attributes and XP Gain

The Soulforge level of a slot SHALL scale the attributes and the XP Gain affix of the God Item in it, like those of any other item (see [`enhancement`](../enhancement/spec.md)). It SHALL NOT change the God Item's combat passive or its non-combat bonuses.

#### Scenario: Megingjord in a +10 slot

- **WHEN** Megingjord is equipped in a Ring slot at +10 (2.50x)
- **THEN** it gives +100 Strength, +50 Constitution, and +100% XP Gain (40% × 2.50), and Giant's Might stays at 150%

### Requirement: God Items outscore every ordinary drop

Base power SHALL use Zone 50’s drop level (500) and T9 for every God Item regardless of its own level or tier. This affects only scoring. For roll quality, each passive SHALL count as one extra affix (Divine Bulwark as Damage Reduction, Windborne as Attack Speed, Giant’s Might as Damage). Each is measured against its affix maximum at the item’s own level. It can exceed a perfect roll, but total roll quality SHALL be capped at 1.

#### Scenario: God Items outscore every drop

- **WHEN** the three God Items are scored
- **THEN** Asprika scores 2304, Megingjord 2564, and Sleipnir 2600, all above the 1733 of a perfect Zone 50 T9 Legendary

#### Scenario: God Item from a save without a tier

- **WHEN** a God Item saved before tiers existed loads with the default tier T1
- **THEN** its power score is still above every possible drop

### Requirement: Forge God Items in debug mode

Only a dedicated forge action in the `--debug` menu SHALL create a God Item. No drop, discovery roll or player unlock can produce one. Forging SHALL replace whatever occupies the slot immediately, unless the same God Item is already equipped. In that case the game SHALL refuse to forge another. Debug play saves no hero progress, so newly forged items disappear when the game closes.

#### Scenario: No God Item in normal play

- **WHEN** the game is started without `--debug`
- **THEN** no action grants a new God Item

#### Scenario: Forging equips the God Item directly

- **WHEN** a God Item's forge action is invoked and that item is not already equipped
- **THEN** the God Item is created and placed into its slot (Asprika → Armor, Sleipnir → Boots, Megingjord → Ring)
- **AND** the item that was in the slot is gone

#### Scenario: Forging an already-equipped God Item is refused

- **WHEN** a God Item's forge action is invoked while that same God Item is already equipped in its slot
- **THEN** the action makes no change and reports that the item is already equipped
