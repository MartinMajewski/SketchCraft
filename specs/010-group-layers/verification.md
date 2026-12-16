# Independent verification of Group Layers

The review covered commits `778e605`, `e4c7c13`, `f89fc8b` and `afe9b7d` on branch `010-group-layers`. All 17 tasks have completion marks. Both stories passed the review.

## Desktop evidence

- The expanded root group contains Layer 4 above Layer 2. Layer 3 and Layer 1 follow the group. Layer 4 retains the active accent. Layer 2 retains its open disclosure. [Nonadjacent root layers](evidence/nonadjacent-root.png)
- The reopened project shows both group levels. The outer group has hidden and locked controls. The inner group retains the child order. [Reopened nested group](evidence/nested-reopened.png)
- In a separate macOS session, a primary click selected Outline. A Command-click added Holes. Both rows showed selected backgrounds. Only Outline showed the active accent. The project tab stayed clean. [Command selection](evidence/command-selection.png)

The panel test verified removal with a second modifier click. The desktop input tool did not confirm that repeat click. The egui-winit 0.37 adapter maps the command modifier to Ctrl on Windows and Linux. The review used macOS for native input.

## Document, panel and file checks

| Behavior | Evidence |
|---|---|
| Eligibility | The document tests accept direct root and nested siblings. They refuse groups, duplicate IDs, foreign pages and different parents at equal depth. |
| Placement and naming | The move preserves storage order within each partition. The insertion index counts unselected siblings below the highest selected index. The name search includes all original sibling names. |
| Atomic failure | All error returns precede the move. Refusal tests compare the complete project, including the ID source. A successful move consumes one ID. |
| Selection | The panel tests cover retargeting, dismissal, stale menus, tab switches and page switches. Both explicit and default active sketches survive the command. Selected geometry retains its references. |
| Tool guards | Both layer tools disable the command. The source-choice path and visibility controls still work. |
| Protected references | The document tests compare complete layers after a nested move. They verify constraints, projection sources and inherited states. |
| File access | The I/O test saves a nested group with a projection to disk. The reopened project equals the original and passes validation. |

The workspace format check passed. Clippy passed for all targets with warnings denied. All 162 workspace tests passed. The third-party licence check passed.
