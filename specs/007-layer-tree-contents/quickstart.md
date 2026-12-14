# Validate the Layers panel

Use the feature branch with stable Rust and a desktop display. Run these commands from the repository root after implementation.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p sketchcraft
```

## Inspect rows and state (SC-001, SC-002, SC-004)

1. Open the Mounting plate sample tab. Check that each layer shows a count and zero child rows.
2. Expand Holes. Compare the count with its child rows. Exclude the projected edge from both.
3. Check the indentation, regular item names and shape labels against the bold layer header.
4. Select a child. Verify that Holes becomes active. Shift-click another child to add it to the selection.
5. Collapse Holes. Confirm that the selection and canvas geometry remain visible.
6. Activate Outline by name. Check that its child rows stay closed.
7. Expand Outline. Switch to Logo study. Check that its Outline starts collapsed despite the identical sample IDs.
8. Return to Mounting plate. Visit the Logo page and return. Confirm that Outline stays expanded.
9. Save the project. Toggle disclosure. Check that the project tab stays clean.
10. Open the same file while its tab exists. Verify that its expansion state persists.
11. Close that tab and reopen the saved file. Verify that all layers start collapsed.

## Check groups and tools (FR-004, FR-005, FR-008)

1. In Structure sample, expand a layer inside a group. Close and reopen the group. Verify the layer stays expanded.
2. Toggle visibility and lock where permitted. Check the canvas and confirm that the child list retains its state.
3. Start Project on an editable layer. Choose Sketch. Expand a candidate layer and verify that the tool still awaits a choice.
4. Click an eligible layer name. Check the source indication. Cancel and repeat with Insert from Sketch.

## Place lines (SC-003)

1. Activate a visible, unlocked layer. Collapse it. Record its count, the active layer and the layer order.
2. Start Line. Click two distinct canvas points. Repeat the operation twice.
3. Check that the count increased by three. Verify the layer count, order, active layer and disclosure state.
4. Select a line on the canvas. Clear the selection. Verify that its layer stays collapsed.
5. Expand the layer. Select a new line by name. Place one more line and verify its child row appears.
6. Start Line and cancel after the first point. Verify that the count stays the same.
7. Select Add layer. Verify one new collapsed layer with a count of zero.
8. Capture a screenshot with one populated layer expanded and another collapsed.

## Verification results

- The UI crate passed 84 tests. The workspace passed 141 tests. The format and Clippy checks passed.
- The [desktop screenshot](screenshot-layer-contents.png) shows four child rows in Holes and a collapsed Outline.
- The desktop run confirmed child selection, Shift selection and the separate layer name and disclosure controls.
- Three Line placements increased Outline from five to eight items. A fourth appeared under the expanded layer. Escape kept the count at nine.
- Add layer showed a collapsed Layer 4 with a count of zero. Project and Insert from Sketch accepted source choices after disclosure.
- T011 remains open for independent desktop verification. The background controls did not verify project-tab changes or the native Save and Open dialogs.
- Verify group collapse and inherited controls on the desktop. The UI crate tests cover these actions and the tab and file lifecycle.
