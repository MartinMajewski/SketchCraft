# Data model: Main menu bar

All data is constant UI data in `crates/ui-egui/src/menu_bar.rs`. No change to the document model.

## Menu

| Field | Type | Rule |
|---|---|---|
| `title` | `&'static str` | The title in the menu bar. The first menu shows the logo "◆ SketchCraft" in the accent colour. |
| `entries` | `&'static [Entry]` | At minimum one entry. |

`MENUS: &[Menu]` holds the five menus in the sequence of FR-002.

## Entry

| Variant | Content | Rule |
|---|---|---|
| `Command` | `label`, `action: Option<MenuAction>`, `shortcut: Option<KeyboardShortcut>` | `action == None` means "Coming later": disabled, hover text "Coming later", the shortcut does nothing (FR-007, FR-013). |
| `Submenu` | `label`, `entries` | Open Recent. Its only entry is the disabled "No recent projects" (FR-005). |
| `Separator` | — | Not the first or the last entry of a menu. |

## MenuAction

`About`, `NewProject`, `CloseProject`, `Quit`. `SketchApp` applies the action:

| Action | Effect |
|---|---|
| `About` | `about_open = true`. The About modal shows until it closes. |
| `NewProject` | `new_project()`: the same function as the "+" button. |
| `CloseProject` | `close_project(active)`: the same function as the "×" button. One project left: a new empty project replaces it. |
| `Quit` | `ViewportCommand::Close`. eframe saves the preferences and stops. |

## New state in `SketchApp`

| Field | Type | Use |
|---|---|---|
| `about_open` | `bool` | The About modal is visible. Not saved. While it is true, the popup guard is on, and the menu shortcuts do nothing (plan.md decision 6). |

## Unit-test rules (in `menu_bar.rs`)

1. The menu titles and the entry labels agree with `contracts/menu-bar.md`.
2. Only About, New, Close Project and Quit have an action.
3. No two entries have the same shortcut.
4. No shortcut uses `S`, `Cmd/Ctrl+K` or Esc (FR-014).
5. No menu starts or ends with a separator.
6. Each menu and each submenu has a minimum of one entry (`Menu.entries`).
