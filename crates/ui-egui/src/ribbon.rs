//! The ribbon: workflow categories, each a row of tool groups. Tools are placeholders until
//! their specs land; picking one only makes it the active tool.
use crate::theme::DARK as T;
use egui::{RichText, Vec2};

type Group = (&'static str, &'static [(&'static str, &'static str)]);

const CATEGORIES: &[(&str, &[Group])] = &[
    (
        "Sketch",
        &[
            (
                "Draw",
                &[
                    ("╱", "Line"),
                    ("▭", "Rectangle"),
                    ("○", "Circle"),
                    ("◠", "Arc"),
                    ("⬡", "Polygon"),
                    ("∿", "Spline"),
                    ("•", "Point"),
                    ("T", "Text"),
                ],
            ),
            ("Mode", &[("⬚", "Select"), ("┄", "Construction")]),
        ],
    ),
    (
        "Constrain",
        &[
            (
                "Geometric",
                &[
                    ("⊙", "Coincident"),
                    ("—", "Horizontal"),
                    ("|", "Vertical"),
                    ("∥", "Parallel"),
                    ("⊥", "Perpendicular"),
                    ("◡", "Tangent"),
                    ("=", "Equal"),
                    ("⋈", "Symmetric"),
                    ("⚓", "Fix"),
                ],
            ),
            (
                "Dimension",
                &[("↔", "Distance"), ("R", "Radius"), ("∠", "Angle")],
            ),
        ],
    ),
    (
        "Modify",
        &[
            (
                "Edit",
                &[
                    ("✂", "Trim"),
                    ("⇥", "Extend"),
                    ("⧉", "Offset"),
                    ("◜", "Fillet"),
                    ("◸", "Chamfer"),
                ],
            ),
            (
                "Transform",
                &[
                    ("✥", "Move"),
                    ("↻", "Rotate"),
                    ("⤢", "Scale"),
                    ("⇋", "Mirror"),
                ],
            ),
        ],
    ),
    (
        "Pattern",
        &[
            (
                "Array",
                &[("⋯", "Linear"), ("✻", "Circular"), ("⤳", "Along path")],
            ),
            (
                "Generate",
                &[
                    ("⬢", "Voronoi"),
                    ("⚙", "Gear"),
                    ("@", "Spiral"),
                    ("#", "Lattice"),
                ],
            ),
        ],
    ),
    (
        "Arrange",
        &[
            (
                "Boolean",
                &[("∪", "Union"), ("∖", "Subtract"), ("∩", "Intersect")],
            ),
            (
                "Align",
                &[
                    ("⇤", "Left"),
                    ("⇹", "Center"),
                    ("⇥", "Right"),
                    ("⬍", "Distribute"),
                ],
            ),
        ],
    ),
    (
        "Export",
        &[
            (
                "File",
                &[("S", "SVG"), ("D", "DXF"), ("W", "DWG"), ("P", "PDF")],
            ),
            ("Laser", &[("≋", "Kerf"), ("↯", "Cut order")]),
        ],
    ),
];

pub struct Ribbon {
    category: usize,
    pub tool: &'static str,
}

impl Default for Ribbon {
    fn default() -> Self {
        Self {
            category: 0,
            tool: "Select",
        }
    }
}

impl Ribbon {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, (name, _)) in CATEGORIES.iter().enumerate() {
                ui.selectable_value(&mut self.category, i, *name);
            }
        });
        ui.add_space(2.0);
        let Some((_, groups)) = CATEGORIES.get(self.category) else {
            return;
        };
        ui.horizontal(|ui| {
            for (g, (group, tools)) in groups.iter().enumerate() {
                if g > 0 {
                    ui.separator();
                }
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        for (glyph, label) in tools.iter() {
                            let selected = self.tool == *label;
                            let text = RichText::new(format!("{glyph}\n{label}")).size(13.0);
                            let button = egui::Button::selectable(selected, text)
                                .min_size(Vec2::new(58.0, 44.0));
                            if ui
                                .add(button)
                                .on_hover_text(format!("{label} (placeholder)"))
                                .clicked()
                            {
                                self.tool = label;
                            }
                        }
                    });
                    ui.label(RichText::new(*group).small().color(T.text_dim));
                });
            }
        });
    }
}
