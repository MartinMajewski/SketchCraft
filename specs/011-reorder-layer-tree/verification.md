# Independent Verification: Reorder Layer Tree Items

The independent review covered commits `adc3ede`, `7729ac7`, `bff546f`, `74a2843`, `e273871`, `b017a89` and `c4b9afb` on branch `011-reorder-layer-tree`. All 28 tasks (`T001` through `T028`) in [tasks.md](tasks.md) have completion marks and match the codebase. All four user stories, all 18 functional requirements (`FR-001` through `FR-018`) and all six success criteria (`SC-001` through `SC-006`) passed with zero open defects.

## Reviewed Commits

- `adc3ede` — Approved specification, implementation plan, data model, panel contract, validation guide and initial task checklist.
- `7729ac7` — `Sketch::reorder_element` in `crates/sketch/src/model.rs`, `Page::can_move_node` and `Page::move_node` in `crates/doc/src/lib.rs`, and version 1 round-trip persistence tests in `crates/io/src/lib.rs`.
- `bff546f` — Full-width rectangular box containers, depth-scaled left borders, procedural right-side grab areas, reverse element order and double-click disclosure in `crates/ui-egui/src/layers.rs`.
- `74a2843` — `Tab.layer_drag` session state, `Esc` cancel priority in `crates/ui-egui/src/lib.rs`, target depth preview bar, group/layer/geometry drag moves, lock guards and headless tests.
- `e273871` — Initial desktop visual screenshots and Phase 7 task completion marks.
- `b017a89` — Initial independent verification record prior to the `2026-12-17` desktop refinement.
- `c4b9afb` — Phase 8 refinement (`T025`–`T027`): `T.text_dim` depth borders, clickable `2.0 + min(k, 8)` pt collapsed bottom borders, `[+k]` / `[−]` pills, unit tests and release screenshots.

## Desktop Evidence

- **Collapsed layers with child-scaled borders and `[+k]` pills**: On `Mounting plate`, collapsed `Construction`, `Holes` and `Outline` render inside full-width rectangular boxes with zero lines and zero chevrons. They show `4`, `6` and `7` pt `T.text_dim` bottom borders alongside `+2`, `+4` and `+5` pills and right-side grab areas. [Collapsed layers on `Mounting plate`](evidence/mounting-plate-collapsed.png)
- **Nested hierarchy depth borders and group or layer pills**: On the `Bracket` page of `Structure sample`, root rows (`Engraving`, `Reference`, `Features`, `Base`) show `1`-point `T.border` left edges. Depths `1`, `2` and `3` (`Details` and `Holes`, `Slots`, and `Slot left` through `Slot top`) show `4`, `8` and `12` point `T.text_dim` left borders. Collapsed rows (`Engraving +4`, `Reference +1`, `Holes +3`, `Base +4`) show thick `T.text_dim` bottom borders, while open rows (`Features −`, `Details −`, `Slots − 4`) and geometry rows use `1`-point `T.border` bottom edges. [Box containers, pills and depth borders](evidence/box-containers-depth.png)
- **Tree reorder, intra-sketch reorder and immediate canvas redraw**: After drag moves, `Base +4` sits at the top of the page root (`depth 0`). On the canvas, `Base` draws its dark bottom edge in front of the purple projected line from `Holes`. Inside open `Slots − 4`, `Slot top` sits at the top row ahead of the three other slot elements, and the tab shows the modified mark (`●`). [Reordered tree and intra-sketch geometry](evidence/reordered-tree.png)

## Requirement, Rule and Test Verification

| Area | Verified behaviour and test evidence |
|---|---|
| Box containers and zero chevrons (`FR-001`–`FR-003`, `SC-001`) | `row_box` in `crates/ui-egui/src/layers.rs` spans `ui.available_width()` with zero indent lines and zero `"▸"` or `"▾"` glyphs. It retains icons, labels, toggles, `[+k]` / `[−]` pills, item counts and kind labels. Verified by `box_containers_span_full_width_with_depth_borders_and_zero_chevrons`. |
| Depth and clickable collapsed borders (`FR-004`–`FR-006`, `SC-001`, `SC-002`) | `left_border_width` paints `1.0` pt `T.border` at depth `0` and `d * 4.0` pt `T.text_dim` at `d >= 1`. `collapsed_parent_bottom_width` paints `2.0 + min(k, 8)` pt in `T.text_dim` (`T.text` hovered, clickable) on collapsed non-empty rows, and `1.0` pt `T.border` otherwise. Verified by `collapsed_group_bottom_border_scales_with_direct_children_up_to_cap` and `collapsed_layers_pills_and_bottom_border_clicks_toggle_disclosure`. |
| Pill and double-click disclosure (`FR-007`, `SC-002`) | `disclosure_pill` renders `[+k]` (`"+"` and `k.to_string()` atoms) when collapsed and `[−]` when open on non-empty groups and layers, and omits the pill when `k == 0`. Pill clicks, thick bottom-border clicks and label double-clicks toggle disclosure while `Tab.active_layers` and `Tab.selected_layers` stay unchanged. Verified by `collapsed_layers_pills_and_bottom_border_clicks_toggle_disclosure`. |
| Grab area and single-item start (`FR-008`, `FR-009`) | Procedural six-dot grab areas start drags only on primary press inside `grab_rect` and clear `Tab.selected_layers`. They show `Grab` and `Grabbing` cursors and never start drags from labels, pills, bottom borders or toggles. Verified by `open_layer_lists_geometry_in_reverse_order_and_grab_area_enforces_locks`. |
| Group subtree moves and cycle refusal (`FR-010`, `FR-011`, `SC-003`) | `Page::can_move_node` and `Page::move_node` move open or collapsed group subtrees across root, ancestor and sibling groups. Both methods reject self or descendant targets without mutation. Verified in `crates/doc/src/lib.rs` and `group_drag_moves_subtrees_respects_depth_x_cycles_escape_and_guards`. |
| Layer moves and projection integrity (`FR-012`, `SC-004`) | A layer move across groups and root preserves its ID, sketch geometry, constraints and page projections. Visibility, lock state and explicit or fallback active sketch status also remain intact. Verified by `move_node_updates_inherited_group_states_and_keeps_multilevel_projections` and `layer_drag_enters_collapsed_group_extracts_to_root_and_survives_drift`. |
| Intra-sketch geometry order (`FR-013`, `FR-014`, `SC-005`) | Open layers display listed items in `.rev()` order so top rows draw in front on `canvas.rs`. `Sketch::reorder_element` swaps listed slots in place while projected indices, points, constraints and `Tab.selection` stay intact. `resolve_sketch_drop` offers zero slots outside the parent layer; verified by `geometry_drag_reorders_within_sketch_refuses_outside_obeys_locks_and_escape`. |
| Preview bar, commit and `Esc` cancel (`FR-015`–`FR-017`) | `paint_preview_bar` draws a `T.accent` bar offset by `target_depth * 4.0`, and `pick_exit_target` maps pointer X across exit depths. Mouse release commits atomically with `request_repaint()`, and `Esc` consumes the key before active ribbon or `Line` tools stop. Verified by `layer_drag_clears_on_page_switch_and_escape_beats_active_line`. |
| Locks and file persistence (`FR-018`, `SC-006`) | Active `Project` and `Insert from Sketch` tools disable all grab areas with `"Stop the active tool first."`. Locked layer paths disable geometry grab areas while layer and group rows still move. `save_and_open_preserve_moved_groups_layers_and_reordered_elements` confirms version 1 JSON persistence and `Project::validate`. |
| Hard rules and clean-room gates | Production code contains zero `unwrap`, `expect`, `panic!` or `unsafe` calls and zero inline `Color32` literals in `layers.rs`. All colours come from `theme.rs` tokens, zero new crates or brand/SVG files exist, and crate dependencies stay downward only (`L1 -> L2 -> L3 / L5`). |

## Quality Gate Results

- `cargo fmt --all --check`: Passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: Passed with zero warnings.
- `cargo test --workspace`: Passed all **179** workspace tests (`3` in `sketchcraft-geom`, `18` in `sketchcraft-sketch`, `36` in `sketchcraft-doc`, `14` in `sketchcraft-io`, `108` in `sketchcraft-ui-egui`, `0` in `sketchcraft`).
- `scripts/third-party-licenses.sh --check`: Passed (`third-party licences OK`).
