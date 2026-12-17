# Verification: Geometry Control Points

Date: 2026-12-17. Branch: `012-geometry-control-points`.

## Gates (T018)

| Command | Result |
|---|---|
| `cargo fmt --all` | No change |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass, no warnings |
| `cargo test --workspace` | Pass, 206 tests, 0 failed |

## Test count

| Crate | Tests |
|---|---|
| `sketchcraft-geom` | 3 |
| `sketchcraft-sketch` | 23 |
| `sketchcraft-doc` | 39 |
| `sketchcraft-io` | 15 |
| `sketchcraft-ui-egui` | 126 |
| Total | 206 |

The baseline at commit `f03d800` was 179 tests. The feature adds 27 tests.

`Cargo.lock` did not change. `FORMAT_VERSION` stays 1.

## Not done yet

- T019: the desktop walkthrough and the screenshots.
- T020: the status line of `spec.md` after the merge into `main`.
