# Tasks: Data model and file operations

**Input**: Design documents from `specs/004-datamodel-and-file-operations/`: [spec.md](spec.md) (revision 5), [plan.md](plan.md), [research.md](research.md) (decisions D1 to D20), [data-model.md](data-model.md), [contracts/project-file.md](contracts/project-file.md), [contracts/ui-changes.md](contracts/ui-changes.md), [quickstart.md](quickstart.md)

**Tests**: Constitution V requires a unit test for new logic. The test tasks follow the test table of [quickstart.md](quickstart.md). The UI parts get the manual checks of quickstart.md.

**Format**: `- [ ] T### [P?] [US?] Description with file path`. `[P]` = the task can run in parallel (a different file, no open dependency).

**Paths**: All source paths are relative to the repository root.

**Terms**: "Active sketch" in UI text and in the spec. "Active layer" only in code (`Tab.active_layers`): the active sketch is the sketch of the active layer.

**Phase order**: The plan delivery order (plan.md, "Delivery order"): US1, US2, US3, US3 extension, US8, US6, US7, US5, US4. The spec story numbers stay. Tasks of revision 5 have the numbers T057 and up.

**After each phase**: Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Commit with `004-datamodel-and-file-operations: … (USn)`.

---

## Phase 1: Setup

**Purpose**: The new L3 crate and the dependencies.

- [X] T001 Make the crate `crates/io` (`sketchcraft-io`, description "L3: project file, format versions and clipboard text.") with `Cargo.toml` in the style of `crates/doc/Cargo.toml`, `[lints] workspace = true`, and an empty `src/lib.rs` with a `//! L3:` doc line. Add `sketchcraft-io = { path = "crates/io" }` and `serde_json = "1"` to `[workspace.dependencies]` in `Cargo.toml`.
- [X] T002 Add `serde.workspace = true` to `crates/geom/Cargo.toml`, `crates/sketch/Cargo.toml` and `crates/doc/Cargo.toml`. Add `sketchcraft-doc`, `sketchcraft-sketch`, `serde` and `serde_json` to `crates/io/Cargo.toml`. Add `sketchcraft-io.workspace = true` and `rfd = "0.18"` (research D12) to `crates/ui-egui/Cargo.toml`.
- [X] T003 Run `cargo build --workspace`, then `scripts/third-party-licenses.sh` to make `THIRD-PARTY-LICENSES.txt` again. If the script refuses a crate, stop and tell the user. Do not edit `THIRD-PARTY-LICENSES.txt` by hand.

**Checkpoint**: The workspace builds with the new crate. Commit.

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: The new model types, the samples in the new model, and the UI moved to the new model. After this phase, the application looks the same as before (SC-001).

**⚠️ CAUTION**: Do not start a user story phase before this phase is complete. The old types go away in this phase, so the workspace does not build between T005 and T011.

- [X] T004 [P] In `crates/geom/src/lib.rs`, add `serde::Serialize, serde::Deserialize` derives to `Point` and `Unit`.
- [X] T005 Split `crates/sketch/src/lib.rs` into modules (plan.md, Source Code): move `Entity` with its tests, with no change, to `crates/sketch/src/entity.rs`. Make `lib.rs` a module list with `pub use` of all public types.
- [X] T006 Make `crates/sketch/src/model.rs` with `Id`, `Ids` (`fresh`), `SketchPoint`, `Shape` (with `points()`), `Element`, `Ref`, `Projection` and `Sketch` (data-model.md, L1). Move `Style` and `Rgba` from `crates/doc/src/lib.rs` to this file, with the same default values. Add serde derives to all types (contracts/project-file.md: external enum tags, `link` and `fill` left out when `None`). Cite data-model.md `SketchPoint.link`, `Element.link`, `Shape::Circle.radius`, `Shape::Polygon.radius`, `Shape::Polygon.sides`.
- [X] T007 Make `crates/sketch/src/constraint.rs`: rename the old `Constraint` enum to `ConstraintKind` (keep `label()`), add `Constraint { id, kind, refs }` (data-model.md `Constraint.refs`, `Constraint.kind`) and `pub fn check_refs(kind, refs, sketch) -> Result<(), SketchError>` with the reference table of data-model.md. Make `crates/sketch/src/error.rs` with `SketchError` and its `Display` texts in ASD-STE100 (data-model.md, `SketchError`).
- [X] T008 In `crates/sketch/src/model.rs`, add `Sketch::point`, `Sketch::element`, `Sketch::resolve(&Element) -> Option<Entity>` (research D3, D4: arc radius from centre to start, end angle from the end point, sweep 0 becomes 360), `add_point`, `add_element` and `add_constraint`. Each checks all input before it changes the sketch (FR-014, FR-015). Cite data-model.md `SketchPoint.pos` (finite) and `Shape::Arc` (counter-clockwise). Add unit tests: resolve of each shape; refused bad values (radius ≤ 0, sides < 3, non-finite numbers).
- [X] T009 Rewrite `crates/doc/src/lib.rs` with `Project` (`ids`, `pages`), `Page` (`id`, `layers: Vec<LayerNode>`), `LayerNode`, `Layer` (with `sketch`), `Group`, `ElementRef` (data-model.md, L2; cite `Project.pages`, `Page.layers`, `Page.width_mm`, `Page.height_mm`, `Layer.sketch`). Add `Page::layers()` (depth-first, drawing order, effective visible and locked), `Page::layer_mut(id)`, `Page::pick` (skips elements with `link`, FR-059; replaced by T060) and `Page::extent` with `Sketch::resolve`. Keep `ItemRef` out; use `ElementRef`. Add serde derives.
- [X] T010 Move the sample content to `crates/doc/src/sample.rs` and build it with the new operations: shared corner points on the outline (the fillet shares its start with the Right edge end and its end with the Top edge start), and the constraint table of data-model.md "Sample content", without the projection (US3 adds it). Keep the same positions, names, styles and layer states as before. Move the tests `pick_skips_locked_and_hidden` and `extent_covers_sheet` to the new types, with the same expected results (FR-059).
- [X] T011 Move `crates/ui-egui` to the new model, with no visible change:
  - `src/lib.rs`: `Tab.selection: Vec<ElementRef>` (data-model.md `Tab.selection`); `Tab.active_layers` (research D14) with the first layer as default.
  - `src/canvas.rs`: draw each visible element of `page.layers()` with `sketch.resolve`; selection with `ElementRef`; a click replaces the selection, `Shift`+click adds or removes (contracts/ui-changes.md, Selection).
  - `src/layers.rs`: show the layer tree (groups as collapsible headers); a click on a layer name sets the active layer and shows it in `T.accent`; `Shift`+click on an element adds or removes it.
  - `src/properties.rs`: one selected element as today, with point fields that edit the shared point through `Sketch::move_point` (add it in `model.rs` now without the projected-point check; projections do not exist before US3, and T013 adds the check); arc shows Centre, Start, End and a read-only Radius; two or more selected: "N elements selected".
  - `src/page_strip.rs`: `Page::new` with a fresh id from `project.ids`.
- [X] T012 Run `cargo run -p sketchcraft`. Compare both sample pages with `specs/002-ribbon-structure/screenshot-1440.png` (SC-001). If they differ, fix the code before the next phase.

**Checkpoint**: The application looks as before, on the new model. Commit.

---

## Phase 3: User Story 1 - Connected geometry in a sketch (Priority: P1) 🎯 MVP

**Goal**: Elements share points. A corner move changes all elements at the corner. Delete removes points that nothing uses.

**Independent Test**: Move the corner point between the Bottom edge and the Right edge by 10 mm. Both edges end at the new position.

- [X] T013 [US1] In `crates/sketch/src/model.rs`, finish `move_point` (refuses projected points, data-model.md `SketchPoint.link`), add `delete_element` (removes the element, the constraints that refer to it, then the points that nothing uses, FR-009, FR-016), `delete_constraint` and `users(Ref)` (FR-017). Refuse elements with `link` (data-model.md `Element.link`).
- [X] T014 [P] [US1] Add tests in `crates/sketch/src/model.rs`: a corner move changes both lines; `users` of a shared point gives both elements; delete of one edge keeps the shared points that other elements use and removes the others; a refused delete leaves the sketch equal.
- [X] T015 [P] [US1] Add a test in `crates/doc/src/sample.rs`: the outline of the Mounting plate sample is closed (each corner point is used by exactly two elements).
- [X] T016 [US1] Run the app. Do manual check 2 of quickstart.md.

**Checkpoint**: US1 complete. Commit.

---

## Phase 4: User Story 2 - Constraints bind elements of one sketch (Priority: P1)

**Goal**: Each constraint refers to its parts. The properties panel names them. Invalid constraints are refused.

**Independent Test**: Select the Right edge. The Perpendicular constraint names the Bottom edge. Delete the Bottom edge: the Perpendicular constraint is gone.

- [X] T017 [P] [US2] Add tests in `crates/sketch/src/constraint.rs`: for each row of the reference table (data-model.md `Constraint.refs`), one accepted and one refused example; refused values (Distance < 0, Radius ≤ 0, NaN) per data-model.md `Constraint.kind`; a reference to an id that is not in the sketch.
- [X] T018 [US2] In `crates/ui-egui/src/properties.rs`, list the constraints of the selected element with `users`. Each line names the other bound parts: "● Perpendicular — Bottom edge" (contracts/ui-changes.md, Properties panel; FR-058). A point reference shows as "<element name> start", "end" or "centre".
- [X] T019 [US2] Add a test in `crates/doc/src/lib.rs` (SC-002, SC-003): 1 000 random operations with a fixed seed (a small xorshift function in the test, no new dependency): add line, add circle, add constraint with random refs, move point, delete element. After each operation, all references are valid. After each refused operation, the project is equal to a copy taken before it.
- [X] T020 [US2] Run the app. Do manual check 3 of quickstart.md.

**Checkpoint**: US2 complete. Commit.

---

## Phase 5: User Story 3 - Projected geometry (Priority: P1)

**Goal**: A sketch shows read-only, linked copies of points and lines of a different sketch on the same page.

**Independent Test**: The projected Left edge in the Holes layer follows the Left edge after a move. Its fields are read-only.

- [X] T021 [US3] Make `crates/doc/src/projection.rs` with `Page::project`, `Page::remove_projection` and `Page::refresh_projections` (data-model.md, `Page` operations and `Projection`; research D6). `project` refuses: the same layer (FR-025), a locked target layer, a cycle (depth-first search of the projection links, FR-024), a source that is not a point or a line element (data-model.md `Projection.source`; replaced by T058). `refresh_projections` ignores the visible and locked states of the source layer (spec edge cases).
- [X] T022 [US3] In `crates/doc/src/lib.rs`, add `Page::delete_layer(id)`: removes the layer and sets `lost` on projections from it in other layers (spec edge cases).
- [X] T023 [P] [US3] Add tests in `crates/doc/src/projection.rs`: the projection follows its source after `refresh_projections`; `move_point` and `delete_element` refuse projected parts; a constraint between a sketch element and a projected line is accepted; source delete sets `lost` and keeps the last position and the constraints; cycle refused; same layer refused; `remove_projection` removes the parts and their constraints and does not change the source; a hidden and locked source layer still updates its projections.
- [X] T024 [US3] Extend the random test of T019 in `crates/doc/src/lib.rs` with project, remove-projection and delete-layer operations (SC-002). After each operation, all references are valid, or the projection is marked `lost`.
- [X] T025 [US3] In `crates/doc/src/sample.rs`, add the projection of the Left edge into the Holes layer and the constraint Distance 15 (Hole A centre, projected Left edge) (data-model.md, Sample content).
- [X] T026 [P] [US3] In `crates/ui-egui/src/theme.rs`, add the tokens `projected` and `lost` (contracts/ui-changes.md, Theme tokens).
- [X] T027 [US3] In `crates/ui-egui/src/lib.rs`, call `page.refresh_projections()` for the current page at the end of each frame, after the panels. If it changed a position, call `ctx.request_repaint()`. The canvas of the next frame then shows the source and the projection together (FR-022, SC-010). In `crates/ui-egui/src/canvas.rs`, draw elements with `link` in `T.projected`, and lost ones in `T.lost` with a dash. In `crates/ui-egui/src/properties.rs`, show projected parts read-only, with "Projected from <layer>" or "Lost: the source is deleted". In `crates/ui-egui/src/layers.rs`, do not list projected elements as layer items.
- [X] T028 [US3] Run the app. Do manual checks 1 and 4 of quickstart.md.

**Checkpoint**: US3 complete. Commit.

---

## Phase 5a: US3 extension and reference layers (Priority: P1, revision 5)

**Goal**: All shapes can be projected. Only the active sketch reacts to a click; other layers are visual reference.

**Independent Test**: A projected circle follows a radius change of its source. With the Holes layer active, a click on the Top edge selects nothing, and a click on the projected Left edge selects it read-only.

- [X] T057 [US3] In `crates/sketch/src/model.rs`, change `add_projection` to take `shape: Option<&Shape>` and make a copy element of the same kind with owned points in `Shape::points()` order; change `update_projection` to copy the positions and the values (radius, sides, rotation) of the source shape (research D16). `projection_points` reads the order from the owned element.
- [X] T058 [US3] In `crates/doc/src/projection.rs`, accept any source element (FR-018, FR-019), and add `Page::can_project_from(target, source)` with the checks of `project` and no change (FR-062); `project` calls it. Change the test of the refused circle into a test for each shape kind: point, line, circle, arc, polygon and point element follow the position and the values after `refresh_projections`.
- [X] T059 [US3] In `crates/doc/src/lib.rs`, extend `refs_are_valid` of the random test: the owned element of a projection has the shape kind of its source, or the projection is lost (SC-002).
- [X] T060 [US8] In `crates/doc/src/lib.rs`, change `Page::pick(p, tol, active)` to pick only in the active layer, projected elements included (FR-064, FR-067), and add `Page::hit(p, tol, active) -> Option<(Id, String)>` (FR-065, research D17). Update the tests in `crates/doc/src/sample.rs`: with Outline active, a click on the Left edge picks it; with Holes active, the same click picks the projected Left edge, and a click on the Top edge picks nothing; `hit` gives "Outline".
- [X] T061 [US8] In `crates/ui-egui`: `src/lib.rs` adds `Tab.hover_layer`. `src/canvas.rs` picks with the active layer, draws layers that are not active at 50 %, shows the `hit` layer name as tooltip and sets `hover_layer`. `src/layers.rs` underlines `hover_layer` and the source layer of a selected projected element, or the collapsed group that holds it (`CollapsingState::is_open`); a click on an element makes its layer active (FR-064, FR-065, FR-067). Put the "which row gets the underline" choice into a function with a unit test.
- [X] T062 [US8] In `crates/ui-egui/src/lib.rs`, add the `Modal` enum with `ConfirmRemoveProjection { tab, page, layer, projection, name }` and the one function that shows the current modal window (contracts/ui-changes.md, Modal windows). In `crates/ui-egui/src/properties.rs`, add the button Remove Projection for a projected element; `Delete` on the canvas with a selected projected element does the same (FR-067). Remove calls `Page::remove_projection` and clears the selection.
- [X] T063 [US8] Run the app. Do manual checks 1, 4 and 12 of quickstart.md.

**Checkpoint**: Commit `(US3, US8)`.

---

## Phase 5b: User Story 8 - Project geometry with the Project tool (Priority: P1)

**Goal**: The Project tool in Sketch → Insert, with the candidate preview, the tool lock and the locked-layer rule.

**Independent Test**: With the Holes layer active: Project, Choose Sketch, Outline, the Corner fillet, Enter. The Holes sketch holds a projected arc; the Outline sketch does not change.

- [x] T064 [P] [US8] In `crates/ui-egui/src/theme.rs`, add the token `candidate` (research D20) and a test that it differs from `accent`, `selection`, `constraint`, `projected`, `lost` and the construction colour.
- [x] T065 [US8] In `crates/ui-egui/src/catalogue.rs`, add the category `INSERT` to the Sketch tab with the command Project (contracts/ui-changes.md, Ribbon). Update `specs/002-ribbon-structure/contracts/command-catalogue.md` and FR-029 of `specs/002-ribbon-structure/spec.md` in the same commit. Run `cargo test -p sketchcraft-ui-egui` (CLAUDE.md, Ribbon commands).
- [x] T066 [US8] Make `crates/ui-egui/src/project_tool.rs` with `ProjectTool` and `Candidate` (research D19): `start`, `choose`, `toggle`, `select_all`, `clear`, `candidates`, `candidate_at` and `finish`. No egui in these methods. Add unit tests: start refused on a locked target; choose refuses the target and a cycle; toggle; select all skips done candidates; a point inside a picked element is skipped; finish makes all projections or none (FR-068, FR-015).
- [x] T067 [US8] In `crates/ui-egui/src/lib.rs`, add `LayerTool`, `SketchApp.layer_tool`, `sync_layer_tool` and `blocked()` (research D18). In `crates/ui-egui/src/ribbon.rs`, add `sketch_locked`: while it is true, all Sketch tab commands show disabled with "The active layer is locked." (FR-069). Put the lock rules into one function `lock_reason(tool: Option<ToolKind>, active_locked, what: Guarded) -> Option<&'static str>` with a unit test for each state (FR-069, FR-070).
- [x] T068 [US8] In `crates/ui-egui/src/layers.rs`, while the Project tool waits for a source: show the target and the layers that would make a cycle dimmed with the reason as tooltip; a click on another layer calls `choose` (FR-062). While a layer tool is active: disable layer add and the lock toggles with "Stop the active tool first." (FR-070). In `crates/ui-egui/src/page_strip.rs`: disable page add and, for Project, the other page tabs, with the same tooltip.
- [x] T069 [US8] In `crates/ui-egui/src/canvas.rs`, with a chosen source: draw the source preview in place of its normal drawing (free, picked and done looks, FR-063); a click calls `toggle(candidate_at(..))`; `Enter` calls `finish`, `Escape` cancels (FR-068). In `crates/ui-egui/src/properties.rs`, show the tool content of contracts/ui-changes.md, Project tool. After finish, clear `ribbon.tool`.
- [x] T070 [US8] Run the app. Do manual checks 13 and 14 of quickstart.md. Count the clicks: a maximum of 4 and 1 key (SC-011).

**Checkpoint**: US8 complete. Commit.

---

## Phase 6: User Story 6 - Save, open and close a project (Priority: P1)

**Goal**: Save, Save As, Open, and the prompts for changes that are not saved.

**Independent Test**: Save the sample, close it, open the file. The project is equal to the saved one.

- [x] T029 [US6] Make `crates/doc/src/validate.rs` with `Project::validate()` and the six rules of contracts/project-file.md, "Rules checked after reading" (research D11; data-model.md `Project.ids`, `Project.pages`, `Page.layers`, `Page.width_mm`, `Page.height_mm`, `Projection.source_layer`). Add one test for each rule with a project that breaks it.
- [x] T030 [US6] In `crates/io/src/lib.rs`, add `FileError` with `Display` texts (data-model.md, L3), `to_json`, `from_json` (format 1 only, no migration yet), `open` (256 MiB limit) and `save` (atomic, research D10) per contracts/project-file.md. Add `Opened { project, upgraded_from }`.
- [x] T031 [P] [US6] Add tests in `crates/io/src/lib.rs`: save then open is equal for both samples (SC-004); 10 000 elements save and open in less than 1 s (SC-005); a file with `"app"` other than SketchCraft, a damaged JSON and an invalid project are refused; a save to a folder that does not exist gives an error and does not touch an old file (FR-046).
- [x] T032 [US6] In `crates/ui-egui/src/lib.rs`, add `Tab.saved`, `Tab.path`, `Tab.upgraded_from` and `Tab::changed()` (data-model.md, `Tab`; research D7, with its `shortcut:` comment). Show "●" after a changed project name and the path as tooltip (contracts/ui-changes.md, Project tab bar).
- [x] T033 [US6] In `crates/ui-egui/src/menu_bar.rs`, update the Project menu to contracts/ui-changes.md (Open enabled, Save, Save As with `Cmd/Ctrl+Shift+S`, separators; Delete Current Page comes in US5). Add the actions `Open`, `Save` and `SaveAs`. Update the menu table tests. Update `specs/003-main-menu/contracts/menu-bar.md` and FR-004, FR-007 and FR-012 of `specs/003-main-menu/spec.md` in the same commit.
- [x] T034 [US6] In `crates/ui-egui/src/lib.rs`, add the file actions with `rfd::FileDialog` and the filter `.sketchcraft` (research D12): Open (if the canonical path is already open, make that tab active, US6 scenario 6), Save (Save As when `path` is `None`), Save As. After a save or open, set `saved` to a copy of the project. Show `FileError` texts in a `Modal::Error` window.
- [x] T035 [US6] In `crates/ui-egui/src/lib.rs`, add the variants of the file windows to the `Modal` enum of T062 (contracts/ui-changes.md, Modal windows). Add the close and quit prompts (research D15): Close Project, Quit and "×" first stop an active layer tool with no change (spec edge cases); Close Project and "×" with a changed project open `ConfirmClose`; Quit and the window close button use `close_requested`, `ViewportCommand::CancelClose` and `ConfirmQuit`. After Discard All or a complete Save All, set `quit_confirmed = true` and send `ViewportCommand::Close` again; when `quit_confirmed` is true, `close_requested` does not send `CancelClose`. Include the modal in the `menu_open` guard of spec 003, so a click or Esc only closes the modal.
- [x] T036 [US6] Run the app. Do manual checks 5 and 6 of quickstart.md.

**Checkpoint**: US6 complete. Projects can be saved. Commit.

---

## Phase 7: User Story 7 - Older and newer file versions (Priority: P2)

**Goal**: The migration chain, refusal of newer files, the warning before a save over an older format.

**Independent Test**: A file with `"format": 2` is refused with both numbers. The fixture of format 1 opens.

- [x] T037 [US7] Make `crates/io/src/migrate.rs` with `Step`, `MIGRATIONS` (empty), `FORMAT_VERSION = MIGRATIONS.len() + 1` and `fn migrate(value, from, steps) -> Result<(), FileError>` (research D9). In `from_json`, read `format` first, refuse a newer format (`FileError::Newer`), apply `migrate`, and set `upgraded_from` when `format` < `FORMAT_VERSION` (contracts/project-file.md, "Format version and migration").
- [x] T038 [US7] Write the fixture `crates/io/tests/fixtures/format-1-sample.json` with `to_json(&Project::sample("Mounting plate"))`. Add a test that opens it with `include_str!` and compares it with the sample (FR-055).
- [x] T039 [P] [US7] Add tests in `crates/io/src/migrate.rs`: `migrate` with three test steps runs them in sequence from 1 to 3 and only from the file version; a step error gives `FileError::Migration` with the version; format 2 is refused with both numbers (SC-007); a missing or non-integer `format` is refused as damaged.
- [x] T040 [US7] In `crates/ui-egui/src/lib.rs`, after an open with `upgraded_from`, show the message of contracts/project-file.md. Before the first save of such a tab, show `ConfirmUpgrade` (Cancel, Save) (FR-054). A save clears `upgraded_from`.
- [x] T041 [US7] Run the app. Do manual check 7 of quickstart.md.

**Checkpoint**: US7 complete. Commit.

---

## Phase 8: User Story 5 - Delete a page (Priority: P2)

**Goal**: Delete a page from the page tab context menu or the Project menu, after a warning.

**Independent Test**: Add a page, delete it with the context menu. Cancel leaves it. With one page, both commands are disabled.

- [x] T042 [US5] In `crates/doc/src/lib.rs`, add `Project::delete_page(index) -> Result<(), SketchError>`. It refuses the last page (FR-041, data-model.md `Project.pages`). Add tests: delete works; last page refused and project equal.
- [x] T043 [US5] In `crates/ui-egui/src/menu_bar.rs`, add Delete Current Page in its own section (contracts/ui-changes.md, Project menu) and the action `DeletePage`. Change `show` so that the caller gives the enabled state of an action (disabled with 1 page, and with "Stop the active tool first." while `blocked()`, FR-070). Update the menu tests and `specs/003-main-menu/contracts/menu-bar.md` in the same commit.
- [x] T044 [US5] In `crates/ui-egui/src/page_strip.rs`, add the context menu on each page tab with Delete This Page (disabled with 1 page). Both commands open `Modal::ConfirmDeletePage` in `crates/ui-egui/src/lib.rs` (contracts/ui-changes.md text). Delete: the next page becomes current, else the previous one (US5 scenario 3). Put this choice into `fn page_after_delete(current: usize, deleted: usize, len: usize) -> usize` (a different deleted page keeps the current page) with a unit test; clear the selection. Delete This Page is disabled while `blocked()` (FR-070).
- [x] T045 [US5] Run the app. Do manual check 8 of quickstart.md. Count the clicks: a maximum of 3 (SC-009).

**Checkpoint**: US5 complete. Commit.

---

## Phase 9: User Story 4 - Copy sketch geometry to a different page (Priority: P2)

**Goal**: Copy and paste with the context menu and the shortcuts, and the Insert from Sketch tool.

**Independent Test**: Copy the outline from the Mounting plate page and paste it into the Mark layer of the Logo page. The five elements land at the source coordinates.

- [x] T046 [US4] In `crates/sketch/src/model.rs`, add `Sketch::extract(&[Id]) -> Sketch` and `Sketch::insert(ids, &Sketch) -> Result<Vec<Id>, SketchError>` (data-model.md, `Sketch` operations; FR-028 to FR-030). Add tests: coordinates stay; fresh ids; shared points stay shared; only constraints with all refs in the copy come along; projected parts do not come along; two inserts give two independent copies.
- [x] T047 [P] [US4] Make `crates/io/src/clipboard.rs` with `geometry_to_text` and `geometry_from_text` (contracts/project-file.md, Clipboard text; research D13 with its `shortcut:` comment). Add tests: round trip; other text gives `None`; a different version gives an error.
- [x] T048 [US4] In `crates/ui-egui/src/canvas.rs` and `crates/ui-egui/src/lib.rs`, add Copy Sketch Geometry to the selection context menu and Paste Sketch Geometry Here to the context menu on an empty place (contracts/ui-changes.md, Context menus). Copy: `ctx.copy_text(geometry_to_text(..))`; `Event::Copy` does the same when no text field has the focus. Paste: the context menu sends `ViewportCommand::RequestPaste`; handle `Event::Paste(text)` when no text field has the focus; insert into the active sketch; refuse a locked layer (FR-037), and disable the entry with "The active layer is locked." (FR-069); make the result the selection.
- [x] T049 [US4] In `crates/ui-egui/src/catalogue.rs`, add the command Insert from Sketch to the category `INSERT` of T065, before Project (contracts/ui-changes.md, Ribbon). Update `specs/002-ribbon-structure/contracts/command-catalogue.md` and FR-029 of `specs/002-ribbon-structure/spec.md` in the same commit. Run `cargo test -p sketchcraft-ui-egui` (CLAUDE.md, Ribbon commands).
- [x] T050 [US4] In `crates/ui-egui/src/lib.rs`, add `InsertTool` as `LayerTool::Insert` (data-model.md, `SketchApp.layer_tool`; research D18), so the tool lock of T067 and T068 applies. When the ribbon starts Insert from Sketch, set the target from the current page and active layer. In `crates/ui-egui/src/properties.rs`, show the tool content (contracts/ui-changes.md, Properties panel). In `crates/ui-egui/src/layers.rs`, while the tool waits, a click on a layer name chooses its sketch; refuse the target sketch ("Choose a different sketch."). Take This Sketch: go back to the target page and layer, `extract` all non-projected elements of the chosen sketch, `insert` them, select them, stop the tool. Esc: go back with no change. Put the state changes (start, choose, take) into methods of `InsertTool` in `crates/ui-egui/src/insert_tool.rs` that do not use egui, with unit tests in the same file. Cancel goes back to the target page in `lib.rs`.
- [x] T051 [US4] Run the app. Do manual checks 9 and 10 of quickstart.md. Count the clicks: a maximum of 5 with the context menu and 5 with the Insert tool (SC-008).

**Checkpoint**: US4 complete. Commit.

---

## Phase 10: Polish & cross-cutting concerns

- [x] T052 [P] Update `docs/architecture.md`: add L3 `crates/io` to the layer table, the model tree of data-model.md "Overview", the `Tab` state and the modal windows.
- [x] T053 [P] Add a row to `ATTRIBUTION.md`: design ideas from SolidCraft (shared points with ids, linked projected geometry, arc by centre and end points, format number with a migration step chain), MIT OR Apache-2.0, `crates/sketch`, `crates/doc`, `crates/io`.
- [x] T054 Run `scripts/third-party-licenses.sh --check`. Check `NOTICE` and `DISCLAIMER.md`: the project file is a new output that people rely on; if `DISCLAIMER.md` does not cover saved files, add one sentence.
- [x] T055 Run all checks of "Before you finish" in `CLAUDE.md`. Do manual check 11 of quickstart.md (screenshots `specs/004-datamodel-and-file-operations/screenshot-1440.png` and `screenshot-960.png`).
- [x] T056 Run `/speckit.converge`: compare the code with spec.md FR-001 to FR-071 and SC-001 to SC-012. Add a task for each gap before the merge.

---

## Dependencies & execution order

- Phase 1 → Phase 2 → all user stories.
- US1 → US2 (US2 uses `users` and `delete_element` of US1).
- US3 needs US1 (read-only checks in `move_point` and `delete_element`).
- US3 extension needs US3. US8 needs the US3 extension (`pick`, `can_project_from`, all shapes).
- US6 needs US3 (the file holds projections; `validate` checks them) and T062 (the `Modal` enum).
- US7 needs US6 (`from_json`).
- US5 needs US6 for the `Modal` enum, and the menu changes of T033.
- US4 needs US8 (the Insert category, `LayerTool` and the tool lock) and US3 (no projected parts in a copy).
- Polish after all stories.

### Parallel opportunities

- Phase 2: T004 in parallel with T005 to T007.
- US1: T014 and T015.
- US3: T023 and T026 after T021.
- US8: T064 in parallel with T065 and T066.
- US6: T031 in parallel with T032.
- US7: T039 after T037.
- US4: T047 in parallel with T046.
- Polish: T052 and T053.

### Example: US3 in parallel

```text
After T021 and T022:
  Task A: T023 tests in crates/doc/src/projection.rs
  Task B: T026 tokens in crates/ui-egui/src/theme.rs
Then T024, T025, T027, T028 in sequence.
```

## Implementation strategy

1. **MVP**: Phases 1 to 4 (US1 and US2). The model is real, the UI looks the same, constraints bind elements. Stop and show the user.
2. Then US3 (projections), the US3 extension and US8 (the Project tool), then US6 (save and open). After US6, users can keep their work.
3. Then US7, US5, US4, one phase at a time, with a commit and a short check by the user after each phase.
4. Polish and converge before the merge into `main` (local merge, no push).
