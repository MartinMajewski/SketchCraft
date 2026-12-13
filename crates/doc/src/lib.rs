//! L2: the document. A project holds pages. A page holds a layer tree. Each layer holds one
//! sketch (`specs/004-datamodel-and-file-operations/data-model.md`, L2).
mod sample;

use serde::{Deserialize, Serialize};
use sketchcraft_geom::{Point, Rect, Unit};
pub use sketchcraft_sketch::{Element, Id, Ids, Rgba, Sketch, Style};

/// One element on a page: its layer and its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementRef {
    pub layer: Id,
    pub element: Id,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    /// Exactly one sketch for each layer (spec FR-004).
    pub sketch: Sketch,
}

impl Layer {
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            visible: true,
            locked: false,
            sketch: Sketch::default(),
        }
    }
}

/// A group of layers in the layer tree. No command makes a group yet (plan, Complexity Tracking).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: Id,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub children: Vec<LayerNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LayerNode {
    Layer(Layer),
    Group(Group),
}

/// A layer with its effective states: a hidden or locked group hides or locks its children.
#[derive(Clone, Copy, Debug)]
pub struct LayerView<'a> {
    pub layer: &'a Layer,
    pub visible: bool,
    pub locked: bool,
}

fn collect<'a>(nodes: &'a [LayerNode], visible: bool, locked: bool, out: &mut Vec<LayerView<'a>>) {
    for node in nodes {
        match node {
            LayerNode::Layer(l) => out.push(LayerView {
                layer: l,
                visible: visible && l.visible,
                locked: locked || l.locked,
            }),
            LayerNode::Group(g) => {
                collect(&g.children, visible && g.visible, locked || g.locked, out)
            }
        }
    }
}

fn find_mut(nodes: &mut [LayerNode], id: Id) -> Option<&mut Layer> {
    nodes.iter_mut().find_map(|node| match node {
        LayerNode::Layer(l) if l.id == id => Some(l),
        LayerNode::Layer(_) => None,
        LayerNode::Group(g) => find_mut(&mut g.children, id),
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: Id,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    /// The layer tree, in drawing order. It holds one or more layers.
    pub layers: Vec<LayerNode>,
}

impl Page {
    /// An empty A4 landscape page with one layer.
    pub fn new(ids: &mut Ids, name: impl Into<String>) -> Self {
        Self {
            id: ids.fresh(),
            name: name.into(),
            width_mm: 297.0,
            height_mm: 210.0,
            layers: vec![LayerNode::Layer(Layer::new(ids, "Layer 1"))],
        }
    }

    /// All layers, depth-first in drawing order, with their effective states.
    pub fn layers(&self) -> Vec<LayerView<'_>> {
        let mut out = Vec::new();
        collect(&self.layers, true, false, &mut out);
        out
    }

    pub fn layer(&self, id: Id) -> Option<&Layer> {
        self.layers()
            .into_iter()
            .find(|v| v.layer.id == id)
            .map(|v| v.layer)
    }

    pub fn layer_mut(&mut self, id: Id) -> Option<&mut Layer> {
        find_mut(&mut self.layers, id)
    }

    pub fn element(&self, r: ElementRef) -> Option<(&Layer, &Element)> {
        let layer = self.layer(r.layer)?;
        Some((layer, layer.sketch.element(r.element)?))
    }

    /// The visible, unlocked element nearest to `p` within `tolerance_mm`; top layers win ties.
    /// Projected elements are not picked (spec FR-059).
    pub fn pick(&self, p: Point, tolerance_mm: f64) -> Option<ElementRef> {
        let mut best: Option<(f64, ElementRef)> = None;
        for v in self.layers().into_iter().filter(|v| v.visible && !v.locked) {
            let sketch = &v.layer.sketch;
            for e in sketch
                .elements
                .iter()
                .filter(|e| e.visible && !e.locked && e.link.is_none())
            {
                let Some(d) = sketch.resolve(e).map(|g| g.distance(p)) else {
                    continue;
                };
                if d <= tolerance_mm && best.is_none_or(|(bd, _)| d <= bd) {
                    best = Some((
                        d,
                        ElementRef {
                            layer: v.layer.id,
                            element: e.id,
                        },
                    ));
                }
            }
        }
        best.map(|(_, r)| r)
    }

    /// Bounds of the page sheet and everything visible on it.
    pub fn extent(&self) -> Rect {
        let sheet = Rect {
            min: Point::new(0.0, 0.0),
            max: Point::new(self.width_mm, self.height_mm),
        };
        self.layers()
            .into_iter()
            .filter(|v| v.visible)
            .flat_map(|v| {
                let s = &v.layer.sketch;
                s.elements
                    .iter()
                    .filter(|e| e.visible)
                    .filter_map(|e| s.resolve(e)?.bounds())
            })
            .fold(sheet, Rect::union)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub unit: Unit,
    /// The id source. `next` is larger than all ids of the project.
    pub ids: Ids,
    /// One or more pages.
    pub pages: Vec<Page>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        let mut ids = Ids::default();
        let page = Page::new(&mut ids, "Page 1");
        Self {
            name: name.into(),
            unit: Unit::Mm,
            ids,
            pages: vec![page],
        }
    }

    /// Adds an empty page at the end and returns its index.
    pub fn add_page(&mut self) -> usize {
        let page = Page::new(&mut self.ids, format!("Page {}", self.pages.len() + 1));
        self.pages.push(page);
        self.pages.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extent_covers_sheet() {
        let mut ids = Ids::default();
        let page = Page::new(&mut ids, "p");
        assert_eq!(page.extent().width(), 297.0);
    }

    #[test]
    fn group_states_reach_children() {
        let mut ids = Ids::default();
        let inner = Layer::new(&mut ids, "inner");
        let mut page = Page::new(&mut ids, "p");
        page.layers.push(LayerNode::Group(Group {
            id: ids.fresh(),
            name: "g".into(),
            visible: false,
            locked: true,
            children: vec![LayerNode::Layer(inner.clone())],
        }));
        let views = page.layers();
        assert_eq!(views.len(), 2);
        assert!(views[0].visible && !views[0].locked);
        assert!(!views[1].visible && views[1].locked);
        assert!(page.layer_mut(inner.id).is_some());
    }
}
