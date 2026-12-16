# Tasks for SVG drawing tool icons

Use the [approved plan](plan.md), [icon contract](contracts/tool-icons.md) and [validation guide](quickstart.md). Paths below start at the repository root.

## Phase 1 — Setup

- [X] T001 Confirm the feature branch and run the UI baseline from `Cargo.toml`. Compare the result with `specs/009-tool-svg-icons/plan.md`.

## Phase 2 — Shared renderer

- [X] T002 Test the Draw mappings in `crates/ui-egui/src/scene_tree_icons.rs`. Check Point, Line, Circle, Arc and Polygon against their exact masters. Check every other catalogue entry for the symbol path.
- [X] T003 Resolve the optional command role in `crates/ui-egui/src/scene_tree_icons.rs`. Use the exact master or the command symbol. Preserve the tree fallback. Apply [Command.label, Command.icon and Role.for_command](data-model.md#field-references-for-implementation).
- [X] T004 Share pixel-aligned texture paint with the cursor painter in `crates/ui-egui/src/scene_tree_icons.rs`. Reuse the current cache. Check texture identity across repeated requests and tints. Check 16-pixel and 32-pixel rasters after density changes. Apply [IconCache.pixel_size and IconCache.handles](data-model.md#field-references-for-implementation).

## Phase 3 — US1, recognize a ribbon tool (P1)

**Independent check** — Line matches the Layers image at both densities in full and compact buttons. All five images appear in Draw and search. A click on either part of a command uses its existing action.

- [X] T005 [US1] Add frame tests in `crates/ui-egui/src/ribbon.rs` for full, compact, pinned, menu and search images. Compare their texture IDs with the tree role. Check button bounds, image and label clicks, lock refusal and the separate pin action.
- [X] T006 [US1] Compose mapped full and compact buttons in `crates/ui-egui/src/ribbon.rs`. Keep one selectable response, the accessible name, tooltips and state tints. Preserve the full label position, minimum sizes and category layout for default and user pins.
- [X] T007 [US1] Compose the category and search rows in `crates/ui-egui/src/ribbon.rs`. Keep each command image and label in one button. Preserve shortcuts, rank, location text, pin controls and keyboard activation. Retain the guards and [Command.status](data-model.md#field-references-for-implementation).
- [X] T008 [US1] Verify the ribbon scenarios in `specs/009-tool-svg-icons/quickstart.md` at 1× and 2×. Attach desktop screenshots of Layers, full and compact buttons, Draw and search. Record the platform, density and results in the guide.

## Phase 4 — US2, identify the active canvas tool (P1)

**Independent check** — The Line image follows both prompts. The preview and endpoint agree with the cross for both snap states. Completion and cancellation restore the pointer without pointer motion.

- [ ] T009 [P] [US2] Update the frame assertions in `crates/ui-egui/src/lib.rs`. Check the Line texture near the cross and the Project glyph during candidate selection. Exercise stationary transitions, ordinary selection, placeholder activation, locked layers, absent hover and control ownership.
- [ ] T010 [P] [US2] Extend the badge tests in `crates/ui-egui/src/canvas.rs`. Exercise the padded SVG at canvas edges, card corners and narrow gaps. Check that insufficient space suppresses only the badge. Retain snap and preview tests.
- [ ] T011 [US2] Pass the final eligible command from `crates/ui-egui/src/lib.rs` to `CursorDisplay::paint` in `crates/ui-egui/src/canvas.rs`. Retain the existing dispatch order, tool guards and repaint requests.
- [ ] T012 [US2] Paint the shared Line texture in `crates/ui-egui/src/canvas.rs`. Fit its padded badge with `icon_rect`. Use [CursorDisplay.line](data-model.md#field-references-for-implementation) for the Line centre. Keep the Project glyph at the raw pointer. Preserve card exclusion, system pointer visibility and theme tokens.
- [ ] T013 [US2] Verify the cursor scenarios in `specs/009-tool-svg-icons/quickstart.md` at 1× and 2×. Attach native screenshots of the active Line cursor. Record snap, placement, cancellation, ownership and Project results alongside the evidence.

## Phase 5 — Final checks

- [ ] T014 Run format, workspace Clippy and workspace tests from `Cargo.toml`. If Cargo.lock changes, run the licence check. Record the results and evidence links in `specs/009-tool-svg-icons/quickstart.md`.

## Dependencies and delivery

Complete setup and the shared renderer before US1. Deliver US1 as the first independently verifiable increment. Complete US2 after US1. Finish with T014. Run the UI tests before each story commit. Mark completed tasks in this file with each commit.

US1 widget changes share `ribbon.rs`. Keep them sequential. After T007, the desktop checks can run independently of the UI test suite. For US2, T009 and T010 can proceed in parallel before T011. Both stories require the same command lookup and texture cache.

## Requirement coverage

| Specification | Tasks |
|---|---|
| FR-001, FR-006 | T002–T004, T009, T012 |
| FR-002, FR-003, SC-001, SC-002 | T004–T008, T013 |
| FR-004, SC-003 | T009–T013 |
| FR-005, SC-004 | T005–T013 |
