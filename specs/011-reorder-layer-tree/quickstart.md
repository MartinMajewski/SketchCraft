# Validation Guide: Reorder Layer Tree Items

Run these verification checks after implementation. Use the workspace Rust toolchain and run `./target/release/sketchcraft` for desktop visual layout and screenshots.

## 1. Focused Crate Tests

| Command | Required evidence |
|---|---|
| `cargo test -p sketchcraft-sketch` | Verify `Sketch::reorder_element` across front, middle, back and no-op targets. Confirm interleaved projected elements, shared points, constraints and `Project::validate` stay intact. Verify refusal on unknown IDs, projected elements and out-of-range gaps with zero mutation. |
| `cargo test -p sketchcraft-doc` | Verify `Page::can_move_node` and `Page::move_node` for sibling moves, nested group extraction to root, and moves into open, collapsed or empty groups. Verify self-cycle refusal, descendant-cycle refusal, layer-parent refusal and no-op preservation of IDs, sketches and projections. |
| `cargo test -p sketchcraft-io` | Save and reopen a version 1 project after group moves, layer moves with projections and intra-sketch element moves. Confirm exact project equality, `FORMAT_VERSION == 1` and `Project::validate`. |
| `cargo test -p sketchcraft-ui-egui` | Verify full-width box containers, zero `"▸"` / `"▾"` chevrons, `T.text_dim` depth left borders and `2.0 + min(k, 8)` pt clickable collapsed bottom borders on groups and layers. Verify single-click `[+k]` / `[−]` disclosure pills, double-click label disclosure, grab-area drags, preview bar depth selection, `Esc` cancel and tool or lock guards. |

## 2. Desktop Acceptance Walkthrough

1. Build `./target/release/sketchcraft`, launch the app and inspect the `Mounting plate` tab first.
2. Confirm `Construction`, `Holes` and `Outline` show `4`, `6` and `7` pt bottom borders and `+2`, `+4`, `+5` pills.
3. Click `+4` on `Holes` (or its thick bottom border). Confirm `Holes` shows `[−]`, uses a `1`-pt bottom border and keeps `Outline` active.
4. Switch to `Structure sample` (`Bracket` page) and collapse `Reference` via its `[−]` pill. Confirm `Reference` shows `+1` and a `3`-point high-contrast bottom border.
5. Open `Slots` inside `Features` -> `Details` and confirm `T.text_dim` left borders step by `4` points across depths `1`, `2` and `3`.
6. Hold a nested group's grab area, preview root and sibling-group slots with the highlight bar, and release. Confirm the entire subtree moves and the canvas redraws at once.
7. Drag a group over itself or a child and confirm no internal preview bar appears and release makes zero changes.
8. Drag a layer with projections into a collapsed group, then drag it to the top of the page root. Confirm the active sketch, visibility, lock state, projections and front-to-back canvas order stay valid.
9. Open a layer with two lines that intersect and drag the bottom line to the top row. Confirm it draws in front on the canvas and cannot drop onto another layer.
10. Start a grab-area drag and press `Esc` before mouse release. Confirm the preview bar disappears and the project remains unchanged.
11. Start the `Project` tool and confirm all grab areas disable with `"Stop the active tool first."`. Cancel the tool, lock one layer and confirm the layer moves while its geometry grab areas stay disabled.
12. Capture updated screenshots of `Mounting plate` and `Structure sample` under `specs/011-reorder-layer-tree/evidence/`.

## 3. Final Workspace Quality Gates

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
```
