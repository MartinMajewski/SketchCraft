# Validation Guide: Geometry Control Points

Run these checks after the implementation. See [contracts/canvas-control-points.md](contracts/canvas-control-points.md) for the expected values and [data-model.md](data-model.md) for the operations.

## 1. Workspace gates

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The baseline at commit `f03d800` has 179 tests. After the feature, the count must be higher, and all tests must pass.

## 2. Focused crate tests

| Command | Required evidence |
|---|---|
| `cargo test -p sketchcraft-sketch` | `control_points` gives 1, 2, 2, 3 and `n + 1` keys with correct positions. `drag_control` gives each rule of research Decision 4 to 0.001 mm. Shared points move all users. Each invalid case and each refusal leaves the sketch equal to its copy before the call. |
| `cargo test -p sketchcraft-doc` | `Page::drag_control` refuses a locked layer and a locked group. It refreshes projections in other layers. On `Mounting plate`, a drag of the `Corner fillet` start moves the `Right edge` end, and the `Top edge` start stays on the arc. `Project::validate` passes after each drag. |
| `cargo test -p sketchcraft-io` | A project saved after a drag on each shape type opens equal. `FORMAT_VERSION` stays 1. |
| `cargo test -p sketchcraft-ui-egui` | Headless frames check the visibility table, the hit test, the cursor table and the drag table of the contract. `Esc` restores the page and `Tab::changed`. A release at the start position leaves `Tab::changed` false. A press on a control point does not change the selection. |

## 3. Desktop walkthrough

1. Run `cargo run -p sketchcraft`. Open the `Mounting plate` sample.
2. Select `Right edge`. Confirm 2 white dots with a dark outline at its vertices.
3. Move the pointer onto a vertex. Confirm the larger blue dot and the open-hand cursor.
4. Press and drag the vertex with Snap grid on. Confirm the closed-hand cursor, grid positions in the page strip and the `Corner fillet` that follows.
5. Press `Esc` before the release. Confirm the old geometry and no change mark on the project tab.
6. Drag again and release. Confirm the change mark. Save, close and reopen. Confirm the new geometry.
7. Select `Corner fillet`. Confirm 3 control points. Drag the start vertex and the end vertex. Confirm that the connected edges follow.
8. Select a circle and a polygon. Confirm 2 and `n + 1` control points. Drag the circumference point and a corner.
9. Lock the layer. Select an element in the layers panel. Confirm hollow grey dots and the standard pointer with the lock symbol beside it. Confirm that a drag changes nothing. Repeat with a construction line of the locked `Construction` layer and with a projected line.
10. Zoom in and out. Confirm that the dot size stays the same.
11. Unlock the `Construction` layer. Drag a construction line vertex. Confirm that the line follows the pointer.
12. Take a screenshot of steps 3, 4 and 9 for the evidence.
