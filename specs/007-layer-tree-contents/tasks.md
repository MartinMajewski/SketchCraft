# Tasks for layer tree contents

Use the approved [specification](spec.md), [plan](plan.md) and [panel contract](contracts/layers-panel.md). Paths in task descriptions start at the repository root.

## Phase 1 — Setup

- [X] T001 Confirm the feature branch and inspect the baseline in `specs/007-layer-tree-contents/plan.md`. The workspace passed 134 tests before implementation.

## Phase 2 — Shared view state

- [X] T002 Implement [Tab.expanded_layers](data-model.md#view-state-and-model-relationships) in `crates/ui-egui/src/lib.rs`. Initialize it in `Tab::new`. Keep its lifetime equal to the tab lifetime.

## Phase 3 — Story 1 (P1), inspect layers before items

**Independent check (SC-001, SC-002, SC-004).** Open two populated layers. Verify that both start collapsed. Expand one layer and select a child. Collapse it and verify the canvas and selection.

- [X] T003 [P] [US1] Test the disclosure lifetime in `crates/ui-egui/src/lib.rs`. Cover equal layer IDs across tabs, page switches, existing-tab activation and fresh open. Verify the saved status after disclosure.
- [X] T004 [P] [US1] Add panel interaction tests in `crates/ui-egui/src/layers.rs`. Exercise disclosure, name activation, child selection, Shift selection and visibility controls through separate click targets.
- [X] T005 [US1] Connect layer disclosure to the tab set in `crates/ui-egui/src/layers.rs`. Render bold headers with controls and counts. Render indented, regular child names and shape labels only for expanded layers. Use the same unlinked-element rule for counts and rows.
- [X] T006 [US1] Verify group collapse, source choice and tool guards in `crates/ui-egui/src/layers.rs`. Cover child disclosure after group expansion, underlines, inherited controls and tool-specific name actions. Run `cargo test -p sketchcraft-ui-egui`.

## Phase 4 — Story 2 (P1), place lines in the active sketch

**Independent check (SC-003).** Complete three Line operations on a collapsed layer. Verify three additional items, the same active layer, the same layer order and the original disclosure states.

- [X] T007 [P] [US2] Exercise completed and cancelled Line operations through the existing placement path in `crates/ui-egui/src/lib.rs`. Check the active sketch, layer IDs, order, selection and disclosure after each operation.
- [X] T008 [P] [US2] Test live counts and child rows in `crates/ui-egui/src/layers.rs`. Cover open and collapsed layers after sketch edits. Exercise Add layer and verify one new collapsed header with zero items.
- [X] T009 [US2] Verify both story checks in `specs/007-layer-tree-contents/quickstart.md` against the panel implementation. Correct any row or count defect in `crates/ui-egui/src/layers.rs`. Run `cargo test -p sketchcraft-ui-egui`.

## Phase 5 — Workspace checks and desktop evidence

- [ ] T010 Run the format, Clippy and workspace test commands in `specs/007-layer-tree-contents/quickstart.md`. If Cargo.lock changed, run `scripts/third-party-licenses.sh --check`.
- [ ] T011 Run `cargo run -p sketchcraft` and complete the desktop scenarios in `specs/007-layer-tree-contents/quickstart.md`. Capture one expanded populated layer beside a collapsed layer. Attach the screenshot to the commit or pull request description.

## Dependencies and delivery

Complete setup and shared state first. Story 1 is the first usable increment. Complete Story 1 before Story 2. Run the final checks after both stories.

Within Story 1, T003 and T004 can run independently after T002. Within Story 2, T007 and T008 can run independently after T006.
Mark each task complete after verification. Commit each story with the feature number in the subject.

## Coverage

| Requirement | Tasks |
|---|---|
| FR-001 through FR-003, header identity and disclosure defaults | T002 through T005, T008, T011 |
| FR-004 and FR-005, control independence and state lifetime | T003 through T007, T011 |
| FR-006 and FR-007, placement and count updates | T007 through T009 |
| FR-008, group order, selection and canvas behaviour | T004 through T007, T011 |
