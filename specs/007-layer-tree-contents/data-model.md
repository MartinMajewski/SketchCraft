# View state and model relationships

A Tab owns one open Project. A Project owns pages. A page contains layer nodes and group nodes. Each layer owns one Sketch.

| Value | Owner | Meaning |
|---|---|---|
| `expanded_layers: BTreeSet<Id>` | Tab, in memory | Membership opens the child list for that layer. Absence closes it. |
| Layer ID | Project | Stable identity within that project across page visits, rename and order changes. |
| Listed item | Layer sketch | An element with `link.is_none()`, in sketch element order. Include hidden elements in the count. |
| Item identity | Existing selection | `ElementRef { layer, element }` identifies the selected item. |

## State transitions

1. On tab creation, start with an empty set. This covers samples, new projects and files read from disk.
2. On disclosure, insert or remove only the clicked layer ID. Use the set as the sole source of layer expansion.
3. On page or tab changes, retain the set with its tab. New layers receive fresh IDs.
4. On group collapse, omit its descendant rows. On group expansion, consult each layer's existing membership.
5. On close, discard the set. Save and Save As write the project only.

Render only IDs from the current page tree. An ID from a deleted page cannot match a new layer in the same project.
The saved project comparison excludes tab view state. Disclosure alone therefore leaves the saved status intact.
