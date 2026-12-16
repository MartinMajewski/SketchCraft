# Scene tree display data

| Source | Identity | Derived display role |
|---|---|---|
| Group node | Group ID | Folder |
| Layer node | Layer ID | Sheet |
| Listed element | ElementRef with layer ID and element ID | Dedicated shape or generic geometry |

Each group can contain groups and layers. Each layer owns one sketch. List each unlinked element once in sketch order. Count those same elements. Traverse sibling layer nodes in reverse order. A Point element can have a row. A shared point alone has no row.

The rendering input consists of the role, logical icon size, display density and row foreground. The role selects one compile-time SVG source. The role and physical pixel size identify a texture within one egui context. Retain texture handles while in use. Replace entries from the previous pixel size when the scale changes. Keep at most eight current handles. Apply the tint at paint time.

Group disclosure uses the existing persistent group ID and defaults to open. Layer disclosure uses the current tab's expanded layer IDs and defaults to closed. A rename changes the name. Collapse hides descendants and retains the parent icon. A new line updates the count and inherits the current disclosure state.

The texture cache is UI state. Project files, clipboard data and undo state require no new field.

## Cache fields

These names describe constraints on the private UI cache.

| Field | Constraint |
|---|---|
| `IconCache.role` | Select one embedded master for each supported role. |
| `IconCache.pixel_size` | Use the nearest positive physical pixel size for the 16-point image. |
| `IconCache.handles` | Keep at most eight current texture handles in one egui context. Replace entries when the physical size changes. |
