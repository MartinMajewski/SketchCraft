# Line tool interface contract

## Command and access

Keep the [catalogue](../../002-ribbon-structure/contracts/command-catalogue.md) entry at Sketching → Sketch → Draw. Keep the promoted position, icon, label Line and synonym segment. Change only the status from P to I in the catalogue and its contract in one commit.

The promoted button, Draw menu and command search use the same access rules. A click and Enter in search must obey the same decision.

| Target | Response |
|---|---|
| Missing or unavailable | Refuse Line and explain the cause. |
| Locked layer or parent group, even if hidden | Disable Line. Show the tooltip “The active layer is locked.” |
| Hidden layer or parent group without a lock | Ask “Show the active layer and its hidden parent groups?” Offer Show and Cancel. Escape cancels. |
| Visible and editable | Mark Line as the only active tool. Show the first prompt. |

Show reveals the full target path. The dialog must identify the hidden parent groups that will become visible. Cancel keeps all visibility flags. Line leaves layer and page controls available.

## Canvas

| Event | Visible result |
|---|---|
| Start | “Click the first point. Press Escape to cancel.” |
| First primary click | “Click the second point. Press Escape to cancel.” A preview follows the marker. |
| Equal second position | “Click a different second point. Press Escape to cancel.” |
| Distinct second position | One line replaces the preview. The project tab shows a change. The Line mark and prompt disappear. |
| Escape or secondary click on the canvas | Line stops. No context menu opens. |
| Right or middle drag, scroll or zoom | The view changes. The first point stays fixed. |
| Pointer outside the canvas | Hide the preview. Restore it on return if Line remains active. |
| Error | Show the reason. Stop Line without a partial result. |

A menu, search field, dialog or About window takes precedence over the tool for its own input. A dismissal click never reaches Line. Clicks in gaps between cards reach the canvas. A click on geometry places a point without a selection change. A right-click after Line stops uses the normal context menu.

## Position

For each axis, divide the model coordinate by the current grid interval. Round to the nearest integer with ties away from zero. Multiply by the interval. Apply this rule only with Snap grid on. Grid visibility and Snap points have no effect. Use display units and two decimal places only for the page strip. Never round a stored point to the displayed value.

The [state transitions](../data-model.md#state-transitions) also apply to a project switch, a page switch and a change of active layer. A save includes only permanent records.
