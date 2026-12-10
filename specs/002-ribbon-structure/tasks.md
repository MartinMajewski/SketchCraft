# Tasks: Ribbon menu structure and content rules

**Input**: Design documents from `specs/002-ribbon-structure/`: [spec.md](spec.md) (approved, revision 8), [plan.md](plan.md) (approved), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Constitution V requires a unit test for new logic. Each task that adds pure logic also adds its `#[cfg(test)] mod tests` in the same file. The UI parts get the manual checks of [quickstart.md](quickstart.md).

**Format**: `- [ ] T### [P?] [US?] Description with file path`. `[P]` = the task can run in parallel (a different file, no open dependency).

**Paths**: All source paths are relative to the repository root. `ui` means `crates/ui-egui/src/`.

---

## Phase 1: Setup

**Purpose**: Dependencies and licence files.

- [X] T001 Add the feature `persistence` to `eframe` and add `serde` (feature `derive`) to `[workspace.dependencies]` in `Cargo.toml`. Add `serde.workspace = true` to `crates/ui-egui/Cargo.toml` (research R-3).
- [X] T002 Run `cargo build --workspace`. Then run `scripts/third-party-licenses.sh` to update `THIRD-PARTY-LICENSES.txt`. Then run `scripts/third-party-licenses.sh --check`. If the script rejects a crate, stop and tell the user.
- [X] T003 [P] Add the tokens `card`, `card_shadow`, `card_gap`, `card_radius` and `contextual` to `Tokens` and `DARK` in `crates/ui-egui/src/theme.rs` (research R-5, contracts/ui-layout.md "Card rules").

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: The catalogue and the ribbon state. All user stories use them.

**⚠️ CAUTION**: Do not start a user story phase before this phase is complete.

- [X] T004 Make `crates/ui-egui/src/catalogue.rs` with the types `Workspace`, `RibbonTab`, `Category`, `Command`, `Kind`, `Status` and `Context`. Use the fields of data-model.md (`Workspace.name`, `Workspace.icon`, `Workspace.description`, `Workspace.tabs`, `RibbonTab.name`, `RibbonTab.context`, `RibbonTab.categories`, `Category.name`, `Category.commands`, `Category.promoted`, `Command.label`, `Command.icon`, `Command.description`, `Command.kind`, `Command.shortcut`, `Command.synonyms`, `Command.heading`, `Command.status`, `Command.input`). Do not add `Status::Disabled` or `Command.prompt` (data-model.md, "Two items are not in this feature"). Add `mod catalogue;` to `crates/ui-egui/src/lib.rs`.
- [X] T005 Fill `CATALOGUE` in `crates/ui-egui/src/catalogue.rs` with all rows of contracts/command-catalogue.md: Sketching (Sketch, Analyse, Text contextual) and Exporting (Export). Give each command a one-sentence STE description. Use the click-dummy glyphs where they exist (research R-9).
- [X] T006 Add the rule tests to `crates/ui-egui/src/catalogue.rs` (`mod tests`). Cover each item of data-model.md "Validation rules" (`Command.label` unique and 1 to 3 words, `RibbonTab.categories` 2 to 5, `Category.commands` 1 to 24, `Category.promoted` maximum 4 and present, subheadings above 8 commands, `Command.shortcut` unique, FR-004 sequence, no "Group" label for FR-036 and FR-038). Add `commands_for(workspace, kind)` (data-model.md "Context menu filter", `Command.input`) with a unit test (FR-014).
- [X] T007 Make `RibbonState` in `crates/ui-egui/src/ribbon.rs` with the fields of data-model.md (`RibbonState.workspace`, `RibbonState.tab`, `RibbonState.context`, `RibbonState.tool`, `RibbonState.prefs`). Implement the transitions of data-model.md "State transitions" as methods: `start_command`, `stop_tool`, `set_workspace`, `set_tab`, `start_context`, `stop_context`. Add unit tests for each transition. Remove the old `CATEGORIES` constant and the old `Ribbon` type. Keep a minimal `show` that draws only the tab names of the current workspace, so that the application compiles. T010 replaces it.
- [X] T008 Change `tool: &str` to `tool: Option<&str>` in `crates/ui-egui/src/canvas.rs` and `crates/ui-egui/src/lib.rs`. `None` is the selection state. The click selects only when `tool` is `None` (research R-9: no `Select` command).

**Checkpoint**: `cargo test -p sketchcraft-ui-egui` passes. The application compiles. The ribbon shows the tab names only.

---

## Phase 3: User Story 1 - Sketch with one tab (Priority: P1) 🎯 MVP

**Goal**: The Sketch tab shows Draw, Modify, Constrain and Align with promoted commands, category menus, pins and tooltips.

**Independent Test**: quickstart.md Q-1, Q-2, Q-3. Draw the sample plate with the Sketch tab only: zero tab changes.

- [X] T009 [US1] Add `RibbonPrefs` to `crates/ui-egui/src/ribbon.rs` with `serde` (`RibbonPrefs.workspace`, `RibbonPrefs.last_tab`, `RibbonPrefs.pins` in data-model.md). Implement `promoted(category)`, `pin`, `unpin` and `reset`. A fifth pin removes the oldest pin and returns a message. Unknown names and labels are ignored. Add unit tests for these rules.
- [X] T010 [US1] Draw the tab row and the categories of the current tab in `crates/ui-egui/src/ribbon.rs`. Each category shows its promoted commands (icon and label) and its label with `▾`. Mark the active tool. A click calls `RibbonState::start_command` (FR-007, FR-008, FR-009).
- [X] T011 [US1] Add the tooltip of each command in `crates/ui-egui/src/ribbon.rs`: label, description, shortcut, and "Coming later" if applicable. Show `ComingLater` commands with a dimmed look from `theme.rs` (FR-007, FR-008).
- [X] T012 [US1] Add the category menu in `crates/ui-egui/src/ribbon.rs`: all commands in sequence, a subheading when `Command.heading` changes, the shortcut, a pin button for each row, and "Reset category" at the end (FR-006, contracts/ui-layout.md).
- [X] T013 [US1] Load `RibbonPrefs` with `eframe::get_value` in `SketchApp::new` and save it in `App::save` in `crates/ui-egui/src/lib.rs`. Pass `cc.storage` from `apps/sketchcraft/src/main.rs`. If the value is missing or damaged, use the default (Constitution IV).
- [X] T014 [US1] Add `fit_categories` to `crates/ui-egui/src/ribbon.rs` (research R-6) with unit tests. Use it in the ribbon UI: `IconsOnly` hides the labels, `Collapsed` shows one button that opens the category menu (FR-011).

**Checkpoint**: US1 works alone. Q-1, Q-2 and Q-3 pass.

---

## Phase 4: User Story 2 - Select first, or select in a tool (Priority: P1)

**Goal**: With no active tool, the click selects and the right-click opens a context menu. With an active tool, the canvas shows a placeholder hint. Escape stops the tool.

**Independent Test**: quickstart.md Q-4 and Q-8.

- [X] T015 [US2] Handle `Escape` in `SketchApp::ui` in `crates/ui-egui/src/lib.rs`: call `RibbonState::stop_tool` (FR-009).
- [X] T016 [US2] Show "<label>: placeholder tool" for the active tool in the canvas hint line in `crates/ui-egui/src/canvas.rs`. If no tool is active, show the selection hint (FR-015, plan.md scope boundary 1).
- [X] T017 [US2] Add the context menu in `crates/ui-egui/src/canvas.rs`. If no tool is active and the right-click is on the selected element, show the result of `catalogue::commands_for` (T006) for the entity kind. A click calls `start_command` (FR-014). Keep the right-drag pan.

**Checkpoint**: US2 works with US1. Q-4 and Q-8 pass.

---

## Phase 5: User Story 3 - Analyse the sketch before export (Priority: P1)

**Goal**: The Analyse tab shows Measure and Check. The properties panel has the slot for the content of an Analyse tool (research R-8).

**Independent Test**: The Analyse tab shows Measure and Check with "Coming later" commands. The full test waits for the first Analyse tool spec (plan.md, scope boundary 2).

- [X] T018 [US3] Add the Analyse content slot in `crates/ui-egui/src/properties.rs`: if the active tool is in the Analyse tab, show the tool name and its content in place of the selection settings. When the tool stops, show the selection settings again (FR-016). Add a `// shortcut: no Analyse tool exists, fill the slot in the first Analyse tool spec` comment.

**Checkpoint**: The Analyse tab and the slot exist. No Analyse tool can start.

---

## Phase 6: User Story 4 - Change to the Exporting workspace (Priority: P1)

**Goal**: The workspace card changes between Sketching and Exporting. The project, page, selection and view do not change.

**Independent Test**: quickstart.md Q-6.

- [X] T019 [US4] Draw the workspace button in `crates/ui-egui/src/ribbon.rs`: icon and name of the current workspace. A click opens a card menu with each workspace, its icon, its one-line description and a mark on the current workspace. A selection calls `RibbonState::set_workspace` (FR-001, FR-002).
- [X] T020 [US4] Save the last tab of each workspace in `RibbonPrefs.last_tab` (data-model.md) in `crates/ui-egui/src/ribbon.rs`, and restore it at start. Add a unit test: Sketching/Analyse → Exporting → Sketching opens Analyse.

**Checkpoint**: Q-6 passes.

---

## Phase 7: User Story 5 - Floating window layout (Priority: P1)

**Goal**: The canvas fills the window below the project tab bar. The ribbon, the workspace button, the layers panel, the properties panel and the page strip are cards.

**Independent Test**: quickstart.md Q-5, Q-9, Q-10.

- [X] T021 [P] [US5] Make `crates/ui-egui/src/cards.rs` with `card_layout` (data-model.md "CardRects") and its unit tests: equal gaps to the edges and between the cards, and the maximum side card height. Add `card_frame()` (corner radius, shadow and fill from the T003 tokens) and `side_header(ui, title)` (title and grip mark `⠿`, no function). Add `mod cards;` to `crates/ui-egui/src/lib.rs`.
- [X] T022 [US5] Change `SketchApp::ui` in `crates/ui-egui/src/lib.rs`: keep the project tab bar as a `Panel::top`, make the canvas a `CentralPanel`, and show the five cards as `egui::Area`s at the `card_layout` rectangles (FR-019, FR-021).
- [X] T023 [P] [US5] Put the layers content into a `ScrollArea` with `max_height` and `auto_shrink(true)`, under `side_header` in `crates/ui-egui/src/layers.rs` (FR-022, FR-023).
- [X] T024 [P] [US5] Do the same as T023 for the properties panel in `crates/ui-egui/src/properties.rs`.
- [X] T025 [US5] Use `card_frame()` for all menus and popups (category menu, workspace list, search results, context menu) in `crates/ui-egui/src/ribbon.rs` and `crates/ui-egui/src/canvas.rs` (FR-025).
- [X] T026 [US5] Make sure that the canvas reads scroll and zoom input only when its response is hovered in `crates/ui-egui/src/canvas.rs` (FR-024, research R-4 risk). Do quickstart Q-5.

**Checkpoint**: Q-5 and Q-9 pass. No card touches an edge or a different card.

---

## Phase 8: User Story 6 - Contributors put new commands in the correct location (Priority: P2)

**Goal**: A contributor finds the rules and the catalogue, and a test checks the rules.

**Independent Test**: The catalogue test (T006) fails when a rule breaks. A contributor finds the rules from `AGENTS.md`.

- [X] T027 [US6] Add a short section "Ribbon commands" to `AGENTS.md`. Tell contributors to use the rules FR-026 to FR-035 of `specs/002-ribbon-structure/spec.md`, and to change `crates/ui-egui/src/catalogue.rs` and `contracts/command-catalogue.md` in the same commit (FR-033).

---

## Phase 9: User Story 7 - Find a command by its name (Priority: P2)

**Goal**: The user finds and starts a command with the keyboard.

**Independent Test**: quickstart.md Q-7.

- [X] T028 [P] [US7] Make `crates/ui-egui/src/search.rs` with `search(query, workspace)` and the rank of research R-7, with unit tests ("fil" → Fillet in the first three results, "round" → Fillet and Circle, "zzz" → no result, case is ignored). Use `Command.synonyms` (data-model.md). Add `mod search;` to `crates/ui-egui/src/lib.rs`.
- [X] T029 [US7] Add the search field at the right end of the tab row in `crates/ui-egui/src/ribbon.rs`. Show the results in a card under it: label, "Tab › Category" and the status. Show "No command found" for no result. `Enter` starts the first enabled result (FR-012).
- [X] T030 [US7] Give the focus to the search field with `Cmd/Ctrl+K`, and with `S` when no text field has the focus, in `crates/ui-egui/src/lib.rs`.

**Checkpoint**: Q-7 passes.

---

## Phase 10: User Story 8 - Contextual text commands (Priority: P3)

**Goal**: The ribbon shows the Text tab while the text edit context is active.

**Independent Test**: The unit test of T007 (start and stop the context) passes. The UI trigger waits for the text tool spec (plan.md, scope boundary 3).

- [X] T031 [US8] Show the contextual tab at the right of the fixed tabs with the `contextual` token mark in `crates/ui-egui/src/ribbon.rs`, when `RibbonState.context` (data-model.md) is set (FR-010). Add a `// shortcut: no text edit exists, the text tool spec calls start_context` comment.

---

## Phase 11: Polish and cross-cutting concerns

- [ ] T032 [P] Update `docs/architecture.md`: the floating layout diagram, the new modules (`catalogue.rs`, `search.rs`, `cards.rs`), and "category" in place of "group" for the ribbon (research R-10).
- [ ] T033 [P] Make sure that `crates/ui-egui/src/catalogue.rs` agrees with `specs/002-ribbon-structure/contracts/command-catalogue.md` row by row (SC-004). Also make sure that each label uses simple words and copies no commercial product (FR-034). If they disagree, fix the contract or the code, and tell the user about each change.
- [ ] T034 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `scripts/third-party-licenses.sh --check`. If a gate fails, fix the cause.
- [ ] T035 Run `cargo run -p sketchcraft`. Do quickstart.md Q-1 to Q-9. Save the screenshots `specs/002-ribbon-structure/screenshot-1440.png` and `screenshot-960.png` (Q-10).

---

## Dependencies and execution order

### Phase dependencies
- Phase 1 (Setup) has no dependency.
- Phase 2 (Foundational) needs Phase 1. It blocks all user stories.
- Phases 3 to 10 need Phase 2.
- Phase 11 needs all the user stories that you deliver.

### User story dependencies
- **US1** (P1): needs Phase 2 only. It is the MVP.
- **US2** (P1): needs Phase 2. T017 uses the card menu style of T025 if US5 is complete. Without US5, it uses the default egui menu.
- **US3** (P1): needs Phase 2.
- **US4** (P1): needs T009 (`RibbonPrefs`) from US1.
- **US5** (P1): needs Phase 2. T025 needs the menus of T012, T017, T019 and T029. Do T025 after them, or repeat it for later menus.
- **US6** (P2): needs T006.
- **US7** (P2): needs Phase 2. T029 needs the tab row of T010.
- **US8** (P3): needs T007 and the tab row of T010.

### Inside a phase
- Pure logic and its tests come before the UI that uses them.
- Tasks in the same file are sequential.

## Parallel examples

- **Phase 1**: T003 can run in parallel with T001 and T002.
- **US5**: T021, T023 and T024 can run in parallel (different files).
- **Across stories, after Phase 2**: T021 (`cards.rs`), T028 (`search.rs`) and T009 (`ribbon.rs`) can run in parallel.
- **Polish**: T032 and T033 can run in parallel.

## Implementation strategy

### MVP first
1. Complete Phase 1 and Phase 2.
2. Complete Phase 3 (US1).
3. **Stop and validate**: do Q-1 to Q-3. Commit with the subject `002-ribbon-structure: …`.

### Incremental delivery
1. After the MVP, deliver US2, US3, US4 and US5 (all P1). Commit after each story.
2. Then deliver US6 and US7 (P2), then US8 (P3).
3. Tick each task in this file when it is complete.
4. Do Phase 11 last.

## Summary

| Phase | Tasks | Count |
|---|---|---|
| Setup | T001–T003 | 3 |
| Foundational | T004–T008 | 5 |
| US1 | T009–T014 | 6 |
| US2 | T015–T017 | 3 |
| US3 | T018 | 1 |
| US4 | T019–T020 | 2 |
| US5 | T021–T026 | 6 |
| US6 | T027 | 1 |
| US7 | T028–T030 | 3 |
| US8 | T031 | 1 |
| Polish | T032–T035 | 4 |
| **Total** | | **35** |
