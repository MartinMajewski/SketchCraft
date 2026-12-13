# Contract: User interface changes

This feature changes the contracts of spec 002 and spec 003. Update these files in the same commit as the code:
- `specs/003-main-menu/contracts/menu-bar.md` and `crates/ui-egui/src/menu_bar.rs`
- `specs/002-ribbon-structure/contracts/command-catalogue.md` and `crates/ui-egui/src/catalogue.rs`

## Project menu (spec 003, FR-004 and FR-007 change)

| Entry | Shortcut | State |
|---|---|---|
| New | `Cmd/Ctrl+N` | enabled |
| Open… | `Cmd/Ctrl+O` | enabled (was "Coming later") |
| Open Recent ▸ | | "No recent projects" (no change) |
| — separator — | | |
| Save | `Cmd/Ctrl+S` | enabled |
| Save As… | `Cmd/Ctrl+Shift+S` | enabled |
| — separator — | | |
| Project Settings | | "Coming later" (no change) |
| — separator — | | |
| Delete Current Page | | enabled when the project has 2 or more pages |
| — separator — | | |
| Close Project | `Cmd/Ctrl+W` | enabled |

`Cmd/Ctrl+S` does not conflict with the search key `S` (spec 002), because the search key has no modifier.

## Ribbon (spec 002, FR-029 changes)

- New category rule in FR-029: *Insert*: brings geometry from a different sketch into the active sketch as an independent copy.
- Sketching workspace, Sketch tab, categories: Draw, Modify, Constrain, Align, **Insert** (5, the maximum of FR-032).

| Command | Icon | Kind | Status | Description (tooltip) | Synonyms |
|---|---|---|---|---|---|
| Insert from Sketch | `⇲` | Tool | Implemented | Insert from Other Page and Sketch | copy, import, other page |

The command is promoted (shows as a button in the category).

## Context menus

| Where | Condition | Entries |
|---|---|---|
| Canvas, on selected geometry | selection not empty | current entries, then a separator, then **Copy Sketch Geometry** (`Cmd/Ctrl+C`) |
| Canvas, on the page with no element under the pointer | always | **Paste Sketch Geometry Here** (`Cmd/Ctrl+V`). The paste goes into the active sketch. |
| Page strip, on a page tab | always | **Delete This Page**. Disabled when the project has 1 page. |

## Selection

- A click selects one element. `Shift`+click adds or removes one element. This is on the canvas and in the layers panel.
- A click on a layer name in the layers panel makes its sketch the active sketch. The active layer shows with the accent colour.

## Properties panel

- One element selected: as today. Point fields edit the shared point. A projected element shows its fields as read-only, and its state: "Projected from <layer>" or "Lost: the source is deleted".
- Constraints: each line names the other bound parts, for example "● Perpendicular — Bottom edge".
- Two or more elements selected: "N elements selected". No fields.
- Insert from Sketch tool active: the tool heading, the tooltip text, the button (Choose Page and Sketch, then Take This Sketch) and the chosen name as "<page> / <layer>". A refused choice shows: "Choose a different sketch."

## Modal windows

All modal windows use the card look of spec 002 (FR-025). Esc does the same as Cancel.

| Window | Text | Buttons |
|---|---|---|
| Delete page | "Delete the page "<name>"? The page, all its layers and all its sketches go away. You cannot undo this." | Cancel, Delete |
| Close project with changes | "Save the changes to "<name>"?" | Save, Discard, Cancel |
| Quit with changes | "These projects have changes that are not saved:" + list | Save All, Discard All, Cancel |
| Save over an older format | "This file has format version N. After the save, SketchCraft versions that only open version N cannot open it." | Cancel, Save |
| Error | The `FileError` or `SketchError` text | OK |

## Project tab bar

A project with changes shows "●" after its name. The tooltip of a saved project gives the file path.

## Theme tokens (`theme.rs`)

| Token | Use |
|---|---|
| `projected` | Projected geometry on the canvas (a violet, different from accent and constraint colours) |
| `lost` | Lost projected geometry (dim red, dashed) |
