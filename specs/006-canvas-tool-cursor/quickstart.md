# Validation Guide: Canvas tool cursor

## Start the application

Run the following command from the repository root.

```sh
cargo run -p sketchcraft
```

Open a sample project. Choose a visible, unlocked layer with geometry.

## Desktop checks

1. Move across empty canvas and over a line. Click the line and then clear the selection. Verify the standard pointer in each state.
2. Start Line with grid snap on. Compare the cross, the preview end and the page strip. Confirm the second point. Verify that the point appears at the cross and the standard pointer returns.
3. Repeat with grid snap off. Pan and zoom after the first click. Verify that the first point stays fixed. Press Escape with the pointer still over the canvas. Verify that the standard pointer returns.
4. Leave the pointer over the canvas. Use command search to start Line and then replace it with Project. Verify that the Line cursor disappears without pointer movement.
5. Verify the standard pointer before you choose a source. Click Choose Sketch. Select a different source layer with geometry.
6. With grid snap on, pick a candidate between grid intersections. Verify that the Project cross follows the pointer between grid positions. Check the icon against the ribbon. Press Enter. Verify that the standard pointer returns without pointer movement.
7. Start Insert from Sketch or a placeholder command. Verify the standard pointer over the canvas.
8. Start Line and move to a canvas gap, an edge and a card. Open search, a menu and a dialog. Verify the cursor for each input owner. Close the control and return to the canvas.
9. Start Line on a hidden layer. Cancel the request and verify the standard pointer. Repeat and approve the request. Verify the Line cursor when the canvas accepts input.
10. Save screenshots of the standard pointer and the cross with the Line icon. If the screen capture cannot include the system pointer, record its state in the desktop results.

## Workspace checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Compare the results with SC-001 through SC-005 in the [specification](spec.md). Add screenshot links to the feature evidence.

## Desktop results

- Check 1. The desktop click selected Top edge. The next click cleared the selection. The coordinate readout updated after both clicks.
- The window capture omits the system pointer. The pointer still needs direct desktop verification. See [the idle screenshot](screenshot-idle.png).
- Check 2. With grid snap on, the cross and Line icon appeared at the preview end. The second click added the line at X 120 mm and Y 135 mm.
- Check 3. With grid snap off, the first click reported X 86.14 mm and Y 126.93 mm. Later background input did not confirm pan, zoom or Escape.
- Checks 5 and 6. Project accepted Construction as its source and showed the Project icon. An off-grid click selected a candidate. Enter completed Project.
- Checks 7 through 9. Insert entered its panel phase. The Line icon fit near the right edge. Cancel kept Line inactive on the hidden layer. Show started Line.
- The desktop tool sends background pointer events. It cannot show the physical pointer. Some background events caused no visible change.
- Use the foreground desktop to confirm the system pointer and the remaining parts of checks 3 through 9. Repeat the search replacement with a stationary pointer.
- See [the Line screenshot](screenshot-line.png) for the cross, icon, preview and coordinates.

## Automated results

- All 75 UI crate tests passed. The tests cover selection, Line, Project, input ownership and cursor output across passes.
- The workspace format and Clippy checks passed. All 132 workspace tests passed. The dependency lock file did not change.

| Criterion | Evidence |
|---|---|
| SC-001 | The tests confirm the standard pointer. Direct desktop observation remains open. |
| SC-002 | The tests confirm both snap states. The desktop confirms previews and placement with grid snap on. |
| SC-003 | The tests and desktop captures confirm both catalogue icons. |
| SC-004 | The tests confirm completion, Escape and replacement with a stationary pointer. The desktop confirms Line and Project completion. |
| SC-005 | The tests confirm the edge and control cases. The desktop confirms the right edge. Direct observation of control cursors remains open. |
