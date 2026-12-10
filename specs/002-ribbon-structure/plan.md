# Implementation Plan: Ribbon menu structure and content rules

**Branch**: `002-ribbon-structure` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md) (approved, revision 8)

**Input**: Feature specification from `specs/002-ribbon-structure/spec.md`

## Summary

The ribbon of the click-dummy has six tabs and no rules. This feature replaces it with the structure of the spec:
- A workspace card (Sketching, Exporting).
- The tabs Sketch and Analyse, with categories and the command catalogue.
- Category menus with pins that the application keeps after a restart.
- Command search, a context menu for the selection, and a contextual Text tab.
- Size modes for small windows.

The window changes to the floating layout: the canvas fills the window below the project tab bar, and all panels are cards on it.

The work stays in the L5 crate `ui-egui`. The catalogue is constant Rust data with a unit test for the content rules. The pure logic (state, pins, search, card layout, size modes) has unit tests. The only new dependency is the `persistence` feature of `eframe` (research R-3).

## Technical Context

**Language/Version**: Rust 1.95 or later, edition 2024

**Primary Dependencies**: egui 0.37, eframe 0.37 (new: feature `persistence`), serde with `derive` (new direct dependency of `ui-egui`)

**Storage**: The eframe storage file in the configuration folder of the platform. It holds `RibbonPrefs` only.

**Testing**: `cargo test` unit tests in `crates/ui-egui` (`#[cfg(test)] mod tests` in each new module). Manual checks and screenshots from [quickstart.md](quickstart.md).

**Target Platform**: macOS, Windows and Linux desktop

**Project Type**: Desktop application (Cargo workspace)

**Performance Goals**: A workspace change shows the new ribbon in the next frame (less than 0.1 seconds, SC-005). Search over approximately 80 commands in each frame. 60 fps does not decrease.

**Constraints**:
- No egui below L5.
- No `unwrap`, `expect` or `panic!`.
- A damaged preferences file must not stop the start (Constitution IV).
- Minimum window 960 × 600 points.

**Scale/Scope**: 2 workspaces, 4 tabs, 9 categories, approximately 80 commands. 5 cards.

## Constitution Check

*Gate before Phase 0, and again after Phase 1.*

| Principle | Check | Result |
|---|---|---|
| I. Precision | The feature does not change geometry or units. The canvas camera stays the same. | Pass |
| II. Spec before code | The spec is approved (revision 8). The plan is approved. | Pass |
| III. Layers | All new code is in `ui-egui` (L5). No new crate. The L4 `engine` crate is not necessary yet (research R-1). | Pass |
| IV. Never crash | Unknown or damaged preferences give the defaults. Index access uses `get`. No `unwrap`. | Pass |
| V. Tested logic, lean code | Each pure function has a unit test. No speculative behaviour for tools that do not exist (research R-8). | Pass |
| VI. Clean-room | Labels use simple words (R9). Icons are Unicode placeholders, not brand material. No commercial layout copy. | Pass |
| Licence files | `Cargo.lock` changes. Run `scripts/third-party-licenses.sh`, then `--check`. `LICENSE-BRAND` stays a placeholder: no logo or icon set comes in. | Pass, with one task |
| Colours from `theme.rs` | New tokens for card fill, shadow, gap, radius and the contextual mark (research R-5). | Pass |
| Text standard (ASD-STE100) | All artefacts, UI labels and tooltips use STE. | Pass |

**Re-check after Phase 1**: Pass. The design adds no layer, no crate and no exception. Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/002-ribbon-structure/
├── spec.md               # approved, revision 8
├── plan.md               # this file
├── research.md           # decisions R-1 to R-10
├── data-model.md         # catalogue, ribbon state, preferences, layout
├── quickstart.md         # automatic and manual checks
├── contracts/
│   ├── command-catalogue.md   # the catalogue table (copy of catalogue.rs)
│   └── ui-layout.md           # cards, ribbon interaction, size modes
├── checklists/requirements.md
└── tasks.md              # next step: /speckit.tasks
```

### Source Code (repository root)

```text
Cargo.toml                     # eframe: add feature "persistence"; add serde to workspace deps
Cargo.lock                     # changes → THIRD-PARTY-LICENSES.txt (script)
crates/ui-egui/
├── Cargo.toml                 # add serde (derive)
└── src/
    ├── catalogue.rs           # NEW: Workspace, RibbonTab, Category, Command, CATALOGUE + rule tests
    ├── ribbon.rs              # REWRITE: RibbonState, RibbonPrefs, pins, fit_categories, ribbon card UI
    ├── search.rs              # NEW: search() rank + tests, search field and result card
    ├── cards.rs               # NEW: card_layout() + tests, card_frame(), side card header with grip
    ├── lib.rs                 # floating layout, Escape, shortcuts, App::save, context menu hook
    ├── canvas.rs              # tool: Option<&str>; placeholder hint; right-click menu
    ├── properties.rs          # slot for the content of the active Analyse tool
    ├── layers.rs              # side card header (title + grip)
    ├── page_strip.rs          # no logic change; shows in its card
    └── theme.rs               # tokens: card, card_shadow, card_gap, card_radius, contextual
apps/sketchcraft/src/main.rs   # pass the eframe storage to SketchApp::new
docs/architecture.md           # new layout diagram; "group" → "category" (research R-10)
```

**Structure Decision**: Keep the existing workspace. All changes are in `crates/ui-egui`, the app entry point and the documents. No new crate.

## Implementation order (input for /speckit.tasks)

1. **Foundation**: theme tokens; `catalogue.rs` with the full catalogue and the rule tests; the `persistence` feature and the licence script.
2. **US1 (Sketch tab) + US4 (workspaces)**: `RibbonState`, the workspace card, tabs, categories, promoted commands, category menus, pins, tooltips, `fit_categories`.
3. **US5 (floating layout)**: `cards.rs`, the canvas as the full background, the five cards, the side card headers. Check Q-5 (pointer input in gaps).
4. **US2 (selection)**: `tool: Option`, Escape, the canvas hint, the context menu.
5. **US3 (Analyse)**: the Analyse tab and the properties panel slot (research R-8).
6. **US7 (search)** and **US8 (contextual tab state)**.
7. **Polish**: `docs/architecture.md`, screenshots, quality gates.

US6 (rules for contributors) has no code. The spec rules, the catalogue contract and the catalogue test deliver it.

## Scope boundaries (decisions for approval)

1. **No real tool in this feature.** The click-dummy commands stay placeholder tools. All other commands show "Coming later" (research R-9). The canvas shows "<label>: placeholder tool" for the active tool. The tool prompt and the input filter of FR-015 come with the first tool spec that needs a selection.
2. **US3 is partly testable.** The Analyse tab, its categories and the properties panel slot exist (FR-016). No Analyse tool can start. Thus FR-017 (findings on the canvas and in the list), FR-018 (the effect on findings) and the US3 acceptance scenarios 2 to 4 wait for the first Analyse tool spec (research R-8).
3. **US8 is testable only with a unit test.** Text edit does not exist. The state logic for a contextual tab is complete and tested. The text tool spec starts the context.
4. **The old Export tab is removed** from the Sketching workspace. Its commands go to the Exporting workspace as "Coming later" commands.
5. **The `Select` button is removed.** "No active tool" is the selection state.
6. **No disabled state yet.** No placeholder command operates on the document. Thus no command can be disabled, and the edge case "an action cannot operate on the current state" has no example. The first real action adds `Status::Disabled(reason)` and its tooltip (FR-008).
7. **Tree groups, hide and deactivate are deferred to the layers panel spec.** This feature delivers FR-036 and FR-038 (no tree command and no "Group" label in the ribbon, checked by the catalogue test). FR-037 (make a tree group) and FR-039 (hide and deactivate) need changes to the document model. The layers panel spec does them.
8. **The locked or hidden layer edge case is deferred.** No tool draws yet. The first drawing tool spec adds the message and the offer to unlock or show the layer.

## Complexity Tracking

No violation. The table is empty.
