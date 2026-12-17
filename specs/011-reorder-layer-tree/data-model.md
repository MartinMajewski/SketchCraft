# Data Model and State Transitions: Reorder Layer Tree Items

A `Project` owns one `Ids` counter and one or more `Page` values. Each `Page` owns `layers: Vec<LayerNode>` in back-to-front draw order. Each `Group` owns `children: Vec<LayerNode>` in back-to-front draw order. Each `Layer` owns one `Sketch` whose `elements: Vec<Element>` also sit in back-to-front draw order.

## 1. Intra-Sketch Element Reorder (`L1: crates/sketch/src/model.rs`)

Add an atomic reorder method on `Sketch` for listed (non-projected) elements:

- `Sketch::reorder_element(&mut self, id: Id, index: usize) -> Result<bool, SketchError>`

### Validation and Execution Steps

1. Find `id` in `self.elements`. If absent, return `Err(SketchError::NotFound(id))`.
2. If the element has `link.is_some()`, return `Err(SketchError::ReadOnly(id))`.
3. Collect `listed_slots: Vec<usize>` for all elements in `self.elements` with `link.is_none()`.
4. Require `index <= listed_slots.len()` as the pre-removal gap. Otherwise return `Err(SketchError::BadValue("The target element position is out of range."))`.
5. Let `from` be the position of `id` in `listed_slots`. Compute `dest = if index > from { index - 1 } else { index }`.
6. If `dest == from`, return `Ok(false)` and leave `self.elements` unchanged.
7. Swap adjacent entries along `listed_slots` from `from` to `dest`, keep `link.is_some()` indices fixed and return `Ok(true)`.

### Order Comparison Within One Sketch

| Representation | Backmost item | Middle item | Frontmost item |
|---|---|---|---|
| `Sketch.elements` (listed storage order) | Index `0` (`E1`) | Index `1` (`E2`) | Index `2` (`E3`) |
| Canvas draw and tie-break pick order | Drawn first (`E1`) | Drawn second (`E2`) | Drawn last / in front (`E3`) |
| Open layer row order (top to bottom) | Bottom row (`E1`) | Middle row (`E2`) | Top row (`E3`) |

## 2. Page Tree Move (`L2: crates/doc/src/lib.rs`)

Add a read-only check and an atomic move operation on `Page`:

- `Page::can_move_node(&self, id: Id, parent: Option<Id>, index: usize) -> bool`
- `Page::move_node(&mut self, id: Id, parent: Option<Id>, index: usize) -> Result<bool, SketchError>`

Use `parent = None` for the page root (`Page.layers`) or `Some(group_id)` for a target `Group.children` vector. Use `index` (`0..=target_siblings.len()`) as the pre-removal storage gap.

### Validation and Execution Steps

1. Search `self.layers` for `id` (`LayerNode::Layer` or `LayerNode::Group`) and record `source_parent: Option<Id>`, `source_index: usize` and group kind. If absent, return `Err(SketchError::NotFound(id))`.
2. Resolve `parent`:
   - If `parent` is `None`, target siblings are `self.layers`.
   - If `parent` is `Some(pid)` and `pid` identifies a `Layer` on this page, return `Err(SketchError::BadValue("A layer cannot hold child nodes."))`.
   - If `parent` is `Some(pid)` and `pid` does not exist on this page, return `Err(SketchError::NotFound(pid))`.
3. If `id` identifies a `Group`, reject `parent == Some(id)` and any `parent == Some(pid)` located inside that group's descendants with `Err(SketchError::BadValue("A group cannot move into itself or its descendants."))`.
4. Require `index <= target_siblings.len()`. Otherwise return `Err(SketchError::BadValue("The target tree position is out of range."))`.
5. If `source_parent == parent`:
   - Compute `dest = if index > source_index { index - 1 } else { index }`.
   - If `dest == source_index`, return `Ok(false)` and leave `self.layers` unchanged.
   - Remove the node at `source_index` from that sibling vector, insert it at `dest` and return `Ok(true)`.
6. If `source_parent != parent`:
   - Remove the node at `source_index` from `source_parent` by parent ID.
   - Locate `parent` by parent ID (`None` -> `self.layers`, `Some(pid)` -> `Group.children`), insert the intact `LayerNode` at `index` and return `Ok(true)`.

All fallible checks execute on `&self` before step 5 or step 6 mutates the tree. An intact `LayerNode` move consumes zero IDs from `Ids`. It preserves all group IDs, layer IDs, sketches, constraints, visibility flags, lock flags and page projections.

## 3. Session Drag State (`L5: crates/ui-egui/src/`)

Add transient UI state `layer_drag: Option<layers::LayerDrag>` on `Tab` (not serialized in project files):

- `DragItem`:
  - `Group(Id)`: grabs one group and its complete subtree.
  - `Layer(Id)`: grabs one layer and its sketch.
  - `Element(ElementRef)`: grabs one listed geometry item inside `ElementRef.layer`.
- `DropTarget`:
  - `Tree { parent: Option<Id>, index: usize, depth: usize, preview_y: f32 }`
  - `Sketch { layer: Id, index: usize, depth: usize, preview_y: f32 }`

### State Transitions

| State | Trigger | Next state and effect |
|---|---|---|
| `None` | Primary press on an enabled grab area | `Some(LayerDrag)` for that single `DragItem` on the current `page.id`; clears `Tab.selected_layers`. |
| `Some(LayerDrag)` | Pointer held or moved | Updates `target: Option<DropTarget>` from current visible block rectangles and lock or cycle checks. |
| `Some(LayerDrag)` | `Esc`, `Tab::show_page`, `page.id` mismatch or active `Guarded::LayerChange` lock | `None`; hides preview bar and leaves `Tab.project` and `Tab.changed()` untouched. |
| `Some(LayerDrag)` | Primary button released with valid changed `DropTarget` | `None`; preserves `Tab.active_layer()`, commits `Page::move_node` or `Sketch::reorder_element` and calls `ctx.request_repaint()`. |
| `Some(LayerDrag)` | Primary button released with `None` or no-op `DropTarget` | `None`; performs zero mutation. |

## Field References

| Layer | Canonical `Entity.field` | Persistence and rule |
|---|---|---|
| `L1` | `Sketch.elements`, `Element.link` | Saved in version 1 JSON. Listed items (`Element.link == None`) reorder in place; projected items (`Element.link == Some(_)`) stay put. |
| `L2` | `Page.layers`, `Group.children` | Saved in version 1 JSON. Storage index `0` is backmost; last index is frontmost and top row in the panel. |
| `L2` | `Project.ids` | Saved in version 1 JSON. Reorder and reparent operations allocate zero new IDs. |
| `L5` | `Tab.layer_drag` | Session-only UI state (`Option<LayerDrag>`). Starts `None` on new or opened tabs; cleared on cancel, drop or page change. |
| `L5` | `Tab.active_layers`, `Tab.selection`, `Tab.selected_layers` | Session-only UI state. `Tab.selected_layers` clears on drag start; `Tab.active_layers` and `Tab.selection` persist across moves. |
| `L5` | `Tab.expanded_layers`, `Tab.closed_groups` | Session-only UI state. Single-click `[+k]` / `[−]` pills, thick collapsed bottom-border clicks and label double-clicks update disclosure; both sets persist across moves. |
