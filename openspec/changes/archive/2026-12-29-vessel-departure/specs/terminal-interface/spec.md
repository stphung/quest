## MODIFIED Requirements

### Requirement: Open each screen with one key

The main view SHALL accept the shortcuts below in either letter case. A key with an unmet condition does nothing. If the browser cannot start, W SHALL show the wiki address until Esc.

#### Scenario: Main view shortcuts

- **WHEN** the main view has focus
- **THEN** each key has the following effect when its condition holds

| Key | Opens | When |
|---|---|---|
| P | The question before a prestige (see [`character-progression`](../character-progression/spec.md)) | The hero has the level for the next rank |
| H | The Haven | It is discovered |
| S | The Soulforge | It is discovered |
| G | The Stormglass Exchange | The hero has discovered Stormglass |
| D | The Deep | It is discovered |
| L | The Loom | It is discovered |
| U | The Ascension dialog | See [`ascension`](../ascension/spec.md) |
| V | The Vessel | The signal is found (see [`vessel`](../vessel/spec.md)) |
| Tab | The challenge menu | At least one challenge is waiting |
| A | The achievements | Always |
| W | The wiki, in the web browser | Always |
| ! | The bug report (see [`diagnostics`](../diagnostics/spec.md)) | Always |
| Esc | Return to the roster or confirm leaving with challenges waiting (see [`character-roster`](../character-roster/spec.md)) | Always |

#### Scenario: Loom not discovered yet

- **WHEN** the player presses L before the Loom is discovered
- **THEN** nothing opens

#### Scenario: Wiki without a web browser

- **WHEN** the player presses W on a computer where no web browser can be started
- **THEN** the address of the wiki is shown until the player presses Esc

### Requirement: Name the keys in the main view

Hints SHALL omit undiscovered systems, flag a possible prestige and, when shown, include Deep mission status and the unread achievement count. A hidden shortcut still works. Use one line in the small layout and two in the others. Hide main-view shortcuts while the challenge menu or a minigame owns the keys.

#### Scenario: Where the hints appear

- **WHEN** the player changes terminal size
- **THEN** the layout determines which hints appear outside the footer or are omitted

| Layout | Keys left out of the hints |
|---|---|
| Small | All but Esc, P, and ! |
| Medium | Tab |
| Large and extra large | None. Tab stands with the notice about waiting challenges. V also stands with the hero's Prestige Rank |

#### Scenario: Key without a hint

- **WHEN** the player presses A in a 40x16 terminal
- **THEN** the achievements open, although the bottom line does not name the key

#### Scenario: New system

- **WHEN** the hero discovers the Haven in an 80x30 terminal
- **THEN** the bottom of the main view names H from then on
