# Architecture

Layered Cargo workspace, modelled on SolidCraft's layout (`crates/*` by layer, `apps/*` as thin binaries) at a fraction of its size. Layers are added when a spec needs them.

| Layer | Crate | Role |
|---|---|---|
| L0 | `crates/geom` (`sketchcraft-geom`) | `Point`, `Rect`, display `Unit`s; distances. No deps. |
| L1 | `crates/sketch` (`sketchcraft-sketch`) | `Entity` (point, line, circle, arc, polygon), `Constraint`; picking distance, bounds. **The constraint solver goes here.** |
| L2 | `crates/doc` (`sketchcraft-doc`) | `Project` → `Page` → `Layer` → `Item` (entity + style + constraints); picking, extents; sample content. |
| L3 | *(planned)* `crates/io` | SVG / DXF / DWG / PDF export and import. |
| L4 | *(planned)* `crates/engine` | Commands, undo/redo, session ("everything is a command", as in SolidCraft). |
| L5 | `crates/ui-egui` (`sketchcraft-ui-egui`) | The egui front end. |
| app | `apps/sketchcraft` | `main.rs`: window + `SketchApp`. |

## UI layout (`crates/ui-egui/src`)

The canvas fills the window below the project tab bar. All other parts are floating cards on the canvas (spec 002, FR-019 to FR-025).

```
┌──────────────────────────────────────────────────────────────────┐
│ ◆ SketchCraft  [Project A ×] [Project B ×] [+]          lib.rs   │ project tab bar
├──────────────────────────────────────────────────────────────────┤
│ ╭──────────╮ ╭─────────────────────────────────────────────────╮ │
│ │△Sketching│ │ Sketch  Analyse  [Text]            [Search ⌘K]  │ │ workspace card + ribbon card
│ │    ▾     │ │ [Line][Rect][Circle][Arc] │ [Trim]… │ …         │ │ ribbon.rs, search.rs
│ ╰──────────╯ │   Draw ▾      Modify ▾     Constrain ▾  Align ▾  │ │
│              ╰─────────────────────────────────────────────────╯ │
│ ╭ Layers  ⠿ ╮                                 ╭ Properties ⠿ ╮   │ side cards
│ │ layers.rs │    sheet + grid + entities      │ properties.rs│   │
│ ╰───────────╯         canvas.rs               ╰──────────────╯   │
│ ╭──────────────────────────────────────────────────────────────╮ │
│ │ Pages [P1][P2][+] │ − 76% + Fit │ Grid 5 mm Snap │ X Y        │ │ page strip card, page_strip.rs
│ ╰──────────────────────────────────────────────────────────────╯ │
└──────────────────────────────────────────────────────────────────┘
```

- `catalogue.rs`: the command catalogue as constant data. A workspace has tabs, a tab has categories, and a category has commands. Unit tests check the content rules (spec 002, FR-026 to FR-035).
- `ribbon.rs`: `RibbonState` (workspace, last tab of each workspace, contextual tab, active tool, pins) and the ribbon UI. `RibbonPrefs` is saved with eframe persistence. A category is a set of ribbon commands. "Group" is only a tree group in the layers panel.
- `search.rs`: the command search with its rank (`Cmd/Ctrl+K` or `S`).
- `cards.rs`: `card_layout` gives the card rectangles with one gap. `card_frame` gives the card look. Menus and popups get the same look from `theme.rs`.
- `theme.rs`: all colour and card tokens (dark theme), applied one time to egui `Visuals`.
- State: `SketchApp { tabs: Vec<Tab>, active, ribbon, ribbon_height }`. Each `Tab` has its `Project`, current page, selection and `View` (camera, grid and snap settings).
- Canvas camera: model mm, y up. `zoom` = screen points per mm. Scroll pans. Pinch or Cmd+scroll zooms around the cursor. Middle or right drag pans. With no active tool, a click selects and a right-click opens the context menu. The canvas gets the pointer input in the gaps between the cards.
