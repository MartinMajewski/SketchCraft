# SketchCraft

Precise, constraint-driven 2D vector sketching in Rust. Technical drawings and precise artwork with real measurements and constraints, exported as SVG/DXF/DWG for laser cutters and other tools.

Status: **click-dummy** (spec `001-ui-click-dummy`). Layout, layers, selection, properties and the canvas work on placeholder data; drawing tools, the solver and export are not implemented yet.

```sh
cargo run -p sketchcraft
cargo test --workspace
```

- Architecture: [docs/architecture.md](docs/architecture.md)
- How features are built (Spec Kit): [AGENTS.md](AGENTS.md), [constitution](.specify/memory/constitution.md)
- Credits: [ATTRIBUTION.md](ATTRIBUTION.md)

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your option, as SolidCraft is.
