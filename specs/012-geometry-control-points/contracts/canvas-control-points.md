# Contract: Canvas Control Points

This contract defines the visible behaviour of control points on the canvas. Tests in `crates/ui-egui/src/canvas.rs` and `crates/ui-egui/src/control.rs` check it.

## 1. Visibility

| Condition | Control points |
|---|---|
| No tool accepts canvas input, and the selection holds one or more visible elements of the active layer | Shown for each selected element |
| A tool accepts canvas input (Line, Project with a source) | Hidden |
| The element or its layer is hidden | Hidden for that element |
| The element is on a layer that is not active | Hidden for that element |

## 2. Look

All sizes are screen points. They do not change with the zoom. All colours come from `crates/ui-egui/src/theme.rs`.

| State | Shape | Diameter | Fill | Outline |
|---|---|---|---|---|
| Editable | Filled circle | 8.0 | `T.sheet` | 1.5 in `T.chrome` |
| Hover or drag | Filled circle | 10.0 | `T.accent` | 1.5 in `T.chrome` |
| Non-editable | Hollow circle | 8.0 | none | 1.5 in `T.text_dim` |

The canvas draws control points after all elements, the Project candidates and the dimension label.

## 3. Hit test

- The picking tolerance is 6.0 screen points from the centre of the control point.
- The nearest control point in the tolerance wins. On equal distance, the later control point in drawing order wins.
- One sketch point gives one control point. The last selected element in drawing order owns it.
- A control point has priority over the element outline at the same pointer position.
- The pointer over a card, a menu or a modal window gives no hover state.

## 4. Cursor

| Pointer state | Cursor |
|---|---|
| Idle, over an editable control point | `Grab` (open hand) |
| Primary button down after a press on an editable control point, inside or outside the canvas | `Grabbing` (closed hand) |
| Idle, over a non-editable control point (all FR-024 cases) | `Default` (standard pointer) with the lock badge |
| Idle, over empty canvas or geometry | `Default` (spec 006, FR-001) |
| A tool accepts canvas input | Precision cross and tool icon (spec 006, FR-002) |

### Lock badge

- The badge holds the lock glyph "🔒" in `T.text` on a `T.panel` fill.
- The badge uses the same placement as the tool icon of spec 006 (`icon_rect`). It stays inside the canvas and clear of cards. If no position fits, the canvas omits only the badge.
- The badge shows only while the pointer is over a non-editable control point. It does not show during a tool, over a card, a menu or a modal window.

## 5. Drag

| Input | Result |
|---|---|
| Press on an editable control point | Drag pressed. No selection change. |
| Movement of more than 3.0 screen points | The drag starts. The geometry follows the drag position on each frame. |
| Snap grid on | The drag position is the nearest grid intersection. |
| Snap grid off | The drag position is the free pointer position. |
| Drag position gives an invalid element | The geometry keeps its last valid state. |
| Release | One project change. No change if the geometry equals the geometry before the press. |
| `Esc` before the release | The page returns to its exact state before the press. `Esc` does not also stop a tool in that frame. |
| Page, tab, tool or active layer change | Same as `Esc`. |
| Press or drag on a non-editable control point | No geometry change. The usual click rules apply. |

The page strip shows the drag position during a drag. The dimension label of a single selection shows the current value on each frame.

## 6. Drag rules for each key

| Element | Key | New state |
|---|---|---|
| Point | `Point(p)` | `p` at the drag position |
| Line | `Point(a)` or `Point(b)` | That vertex at the drag position. The other vertex stays. |
| Circle | `Point(center)` | Centre at the drag position. Radius stays. |
| Circle | `Circumference` | Radius = distance from the centre to the drag position |
| Arc | `Point(center)` | Centre, start and end move by the same offset |
| Arc | `Point(start)` | Start at the drag position. End on its angle at the new radius. |
| Arc | `Point(end)` | End on the drag direction at the current radius |
| Polygon | `Point(center)` | Centre at the drag position. Radius, sides and rotation stay. |
| Polygon | `Corner(k)` | Radius and rotation change so that corner `k` is at the drag position |
