# Implementation Plan: Data model and file operations

**Branch**: `004-datamodel-and-file-operations` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-datamodel-and-file-operations/spec.md`

## Summary

Replace the click-dummy model with a model of ids and references. A project holds pages. A page holds a layer tree. Each layer holds one sketch. A sketch holds points, elements, constraints and projections. Elements refer to shared points by id. Constraints refer to points and elements by id. The old `Entity` enum stays as the resolved geometry, so drawing, picking and bounds keep their code.

A new L3 crate `sketchcraft-io` reads and writes the project file as JSON with a format version and a chain of migration steps. The same JSON goes to the system clipboard for copy and paste. The UI gets Open, Save, Save As, a prompt for changes that are not saved, page delete, multi-selection, copy and paste, the Insert from Sketch tool and the Project tool. Spec revision 5 adds: projection of all shapes, layers that are not active as visual reference only, and a tool lock while a layer tool is active.

## Technical Context

**Language/Version**: Rust stable, edition 2024 (`rust-version` 1.95)

**Primary Dependencies**:
- Current: egui 0.37, eframe 0.37, serde 1.
- New: `serde_json` 1 (MIT OR Apache-2.0) in `sketchcraft-io`.
- New: `rfd` 0.18 (MIT), the native open and save windows, in `sketchcraft-ui-egui`. Default features (xdg-portal on Linux).

**Storage**: One JSON file for each project, extension `.sketchcraft`. Atomic save: write a temporary file in the same folder, then rename it. Ribbon preferences stay in eframe persistence.

**Testing**: `cargo test --workspace`. Unit tests in each crate. Fixture files of each format version in `crates/io/tests/fixtures/`. Manual checks in `quickstart.md`.

**Target Platform**: macOS, Windows, Linux desktop. L0 to L2 stay wasm-friendly (no file system, no threads).

**Project Type**: desktop application (Cargo workspace)

**Performance Goals**: Save and open of 10 000 elements in less than 1 s (SC-005). Target, not a spec criterion: pick and edit on a page with 10 000 elements stay in one frame (16 ms). Linear lists are fast enough for this size.

**Constraints**: Never crash (no `unwrap`, `expect`, `panic!`). A failed operation leaves the project unchanged. File and clipboard text are hostile input. Files of a newer format version are refused.

**Scale/Scope**: 8 user stories, 71 requirements. 1 new crate. Rewrite of `sketch` and `doc`. Changes in 8 of the 11 UI modules.

## Constitution Check

*Gate before Phase 0, checked again after Phase 1.*

| Principle | Result |
|---|---|
| I. Precision | Pass. All lengths stay f64 millimetres, y up. Projections copy exact positions. JSON writes f64 with round-trip precision (serde_json default). |
| II. Spec before code | Pass. Spec revision 5 is approved. Branch name agrees with the spec folder. |
| III. Layered workspace | Pass. New L3 crate `io` because this spec needs it (the constitution allows layers "when a spec needs them"). `io` depends on `doc`. `ui-egui` depends on `io`. Nothing below L5 uses egui. L0 to L2 get only `serde` derives. |
| IV. Never crash | Pass. All operations return `Result`. Each operation checks all input before it changes the model. The file reader checks the full project after it reads it (`Project::validate`). |
| V. Tested logic, lean code | Pass. Model operations, validation, migration and file round trip get unit tests. One id type for all parts. No command engine (L4) yet. |
| VI. Clean-room | Pass. The design ideas (shared points with ids, linked geometry, format number with a migration chain) come from SolidCraft (MIT OR Apache-2.0). `ATTRIBUTION.md` gets a row. No code is copied. FreeCAD was studied only from its user documentation. New crates are MIT or Apache-2.0. `THIRD-PARTY-LICENSES.txt` is generated again. |

**Post-design check**: Pass. The design adds no violation. See Complexity Tracking for the `rfd` dependency.

## Design decisions

The full list with rationale is in [research.md](research.md), section "Decisions". The main decisions:

1. **One id type.** `Id(u64)`, unique in the full project, from a counter in the project (`Project::next_id`). Paste, insert and file load never reuse an id.
2. **Resolved geometry.** `Sketch::resolve(element) -> Entity` gives the old `Entity` with positions. Canvas, picking, bounds and extent use it with no other change.
3. **Arc by three points.** An arc refers to its centre, start and end points (counter-clockwise). The radius is the distance from the centre to the start point. The end point gives only the end angle. Thus a fillet can share its end points with lines.
4. **Projections in the target sketch.** A projection stores its source (layer id and point or element id) and owns read-only copies of the points and the element in the target sketch (D16). `Page::refresh_projections` copies the source positions. The UI calls it once for each frame for the current page.
5. **Changes that are not saved.** Each tab keeps a copy of the project as it was at the last save or open. A project has changes when it is not equal to this copy. Thus all direct edits in the panels count, with no change flag in each panel. `// shortcut: compare with a copy, change to the command engine (L4) when it exists.`
6. **Clipboard.** Copy writes the selection as JSON text to the system clipboard. `Cmd/Ctrl+V` gives an egui `Paste` event with the text. The context menu sends `ViewportCommand::RequestPaste`. Text that is not SketchCraft geometry is ignored. This changes a spec assumption (see below).
7. **Migration.** `const MIGRATIONS: &[Step]`, where entry `i` changes format `i + 1` to `i + 2`. `FORMAT_VERSION = MIGRATIONS.len() + 1`, so the two cannot disagree. Steps work on the JSON value before typed reading.
8. **Multi-selection.** Copy needs more than one element. The selection becomes a list. `Shift`+click adds or removes an element on the canvas and in the layers panel.
9. **Projection of all shapes (D16).** A projection owns a copy of the source element with its own points, in `Shape::points()` order, and copies the values (radius, sides, rotation) at each refresh.
10. **Reference-only layers (D17).** `Page::pick` takes the active layer and finds only its elements, projected ones included. `Page::hit` names the layer under the pointer for the tooltip and the underline. Other layers draw at 50 %.
11. **Tool state and lock (D18).** `RibbonState.tool` stays the one active tool, so a new tool replaces the old one (FR-071). `SketchApp.layer_tool` holds the Insert or Project state and stops when the ribbon tool changes. While it is active, the commands of FR-070 are disabled. A locked active layer disables the Sketch tab (FR-069).
12. **Project tool (D19, D20).** `ProjectTool` holds the target, the source and the picked candidates, with methods that do not use egui and have unit tests. Finish works on a clone of the page, so it changes all or nothing. One new colour token `candidate`.

**Spec change from the plan**: The spec assumption "The copy stays inside the application" changes to "The copy goes to the system clipboard as text". Reason: egui gives `Cmd/Ctrl+V` only as a paste event with clipboard text. An internal clipboard cannot get the shortcut. Side effect: copy and paste also work between two SketchCraft windows. The spec is updated in the same commit as this plan.

## Project Structure

### Documentation (this feature)

```text
specs/004-datamodel-and-file-operations/
├── spec.md
├── plan.md              # This file
├── research.md          # Prior art and decisions
├── data-model.md        # Types, fields, rules, operations
├── quickstart.md        # Manual and automatic checks
├── contracts/
│   ├── project-file.md  # File format version 1, clipboard text, migration rules
│   └── ui-changes.md    # Menu, ribbon, context menus, modal windows
├── checklists/requirements.md
└── tasks.md             # /speckit.tasks
```

### Source Code (repository root)

```text
crates/geom/src/lib.rs          # serde derives on Point and Unit
crates/sketch/src/
├── lib.rs                      # module list, re-exports
├── entity.rs                   # Entity (resolved geometry), moved from lib.rs, no change
├── model.rs                    # Id, Ids, SketchPoint, Shape, Element, Style, Sketch, operations
├── constraint.rs               # ConstraintKind (old Constraint enum), Constraint, Ref, reference table (FR-013)
└── error.rs                    # SketchError
crates/doc/src/
├── lib.rs                      # Project, Page, LayerNode, Layer, Group; pick, extent, delete_page
├── projection.rs               # project, remove, refresh, cycle check, can_project_from (all shapes)
├── validate.rs                 # Project::validate (after file load)
└── sample.rs                   # sample content, moved from lib.rs, new model
crates/io/                      # NEW L3 crate sketchcraft-io
├── Cargo.toml
├── src/lib.rs                  # FileError, open, save, to_json, from_json
├── src/migrate.rs              # FORMAT_VERSION, MIGRATIONS, migrate
├── src/clipboard.rs            # geometry_to_text, geometry_from_text
└── tests/fixtures/format-1-sample.json
crates/ui-egui/src/
├── lib.rs                      # Tab (path, saved copy, upgraded_from, selection list, active layers, hover layer), file actions, close and quit prompts, modal windows, layer_tool and lock state
├── project_tool.rs             # ProjectTool, Candidate (no egui in the state methods)
├── menu_bar.rs                 # Open, Save, Save As, Delete Current Page, enabled state
├── page_strip.rs               # page tab context menu
├── layers.rs                   # layer tree, active layer, underline, Insert and Project source choice, tool lock
├── properties.rs               # shared points, constraint references, projection state, Insert tool content
├── canvas.rs                   # resolve, projected colour, reference layers at 50 %, hover tooltip, candidate preview, multi-selection, copy and paste
├── catalogue.rs                # Insert category, Insert from Sketch and Project commands
├── ribbon.rs                   # sketch_locked state: Sketch tab disabled with a tooltip
├── page_strip.rs               # page tab context menu, tool lock
└── theme.rs                    # projected, lost and candidate tokens
docs/architecture.md            # L3 io, model diagram
specs/002-ribbon-structure/     # FR-029 Insert rule, contracts/command-catalogue.md
specs/003-main-menu/            # FR-004, FR-007, contracts/menu-bar.md
ATTRIBUTION.md, THIRD-PARTY-LICENSES.txt
```

**Structure Decision**: The current layered workspace stays. The new crate `crates/io` is L3, as `docs/architecture.md` already plans. Model code is split into modules, because `sketch` and `doc` grow by about 3 times.

## Delivery order

Each step ends with `cargo fmt`, `clippy`, `test` and a commit.

1. **US1 + US2** (P1): new model in `sketch` and `doc`, samples, UI moved to the new model. The UI looks the same (SC-001).
2. **US3** (P1): projections, sample projection, projected colour. Done before revision 5.
3. **US3 extension and reference layers** (P1, revision 5): projection of all shapes; `pick` by active layer; `hit`; dimmed layers, tooltip and underline; projected geometry selectable with Remove Projection.
4. **US8** (P1): the Insert category with the Project command, `ProjectTool`, the candidate preview, the tool lock and the locked-layer rule. The Insert category comes here; US4 adds Insert from Sketch to it.
5. **US6** (P1): `io` crate, Open, Save, Save As, prompts.
6. **US7** (P2): migration chain, newer-file refusal, older-file warning, fixture.
7. **US5** (P2): page delete.
8. **US4** (P2): copy, paste, Insert from Sketch tool (it uses the tool state and the lock of US8).
9. Polish: spec 002 and 003 documents, architecture, attribution, licences, screenshots.

## Complexity Tracking

| Item | Why needed | Simpler alternative rejected because |
|---|---|---|
| New L3 crate `io` | The file system and JSON do not belong in L2 (wasm-friendly core). | File code in `ui-egui` would mix UI and format logic and block a later command-line export. |
| `rfd` with its platform crates (about 40 new crates in `Cargo.lock`) | Native open and save windows on all three platforms. | A path text field in egui is not usable for normal users. An egui file browser crate looks foreign on macOS. |
| Layer groups in the model with no "add group" command | The user confirmed a layer tree (FR-002). Format 1 holds the tree, so no migration is needed when the group commands come. | A flat list now needs a migration step soon. |
