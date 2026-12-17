# Verification: Geometry Control Points

Date: 2026-12-17. Branch: `012-geometry-control-points`.

## Gates (T018)

| Command | Result |
|---|---|
| `cargo fmt --all` | No change |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass, no warnings |
| `cargo test --workspace` | Pass, 213 tests, 0 failed |

## Test count

| Crate | Tests |
|---|---|
| `sketchcraft-geom` | 3 |
| `sketchcraft-sketch` | 24 |
| `sketchcraft-doc` | 41 |
| `sketchcraft-io` | 15 |
| `sketchcraft-ui-egui` | 130 |
| Total | 213 |

The baseline at commit `f03d800` was 179 tests. The feature adds 34 tests.

`Cargo.lock` did not change. `FORMAT_VERSION` stays 1.

## Desktop walkthrough (T019)

Date: 2026-12-17. Commit: `379e2d9`. Build: `cargo build -p sketchcraft`, debug profile, macOS.

Method: `orca computer` sent the clicks and the drags and made the window captures. A small pointer driver moved the system pointer for the cursor checks of steps 3, 4, 5 and 9. `screencapture -C` made the captures that show the cursor. The cursor in the captures has the colour of the system setting of this computer.

| Step | Result | Observation |
|---|---|---|
| 1 | Pass | The app started with the `Mounting plate` sample in the first project tab. |
| 2 | Pass | `Right edge` showed 2 white dots with a dark outline at (248.5, 45.0) and (248.5, 145.0). |
| 3 | Pass | The dot below the pointer became larger and blue. The system cursor changed from the arrow to the open hand. |
| 4 | Pass | The cursor was the closed hand during the drag. The page strip showed `X 235.00 Y 130.00 mm` with Snap grid on. The `Right edge` length changed from 100.000 mm to 86.065 mm. The `Corner fillet` start followed the vertex. See observation 1. |
| 5 | Pass | `Esc` before the release restored the length of 100.000 mm and the old geometry. The project tab showed no change mark. The cursor changed back to the arrow. |
| 6 | Pass | A second drag with a release set the change mark `●`. Save wrote a file outside the repository and removed the mark. After close and open, `Right edge` had the end (235.0, 130.0) and the length 86.065 mm. |
| 7 | Pass | `Corner fillet` showed 3 control points. A drag of the start vertex to (250.0, 145.0) changed the radius to 21.500 mm, and the `Right edge` end and the `Top edge` end followed. A drag of the end vertex changed the end to (218.284, 163.918) at the same radius, and the `Top edge` end followed. |
| 8 | Pass | `Center bore` showed 2 control points. A drag of the circumference point changed the radius from 22.0 mm to 36.5 mm. `Hexagon` on the `Logo` page showed 7 control points (`n + 1`, `n` = 6). A drag of a corner changed the radius from 70.0 mm to 60.208 mm and the rotation from 30° to 25.24°. |
| 9 | Pass | With the `Outline` layer locked, the selection of `Right edge` in the layers panel showed 2 hollow grey dots. The cursor stayed the arrow on the dot and during the press. A drag try changed nothing: the end stayed at (250.0, 145.0) and the length stayed 100.011 mm. |
| 10 | Pass | The dot height was 21 to 22 capture pixels (11 screen points) at 52 %, 102 % and 199 % zoom. |
| 11 | Pass | The screenshots are in `evidence/`. |

Screenshots:

- Step 3: [open-hand cursor on the vertex](evidence/step-3-hover-open-hand.png) and [larger blue dot, capture without the cursor](evidence/step-3-hover-dot.png).
- Step 4: [closed-hand cursor during the drag](evidence/step-4-drag-closed-hand.png) and [moved vertex, fillet and page strip, capture without the cursor](evidence/step-4-drag-dot.png).
- Step 9: [hollow grey dot with the standard pointer](evidence/step-9-locked-hover.png) and [drag try that changes nothing](evidence/step-9-locked-drag.png).

Observations, not failures of a step:

1. In steps 4 to 6, the drag of the `Right edge` vertex changed the fillet radius. The visible arc end then was 3.65 mm below the `Top edge` end, so the outline showed a gap. The stored arc end stayed at (228.5, 165.0), and the visible arc end was at (228.5, 161.35). A drag of the fillet start vertex (step 7) closed the gap. This followed the old research Decision 4. The review fix changed Decision 4: each arc that uses the dragged point keeps its end on its circle.
2. The tab shows the change mark `●` during a drag, before the release. `Esc` removes it.
3. After `Esc`, the page strip showed `X – Y –` until the next pointer movement.
4. The app sets the hand cursors only when its window is the front window. This is the standard macOS behaviour.

The gap of observation 1 was seen in the walkthrough at `379e2d9`. The fix commit of the review findings removes it. The regression test `mounting_plate_right_edge_drag_keeps_the_fillet_joined` verifies the fix. No new desktop run was made.

## Review findings

Fixed in the review fix commit:

- H1: a drag of a point that an arc shares now applies the arc rules for each arc (research Decision 4).
- M1: Paste and Delete do not run during a control point drag.
- M2: the release after a cancelled press does not select (FR-015, FR-022).
- L1: every tool start cancels the drag (FR-023).

Known limits, not fixed:

- L2: `drag_step` uses the camera of the last frame. A pan or zoom during a drag shows one frame late. The code has a `shortcut:` comment.
- L3: a drag of a polygon corner or an arc vertex back to the start can differ in the last bit, so the tab can show a change. The code has a `shortcut:` comment.
- L4: the canvas calls `collect` two times for each frame, and `Page::control_editable` scans for each control point. Select all of 1 000 elements can be slow. SC-004 has no test.
- L5: test gaps: FR-007 (draw order), FR-009 (hollow look drawn), FR-011 for a card and a modal window, FR-015 curve priority at a line vertex, FR-017 dimension label during a drag, SC-004 (1 000 elements).

## Lock symbol amendment (T021 to T025)

The tests `lock_symbol_shows_beside_the_pointer_over_non_editable_control_points` and `construction_line_on_an_unlocked_layer_drags` are new. The first test failed before `CursorDisplay::paint_lock` and passes now. The gates pass.

## Not done yet

- T026: the desktop check and the screenshot of the lock symbol.
- T020: the status line of `spec.md` after the merge into `main`.
