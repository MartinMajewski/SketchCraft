# Research and Design Decisions: Reorder Layer Tree Items

## Decision 1: Intra-sketch element order and projected items (`L1: sketchcraft-sketch`)

- **Decision**: Display listed elements (`Element.link.is_none()`) in reverse storage order in `crates/ui-egui/src/layers.rs`. Add `Sketch::reorder_element(&mut self, id: Id, index: usize) -> Result<bool, SketchError>` in `crates/sketch/src/model.rs` to permute only the listed-element slots of `Sketch.elements`.
- **Rationale**: `crates/ui-egui/src/canvas.rs` draws `Sketch.elements` from index `0` to the last index, and `Page::nearest` gives later elements tie-break priority. Reverse display in `layers.rs` puts the frontmost canvas element at the top of an open layer, equal to `Page.layers`. In-place swaps across listed slots keep every projected element (`link.is_some()`), shared point, constraint and ID unchanged.
- **Alternatives considered**: Forward display in `layers.rs` draws the top listed geometry row behind lower rows, opposite to layer rows. A full rebuild of `Sketch.elements` from a filtered vector would displace projected element indices.

## Decision 2: Atomic page tree move and cycle check (`L2: sketchcraft-doc`)

- **Decision**: Add `Page::can_move_node(&self, id: Id, parent: Option<Id>, index: usize) -> bool` and `Page::move_node(&mut self, id: Id, parent: Option<Id>, index: usize) -> Result<bool, SketchError>` in `crates/doc/src/lib.rs`. Use `parent = None` for `Page.layers`, `Some(group_id)` for a group's `children` and `index` in `0..=len` as the pre-removal storage gap.
- **Rationale**: Pre-checks for node presence, target group identity, subtree non-containment and index bounds run on `&self` before mutation, so refused or no-op calls leave `Page` untouched. Removal by `source_parent` ID and insertion by `parent` ID avoid stale path indices when an outer removal shifts sibling positions.
- **Alternatives considered**: Stored index paths fail when a root node moves into a higher-index root group. `SketchError::Cycle` emits projection-specific text from `crates/sketch/src/error.rs`, so `SketchError::BadValue` gives accurate group-cycle text.

## Decision 3: Full-width box containers, per-side border widths and contrast (`L5: sketchcraft-ui-egui`)

- **Decision**: Remove `CollapsingState`, `ui.indent` and `"▸"` / `"▾"` toggle buttons from `crates/ui-egui/src/layers.rs`. Render each visible group, layer and listed geometry item inside a full-width rectangular box (`ui.available_width()`) painted with four edge strips from `crates/ui-egui/src/theme.rs` tokens. Paint `1.0`-pt thin edges in `T.border` and depth `d >= 1` left borders (`(d as f32) * 4.0` pt) in `T.text_dim`. On collapsed non-empty groups and layers (`k >= 1`), paint a clickable `2.0 + (k.min(8) as f32)` pt bottom border in `T.text_dim` (`T.text` hovered).
- **Rationale**: `T.border` suits `1.0`-pt frames, while `T.text_dim` gives clear contrast for hierarchy depth and collapsed counts on groups and layers. A single click on the thick bottom border (`PointingHand` cursor, `"Show contents"` tooltip) lets the user open any collapsed row directly from its visual stack cue.
- **Alternatives considered**: Thick bottom borders on groups alone or in low-contrast `T.border` left collapsed layers indistinguishable on pages like `Mounting plate`.

## Decision 4: Bordered `[+k]` / `[−]` disclosure pills and double-click shortcut (`L5: sketchcraft-ui-egui`)

- **Decision**: Display a single-click bordered disclosure pill button (styled with `theme.rs` tokens and `PointingHand` cursor) on every group or layer with `k >= 1` direct children. Show `egui::Atoms` `("+", k.to_string())` with `"Show contents"` when collapsed, and `"−"` with `"Hide contents"` when open (empty nodes omit the pill). Keep `response.double_clicked()` on group and layer labels as an additional shortcut and mention disclosure in non-empty label hover tooltips.
- **Rationale**: The `[+k]` and `[−]` pill provides an explicit, chevron-free control that toggles `closed_groups` or `expanded_layers` on one click and leaves `active_layers` and `selected_layers` unchanged. Two text atoms (`"+"` and `k.to_string()`) keep the direct child count discoverable in tests and readable in the row.
- **Alternatives considered**: Label double-click alone gave zero visual hint that collapsed layers or groups could open.

## Decision 5: Procedural right-side grab handle (`L5: sketchcraft-ui-egui`)

- **Decision**: Reserve a fixed-width grab area at the right edge of every box container. Paint procedural grip marks with `egui::Painter` and current `theme.rs` tokens (`T.text_dim`, `T.text`, `T.border`).
- **Rationale**: Procedural grip marks need zero new SVG or brand assets, keep `LICENSE-BRAND` and `NOTICE` unchanged, and avoid inline `Color32` literals.
- **Alternatives considered**: A dedicated SVG icon asset would require brand-licence review under the clean-room rules without functional gain.

## Decision 6: Candidate drop slots and depth selection (`L5: sketchcraft-ui-egui`)

- **Decision**: Record visible row rectangles and ancestor end chains in display order inside `layers::show`. Map the top quarter of a block to "above" and the middle half of a group box to "inside that group" (open, collapsed or empty). At the bottom zone of a leaf block, map horizontal pointer X across valid outer depths (`min_depth..=block_depth`) and filter candidates with `Page::can_move_node`. For geometry drags, offer slots only inside the vertical span of the open parent layer.
- **Rationale**: Middle-zone hit detection lets the user drop items into collapsed or empty groups without prior expansion. Horizontal pointer X at the end of an open group separates placement inside that group from placement outside after it. The preview bar left offset (`target_depth * 4.0`) shows the chosen depth live.
- **Alternatives considered**: Vertical hit zones alone cannot separate the last child slot inside an open group from the next sibling slot outside that group.

## Decision 7: Session drag lifecycle, `Esc` priority and canvas repaint (`L5: sketchcraft-ui-egui`)

- **Decision**: Store transient drag state (`Tab.layer_drag`) on `Tab` in `crates/ui-egui/src/lib.rs`. Start a drag only on a primary button press edge inside an enabled grab area and clear `Tab.selected_layers`. Cancel `layer_drag` first on `Esc` in `SketchApp::update` (and in `layers::show` for unit tests) before ribbon tool cancellation. Capture `tab.active_layer()` before tree moves and call `ctx.request_repaint()` on commit.
- **Rationale**: Press-edge activation prevents a cancelled drag from a new start while the mouse button stays down. `SketchApp::update` runs `canvas::show` before `layers::show`, so `request_repaint()` triggers an immediate canvas redraw after drop. Explicit `active_layers` storage preserves the default active sketch when root order changes.
- **Alternatives considered**: Global `Esc` input without a prior drag guard would also stop an active `Line` tool.

## Decision 8: Project file persistence (`L3: sketchcraft-io`)

- **Decision**: Retain `FORMAT_VERSION = 1` with zero format migrations and add round-trip save and open tests in `crates/io/src/lib.rs`.
- **Rationale**: `Page.layers`, `Group.children` and `Sketch.elements` already serialize in vector order in format version 1, and `Tab.layer_drag` is transient session state.
- **Alternatives considered**: A `FORMAT_VERSION` increment would break version-1 compatibility with no schema change.
