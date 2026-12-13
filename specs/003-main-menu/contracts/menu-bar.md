# Contract: menu bar content

This contract is the source for `MENUS` in `crates/ui-egui/src/menu_bar.rs`. Change both in the same commit. The unit tests check that they agree.

"—" in the Shortcut column: no shortcut. "Later" in the State column: disabled, "Coming later".

## ◆ SketchCraft

The title of the SketchCraft menu is the logo "◆ SketchCraft" (FR-001a). The spec calls it "the SketchCraft menu".

| Entry | State | Shortcut |
|---|---|---|
| About | enabled | — |
| *separator* | | |
| Settings | Later | `Cmd/Ctrl+,` (shows when enabled) |
| Update | Later | — |
| *separator* | | |
| Quit | enabled | `Cmd/Ctrl+Q` |

## Project

| Entry | State | Shortcut |
|---|---|---|
| New | enabled | `Cmd/Ctrl+N` |
| Open… | Later | `Cmd/Ctrl+O` (shows when enabled) |
| Open Recent ▸ | submenu: "No recent projects" (disabled) | — |
| *separator* | | |
| Project Settings | Later | — |
| *separator* | | |
| Close Project | enabled | `Cmd/Ctrl+W` |

## View, Window, Help

Each menu has one entry: "Coming later" (disabled).

## Reserved keys (FR-014)

The menu MUST NOT use these keys: `S`, `Cmd/Ctrl+K`, Esc. They belong to the command search and the ribbon (spec 002).
