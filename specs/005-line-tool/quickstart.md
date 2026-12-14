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

## Verification of 744d4e0 on macOS, 2026-12-14

The reviewer ran `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`. Both checks passed. All 122 workspace tests passed. A separate run passed all 27 document tests and 65 UI tests. Cargo.lock did not change.

The reviewer ran `cargo run -p sketchcraft` and used temporary project files. The [Line preview screenshot](screenshot-line.png) shows Hole C, the ribbon, the second prompt, the marker and the page strip.

### T016 — Placement and files (SC-001, SC-004, SC-005)

The promoted Line button showed the first prompt. A click on Hole C kept the selection and showed the second prompt. Both prompts gave the Escape action. The project tab showed no change. The original file and the Save As copy during the preview matched byte for byte.

The second click stopped Line. Holes gained one selectable line. The file comparison showed two new points with IDs 73 and 74 and one line with ID 75. The next ID advanced from 73 to 76. No other sketch changed.

The reviewer closed the project and used the native Open dialog. In Holes, the selected line retained its start at (63.404, 150.468) mm and end at (220.247, 88.732) mm. When the reviewer hid Holes, the line disappeared. Outline retained five elements.

### T021 — Grid (SC-002)

Search for `segment` started Line. With the grid hidden, both clicks used the 5 mm interval. The saved points matched the cursor at the display precision.

| Zoom | Snap grid | First point in mm | Second point in mm |
|---|---|---|---|
| 32% | On | (−5, 5) | (10, 10) |
| 32% | Off | (−5.84, 3.64) | (9.18, 11.14) |
| 25% | On | (−5, 5) | (10, 10) |
| 25% | Off | (−5.84, 3.32) | (8.76, 10.62) |

The desktop clicks used positions near the specification coordinates. The test `cursor_positions_match_both_snap_states_at_two_zooms` checked the exact specification coordinates and half intervals.

Two clicks at (155, 155) mm produced the retry prompt. The reviewer changed the interval to 10 mm and switched off Snap grid. The next click added one line. The saved first point remained at (155, 155) mm. The second point was (249.655, 46.080) mm.

### T031 — Cancellation and access (SC-003)

- Escape and a right-click stopped Line at each prompt. No context menu appeared.
- A right drag moved the sheet by 60 points horizontally and 35 points vertically. The preview retained its first point after pan and zoom. It disappeared over Properties and returned on the canvas.
- A canvas click dismissed the Draw menu without a new point. The preview remained active.
- A change of tool, layer, page or project stopped Line. A lock or hide action also stopped it.
- The Line button, Draw menu and search result each showed “The active layer is locked.” Enter on the locked result started no tool.
- Cancel left Holes hidden. Show revealed Holes. Escape then left Holes visible. After the cancellation checks, the saved project matched the prior copy byte for byte.
- In Structure sample, the Show dialog identified Reference as the hidden parent of Centre lines. Show revealed the group. A lock on Reference stopped the preview and disabled Line. After unlock, the notice disappeared and Line became available. The tool stayed inactive. The regression test `line_lock_notice_clears_after_the_parent_group_unlocks` also passed.

### T033 and T034 — Result

All five success criteria passed. The [preview screenshot](screenshot-line.png) accompanies the verification commit.

## Final verification of 44448f2 on macOS, 2026-12-14

The reviewer ran `cargo run -p sketchcraft` and activated Centre lines in Structure sample. The reviewer made Reference visible and removed its lock. Each test started with a new Line command and one point.

| Action | Result | Result after the reverse action |
|---|---|---|
| Hide Reference with the eye control | Line stopped. The ribbon reported a hidden layer. | The [geometry returned and the notice cleared](screenshot-visible.png). |
| Lock Reference | Line stopped. The ribbon reported a lock and disabled Line. | The notice cleared and Line became available. |
| Hide Centre lines with its own eye control | Line stopped. The ribbon reported a hidden layer. | The geometry returned and the notice cleared. |

Line stayed inactive after each test. Centre lines retained its five elements. No test added a line.

The format check and strict workspace Clippy check passed. All 123 workspace tests passed, including 66 UI tests. Both notice tests also passed in a separate run of `cargo test -p sketchcraft-ui-egui notice_clears`. Cargo.lock did not change.

All 34 tasks remain complete. The [accepted Line preview](screenshot-line.png) has no changes. No verification issue remains open.
