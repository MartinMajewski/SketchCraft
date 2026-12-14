//! Right panel: properties of the selection, or of the page when nothing is selected.
use crate::catalogue::Command;
use crate::insert_tool::InsertTool;
use crate::project_tool::ProjectTool;
use crate::{LayerTool, Tab, cards::side_header, heading, theme::DARK as T};
use egui::{DragValue, Grid, RichText};
use sketchcraft_doc::{ElementRef, Page};
use sketchcraft_geom::{Point, Unit};
use sketchcraft_sketch::{Entity, Ref, Shape};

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

/// What the panel asks the application to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Nothing,
    /// Remove the selected projection, after a confirmation (FR-067).
    RemoveProjection,
    /// Make the projections of the Project tool, then stop it (FR-068).
    Project,
    /// Insert the chosen sketch, then stop the Insert tool (FR-036).
    Insert,
    /// Stop the active tool with no change.
    StopTool,
}

/// The content of the Insert from Sketch tool (contracts/ui-changes.md, Properties panel;
/// FR-034).
fn insert_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut InsertTool) -> Ask {
    heading(ui, "Insert from Sketch");
    ui.label(RichText::new("Insert from Other Page and Sketch").color(T.text_dim));
    ui.add_space(6.0);
    let chosen = tool.chosen.and_then(|(page, layer)| {
        let page = tab.project.pages.iter().find(|p| p.id == page)?;
        Some(format!("{} / {}", page.name, page.layer(layer)?.name))
    });
    if tool.choosing {
        ui.label("Go to a page, then click a layer in the layers panel.");
    }
    let mut ask = Ask::Nothing;
    ui.horizontal(|ui| {
        match (&chosen, tool.choosing) {
            (Some(_), false) => {
                if ui.button("Take This Sketch").clicked() {
                    ask = Ask::Insert;
                }
            }
            _ => {
                if ui
                    .button("Choose Page and Sketch")
                    .on_hover_text("Then click a layer in the layers panel")
                    .clicked()
                {
                    tool.choosing = true;
                }
            }
        }
        if let Some(name) = &chosen {
            ui.label(RichText::new(name).color(T.candidate).strong());
        }
    });
    ui.add_space(6.0);
    if ui.button("Cancel").on_hover_text("Esc").clicked() {
        ask = Ask::StopTool;
    }
    ask
}

/// The content of the Project tool (contracts/ui-changes.md, Project tool; FR-061).
fn project_tool(ui: &mut egui::Ui, tab: &Tab, tool: &mut ProjectTool) -> Ask {
    heading(ui, "Project");
    ui.label(RichText::new("Project Geometry from Other Sketch").color(T.text_dim));
    ui.add_space(6.0);
    let Some(page) = tab.project.pages.get(tab.page) else {
        return Ask::StopTool;
    };
    let mut ask = Ask::Nothing;
    if tool.choosing {
        ui.label("Click a layer in the layers panel.");
    } else if let Some(source) = tool.source.and_then(|id| page.layer(id)) {
        ui.label(RichText::new(&source.name).color(T.candidate).strong());
        ui.label(format!("{} selected", tool.picked.len()));
        ui.horizontal(|ui| {
            if ui.button("Select All").clicked() {
                tool.select_all(page);
            }
            if ui.button("Clear").clicked() {
                tool.clear();
            }
        });
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .button("Choose Sketch")
            .on_hover_text("Then click a layer in the layers panel")
            .clicked()
        {
            tool.choosing = true;
        }
        if ui
            .add_enabled(!tool.picked.is_empty(), egui::Button::new("Project"))
            .on_hover_text("Project the selected geometry (Enter)")
            .on_disabled_hover_text("Select geometry of the chosen sketch first")
            .clicked()
        {
            ask = Ask::Project;
        }
        if ui.button("Cancel").on_hover_text("Esc").clicked() {
            ask = Ask::StopTool;
        }
    });
    ask
}

/// An active Analyse tool shows its content in place of the selection settings (FR-016).
/// A layer tool shows its own content.
pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    analyse_tool: Option<&Command>,
    tool: Option<&mut LayerTool>,
) -> Ask {
    side_header(ui, "Properties", |_| {});
    match tool {
        Some(LayerTool::Project(t)) => return project_tool(ui, tab, t),
        Some(LayerTool::Insert(t)) => return insert_tool(ui, tab, t),
        None => {}
    }
    if let Some(cmd) = analyse_tool {
        // shortcut: no Analyse tool exists, fill the slot in the first Analyse tool spec.
        heading(ui, cmd.label);
        ui.label(RichText::new(cmd.description).color(T.text_dim));
        ui.add_space(8.0);
        ui.label("No findings.");
        return Ask::Nothing;
    }
    let unit = tab.project.unit;
    let mut remove = false;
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
            match selection[..] {
                [] => page_view(ui, page, &mut project.unit),
                [r] => remove = element(ui, page, r, unit),
                _ => {
                    heading(ui, "Selection");
                    ui.label(format!("{} elements selected", selection.len()));
                }
            }
        });
    if remove {
        Ask::RemoveProjection
    } else {
        Ask::Nothing
    }
}

/// The page and project settings, shown when nothing is selected.
fn page_view(ui: &mut egui::Ui, page: &mut Page, unit: &mut Unit) {
    heading(ui, "Page");
    Grid::new("page_props")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row(ui, "Name", |ui| {
                ui.text_edit_singleline(&mut page.name);
            });
            row(ui, "Width", |ui| length(ui, &mut page.width_mm, *unit));
            row(ui, "Height", |ui| length(ui, &mut page.height_mm, *unit));
        });
    heading(ui, "Project");
    Grid::new("project_props")
        .num_columns(2)
        .spacing([8.0, 6.0])
        .show(ui, |ui| {
            row(ui, "Units", |ui| {
                egui::ComboBox::from_id_salt("units")
                    .selected_text(unit.suffix())
                    .show_ui(ui, |ui| {
                        for u in Unit::ALL {
                            ui.selectable_value(unit, u, u.suffix());
                        }
                    });
            });
        });
    ui.add_space(8.0);
    ui.label(
        RichText::new("Select an element on the canvas or in the layers list.").color(T.text_dim),
    );
}

/// The settings of one element. Point fields move the shared point: all elements that use it
/// change. Projected elements are read-only.
fn element(ui: &mut egui::Ui, page: &mut Page, r: ElementRef, unit: Unit) -> bool {
    let state = page.element(r).and_then(|(layer, e)| {
        let pr = layer
            .sketch
            .projections
            .iter()
            .find(|p| Some(p.id) == e.link)?;
        Some(if pr.lost {
            "Lost: the source is deleted".to_owned()
        } else {
            let name = page.layer(pr.source_layer).map_or("?", |l| l.name.as_str());
            format!("Projected from {name}")
        })
    });
    let Some(layer) = page.layer_mut(r.layer) else {
        return false;
    };
    let sketch = &mut layer.sketch;
    let Some(e) = sketch.element(r.element).cloned() else {
        return false;
    };
    let entity = sketch.resolve(&e);
    heading(ui, e.shape.kind());
    let mut remove = false;
    if let Some(state) = state {
        ui.label(RichText::new(state).color(T.text_dim));
        remove = ui
            .button("Remove Projection")
            .on_hover_text("Remove the projected geometry and its constraints (Delete)")
            .clicked();
    }
    ui.scope(|ui| {
        if e.link.is_some() {
            ui.disable();
        }
        Grid::new("item_props")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                if let Some(el) = sketch.element_mut(e.id) {
                    row(ui, "Name", |ui| {
                        ui.text_edit_singleline(&mut el.name);
                    });
                }
            });

        heading(ui, "Geometry");
        Grid::new("geometry")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                let points: Vec<(&str, _)> = match e.shape {
                    Shape::Point { p } => vec![("Position", p)],
                    Shape::Line { a, b } => vec![("Start", a), ("End", b)],
                    Shape::Circle { center, .. } | Shape::Polygon { center, .. } => {
                        vec![("Center", center)]
                    }
                    Shape::Arc { center, start, end } => {
                        vec![("Center", center), ("Start", start), ("End", end)]
                    }
                };
                for (label, id) in points {
                    if let Some(mut pos) = sketch.point(id).map(|p| p.pos) {
                        let before = pos;
                        point(ui, label, &mut pos, unit);
                        if pos != before {
                            // A refused move leaves the point where it is.
                            let _ = sketch.move_point(id, pos);
                        }
                    }
                }
                let mut shape = e.shape.clone();
                match (&mut shape, &entity) {
                    (Shape::Line { .. }, Some(Entity::Line { a, b })) => row(ui, "Length", |ui| {
                        ui.label(format!(
                            "{:.3} {}",
                            unit.from_mm(a.distance(*b)),
                            unit.suffix()
                        ));
                    }),
                    (Shape::Circle { radius, .. }, _) => {
                        row(ui, "Radius", |ui| length(ui, radius, unit));
                    }
                    (Shape::Arc { .. }, Some(Entity::Arc { radius, .. })) => {
                        row(ui, "Radius", |ui| {
                            ui.label(format!("{:.3} {}", unit.from_mm(*radius), unit.suffix()));
                        });
                    }
                    (
                        Shape::Polygon {
                            radius,
                            sides,
                            rotation_deg,
                            ..
                        },
                        _,
                    ) => {
                        row(ui, "Radius", |ui| length(ui, radius, unit));
                        row(ui, "Sides", |ui| {
                            ui.add(DragValue::new(sides).range(3..=64));
                        });
                        row(ui, "Rotation", |ui| {
                            ui.add(DragValue::new(rotation_deg).speed(0.5).suffix("°"));
                        });
                    }
                    _ => {}
                }
                if shape != e.shape {
                    // A refused value (for example a radius of 0) does not apply.
                    let _ = sketch.set_shape(e.id, shape);
                }
            });

        heading(ui, "Appearance");
        if let Some(el) = sketch.element_mut(e.id) {
            let style = &mut el.style;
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
        }
    });

    heading(ui, "Constraints");
    let own: Vec<Ref> = std::iter::once(Ref::Element(e.id))
        .chain(e.shape.points().into_iter().map(Ref::Point))
        .collect();
    let constraints = sketch.constraints_of(e.id);
    if constraints.is_empty() {
        ui.label(RichText::new("None").color(T.text_dim));
    }
    for c in constraints {
        // Name the other parts that the constraint binds (FR-058).
        let others: Vec<String> = c
            .refs
            .iter()
            .filter(|r| !own.contains(r))
            .map(|&r| sketch.ref_name(r))
            .collect();
        let mut text = format!("●  {}", c.kind.label());
        if !others.is_empty() {
            text = format!("{text} — {}", others.join(", "));
        }
        ui.label(RichText::new(text).color(T.constraint));
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new("Solver status: not implemented (mock)")
            .small()
            .color(T.text_dim),
    );
    remove
}
