# Line tool validation guide

Use this guide after implementation. Use Rust stable 1.95 or later and a desktop session. Start in the repository root.

## Automated checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p sketchcraft-sketch
cargo test -p sketchcraft-doc
cargo test -p sketchcraft-io
cargo test -p sketchcraft-ui-egui
cargo test --workspace
cargo run -p sketchcraft
```

All checks must pass. If Cargo.lock changes, run `scripts/third-party-licenses.sh --check`. Use the [test matrix](plan.md#test-matrix) for the expected coverage.

## Place and save a line (SC-001, SC-004, SC-005)

1. Select the Mounting plate project and its Mounting plate page.
2. Activate Holes. Keep Outline visible. Save a copy in a temporary directory.
3. Switch off Snap grid. Select an element. Choose Sketching → Sketch → Draw → Line.
4. Check the [first prompt](contracts/line-tool.md#canvas). Click on geometry. Move the pointer to a different position.
5. Check the second prompt, preview and selection. The project tab must show no change.
6. Save a separate copy during the preview. Check that the copy contains no new points or line.
7. Complete the line with a second click. Check that Line stops and the project tab shows a change.
8. Select the new line. Save and reopen the project. Activate Holes again.
9. Check both end points. Hide Holes. The new line must disappear. Outline must retain its original geometry.

## Check the grid (SC-002)

1. Set the interval to 5 mm. Switch on Snap grid. Hide the grid.
2. Start Line through command search with `segment`.
3. Click near (−6, 4) mm and (9, 11) mm. Check the marker and preview before each click.
4. Expect (−5, 5) mm and (10, 10) mm. Repeat at a different zoom level.
5. Switch off Snap grid. Repeat at both zoom levels. Compare the end points with the free cursor positions.
6. Switch on Snap grid. Click twice within the same grid cell near one intersection.
7. Check the retry prompt. Change the interval and then switch off Snap grid. Check that the first point stays fixed.
8. Click a different position. Expect exactly one line.

Use the automated coordinate tests for exact input positions and half intervals. The page strip shows only two decimal places.

## Cancel and check access (SC-003)

1. Save the project. At each prompt, test Escape and a right-click in separate runs.
2. Check that the preview disappears without a context menu or a project change.
3. Start another preview. Pan with a right drag. Zoom and move the pointer over a card.
4. Return to the canvas. Check the first point. Open a menu and dismiss it with a canvas click.
5. Check that the preview remains active. Switch tools, layers, pages and projects in separate runs.
6. Check that no line follows the switch. Repeat with a lock or hide action during the preview.
7. Lock the active layer. Check the tooltip on the Line button, Draw menu and search result.
8. Press Enter in search with Line first. Check that no tool starts.
9. Unlock and hide the active layer. Try Cancel and Show in separate runs.
10. After Show, cancel Line. Check that the layer stays visible without a new line.
11. Repeat the lock and visibility checks with a parent group in Structure sample.
12. Capture a screenshot of the preview with the marker, prompt, ribbon and page strip visible.
