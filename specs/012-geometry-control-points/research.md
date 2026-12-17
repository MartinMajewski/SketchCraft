# Research and Design Decisions: Geometry Control Points

All decisions agree with the code at commit `f03d800`. The technical context has no open questions.

## Decision 1: Control point identity in L1 (`sketchcraft-sketch`)

- **Decision**: Add a new module `crates/sketch/src/control.rs`. It holds `ControlKey` and `ControlPoint`. `ControlKey::Point(Id)` names a sketch point. `ControlKey::Circumference` names the circle radius point. `ControlKey::Corner(u32)` names a polygon corner.
- **Rationale**: The line vertices, the arc vertices and all midpoints are sketch points (`Shape::points`). The circle circumference point and the polygon corners are not sketch points (`model.rs`, `Shape::Polygon` comment). One small key type covers both cases with zero egui types.
- **Alternatives considered**: A plain index into a list of control points breaks when a future shape adds a control point. A key of `(Id, usize)` hides the difference between a shared sketch point and a value position.

## Decision 2: One control point set for each shape (FR-001 to FR-003)

- **Decision**: Add `Sketch::control_points(&self, element: Id) -> Vec<ControlPoint>`. It uses one `match` on `Shape`. A future shape variant gets a compile error until it adds its arm.
- **Rationale**: The exhaustive `match` enforces FR-003 at compile time. The positions come from `Sketch::resolve`, so the dots agree with the drawn outline.
- **Details**:
  - `Point`: `Point(p)` at `p`.
  - `Line`: `Point(a)`, `Point(b)`.
  - `Circle`: `Point(center)`, `Circumference` at `center + (radius, 0)`.
  - `Arc`: `Point(center)`, `Point(start)`, `Point(end)`. The end position is `center + r * unit(end - center)`, because the stored `end` gives only the end angle (`model.rs`, research D4 of spec 004).
  - `Polygon`: `Point(center)`, then `Corner(k)` for `k` in `0..sides` at the angle `rotation_deg + 360 * k / sides`. This agrees with `Entity::polyline`.
- **Alternatives considered**: A trait for each shape is a speculative abstraction. The workspace uses `match` on `Shape` in all other places.

## Decision 3: Atomic drag with validation before mutation (FR-019, FR-020, FR-027)

- **Decision**: Add `Sketch::drag_control(&mut self, element: Id, key: ControlKey, to: Point) -> Result<(), SketchError>`. The method calculates all new point positions and the new shape first. It then checks every element that refers to a moved point and the grabbed element. Only if all checks pass, it writes the changes.
- **Rationale**: Constitution IV requires that a failed operation leaves the document unchanged. A shared point (for example, `Corner fillet` shares `start` and `end` with `Right edge` and `Top edge` in `Mounting plate`, `crates/doc/src/sample.rs`) can make a different element invalid.
- **Validation rules** (a failure returns `SketchError::BadValue` with ASD-STE100 text):
  - `to` must be finite.
  - A line must have a length of more than `1e-9` mm.
  - A circle or a polygon radius must be finite and more than 0 mm (`Shape::check_values`).
  - For an arc, the start point and the end point must each be more than `1e-9` mm from the centre.
  - For an arc, the start angle and the end angle must differ by more than `1e-9` degrees. `Sketch::resolve` changes a sweep of 0 into 360 degrees, so this case needs its own check.
- **Refusals before calculation**:
  - The element is not in the sketch: `SketchError::NotFound`.
  - The element or a moved point has `link.is_some()`: `SketchError::ReadOnly`.
  - The element is locked, or a different element that refers to a moved point is locked: `SketchError::BadValue("A locked element uses this point.")`.
  - The key does not belong to the element: `SketchError::BadValue`.
- **Alternatives considered**: A sequence of `move_point` and `set_shape` calls can fail half way and leave a partial change.

## Decision 4: Drag rules for each key (FR-019)

- **Decision**: These rules give the new state for the drag position `d`:
  - `Point(p)` of a point, a line or a polygon or circle centre: `p = d`.
  - `Circumference` of a circle: `radius = |d - center|`.
  - `Point(center)` of an arc: move `center`, `start` and `end` by `d - center`. The arc keeps its radius and its angles. The three ids are different (`check_shape` refuses a point that an element uses two times).
  - `Point(start)` of an arc: `start = d`. Then `end = center + |d - center| * unit(end - center)`. The end stays on the end angle at the new radius, and a shared end point follows the true arc end.
  - `Point(end)` of an arc: `end = center + |start - center| * unit(d - center)`.
  - `Corner(k)` of a polygon: `radius = |d - center|` and `rotation_deg = atan2(d - center) - 360 * k / sides`, normalized to `[0, 360)`.
  - The arc rules apply to each point, not to each owner element. If the dragged sketch point is the centre or the start of any arc, that arc also moves its points as above. The grabbed element can be a line or a circle. Each arc that uses the point stays joined. If the point is the end of an arc and the grabbed element is not that arc, the end goes to `d` and the arc start moves on its own ray from the centre to the radius `|d - center|`. The start then moves the points that share it. A drag of the end through the arc itself keeps the rule above.
- **Rationale**: Each rule changes only the grabbed element, the elements that share a moved sketch point and the arcs that use the grabbed point (FR-027). The arc rules keep the stored end point on the arc, so connected geometry stays joined. A drag of the `Right edge` top vertex of the `Mounting plate` moves the `Corner fillet` end, and the `Top edge` stays joined.
- **Alternatives considered**: An arc end drag that writes `end = d` keeps the angle but puts the end point off the arc. A connected line would then end at a position that is not the visible arc end.

## Decision 5: Page-level editability and drag in L2 (`sketchcraft-doc`)

- **Decision**: Add `Page::control_editable(&self, r: ElementRef, key: ControlKey) -> bool` and `Page::drag_control(&mut self, r: ElementRef, key: ControlKey, to: Point) -> Result<(), SketchError>` in `crates/doc/src/lib.rs`.
- **Rationale**: Only L2 knows the effective lock of a layer through its groups (`Page::layers`, `LayerView.locked`). `Page::drag_control` refuses a locked layer with `SketchError::LockedLayer`, calls `Sketch::drag_control`, then calls `Page::refresh_projections` (FR-017). `control_editable` runs the same checks without a mutation, so the UI and the model share one rule (FR-024).
- **Alternatives considered**: A check in L5 only would duplicate the lock rule and could disagree with the model.

## Decision 6: File format (L3, `sketchcraft-io`)

- **Decision**: Keep `FORMAT_VERSION = 1` with zero schema changes and zero migration steps.
- **Rationale**: A drag changes only `SketchPoint.pos` and the `Shape` values `radius` and `rotation_deg`. These fields already exist in format 1. Add one save and open round-trip test after a drag on each shape type.

## Decision 7: Drag session state and snapshot (L5, FR-021 to FR-023)

- **Decision**: Add `pub(crate) control_drag: Option<ControlDrag>` to `Tab` in `crates/ui-egui/src/lib.rs`. `ControlDrag` holds the page index, the active layer, the `ElementRef`, the `ControlKey`, the press position in screen points, a `started` flag and `before: Page`.
- **Rationale**: `Tab::changed` compares `project != saved`. A restore of the exact `before` page gives the exact change status from before the drag. Each frame clones `before`, applies `Page::drag_control` with the current drag position and keeps the result only on `Ok`. This gives the last valid state on an error and has no drift from repeated small changes.
- **Release rule**: On release, if the page equals `before`, write `before` back. The project then stays unchanged (FR-021).
- **Cancel rule**: `Tab::cancel_control_drag` writes `before` back to `pages[page]`. These events call it: `Esc`, `Tab::show_page`, `SketchApp::activate_project` (for the old tab), a tool start, an active layer change and a blocked canvas (menu, modal or About window).
- **Alternatives considered**: A snapshot of the sketch only does not restore the projections in other layers of the page. A clone of the full project costs more and gives no benefit, because a drag changes one page only.

## Decision 8: Hit test, priority and occlusion (L5, FR-010, FR-011, FR-015)

- **Decision**: Add `crates/ui-egui/src/control.rs`. A function collects the control points of the selected, visible elements of the active layer in drawing order. It removes duplicates of `ControlKey::Point(id)`: the last element in drawing order keeps the key. The hit test takes the nearest control point within 6 screen points. On a tie, the later control point in drawing order wins.
- **Rationale**: `Page::nearest` uses the same "later wins" rule for elements. The canvas `response.hover_pos()` is `None` over cards, because the cards are areas above the central panel. The `menu_open` flag (`canvas_blocked`) blocks the hover state under menus and modal windows.
- **Selection priority**: A primary press on an editable control point creates `ControlDrag`. While `control_drag` is `Some`, or on the frame of its release, the canvas skips `crate::select`. A press on a non-editable control point does not create `ControlDrag`, so the usual click rules apply.

## Decision 9: Drag threshold and drag position (FR-016, FR-018)

- **Decision**: The drag starts when the pointer moves more than 3 screen points from the press position. The drag position is `cursor_position(&cam, view, pointer)` in `canvas.rs`. This function applies `view.snap_grid` and `view.grid_mm` on each frame, so a change of Snap grid takes effect on the next movement.
- **Rationale**: The egui click distance is larger than 3 points, so the plan uses its own threshold. The reuse of `cursor_position` gives the same snap as Line (spec 005, FR-006). The canvas sets `view.cursor_mm` to the drag position, so the page strip shows it.
- **Pointer outside the canvas**: While the primary button is down, the canvas reads `ui.input(|i| i.pointer.latest_pos())`. The drag continues outside the canvas rectangle and commits on release.

## Decision 10: Display and theme tokens (FR-006, FR-007, FR-009)

- **Decision**: Draw the control points after all elements, the Project candidates and the dimension label. Use current `theme.rs` tokens only:
  - Editable: a filled circle, diameter 8 points, fill `T.sheet`, outline `1.5` points in `T.chrome`.
  - Hover and drag: a filled circle, diameter 10 points, fill `T.accent`, outline `1.5` points in `T.chrome`.
  - Non-editable: a hollow circle, diameter 8 points, outline `1.5` points in `T.text_dim`.
- **Rationale**: The light fill shows on the dark `T.canvas`. The dark outline shows on the light `T.sheet` and on the grid. The hover fill differs from the white editable fill and has a larger size. The hollow look differs from both. The sizes are screen points, so they do not change with the zoom.
- **Alternatives considered**: New theme tokens give no visible benefit for this feature. A later light theme can add them.

## Decision 11: Cursor integration with spec 006 (FR-012 to FR-014)

- **Decision**: In the idle canvas state, `canvas::show` calls `ctx.set_cursor_icon(egui::CursorIcon::Grab)` over an editable control point. While `control_drag` is `Some`, it calls `set_cursor_icon(egui::CursorIcon::Grabbing)`, also outside the canvas. In all other idle cases, the cursor stays `Default`.
- **Rationale**: `CursorDisplay::paint` in `canvas.rs` sets `CursorIcon::None` and paints the precision cross only when a tool accepts canvas input. The control points do not show in that state (FR-004), so the two rules never apply at the same time. The test `idle_canvas_keeps_the_pointer_and_coordinates_with_either_snap_state` has no selection, so it stays valid.

## Decision 13: Lock symbol beside the pointer (FR-014, amendment 2026-12-17)

- **Decision**: `canvas::show` sets a flag `locked` on `CursorDisplay` when the pointer is over a non-editable control point in the idle canvas state. In `crates/ui-egui/src/lib.rs`, when no tool accepts canvas input and no control is open, the app calls a new method `CursorDisplay::paint_lock(cards)`. It paints the lock glyph "🔒" (the glyph of `crates/ui-egui/src/layers.rs`) in a `T.panel` badge with `T.text`. It places the badge with `icon_rect`, so the badge stays inside the canvas and clear of cards (spec 006, FR-006). It does not call `set_cursor_icon`, so the standard pointer stays.
- **Rationale**: The tool badge of spec 006 already solves the placement at canvas edges and cards. The glyph needs no new icon file, so `LICENSE-BRAND` and `NOTICE` stay unchanged. The flag uses the current `Shown.editable` value, so the badge and the refusal share one rule (FR-024).
- **Alternatives considered**: A custom lock cursor needs a platform cursor image and a new asset. A badge without `icon_rect` could go below a card or outside the canvas.

## Decision 12: Constraints and undo

- **Decision**: A drag does not solve or check constraints. Constraints keep their references and values. A commit is one change of `Tab.project`, as all other edits.
- **Rationale**: The solver and the command engine (L4) do not exist yet (spec Assumptions). `Sketch::move_point` already documents the same rule.
- **Known limit**: A save shortcut during a drag saves the geometry of that frame. The code gets a `// shortcut:` comment. The command engine (L4) removes this limit.
