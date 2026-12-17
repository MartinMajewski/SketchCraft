# Implementation Plan: Geometry Control Points

**Branch**: `012-geometry-control-points` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md) (approved 2026-12-17) | **Plan Approval**: The user approved this plan on 2026-12-17.

**Input**: Feature specification from `specs/012-geometry-control-points/spec.md`

## Summary

Show contrast-rich control points on the selected elements of the active sketch. Let the user grab an editable control point and move or transform the element in real time. L1 (`sketchcraft-sketch`) gets a control point key, a control point set for each shape and one atomic drag method that validates all affected elements before a mutation. L2 (`sketchcraft-doc`) adds the effective layer lock check and refreshes the projections after each drag step. L5 (`sketchcraft-ui-egui`) draws the dots, does the hit test, sets the `Grab` and `Grabbing` cursors and keeps a page snapshot for `Esc` and the other cancel events. The file format stays at version 1.

## Technical Context

**Language/Version**: Rust stable, edition 2024

**Primary Dependencies**: `egui` `0.37`, `eframe` `0.37`, `serde` `1`, `serde_json` `1` (zero new crates)

**Storage**: SketchCraft JSON project file, `FORMAT_VERSION = 1`, zero schema changes and zero migration steps

**Testing**: `cargo test --workspace`. Unit tests in L1, L2 and L3. Headless frame tests in `crates/ui-egui/src/canvas.rs` with the current test fixture.

**Target Platform**: Desktop (macOS, Windows, Linux). L0 to L2 stay free of UI toolkits and stay wasm-friendly.

**Project Type**: Layered Rust workspace, desktop 2D vector CAD application

**Performance Goals**: One drag step clones one page and checks only the affected elements. A sketch with 1 000 elements updates in the frame of the pointer movement (SC-004).

**Constraints**: Zero `unwrap`, `expect`, `panic!` or `unsafe` outside tests. Colours only from `theme.rs` tokens. All text in ASD-STE100.

**Scale/Scope**: Changes in L1, L2, L3 (tests only) and L5. `apps/sketchcraft` stays unchanged.

## Constitution Check

*GATE: Checked before Phase 0 research and checked again after Phase 1 design. Both checks pass.*

| Principle | Before research | After design |
|---|---|---|
| I. Precision Is the Product | **Pass**. Model values stay `f64` mm. | **Pass**. The drag position is in mm. Screen points set only the dot size, the picking tolerance and the drag threshold, as the constitution permits. The snap reuses `cursor_position`. |
| II. Spec Before Code | **Pass**. The user approved the spec on 2026-12-17. | **Pass**. This plan waits for user approval. No code changes before the approval. |
| III. Layered Workspace | **Pass**. The work fits L1, L2 and L5. | **Pass**. `ControlKey` and `drag_control` in L1 have no egui types. L2 adds the lock rule. Only L5 uses `Pos2` and `CursorIcon`. |
| IV. Never Crash | **Pass**. Errors are `Result`s. | **Pass**. `Sketch::drag_control` validates before mutation. An error leaves the sketch unchanged. The UI keeps the last valid page. |
| V. Tested Logic, Lean Code | **Pass**. Each crate gets unit tests. | **Pass**. Two small new modules, zero new crates, zero new theme tokens, zero traits. One `// shortcut:` comment for the save during a drag. |
| VI. Clean-Room | **Pass**. No external code. | **Pass**. Original design. `Cargo.lock`, `ATTRIBUTION.md`, `LICENSE-BRAND` and `NOTICE` stay unchanged. The cursors are system cursors, not brand assets. The lock badge (amendment 2026-12-17) reuses the lock glyph of the layers panel and adds no icon file. |

**Baseline Verification (`f03d800`)**:
- `cargo fmt --all --check`: Passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed.
- `cargo test --workspace`: Passed all **179** baseline tests (`3` in `sketchcraft-geom`, `18` in `sketchcraft-sketch`, `36` in `sketchcraft-doc`, `14` in `sketchcraft-io`, `108` in `sketchcraft-ui-egui`, `0` in `sketchcraft`).

## Project Structure

### Documentation (this feature)

```text
specs/012-geometry-control-points/
├── spec.md                         # Approved specification
├── plan.md                         # This implementation plan
├── research.md                     # Phase 0 decisions (Decision 1 to Decision 12)
├── data-model.md                   # Phase 1 L1 and L2 operations, L5 drag state
├── quickstart.md                   # Phase 1 test and desktop validation guide
├── checklists/
│   └── requirements.md             # Spec quality checklist (16 of 16 pass)
└── contracts/
    └── canvas-control-points.md    # Phase 1 canvas contract: look, hit test, cursor, drag
```

### Source Code (repository root)

```text
crates/
├── geom/                    # L0: unchanged
├── sketch/
│   └── src/
│       ├── control.rs       # L1 (new): ControlKey, ControlPoint, control_points, can_drag, drag_control, tests
│       └── lib.rs           # L1: module and re-exports
├── doc/
│   └── src/
│       └── lib.rs           # L2: Page::control_editable, Page::drag_control, tests
├── io/
│   └── src/
│       └── lib.rs           # L3: round-trip tests after a drag (no format change)
└── ui-egui/
    └── src/
        ├── control.rs       # L5 (new): collect, hit test, draw, ControlDrag
        ├── canvas.rs        # L5: call control.rs, cursor, selection guard, drag position, tests
        └── lib.rs           # L5: Tab.control_drag, cancel_control_drag, Esc priority, cancel events

apps/
└── sketchcraft/             # Binary crate: unchanged
```

**Structure Decision**: Keep the current workspace layout and add no crates. Put the shape rules in a new L1 module `crates/sketch/src/control.rs`, because `model.rs` has 1 218 lines. Put the canvas part in a new L5 module `crates/ui-egui/src/control.rs`, because `canvas.rs` has 1 129 lines. See [research.md](research.md), [data-model.md](data-model.md), [contracts/canvas-control-points.md](contracts/canvas-control-points.md) and [quickstart.md](quickstart.md).

## Requirement Coverage

| Requirement | Design element |
|---|---|
| FR-001 to FR-003 | `ControlKey`, `Sketch::control_points` with one exhaustive `match` (Decisions 1, 2) |
| FR-004 to FR-009 | `control::collect` and the draw step in L5 (Decisions 8, 10) |
| FR-010 to FR-015 | Hit test, `Grab` and `Grabbing` cursors, lock badge, selection guard (Decisions 8, 11, 13) |
| FR-016 to FR-020 | Drag threshold, `cursor_position`, `Sketch::drag_control`, `Page::drag_control` (Decisions 3, 4, 5, 9) |
| FR-021 to FR-023 | `ControlDrag.before`, `Tab::cancel_control_drag` (Decision 7) |
| FR-024, FR-025 | `Page::control_editable`, `Sketch::can_drag` (Decisions 3, 5) |
| FR-026, FR-027 | No join or merge code. `drag_control` changes only positions and values (Decision 3). |

## Delivery Sequence

1. **L1 and L2 model operations**: Add `crates/sketch/src/control.rs` with tests for each shape, each invalid case and each refusal. Add `Page::control_editable` and `Page::drag_control` with lock, group lock, projection and `Mounting plate` tests. Add the L3 round-trip test.
2. **L5 display (US1)**: Add `crates/ui-egui/src/control.rs` with `collect` and the draw step. Call it from `canvas::show` after the dimension label. Add headless tests for the visibility table.
3. **L5 hover and cursor (US2)**: Add the hit test, the hover look and the `Grab` cursor. Add the selection guard for a press on a control point. Add headless cursor tests.
4. **L5 drag (US3)**: Add `Tab.control_drag`, the drag threshold, the drag position, the release rule and the cancel events. Give `Esc` for a control drag priority over the tool stop in `lib.rs`. Add headless drag and cancel tests.
5. **L5 protection (US4)**: Add the non-editable look and the refusal tests for a locked element, a locked layer, a locked group and projected geometry.
6. **Verification**: Run the workspace gates and the desktop walkthrough in [quickstart.md](quickstart.md). Take screenshots.

## Complexity Tracking

No constitution violations. The table is empty.

## Amendment 2026-12-17: Lock symbol

The user asked for a lock symbol beside the pointer over a non-editable control point (spec FR-014, Clarifications). The design reuses the tool badge of spec 006 and the lock glyph of the layers panel ([research.md](research.md), Decision 13). The change is in `crates/ui-egui/src/canvas.rs` (`CursorDisplay.locked`, `CursorDisplay::paint_lock`) and `crates/ui-egui/src/lib.rs` (the call when no tool is active). The Constitution Check stays **Pass** for all six principles. The new tasks are in Phase 8 of [tasks.md](tasks.md).
