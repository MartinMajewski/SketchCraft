# Quickstart: validate the ribbon structure

**Feature**: 002-ribbon-structure. Do these checks after the implementation. Each check refers to the spec or a contract.

## Prerequisites
- Rust stable 1.95 or later.
- Branch `002-ribbon-structure`.

## Automatic checks
```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check   # Cargo.lock changes (eframe persistence)
```
Expected result: all commands pass. The tests in `ui-egui` cover:
- the catalogue rules ([data-model.md](data-model.md), "Validation rules");
- the ribbon state transitions (tool, Escape, workspace change, context start and stop);
- the pins (fifth pin, unpin, reset, unknown labels in the preferences);
- the search rank ("fil" → Fillet in the first three results; no result for "zzz");
- `card_layout` (equal gaps, maximum side card height);
- `fit_categories` (Full → IconsOnly → Collapsed from the right).

## Manual checks
Start the application: `cargo run -p sketchcraft`.

| # | Do this | Expected result | Spec |
|---|---|---|---|
| Q-1 | Look at the ribbon. | Workspace card "Sketching" at the left. Tabs Sketch and Analyse. Sketch is open. Categories Draw, Modify, Constrain, Align. | US1-1, US1-2 |
| Q-2 | Click `Draw ▾`. Pin "Polygon". | The menu shows all Draw commands with the subheadings Generators and Insert. Polygon becomes promoted. The oldest pin goes away, and a message shows. | US1-3, FR-006 |
| Q-3 | Close and start the application again. | The Polygon pin and the last tab stay. | FR-006 |
| Q-4 | Click Line. Push Escape. | Line has a mark, then no mark. The canvas hint shows "Line: placeholder tool", then the selection hint. | FR-009 |
| Q-5 | Scroll, pinch and drag in the gap between the layers card and the page strip card. | The canvas pans and zooms. | FR-024 |
| Q-6 | Change to Exporting, then back to Sketching. Open Analyse first. | Exporting shows its "Coming later" tab. Back in Sketching, Analyse opens. The project, page, selection and view do not change. The new ribbon shows in the next frame (SC-005: less than 0.1 seconds). | US4, SC-005 |
| Q-7 | Push `Cmd/Ctrl+K`. Type "fil". Push Enter. | Fillet is in the first three results with "Sketch › Modify". Enter makes Fillet the active tool. | US7, FR-012 |
| Q-8 | Select a line in the layers panel. Right-click it on the canvas. | A card menu shows the line commands (for example Trim, Extend, Mirror). | US2-2, FR-014 |
| Q-9 | Make the window 960 × 600 points. | The labels go away, then the rightmost categories become single buttons. No card touches an edge or a different card. | FR-011, SC-006 |
| Q-10 | Take screenshots at 1440 × 900 and 960 × 600. | Save them as `specs/002-ribbon-structure/screenshot-1440.png` and `screenshot-960.png`. | SC-006, quality gate 5 |

## Checks that a later feature does
- Analyse tool content (US3), real tool prompts (US2-3) and the Text tab trigger (US8): see [research.md](research.md), R-8.
- SC-002 and SC-007 need user tests. They are not part of this quickstart.
