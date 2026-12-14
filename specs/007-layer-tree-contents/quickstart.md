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

## Independent desktop verification

The reviewer ran the debug application at commit `9f4caf6` on macOS. The reviewer used foreground input and a temporary copy of Mounting plate.

| Check | Observed result |
|---|---|
| Fresh sample | Construction, Holes and Outline started collapsed. Their counts were 2, 4 and 5. |
| Item rows and selection | Holes showed Hole A, Hole B, Hole C and Center bore. The projected edge had no row. After Shift selection and collapse, Properties showed “2 elements selected”. |
| Tab and page identity | Outline stayed closed after activation by name. After expansion, its five rows appeared. Logo study kept its own Outline closed. The Logo page showed Mark collapsed. The first page restored the five Outline rows. |
| Native Save and Open | Save wrote a 28,069-byte temporary project. Disclosure kept the saved tab clean. Open reused the tab and its four visible Holes rows. After Close Project, Open restored counts 2, 4 and 5 with all layers collapsed. |
| Group controls | In Structure sample, Reference initially hid and locked Centre lines. Group collapse hid its five child items. Group expansion restored them. Group visibility changed the reference geometry on the canvas. The five rows stayed expanded. The inherited lock blocked Project until unlock. |
| Active layer and source | Project kept its source prompt after disclosure. A name click marked Engraving as the source with zero selected items. Centre lines retained its active accent. Insert from Sketch showed “Bracket / Engraving” and enabled Take This Sketch. |
| Line and Add layer | Three completed lines increased Outline from 5 to 8. Construction and Holes kept their positions and counts. A fourth line appeared beneath expanded Outline. Escape kept its count at 9. Add layer added one collapsed header with count 0. |
| Canvas selection | An additional line gave collapsed Outline a count of 10. A canvas click showed its Line properties. A blank canvas click cleared the selection. Outline stayed collapsed. |

The independent format and Clippy checks passed. All 141 workspace tests passed, including 84 UI tests. The review found no open defect.
