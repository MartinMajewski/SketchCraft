# Implementation plan for scene tree SVG icons

Branch `008-scene-tree-icons`. The user approved the [revised specification](spec.md) and the artwork licence. The user approved this revised plan and authorized implementation.

## Summary

Give each Layers panel row an original SVG image beside its name. Use the existing tree for row identity, order, state and actions. One image and name share the existing label action.

## Technical context and project structure

SketchCraft uses stable Rust, edition 2024, with a Rust 1.95 minimum. The target platforms are macOS, Windows and Linux. The desktop front end uses egui 0.37.

| Location | Planned change |
|---|---|
| `assets/icons/scene-tree/` | Create the eight original SVG masters in the [interface contract](contracts/layers-panel.md). |
| `crates/ui-egui/Cargo.toml` | Add resvg 0.50 with default features disabled. |
| `crates/ui-egui/src/scene_tree_icons.rs` | Embed each master. Map each role to its image. Rasterize at the current pixel size and reuse the texture. |
| `crates/ui-egui/src/lib.rs` | Declare the private L5 module. |
| `crates/ui-egui/src/layers.rs` | Add images to the existing labels. Retain the current controls, styles, counts and handlers. |
| `Cargo.lock`, `THIRD-PARTY-LICENSES.txt` | Resolve the dependency. Regenerate the licence list with the project script. |
| `ATTRIBUTION.md` | Record the actual artwork files, holder and approved licence when the assets exist. Credit the SolidCraft implementation idea separately. |

Keep all document, geometry and file operations in their existing layers. The ribbon catalogue and its command contract retain their contents.

## Delivery sequence

1. For story 1, create the folder, sheet and generic geometry masters. Integrate their role mapping, cache and combined row labels.
2. Test nested groups, empty layers, role distinction, collapse and separate controls.
3. For story 2, add the five geometry masters. Select each image by element shape. Keep the existing type text.
4. Test row states, tool guards, clicks, fallback and display density. Follow the [desktop procedure](quickstart.md).
5. Update attribution and generated licences with the corresponding changes. Attach screenshot evidence before completion.

## Constitution check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Display change only | Physical pixels affect textures only. |
| II. Spec before code | The user approved the SVG revision. | Plan approval precedes the task list. |
| III. Layers | Icon display belongs to L5. | The UI crate owns the renderer and assets interface. |
| IV. Never crash | Parsing and allocation can fail. | Use a fallible raster function and preserve the label on error. |
| V. Tested logic | Reuse the panel harness. | Same-crate tests cover image selection, scale, texture reuse and pointer actions. |
| VI. Clean-room | The user approved the first artwork licence. | Original assets use LICENSE-BRAND. The proposed renderer has permissive terms. |

Both reviews passed under constitution 1.2.0. The proposed design requires no exception. The [research](research.md) records the feasibility check. The [data model](data-model.md) defines cache ownership and state.

## Baseline

At commit `2157e22`, the format check, workspace Clippy, all 141 workspace tests and the third-party licence check passed. The UI crate contributed 84 tests. Feature acceptance requires the new tests and native screenshots after implementation.
