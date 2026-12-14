# Research for original scene tree SVG icons

## Local SolidCraft implementation

The local SolidCraft checkout at commit `3e8251a58b` separates SVG masters, display roles and texture reuse. Its `crates/look/src/icons.rs` installs compiled icon data. Its `crates/ui-egui/src/icons.rs` exposes the UI paint functions and tests theme-dependent textures.

Use the separation between master, display colour and texture. Eight monochrome images need only an embedded source table and a small UI cache. The SolidCraft palette compiler and global icon registry serve a larger set.

SolidCraft licenses its UI code under MIT OR Apache-2.0. Its LICENSE-BRAND covers the SVG masters identified in its attribution table. Draw each SketchCraft master from the shape descriptions in the contract. Keep SolidCraft paths, silhouettes, coordinate data and assets out of the implementation.

## Renderer and feasibility check

The workspace already resolves tiny-skia. It needs an SVG parser and renderer for these masters. The local Cargo registry contains resvg and usvg 0.50.0. The resvg package declares MIT OR Apache-2.0 and requires Rust 1.85 or later.

A temporary Cargo project built offline with egui 0.37.0 and resvg 0.50.0. It disabled the resvg default features. It parsed a synthetic rectangle with the re-exported usvg parser and rendered it to a tiny-skia pixmap. It checked the occupied area at 16 and 32 pixels. Both sizes passed. The probe uploaded premultiplied RGBA pixels and placed the texture and rich text in one selectable label. It used no feature artwork.

Use transparent masters with opaque white ink as an alpha mask. At paint time, tint the image with the row foreground from the theme. This permits texture reuse across selection and theme states. Use a 16-point square and rasterize to the nearest positive physical pixel size. A fixed bitmap loses detail when the display scale increases. A font symbol cannot supply the specified original artwork.

## Licence records

LICENSE-BRAND and NOTICE already identify the holder, asset directory, permissions and contact. The holder is SketchCraft contributors. Each asset uses LicenseRef-SketchCraft-Brand. List the eight actual paths in ATTRIBUTION.md when implementation adds them. Record the SolidCraft architecture idea with its source revision and the relevant UI code path. Keep the original SVG credit separate from that idea.

Check dependency licences after Cargo resolves the workspace lockfile. Regenerate the third-party list with the repository script and run its check. The probe covered the local desktop build. Windows and Linux desktop appearance still need evidence if claimed.
