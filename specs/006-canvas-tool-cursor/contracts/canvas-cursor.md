# Canvas cursor contract

## Input ownership

The canvas uses the standard pointer when no tool accepts canvas input. This includes ordinary selection, placeholder commands and a tool that waits for panel input.

Cards, menus, search and dialogs use their usual cursors. The custom cursor appears only when the canvas accepts input for the tool. A gap between cards can accept canvas input.

## Tool display

| Tool | Cross centre | Icon |
|---|---|---|
| Line | Point that Line will place, with the current grid snap setting | Line catalogue icon |
| Project with a source sketch | Raw pointer position for the candidate hit test | Project catalogue icon |

Require the final Line command and an active `LineTool` for Line. For Project, require the final Project command and a `ProjectTool` for the active tab and page. Its `source` must be present. The `choosing` flag alone does not disable candidate clicks.

If the canvas has no hover position, leave the system cursor unchanged. If the snapped centre falls outside the canvas or under a card, keep the system pointer visible. Do not move the tool point.

Show one cross at the tool point. Hide the system pointer while the cross is visible. Place one tool icon beside the cross wherever it fits. Keep the icon clear of the cross and controls. At a card corner, try a small change to the icon position. If no adjacent position has sufficient space, omit only the icon. Keep the cross at the tool point.

Update the cursor when the tool starts, changes, completes or stops. A new pointer event is unnecessary. The temporary cursor does not change hit tests, previews, selection, placement, pan, zoom or coordinate readout.
