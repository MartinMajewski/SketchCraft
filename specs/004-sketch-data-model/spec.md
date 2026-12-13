# Feature Specification: Sketch data model

**Feature Branch**: `feature/datamodel` (user decision; the constitution recommends `NNN-short-name`)

**Created**: 2026-12-13

**Status**: Draft

**Input**: User description: "Implement the first version of the data model that will be used to represent the sketches drawn."

## Context

The click-dummy (spec 001) stores each element with its own copy of its points. Two lines that meet at a corner have two separate corner points. A constraint is only a label on one element. It does not tell which elements it binds. Thus the constraint solver, the drawing tools and the export cannot use the current model.

This feature replaces the click-dummy model with the first real sketch data model. Elements share their points, and each constraint refers to the elements that it binds. The visible user interface does not change in this feature.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connected geometry (Priority: P1)

The user draws a closed outline of lines and arcs. The elements that meet at a corner share one corner point. If the corner point moves, the ends of all elements at this corner move with it.

**Why this priority**: Closed outlines are the base of laser-cut parts. Separate corner points open the outline after the first change, and the cut path breaks.

**Independent Test**: Load the sample mounting plate. Move the corner point between the bottom edge and the right edge by a known distance. Make sure that both edges now end at the new position, and that the outline stays closed.

**Acceptance Scenarios**:

1. **Given** the sample mounting plate, **When** the corner point of two edges moves by 10 mm, **Then** both edges end at the new position.
2. **Given** a line and an arc share an end point, **When** the user asks which elements use this point, **Then** the answer is the line and the arc.
3. **Given** a closed outline, **When** the user deletes one edge, **Then** the corner points that other elements use stay, and the corner points that no element uses go away.

---

### User Story 2 - Constraints bind elements (Priority: P1)

Each constraint refers to the elements and points that it binds, and it holds its value. The properties panel shows each constraint of the selected element with the names of the other bound elements.

**Why this priority**: The constraint solver needs to know what each constraint binds. Without this, the product cannot be constraint-driven (constitution, principle I).

**Independent Test**: Load the sample. Select the right edge. Make sure that the Perpendicular constraint names the bottom edge. Delete the bottom edge. Make sure that the Perpendicular constraint is gone, and that all other constraints stay.

**Acceptance Scenarios**:

1. **Given** a Distance constraint between two points, **When** the user reads the constraint, **Then** it gives the two points and the value in millimetres.
2. **Given** an element with three constraints, **When** the user deletes the element, **Then** the three constraints go away, and no other constraint changes.
3. **Given** two elements on different layers of the same page, **When** the user adds a Parallel constraint between them, **Then** the sketch accepts it.
4. **Given** a constraint, **When** the layers or the elements change their sequence, **Then** the constraint still binds the same elements.

---

### User Story 3 - The model stays valid (Priority: P2)

An operation that would make the sketch invalid fails with a clear reason. The sketch then stays the same as before the operation.

**Why this priority**: File input and user input are hostile (constitution, principle IV). Later features (solver, file open, undo) rely on a valid sketch.

**Independent Test**: Try to add each invalid change from FR-009. Make sure that each one fails with a reason, and that the sketch is equal to the sketch before the attempt.

**Acceptance Scenarios**:

1. **Given** a sketch, **When** the user adds a constraint that refers to an element that is not in the sketch, **Then** the operation fails, and the sketch does not change.
2. **Given** a circle, **When** the user sets a radius of 0 mm or less, **Then** the operation fails, and the circle keeps its radius.
3. **Given** two lines, **When** the user adds a Radius constraint to them, **Then** the operation fails, because a Radius constraint accepts only a circle or an arc.

---

### Edge Cases

- If a layer is deleted, its elements and all constraints that bind them go away. Points that elements on other layers use stay.
- If a layer is hidden or locked, its elements and constraints stay in the sketch. The solver (later) still uses them.
- If two constraints conflict (for example, Horizontal and Vertical on the same line), the sketch accepts both. The solver specification detects conflicts.
- If a value is not a finite number, the operation fails.
- If a line has two equal end points, the sketch accepts it. Drawing tools and the solver decide what to do with it.
- If an element moves to a different layer, its constraints stay.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each page MUST hold one sketch. The sketch holds the points, the elements and the constraints of all layers of the page. [NEEDS CLARIFICATION: one sketch for each page, or one sketch for each layer?]
- **FR-002**: Each point, element and constraint MUST have an identity that does not change for its full life. Delete, reorder and layer changes MUST NOT change the identity of other parts.
- **FR-003**: The sketch MUST support these elements: point, line, circle, arc and regular polygon. [NEEDS CLARIFICATION: is a regular polygon one element, or a set of lines with shared corner points?]
- **FR-004**: A line MUST refer to its two end points. An arc MUST refer to its centre point and its two end points. A circle MUST refer to its centre point. Two or more elements MAY refer to the same point.
- **FR-005**: Each element MUST belong to exactly one layer. It MUST keep its name, its style, its construction state, its visible state and its locked state, as today.
- **FR-006**: A point that only exists as part of other elements MUST go away when no element and no constraint refers to it.
- **FR-007**: Each constraint MUST refer to the points or elements that it binds. A constraint with a value (Distance, Radius, Angle) MUST hold this value in millimetres or in degrees.
- **FR-008**: Each constraint kind MUST accept only these references:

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

- **FR-009**: The sketch MUST reject these changes: a reference to a point or an element that is not in the sketch, references that do not agree with FR-008, a radius of 0 mm or less, a Distance value less than 0 mm, a polygon with less than 3 sides, and a value that is not a finite number.
- **FR-010**: A rejected change MUST leave the sketch the same as before, and MUST give the reason.
- **FR-011**: If an element is deleted, all constraints that refer to it or to a point that goes away with it MUST go away too.
- **FR-012**: The user MUST be able to ask for all elements and all constraints that refer to a given point or element.
- **FR-013**: All lengths MUST be stored in millimetres, y up, with no rounding. All angles MUST be stored in degrees.
- **FR-014**: The sample projects MUST use the new model: the mounting plate outline is closed with shared corner points, and each sample constraint binds the correct elements.
- **FR-015**: The canvas, the layers panel and the properties panel MUST show the same content as before. The properties panel MUST also name the other elements that each constraint binds.
- **FR-016**: Picking and the page extent MUST give the same results as before.
- **FR-017**: Save and open of a project file are not part of this feature. [NEEDS CLARIFICATION: must the first model also save to and open from a file?]

### Key Entities

- **Sketch**: The geometry of one page. It holds points, elements and constraints.
- **Point**: A position in millimetres. Elements and constraints refer to it. Two elements that share a point are connected.
- **Element**: A drawn part of the sketch: point, line, circle, arc or regular polygon. It refers to its points. It has a name, a style, a layer and states (construction, visible, locked).
- **Constraint**: A rule between points and elements, with an optional value. Examples are Horizontal, Coincident and Distance 200 mm.
- **Layer**: A named set of elements of one page, with visible and locked states. It does not own constraints.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Both sample pages look the same before and after this feature, at the same zoom.
- **SC-002**: After any sequence of 1 000 random add, delete and move operations, 100% of the constraints refer to points and elements that are in the sketch.
- **SC-003**: 100% of the rejected operations leave the sketch equal to its state before the operation.
- **SC-004**: In a sketch with 10 000 elements, add, delete and pick each complete in less than 16 ms, so the user sees no delay.
- **SC-005**: A move of a shared corner point changes all elements at this corner in one operation.

## Assumptions

- The constraint solver is a later specification. In this feature, a constraint does not move geometry. A move of a point does not obey or check the constraints.
- Undo and redo come with the command engine (layer L4) in a later specification.
- New drawing tools are a later specification. This feature changes only the model and the sample content.
- Ellipses, splines, text and images are not in this first version.
- Groups in the layers panel stay as they are today (tree groups only).
- Over-constraint and conflict detection belong to the solver specification.
