# Implementation Plan: Line tool

**Branch**: `005-line-tool` | **Date**: 2026-12-14 | **Spec**: [Approved specification](spec.md)

**Status**: Approved on 2026-12-14

## Summary

Activate the existing Line command. Keep the first point and the preview in the user interface. Use one model position for grid snap, feedback and placement. After the second distinct click, add two free points and one line to the original active sketch. Stop Line after one segment.

## Technical Context

| Topic | Decision |
|---|---|
| Language | Rust stable, edition 2024, minimum 1.95 |
| Dependencies | Use the current workspace crates, egui and eframe 0.37. Add no dependencies. |
| Storage | Use project format 1 and the current save and open operations. |
| Tests | Use Cargo unit tests in each affected crate and desktop checks. |
| Target | Desktop application for macOS, Windows and Linux. Keep the model independent of the platform. |
| Performance | Compute one preview segment per frame. Allocate no project IDs and copy no sketches during the preview. |
| Constraints | Use f64 millimetres with positive y up. Use display units only at the UI boundary. |
| Scope | One active target and one line per activation. Exclude geometry snap, constraints, numeric entry and connected sequences. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass. Use model points. | Pass. Snap in f64 before display conversion. Use exact equality for the two positions. |
| II. Spec before code | Pass. The user approved the specification. | Pass. Stop for plan approval before tasks or code. |
| III. Layers | Pass. Keep UI state in L5. | Pass. L1 owns line creation. L2 owns layer access. L3 retains the file contract. No lower layer needs egui. |
| IV. Never crash | Pass. Require a result for each fallible change. | Pass. Check ID capacity and target access. Publish the temporary records only after success. |
| V. Tests and scope | Pass. Use the existing command and project model. | Pass. Test each new rule in its crate. Add no command engine or general tool framework. |
| VI. Clean room | Pass. Use project sources only. | Pass. Add no assets, borrowed material, dependencies or licence changes. |

Use theme tokens for all new UI colours. Keep production code free of unsafe code, panic, unwrap and expect. Follow the project text standard. No exception to the constitution is necessary.

## Project Structure

### Documentation (this feature)

- [Specification](spec.md) and [requirements checklist](checklists/requirements.md)
- [Phase 0 research](research.md)
- [Phase 1 data model](data-model.md)
- [Line tool interface contract](contracts/line-tool.md)
- [Validation guide](quickstart.md)

### Source Code (repository root)

| Path | Responsibility |
|---|---|
| `crates/sketch/src/model.rs` | Add the atomic line operation and its tests. |
| `crates/doc/src/lib.rs` | Use effective layer access. Add a page operation to reveal the target path and tests for nested groups. |
| `crates/io/src/lib.rs` | Add a save and open regression test only. |
| `crates/ui-egui/src/line_tool.rs` | Keep the temporary target, first point and placement decisions. |
| `crates/ui-egui/src/lib.rs` | Coordinate tool changes, target checks, Show, cancellation and commit. |
| `crates/ui-egui/src/canvas.rs` | Convert pointer positions, apply grid snap and draw the preview and prompts. |
| `crates/ui-egui/src/page_strip.rs` | Format the model cursor position in the project unit. |
| `crates/ui-egui/src/catalogue.rs` | Change only the Line status and test its location. |
| `crates/ui-egui/src/ribbon.rs` | Apply the lock reason to search results and Enter. Test the command paths. |
| `crates/ui-egui/src/search.rs` | Test the Line label and synonym. Keep the rank rules. |
| `specs/002-ribbon-structure/contracts/command-catalogue.md` | Change the Line status in the same commit as the catalogue. |

## Integration decisions

### Activation and target protection (FR-001 through FR-004, FR-011)

Use `RibbonState::start_command` for every entry point. Synchronize Line with the ribbon separately from Project and Insert. Release the previous tool first. Capture the target on activation. For a hidden target, defer the active mark until Show succeeds. Check the full path before any visibility change. Reveal parent groups only on the path back from a successful target lookup.

Handle tab changes and closure before the canvas receives input. Check the target after layer and page controls run. Recheck it immediately before a commit. If the target changes, clear the old Line state without a restart on the new target. If another tool starts, preserve that command.

### Canvas input (FR-005 through FR-008, FR-010, FR-012)

Keep the existing camera and raw hit tests. Convert screen and camera values to f64 before the inverse transform for placement. Store the model cursor as `Option<Point>` in View. Use the current canvas response for each click. Pass the result through `canvas::Out` for the application to process after the controls. Discard a result if the tool or target changed.

Use the frame's initial popup and window state to exclude dismissal clicks. Check the search area and card ownership separately. Preserve the tool state at the start of the click for selection and context menu guards. This prevents a secondary click from both cancelling Line and displaying a menu.

### Commit and persistence (FR-008, FR-009, FR-013)

Follow the [mutation contract](data-model.md#mutation-contract). Keep the first point for a retry only if the positions coincide. Report other errors and stop Line. Use the existing saved project comparison and projection refresh. Keep the preview outside the project and the clipboard. No migration or new file field is necessary.

## Test matrix

| Crate | Cases and expected results |
|---|---|
| sketch | Check fresh IDs, default style, free points and exact positions. Reject equal points, nonfinite values and ID overflow. Compare the sketch and ID source before and after each failure. |
| doc | Check nested visibility, inherited locks, missing targets and sibling flags. Verify that only the target sketch changes and that the project passes validation. |
| io | Save and open a project with a new line. Compare all records and the next ID. Keep the format version unchanged. |
| ui-egui | Test each transition in the data model. Include a replacement tab with identical page and layer IDs, stale input and a failed commit. |
| ui-egui | Test both examples from story 2 at two zoom levels. Include negative ties, grid visibility, Snap points, interval changes and free positions. |
| ui-egui | Check selection, save status, dismissal clicks, right drag versus click, tool replacement and the Show dialog. |
| ui-egui | Run the catalogue, ribbon and search tests. Cover the locked result tooltip, Enter, the synonym and the placeholder regression from the research. |

The [validation guide](quickstart.md) covers SC-001 through SC-005. The current model has no separate deactivation state. The [access decision](research.md#2-target-identity-and-access-fr-002-through-fr-004-fr-011) records this limit. No scope question remains.
