# Validation Guide: Reorder Layer Tree Items

Run these verification checks after implementation. Use the workspace Rust toolchain and run desktop checks for visual layout and screenshots.

## 1. Focused Crate Tests

| Command | Required evidence |
|---|---|
| `cargo test -p sketchcraft-sketch` | Verify `Sketch::reorder_element` across front, middle, back and no-op targets. Confirm interleaved projected elements, shared points, constraints and `Project::validate` stay intact. Verify refusal on unknown IDs, projected elements and out-of-range gaps with zero mutation. |
| `cargo test -p sketchcraft-doc` | Verify `Page::can_move_node` and `Page::move_node` for sibling moves, nested group extraction to root, and moves into open, collapsed or empty groups. Verify self-cycle refusal, descendant-cycle refusal, layer-parent refusal and no-op preservation of IDs, sketches and projections. |
| `cargo test -p sketchcraft-io` | Save and reopen a version 1 project after group moves, layer moves with projections and intra-sketch element moves. Confirm exact project equality, `FORMAT_VERSION == 1` and `Project::validate`. |
| `cargo test -p sketchcraft-ui-egui` | Verify full-width box containers, zero `"▸"` / `"▾"` chevrons, depth left borders and collapsed group bottom borders (`2.0` to `9.0` pt cap). Verify double-click disclosure, grab-area drags, preview bar depth selection, `Esc` cancel and tool or lock guards. |

## 2. Desktop Acceptance Walkthrough

1. Run `cargo run -p sketchcraft` and open the `Structure sample` on page 1.
2. Confirm every visible row sits in a full-width rectangular box with a grab area, zero lines and zero chevrons.
3. Double-click a group label to collapse it and confirm its bottom border grows with its direct child count. Double-click it again to reopen it and confirm the bottom border returns to `1` point.
4. Double-click a layer label to open its list and confirm left borders step by `4` points per depth.
5. Hold a nested group's grab area, preview root and sibling-group slots with the highlight bar, and release. Confirm the entire subtree moves and the canvas redraws at once.
6. Drag a group over itself or a child and confirm no internal preview bar appears and release makes zero changes.
7. Drag a layer with projections into a collapsed group, then drag it to the top of the page root. Confirm the active sketch, visibility, lock state, projections and front-to-back canvas order stay valid.
8. Open a layer with two lines that intersect and drag the bottom line to the top row. Confirm it draws in front on the canvas and cannot drop onto another layer.
9. Start a grab-area drag and press `Esc` before mouse release. Confirm the preview bar disappears and the project remains unchanged.
10. Start the `Project` tool and confirm all grab areas disable with `"Stop the active tool first."`. Cancel the tool, lock one layer and confirm the layer moves while its geometry grab areas stay disabled.
11. Save the project, close the tab and reopen the file. Confirm all group, layer and intra-sketch orders match, then capture a screenshot.

## 3. Final Workspace Quality Gates

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
