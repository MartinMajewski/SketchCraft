# Implementation plan for SVG drawing tool icons

Branch `009-tool-svg-icons` · 2026-12-16 · [Approved specification](spec.md)

**Status** — The user approved the plan on 2026-12-16 and authorized implementation.

## Summary

Reuse the five geometry textures from the Layers panel. Resolve each command image at display time. Keep command dispatch and cursor eligibility independent of the artwork.

## Technical context

The desktop application uses Rust 2024 with a minimum Rust version of 1.95. Layer 5 already uses egui and eframe 0.37 and resvg 0.50. The target platforms are macOS, Windows and Linux. The icon size is 16 logical points at both display densities. The existing context cache supplies each texture after its first upload at the current density.

## Project structure and design

| File under `crates/ui-egui/src/` | Planned work |
|---|---|
| `scene_tree_icons.rs` | Add an optional command-to-role lookup. Share the existing texture and pixel-aligned paint functions with the cursor painter. |
| `ribbon.rs` | Use one selectable button for the full or compact command. Use image and label atoms in category and search rows. |
| `canvas.rs` | Measure the cursor badge from the image or text size. Paint its contents inside the rectangle from `icon_rect`. |
| `lib.rs` | Supply the final eligible command to the cursor painter. Adapt the frame tests to detect the Line texture. |

1. Deliver the ribbon story with the common lookup, cache checks and ribbon tests.
2. Deliver the cursor story with the same lookup and the Spec 006 frame tests.
3. Run the [validation guide](quickstart.md) for each story.

The [research](research.md) records the source inspection and design choices. The [data model](data-model.md) defines the display data and state transitions. The [interface contract](contracts/tool-icons.md) defines the observable results.

## Constitution check

| Principle | Before design | After design |
|---|---|---|
| I. Precision | Pass. The change concerns display. | The existing Line point drives the preview, placement and cross. |
| II. Specification | Pass. The user approved the specification. | The user approved the plan before task preparation. |
| III. Layers | Pass. The renderer belongs to L5. | All planned source changes belong to the UI crate. |
| IV. Errors | Pass. Texture lookup returns an option. | A missing texture permits the existing command symbol. |
| V. Tests and scope | Pass. Two user stories define the scope. | Same-crate tests cover command images, density and cursor frames. |
| VI. Clean room | Pass. Spec 008 supplied the original masters. | The current LICENSE-BRAND covers the same files within SketchCraft. |

The design uses existing theme tokens and widget foregrounds. Command locations, project storage and dependencies stay as specified in the existing contracts. No constitution exception applies.

## Baseline

At commit `8dba4e0`, the format check and workspace Clippy passed with warnings denied. All 148 workspace tests passed, including 91 UI tests. Desktop evidence for the new display belongs to implementation.
