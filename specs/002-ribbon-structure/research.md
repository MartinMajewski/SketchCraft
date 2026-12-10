# Research: Ribbon menu structure and content rules

**Feature**: 002-ribbon-structure | **Date**: 2026-12-10

The Technical Context had no open "NEEDS CLARIFICATION" items. This file records the design decisions.

## R-1. Location of the command catalogue

- **Decision**: Put the catalogue as constant data into a new module `crates/ui-egui/src/catalogue.rs`.
- **Rationale**: Only the ribbon, the search and the context menu use the catalogue. All are L5 parts. The planned L4 `engine` crate ("everything is a command") does not exist. Constitution III adds a layer only when a spec needs it. This spec does not need command execution.
- **Alternatives considered**:
  - A new L4 `engine` crate now. Rejected: no command runs yet. It is a speculative layer.
  - A data file (TOML or RON) that the application reads at start. Rejected: it adds a parser and a failure path. Constant data gets a compile-time check.

## R-2. One source for the catalogue

- **Decision**: The code catalogue is the source. The spec table and `contracts/command-catalogue.md` copy it. A unit test checks the content rules on the code catalogue (R6, R7, label rules, promoted limit).
- **Rationale**: A test that reads Markdown is fragile. The rules that a machine can check are in the test. The review checks that the table agrees with the code (FR-033).
- **Alternatives considered**: Generate the Markdown table from the code. Rejected: it adds a tool for a table with approximately 80 rows.

## R-3. Persistence of the ribbon preferences (FR-006, FR-002)

- **Decision**: Enable the `persistence` feature of `eframe`. Save the `RibbonPrefs` value with `eframe::set_value` in `App::save`. Read it with `eframe::get_value` at start.
- **Rationale**: eframe already finds the configuration folder of each platform and writes the file. The application does not need its own file code.
- **Consequences**:
  - `Cargo.lock` changes (`ron`, `serde` derive, a folder-lookup crate). Run `scripts/third-party-licenses.sh` and the `--check` gate.
  - `ui-egui` gets `serde` with the `derive` feature.
  - A damaged or old preferences file gives `None`. Then the application uses the default preferences. It does not crash (Constitution IV).
  - Unknown command labels in the file are ignored.
- **Alternatives considered**:
  - Own file code with the `dirs` crate and a text format. Rejected: more code and the same new dependency count.
  - No persistence. Rejected: FR-006 requires it.

## R-4. Floating cards (FR-019 to FR-025)

- **Decision**:
  - The canvas becomes the only panel below the project tab bar (`CentralPanel`).
  - The ribbon, the workspace button, the layers panel, the properties panel and the page strip become `egui::Area`s at fixed positions. Each area has a `Frame` with a corner radius and a shadow.
  - A pure function `card_layout(screen, sizes) -> CardRects` calculates the positions with one gap value.
  - A side card has a maximum height. Its content is in a `ScrollArea` with `max_height` and `auto_shrink(true)`. Thus the card height agrees with the content.
  - Menus and popups use the same `Frame` values through one helper `card_frame()`.
- **Rationale**: egui gives pointer input to the top layer under the pointer. An area takes only the pointer input in its own rectangle. Thus the gaps send input to the canvas (FR-024) with no extra code.
- **Risk**: The canvas reads scroll input with `ctx.input()`. This input is global. The canvas must read it only when its response is hovered. The click-dummy already does this (`hover_pos`). Check it in the quickstart (Q-5).
- **Alternatives considered**: `egui::Window` with `movable(false)` and no title bar. Rejected: a window has its own title and resize logic. It is more difficult to control than an area.

## R-5. New theme tokens

- **Decision**: Add the tokens `card` (fill), `card_shadow` (colour), `card_gap` (points), `card_radius` and `contextual` (the mark colour of a contextual tab) to `theme.rs`.
- **Rationale**: The project rule says that all UI colours come from `theme.rs`.

## R-6. Ribbon size modes for small windows (FR-011)

- **Decision**: A pure function `fit_categories(full, icons_only, collapsed, available) -> Vec<Mode>` calculates a mode for each category. The steps are:
  1. If all categories fit with labels, use `Full`.
  2. If not, use `IconsOnly` for all categories.
  3. If the width is still too large, change the rightmost categories to `Collapsed` (one button that opens the category menu), one at a time.
- **Rationale**: The widths of the last frame are sufficient. A pure function gets a unit test.
- **Alternatives considered**: An egui wrap layout. Rejected: a wrap makes a second row and hides no labels.

## R-7. Command search (FR-012)

- **Decision**: A pure function `search(query, workspace) -> Vec<&Command>` with this rank:
  1. The label starts with the query.
  2. A word of the label starts with the query.
  3. A synonym starts with the query.
  4. The label contains the query.
- Case is ignored. Each command shows one time only. "Coming later" commands are in the result, with a disabled look.
- **Rationale**: Approximately 80 commands do not need fuzzy matching. The rank is sufficient for "fil" → Fillet (SC, US7).
- **Alternatives considered**: A fuzzy-match crate. Rejected: a new dependency for a short list.
- **Shortcut**: `S` (when no text field has the focus) and `Cmd/Ctrl+K`, as the spec assumptions say.

## R-8. Scope of the behaviour that needs a real tool

All catalogue commands are "Coming later" or placeholder tools. Thus no real tool, Analyse tool or text edit exists in this feature. The decisions are:

| Requirement | In this feature | Done by a later feature |
|---|---|---|
| FR-009 (one tool, Escape) | Full: the ribbon marks the active placeholder tool. Escape and a workspace change stop it. | — |
| FR-010 (contextual tab) | The state logic and its unit test: open the Text tab, close it, open the last tab again. The UI shows the Text tab when the state has a context. | The text tool spec starts and stops the context. |
| FR-014 (context menu) | A right-click on the selection opens a card menu. The menu shows the catalogue commands for the selection type (field `input`). | Each action spec gives its real effect. |
| FR-015 (tool prompt) | The canvas hint line shows "<label>: placeholder tool" for the active tool. The catalogue has no prompt field yet. | Each tool spec adds the prompt field, the prompt and the input filter. |
| FR-008 (disabled with a reason) | Not necessary: no placeholder command operates on the document. | The first real action adds `Status::Disabled(reason)`. |
| FR-037, FR-039 (tree groups, hide, deactivate) | No change. The ribbon has no tree command (FR-036). | The layers panel spec. |
| FR-016 to FR-018 (Analyse content) | The properties panel shows the content slot of the active Analyse tool. No Analyse tool can start ("Coming later"). | The first Analyse tool spec fills the slot. |

- **Rationale**: The smallest complete change. The structure is ready, and no code is written for tools that do not exist.

## R-9. Commands of the click-dummy

- **Decision**: The click-dummy commands keep their behaviour: a click makes them the active placeholder tool. They have the status `Placeholder`. All other catalogue commands have the status `ComingLater`.
- Changes from the click-dummy:
  - `Select` is removed. "No active tool" is the selection state (spec assumption).
  - `Construction` becomes the catalogue command `Helper Geometry`.
  - The Export category leaves the Sketching workspace. The Exporting workspace gets one tab with "Coming later" commands for SVG, DXF, DWG, PDF, Kerf Compensation and Cut Sequence.
  - The old categories Pattern and Arrange go into Draw, Modify and Align (rule R4).
- **Rationale**: FR-008 has three states. A placeholder command is "enabled". It only marks itself as the active tool.

## R-10. The word "group" in the code and the documents

- **Decision**: Rename all ribbon uses of "group" to "category" in `ribbon.rs` and `docs/architecture.md`. The old code uses "category" for a ribbon tab. Rename these uses to "tab".
- **Rationale**: Since revision 7, the spec gives "group" to the scene tree only.
