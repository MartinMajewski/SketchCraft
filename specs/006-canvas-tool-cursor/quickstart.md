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

## Desktop results for d1beb87

The review used a temporary copy of the Mounting plate sample on macOS. Foreground captures include the system pointer. The window measured 2006 by 1254 points.

| Criterion | Result and evidence |
|---|---|
| SC-001 | Pass. The pointer stayed visible over empty canvas and Top edge. The click [selected Top edge](screenshot-selected.png). The next click [cleared the selection](screenshot-idle.png). |
| SC-002 | Pass. With snap on, the [Line preview](screenshot-line.png) ended at X 170 mm and Y 125 mm. Both snap states placed the second point at the preview end. Pan and zoom kept the first point fixed relative to the geometry. |
| SC-003 | Pass. The Line and [Project icons](screenshot-project.png) matched the ribbon. Project used the raw pointer for the Construction candidate with grid snap on. Insert and Project without a source kept the standard pointer. |
| SC-004 | Pass. Line completion, Escape and Project completion restored the pointer without movement. Search started Line and replaced it with Project at the same pointer position. |
| SC-005 | Pass. The icon moved left at the [right edge](screenshot-edge.png). The Layers card, [menu](screenshot-menuverify.png), search results and hidden layer dialog suppressed the custom cursor. Both positions at the Layers corner passed check 8. |

Cancel kept Line inactive on the hidden layer. Show started Line. The source review found no change to the model, snap calculation, candidate hit test or placement rules.

### Narrow gap — Cross and placement verified

1. Switch off Snap grid and start Line.
2. Move to window position (200, 214) between the ribbon and Layers.
3. Check the [cross and coordinate readout](screenshot-gapbefore.png).
4. Click once and move to window position (650, 536).
5. Check the [preview from the gap](screenshot-gapafter.png).
6. Click again and select the [completed line](screenshot-placed.png).

The cross stayed at the first point. The system pointer disappeared. The page strip showed X −26.24 mm and Y 214.19 mm. The line properties showed X −26.243 mm and Y 214.187 mm. These values agree at the display precision.

### Layers corner — FR-002 and FR-006 verified

With Snap grid off, move Line along the gap toward the right edge of Layers.

- At [window position (258, 214)](screenshot-gap-258.png), the icon moved past the corner of Layers.
- At [window position (260, 214)](screenshot-gap-260.png), the icon also appeared below and to the right of the cross.
- At (200, 214), the gap had insufficient space for the icon. Only the cross appeared.

At all three positions, the cross stayed at the tool point. The icon cleared both cards where it fit. The system pointer returned over the Layers card. The tests `icon_fits_beside_the_layers_corner` and `narrow_card_gap_keeps_the_cross_when_the_icon_cannot_fit` cover these cases.

## Automated results

The format check and strict Clippy check passed. All 77 UI tests and all 134 workspace tests passed. The dependency lock file did not change.
