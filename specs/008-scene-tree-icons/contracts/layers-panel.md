# Layers panel interface contract

## Original masters

Use these exact file names under `assets/icons/scene-tree/`. Use one square viewBox, transparent margins and a common stroke weight. Design for a 16-point box. Keep openings, endpoints and adjacent strokes separate at 1× and 2×. Use simple paths and shapes, with no text, external references, filters or embedded bitmaps.

| File | Shape at normal size |
|---|---|
| `group.svg` | A horizontal folder with a raised tab |
| `layer.svg` | An upright single sheet with a folded corner |
| `point.svg` | One isolated solid point |
| `line.svg` | An oblique segment with two distinct endpoints |
| `circle.svg` | A closed round outline with an open centre |
| `arc.svg` | An open curve with a clear gap |
| `polygon.svg` | A closed straight-sided outline with distinct corners |
| `geometry.svg` | Three points in an open, angled chain |

## Row contract

| Visible row | Order from left to right | Image and name action |
|---|---|---|
| Group | Disclosure, visibility, lock, folder and name | Both parts are passive. Disclosure keeps its own action. |
| Layer | Disclosure, visibility, lock, sheet and name, count | Activate the layer or choose an eligible tool source. |
| Geometry | Visibility, shape image and element name, type label | Activate the owner and select the element under the existing rules. |

For a selectable row, pass the image and styled name as atoms to the same selectable label. For a group, lay out the passive image and name together inside its existing header. Retain the current label indentation reference. The image must fit without overlap, truncation of the controls or a new focus stop.

Give the icon the foreground for its row state. Keep the current active, chosen, refused and hidden indications. Keep the selection background, reference underline, font emphasis and tooltip. Preserve lock inheritance, Shift selection and tool guards. Group and layer images stay visible after collapse. A nested group and an empty layer retain their usual images.

An unmapped type uses the generic image and its existing type text. If rasterization fails, try the generic image once. If that fails, retain the text and its action. The asset tests must catch defective masters before release.

Apply the [spec 007 interface](../../007-layer-tree-contents/contracts/layers-panel.md) to tree membership, order, counts, expansion and controls.
