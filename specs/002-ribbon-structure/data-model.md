# Data Model: Ribbon menu structure and content rules

**Feature**: 002-ribbon-structure | **Date**: 2026-12-10

All types are in `crates/ui-egui` (L5). No type in this feature goes into a lower layer.

## Catalogue (constant data, `catalogue.rs`)

### Workspace
| Field | Type | Rule |
|---|---|---|
| `name` | `&'static str` | "Sketching" or "Exporting" (FR-002). |
| `icon` | `&'static str` | Placeholder glyph. |
| `description` | `&'static str` | One line (US4). |
| `tabs` | `&'static [RibbonTab]` | Fixed tabs first, then contextual tabs. |

### RibbonTab
| Field | Type | Rule |
|---|---|---|
| `name` | `&'static str` | For example "Sketch", "Analyse", "Text". |
| `context` | `Option<Context>` | `None` = fixed tab. `Some(Context::TextEdit)` = contextual tab. |
| `categories` | `&'static [Category]` | A fixed tab has 2 to 5 categories (FR-032). |

### Category
| Field | Type | Rule |
|---|---|---|
| `name` | `&'static str` | For example "Draw". |
| `commands` | `&'static [Command]` | 1 to 24 commands (FR-032). The sequence is the menu sequence. |
| `promoted` | `&'static [&'static str]` | Default promoted labels. Maximum 4 (FR-006). Each label is in `commands`. |

A command has an optional `heading` (for example "Generators"). The menu shows a subheading when the heading changes. FR-006 requires subheadings only above 8 commands.

### Command
| Field | Type | Rule |
|---|---|---|
| `label` | `&'static str` | 1 to 3 words, title case, unique in its workspace (FR-007). It is also the identifier. |
| `icon` | `&'static str` | Placeholder glyph (LICENSE-BRAND). |
| `description` | `&'static str` | One sentence (FR-007). |
| `kind` | `Kind` | `Tool` or `Action`. |
| `shortcut` | `Option<&'static str>` | Only if a spec gives one. No two commands share one (edge case). |
| `synonyms` | `&'static [&'static str]` | For search (FR-012), for example "round" for Fillet. |
| `heading` | `Option<&'static str>` | The menu subheading. |
| `status` | `Status` | `Placeholder` or `ComingLater` (FR-008). `Placeholder` is the "enabled" state of FR-008. The spec text "available" has the same meaning. |
| `input` | `&'static [&'static str]` | The entity kinds for the context menu (FR-014), for example `["line"]`. `"all"` = all kinds. Empty = not in a context menu. |

Two items are not in this feature:
- `Status::Disabled(reason)`: No command in the catalogue can be disabled. The first real action that can be disabled adds this variant (plan.md, scope boundary 6).
- `Command.prompt`: No tool needs a selection yet. The first tool spec that needs a selection adds the prompt field (FR-015, plan.md, scope boundary 1).

### Context menu filter
`commands_for(workspace, kind) -> Vec<&Command>` gives the commands whose `Command.input` contains `kind` or `"all"`, in catalogue sequence. It has a unit test (FR-014).

### Validation rules (unit test `catalogue::tests`)
- Each label is unique in its workspace (R6, FR-007).
- Each label has 1 to 3 words in title case (FR-007). The first word starts with a capital letter. Short joining words ("to", "on") and "/" are permitted.
- A fixed tab has 2 to 5 categories. A category has 1 to 24 commands (R7).
- A category has a maximum of 4 promoted labels, and each one exists in the category (FR-006).
- A category with more than 8 commands has subheadings (FR-006).
- Two commands do not have the same shortcut in one workspace.
- No command has the label "Group" or "Create Group" (FR-036, FR-038).
- The Sketching workspace has the tabs Sketch and Analyse, in this sequence, with the categories of FR-004.

## Ribbon state (runtime, `ribbon.rs`)

### RibbonState
| Field | Type | Meaning |
|---|---|---|
| `workspace` | `usize` | The current workspace. |
| `tab` | `Vec<usize>` | The last open fixed tab of each workspace (FR-002, US4). |
| `context` | `Option<Context>` | The active context. If it is set, the contextual tab is open (FR-010). |
| `tool` | `Option<&'static str>` | The active tool. `None` = selection state (FR-009, FR-013). |
| `prefs` | `RibbonPrefs` | The pins of the user. |

### State transitions
| Event | Result |
|---|---|
| Click on a `Placeholder` tool | `tool = Some(label)`. A different active tool stops. |
| Click on a `ComingLater` command | No change (FR-008). |
| Escape | `tool = None`. |
| Workspace change | `tool = None` (edge case). `workspace` changes. The tab of the new workspace is its last tab. |
| Context starts | `context = Some(c)`. The contextual tab opens. |
| Context stops | `context = None`. The last fixed tab opens again. |
| Click on a fixed tab | `tab[workspace]` changes. If a context is active, the contextual tab stays visible but is not open. |

## RibbonPrefs (persisted, `serde`)

| Field | Type | Rule |
|---|---|---|
| `workspace` | `String` | Workspace name. Unknown name → default. |
| `last_tab` | `BTreeMap<String, String>` | Workspace name → tab name. Unknown names are ignored. |
| `pins` | `BTreeMap<String, Vec<String>>` | Key `"Workspace/Tab/Category"` → promoted labels, oldest first. Maximum 4. Unknown labels are ignored. |

Rules:
- A category with no entry in `pins` uses the catalogue default (`promoted`).
- Pin a fifth command: remove the oldest pin, add the new pin at the end, show a message (edge case).
- Unpin: remove the label. Reset: remove the entry.
- A file that eframe cannot read gives the default value (Constitution IV).

## Layout (pure functions)

### CardRects (`cards.rs`)
`card_layout(screen: Rect, ribbon_height, strip_height, workspace_width, side_widths, gap) -> CardRects`. The output has the rectangles of the workspace button, the ribbon, the layers card, the properties card and the page strip. It also has the canvas space between the cards (`clear`). Fit and the hint line use this space. Rules (FR-020 to FR-022):
- Each rectangle has the distance `gap` to the screen edges and to the adjacent rectangles.
- A side card has a maximum height = the space between the ribbon card and the page strip card, minus two gaps.

### Mode (`ribbon.rs`)
`Mode = Full | IconsOnly | Collapsed`. `fit_categories` gives one mode for each category (research R-6).

## Entities that this feature does not implement

- **Tree group**: The layers panel spec implements it (FR-036, FR-037). This feature adds no tree command to the ribbon.
- **Hide / Deactivate**: The layers panel spec implements them (FR-039). The current `visible` flag of the click-dummy stays.
- **Analyse tool content**: Only the slot in the properties panel exists (research R-8).
