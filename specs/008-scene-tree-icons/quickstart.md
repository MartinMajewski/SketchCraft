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
