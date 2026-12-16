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

## Ribbon results

The desktop ran macOS 27.2.1 on an Apple M4 Max with a Retina display.
The display used two backing pixels per macOS point.
The 2× captures use the default egui zoom. The 1× captures use 50% egui zoom.
For the 1× compact capture, a temporary build permitted a 620-point window. It used the same ribbon code.
The files are crops of the native pixels.

| Evidence | 1 pixel per egui point | 2 pixels per egui point |
|---|---|---|
| Full ribbon and Layers | [Full 1×](ribbon-full-1x.png) | [Full 2×](ribbon-full-2x.png) |
| Compact ribbon and Layers | [Compact 1×](ribbon-compact-1x.png) | [Compact 2×](ribbon-compact-2x.png) |
| Draw menu | [Draw 1×](draw-1x.png) | [Draw 2×](draw-2x.png) |
| Search result | [Search 1×](search-1x.png) | [Search 2×](search-2x.png) |

- The Structure sample shows Line endpoints in the Base layer and on the ribbon.
- Draw shows the Point, Line, Circle, Arc and Polygon images. Rectangle and Project retain their symbols.
- The Point pin adds the image to the full and compact ribbon. The second pin click removes the image and leaves Line inactive.
- The frame tests check all five search images at both densities. They also check command clicks, the lock and the separate pin action.

## Cursor results

The Line badge shows the same segment and endpoints as the ribbon at both prompts.
The preview stops at the centre of the cross. The endpoint in Properties agrees with the status strip at its displayed precision.

| Evidence | 1 pixel per egui point | 2 pixels per egui point |
|---|---|---|
| First point prompt | [First point 1×](line-first-1x.png) | [First point 2×](line-first-2x.png) |
| Second point with grid snap | [Snap 1×](line-snap-1x.png) | [Snap 2×](line-snap-2x.png) |
| Second point without grid snap | [Free point 1×](line-free-1x.png) | [Free point 2×](line-free-2x.png) |
| Project candidate cursor | [Project 1×](project-cursor-1x.png) | [Project 2×](project-cursor-2x.png) |

| Density | Grid snap | Cross coordinates in mm | Endpoint in Properties in mm |
|---|---|---|---|
| 1× | On | (190.00, 125.00) | (190.0, 125.0) |
| 1× | Off | (209.89, 137.61) | (209.886, 137.611) |
| 2× | On | (165.00, 150.00) | (165.0, 150.0) |
| 2× | Off | (179.76, 166.99) | (179.763, 166.993) |

- Completion and Escape at each prompt remove the cross and badge without pointer motion. The frame tests confirm the standard pointer in the same frame.
- The badge fits beside the Layers corner. The two-density frame test checks that a narrow gap leaves only the cross.
- The cross and badge clear over the Layers card and when search, Draw or the close dialog owns the pointer. The frame tests check the system pointer and ordinary selection.
- A locked active layer disables Line in the ribbon and search at both densities. Circle leaves the canvas in the standard pointer state.
- Project uses its catalogue glyph after Outline becomes the source for Holes in Mounting plate. The frame tests check its raw pointer position.

## Final checks

| Command | Result |
|---|---|
| `cargo fmt --all` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass, 152 tests |
| `cargo test -p sketchcraft-ui-egui` | Pass, 95 tests |
| `cargo run -p sketchcraft` | Pass, native desktop checks at 1× and 2× |

The dependency licence check applies when Cargo.lock changes. This feature has no Cargo.lock change.

## Independent review

The review covered the ribbon commit `de66a61`, the cursor commit `1507640` and the verification commit `a304248`. All 14 tasks met the approved specification and interface contract.

The reviewer inspected all 16 native captures. The 1× compact capture used the temporary window size limit described above. The reviewer also ran the stock desktop build and searched for each Draw command at both densities. Each result had the correct image, accessible command name and Draw location. The left column shows 1×. The right column shows 2×. The crops retain their native pixels. [Independent search captures](review-search.png)

The five command roles use the same embedded masters and context texture cache as the Layers panel. The ribbon tests checked both click targets, command guards, the separate pin action and the compact hit area. The cursor tests confirmed the snapped Line point, Project glyph, card exclusion, no-space behaviour and cursor transitions without pointer motion.

The independent format check and workspace Clippy passed. All 152 workspace tests passed. A separate UI run passed all 95 tests. The feature diff passed the Git whitespace check. Cargo.lock and the artwork had no changes.
