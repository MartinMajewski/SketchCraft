# Tasks: Canvas tool cursor

Use the approved [specification](spec.md) and [plan](plan.md) on branch `006-canvas-tool-cursor`.
See the [research](research.md), [data model](data-model.md), [cursor contract](contracts/canvas-cursor.md) and [validation guide](quickstart.md).
All paths in the checklist start at the repository root.

## Phase 1 — Setup

- [X] T001 Run `cargo test -p sketchcraft-ui-egui` for the baseline in `crates/ui-egui/Cargo.toml`. Check the canvas and Line test results.

## Phase 2 — Shared test support

- [X] T002 Extend the test fixture in `crates/ui-egui/src/canvas.rs` to inspect the egui cursor output and cursor paint shapes. Keep this support in the test module.

Complete T002 before the first story. Keep all production changes in the UI crate.

## Phase 3 — User Story 1 (P1) — Select geometry with the standard pointer

**Goal** — Keep the standard pointer throughout selection. Preserve the coordinate readout and selection rules (FR-001, FR-007).

**Independent test** — With snap on and off, select a line and clear the selection. Check the pointer over empty canvas and geometry before, during and after each click (SC-001).

### Tests

- [X] T003 [P] [US1] Test the standard pointer and zero cursor crosses for both snap states in `crates/ui-egui/src/canvas.rs`. Check that the page strip coordinates remain available.
- [X] T004 [P] [US1] Test the selection and deselection clicks across UI passes in `crates/ui-egui/src/lib.rs`. Check the pointer and the selection at each step.

### Implementation

- [X] T005 [US1] Remove the unconditional cross in `crates/ui-egui/src/canvas.rs`. Retain the current Line marker for active Line until US2 replaces it. Preserve `view.cursor_mm`, the preview and the input rules.
- [X] T006 [US1] Run `cargo test -p sketchcraft-ui-egui`. Run desktop check 1 in `specs/006-canvas-tool-cursor/quickstart.md` with `cargo run -p sketchcraft`. Save `specs/006-canvas-tool-cursor/screenshot-idle.png`.

## Phase 4 — User Story 2 (P1) — Identify the active tool at the cursor

**Goal** — Show one cross and the correct catalogue icon only when the tool accepts canvas input (FR-001 through FR-007).

**Independent test** — Complete Line with snap on and off. Compare the preview, cross, coordinates and second point. Check Project at an off-grid candidate. Verify tool changes without pointer movement. Check control ownership and icon placement at the edges (SC-002 through SC-005).

### Tests

- [X] T007 [P] [US2] Test both Line snap states, the preview, placement, pan, zoom and readout in `crates/ui-egui/src/canvas.rs`. Check the raw Project centre against an off-grid hit. Test icon clearance at edges, corners and cards.
- [X] T008 [P] [US2] Test cursor output, icon identity and cross count across passes in `crates/ui-egui/src/lib.rs`. Cover activation, replacement, completion and cancellation without pointer movement. Include hidden layer approval, disabled commands, placeholders, Insert and Project source changes.
- [X] T009 [US2] Test input ownership in `crates/ui-egui/src/lib.rs`. Cover card gaps, cards, menus, search results, About and modals. Check absent hover, a hidden snap centre and controls that open or close in the current pass.

### Implementation

- [X] T010 [US2] Return transient display data from `crates/ui-egui/src/canvas.rs` separately from click actions. Use the canvas response bounds and hover position. Project the Line point with the preview camera. Preserve the raw Project hover position and the six-point hit tolerance.
- [X] T011 [US2] Resolve the cursor in `crates/ui-egui/src/lib.rs` after the cards, tool actions, final Line synchronization, cancellation and placement. Match the final ribbon command to the active Line or Project state. Apply the tab, page and source checks in `specs/006-canvas-tool-cursor/contracts/canvas-cursor.md`.
- [X] T012 [US2] Preserve `canvas_blocked` in `crates/ui-egui/src/lib.rs`. Check current popups, search results, About, modals and actual card rectangles. Keep gaps available. If a closed control blocks this pass, request a repaint.
- [X] T013 [US2] Replace the Line marker with one custom cursor in `crates/ui-egui/src/canvas.rs`. Use the catalogue icon and colour tokens from `crates/ui-egui/src/theme.rs`. Measure the icon. Try right, left and other adjacent positions clear of controls and the fixed centre.
- [X] T014 [US2] Call the canvas paint function from `crates/ui-egui/src/lib.rs` on the canvas layer with the canvas clip rectangle. Hide the system pointer only for a visible custom cursor. Preserve control cursors and the fallback for an obscured or off-canvas centre.
- [ ] T015 [US2] Run `cargo test -p sketchcraft-ui-egui`. Run desktop checks 2 through 9 in `specs/006-canvas-tool-cursor/quickstart.md` with `cargo run -p sketchcraft`. Save `specs/006-canvas-tool-cursor/screenshot-line.png` with the cross and Line icon.

## Phase 5 — Workspace checks and evidence

- [X] T016 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` from the directory with the root `Cargo.toml`. If `Cargo.lock` changes, regenerate the licence file and run `scripts/third-party-licenses.sh --check`.
- [ ] T017 Verify SC-001 through SC-005 on the final build. Record the results and both screenshot links in `specs/006-canvas-tool-cursor/quickstart.md`. If capture omits the system pointer, record its observed state. Attach the screenshots to the pull request or commit description.

## Dependencies and parallel examples

`T001 → T002 → US1 (T003–T006) → US2 (T007–T015) → T016 → T017`

- In US1, T003 and T004 can run in parallel after T002.
- In US2, T007 and T008 can run in parallel after T006. T009 shares a file with T008.
- Complete the tests for each story before its implementation. Check that the tests expose the missing behaviour.

## Implementation strategy

1. Complete US1 as the first independently testable increment (MVP).
2. Mark each task complete in this file when it passes.
3. Commit each story separately with the prefix `006-canvas-tool-cursor:`.
4. After the US1 checks and commit, complete US2.
5. Verify both stories before the merge.
