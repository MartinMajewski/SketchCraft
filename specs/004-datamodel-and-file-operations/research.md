# Research: Data model and file operations (prior art)

**Feature**: [spec.md](spec.md) | **Date**: 2026-12-13

This file records how other applications keep sketches, constraints, reference geometry and file versions. It is a concept study. It does not copy code, text or file-format internals (constitution, principle VI). For FreeCAD (LGPL), only the public user documentation was read, not the source code. SolidCraft is MIT OR Apache-2.0. If code from SolidCraft is used later, `ATTRIBUTION.md` gets a row.

The plan phase adds its technical decisions below the prior art.

## 1. Sketch structure

| Application | Container of a sketch | Geometry | Identity |
|---|---|---|---|
| SolidCraft | One sketch is one feature in the design timeline. | Points, curves and constraints are three separate lists. A curve refers to its points by id. Point 0 is always the fixed sketch origin. | Each point, curve, constraint and link has a string id. |
| Fusion | A sketch belongs to a component and lies on a plane or a face. | Sketch points, sketch curves, constraints and dimensions. Curves share sketch points. | Internal ids. The user sees names only for sketches. |
| FreeCAD | A sketch is a document object on a plane. | One list of geometry, one list of constraints, one list of external geometry. | A constraint refers to geometry by its index and to a vertex by a position code (start, end, centre). The two axes and the external geometry have negative indices. |
| AutoCAD | No sketch object. Constraints attach directly to drawing objects in model space. | Lines, arcs, circles and polylines on layers. | Object handles. |

**Result for SketchCraft:**
- Shared points with stable ids are the common pattern (SolidCraft, Fusion). Index-based references (FreeCAD) break when an element is deleted, and the application must renumber all constraints.
- SketchCraft is the only one of the four that maps sketches to layers. AutoCAD has layers but no sketch. The user's model (one sketch for each layer) joins the two ideas.

## 2. Constraints

- All four applications use two families: geometric constraints (coincident, parallel, tangent, …) and dimensional constraints (distance, radius, angle).
- SolidCraft, Fusion and FreeCAD keep constraints inside one sketch. A constraint never binds two sketches directly. A sketch gets geometry from outside only as reference geometry (section 3).
- AutoCAD lets a constraint bind the insertion point of an external reference (xref), but not the objects inside the xref.
- SolidCraft and FreeCAD know "driven" (reference) dimensions. A driven dimension measures and does not constrain. Not in scope for SketchCraft version 1.

**Result for SketchCraft:** a constraint binds only points and elements of its own sketch, plus projected geometry in this sketch. This agrees with the user's decision.

## 3. Projected (reference) geometry

| Application | Name | Behaviour |
|---|---|---|
| SolidCraft | Link (`project`, `include`, `intersect`) | The sketch keeps the link (what it refers to) and the last geometry that the link gave. When the model changes, the document resolves the link again and replaces the geometry. Linked points are fixed for the solver. Linked circles keep their radius. Linked geometry can take constraints and dimensions like other curves. |
| Fusion | Project | Projected geometry shows in a special colour, cannot be edited, and follows the source. The user can "break the link". The geometry then becomes normal, editable sketch geometry. If the source goes away, the projection is lost and shows as an error. |
| FreeCAD | External geometry | Projected edges and vertices from outside the sketch show in a special colour. They stay linked to the source. They only help to constrain the sketch and are hidden outside the sketch. |
| AutoCAD | Xref | A full drawing as a read-only reference. It updates when the source file changes. |

**Result for SketchCraft:**
- Store the projection as a link (source sketch, source element) plus a copy of the last geometry. A file can then always be drawn, also if the source is not available.
- The solver treats projected geometry as fixed.
- Projected geometry has its own colour (a new `theme.rs` token when a spec adds the display).
- A projection cycle (layer A projects from B and B projects from A) must be refused. Otherwise an update never ends.
- If the source element is deleted, keep the last geometry and mark the projection as lost (Fusion and SolidCraft both keep the geometry visible).
- "Break link" is a useful later command. It is not in version 1.

## 4. File format versions and migration

| Application | Version tag | Older files | Newer files |
|---|---|---|---|
| SolidCraft | `"format": "<prefix>N"` at the top of a JSON file. | Opened. A chain of steps (N → N+1 → … → current) rewrites the JSON before typed reading. Each step is a small function on the JSON value. | Opened with a warning. Unknown parts are kept and written back on save. |
| AutoCAD | A DWG version code at the start of the file. | Opened. | Not opened. The user must save to an older format, and new data is lost. |
| FreeCAD | A program version in the document file. | Opened. | Often opened, with no guarantee. |

**Result for SketchCraft:**
- An integer format version at the top of the file, separate from the application version.
- A chain of migration steps, one for each version change. Each step changes the raw file data before typed reading, as in SolidCraft. Then the typed model only knows the current version.
- A file with a newer version is refused with a clear message (user decision). This is the AutoCAD rule. SketchCraft does not take the SolidCraft "newer file" tolerance.
- Each migration step gets a test with a sample file of the old version.

## Sources

- [Fusion: break link and association to projected geometry](https://help.autodesk.com/cloudhelp/ENU/Fusion-Sketch/files/GUID-AFD7EB76-7F33-4215-909D-E7418EB36E82.htm)
- [Inventor: break links from referenced sketches](https://help.autodesk.com/cloudhelp/2019/ENU/Inventor-Help/files/GUID-2CC87B13-2ED1-4052-AC8A-9B719907AA5B.htm)
- [FreeCAD wiki: Sketcher External](https://wiki.freecad.org/Sketcher_External)
- [FreeCAD wiki: Sketcher scripting](https://wiki.freecad.org/Sketcher_scripting)
- [FreeCAD wiki: Sketcher reference](https://wiki.freecad.org/Sketcher_reference)
- [AutoCAD LT: limited parametric drawing functionality](https://help.autodesk.com/cloudhelp/2015/ENU/AutoCAD-LT/files/GUID-A950070D-4AEB-4F0E-B1D9-0AD53E10048C.htm)
- [AutoCAD LT: working with drawings in earlier versions](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-LT/files/GUID-EF31EA35-11FA-45C0-9A10-0549E1B11135.htm)
- [AutoCAD version history](https://www.wikipedia.org/wiki/AutoCAD_version_history)
- SolidCraft source (MIT OR Apache-2.0): `crates/sketch/src/model.rs`, `crates/sketch/src/link.rs`, `crates/format/src/lib.rs`.
