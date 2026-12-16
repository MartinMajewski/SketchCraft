# Tasks for Group Layers

Branch `010-group-layers`. The user approved the [specification](spec.md) and the [plan](plan.md). Paths below start at the repository root.

## Phase 1 — Setup

- [X] T001 Confirm the feature branch and compare workspace test results with the baseline in `specs/010-group-layers/plan.md`.

## Phase 2 — Common parent lookup

- [X] T002 Test direct sibling eligibility in `crates/doc/src/lib.rs`. Cover root siblings, nested siblings and equal depth under different parents. Reject fewer than two layers, duplicate IDs, missing IDs, group IDs and foreign-page IDs.
- [X] T003 Implement one read-only parent lookup in `crates/doc/src/lib.rs` for eligibility and execution. Follow [data-model.md for Page.layers and Group.children](data-model.md#field-references).

## Phase 3 — User story 1 (P1), group sibling layers

The first usable increment groups root siblings from their layer labels. For the independent test, display A, B, C and D. Group A and C. Verify root rows Group 1, B and D. Verify children A and C in that order.

- [ ] T004 [P] [US1] Test the document command in `crates/doc/src/lib.rs`. Cover adjacent and nonadjacent selections, reversed click order, group count, layer count and sibling name gaps. Include a selected layer with a reserved group name. Compare the entire project after invalid requests and ID exhaustion.
- [ ] T005 [P] [US1] Test primary clicks, modifier toggles and secondary clicks with the panel harness in `crates/ui-egui/src/layers.rs`. Cover the name and icon, selected and unselected targets, menu dismissal, row marks and the active accent. Verify element and group rows cannot supply layer IDs.
- [ ] T006 [US1] Implement the atomic move in `crates/doc/src/lib.rs`. Validate eligibility and ID capacity before the first write. Insert the group at the highest selected storage index. Apply [data-model.md for Group.id, Ids.next, Group.name, Group.visible, Group.locked and Group.children](data-model.md#field-references). Preserve [data-model.md fields Layer.id, Layer.name, Layer.visible, Layer.locked and Layer.sketch](data-model.md#field-references).
- [ ] T007 [US1] Add per-tab row selection in `crates/ui-egui/src/lib.rs` per [data-model.md for Tab.selected_layers](data-model.md#field-references). Clear it on page changes. Test project switches and fresh tabs with overlapping numeric IDs.
- [ ] T008 [US1] Implement primary selection and platform modifier toggles in `crates/ui-egui/src/layers.rs`. Follow the [label and control contract](contracts/layers-panel.md). Keep source-choice precedence. Use theme tokens for selection feedback.
- [ ] T009 [US1] Implement the layer context menu and deferred command in `crates/ui-egui/src/layers.rs`. Retarget an unselected row before the eligibility check. Scope the menu to the tab, page and target. Recheck membership, parent and tool guard before execution.
- [ ] T010 [US1] Apply success effects in `crates/ui-egui/src/layers.rs` per [data-model.md for Tab.active_layers, Tab.selection, Tab.expanded_layers and Tab.selected_layers](data-model.md#field-references). Capture the effective active layer before the move. Open the fresh group even after a group ID collision across tabs. Test explicit and fallback active layers, selected geometry and child disclosure.
- [ ] T011 [US1] Run the document and UI tests in `specs/010-group-layers/quickstart.md`. Verify the independent test through the layer context menu.

## Phase 4 — User story 2 (P1), group within an existing group

For the independent test, select layers from different parents at the same depth. Verify that the command cannot run. Group two siblings inside one parent. Save and reopen the project. Verify both group levels and the child order.

- [ ] T012 [P] [US2] Test nested moves in `crates/doc/src/lib.rs`. Verify inherited visibility and locks. Compare complete moved layers, including constraints, projection sources and projected geometry. Verify project equality after cross-parent refusal.
- [ ] T013 [P] [US2] Exercise nested row selection and both layer tool guards in `crates/ui-egui/src/layers.rs`. Test the disabled reason, source choice and visibility controls. Verify stale targets, changed selections, changed guards and dismissed menus cause zero project changes.
- [ ] T014 [P] [US2] Test actual save and open in `crates/io/src/lib.rs` after a nested group command. Compare the complete project and validate its references. Use the existing format and a projection between sketches.
- [ ] T015 [US2] Verify both story scenarios with the focused commands in `specs/010-group-layers/quickstart.md`. Resolve failures in the crate that owns each behavior.

## Phase 5 — Desktop evidence and workspace checks

- [ ] T016 Run the desktop procedure in `specs/010-group-layers/quickstart.md`. Capture the expanded nonadjacent result and attach the screenshot to the PR or commit description. Verify cross-parent refusal, nested controls and the reopened tree.
- [ ] T017 Run the workspace format, Clippy and test commands in `specs/010-group-layers/quickstart.md`. If Cargo.lock changed, run `scripts/third-party-licenses.sh --check`.

## Dependencies and delivery

Complete setup and the common lookup before story 1. Complete story 1 before story 2. Run the desktop and workspace checks after both stories. Mark each task complete after verification. Commit each task or story with the feature number.

For story 1, T004 and T005 cover separate crates and can run in parallel. For story 2, T012 through T014 cover separate crates and can run in parallel.

## Requirement coverage

| Specification | Tasks |
|---|---|
| FR-001, FR-002 | T002–T003, T005, T007–T009, T013 |
| FR-003, FR-004 | T004, T006, T012–T013 |
| FR-005 | T006, T010, T012, T014 |
| FR-006, FR-007 | T004, T006, T010–T011, T016 |
| FR-008 | T014–T016 |
