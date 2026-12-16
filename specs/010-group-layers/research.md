# Design decisions

| Question | Decision and reason | Alternative considered |
|---|---|---|
| Which layers qualify? | Check direct membership in one sibling vector. The root vector belongs to the page. Each nested vector belongs to its group. | Equal depth accepts unrelated parents. The flat list from `Page::layers` loses parent identity. |
| Which order determines placement? | Use storage indices. The panel traverses each sibling vector in reverse. The highest selected index corresponds to the topmost selected row. | Click order gives different results for the same set. |
| How can the operation protect references? | Move intact nodes. IDs identify layer references and sketch parts. | The deletion path marks dependent projections as lost. Copy operations allocate fresh IDs. |
| Which names reserve a number? | Check exact names of all original direct siblings, including selected layers and group headers. Use the first free positive number. | The sibling count can produce a duplicate or skip a free number. |
| How does the active sketch survive? | Capture the effective ID before the move. On success, store it in the tab for this page. | An empty active-layer map uses the first layer in storage order. The move can change that layer. |
| Where does selection belong? | Keep layer IDs in the tab. The existing element selection and disclosure sets serve separate functions. | Project fields would mark the file as changed after a click. |
| What does the tool guard cover? | Use the existing LayerChange guard for Project and Insert from Sketch. Keep their source-choice click path first. | A general tool ban would also block actions during Line without an existing tree lock. |
| How does the file change? | Version 1 already contains ordered group children. Use the existing save and open paths. | A migration would change the file contract without a new field. |

The [project file contract](../004-datamodel-and-file-operations/contracts/project-file.md) defines identity and validation. The panel retains the [row actions](../007-layer-tree-contents/contracts/layers-panel.md) and [icon targets](../008-scene-tree-icons/contracts/layers-panel.md).
