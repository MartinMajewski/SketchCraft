# Validation guide

Use the feature branch, a Rust toolchain compatible with the workspace, and a desktop session.

## Automated checks

Run these commands from the repository root after implementation.

```sh
cargo test -p sketchcraft-ui-egui
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p sketchcraft
```

If Cargo.lock changes, run `scripts/third-party-licenses.sh --check`.

- Check the exact five mappings against Draw. Check every other command for the symbol path.
- At 1× and 2×, compare texture IDs across tree, ribbon and cursor within each density. Verify the raster dimensions after the density change.
- Exercise full, compact, pinned, menu and search widgets. Check the image bounds and one command response for image and label clicks.
- Extend the existing cursor frame assertions to identify the Line texture beside the cross. Distinguish it from the same texture on a card.
- Keep the nearby text assertion for Project. Exercise both snap states, card corners, insufficient space, blocked controls and transitions without pointer motion.

## Desktop evidence

1. Open a sample project with an editable layer. Expand a Line row in Layers.
2. Compare its endpoints with the promoted Line button. Reduce the width until the button becomes compact.
3. Open Draw. Compare all five images with the contract. Pin Point and inspect its full and compact buttons.
4. Click the pin again. Verify that only the pin state changes. Search for each mapped command by name.
5. Check Rectangle and Project against their catalogue symbols. Select Circle and check that the canvas retains its ordinary pointer.
6. Start Line from its image. Check the cross and image before and after the first click.
7. With snap on, place the second point between grid intersections. Compare the placed endpoint with the last preview and cross.
8. Repeat with snap off. Cancel at each prompt. After completion or cancellation, keep the pointer still and check the standard pointer.
9. Move Line near a card corner and through a narrow gap. Compare the result with the cursor contract.
10. Open search, a menu and a dialog. Check pointer ownership over each control and the floating cards.
11. Lock the active layer and try Line from the ribbon and search. Check its refusal and the standard canvas pointer.
12. Unlock the layer. Start Project and choose a source. Check the symbol beside the cross during candidate selection.
13. Repeat the visual checks at 1× and 2×. Record the platform and actual pixels per point.
14. Attach native screenshots of the full and compact ribbon, menu, search and active Line cursor. Include the Layers reference and both densities.

Record the observed snap positions and pointer transitions with the screenshots. Use the frame tests for stationary-pointer transitions and exact no-space geometry.
