# Tasks for scene tree SVG icons

The user approved the [specification](spec.md), the [plan](plan.md) and the artwork licence. Implement one story at a time. Tick each task after verification. Commit per task or story with the subject prefix `008-scene-tree-icons`.

## Phase 1 — Dependency setup

- [X] T001 Add resvg 0.50 with default features disabled to `crates/ui-egui/Cargo.toml`. Resolve the workspace `Cargo.lock`.
- [X] T002 Regenerate `THIRD-PARTY-LICENSES.txt` with `scripts/third-party-licenses.sh`. Run the same script with `--check`. Commit the generated list with the dependency change.

## Phase 2 — Shared renderer

- [X] T003 Declare the private icon module in `crates/ui-egui/src/lib.rs`. Implement fallible SVG rasterization in `crates/ui-egui/src/scene_tree_icons.rs`. Upload premultiplied RGBA pixels.
- [X] T004 Implement the context-local texture cache in `crates/ui-egui/src/scene_tree_icons.rs`. Apply [data-model.md](data-model.md) fields `IconCache.pixel_size` and `IconCache.handles`. Tint the texture at paint time.
- [X] T005 Test malformed input, 1× and 2× rasterization, texture reuse across tints, and cache replacement in `crates/ui-egui/src/scene_tree_icons.rs`.

## Phase 3 — US1, identify each row type (P1)

The first usable increment shows three distinct silhouettes. In Structure sample, expand a group and its layer. Check the three roles in grayscale. Collapse the parent and check its image.

- [X] T006 [US1] Add role and collapse tests in `crates/ui-egui/src/layers.rs`. Include a nested group, an empty layer, a renamed row and an expanded layer.
- [X] T007 [P] [US1] Draw the original tabbed folder in `assets/icons/scene-tree/group.svg`. Follow the [master contract](contracts/layers-panel.md).
- [X] T008 [P] [US1] Draw the original folded sheet in `assets/icons/scene-tree/layer.svg`.
- [X] T009 [P] [US1] Draw the original open three-point chain in `assets/icons/scene-tree/geometry.svg`.
- [X] T010 [US1] Embed the three masters in `crates/ui-egui/src/scene_tree_icons.rs`. Apply [data-model.md](data-model.md) field `IconCache.role`. On render failure, try the generic image once.
- [X] T011 [US1] Integrate the images in `crates/ui-egui/src/layers.rs`. Keep group labels passive. Give each selectable image and name one response. Preserve the accessible name and focus order. Retain the text action if both images fail.
- [X] T012 [US1] Verify image and name accessibility in `crates/ui-egui/src/layers.rs`. Check the row name, selectable role and absence of an extra image focus stop. Check membership, counts, order, indentation and disclosure against spec 007.
- [X] T013 [US1] Credit the three actual asset paths in `ATTRIBUTION.md`. Record SketchCraft contributors and LicenseRef-SketchCraft-Brand. Credit the SolidCraft implementation idea separately with its revision and UI code path. Run `cargo test -p sketchcraft-ui-egui`.

## Phase 4 — US2, identify geometry and use the controls (P2)

Expand an editable layer with a Line and a Circle. Check the endpoints, closed curve and both type labels. Click each image and name. Exercise the separate controls.

- [ ] T014 [US2] Add geometry mapping and unknown-type fallback tests in `crates/ui-egui/src/scene_tree_icons.rs`.
- [ ] T015 [P] [US2] Draw the original isolated point in `assets/icons/scene-tree/point.svg`.
- [ ] T016 [P] [US2] Draw the original segment with two distinct endpoints in `assets/icons/scene-tree/line.svg`.
- [ ] T017 [P] [US2] Draw the original closed round outline in `assets/icons/scene-tree/circle.svg`.
- [ ] T018 [P] [US2] Draw the original open curve in `assets/icons/scene-tree/arc.svg`.
- [ ] T019 [P] [US2] Draw the original straight-sided outline in `assets/icons/scene-tree/polygon.svg`.
- [ ] T020 [US2] Map the five shapes in `crates/ui-egui/src/scene_tree_icons.rs`. Use the generic image for an unmapped kind. Preserve type text in `crates/ui-egui/src/layers.rs`.
- [ ] T021 [US2] Test all eight master masks in `crates/ui-egui/src/scene_tree_icons.rs`. Check dimensions, distinct shapes, visible ink and transparent margins at both densities.
- [ ] T022 [US2] Test clicks on images and names in `crates/ui-egui/src/layers.rs`. Cover Shift selection, passive groups, source choice and refusal. Verify separate disclosure, visibility and lock actions.
- [ ] T023 [US2] Verify state styles and tooltips in `crates/ui-egui/src/layers.rs`. Check active, inactive, selected, hidden, locked, reference and source rows. Verify new Line placement preserves layer expansion.
- [ ] T024 [US2] Add the five actual geometry paths to `ATTRIBUTION.md`. Check all eight credits against `LICENSE-BRAND` and `NOTICE`. Run `cargo test -p sketchcraft-ui-egui`.

## Phase 5 — Desktop evidence and release checks

- [ ] T025 Run the native desktop procedure in `specs/008-scene-tree-icons/quickstart.md` with `cargo run -p sketchcraft`. Capture real 1× and 2× views. Save the screenshots beside the guide. Record the platform, density, fixture and results. Check grayscale, controls, dim states and the image margins. Attach the evidence to the change description.
- [ ] T026 Run `cargo fmt --all`, workspace Clippy with all targets and denied warnings, and `cargo test --workspace`. Run `scripts/third-party-licenses.sh --check`. Record the results in `specs/008-scene-tree-icons/quickstart.md`.

## Dependencies and parallel work

Complete setup, the renderer, US1, US2 and desktop verification in that order. In US1, T007 through T009 use separate files and can proceed together. In US2, T015 through T019 use separate files and can proceed together. Complete each set of masters before its integration task.

## Acceptance coverage

| Specification | Evidence |
|---|---|
| FR-001, FR-002, SC-001 | Three row roles, shape tests and grayscale desktop inspection in T006–T012 and T025 |
| FR-003, SC-002 | Five shape mappings, fallback, retained type labels and desktop verification in T014–T021 and T025 |
| FR-004, SC-003 | Density, collapse and state checks in T005, T006, T021, T023 and T025 |
| FR-005, SC-004 | Accessible label, tool guards and separate control actions in T011, T012, T022 and T025 |
| FR-006 | Membership, order, counts, selection and new Line disclosure in T012, T022 and T023 |
