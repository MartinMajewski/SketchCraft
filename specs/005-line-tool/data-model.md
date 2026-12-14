# Line tool data model

## Temporary state in the user interface

| Owner | Value | Rule |
|---|---|---|
| SketchApp | Optional Line tool `SketchApp.line_tool` | At most one tool can use canvas input. |
| Line tool | `LineTarget.tab`, `LineTarget.page_id` and `LineTarget.layer_id` | Cancel before the target tab closes or changes. Adjust the index if an earlier tab closes. |
| Line tool | Optional first point `LineTool.first` | Keep a copy of the exact model position until completion or cancellation. |
| Show dialog | Original target `ShowDialog.target` | Check identity and access again before Show. The tool has no first point. |
| View | Optional cursor position `View.cursor_mm` | Use a model Point in millimetres. Clear it when the pointer leaves the canvas. |

The preview joins the first point and the current cursor position. The preview has no ID. A change to the camera or the grid never changes the first point.

## State transitions

| State | Event | Result |
|---|---|---|
| Idle | Start on an editable target | Request the first point. |
| Idle | Start on a hidden, unlocked target | Offer Show and Cancel. Keep Line inactive. |
| Idle | Start on a locked or unavailable target | Give the reason. Stay idle. |
| Show dialog | Show on the same eligible target | Reveal the target path. Request the first point. |
| Show dialog | Cancel, Escape or invalid target | Close the dialog without a visibility change. |
| First point prompt | Valid primary click | Keep the point. Request the second point. |
| Second point prompt | Equal position | Keep the first point. Request a different second point. |
| Second point prompt | Distinct position | Add the line once. Stop Line. |
| Either prompt | Cancel, change of tool or change of target | Discard the first point. Release canvas input. |
| Either prompt | Loss of access or operation error | Discard the first point. Stop Line and give the reason. |

A tool change must preserve the new tool. A change of visibility through Show is a separate project change.

## Permanent records

Use the current [project file contract](../004-datamodel-and-file-operations/contracts/project-file.md).

- The active layer owns the sketch in `Layer.sketch`. Only that sketch receives the three records.
- Each of the two new points has a fresh `SketchPoint.id`. Each `SketchPoint.pos` holds finite f64 coordinates in millimetres. Each `SketchPoint.link` is empty. Positive y points up.
- The line has a fresh `Element.id`. Set `Element.name` to Line and `Element.style` to the default style. Use `Shape::Line` for `Element.shape`. Assign the point IDs to `Shape::Line.a` and `Shape::Line.b` in click order. Set `Element.visible` to true and `Element.locked` to false. Leave `Element.link` empty.
- The project ID source advances `Ids.next` by three. The selection, constraints, projections and other sketches retain their values.

## Mutation contract

`Sketch::add_line` takes the project ID source and two model points. It returns the element ID or a `SketchError`.

1. Reject nonfinite coordinates and equal positions. Compare coordinates directly without a screen tolerance.
2. Check that `ids.next.checked_add(3)` succeeds.
3. Copy the ID source. Use `add_point` twice and `add_element` once on an empty temporary sketch.
4. If any call fails, return its error without a change to the target or its ID source.
5. Append the two points and the element. Replace the ID source with the copy.

The caller supplies a valid project and verifies target access immediately before the call. The equal position case in the user interface allows another click. The sketch check also protects direct callers. Existing files retain the same validation rules.
