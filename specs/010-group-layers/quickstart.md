# Validation guide

Run these checks after implementation. Use the workspace Rust toolchain. Use a desktop session for pointer input and screenshots.

## Focused tests

| Command | Required evidence |
|---|---|
| `cargo test -p sketchcraft-doc` | Check root and nested grouping, adjacent and nonadjacent order, sibling name gaps and collisions with layer names. |
| `cargo test -p sketchcraft-ui-egui` | Exercise the label and icon, modifier toggle, secondary click, dismissal, guard and page or tab switches. Check selection marks and disclosure. |
| `cargo test -p sketchcraft-io` | Save and open a project with a nested group and a projection between sketches. Compare the projects and validate all references. |

In document tests, compare each moved layer with its original value. Include constraints, projections and hidden or locked layers. Check one new ID and one new group. For duplicate, stale, cross-parent, foreign-page, single, group or exhausted-ID input, compare the complete project with its original value.

In panel tests, check the active sketch with both explicit and default active IDs. Include a selected element in the active sketch. Check both source-choice tools and execution after a guard or selection change.

## Desktop acceptance

1. Run `cargo run -p sketchcraft`. Create a project with one page.
2. Use the Layers panel plus button until four root layers appear.
3. Read the four names from top to bottom. For this check, call them A, B, C and D.
4. Open the disclosure for C. Click A. On macOS, Command-click C. On Windows or Linux, Ctrl-click C.
5. Check both selection marks and the active accent on A. Right-click C and choose **Group Layers**.
6. Check the root order: Group 1, B, D. Check the expanded children: A, C.
7. Check the active accent on A and the open disclosure on C. Check that the selection marks cleared.
8. Capture a screenshot of the expanded result.
9. Select A and B. Right-click A. Verify that the command cannot run across parents.
10. Select A and C again. Group them inside Group 1. Toggle the outer visibility and lock controls.
11. Verify that both children inherit both controls. Save to a temporary project file.
12. Close the project and open that file. Check both group levels, child order and control states.

Run the final workspace gates.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
