# Implementation plan for Group Layers

Branch `010-group-layers`. Date 2026-12-16. The user approved the [specification](spec.md). The user approved this plan on 2026-12-16.

## Summary

The Layers panel lets the user select sibling layers and put them in one new group. The document crate verifies the common parent and moves the original nodes. The panel retains the active sketch and the geometry selection.

## Technical context and project structure

Use Rust stable, edition 2024, with the workspace minimum of Rust 1.95. The desktop app uses egui and eframe 0.37 on macOS, Windows and Linux.

| Location | Design and verification |
|---|---|
| `crates/doc/src/lib.rs` | Share one sibling check between the menu and the document operation. Move ownership of nodes in one parent vector. Test both stories here. |
| `crates/ui-egui/src/layers.rs` | Extend the existing layer label response and deferred click handler. Use the existing panel test harness for pointer input. |
| `crates/ui-egui/src/lib.rs` | Store the layer selection in the tab. Check page changes, project switches, the active layer fallback and tool guards. |
| `crates/io/src/lib.rs` | Exercise save and open with the existing version 1 JSON format. Compare the entire project. |
| `specs/010-group-layers/` | See the [research](research.md), [data model](data-model.md), [interface contract](contracts/layers-panel.md) and [validation guide](quickstart.md). |

Run the eligibility check for the target menu and again on execution. Traverse the page tree once per check. Move the sibling nodes once per command. Use the existing group type and theme tokens.

## Delivery sequence

1. Deliver the root selection and group command with tests for order, identity and refusal.
2. Verify the same operation inside a group. Cover tool guards, projection links, inherited states and file access.
3. Run the workspace checks and the desktop scenarios in the validation guide.

## Constitution check

| Principle | Before research and after design |
|---|---|
| I. Precision | Pass. The operation moves complete layers. All geometry retains its model coordinates. |
| II. Spec before code | Pass. The user approved Spec 010. Plan approval precedes task creation. |
| III. Layer dependencies | Pass. L2 owns the tree operation. L5 owns input and UI state. L3 uses the existing file format. |
| IV. Never crash | Pass. Check all command preconditions and ID capacity before the first write. Return an error on refusal. |
| V. Tested logic | Pass. Each affected crate tests its own behavior. The design reuses the panel harness and the existing serializer. |
| VI. Clean-room | Pass. The design uses project sources and existing dependencies. It requires no new artwork or third-party material. |

Baseline commit `d323e9c` passed the format check, workspace Clippy with warnings denied, and all 152 workspace tests. The design requires no constitution exception.
