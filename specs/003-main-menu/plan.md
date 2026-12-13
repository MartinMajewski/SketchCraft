# Implementation Plan: Main menu bar

**Branch**: `003-main-menu` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-main-menu/spec.md`

## Summary

Add a menu bar row at the top of the window, above the project tab bar. The first menu title is the "◆ SketchCraft" logo. The project tab bar becomes the full-width second row without the logo. The menus come from one constant table in a new module `menu_bar.rs`, as the ribbon commands come from `catalogue.rs`. Four commands operate: About, New, Close Project and Quit. All other commands show "Coming later". New and Close Project use the same functions as the "+" and "×" buttons. The change is only in L5 `ui-egui`. No new dependency.

## Technical Context

**Language/Version**: Rust stable, edition 2024

**Primary Dependencies**: egui 0.37, eframe 0.37 (already in the workspace). APIs used: `egui::MenuBar`, `Ui::menu_button`, `Button::shortcut_text`, `Context::format_shortcut`, `InputState::consume_shortcut`, `egui::Modal`, `Popup::is_any_open`, `ViewportCommand::Close`.

**Storage**: No change. Ribbon preferences stay in eframe persistence. Quit uses the normal close path, which saves them (research R2).

**Testing**: `cargo test -p sketchcraft-ui-egui` (unit tests on the menu table). Manual checks in `quickstart.md`.

**Target Platform**: macOS, Windows, Linux desktop

**Project Type**: desktop application

**Performance Goals**: The menu opens in the same frame as the click (60 fps target as before).

**Constraints**: The window minimum stays 960 × 600 points. The menu bar height is a maximum of 28 points (SC-004). The cards of spec 002 must not touch the menu bar (SC-003).

**Scale/Scope**: 5 menus, 15 entries, 1 new module, changes in `lib.rs` and `canvas.rs`.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Not affected. No geometry changes. |
| II. Spec before code | Pass. Spec revision 3 is approved. |
| III. Layered workspace | Pass. All changes are in L5 `ui-egui`. No new layer. |
| IV. Never crash | Pass. No `unwrap`. Quit uses the normal close path of eframe. |
| V. Tested logic, lean code | Pass. The menu table gets unit tests. No new crate, no new dependency. |
| VI. Clean-room | Pass. The menu structure is a common desktop pattern. The logo is the existing text mark, not a new brand asset, so `LICENSE-BRAND` is not affected. |
| Colours from `theme.rs` | Pass. The menu bar uses `T.chrome`, the logo uses `T.accent`. |
| ASD-STE100 | Pass. Menu text is in the contract. |

Post-design check: no change. No violation. Complexity Tracking stays empty.

## Project Structure

### Documentation (this feature)

```text
specs/003-main-menu/
├── spec.md
├── plan.md              # this file
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── menu-bar.md      # the menu content, the order and the shortcuts
├── checklists/
│   └── requirements.md
└── tasks.md             # /speckit.tasks output
```

### Source Code

```text
crates/ui-egui/src/
├── menu_bar.rs   # NEW: the menu table (MENUS), MenuAction, show(), shortcuts(), about window, tests
├── lib.rs        # menu bar row above the project tab bar; logo out of the tab bar;
│                 # new_project() and close_project() shared by the tab bar and the menu;
│                 # apply MenuAction; "a popup was open" flag at the frame start
└── canvas.rs     # ignore a click on the canvas if a popup was open at the frame start
docs/architecture.md   # UI layout diagram: the menu bar row
```

**Structure Decision**: One new module in the existing L5 crate. It follows the pattern of `catalogue.rs`: constant data plus unit tests. The UI code reads the table.

## Design decisions

1. **One constant table.** `MENUS` holds the five menus and their entries. The UI and the shortcut handler read the same table. Thus the menu text, the state and the shortcut cannot disagree (FR-012, FR-013).
2. **Actions go back to the app.** `menu_bar::show` and `menu_bar::shortcuts` return `Option<MenuAction>`. `SketchApp` applies it. The menu module does not change the tabs itself.
3. **New and Close Project share code with the tab bar.** Move the bodies of the "+" and "×" handlers into `SketchApp::new_project()` and `SketchApp::close_project(i)` (FR-008, FR-009).
4. **Quit sends `ViewportCommand::Close`.** eframe then calls `save()` and stops, as for a window close (FR-010, research R2).
5. **About is an `egui::Modal`.** It closes with its Close button, with Esc, or with a click outside (FR-011).
6. **Popup guard.** At the start of `ui()`, read `Popup::is_any_open` or `about_open`. If one is true, the canvas ignores clicks, and Esc does not stop the tool (spec edge cases, research R4). The menu shortcuts operate while a menu is open, and `Popup::close_all` closes the menu. They do nothing only while `about_open` is true. This also fixes the same problem for the ribbon menus. No tool acts on a click yet. Thus the guard blocks only the selection: `shortcut: the guard blocks only selection clicks, extend it to tool clicks with the first drawing tool spec`.
7. **Disabled entries.** A "Coming later" entry is a disabled button with the hover text "Coming later". Its shortcut is not consumed (FR-013).

## Complexity Tracking

No violations.
