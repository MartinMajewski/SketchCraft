# Tasks: Line tool

Use the [approved specification](spec.md), [plan](plan.md), [research](research.md) and [interface contract](contracts/line-tool.md). Paths start at the repository root. Each field link identifies the applicable rule in the [data model](data-model.md).

## Phase 1 — Setup

- [X] T001 Confirm branch `005-line-tool` and the approvals in `specs/005-line-tool/spec.md` and `specs/005-line-tool/plan.md`. Run `cargo test --workspace` for the baseline.

## Phase 2 — Shared prerequisites

- [X] T002 [P] Test target identity and effective access in `crates/ui-egui/src/line_tool.rs`. Cover missing targets, inherited locks, hidden groups and lock precedence.
- [X] T003 [P] Test the inverse camera transform in `crates/ui-egui/src/canvas.rs`. Cover both axes, negative coordinates, pan and two zoom levels.
- [X] T004 Implement the [LineTarget.tab, LineTarget.page_id and LineTarget.layer_id rules](data-model.md#temporary-state-in-the-user-interface) in `crates/ui-egui/src/line_tool.rs`. Register the module in `crates/ui-egui/src/lib.rs`. Use the effective states from `Page::layers`.
- [X] T005 Implement the [View.cursor_mm rule](data-model.md#temporary-state-in-the-user-interface) in `crates/ui-egui/src/lib.rs` and `crates/ui-egui/src/canvas.rs`. Convert camera values to f64 before the inverse transform. Preserve raw hit tests and the current grid behavior. Adapt `crates/ui-egui/src/page_strip.rs` to the model point. Run `cargo test -p sketchcraft-ui-egui`.

Complete this phase before the first story. The command remains a placeholder until the first story works.

## Phase 3 — US1. Place a line in the active sketch (P1)

**Goal** — Create one selectable line with two clicks and retain it after a save.

**Independent test** — Follow [Place and save a line](quickstart.md#place-and-save-a-line-sc-001-sc-004-sc-005) with Snap grid off. Check both prompts and the original selection. Confirm that only the target sketch changes.

### Tests

- [ ] T006 [P] [US1] Test line creation in `crates/sketch/src/model.rs`. Cover equal points, nonfinite coordinates and ID overflow. Compare the sketch and ID source before and after each failure.
- [ ] T007 [P] [US1] Test the Line status and location in `crates/ui-egui/src/catalogue.rs`. Test the synonym in `crates/ui-egui/src/search.rs`. Use Rectangle for the placeholder test in `crates/ui-egui/src/ribbon.rs`. Test Line activation through the ribbon and search.
- [ ] T008 [P] [US1] Test both point prompts, preview, retry and completion in `crates/ui-egui/src/line_tool.rs`. Test selection, save status, preview exclusion and failed commits in `crates/ui-egui/src/lib.rs`.
- [ ] T009 [P] [US1] Test target isolation and `Project::validate` in `crates/doc/src/lib.rs`. Test a format 1 save and open cycle in `crates/io/src/lib.rs`. Compare the complete project and next ID.

### Implementation

- [ ] T010 [US1] Add `Sketch::add_line` in `crates/sketch/src/model.rs`. Follow the [mutation contract](data-model.md#mutation-contract) and the [SketchPoint.id, SketchPoint.pos, SketchPoint.link and Ids.next rules](data-model.md#permanent-records). Apply the [Element.id, Element.name, Element.style, Element.shape, Shape::Line.a and Shape::Line.b rules](data-model.md#permanent-records). Apply the [Element.visible, Element.locked and Element.link rules](data-model.md#permanent-records).
- [ ] T011 [US1] Implement the [LineTool.first rule](data-model.md#temporary-state-in-the-user-interface) and the [point transitions](data-model.md#state-transitions) in `crates/ui-egui/src/line_tool.rs`. Keep the first point on a retry.
- [ ] T012 [US1] Implement [SketchApp.line_tool](data-model.md#temporary-state-in-the-user-interface) in `crates/ui-egui/src/lib.rs`. Use the ribbon command for both entry points. Keep Line separate from the layer tools. Reject inaccessible targets and discard stale input.
- [ ] T013 [US1] Add the [canvas prompts and preview](contracts/line-tool.md#canvas) in `crates/ui-egui/src/canvas.rs`. Use theme tokens and the current cursor position. Preserve selection over geometry. Return each primary click through `canvas::Out`.
- [ ] T014 [US1] Recheck the target after the controls and before the [Layer.sketch change](data-model.md#permanent-records) in `crates/ui-egui/src/lib.rs`. Commit once and stop Line. On failure, report the reason and stop Line. Preserve the existing save comparison and projection refresh.
- [ ] T015 [US1] Change Line from P to I in `crates/ui-egui/src/catalogue.rs` and `specs/002-ribbon-structure/contracts/command-catalogue.md` in one commit. Keep its location, icon and synonym.
- [ ] T016 [US1] Run `cargo test --workspace`. Run the US1 test in `specs/005-line-tool/quickstart.md`. Verify SC-001, SC-004 and SC-005.

## Phase 4 — US2. Place both points on the grid (P1)

**Goal** — Make both clicks agree with the cursor, preview and coordinates.

**Independent test** — Follow [Check the grid](quickstart.md#check-the-grid-sc-002). Compare both snap states at two zoom levels. Verify the retry after two clicks at the same intersection.

### Tests

- [ ] T017 [P] [US2] Test the two coordinate examples from story 2 in `crates/ui-egui/src/canvas.rs`. Cover both zoom levels, positive and negative ties, hidden grids and Snap points.
- [ ] T018 [P] [US2] Test changes to Snap grid and the interval between clicks in `crates/ui-egui/src/line_tool.rs`. Test a repeated intersection and a successful retry. Check the original first point.

### Implementation

- [ ] T019 [US2] Apply the [position contract](contracts/line-tool.md#position) in `crates/ui-egui/src/canvas.rs`. Use one current [View.cursor_mm position](data-model.md#temporary-state-in-the-user-interface) for the marker, preview and placement. Preserve [LineTool.first](data-model.md#temporary-state-in-the-user-interface) across view changes.
- [ ] T020 [US2] Check display conversion and precision in `crates/ui-egui/src/page_strip.rs`. Add a test for display units without a change to the model point.
- [ ] T021 [US2] Run `cargo test -p sketchcraft-ui-egui`. Verify SC-002 with the grid checks in `specs/005-line-tool/quickstart.md`.

## Phase 5 — US3. Cancel a line and protect the target sketch (P1)

**Goal** — Protect the active sketch at both prompts and during a target change.

**Independent test** — Follow [Cancel and check access](quickstart.md#cancel-and-check-access-sc-003). Check for zero new records after each cancellation or refusal. Confirm that Show retains its visibility change.

### Tests

- [ ] T022 [P] [US3] Test nested groups, inherited locks, sibling flags and a missing target in `crates/doc/src/lib.rs`. Check that a failed reveal leaves the page unchanged.
- [ ] T023 [P] [US3] Test the locked button, category menu, search result, tooltip and Enter in `crates/ui-egui/src/ribbon.rs`. Check that Enter cannot start a different result.
- [ ] T024 [P] [US3] Test both cancellation actions at each prompt in `crates/ui-egui/src/canvas.rs`. Cover right drag, context menus, card gaps, controls, search and dismissal clicks.
- [ ] T025 [P] [US3] Test Show, Cancel, target switches and loss of access in `crates/ui-egui/src/lib.rs`. Include tab replacement with identical IDs, earlier tab closure, tool changes and stale clicks.

### Implementation

- [ ] T026 [US3] Add a page operation in `crates/doc/src/lib.rs` to reveal only the verified target path. Preserve sibling flags and refuse a locked path.
- [ ] T027 [US3] Apply the [access contract](contracts/line-tool.md#command-and-access) to the search button and Enter in `crates/ui-egui/src/ribbon.rs`. Reuse the ribbon lock reason and retain the search rank.
- [ ] T028 [US3] Implement [ShowDialog.target](data-model.md#temporary-state-in-the-user-interface) in `crates/ui-egui/src/lib.rs`. Identify hidden groups and recheck the target before Show. Handle Cancel and Escape. Start Line only after a successful reveal.
- [ ] T029 [US3] Apply the [cancellation transitions](data-model.md#state-transitions) in `crates/ui-egui/src/lib.rs` and `crates/ui-egui/src/line_tool.rs`. Handle tab changes before canvas input. Recheck access after panel actions. Preserve a replacement tool and report lost access.
- [ ] T030 [US3] Route Escape and secondary clicks in `crates/ui-egui/src/lib.rs` and `crates/ui-egui/src/canvas.rs`. Respect popup, window, search and card input. Keep pan and zoom available. Suppress selection and context menus for the cancellation click.
- [ ] T031 [US3] Run `cargo test -p sketchcraft-doc` and `cargo test -p sketchcraft-ui-egui`. Verify SC-003 with the access checks in `specs/005-line-tool/quickstart.md`.

## Phase 6 — Final checks and UI evidence

- [ ] T032 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` from the directory of `Cargo.toml`. If `Cargo.lock` changes, run `scripts/third-party-licenses.sh --check`.
- [ ] T033 Run `cargo run -p sketchcraft`. Inspect the application and repeat `specs/005-line-tool/quickstart.md`. Capture `specs/005-line-tool/screenshot-line.png` with the preview, marker, prompt, ribbon and page strip. Attach the screenshot to the commit description or pull request.
- [ ] T034 Compare the results with SC-001 through SC-005 in `specs/005-line-tool/spec.md`. Record the results in `specs/005-line-tool/quickstart.md`. Check `specs/005-line-tool/tasks.md` for open tasks before delivery.

## Dependencies and execution order

Setup → shared prerequisites → US1 → US2 → US3 → final checks.

US1 supplies the placement flow. US2 verifies the grid positions for that flow. US3 completes cancellation and access checks for both snap states. Finish one story before the next.

### Parallel examples

The [P] tasks use different files within their phase. Complete the tests before the corresponding implementation.

| Phase | Independent test work |
|---|---|
| Shared | T002 and T003 |
| US1 | T006, T007, T008 and T009 |
| US2 | T017 and T018 |
| US3 | T022, T023, T024 and T025 |

## Implementation strategy

Use US1 as the first demonstration with Snap grid off. Deliver all three P1 stories. Mark each task complete when its work passes the applicable checks. Commit per task or story. Start each commit subject with `005-line-tool:` and use an imperative verb.

## Coverage review

| Requirements | Work | Evidence |
|---|---|---|
| FR-001, FR-002 | T004, T007, T012, T014, T015 | SC-001 |
| FR-003, FR-004 | T002, T022, T023, T026–T028 | SC-003 |
| FR-005, FR-007 | T008, T011–T013, T019 | SC-001, SC-005 |
| FR-006, FR-008 | T005, T011, T017–T021 | SC-002 |
| FR-009, FR-013 | T006, T009, T010, T014, T016 | SC-001, SC-003, SC-004 |
| FR-010, FR-011, FR-012 | T024, T025, T029–T031 | SC-003 |

The current document has no separate deactivation state. Follow the [approved access decision](research.md#2-target-identity-and-access-fr-002-through-fr-004-fr-011). Keep the file format and the dependencies unchanged.
