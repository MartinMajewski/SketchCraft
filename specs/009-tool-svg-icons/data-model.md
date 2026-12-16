# Display data and state

| Record | Fields and relationship |
|---|---|
| Catalogue command | Its label identifies the command. Its symbol supplies the text fallback. Its status and existing guards control activation. |
| Optional image role | Point, Line, Circle, Arc and Polygon each refer to the existing role of the same name. All other commands have no role. |
| Context texture cache | The current pixel size and SVG source identify a cached texture or failure. Each surface borrows a handle for paint. |
| Cursor display | The painter, bounds, hover position and optional Line point describe one frame. The final eligible command selects the badge contents. |

The existing project format and ribbon preferences require no new fields. Pin changes affect command visibility. Density changes affect raster size. Neither change starts a tool.

Line activation enters the first point prompt. The first point advances Line to the second prompt. Both prompts use the Line image. Completion or cancellation restores the standard pointer. Project waits for a source before candidate selection can use its symbol. A placeholder can become the ribbon tool without a canvas operation.

## Field references for implementation

These names identify the fields in the table for task references.

- `Command.label` identifies the catalogue command.
- `Command.icon` supplies its catalogue symbol.
- `Command.status` identifies its existing command status.
- `Role.for_command` denotes the optional image role in the table.
- `IconCache.pixel_size` denotes the current raster size.
- `IconCache.handles` associates each SVG source with its texture or a failed lookup.
- `CursorDisplay.line` holds the optional screen position of the Line point.
