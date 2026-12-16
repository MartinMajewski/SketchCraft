# Tree operation and state

A project owns one ID source and its pages. Each page owns its root sibling vector. Each group owns one child vector. Each layer owns its sketch.

## Document operation

Give the page operation the requested layer IDs and mutable access to the project ID source. Return the new group ID on success. Use a read-only eligibility check for the menu. Both paths use the same parent lookup.

1. Require at least two distinct IDs. Reject duplicate input, missing IDs, group IDs and IDs from another page.
2. Locate the sibling vector that contains the first requested layer. Require every requested ID to identify a direct layer there.
3. Record the highest selected storage index. Find the first free sibling name from Group 1 upward.
4. Check that the ID source can advance by one. If it cannot advance, return an error.
5. After all checks pass, allocate one ID. Move selected nodes to the child vector in ascending storage order.
6. Rebuild the parent vector in storage order. At the highest selected index, emit the visible, unlocked group. Retain all unselected nodes in order.

Use the original indices throughout the move. All fallible command checks precede mutation. On refusal, the project equals its original value, including the next ID.

| Sequence | Storage order | Display order |
|---|---|---|
| Before | D, C, B, A | A, B, C, D |
| After | D, B, Group 1 | Group 1, B, D |
| Group children | C, A | A, C |

Moving a layer preserves its ID, visibility, lock and sketch. The same rule protects point and element IDs, constraints, projection ownership and source references. An inherited lock or visibility state still comes from the original ancestors.

## Session state

Store a set of selected layer IDs in each tab. Clear the set on page change. Scope menu state to the current tab, page and target layer. Dismiss pending menus on view changes. Fresh tabs start empty. A refused command preserves the current session state.

On success, record the previous effective active layer and clear the layer selection. Retain element references and layer disclosure IDs. Open the new group on its first display, even if another tab used the same numeric group ID.

## Field references

| Fields | Rule |
|---|---|
| `Page.layers`, `Group.children` | Each vector defines one set of direct siblings in storage order. |
| `Group.id`, `Ids.next` | A successful command consumes exactly one project ID. |
| `Group.name`, `Group.visible`, `Group.locked` | Use the first free sibling name. Set the new group visible and unlocked. |
| `Layer.id`, `Layer.name`, `Layer.visible`, `Layer.locked`, `Layer.sketch` | Move the complete layer with all original field values. |
| `Tab.selected_layers` | This proposed session field holds selected layer IDs for the current page. |
| `Tab.active_layers`, `Tab.selection`, `Tab.expanded_layers` | Preserve the effective active sketch, geometry selection and layer disclosure after success. |
