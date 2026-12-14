# Research: Main menu bar

## R1: Menu bar widget

- **Decision**: Use `egui::MenuBar::new().ui(..)` in a `Panel::top("menu_bar")` with the `T.chrome` fill, then `ui.menu_button(..)` for each menu. Use `Button::shortcut_text(ctx.format_shortcut(..))` for the shortcut column.
- **Rationale**: egui 0.37 has this widget. The ribbon menus already use `menu_button`, so the menus get the card look of spec 002 (FR-015) without new code. `format_shortcut` shows `⌘N` on macOS and `Ctrl+N` on Windows and Linux.
- **Alternatives considered**: A native menu crate (for example `muda`). The user rejected the macOS system menu bar (FR-016). A hand-made bar of buttons and popups. It needs more code and does not switch menus on hover.

## R2: Quit and the saved preferences

- **Decision**: Quit sends `ViewportCommand::Close`.
- **Rationale**: In eframe 0.37, a close of the window ends the event loop. On `LoopExiting`, eframe calls `save_and_destroy`, which calls `App::save` (see `eframe/src/native/run.rs`). Thus the ribbon preferences are saved (FR-010).
- **Note**: On macOS, the default application menu of the system also has Quit with `Cmd+Q`. That path also ends the event loop and saves. The result is the same as the in-window Quit. The quickstart checks both.
- **Changed by spec 004 (research D15)**: That system path ended the application with no question about changes. Spec 004 turns the default system menu off, so `Cmd+Q` uses the in-window Quit.
- **Alternatives considered**: `std::process::exit`. It does not save. Rejected.

## R3: Shortcuts

- **Decision**: Handle the shortcuts with `InputState::consume_shortcut` once per frame, before the panels draw. Only enabled entries with a shortcut take part. New `Cmd/Ctrl+N`, Close Project `Cmd/Ctrl+W`, Quit `Cmd/Ctrl+Q`.
- **Rationale**: `consume_shortcut` removes the key event, so no other widget gets it. A disabled entry does not consume its key (FR-013). The ribbon catalogue has no shortcuts yet. The search uses `S` and `Cmd/Ctrl+K`. A unit test checks that no menu shortcut uses these keys or Esc (FR-014).
- **Text fields**: `Cmd/Ctrl+N`, `W` and `Q` are not text edit shortcuts in egui. Thus they can operate while a text field has the focus.

## R4: Clicks and Esc while a menu is open

- **Decision**: Read `Popup::is_any_open(ctx)` at the start of `ui()`, before any panel draws. If true, the canvas ignores the click and the right-click of this frame, and Esc does not stop the tool.
- **Rationale**: egui closes a menu on a click outside it and on Esc. But the same click also reaches the canvas response, and the same Esc reaches the tool handler. The state from the start of the frame tells if the click or the Esc was for the menu.
- **Alternatives considered**: Check the state after the menu bar draws. The menu is already closed then. Rejected.

## R5: About window

- **Decision**: `egui::Modal` with the name, `env!("CARGO_PKG_VERSION")`, "MIT or Apache-2.0", a reference to the NOTICE file and a Close button.
- **Rationale**: The modal blocks the canvas behind it and has `should_close()` for Esc and a click outside. The version comes from the workspace version, so it is always current.
- **Alternatives considered**: `egui::Window`. It does not block the canvas. Rejected.

## R6: Height at the minimum window size

- **Decision**: The menu bar row is 24 points high (`interact_size.y` plus a small margin). The project tab bar stays 34 points.
- **Rationale**: At 600 points, the canvas area becomes 542 points high. The ribbon card (about 90 points), the page strip (36 points) and the gaps leave about 380 points for the side cards. This is sufficient. `card_layout` already uses the canvas rectangle, so the cards move down without a change. The quickstart checks SC-003 with screenshots.
