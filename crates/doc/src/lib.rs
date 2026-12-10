//! L2: the document. A project holds pages; a page holds layers; a layer holds styled items.
use sketchcraft_geom::{Point, Rect, Unit};
use sketchcraft_sketch::{Constraint, Entity};

/// Colours are unmultiplied sRGBA so the document needs no UI crate.
pub type Rgba = [u8; 4];

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub stroke_mm: f32,
    pub stroke: Rgba,
    pub fill: Option<Rgba>,
    /// Construction geometry helps constrain but is not exported.
    pub construction: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke_mm: 0.35,
            stroke: [30, 34, 40, 255],
            fill: None,
            construction: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub name: String,
    pub entity: Entity,
    pub style: Style,
    pub constraints: Vec<Constraint>,
    pub visible: bool,
    pub locked: bool,
}

impl Item {
    pub fn new(name: impl Into<String>, entity: Entity) -> Self {
        Self {
            name: name.into(),
            entity,
            style: Style::default(),
            constraints: Vec::new(),
            visible: true,
            locked: false,
        }
    }

    fn with(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub items: Vec<Item>,
}

impl Layer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            visible: true,
            locked: false,
            items: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub layers: Vec<Layer>,
}

/// Index of an item: (layer, item).
pub type ItemRef = (usize, usize);

impl Page {
    /// An empty A4 landscape page with one layer.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            width_mm: 297.0,
            height_mm: 210.0,
            layers: vec![Layer::new("Layer 1")],
        }
    }

    pub fn item(&self, (l, i): ItemRef) -> Option<&Item> {
        self.layers.get(l)?.items.get(i)
    }

    pub fn item_mut(&mut self, (l, i): ItemRef) -> Option<&mut Item> {
        self.layers.get_mut(l)?.items.get_mut(i)
    }

    /// The visible, unlocked item nearest to `p` within `tolerance_mm`; top layers win ties.
    pub fn pick(&self, p: Point, tolerance_mm: f64) -> Option<ItemRef> {
        let mut best: Option<(f64, ItemRef)> = None;
        for (l, layer) in self
            .layers
            .iter()
            .enumerate()
            .filter(|(_, l)| l.visible && !l.locked)
        {
            for (i, item) in layer
                .items
                .iter()
                .enumerate()
                .filter(|(_, i)| i.visible && !i.locked)
            {
                let d = item.entity.distance(p);
                if d <= tolerance_mm && best.is_none_or(|(bd, _)| d <= bd) {
                    best = Some((d, (l, i)));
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
        self.layers
            .iter()
            .filter(|l| l.visible)
            .flat_map(|l| l.items.iter().filter(|i| i.visible))
            .filter_map(|i| i.entity.bounds())
            .fold(sheet, Rect::union)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    pub name: String,
    pub unit: Unit,
    pub pages: Vec<Page>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            unit: Unit::Mm,
            pages: vec![Page::new("Page 1")],
        }
    }

    /// Placeholder content for the click-dummy: a mounting plate and a symmetric logo.
    pub fn sample(name: impl Into<String>) -> Self {
        let p = Point::new;
        let line = |n: &str, a, b| Item::new(n, Entity::Line { a, b });
        let hole = |n: &str, c| {
            Item::new(
                n,
                Entity::Circle {
                    center: c,
                    radius: 4.0,
                },
            )
            .with(|i| {
                i.constraints = vec![Constraint::Radius(4.0), Constraint::Equal];
            })
        };
        let construction = |i: &mut Item| {
            i.style.construction = true;
            i.style.stroke = [214, 132, 32, 255];
            i.style.stroke_mm = 0.2;
        };

        let mut plate = Page::new("Mounting plate");
        plate.layers = vec![
            Layer {
                name: "Outline".into(),
                visible: true,
                locked: false,
                items: vec![
                    line("Bottom edge", p(48.5, 45.0), p(248.5, 45.0)).with(|i| {
                        i.constraints = vec![Constraint::Horizontal, Constraint::Distance(200.0)]
                    }),
                    line("Right edge", p(248.5, 45.0), p(248.5, 145.0)).with(|i| {
                        i.constraints = vec![Constraint::Vertical, Constraint::Perpendicular]
                    }),
                    Item::new(
                        "Corner fillet",
                        Entity::Arc {
                            center: p(228.5, 145.0),
                            radius: 20.0,
                            start_deg: 0.0,
                            sweep_deg: 90.0,
                        },
                    )
                    .with(|i| i.constraints = vec![Constraint::Tangent, Constraint::Radius(20.0)]),
                    line("Top edge", p(228.5, 165.0), p(48.5, 165.0)).with(|i| {
                        i.constraints = vec![Constraint::Horizontal, Constraint::Parallel]
                    }),
                    line("Left edge", p(48.5, 165.0), p(48.5, 45.0))
                        .with(|i| i.constraints = vec![Constraint::Vertical, Constraint::Fixed]),
                ],
            },
            Layer {
                name: "Holes".into(),
                visible: true,
                locked: false,
                items: vec![
                    hole("Hole A", p(63.5, 60.0)),
                    hole("Hole B", p(233.5, 60.0)),
                    hole("Hole C", p(63.5, 150.0)),
                    Item::new(
                        "Center bore",
                        Entity::Circle {
                            center: p(148.5, 105.0),
                            radius: 22.0,
                        },
                    )
                    .with(|i| {
                        i.constraints = vec![Constraint::Radius(22.0), Constraint::Symmetric]
                    }),
                ],
            },
            Layer {
                name: "Construction".into(),
                visible: true,
                locked: true,
                items: vec![
                    line("Center line X", p(38.5, 105.0), p(258.5, 105.0)).with(construction),
                    line("Center line Y", p(148.5, 35.0), p(148.5, 175.0)).with(construction),
                ],
            },
        ];

        let mut logo = Page::new("Logo");
        logo.width_mm = 210.0;
        logo.height_mm = 210.0;
        let c = p(105.0, 105.0);
        logo.layers = vec![Layer {
            name: "Mark".into(),
            visible: true,
            locked: false,
            items: (0..6)
                .map(|k| {
                    let t = f64::from(k) * 60.0_f64.to_radians();
                    Item::new(
                        format!("Petal {}", k + 1),
                        Entity::Circle {
                            center: p(c.x + 30.0 * t.cos(), c.y + 30.0 * t.sin()),
                            radius: 30.0,
                        },
                    )
                    .with(|i| i.constraints = vec![Constraint::Equal, Constraint::Symmetric])
                })
                .chain([
                    Item::new(
                        "Hexagon",
                        Entity::Polygon {
                            center: c,
                            radius: 70.0,
                            sides: 6,
                            rotation_deg: 30.0,
                        },
                    )
                    .with(|i| i.style.stroke = [35, 110, 173, 255]),
                    Item::new(
                        "Ring",
                        Entity::Circle {
                            center: c,
                            radius: 80.0,
                        },
                    )
                    .with(|i| {
                        i.style.stroke_mm = 1.0;
                        i.constraints = vec![Constraint::Radius(80.0)];
                    }),
                ])
                .collect(),
        }];

        Self {
            name: name.into(),
            unit: Unit::Mm,
            pages: vec![plate, logo],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_skips_locked_and_hidden() {
        let mut page = Project::sample("t").pages.remove(0);
        // On the construction centre line, but that layer is locked: the centre bore wins.
        assert_eq!(page.pick(Point::new(126.5, 105.0), 1.0), Some((1, 3)));
        page.layers[1].visible = false;
        assert_eq!(page.pick(Point::new(126.5, 105.0), 1.0), None);
        assert_eq!(page.pick(Point::new(148.5, 45.0), 1.0), Some((0, 0)));
    }

    #[test]
    fn extent_covers_sheet() {
        let page = Page::new("p");
        assert_eq!(page.extent().width(), 297.0);
    }
}
