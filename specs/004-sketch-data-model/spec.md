# Feature Specification: Sketch data model

**Feature Branch**: `feature/datamodel` (user decision; the constitution recommends `NNN-short-name`)

**Created**: 2026-12-13

**Status**: Draft (revision 2)

**Input**: User description: "Implement the first version of the data model that will be used to represent the sketches drawn." Revision 2: "Hold one Sketch per Layer and one Layer-graph per page, and multiple pages per project. Constraint only within one sketch but project points and lines onto other sketches on demand. […] this feature includes opening, saving and closing a project […]. Moreover, a model versioning system is needed […]. Backward compatibility is a requirement. Forward compatibility is not supported."

## Context

The click-dummy (spec 001) stores each element with its own copy of its points. Two lines that meet at a corner have two separate corner points. A constraint is only a label on one element. It does not tell which elements it binds. The application cannot save a project.

This feature replaces the click-dummy model with the first real data model, and adds the project file. A project holds pages. Each page holds a layer graph. Each layer holds one sketch. A sketch holds points, elements and constraints. A sketch can show geometry of a different sketch as projected geometry. The project file holds a format version. The application opens older versions and refuses newer versions.

`research.md` compares this model with SolidCraft, Fusion, FreeCAD and AutoCAD.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connected geometry in a sketch (Priority: P1)

The user draws a closed outline of lines and arcs in the sketch of one layer. The elements that meet at a corner share one corner point. If the corner point moves, the ends of all elements at this corner move with it.

**Why this priority**: Closed outlines are the base of laser-cut parts. Separate corner points open the outline after the first change, and the cut path breaks.

**Independent Test**: Load the sample mounting plate. Move the corner point between the bottom edge and the right edge by a known distance. Make sure that both edges now end at the new position, and that the outline stays closed.

**Acceptance Scenarios**:

1. **Given** the sample mounting plate, **When** the corner point of two edges moves by 10 mm, **Then** both edges end at the new position.
2. **Given** a line and an arc share an end point, **When** the user asks which elements use this point, **Then** the answer is the line and the arc.
3. **Given** a closed outline, **When** the user deletes one edge, **Then** the corner points that other elements use stay, and the corner points that no element uses go away.

---

### User Story 2 - Constraints bind elements of one sketch (Priority: P1)

Each constraint refers to the points and elements of its sketch that it binds, and it holds its value. The properties panel shows each constraint of the selected element with the names of the other bound elements.

**Why this priority**: The constraint solver needs to know what each constraint binds. Without this, the product cannot be constraint-driven (constitution, principle I).

**Independent Test**: Load the sample. Select the right edge. Make sure that the Perpendicular constraint names the bottom edge. Delete the bottom edge. Make sure that the Perpendicular constraint is gone, and that all other constraints stay.

**Acceptance Scenarios**:

1. **Given** a Distance constraint between two points, **When** the user reads the constraint, **Then** it gives the two points and the value in millimetres.
2. **Given** an element with three constraints, **When** the user deletes the element, **Then** the three constraints go away, and no other constraint changes.
3. **Given** two elements in the sketches of two different layers, **When** the user adds a Parallel constraint between them, **Then** the operation fails, because a constraint binds only one sketch.
4. **Given** a constraint, **When** the layers or the elements change their sequence, **Then** the constraint still binds the same elements.

---

### User Story 3 - Projected geometry (Priority: P1)

The user projects points and lines of the sketch of layer A into the sketch of layer B. In sketch B, the projected geometry shows as a reference. The user cannot edit it, but can bind constraints to it. If the source geometry in sketch A changes, the projection in sketch B changes with it.

**Why this priority**: Layers must align to each other (for example, an engraving layer on a cut outline). Without projection, the user must copy geometry, and copies do not follow changes.

**Independent Test**: Project the left edge of the outline layer into the holes layer. Add a Distance constraint between Hole A and the projected edge. Move the left edge in the outline layer. Make sure that the projected edge in the holes layer is at the new position, and that the Distance constraint still binds it.

**Acceptance Scenarios**:

1. **Given** a line in sketch A, **When** the user projects it into sketch B, **Then** sketch B shows a projected line at the same position, and sketch A does not change.
2. **Given** a projected line in sketch B, **When** the user tries to move or delete one of its points in sketch B, **Then** the operation fails.
3. **Given** a projected line in sketch B, **When** the user adds a constraint between it and an element of sketch B, **Then** the sketch accepts the constraint, and the projected line counts as fixed.
4. **Given** a projected line, **When** its source line in sketch A moves, **Then** the projected line moves to the same position.
5. **Given** a projected line, **When** its source line in sketch A is deleted, **Then** the projected line keeps its last position and shows as lost. Its constraints stay.
6. **Given** sketch B projects from sketch A, **When** the user tries to project from sketch B into sketch A, **Then** the operation fails, because the projections would make a cycle.
7. **Given** a projected line, **When** the user removes the projection, **Then** the projected line and its constraints go away, and sketch A does not change.

---

### User Story 4 - Save, open and close a project (Priority: P1)

The user saves a project to a file, closes it, and opens the file again. The pages, layers, sketches, constraints and projections are the same as before.

**Why this priority**: Without a file, all work is lost when the application stops.

**Independent Test**: Save the sample project. Close it. Open the file. Make sure that the opened project is equal to the saved project.

**Acceptance Scenarios**:

1. **Given** a project with no file, **When** the user selects Save, **Then** the application asks for a file name and location, and writes the file.
2. **Given** a project with a file, **When** the user selects Save, **Then** the application writes the file at the same location with no question.
3. **Given** a saved file, **When** the user selects Open and selects the file, **Then** the project opens in a new tab, and it is equal to the saved project.
4. **Given** a project with changes that are not saved, **When** the user closes the project or quits the application, **Then** the application asks to save, to discard or to cancel.
5. **Given** a damaged file or a file that is not a SketchCraft project, **When** the user opens it, **Then** the application shows the reason, and no open project changes.
6. **Given** the file is already open in a tab, **When** the user opens it again, **Then** the application shows the open tab and does not open a second copy.

---

### User Story 5 - Older and newer file versions (Priority: P2)

The application opens files of all older format versions. It migrates them to the current format version. The next save writes the current format version. The application refuses a file of a newer format version.

**Why this priority**: Users must not lose old projects when they update the application. A newer file opened in an older application could lose data, so the application must refuse it.

**Independent Test**: Open a sample file of each older format version that the test set contains. Make sure that each opens, and that a save writes the current version. Then change the version of a file to the current version + 1 and open it. Make sure that the application refuses it with a clear message.

**Acceptance Scenarios**:

1. **Given** a file of an older format version, **When** the user opens it, **Then** the project opens, and the application tells the user that the next save writes the current format version.
2. **Given** a migrated project, **When** the user saves it, **Then** the file holds the current format version.
3. **Given** a file of a newer format version, **When** the user opens it, **Then** the application refuses it. The message gives the file version, the highest version that this application can open, and tells the user to update SketchCraft.
4. **Given** a file of the current format version, **When** the user opens it, **Then** no migration occurs.

---

### Edge Cases

- If a layer is deleted, its sketch, the projections from its sketch into other sketches and all constraints that bind them go away. Projected geometry in other sketches that came from this layer shows as lost.
- If a layer is hidden or locked, its sketch stays. Its geometry still updates the projections in other sketches.
- If two constraints conflict (for example, Horizontal and Vertical on the same line), the sketch accepts both. The solver specification detects conflicts.
- If a value is not a finite number, the operation fails.
- If a line has two equal end points, the sketch accepts it. Drawing tools and the solver decide what to do with it.
- If the save fails (for example, the disk is full), the old file stays as it was, and the project stays marked as not saved.
- If the user opens a file of an older format version and saves it, older SketchCraft versions that only know that older format cannot open the file again.
- If a migration step fails, the file does not open. The application shows the format version and the reason. The file on the disk does not change.

## Requirements *(mandatory)*

### Functional Requirements

**Structure**

- **FR-001**: A project MUST hold one or more pages.
- **FR-002**: Each page MUST hold one layer graph. The layer graph holds the layers of the page in a tree (layers and layer groups, in sequence). The projections between the sketches of the page are its directed links. [NEEDS CLARIFICATION: is "layer graph" this tree plus the projection links, or something different?]
- **FR-003**: Each layer MUST hold exactly one sketch.
- **FR-004**: Each page, layer, point, element, constraint and projection MUST have an identity that does not change for its full life, also through save and open. Delete, reorder and layer changes MUST NOT change the identity of other parts.

**Sketch**

- **FR-005**: A sketch MUST support these elements: point, line, circle, arc and regular polygon. A regular polygon is one element (centre, radius, number of sides, rotation), as today.
- **FR-006**: A line MUST refer to its two end points. An arc MUST refer to its centre point and its two end points. A circle and a regular polygon MUST refer to their centre point. Two or more elements of one sketch MAY refer to the same point.
- **FR-007**: Each element MUST keep its name, its style, its construction state, its visible state and its locked state, as today.
- **FR-008**: A point that only exists as part of other elements MUST go away when no element and no constraint refers to it.
- **FR-009**: All lengths MUST be stored in millimetres, y up, with no rounding. All angles MUST be stored in degrees.

**Constraints**

- **FR-010**: A constraint MUST refer only to points and elements of its own sketch, which includes the projected geometry in this sketch.
- **FR-011**: A constraint with a value (Distance, Radius, Angle) MUST hold this value in millimetres or in degrees.
- **FR-012**: Each constraint kind MUST accept only these references:

  | Constraint | References |
  |---|---|
  | Fixed | 1 point or 1 element |
  | Coincident | 2 points, or 1 point and 1 line, circle or arc |
  | Horizontal, Vertical | 1 line, or 2 points |
  | Parallel, Perpendicular, Angle | 2 lines |
  | Tangent | 1 line and 1 circle or arc, or 2 circles or arcs |
  | Equal | 2 lines (length), or 2 circles or arcs (radius) |
  | Symmetric | 2 points and 1 line (the axis) |
  | Distance | 2 points, or 1 point and 1 line |
  | Radius | 1 circle or arc |

- **FR-013**: The sketch MUST reject these changes: a reference to a point or an element that is not in the sketch, references that do not agree with FR-012, a radius of 0 mm or less, a Distance value less than 0 mm, a polygon with less than 3 sides, and a value that is not a finite number.
- **FR-014**: A rejected change MUST leave the project the same as before, and MUST give the reason.
- **FR-015**: If an element is deleted, all constraints that refer to it, or to a point that goes away with it, MUST go away too.
- **FR-016**: The user MUST be able to ask for all elements and all constraints that refer to a given point or element.

**Projected geometry**

- **FR-017**: The user MUST be able to project points and lines of one sketch into a different sketch of the same page. [NEEDS CLARIFICATION: same page only, or also from sketches on other pages of the project?]
- **FR-018**: A projection MUST remember its source sketch and its source point or line, and MUST hold a copy of the last source geometry.
- **FR-019**: Projected geometry MUST NOT be edited, moved or deleted on its own in the target sketch. Only removal of the full projection removes it.
- **FR-020**: Projected geometry MUST count as fixed for the constraints of the target sketch.
- **FR-021**: When the source geometry changes, all projections of it MUST update before the next display of the project.
- **FR-022**: If the source geometry goes away, the projection MUST keep its last geometry and MUST show as lost. Its constraints MUST stay.
- **FR-023**: The application MUST refuse a projection that makes a cycle between sketches.
- **FR-024**: A sketch MUST NOT project from itself.

**Project file**

- **FR-025**: The Project menu MUST enable Open (`Cmd/Ctrl+O`) and MUST add Save (`Cmd/Ctrl+S`) and Save As (`Cmd/Ctrl+Shift+S`). This changes spec 003 (FR-004, FR-007) and its menu contract.
- **FR-026**: The project file MUST hold the full project: pages, layer graphs, layers, sketches, points, elements, styles, constraints, projections and the display unit.
- **FR-027**: Save then open MUST give a project that is equal to the saved project.
- **FR-028**: A save MUST NOT damage the old file if the save fails.
- **FR-029**: The application MUST mark a project with changes that are not saved. Close Project and Quit MUST ask to save, to discard or to cancel when a project has such changes. This changes spec 003 (Assumptions).
- **FR-030**: The application MUST treat each file as hostile input. A damaged or wrong file MUST NOT stop the application and MUST NOT change an open project.

**Format version and migration**

- **FR-031**: The project file MUST hold one format version number. The format version is independent of the application version.
- **FR-032**: The application MUST know its current format version and MUST hold one migration step for each change from one format version to the next.
- **FR-033**: When the application opens a file of an older format version, it MUST apply all migration steps in sequence, from the file version to the current format version.
- **FR-034**: A save MUST always write the current format version.
- **FR-035**: The application MUST refuse a file with a format version that is higher than its current format version. The message MUST give both version numbers.
- **FR-036**: Before the first save over a file of an older format version, the application MUST keep a copy of the old file next to it. [NEEDS CLARIFICATION: keep a copy, or only warn the user and then write over the file?]
- **FR-037**: Each migration step MUST have a test with a sample file of its older format version. The sample files MUST stay in the repository for all later versions.
- **FR-038**: The first format version of this feature is version 1. The click-dummy had no file, so no older version exists yet.

**Current user interface**

- **FR-039**: The sample projects MUST use the new model: one sketch for each layer, the mounting plate outline closed with shared corner points, and each sample constraint bound to the correct elements.
- **FR-040**: The canvas, the layers panel and the properties panel MUST show the same content as before. The properties panel MUST also name the other elements that each constraint binds. Projected geometry MUST show in its own colour.
- **FR-041**: Picking and the page extent MUST give the same results as before. Projected geometry MUST NOT be selectable as an element of the target layer.

### Key Entities

- **Project**: The full document. It holds pages and the display unit. It is the content of one project file.
- **Page**: One sheet with its size. It holds one layer graph.
- **Layer graph**: The layers of one page in a tree, and the projection links between their sketches.
- **Layer**: A named part of a page with visible and locked states. It holds exactly one sketch.
- **Sketch**: Points, elements, constraints and projected geometry of one layer.
- **Point**: A position in millimetres. Elements and constraints of the same sketch refer to it.
- **Element**: A drawn part of a sketch: point, line, circle, arc or regular polygon. It has a name, a style and states (construction, visible, locked).
- **Constraint**: A rule between points and elements of one sketch, with an optional value.
- **Projection**: Read-only geometry in a target sketch that copies a point or a line of a source sketch, and follows it.
- **Format version**: A number in the project file that tells which migration steps the file needs.
- **Migration step**: A change of a file from one format version to the next version.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Both sample pages look the same before and after this feature, at the same zoom.
- **SC-002**: After any sequence of 1 000 random add, delete, move and project operations, 100% of the constraints and projections refer to points and elements that are in the project, or show as lost.
- **SC-003**: 100% of the rejected operations leave the project equal to its state before the operation.
- **SC-004**: Save then open gives an equal project for 100% of the test projects, the samples included.
- **SC-005**: A project with 10 000 elements saves and opens in less than 1 second.
- **SC-006**: 100% of the sample files of older format versions open, and save as the current format version.
- **SC-007**: 100% of the files with a newer format version are refused, and no open project changes.
- **SC-008**: When a source line moves, its projections show the new position in the same frame.

## Assumptions

- The constraint solver is a later specification. In this feature, a constraint does not move geometry. A move of a point does not obey or check the constraints.
- Undo and redo come with the command engine (layer L4) in a later specification.
- New drawing tools and a ribbon command for projection are later specifications. A later spec places this command with the rules of spec 002. This feature gives the model operation, and the tests use it.
- Open Recent keeps "No recent projects" (spec 003, FR-005). A later specification fills the recent list.
- Only points and lines can be projected in this version, as the user asked. Circles and arcs come later.
- "Break link" (projected geometry becomes normal geometry) is not in this version.
- Ellipses, splines, text and images are not in this version.
- The file is one file on the local disk. No cloud storage, no shared editing.
- Over-constraint and conflict detection belong to the solver specification.
