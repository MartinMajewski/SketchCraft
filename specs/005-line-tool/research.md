# Line tool research

## 1. Command activation (FR-001, FR-003)

**Decision** — Keep the Line command and its synonym `segment`. Change its status from P to I. Use the same lock check for the button, category menu, search result and Enter key.

**Evidence** — In `crates/ui-egui/src/ribbon.rs`, `start_command` rejects a locked sketch command. The search result button only checks `ComingLater`. Enter selects the first result that passes that status check. A locked first result must remain disabled. Enter must never start another result in its place.

**Alternative** — A change to the rank in `search.rs` could hide the disabled result and its reason. Keep the rank and test availability separately.

## 2. Target identity and access (FR-002 through FR-004, FR-011)

**Decision** — Keep Line separate from `LayerTool`. Check the active project tab, page ID and layer ID before each input. Cancel on project replacement, even if the new project has the same IDs.

**Evidence** — In `crates/ui-egui/src/lib.rs`, `blocked` gives Project and Insert their layer tree restrictions. Project tabs can change after `sync_layer_tool`. The layers panel and page strip follow the canvas. A tab index can refer to a different project after a close. `Tab::active_layer` can fall back to the first layer after a deletion.

**Alternative** — A fresh target lookup alone could put the second point in another sketch. Retain the original target and compare it with the current target.

**Decision** — Use the effective states from `Page::layers` in `crates/doc/src/lib.rs`. Show only the target and its parent groups. Keep each sibling's own visibility flag.

**Evidence** — The document has visibility and lock flags. It has no separate deactivation state. Reject a missing target. If a later feature adds deactivation, its access check must refuse Line before Show.

**Alternative** — A new deactivation flag would change the document scope. A hidden layer can still become visible through Show.

## 3. Cursor and input (FR-005 through FR-008, FR-010, FR-012)

**Decision** — Convert the pointer to a model point once per position. Use f64 arithmetic from the camera transform through grid snap. Use the same result for the marker, page strip, preview and click.

**Evidence** — In `crates/ui-egui/src/canvas.rs`, the current marker rounds each axis after a conversion to an egui position. The page strip converts that position to the display unit. The canvas already distinguishes a secondary click from a pan. The frame records popup, About and modal state before the canvas receives input. Search results use a separate foreground area.

**Alternative** — A second snap calculation for Line can disagree with the marker near half intervals. The previous frame's cursor can lag the click. Keep the raw position for selection and the current position for placement.

## 4. Atomic line creation (FR-008, FR-009, FR-013)

**Decision** — Add a sketch operation for two new points and one line. Check both positions and ID capacity first. Use the existing point and element operations on a temporary sketch with a copy of the ID source. Append the new records and publish the ID source only on success.

**Evidence** — In `crates/sketch/src/model.rs`, `add_point` changes the sketch and the ID source immediately. `check_shape` rejects repeated IDs and projected points. Distinct IDs can still have equal positions. `Ids::fresh` increments a u64 without an overflow check. Project validation permits a next ID at the upper limit.

**Alternative** — Direct calls on the target can leave a point after an error. A copy of the whole project would include unrelated sketches. A temporary sketch needs only the new records because the line has no external references.

## 5. File compatibility and tests (FR-007, FR-009)

**Decision** — Keep format 1. Test the new line with `Project::validate` and a save and open cycle.

**Evidence** — `crates/doc/src/validate.rs` checks unique IDs, the next ID, finite positions and references. In `crates/io/src/lib.rs`, `from_json` validates the project after migration. The existing `save_then_open_is_equal` test checks project equality. `Tab::changed` compares the project with its saved copy.

**Alternative** — A new file record for the preview would make a temporary action part of the project. The existing line already has both point references.

## 6. Regression coverage

The ribbon test `placeholder_starts_and_escape_stops` uses Line. Use Rectangle for the placeholder case. Add a separate Line test for activation and cancellation. The search test `case_is_ignored_and_label_start_is_first` checks the rank of Line. Add a test for `segment` and tests for locked results in the ribbon. Keep the catalogue tests for labels, category limits and the context menu. Add a check for the Line location and status.
