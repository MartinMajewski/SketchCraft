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

```
┌──────────────────────────────────────────────────────────────┐
│ ◆ SketchCraft  [Project A ×] [Project B ×] [+]   lib.rs      │  project tabs
├──────────────────────────────────────────────────────────────┤
│ Sketch Constrain Modify Pattern Arrange Export   ribbon.rs   │  ribbon: category → groups → tools
│ [Line][Rect][Circle]… │ [Select][Construction]               │
├────────────┬───────────────────────────────────┬─────────────┤
│ Layers     │                                   │ Properties  │
│ layers.rs  │      sheet + grid + entities      │ properties.rs│
│ 👁 🔒 tree │           canvas.rs               │ geometry,   │
│            │                                   │ style, cons.│
├────────────┴───────────────────────────────────┴─────────────┤
│ Pages [P1][P2][+] │ − 76% + Fit 100% │ Grid 5mm Snap… │ X Y  │  page_strip.rs
└──────────────────────────────────────────────────────────────┘
```

- `theme.rs`: all colour tokens (dark theme), applied once to egui `Visuals`.
- State: `SketchApp { tabs: Vec<Tab>, active, ribbon }`; each `Tab` owns its `Project`, current page, selection and `View` (camera + grid/snap settings).
- Canvas camera: model mm, y up; `zoom` = screen points per mm. Scroll pans, pinch / Cmd+scroll zooms around the cursor, middle/right drag pans, click selects (Select tool).
