# Implementation Plan: Canvas tool cursor

**Branch**: `006-canvas-tool-cursor` | **Date**: 2026-12-14 | **Spec**: [Approved specification](spec.md)

**Status**: Approved on 2026-12-14

## Summary

Show the system pointer for idle canvas input and ordinary selection. For Line and the canvas phase of Project, draw a precision cross beside the current command icon. Use the same position as each tool. Decide which cursor to show after the application processes tool input and controls.

## Technical Context

| Topic | Decision |
|---|---|
| Language | Rust stable, edition 2024, minimum 1.95 |
| Dependencies | Use the current egui and eframe 0.37 dependencies. |
| Storage | Keep cursor feedback in the current UI pass. |
| Tests | Use same-crate unit tests and desktop checks. |
| Platform | SketchCraft desktop on macOS, Windows and Linux. |
| Performance | Resolve one cursor per UI pass. Measure and draw one icon only when a tool needs it. |
| Scope | Cursor display for the canvas. Use the existing catalogue icons and theme tokens. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass. Use the current tool positions. | Pass. Keep the Line snap calculation and the Project hit test as they are. |
| II. Spec before code | Pass. The user approved the specification. | Pass. Stop for plan approval before tasks and code. |
| III. Layers | Pass. Cursor feedback belongs to the UI. | Pass. Keep all source changes in L5. |
| IV. Never crash | Pass. Missing pointer and tool states are normal. | Pass. Handle absent input and unavailable icon space without a fallible project change. |
| V. Tests and scope | Pass. Reuse the canvas and existing tool states. | Pass. Add tests for cursor state, position and input ownership. |
| VI. Clean room | Pass. Use the current command icons. | Pass. Use no new assets or external source material. |

## Project Structure

### Documentation

- [Research](research.md)
- [Data model](data-model.md)
- [Canvas cursor contract](contracts/canvas-cursor.md)
- [Validation guide](quickstart.md)

### Source code

| Path | Responsibility |
|---|---|
| `crates/ui-egui/src/canvas.rs` | Keep cursor coordinates and tool inputs. Supply the positions and frame bounds for cursor display. Draw the cross and icon. |
| `crates/ui-egui/src/lib.rs` | Resolve cursor state after the controls and tool actions. Use the final tool and the current input owner. |
| `crates/ui-egui/src/theme.rs` | Supply theme tokens for the cross and icon. Reuse existing tokens where suitable. |

Reuse the catalogue command lookup. Keep each command in its current location with its current icon. Keep the model and file format unchanged.

## Implementation design

1. Remove the unconditional cross from `canvas::show`. Keep the calculation of `view.cursor_mm` for the preview, placement and page strip. Use the same camera to project that point for Line.
2. Use the raw canvas hover position for Project. Preserve the `candidate_at` hit test and its tolerance of six screen points. Keep the page strip coordinates independent of the Project cross.
3. Return transient display data separately from click actions. Resolve the cursor after the cards, Project actions, final `sync_line_tool`, cancellation and placement. Check the [tool conditions](contracts/canvas-cursor.md) against the final ribbon command.
4. Preserve `canvas_blocked` for input. Check the current popups, search results, About window and modal again before display. If a control closes and blocks the current pass, request a repaint for the next pass.
5. Use the canvas response rectangle and hover result. Exclude the actual rectangles that `card` returns. The smaller `clear` rectangle excludes valid gaps. Use the canvas paint layer and clip the cursor to the canvas.
6. Measure the catalogue icon. Try the right and left sides, then other adjacent positions that avoid the controls and cross centre. Keep the cross at the tool position. Hide the system pointer only when the custom cursor is visible. Preserve the cursor that each control sets.

## Verification

Add tests for idle and selection, Line position, Project phase, control ownership, icon position and state changes without pointer movement. Check the cursor output and cross count across UI passes with no pointer movement. Run the existing canvas and Line regression tests. Follow the [validation guide](quickstart.md) for the workspace checks, desktop tests and screenshots.

No constitution exception or open design question remains.
