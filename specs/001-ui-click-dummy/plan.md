# Implementation Plan: UI click-dummy

**Branch**: `001-ui-click-dummy` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

## Summary
Bootstrap the layered workspace and an egui front end that renders the five-region layout on real (but sample) document types, so later features replace placeholders instead of rewriting the UI.

## Technical Context
**Language/Version**: Rust 1.95+, edition 2024
**Primary Dependencies**: egui 0.37, eframe 0.37 (glow renderer)
**Storage**: none (in-memory sample projects)
**Testing**: `cargo test` unit tests in `geom`, `sketch`, `doc`
**Target Platform**: macOS / Windows / Linux desktop
**Performance Goals**: 60 fps for sample pages; grid lines skipped when denser than 4 pt
**Constraints**: no UI toolkit below L5; no unwrap/panic

## Constitution Check
- I Precision: model in f64 mm, picking converts a 6 pt tolerance to mm ✅
- II Spec first: this spec, written alongside the bootstrap ✅
- III Layers: geom → sketch → doc → ui-egui → app ✅
- IV Never crash: clippy lints deny unwrap/expect/panic ✅
- V Tested logic: units, segment distance, bounds, picking, extents ✅
- VI Clean-room: own code; SolidCraft ideas attributed ✅

## Project Structure
```text
crates/geom/src/lib.rs        Point, Rect, Unit
crates/sketch/src/lib.rs      Entity, Constraint
crates/doc/src/lib.rs         Project, Page, Layer, Item, Project::sample
crates/ui-egui/src/           lib.rs (app + tabs), theme.rs, ribbon.rs, layers.rs,
                              properties.rs, canvas.rs, page_strip.rs
apps/sketchcraft/src/main.rs
```

## Complexity Tracking
None.
