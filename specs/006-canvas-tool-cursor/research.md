# Research: Canvas tool cursor

## 1. Share the position with the tool

**Decision** — Keep the Line cursor at the tool point. Keep the Project cursor at the pointer position that Project uses to pick candidates.

**Rationale** — The canvas uses its f64 position calculation for Line preview, placement and the coordinate readout. Project uses the raw pointer and a pick tolerance. Line uses `interact_pointer_pos()` for placement and `hover_pos()` otherwise. Project uses `hover_pos()` even for a click. Grid snap would move the Project cross away from its pick centre.

**Alternative** — A system crosshair alone follows the raw pointer. It cannot mark the snapped Line point.

## 2. Derive the cursor from tool state

**Decision** — Line supplies a cursor after successful activation. Project supplies a cursor after the user chooses a source sketch. Insert and ribbon placeholders use the standard pointer.

**Rationale** — The ribbon label can exist during a panel phase or a placeholder. The active Line state and Project source identify which tools can use canvas input.

The Choose Sketch button sets `choosing` and keeps the previous source. The canvas still accepts candidate clicks for that source. Use the same source condition for the cursor.

**Alternative** — A cursor for every ribbon tool label would show icons for tools that cannot use a canvas click.

## 3. Resolve the display after controls

**Decision** — Make the cursor decision after the tool action result and the current input ownership are available.

**Rationale** — The canvas processes input before the floating cards. The application handles Line placement and cancellation after the cards. An early cursor decision can show an old icon after completion or cover a popup.

The application calls `sync_layer_tool` before the ribbon processes commands. A cancelled Project can still have a `ProjectTool` until the next pass. Check the final ribbon command to reject that state. Do not start a tool to determine its cursor.

**Alternative** — Wait for a pointer move to refresh the cursor. This would leave an old cursor when a keyboard action stops a tool.

## 4. Reuse the catalogue icon

**Decision** — Read the existing icon from the command catalogue. Draw it beside the cross with theme colours. Use the current egui cursor output to hide the system pointer only during custom display.

**Rationale** — The catalogue gives the same icon to the ribbon and cursor. The current paint and cursor APIs are sufficient for both parts.

**Alternative** — New cursor images would add assets and repeat the existing icon data.
