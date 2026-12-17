# Implementation Plan: Reorder Layer Tree Items

**Branch**: `011-reorder-layer-tree` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md) (approved 2026-12-16, refined 2026-12-17) | **Plan Approval**: Approved on 2026-12-16 and 2026-12-17.

**Input**: Feature specification from `specs/011-reorder-layer-tree/spec.md`

## Summary

Replace tree connector lines and chevrons in the Layers panel with full-width rectangular box containers. Each box shows hierarchy depth in its `T.text_dim` left border (`d * 4.0` points for `d >= 1`). Collapsed groups and layers (`k >= 1`) show a clickable `T.text_dim` bottom border (`2.0 + min(k, 8)` pt) and a `[+k]` / `[−]` pill button. Label double-click also toggles disclosure, and a right-side grab area starts single-item drag moves for groups, layers and intra-sketch geometry. Implement atomic reorder methods in `sketchcraft-sketch` (L1) and `sketchcraft-doc` (L2), and verify version 1 JSON persistence in `sketchcraft-io` (L3). Drive hit zones, the preview bar, `Esc` cancel and immediate canvas repaint in `sketchcraft-ui-egui` (L5).

## Technical Context

**Language/Version**: Rust stable, edition 2024, workspace minimum Rust `1.95`

**Primary Dependencies**: `egui` `0.37`, `eframe` `0.37` (`persistence`), `serde` `1` and `serde_json` `1` (zero new crates)

**Storage**: SketchCraft JSON project file (`FORMAT_VERSION = 1`, zero schema changes or migrations)

**Test Suite**: `cargo test --workspace` with unit tests in L1, L2 and L3 plus headless frame tests via `egui::Context::run_ui` in `crates/ui-egui/src/layers.rs`

**Target Platform**: Desktop (`macOS`, `Windows`, `Linux`); core crates L0–L2 remain platform-independent and wasm-friendly

**Project Type**: Layered Rust workspace desktop 2D vector CAD application

**Performance Goals**: Single-pass `O(N)` validation and tree or sketch permutation; 60 fps panel layout and immediate next-frame canvas repaint on drop

**Constraints**: Zero `unwrap`, `expect`, `panic!` or `unsafe` outside tests. Use only `crates/ui-egui/src/theme.rs` colour tokens, draw procedural grab marks with zero new brand or SVG files, and write all text in ASD-STE100.

**Scale/Scope**: Changes in L1 (`sketchcraft-sketch`), L2 (`sketchcraft-doc`), L3 (`sketchcraft-io` tests) and L5 (`sketchcraft-ui-egui`); baseline workspace has 162 tests at commit `6e8df12`

## Constitution Check

*GATE: Checked before Phase 0 research and re-checked after Phase 1 design.*

| Principle | Pre-research and post-design evaluation |
|---|---|
| I. Precision Is the Product | **Pass**. Model coordinates stay exact in `f64` millimetres. Tree and sketch moves reorder intact nodes and elements without coordinate or constraint changes; screen pixels only select drop slots. |
| II. Spec Before Code | **Pass**. The user approved [spec.md](spec.md) and this plan on 2026-12-16 and approved the 2026-12-17 border and pill refinement before code updates. |
| III. Layered Workspace | **Pass**. Dependencies stay downward only. L1 (`sketchcraft-sketch`) owns intra-sketch reorder, L2 (`sketchcraft-doc`) owns `Page` node moves, L3 (`sketchcraft-io`) tests JSON round-trips, and L5 (`sketchcraft-ui-egui`) owns UI state. |
| IV. Never Crash | **Pass**. Both `Sketch::reorder_element` and `Page::move_node` validate all preconditions on immutable borrows before mutation and return `Result<bool, SketchError>`. Refused or cancelled drags leave the document unchanged. |
| V. Tested Logic, Lean Code | **Pass**. L1, L2, L3 and L5 each receive focused unit tests. The design adds zero new crates, format versions or speculative wrappers. |
| VI. Clean-Room | **Pass**. All UI layout, procedural grab marks and algorithms are original to SketchCraft and use current `theme.rs` tokens. `Cargo.lock`, `LICENSE-BRAND` and `NOTICE` stay unchanged. |

**Baseline Verification (`6e8df12`)**:
- `cargo fmt --all --check`: Passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed.
- `cargo test --workspace`: Passed all **162** baseline tests (`3` in `sketchcraft-geom`, `15` in `sketchcraft-sketch`, `31` in `sketchcraft-doc`, `13` in `sketchcraft-io`, `100` in `sketchcraft-ui-egui`, `0` in `sketchcraft`).

## Project Structure

### Documentation (this feature)

```text
specs/011-reorder-layer-tree/
├── plan.md                  # This implementation plan
├── research.md              # Phase 0 technical decisions (D1–D8)
├── data-model.md            # Phase 1 L1/L2 operations and L5 drag state
├── quickstart.md            # Phase 1 crate test and desktop validation guide
├── checklists/
│   └── requirements.md      # Spec quality checklist (16/16 passed)
└── contracts/
    └── layers-panel.md      # Phase 1 box-container and drag interaction contract
```

### Source Code (repository root)

```text
crates/
├── geom/                    # L0: unchanged
├── sketch/
│   └── src/
│       └── model.rs         # L1: Sketch::reorder_element + unit tests
├── doc/
│   └── src/
│       └── lib.rs           # L2: Page::can_move_node, Page::move_node + unit tests
├── io/
│   └── src/
│       └── lib.rs           # L3: format v1 round-trip persistence tests
└── ui-egui/
    └── src/
        ├── layers.rs        # L5: box containers, borders, double-click, grab area, preview bar, tests
        ├── lib.rs           # L5: Tab.layer_drag lifecycle, Esc priority, page-switch cleanup
        ├── canvas.rs        # L5: unchanged draw loop (back-to-front for layers and elements)
        └── theme.rs         # L5: current dark theme tokens reused (zero inline Color32)

apps/
└── sketchcraft/             # Binary crate: unchanged
```

**Structure Decision**: Keep the current Cargo workspace layout with zero new crates or modules. Put intra-sketch order logic in `crates/sketch/src/model.rs`, page-tree moves and cycle checks in `crates/doc/src/lib.rs`, and round-trip file tests in `crates/io/src/lib.rs`. Put box-container layout and pointer drag state in `crates/ui-egui/src/layers.rs` and `crates/ui-egui/src/lib.rs`. See [research.md](research.md), [data-model.md](data-model.md), [contracts/layers-panel.md](contracts/layers-panel.md) and [quickstart.md](quickstart.md).

## Delivery Sequence

1. **L1 and L2 model operations**: Implement and unit-test `Sketch::reorder_element` in `crates/sketch/src/model.rs` and `Page::can_move_node` plus `Page::move_node` in `crates/doc/src/lib.rs`. Add version 1 save and open round-trip tests in `crates/io/src/lib.rs`.
2. **L5 box containers, borders and disclosure controls (US1)**: Replace tree lines and chevrons in `crates/ui-egui/src/layers.rs` with full-width boxes, `T.text_dim` depth borders and `2.0 + min(k, 8)` pt clickable collapsed bottom borders. Add single-click `[+k]` / `[−]` bordered disclosure pills, keep double-click label disclosure, list elements in reverse order and draw procedural grab areas.
3. **L5 drag moves, preview bar and guards (US2, US3, US4)**: Add `Tab.layer_drag`, target slot and depth resolution, the horizontal `T.accent` preview bar and `Esc` cancel priority in `crates/ui-egui/src/lib.rs`. Enforce tool and lock guards, preserve the active sketch, trigger immediate canvas repaint and add headless drag unit tests.
4. **Verification**: Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and the `Mounting plate` plus `Structure sample` desktop checks in [quickstart.md](quickstart.md).
