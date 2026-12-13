# Tasks: Main menu bar

**Input**: Design documents from `specs/003-main-menu/`: [spec.md](spec.md) (revision 3), [plan.md](plan.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/menu-bar.md](contracts/menu-bar.md), [quickstart.md](quickstart.md)

**Tests**: Constitution V requires a unit test for new logic. The menu table gets the unit tests of data-model.md ("Unit-test rules"). The UI parts get the manual checks of [quickstart.md](quickstart.md).

**Format**: `- [ ] T### [P?] [US?] Description with file path`. `[P]` = the task can run in parallel (a different file, no open dependency).

**Paths**: All source paths are relative to the repository root.

**Setup**: This feature has no setup phase. It adds no dependency and no theme token (plan.md, Technical Context).

---

## Phase 1: Foundational (blocking prerequisites)

**Purpose**: The menu table, the menu bar row and the popup guard. All user stories use them.

**⚠️ CAUTION**: Do not start a user story phase before this phase is complete.

- [X] T001 Make `crates/ui-egui/src/menu_bar.rs` with the types `Menu`, `Entry` and `MenuAction` of data-model.md (`Menu.title`, `Menu.entries`, `Entry::Command` with `label`, `action`, `shortcut`, `Entry::Submenu`, `Entry::Separator`, `MenuAction`). Fill the constant `MENUS` with all rows of contracts/menu-bar.md, in the same sequence. Use `egui::KeyboardShortcut` with `Modifiers::COMMAND` for the shortcuts. Add `mod menu_bar;` to `crates/ui-egui/src/lib.rs`.
- [X] T002 Add `#[cfg(test)] mod tests` to `crates/ui-egui/src/menu_bar.rs` with the five unit-test rules of data-model.md: the titles and labels agree with contracts/menu-bar.md, only About, New, Close Project and Quit have an action, no duplicate shortcut, no shortcut on `S`, `Cmd/Ctrl+K` or Esc (FR-014), no separator at the start or the end of a menu, and a minimum of one entry in each menu and submenu (data-model.md, `Menu.entries`). Run `cargo test -p sketchcraft-ui-egui`.
- [X] T003 Add `pub fn show(ui: &mut egui::Ui) -> Option<MenuAction>` to `crates/ui-egui/src/menu_bar.rs`. Use `egui::MenuBar::new().ui(..)` and `ui.menu_button(..)` (research R1). Show the first title as "◆ SketchCraft" in `T.accent` (FR-001a). Show an entry with `action: None` as a disabled button with the hover text "Coming later" (FR-007). Show the shortcut of enabled entries with `Button::shortcut_text(ctx.format_shortcut(..))` (FR-012). Show Open Recent as a submenu with the disabled entry "No recent projects" (FR-005).
- [X] T004 In `crates/ui-egui/src/lib.rs`, add `Panel::top("menu_bar")` before `Panel::top("project_tabs")`, with the fill `T.chrome` and a height of a maximum of 28 points (SC-004, research R6). Call `menu_bar::show` in it. Remove the "◆ SketchCraft" label and its space from `SketchApp::project_tabs` (FR-001a).
- [X] T005 In `crates/ui-egui/src/lib.rs`, at the start of `ui()`, before a panel draws, set `menu_open = egui::Popup::is_any_open(ctx) || self.about_open` (research R4, plan.md decision 6, data-model.md `SketchApp.about_open`). Add the field `about_open: bool` here, so that US2 only sets it. If `menu_open` is true, do not call `self.ribbon.stop_tool()` for Esc. Give the value to `canvas::show` as a new parameter `menu_open`. In `crates/ui-egui/src/canvas.rs`, if `menu_open` is true, ignore `response.clicked()` and `response.secondary_clicked()` for the selection. Add the `shortcut:` comment of plan.md decision 6. In the commit message, state that the guard also changes the ribbon menus of spec 002.

**Checkpoint**: The app shows the menu bar with all five menus. No command operates yet.

---

## Phase 2: User Story 1 - Manage projects from the menu (Priority: P1) 🎯 MVP

**Goal**: New and Close Project operate from the menu and with their shortcuts.

**Independent Test**: Use Project > New two times and Project > Close Project one time. The tab bar shows one new tab more than at the start, and the correct tab is active.

- [X] T006 [US1] In `crates/ui-egui/src/lib.rs`, move the body of the "+" handler into `SketchApp::new_project(&mut self)` and the body of the close handler into `SketchApp::close_project(&mut self, i: usize)`. Make `project_tabs` call them (FR-008, FR-009). Keep the rule: if no tab is left, a new empty project replaces it.
- [X] T007 [US1] Add `fn apply(&mut self, action: MenuAction, ctx: &egui::Context)` to `SketchApp` in `crates/ui-egui/src/lib.rs`. Apply `MenuAction::NewProject` with `new_project()` and `MenuAction::CloseProject` with `close_project(self.active)` (data-model.md, `MenuAction`). Call `apply` with the result of `menu_bar::show`.
- [X] T008 [US1] Add `pub fn shortcuts(ctx: &egui::Context) -> Option<MenuAction>` to `crates/ui-egui/src/menu_bar.rs`. Use `consume_shortcut` only for `Entry::Command` entries with an action and a shortcut (data-model.md, `Entry.action`, `Entry.shortcut`; FR-013, research R3). In `crates/ui-egui/src/lib.rs`, call it at the start of `ui()`, before the panels, only if `about_open` is false. If it gives an action, call `egui::Popup::close_all(ctx)` and give the action to `apply` (spec edge cases, plan.md decision 6).
- [X] T009 [US1] Run `cargo run -p sketchcraft`. Do the checks M-4, M-5, M-6, M-13 and M-15 of quickstart.md. If a check fails, fix the code before the next task.

**Checkpoint**: The Project menu operates. Commit: `003-main-menu: … (US1)`.

---

## Phase 3: User Story 2 - Application commands (Priority: P1)

**Goal**: About shows the application information. Quit stops the application and saves the preferences.

**Independent Test**: Select ◆ SketchCraft > About, read the name and the version, and close the window. Then select ◆ SketchCraft > Quit.

- [X] T010 [US2] Add `pub fn about(ctx: &egui::Context, open: &mut bool)` to `crates/ui-egui/src/menu_bar.rs`. Use `egui::Modal` (research R5). Show "SketchCraft", the version `env!("CARGO_PKG_VERSION")`, "Licence: MIT or Apache-2.0", "See the NOTICE file." and a Close button. If the user clicks Close or `should_close()` is true, set `*open = false` (FR-011).
- [X] T011 [US2] In `crates/ui-egui/src/lib.rs`, in `apply`, set `about_open` (data-model.md, `SketchApp.about_open`) for `MenuAction::About`, and send `egui::ViewportCommand::Close` for `MenuAction::Quit` (FR-010, research R2). Call `menu_bar::about` at the end of `ui()`.
- [ ] T012 [US2] Run `cargo run -p sketchcraft`. Do the checks M-1, M-7, M-10, M-11 and M-14 of quickstart.md. If M-11 shows a different result from M-10, stop and tell the user.

**Checkpoint**: About and Quit operate. Commit: `003-main-menu: … (US2)`.

---

## Phase 4: User Story 3 - Placeholder menus (Priority: P2)

**Goal**: View, Window and Help show, and each tells the user that its content comes later.

**Independent Test**: Open View, Window and Help one after the other. Each shows one disabled entry "Coming later".

- [X] T013 [US3] Run `cargo run -p sketchcraft`. Do the checks M-2 and M-3 of quickstart.md. If an entry does not agree with contracts/menu-bar.md, fix `MENUS` in `crates/ui-egui/src/menu_bar.rs` and the tests of T002 in the same commit. Then check all labels in `MENUS` and the About text against ASD-STE100 (FR-018). Names and shortcuts are exceptions.

**Checkpoint**: All menus agree with the contract. Commit: `003-main-menu: … (US3)`.

---

## Phase 5: Polish & cross-cutting concerns

- [X] T014 [P] Update the UI layout diagram and the module list in `docs/architecture.md`: row 1 is the menu bar (`menu_bar.rs`), row 2 is the project tab bar without the logo.
- [X] T015 Do the checks M-8 and M-9 of quickstart.md (Esc and a canvas click while a menu is open).
- [X] T016 Do the check M-12 of quickstart.md. Save the screenshots as `specs/003-main-menu/screenshot-1440.png` and `specs/003-main-menu/screenshot-960.png`.
- [X] T017 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. If a command fails, fix the cause. `Cargo.lock` does not change, so the licence check is not necessary.

---

## Dependencies

- Phase 1 (T001 → T002, T001 → T003 → T004, T005) blocks all user stories.
- US1 (Phase 2) and US2 (Phase 3) both change `apply` in `lib.rs`. Do US1 first, because US2 adds to `apply`.
- US3 (Phase 4) needs only Phase 1.
- Phase 5 needs all stories.

## Parallel opportunities

- T002 (tests) and T003 (UI) are in the same file. Do them one after the other.
- T005 can run in parallel with T003 if two people work: it changes `canvas.rs` and the start of `ui()`.
- T014 can run in parallel with T015 to T017.
- US3 (T013) can run in parallel with US1 and US2 after Phase 1.

## Implementation strategy

1. MVP: Phase 1 and US1. The menu bar shows, and New and Close Project operate. Stop and validate with the US1 test.
2. Add US2 (About, Quit). Validate.
3. Add US3 (check of the placeholder menus). Validate.
4. Do Phase 5. Then merge the branch into `main`.
