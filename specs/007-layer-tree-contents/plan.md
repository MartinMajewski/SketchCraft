# Implementation plan for layer tree contents

Branch `007-layer-tree-contents` · 2026-12-14 · **The user approved this plan on 2026-12-14.**

The user approved the [specification](spec.md). The Layers panel will show a header for each layer and list its elements on request.

## Technical context and project structure

SketchCraft uses stable Rust, edition 2024, and egui 0.37 on macOS, Windows and Linux. The change belongs in the L5 desktop UI crate.

| Location | Responsibility |
|---|---|
| `crates/ui-egui/src/lib.rs` | Give each project tab an empty set of expanded layer IDs at creation. |
| `crates/ui-egui/src/layers.rs` | Render the disclosure control, header and child rows. Keep the existing group traversal and click handlers. |
| Unit tests in those modules | Exercise the tree through egui frames, tab changes and the existing Line placement path. |

Use the current element list for the count. Create child widgets only for expanded layers. Store one ID per expanded layer. Use existing theme tokens and controls.

## Delivery sequence

1. **Story 1.** Implement tab-local disclosure and distinct rows. Test fresh tabs, page switches, groups, activation, selection and independent control hit areas.
2. **Story 2.** Verify the live count and child list after Line placement. Test Add layer, collapse during canvas work and the layer order.
3. Run the [validation guide](quickstart.md). Capture the visible result after implementation.

The [research](research.md) records the source evidence. The [data model](data-model.md) defines the state lifetime. The [interface contract](contracts/layers-panel.md) defines row behaviour.

## Constitution check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | The feature concerns the tree view. | The panel reads sketch elements. Line retains its f64 millimetre placement path. |
| II. Spec before code | The user approved the specification. | Plan approval precedes tasks and implementation. |
| III. Layer dependencies | L5 owns the panel. | The design uses existing document IDs and element references through downward dependencies. |
| IV. Never crash | Page and layer references can become stale. | Traverse live nodes. Use safe set operations and the existing optional page lookup. |
| V. Tested logic | Both stories have independent acceptance checks. | Same-crate tests cover tab identity, disclosure, row actions and Line placement. |
| VI. Clean room | The design uses the existing project source. | The change uses existing widgets, assets and dependencies. |

The design passes both checks against constitution 1.2.0. It requires no exception. The project file, licence inventory and command catalogue keep their current contracts.

## Baseline

On 2026-12-14 the format check, workspace Clippy with warnings denied, and workspace tests passed before implementation.
