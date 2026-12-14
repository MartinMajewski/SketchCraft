# Validate scene tree SVG icons

Use the feature branch, stable Rust and a desktop display. After implementation, run these commands from the workspace root.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
cargo run -p sketchcraft
```

## Automated evidence

1. Parse all eight embedded assets. Render each at 16 and 32 pixels.
2. Check dimensions, a nonempty alpha mask and transparent margins. Compare the eight masks for distinct shapes.
3. Check all five shape mappings and the generic fallback. Exercise parser failure with invalid test data.
4. Request the same role twice. Verify texture reuse across rows and tints. Change density and verify the new texture size.
5. Exercise the image and name separately in the panel harness. Compare their effects under selection and source choice.
6. Retain the existing checks for controls, tab identity, membership, indentation, counts and inherited state.
7. Compare each actual asset path and licence with ATTRIBUTION.md, LICENSE-BRAND and NOTICE.

## Native desktop evidence

1. Open Structure sample on Bracket. Expand Features and Details. Compare the nested folders, sheets and geometry.
2. Expand a populated layer. Select a child by its image. Shift-click another name in the same layer.
3. Collapse and reopen its parent. Verify the parent image, selection and child expansion state.
4. Check Reference and Centre lines in hidden, locked and inactive states. Use the existing visibility and lock controls.
5. Open Mounting plate. Expand Holes. Activate this layer and place a Line beside its Circle elements.
6. Check the segment endpoints, closed circle and both type labels. Click each image and its name separately.
7. Collapse Holes and place another Line. Verify the incremented count. Expand Holes and check its new Line image.
8. Add an empty layer. Check its sheet, closed header and zero count.
9. Check eligible and refused sources with Project and Insert from Sketch. Verify the existing colours, tooltips and source actions.
10. Capture the native panel at 1× and 2× effective density. Record the platform and actual pixels per point.
11. Include a group, layer and geometry in each view. Capture additional views for the Line, Circle and dim states.
12. Compare the captures at their native resolutions and in grayscale. Inspect the smallest openings, endpoints and margins.
13. Attach the screenshots to the change description. Record the fixture and observed results with the evidence.

Use genuine render scales for both captures. A resized screenshot cannot verify rasterization at another density.

## Verification results

The native app ran on macOS 27.2.1 on an Apple M4 Max. The display used two backing pixels per macOS point.
The 2× view used the default egui zoom. Five Cmd+Minus shortcuts set egui zoom to 50% for the 1× view.
The effective render scales were 2 and 1 physical pixels per egui point. Each screenshot is a crop of the native pixels.

| Evidence | Result |
|---|---|
| [Structure sample at 1×](structure-1x.png) and [Structure sample at 2×](structure-2x.png) | Bracket shows the nested folders, sheets and five geometry images. Both captures show the dim and selected states. |
| [Mounting plate at 2×](mounting-plate-2x.png) | Holes shows two new Line elements beside the Circle elements. The selected Line retains its image and type label. |
| [Project source at 2×](project-source-2x.png) | Outline shows the candidate colour. Layer 4 retains its closed header, sheet and zero count. |
| [Project refusal at 2×](project-refusal-2x.png) and [Insert from Sketch refusal at 2×](insert-refusal-2x.png) | The active sketch shows the refusal colour and the tooltip for each tool. A temporary native test build supplied the pointer motion for these two captures. |

- In Structure sample, select Slot top by its image. Shift-select Slot bottom by its name. Both selections stay after Details closes and opens.
- Reference visibility and lock act independently. The dim geometry under Centre lines follows the visibility of Reference.
- Both the image and the name select a Line or Circle row in Holes. The two Line placements increase the count from four to six.
- Holes stays open after the first placement. It stays closed after the second placement. Both Line images appear when Holes opens again.
- Project and Insert from Sketch refuse Holes as its own source. Both tools accept Outline. The panel tests also verify the tooltips for eligible and refused sources.
- The grayscale views preserve the folder slot, sheet fold, Line endpoints, Circle centre and Arc gap. The image margins keep adjacent controls and text separate.

| Command | Result |
|---|---|
| `cargo fmt --all` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass, 148 tests |
| `cargo test -p sketchcraft-ui-egui` | Pass, 91 tests |
| `scripts/third-party-licenses.sh --check` | Pass |
| `cargo run -p sketchcraft` | Pass, native desktop procedure |

## Independent review

The reviewer checked the four feature commits from `235a9f8` through `3fb7dea` against the approved design. All 26 tasks have completion marks.

- The reviewer inspected all eight SVG masters and all six native captures above. At both densities, the folder tab and sheet fold identify the tree roles. The five geometry shapes retain distinct silhouettes. The Line endpoints, open Arc and closed Circle remain visible at 1×.
- The generic master shows an open three-point chain. The raster tests cover its margins and mask at both densities. The current model has dedicated images for every geometry type.
- A fresh desktop run opened Mounting plate. A disclosure click showed the four children of Holes. A click on the Circle image selected Hole A. A click on the next name selected Hole B. After collapse, Properties still showed Hole B.
- The panel tests confirmed the accessible name, a single focusable label, separate controls, inherited states and source restrictions. The two refusal captures used the temporary pointer input described above.
- Source inspection confirmed per-context texture reuse, density changes, generic fallback and the text action after image failure. The implementation uses L5 for all icon logic.
- All eight asset paths and licence identifiers match ATTRIBUTION.md, LICENSE-BRAND and NOTICE. The generated dependency licence check passed.
- The format and Clippy checks passed. All 148 workspace tests passed. The separate UI run passed all 91 tests.
