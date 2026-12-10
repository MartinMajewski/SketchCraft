//! Right panel: properties of the selection, or of the page when nothing is selected.
use crate::catalogue::Command;
use crate::{Tab, cards::side_header, heading, theme::DARK as T};
use egui::{DragValue, Grid, RichText};
use sketchcraft_geom::{Point, Unit};
use sketchcraft_sketch::Entity;

/// A length field shown in the project unit, stored in millimetres.
fn length(ui: &mut egui::Ui, mm: &mut f64, unit: Unit) {
    let mut v = unit.from_mm(*mm);
    if ui
        .add(
            DragValue::new(&mut v)
                .speed(0.1)
                .max_decimals(3)
                .suffix(format!(" {}", unit.suffix())),
        )
        .changed()
    {
        *mm = unit.to_mm(v);
    }
}

fn point(ui: &mut egui::Ui, label: &str, p: &mut Point, unit: Unit) {
    ui.label(label);
    ui.horizontal(|ui| {
        length(ui, &mut p.x, unit);
        length(ui, &mut p.y, unit);
    });
    ui.end_row();
}

fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(label);
    add(ui);
    ui.end_row();
}

/// An active Analyse tool shows its content in place of the selection settings (FR-016).
pub fn show(ui: &mut egui::Ui, tab: &mut Tab, analyse_tool: Option<&Command>) {
    side_header(ui, "Properties", |_| {});
    if let Some(cmd) = analyse_tool {
        // shortcut: no Analyse tool exists, fill the slot in the first Analyse tool spec.
        heading(ui, cmd.label);
        ui.label(RichText::new(cmd.description).color(T.text_dim));
        ui.add_space(8.0);
        ui.label("No findings.");
        return;
    }
    let unit = tab.project.unit;
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            let Tab {
                project,
                page,
                selection,
                ..
            } = tab;
            let Some(page) = project.pages.get_mut(*page) else {
                return;
            };
            let Some(item) = selection.and_then(|r| page.item_mut(r)) else {
                heading(ui, "Page");
                Grid::new("page_props")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        row(ui, "Name", |ui| {
                            ui.text_edit_singleline(&mut page.name);
                        });
                        row(ui, "Width", |ui| length(ui, &mut page.width_mm, unit));
                        row(ui, "Height", |ui| length(ui, &mut page.height_mm, unit));
                    });
                heading(ui, "Project");
                Grid::new("project_props")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        row(ui, "Units", |ui| {
                            egui::ComboBox::from_id_salt("units")
                                .selected_text(project.unit.suffix())
                                .show_ui(ui, |ui| {
                                    for u in Unit::ALL {
                                        ui.selectable_value(&mut project.unit, u, u.suffix());
                                    }
                                });
                        });
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Select an element on the canvas or in the layers list.")
                        .color(T.text_dim),
                );
                return;
            };

            heading(ui, item.entity.kind());
            Grid::new("item_props")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    row(ui, "Name", |ui| {
                        ui.text_edit_singleline(&mut item.name);
                    });
                });

            heading(ui, "Geometry");
            Grid::new("geometry")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| match &mut item.entity {
                    Entity::Point(p) => point(ui, "Position", p, unit),
                    Entity::Line { a, b } => {
                        point(ui, "Start", a, unit);
                        point(ui, "End", b, unit);
                        row(ui, "Length", |ui| {
                            ui.label(format!(
                                "{:.3} {}",
                                unit.from_mm(a.distance(*b)),
                                unit.suffix()
                            ));
                        });
                    }
                    Entity::Circle { center, radius } => {
                        point(ui, "Center", center, unit);
                        row(ui, "Radius", |ui| length(ui, radius, unit));
                    }
                    Entity::Arc {
                        center,
                        radius,
                        start_deg,
                        sweep_deg,
                    } => {
                        point(ui, "Center", center, unit);
                        row(ui, "Radius", |ui| length(ui, radius, unit));
                        row(ui, "Start", |ui| {
                            ui.add(DragValue::new(start_deg).speed(0.5).suffix("°"));
                        });
                        row(ui, "Sweep", |ui| {
                            ui.add(
                                DragValue::new(sweep_deg)
                                    .speed(0.5)
                                    .range(-360.0..=360.0)
                                    .suffix("°"),
                            );
                        });
                    }
                    Entity::Polygon {
                        center,
                        radius,
                        sides,
                        rotation_deg,
                    } => {
                        point(ui, "Center", center, unit);
                        row(ui, "Radius", |ui| length(ui, radius, unit));
                        row(ui, "Sides", |ui| {
                            ui.add(DragValue::new(sides).range(3..=64));
                        });
                        row(ui, "Rotation", |ui| {
                            ui.add(DragValue::new(rotation_deg).speed(0.5).suffix("°"));
                        });
                    }
                });

            heading(ui, "Appearance");
            let style = &mut item.style;
            Grid::new("style")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    row(ui, "Stroke", |ui| {
                        ui.color_edit_button_srgba_unmultiplied(&mut style.stroke);
                        ui.add(
                            DragValue::new(&mut style.stroke_mm)
                                .speed(0.01)
                                .range(0.0..=20.0)
                                .suffix(" mm"),
                        );
                    });
                    row(ui, "Fill", |ui| {
                        let mut on = style.fill.is_some();
                        if ui.checkbox(&mut on, "").changed() {
                            style.fill = on.then_some([50, 139, 211, 64]);
                        }
                        if let Some(fill) = &mut style.fill {
                            ui.color_edit_button_srgba_unmultiplied(fill);
                        }
                    });
                    row(ui, "Construction", |ui| {
                        ui.checkbox(&mut style.construction, "");
                    });
                });

            heading(ui, "Constraints");
            if item.constraints.is_empty() {
                ui.label(RichText::new("None").color(T.text_dim));
            }
            for c in &item.constraints {
                ui.label(RichText::new(format!("●  {}", c.label())).color(T.constraint));
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("Solver status: not implemented (mock)")
                    .small()
                    .color(T.text_dim),
            );
        });
}
