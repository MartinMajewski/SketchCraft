# Tasks: Geometry Control Points

**Input**: Design documents from `specs/012-geometry-control-points/`

**Prerequisites**: [plan.md](plan.md) (approved 2026-12-17), [spec.md](spec.md) (approved 2026-12-17), [research.md](research.md), [data-model.md](data-model.md), [contracts/canvas-control-points.md](contracts/canvas-control-points.md) and [quickstart.md](quickstart.md)

**Organization**: The tasks are in phases in the sequence of their dependencies. Each user story phase is testable alone. All file paths start at the repository root.

**Tests**: The constitution (principle V) requires a unit test for new logic. Each implementation task names the test that it adds. Write the test first and make sure that it fails before the implementation.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: The task can run in parallel. It changes a different file and does not depend on an open task of its phase.
- **[Story]**: The user story tag (`[US1]` to `[US4]`). Only user story tasks have it.

---

## Phase 1: Setup

**Purpose**: Make sure that the branch and the baseline are correct. Add the empty L1 module.

- [x] T001 Confirm that the active branch is `012-geometry-control-points`. Run `cargo test --workspace` and confirm the 179-test baseline of `specs/012-geometry-control-points/plan.md`.
- [x] T002 Create `crates/sketch/src/control.rs` with the types `ControlKey` and `ControlPoint` of [data-model.md](data-model.md) §1. Add `mod control;` and the re-exports to `crates/sketch/src/lib.rs`. Test: none (types only); `cargo build -p sketchcraft-sketch` must pass.

---

## Phase 2: Foundational (L1, L2 and L3 model operations)

**Purpose**: Add and test the control point sets and the atomic drag in the model, before any UI work.

**CRITICAL**: Complete Phase 2 before a user story task starts.

- [x] T003 Implement `Sketch::control_points` in `crates/sketch/src/control.rs` with the key table of [data-model.md](data-model.md) §1 (`ControlKey`, `ControlPoint.pos`) and research Decision 2. Add the test `control_points_match_each_shape_set`: counts 1, 2, 2, 3 and `n + 1`, the circle point at 0 degrees, the arc end on the arc, and polygon corners equal to `Entity::polyline`.
- [x] T004 Implement `Sketch::can_drag` and `Sketch::drag_control` in `crates/sketch/src/control.rs` with the steps of [data-model.md](data-model.md) §2 and the rules of research Decisions 3 and 4. Add these tests:
  - `drag_control_applies_each_rule`: each key of each shape to 0.001 mm (spec story 3, scenarios 1 to 10).
  - `drag_control_moves_shared_points`: two lines that share a vertex, and an arc whose start and end points other lines share.
  - `drag_control_refuses_invalid_without_change`: zero line length, radius 0, an arc point at the centre, equal arc angles and a non-finite position. Each case leaves the sketch equal to its copy.
  - `drag_control_refuses_locked_projected_and_foreign_keys`: a locked element, a locked user of a shared point, a projected element and a key of a different element. `can_drag` agrees with each result.
- [x] T005 [P] Implement `Page::control_editable` and `Page::drag_control` in `crates/doc/src/lib.rs` per [data-model.md](data-model.md) §3 (`LayerView.locked`, `Element.locked`, `Element.link`) and research Decision 5. Add these tests:
  - `page_drag_control_refuses_locked_layer_and_group`: the page stays equal to its copy.
  - `page_drag_control_refreshes_projections`: a projection of the moved line in a different layer follows at once.
  - `mounting_plate_fillet_drag_keeps_edges_joined`: a drag of the `Corner fillet` start moves the `Right edge` end. The `Top edge` start stays on the arc end. `Project::validate` passes.
- [x] T006 [P] Add the test `control_drag_round_trip_keeps_format_1` in `crates/io/src/lib.rs`. Drag one control point of each shape type with `Sketch::drag_control`, save and open. The project must be equal, and `FORMAT_VERSION` must be 1 (research Decision 6).

**Checkpoint**: `cargo test -p sketchcraft-sketch -p sketchcraft-doc -p sketchcraft-io` passes.

---

## Phase 3: User Story 1 - See the control points of selected geometry (Priority: P1) — MVP

**Goal**: Show the control points of each selected, visible element of the active layer as dots with a fixed screen size.

**Independent Test**: Select a point, a line, a circle, an arc and a 6-side polygon one at a time and together. Zoom in and out. Clear the selection.

- [x] T007 [US1] Create `crates/ui-egui/src/control.rs` with `Shown` and `collect` of [data-model.md](data-model.md) §4 (FR-004, FR-005, FR-008). Add `mod control;` to `crates/ui-egui/src/lib.rs`. Add the test `collect_keeps_active_visible_selection_and_merges_shared_points`.
- [x] T008 [US1] Add `draw` to `crates/ui-egui/src/control.rs` with the editable look of [contracts/canvas-control-points.md](contracts/canvas-control-points.md) §2. Call it in `crates/ui-egui/src/canvas.rs` after the dimension label, only when no tool accepts canvas input (FR-004, FR-006, FR-007). Add these tests in `crates/ui-egui/src/canvas.rs`:
  - `control_points_show_for_the_selection_and_hide_during_a_tool`: the dot counts 1, 2, 2, 3 and 7, and zero dots with Line active or no selection.
  - `control_dot_size_stays_fixed_at_two_zooms`: the dot diameter is 8.0 screen points at both zooms (SC-002).

**Checkpoint**: User story 1 passes `cargo test -p sketchcraft-ui-egui`.

---

## Phase 4: User Story 2 - Find a control point with the pointer (Priority: P1)

**Goal**: Give the hover state, the `Grab` cursor and the `Grabbing` cursor. A press on a control point does not change the selection.

**Independent Test**: Select a line. Move onto a vertex and away. Press and release without movement. Repeat under an open menu.

- [x] T009 [US2] Add `hit` to `crates/ui-egui/src/control.rs` with the rules of [contracts/canvas-control-points.md](contracts/canvas-control-points.md) §3 (6.0-point tolerance, later wins on a tie). Add the test `hit_takes_the_nearest_and_the_top_control_point`.
- [x] T010 [US2] Show the hover look and set `egui::CursorIcon::Grab` over an editable control point in `crates/ui-egui/src/canvas.rs` (FR-010 to FR-012, research Decision 11). Block the hover state when `menu_open` is true or `hover_pos` is `None`. Add these tests in `crates/ui-egui/src/canvas.rs`:
  - `editable_control_point_shows_the_grab_cursor`: `Grab` on the vertex, `Default` away from it.
  - `open_menu_blocks_the_control_point_hover`.
- [x] T011 [US2] Add `ControlDrag` with its fields of [data-model.md](data-model.md) §4 (`ControlDrag.before`, `ControlDrag.started`, `ControlDrag.press`) to `crates/ui-egui/src/control.rs`. Add `Tab.control_drag` and `Tab::cancel_control_drag` to `crates/ui-egui/src/lib.rs`. A primary press on an editable control point creates the pressed state and sets `egui::CursorIcon::Grabbing` (FR-013). Add the test `press_and_release_without_movement_changes_nothing` in `crates/ui-egui/src/canvas.rs`. It checks the `Grabbing` cursor during the press, an unchanged page and `Tab::changed` false.
- [x] T012 [US2] Skip `crate::select` in `crates/ui-egui/src/canvas.rs` while `Tab.control_drag` is `Some` and on the frame of its release (FR-015). Add the test `press_on_a_control_point_keeps_the_selection`, also with Shift held.

**Checkpoint**: User stories 1 and 2 pass `cargo test -p sketchcraft-ui-egui`.

---

## Phase 5: User Story 3 - Grab a control point to move or transform an element (Priority: P1)

**Goal**: Move or transform the element on each frame, commit on release, cancel with `Esc` and the other cancel events.

**Independent Test**: With a 5 mm grid, drag each control point type with Snap grid on and off. Press `Esc` during one drag. Release one drag at its start position.

- [x] T013 [US3] In `crates/ui-egui/src/canvas.rs`, start the drag after more than 3.0 screen points of movement (research Decision 9). On each frame, clone `ControlDrag.before`, call `Page::drag_control` with `cursor_position` and keep the result only on `Ok`. Set `view.cursor_mm` to the drag position. Read `pointer.latest_pos()` outside the canvas. Add these tests:
  - `drag_moves_a_line_vertex_with_snap_on_and_off`: (12, 8) mm gives (10, 10) mm with snap and (12, 8) mm without snap. The page strip value agrees.
  - `drag_below_the_threshold_changes_nothing`.
  - `drag_continues_outside_the_canvas`.
  - `drag_keeps_the_last_valid_state`: a line vertex onto the opposite vertex.
  - `drag_updates_the_projection_in_the_same_frame` (FR-017, SC-004).
- [x] T014 [US3] Add the release rule of [data-model.md](data-model.md) §4 in `crates/ui-egui/src/canvas.rs` (FR-021). Add the tests `release_at_the_start_position_leaves_the_project_unchanged` and `release_commits_one_change`.
- [x] T015 [US3] In `crates/ui-egui/src/lib.rs`, consume `Esc` for an active `Tab.control_drag` before the tool stop, as for `Tab.layer_drag` (FR-022). Call `Tab::cancel_control_drag` in `Tab::show_page`, in `SketchApp::activate_project`, on a tool start, on an active layer change and when the canvas is blocked (FR-023). Add the comment `// shortcut: a save during a drag saves the drag geometry, cancel the drag first when the command engine (L4) exists.` Add these tests in `crates/ui-egui/src/lib.rs`:
  - `esc_cancels_the_control_drag_and_restores_the_change_status`: the page equals `before`, `Tab::changed` equals its value before the press, and the tool stays active.
  - `page_tab_and_tool_changes_cancel_the_control_drag`.

**Checkpoint**: User stories 1 to 3 pass `cargo test -p sketchcraft-ui-egui`.

---

## Phase 6: User Story 4 - Protect geometry that the user cannot edit (Priority: P2)

**Goal**: Show the non-editable look and refuse every change to locked and projected geometry.

**Independent Test**: Select a locked element, an element on a locked layer, an element in a locked group and a projected line. Hover and drag each control point.

- [x] T016 [US4] In `crates/ui-egui/src/control.rs`, draw the non-editable look of [contracts/canvas-control-points.md](contracts/canvas-control-points.md) §2 for `Shown.editable == false` (FR-009). In `crates/ui-egui/src/canvas.rs`, keep `CursorIcon::Default` over it and create no `ControlDrag` on a press (FR-014, FR-024, FR-025). Add the test `non_editable_control_points_refuse_the_drag` in `crates/ui-egui/src/canvas.rs`. It covers the four cases, checks the `Default` cursor, an unchanged page and `Tab::changed` false.

**Checkpoint**: All user stories pass `cargo test -p sketchcraft-ui-egui`.

---

## Phase 7: Verification

**Purpose**: Update the related documents, run the gates and record the desktop evidence.

- [x] T017 [P] Add the control points to the canvas text of `docs/architecture.md`. Add a note to the Assumptions of `specs/006-canvas-tool-cursor/spec.md`: spec 012, FR-012 and FR-013 add the `Grab` and `Grabbing` cursors over editable control points. Test: none (documents only).
- [x] T018 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Record the results and the new test count in `specs/012-geometry-control-points/verification.md`.
- [x] T019 Do the desktop walkthrough of [quickstart.md](quickstart.md) §3 with `cargo run -p sketchcraft`. Save the screenshots of steps 3, 4 and 9 in `specs/012-geometry-control-points/evidence/`. Link them in `specs/012-geometry-control-points/verification.md`.

---

## Phase 8: Amendment - lock symbol on non-editable control points

**Purpose**: Show a lock symbol beside the standard pointer over a non-editable control point (FR-014 amended on 2026-12-17, research Decision 13).

**Independent Test**: Hover the control points of the 4 non-editable cases of FR-024. Repeat at a canvas edge and beside a card.

- [ ] T021 [US4] Add the test `lock_symbol_shows_beside_the_pointer_over_non_editable_control_points` in `crates/ui-egui/src/canvas.rs`. Cover the 4 cases of FR-024. Check the `Default` cursor and one lock badge. Check that no badge shows over an editable control point or empty canvas. At a canvas edge, the badge stays inside the canvas and clear of a card. The test must fail before `T022`.
- [ ] T022 [US4] Add the `locked` flag to `CursorDisplay` and `CursorDisplay::paint_lock` in `crates/ui-egui/src/canvas.rs` per [contracts/canvas-control-points.md](contracts/canvas-control-points.md) §4 (lock badge). Use `icon_rect`, the glyph "🔒", `T.panel` and `T.text`. Do not call `set_cursor_icon`. In `crates/ui-egui/src/lib.rs`, call `paint_lock` with the card rectangles when no tool accepts canvas input and no control is open. `T021` must pass.
- [ ] T023 [P] [US4] Add the regression test `construction_line_on_an_unlocked_layer_drags` in `crates/ui-egui/src/canvas.rs`. A line with `Style.construction` true on an unlocked layer shows the `Grab` cursor, no lock badge, and moves its vertex on a drag.
- [ ] T024 [P] Add the lock badge to the cursor text in `docs/architecture.md`. Add it to the spec 012 note in the Assumptions of `specs/006-canvas-tool-cursor/spec.md`. Test: none (documents only).
- [ ] T025 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Record the results and the new test count in `specs/012-geometry-control-points/verification.md`.
- [ ] T026 Do steps 9 and 11 of [quickstart.md](quickstart.md) §3 with `cargo run -p sketchcraft`. Save a screenshot of the lock symbol in `specs/012-geometry-control-points/evidence/`. Link it in `specs/012-geometry-control-points/verification.md`.

---

## Phase 9: Merge

- [ ] T020 When the feature merges into `main`, set the status line of `specs/012-geometry-control-points/spec.md` to "Implemented on <date>".

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No prerequisites.
- **Phase 2 (Foundational)**: Depends on Phase 1. It blocks Phases 3 to 6. `T004` depends on `T003`. `T005` and `T006` depend on `T004`.
- **Phase 3 (US1, MVP)**: Depends on Phase 2.
- **Phase 4 (US2)**: Depends on Phase 3 (`collect` and `draw`).
- **Phase 5 (US3)**: Depends on Phase 4 (`ControlDrag` and `Tab.control_drag`).
- **Phase 6 (US4)**: Depends on Phase 4. It can run before or after Phase 5.
- **Phase 7 (Verification)**: Depends on Phases 3 to 6. `T017` can run at any time after Phase 2.
- **Phase 8 (Amendment)**: Depends on Phase 6. `T022` depends on `T021`. `T025` and `T026` depend on `T022` and `T023`.
- **Phase 9 (Merge)**: `T020` runs last, after Phase 8 and the merge.

### Parallel Opportunities

- **Phase 2**: `T005` (`crates/doc/src/lib.rs`) and `T006` (`crates/io/src/lib.rs`) change different crates after `T004`.
- **Phase 7**: `T017` changes only documents and runs in parallel with the code phases.
- **Phase 8**: `T023` is a separate test and runs in parallel with `T021` and `T022`. `T024` changes only documents.
- The UI tasks of Phases 3 to 6 change the same files (`canvas.rs`, `control.rs`, `lib.rs`), so they run in sequence.

## Parallel Example: Phase 2

```sh
# After T004:
Task T005: "Implement Page::control_editable and Page::drag_control in crates/doc/src/lib.rs"
Task T006: "Add control_drag_round_trip_keeps_format_1 in crates/io/src/lib.rs"
```

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Phases 1 and 2.
2. Complete Phase 3 (`T007` and `T008`).
3. Stop and validate: `cargo test -p sketchcraft-ui-egui` and a look at the dots in the app.

### Incremental Delivery

1. Phase 4 (`[US2]`) adds the hover state and the cursors.
2. Phase 5 (`[US3]`) adds the drag, the release and the cancel.
3. Phase 6 (`[US4]`) adds the protection of non-editable geometry.
4. Phase 7 records the gates and the desktop evidence.
5. Commit after each task or each story with the subject prefix `012-geometry-control-points:`.

## Requirement Coverage

| Requirement or criterion | Tasks |
|---|---|
| FR-001, FR-002, FR-003, SC-001 | `T002`, `T003`, `T008` |
| FR-004, FR-005, FR-008 | `T007`, `T008` |
| FR-006, FR-007, SC-002 | `T008` |
| FR-009 | `T016` |
| FR-010, FR-011, FR-012 | `T009`, `T010` |
| FR-013, SC-003 | `T010`, `T011`, `T016` |
| FR-014 (amended 2026-12-17) | `T016`, `T021`, `T022`, `T026` |
| FR-015 | `T012` |
| FR-016, FR-018 | `T013` |
| FR-017, SC-004 | `T005`, `T013` |
| FR-019, SC-005, SC-008 | `T004`, `T005`, `T013` |
| FR-020 | `T004`, `T013` |
| FR-021 | `T014` |
| FR-022, FR-023, SC-006 | `T011`, `T015` |
| FR-024, FR-025, SC-007 | `T004`, `T005`, `T016`, `T021`, `T023` |
| FR-026, FR-027 | `T004` |
| File format (research Decision 6) | `T006` |
