# Tasks: UI click-dummy

**Input**: [spec.md](spec.md), [plan.md](plan.md)

## Phase 1: Setup
- [x] T001 Cargo workspace, lints, `clippy.toml`, `.gitignore`
- [x] T002 Spec Kit init (`.specify/`, `.agents/commands/`), constitution, `AGENTS.md`

## Phase 2: Foundational
- [x] T003 [P] `crates/geom`: Point, Rect, Unit + tests
- [x] T004 [P] `crates/sketch`: Entity, Constraint, polyline/bounds/distance + tests
- [x] T005 `crates/doc`: document tree, pick, extent, sample projects + tests
- [x] T006 `crates/ui-egui/src/theme.rs`: tokens and visuals

## Phase 3: User Story 1 - Navigate the workspace (P1) 🎯 MVP
- [x] T007 [US1] Project tabs with new/close in `lib.rs`
- [x] T008 [US1] Panel layout in `SketchApp::ui`

## Phase 4: User Story 2 - Inspect a sketch (P1)
- [x] T009 [US2] Canvas camera, sheet, grid, entities, hover/select, dimension label (`canvas.rs`)
- [x] T010 [P] [US2] Layers tree with visibility/lock (`layers.rs`)
- [x] T011 [P] [US2] Properties panel (`properties.rs`)

## Phase 5: User Story 3 - Page strip and ribbon (P2)
- [x] T012 [P] [US3] Ribbon categories/groups/tools (`ribbon.rs`)
- [x] T013 [P] [US3] Page strip: pages, zoom, grid, snap, coordinates (`page_strip.rs`)

## Phase N: Polish
- [x] T014 fmt, clippy `-D warnings`, tests, screenshot check
