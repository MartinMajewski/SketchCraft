# Quickstart: validate the main menu bar

## Prerequisites

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace      # includes the menu table tests (data-model.md, unit-test rules)
cargo run -p sketchcraft
```

## Manual checks

| ID | Do this | Expected result | Spec |
|---|---|---|---|
| M-1 | Look at the top of the window. | Row 1: "◆ SketchCraft", Project, View, Window, Help. Row 2: the project tabs at full width, without the logo. | FR-001, FR-001a, FR-002 |
| M-2 | Open each menu. Compare with `contracts/menu-bar.md`. | The entries, the separators, the states and the shortcuts agree. The menus have the same look as the ribbon menus. | FR-003 to FR-007, FR-012, FR-015 |
| M-3 | Open Project, then move the pointer to View. | View opens, Project closes. | US3 |
| M-4 | Select Project > New two times. Push `Cmd/Ctrl+N` one time. | Three new "Untitled" tabs. The last one is active. | FR-008 |
| M-5 | Push `Cmd/Ctrl+W` until one project is left, then one more time. | Each push closes the active project. The last push gives a new empty project. | FR-009 |
| M-6 | Select a "Coming later" entry. Push `Cmd/Ctrl+O` and `Cmd/Ctrl+,`. | Nothing occurs. | FR-007, FR-013 |
| M-7 | Select ◆ SketchCraft > About. Push Esc. Open it again, click Close. | The window shows the name, the version, "MIT or Apache-2.0" and NOTICE. Esc and Close close it. | FR-011 |
| M-8 | Start a ribbon tool. Open a menu. Push Esc. | The menu closes. The tool stays active. | Edge case |
| M-9 | Select an element, open a menu, click on empty canvas. | The menu closes. The selection does not change. | Edge case |
| M-10 | Pin a ribbon command. Select Quit. Start the app again. | The app stops. The pin is still there. | FR-010 |
| M-11 | macOS only: repeat M-10 with `Cmd+Q`. | Same result as M-10. | FR-010, research R2 |
| M-12 | Make screenshots at 1440 × 900 and 960 × 600. | All five titles are visible. The menu bar is not higher than 28 points. No card touches the menu bar or the tab bar. | SC-003, SC-004 |
| M-13 | Click into the ribbon search field. Push `Cmd/Ctrl+N`. | A new "Untitled" tab opens. | Edge case (text field) |
| M-14 | Start a ribbon tool. Open About. Push `Cmd/Ctrl+W`, then Esc. | `Cmd/Ctrl+W` does nothing. Esc closes About. The tool stays active. | Edge case (About) |
| M-15 | Open the Project menu. Push `Cmd/Ctrl+N`. | A new "Untitled" tab opens. The menu closes. | Edge case (menu open) |
