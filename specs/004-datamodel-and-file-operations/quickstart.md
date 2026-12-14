# Quickstart: Data model and file operations

Use this guide to check the feature after each user story and before the merge. Details of the types are in [data-model.md](data-model.md). Details of the file are in [contracts/project-file.md](contracts/project-file.md). Details of the UI are in [contracts/ui-changes.md](contracts/ui-changes.md).

## Automatic checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
```

The test suite must include these tests (names can differ):

| Spec item | Crate | Test |
|---|---|---|
| US1, SC-001 | sketch, doc | the sample outline is closed; a corner move changes both edges; delete removes points that nothing uses |
| US2, FR-013, FR-014 | sketch | each row of the reference table: accepted and refused examples |
| SC-002, SC-003 | doc | 1 000 random operations (fixed seed): all references valid; each refused operation leaves the project equal |
| US3 | doc | projection follows its source; read-only; lost after source delete; cycle refused; remove |
| US4 | sketch, io | extract and insert keep coordinates, give fresh ids, keep only inner constraints; clipboard text round trip; other text ignored |
| US5 | doc | delete page; last page refused |
| US6, SC-004 | io | save then open gives an equal project (samples and a random project) |
| SC-005 | io | 10 000 elements save and open in less than 1 s |
| US7, SC-006, SC-007 | io | fixture `format-1-sample.json` opens; `migrate` runs test steps 1 → 2 → 3 in sequence; format 2 refused with both numbers; damaged and wrong files refused |
| FR-046 | io | a save into a folder that cannot be written gives an error and leaves the old file |
| FR-032 | ui-egui | catalogue tests pass with the Insert category (5 categories) |
| FR-039, FR-043 | ui-egui | menu table tests agree with the updated menu contract |

## Manual checks

Start the application: `cargo run -p sketchcraft`.

1. **Look (SC-001)**: Both sample pages look as in `specs/002-ribbon-structure/screenshot-1440.png`, plus the projected left edge in the Holes layer in the projected colour.
2. **Shared corner (US1)**: Select the Bottom edge. In the properties panel, change the End x value by 10 mm. The Right edge moves with it.
3. **Constraint names (US2)**: Select the Right edge. The properties panel shows "Perpendicular — Bottom edge".
4. **Projection (US3)**: Select the Left edge and change its Start x value. The projected edge in the Holes layer follows in the same frame. Click the projected edge: it is not selected (FR-059).
5. **Save and open (US6)**:
   1. Select Project > Save. Save as `test.sketchcraft`. The "●" mark goes away.
   2. Change a name. The "●" mark shows.
   3. Select Project > Close Project. The window asks Save, Discard or Cancel. Click Discard.
   4. Select Project > Open and open `test.sketchcraft`. The project is as saved.
   5. Open the same file again. The current tab becomes active, and no new tab opens.
6. **Quit with changes (US6)**: Change two projects. Push `Cmd/Ctrl+Q`. One window lists both. Click Cancel. The application stays open.
7. **Newer file (US7)**: In a text editor, change `"format": 1` to `"format": 2` in `test.sketchcraft`. Open it. The application refuses it with both numbers.
8. **Delete page (US5)**:
   1. Add a page. Right-click its page tab and select Delete This Page.
   2. Click Cancel. The page stays.
   3. Select Project > Delete Current Page and click Delete. The page goes away.
   4. With one page left, both commands are disabled.
9. **Copy and paste (US4)**:
   1. On the Mounting plate page, `Shift`+click the four edges and the fillet.
   2. Right-click and select Copy Sketch Geometry.
   3. Go to the Logo page. Click the Mark layer name. Right-click the page and select Paste Sketch Geometry Here.
   4. The five elements show at the same coordinates, partly outside the Logo page.
10. **Insert tool (US4)**:
    1. On the Logo page, select Sketch > Insert > Insert from Sketch. The tooltip says "Insert from Other Page and Sketch".
    2. Click Choose Page and Sketch. Go to the Mounting plate page. Click the Holes layer.
    3. The button now says Take This Sketch, with "Mounting plate / Holes" next to it.
    4. Click it. The Logo page shows again, with copies of the four holes. The projected edge is not copied.
    5. Start the tool again and push Esc. The Logo page shows, and nothing changes.
11. **Screenshots**: Save `screenshot-1440.png` and `screenshot-960.png` in the spec folder.
