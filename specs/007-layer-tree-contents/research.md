# Design decisions

| Question | Decision and reason | Alternative considered |
|---|---|---|
| What identifies a layer across frames? | Use a set of layer IDs on each Tab. Project validation checks ID uniqueness across pages in `crates/doc/src/validate.rs`. | The current egui layer header defaults to open. Changing that default alone can reuse widget state across projects with equal IDs. |
| When does a project start fresh? | Use `Tab::new` as the boundary. The open path in `lib.rs` activates an existing tab for an already open file. | A file path survives close and reopen. A tab index can change when another tab closes. Neither represents the open instance. |
| What does the count measure? | Use the same rule as the child list in `layers.rs`. Each element with an absent projection link contributes one. | Counting all elements would include projected geometry that the tree does not list. |
| How can users identify a row without colour? | Keep a bold layer name beside the disclosure control and count. Indent each child and show its regular name and shape kind. | Colour alone cannot communicate the hierarchy in monochrome. |
| Which actions need changes? | Only layer disclosure needs a new state path. Existing handlers distinguish activation, source choice, selection, visibility and lock actions. | A click handler for the whole header could activate the layer when the user expands it. |
| How should new geometry enter the tree? | Read the active sketch on each frame. Spec 005 already commits each completed Line to its target sketch. | A second element list would need updates after every sketch edit. |

The existing group header uses its own egui state and defaults to open. Keep that path and its collapsed-group underline.
