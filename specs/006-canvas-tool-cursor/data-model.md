# Data Model: Canvas tool cursor

## Transient cursor data

| Data | Source | Use |
|---|---|---|
| Canvas bounds and pointer position | Current canvas response and actual card rectangles | Check input ownership and place the icon. |
| Line anchor | Screen projection of the current Line tool position | Centre the Line cross. |
| Project anchor | Raw canvas pointer position | Centre the Project cross on the pick position. |
| Cursor mode | Settled tool state and input owner | Show the system pointer, the Line cursor or the Project cursor. |
| Tool icon | Existing command catalogue | Identify the tool beside the cross. |

The cursor mode depends on the current UI pass. Do not add a persistent tool or cursor flag. No project, undo or file record changes.

## State transitions

| Event | Cursor result over the canvas |
|---|---|
| Open a project or select geometry while idle | Standard pointer |
| Request access to a hidden layer | Dialog cursor until approval and successful activation |
| Start Line on an editable sketch | Line cross and icon |
| Place the first Line point | Line cross and icon |
| Complete or cancel Line | Standard pointer |
| Start Project before a source choice | Standard pointer |
| Choose a source for Project | Project cross and icon |
| Choose Sketch again with a source | Project cursor while the canvas still accepts candidate clicks |
| Finish or cancel Project | Standard pointer |
| Replace a tool | Resolve from the new tool and its current phase |
| Enter a card, menu or dialog | Cursor for that control |
| Return to the canvas | Resolve from the active tool and its current phase |

Keep display anchors separate from placement events. A position used to draw a cursor does not cause a click or a project change.
