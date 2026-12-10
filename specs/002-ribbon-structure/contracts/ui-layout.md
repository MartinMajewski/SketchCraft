# Contract: Floating window layout and ribbon interaction

**Feature**: 002-ribbon-structure. This contract gives the visible behaviour that `quickstart.md` checks.

## Window regions

```
┌──────────────────────────────────────────────────────────────────────┐
│ ◆ SketchCraft  [Project A ×] [Project B ×] [+]            full bar   │ project tab bar
├──────────────────────────────────────────────────────────────────────┤
│ ╭────────────╮ ╭──────────────────────────────────────────────────╮  │
│ │ ✎ Sketching│ │ Sketch  Analyse  [Text]                 🔍 Search │  │ workspace card + ribbon card
│ │     ▾      │ │ [Line][Rect][Circle][Arc]│[Trim]…│…│[Mirror]…      │  │
│ ╰────────────╯ │   Draw ▾       Modify ▾   Constrain ▾   Align ▾    │  │
│                ╰──────────────────────────────────────────────────╯  │
│ ╭ Layers   ⠿ ╮                                      ╭ Properties ⠿ ╮ │
│ │ …          │          canvas (sheet + grid)        │ …            │ │ side cards
│ ╰────────────╯                                      ╰──────────────╯ │
│        (canvas visible in all gaps)                                   │
│ ╭──────────────────────────────────────────────────────────────────╮ │
│ │ Pages [P1][P2][+] │ − 76% + Fit │ Grid 5 mm Snap │ X Y           │ │ page strip card
│ ╰──────────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────────┘
```

## Card rules
| Rule | Value | Requirement |
|---|---|---|
| Gap to the window edges and between cards | One token, `card_gap` (8 points at the start) | FR-020 |
| Corner radius | One token, `card_radius` | FR-020, FR-025 |
| Shadow | One token, `card_shadow` | FR-020, FR-025 |
| Fill | `card`, different from `canvas` | FR-020 |
| Workspace card height | Same as the ribbon card | FR-021 |
| Side card height | Content height. Maximum = the space between the ribbon card and the page strip card. Longer content scrolls. | FR-022 |
| Side card header | Title and a grip mark `⠿`. The grip mark has no function. | FR-023 |

## Ribbon interaction
| Input | Result | Requirement |
|---|---|---|
| Click on the workspace card | A card menu shows Sketching and Exporting, each with icon and one-line description. The current workspace has a mark. | FR-001, US4 |
| Click on a fixed tab | The tab opens. | FR-003 |
| Click on a category label (`Draw ▾`) | A card menu shows all commands of the category, with subheadings and shortcuts. Each row has a pin button. The menu ends with "Reset category". | FR-006 |
| Pointer on a command | A tooltip shows the label, the description, the shortcut and (if applicable) "Coming later". | FR-007, FR-008 |
| Click on a placeholder tool | The tool becomes active. The ribbon marks it. The canvas hint line shows "<label>: placeholder tool". | FR-009, FR-015 |
| Click on a "Coming later" command | No change. | FR-008 |
| `Escape` | The active tool stops. | FR-009 |
| `S` (no text focus) or `Cmd/Ctrl+K` | The search field gets the focus. The results show under it as a card. `Enter` starts the first result. | FR-012 |
| Right-click on a selected element (no active tool) | A card menu shows the catalogue commands for the element kind. | FR-014 |
| Pointer in a gap | The canvas gets pan, zoom, hover and click. | FR-024 |

## Size modes (FR-011)
1. All categories show labels and icons.
2. Not sufficient width: all categories show icons only.
3. Still not sufficient: the rightmost categories become one button each. The button opens the category menu.

At 960 × 600 points, all commands MUST be reachable with a maximum of 2 clicks (SC-003).
