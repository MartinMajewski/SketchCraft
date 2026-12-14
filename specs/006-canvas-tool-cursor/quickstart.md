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

## Desktop results for b9484d9

The review used a temporary copy of the Mounting plate sample on macOS. Foreground captures include the system pointer. The window measured 2006 by 1254 points.

| Criterion | Result and evidence |
|---|---|
| SC-001 | Pass. The pointer stayed visible over empty canvas and Top edge. The click [selected Top edge](screenshot-selected.png). The next click [cleared the selection](screenshot-idle.png). |
| SC-002 | Pass. With snap on, the [Line preview](screenshot-line.png) ended at X 170 mm and Y 125 mm. Both snap states placed the second point at the preview end. Pan and zoom kept the first point fixed relative to the geometry. |
| SC-003 | Pass. The Line and [Project icons](screenshot-project.png) matched the ribbon. Project used the raw pointer for the Construction candidate with grid snap on. Insert and Project without a source kept the standard pointer. |
| SC-004 | Pass. Line completion, Escape and Project completion restored the pointer without movement. Search started Line and replaced it with Project at the same pointer position. |
| SC-005 | Partial. The icon moved left at the right edge. The Layers card, [menu](screenshot-menuverify.png), search results and hidden layer dialog suppressed the custom cursor. The narrow gap failed check 8. |

Cancel kept Line inactive on the hidden layer. Show started Line. The source review found no change to the model, snap calculation, candidate hit test or placement rules.

### Open defect — Medium severity — FR-002

1. Switch off Snap grid and start Line.
2. Move to window position (200, 214) between the ribbon and Layers.
3. Check the [pointer and coordinate readout](screenshot-gapbefore.png).
4. Click once and move to window position (650, 536).
5. Check the [preview from the gap](screenshot-gapafter.png).

The canvas accepts the first point at X −26.24 mm and Y 214.19 mm. The user sees the standard pointer instead of the cross and icon. The result occurred twice. A wider gap beside Layers showed the correct cursor.

In `crates/ui-egui/src/canvas.rs:308–311`, `CursorDisplay::paint` returns before it draws the cross if no icon rectangle fits. All eight positions in `icon_rect` intersect cards here. Keep T015 and T017 open until the cursor passes this case. Add a regression test with a narrow gap and a visible centre.

## Automated results

The format check and Clippy passed. All 75 UI tests and all 132 workspace tests passed. The dependency lock file did not change.
