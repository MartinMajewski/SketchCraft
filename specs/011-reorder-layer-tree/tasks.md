# Tasks: Reorder Layer Tree Items

**Input**: Design documents from `specs/011-reorder-layer-tree/`

**Prerequisites**: [plan.md](plan.md) (approved 2026-12-16, refined 2026-12-17), [spec.md](spec.md) (approved 2026-12-16, refined 2026-12-17), [research.md](research.md), [data-model.md](data-model.md) and [contracts/layers-panel.md](contracts/layers-panel.md)

**Organization**: Tasks sit in dependency-ordered phases by user story so each story remains independently implementable and testable. All file paths start at the repository root.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Safe to run in parallel (separate files, no dependency on unfinished tasks in that phase)
- **[Story]**: User story tag (`[US1]`, `[US2]`, `[US3]`, `[US4]`) required on all user story tasks
- Every task names an exact repository file path

---

## Phase 1: Setup

**Purpose**: Verify the active branch and baseline test health before implementation starts.

- [x] T001 Confirm active branch `011-reorder-layer-tree` and verify the 162-test workspace baseline recorded in `specs/011-reorder-layer-tree/plan.md`.

---

## Phase 2: Foundational (L1, L2 and L3 Model Operations)

**Purpose**: Build and unit-test atomic sketch and page-tree reorder primitives plus format version 1 persistence before UI phases begin.

**CRITICAL**: Complete Phase 2 before any user story task starts.

- [x] T002 [P] Write unit tests for `Sketch::reorder_element` in `crates/sketch/src/model.rs`. Cover front, middle and back moves plus no-ops, projected items, unknown IDs and out-of-range indices.
- [x] T003 [P] Write unit tests for `Page::can_move_node` and `Page::move_node` in `crates/doc/src/lib.rs`. Cover sibling order, group reparent moves, self or descendant cycles, layer parents and no-ops.
- [x] T004 Implement `Sketch::reorder_element` in `crates/sketch/src/model.rs` (depends on `T002`). Apply [data-model.md](data-model.md#field-references) rules for `Sketch.elements` and `Element.link`.
- [x] T005 Implement `Page::can_move_node` and `Page::move_node` in `crates/doc/src/lib.rs` (depends on `T003`). Apply [data-model.md](data-model.md#field-references) rules for `Page.layers`, `Group.children` and `Project.ids`.
- [x] T006 Add format version 1 save and open round-trip tests in `crates/io/src/lib.rs`. Verify moved groups, moved layers with projections and reordered elements pass `Project::validate`.

**Checkpoint**: L1, L2 and L3 model primitives and round-trip persistence tests pass independently of the UI.

---

## Phase 3: User Story 1 - Inspect hierarchy depth and collapsed groups in box containers (Priority: P1) — MVP

**Goal**: Show every visible group, layer and geometry item in a full-width rectangular box container with zero lines and zero chevrons. Show hierarchy depth in the left border and collapsed child counts in the bottom border. Use double-click disclosure and a right-side grab area.

**Independent Test**: Open a page with root layers, nested groups at three depths and geometry in one layer. Click `[+N]` and `[−]` pills, click a collapsed bottom border and double-click labels, then inspect all borders and zero chevrons.

- [x] T007 [US1] Replace `CollapsingState`, `ui.indent` and chevron buttons with full-width box containers in `crates/ui-egui/src/layers.rs`. List open layer elements in reverse order per [contracts/layers-panel.md](contracts/layers-panel.md) and [data-model.md](data-model.md#field-references) for `Sketch.elements`.
- [x] T008 [US1] Paint rectangular box borders in `crates/ui-egui/src/layers.rs` with `crates/ui-egui/src/theme.rs` tokens. Use `d * 4.0` pt left borders (`d >= 1`) and `1.0 + min(direct_children, 8)` pt collapsed group bottom borders.
- [x] T009 [US1] Paint the procedural right-side grab area and `Grab` hover cursor in `crates/ui-egui/src/layers.rs`. Use only `crates/ui-egui/src/theme.rs` tokens and add zero SVG or brand files.
- [x] T010 [US1] Implement double-click disclosure on group and layer labels in `crates/ui-egui/src/layers.rs`. Apply [data-model.md](data-model.md#field-references) for `Tab.closed_groups`, `Tab.expanded_layers`, `Tab.active_layers`, `Tab.selection` and `Tab.selected_layers`.
- [x] T011 [US1] Add `double_click` to `Panel` and migrate prior chevron tests in `crates/ui-egui/src/layers.rs`. Add assertions for full-width boxes, zero `"▸"` or `"▾"` glyphs, depth left borders and capped bottom borders.

**Checkpoint**: User Story 1 is complete and independently testable through `cargo test -p sketchcraft-ui-egui`.

---

## Phase 4: User Story 2 - Move groups with their subtrees across the page tree (Priority: P1)

**Goal**: Drag a group and its full subtree by its right-side grab area anywhere under the page root. Show target depth with the preview bar, reject cycles, cancel on `Esc`, enforce tool locks and repaint the canvas.

**Independent Test**: Create two root groups where the first group holds a nested child group and a layer. Drag the nested group to the page root and into the second group, test `Esc` cancel and verify self-drop refusal.

- [x] T012 [US2] Add `Tab.layer_drag` session state, page-switch cleanup and `Esc` cancel priority in `crates/ui-egui/src/lib.rs`. Apply [data-model.md](data-model.md#field-references) rules for `Tab.layer_drag` and `Tab.selected_layers`.
- [x] T013 [US2] Start single-item `Group` drags on grab-area primary press and clear multi-selection in `crates/ui-egui/src/layers.rs`. Disable grab areas under `Guarded::LayerChange` and apply [data-model.md](data-model.md#field-references) for `Tab.layer_drag` and `Tab.selected_layers`.
- [x] T014 [US2] Compute tree drop targets across top zones, group middle zones and bottom horizontal depth zones in `crates/ui-egui/src/layers.rs`. Filter every candidate through `Page::can_move_node` per [contracts/layers-panel.md](contracts/layers-panel.md).
- [x] T015 [US2] Paint the `T.accent` preview bar, handle `Esc` cancel, commit `Page::move_node` and call `request_repaint` in `crates/ui-egui/src/layers.rs`. Apply [data-model.md](data-model.md#field-references) for `Page.layers`, `Group.children` and `Tab.active_layers`.
- [x] T016 [US2] Add headless pointer-drag tests for group moves in `crates/ui-egui/src/layers.rs`. Cover root extraction, drops into collapsed or empty groups, depth X choice, cycle refusal, `Esc` and tool guards.

**Checkpoint**: User Stories 1 and 2 both pass headless panel and document tests independently.

---

## Phase 5: User Story 3 - Move layers in and out of groups and reorder sketches (Priority: P1)

**Goal**: Drag a layer and its complete sketch into groups, out of groups or among siblings. Keep all sketch geometry, constraints, page projections, visibility, lock state and active sketch status intact, and redraw the canvas at once.

**Independent Test**: Use a page with an active sketch that has projected geometry and two visible layers that intersect. Drag one layer into a collapsed group, drag it to the page root and verify projections and draw order.

- [x] T017 [US3] Enable `Layer` grab-area drags and preserve active sketch, selection and disclosures on drop in `crates/ui-egui/src/layers.rs`. Apply [data-model.md](data-model.md#field-references) for `Tab.layer_drag`, `Tab.active_layers`, `Tab.expanded_layers` and `Tab.selection`.
- [x] T018 [P] [US3] Add multi-level layer move tests with projections and inherited group states in `crates/doc/src/lib.rs`. Apply [data-model.md](data-model.md#field-references) rules for `Page.layers` and `Group.children`.
- [x] T019 [US3] Add headless pointer-drag tests for layer moves in `crates/ui-egui/src/layers.rs`. Cover collapsed group entry, root extraction, projections, fallback active sketch and horizontal pointer drift.

**Checkpoint**: User Stories 1, 2 and 3 pass all document, IO and UI tests.

---

## Phase 6: User Story 4 - Reorder geometry items inside a sketch (Priority: P2)

**Goal**: Drag listed geometry items up and down inside their open parent layer so top-to-bottom row order matches front-to-back canvas draw order. Refuse cross-layer or root drops and disable geometry grab areas in locked sketches.

**Independent Test**: Open a layer with three items, drag the bottom item to the top row and drag toward another layer. Confirm front-to-back order updates inside the sketch and outside drops offer zero target slots.

- [x] T020 [US4] Enable `Element` grab-area drags on open layers and disable locked-sketch geometry grab areas in `crates/ui-egui/src/layers.rs`. Apply [data-model.md](data-model.md#field-references) rules for `Tab.layer_drag` and `Sketch.elements`.
- [x] T021 [US4] Restrict `DropTarget::Sketch` preview slots to the open parent layer and commit `Sketch::reorder_element` in `crates/ui-egui/src/layers.rs`. Apply [data-model.md](data-model.md#field-references) for `Sketch.elements` and `Tab.selection`, then request repaint.
- [x] T022 [US4] Add headless pointer-drag tests for intra-sketch geometry moves in `crates/ui-egui/src/layers.rs`. Cover front-to-back order, cross-layer or root refusal, locked-layer geometry guards and `Esc` cancel.

**Checkpoint**: All four user stories pass focused crate and panel tests.

---

## Phase 7: Polish, Desktop Evidence and Workspace Checks

**Purpose**: Run end-to-end desktop acceptance, capture visual evidence and enforce all workspace quality gates.

- [x] T023 Execute the desktop walkthrough in `specs/011-reorder-layer-tree/quickstart.md` and save screenshot evidence under `specs/011-reorder-layer-tree/evidence/`.
- [x] T024 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` from `specs/011-reorder-layer-tree/quickstart.md`.

---

## Phase 8: Refinement — Visible Collapsed Borders and Pill Disclosure

**Purpose**: Apply the `2026-12-17` refinement so every collapsed non-empty group or layer displays a clickable high-contrast bottom border and `[+N]` / `[−]` pill.

- [x] T025 [US1] Paint `T.text_dim` depth left borders and `2.0 + min(direct_children, 8)` pt clickable collapsed bottom borders on non-empty groups and layers in `crates/ui-egui/src/layers.rs`. Apply [contracts/layers-panel.md](contracts/layers-panel.md) and [data-model.md](data-model.md#field-references) for `Tab.closed_groups` and `Tab.expanded_layers`.
- [x] T026 [US1] Add single-click `[+N]` and `[−]` bordered pill disclosure buttons on non-empty groups and layers and update unit tests in `crates/ui-egui/src/layers.rs`. Preserve `Tab.active_layers` and `Tab.selected_layers` per [data-model.md](data-model.md#field-references).
- [x] T027 Rebuild `./target/release/sketchcraft` and capture updated screenshots of `Mounting plate` and `Structure sample` under `specs/011-reorder-layer-tree/evidence/`.
- [x] T028 Run workspace format, Clippy, licence and test checks from `specs/011-reorder-layer-tree/quickstart.md` and update `specs/011-reorder-layer-tree/verification.md`.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Starts at once with zero prerequisites.
- **Phase 2 (Foundational)**: Depends on Phase 1 and blocks Phases 3 through 6.
- **Phase 3 (User Story 1, P1 — MVP)**: Depends on Phase 2; establishes box containers, double-click disclosure and grab-area geometry.
- **Phase 4 (User Story 2, P1)**: Depends on Phase 3 (`layers.rs` box and grab-area layout) and Phase 2 (`Page::move_node`).
- **Phase 5 (User Story 3, P1)**: Depends on Phase 4 (`Tab.layer_drag` and tree target resolver in `layers.rs`); `T018` in `crates/doc/src/lib.rs` can run in parallel with `T017`.
- **Phase 6 (User Story 4, P2)**: Depends on Phase 3 (open-layer geometry box layout) and Phase 4 (`Tab.layer_drag` state in `lib.rs` and `layers.rs`).
- **Phase 7 (Polish)**: Depends on Phases 3 through 6.
- **Phase 8 (Refinement)**: Refines User Story 1 disclosure and collapsed borders (`T025`–`T026`) after Phase 7, followed by release screenshot capture (`T027`) and final verification (`T028`).

### Parallel Opportunities

- **Phase 2**: `T002` (`crates/sketch/src/model.rs`) and `T003` (`crates/doc/src/lib.rs`) touch separate crates and run in parallel. After `T002` and `T003` finish, `T004` and `T005` also touch separate crates before `T006` runs.
- **Phase 5**: `T018` (`crates/doc/src/lib.rs`) runs in parallel with `T017` (`crates/ui-egui/src/layers.rs`).

## Parallel Example: Foundational Model Layer (Phase 2)

```sh
# Parallel test creation across L1 and L2 crates:
Task T002: "Write unit tests for Sketch::reorder_element in crates/sketch/src/model.rs"
Task T003: "Write unit tests for Page::can_move_node and Page::move_node in crates/doc/src/lib.rs"
```

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Phase 1 and Phase 2 so L1, L2 and L3 operations and round-trip file tests are green.
2. Complete Phase 3 (`T007`–`T011`) to deliver the full-width box containers, depth and collapsed borders, double-click disclosure and grab handles.
3. Validate Phase 3 independently with `cargo test -p sketchcraft-ui-egui`.

### Incremental Story Delivery

1. Deliver Phase 4 (`[US2]`) for group subtree reparent and reorder moves with live depth preview and `Esc` cancel.
2. Deliver Phase 5 (`[US3]`) for layer sketch moves across groups with projection and active-sketch preservation.
3. Deliver Phase 6 (`[US4]`) for intra-sketch geometry moves and locked-sketch guards.
4. Finish Phase 7 with desktop screenshots and full workspace format, Clippy and test gates.
5. Complete Phase 8 (`T025`–`T028`) to deliver high-contrast clickable collapsed bottom borders and `[+N]` / `[−]` disclosure pills across groups and layers.

## Requirement and Field Coverage

| Requirement or criterion | Tasks |
|---|---|
| `FR-001`, `FR-002`, `FR-003`, `SC-001` | `T007`, `T008`, `T010`, `T011`, `T023`, `T025`–`T027` |
| `FR-004`, `FR-005`, `FR-006`, `SC-002` | `T008`, `T011`, `T023`, `T025`–`T027` |
| `FR-007` | `T010`, `T011`, `T023`, `T025`–`T027` |
| `FR-008`, `FR-009` | `T009`, `T012`, `T013`, `T016`, `T017`, `T020` |
| `FR-010`, `FR-011`, `SC-003` | `T003`, `T005`, `T013`–`T016`, `T023` |
| `FR-012`, `SC-004` | `T003`, `T005`, `T017`–`T019`, `T023` |
| `FR-013`, `FR-014`, `SC-005` | `T002`, `T004`, `T007`, `T020`–`T023` |
| `FR-015`, `FR-016`, `FR-017` | `T004`, `T005`, `T012`, `T014`–`T017`, `T021`, `T022` |
| `FR-018`, `SC-006` | `T006`, `T013`, `T016`, `T020`, `T022`–`T024`, `T028` |

| Canonical `Entity.field` ([data-model.md](data-model.md#field-references)) | Implementation tasks |
|---|---|
| `Sketch.elements` | `T004`, `T007`, `T020`, `T021` |
| `Element.link` | `T004` |
| `Page.layers` | `T005`, `T015` |
| `Group.children` | `T005`, `T015` |
| `Project.ids` | `T005` |
| `Tab.layer_drag` | `T012`, `T013`, `T017`, `T020` |
| `Tab.active_layers` | `T010`, `T015`, `T017`, `T026` |
| `Tab.expanded_layers` | `T010`, `T017`, `T025`, `T026` |
| `Tab.closed_groups` | `T010`, `T025`, `T026` |
| `Tab.selection` | `T010`, `T017`, `T021` |
| `Tab.selected_layers` | `T010`, `T012`, `T013`, `T026` |
