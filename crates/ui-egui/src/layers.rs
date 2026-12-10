//! Left panel: the page's layers and their items, with visibility and lock toggles.
use crate::{Tab, heading, theme::DARK as T};
use egui::{RichText, collapsing_header::CollapsingState};
use sketchcraft_doc::Layer;

fn toggle(ui: &mut egui::Ui, on: &mut bool, on_glyph: &str, off_glyph: &str, tip: &str) {
    let color = if *on {
        T.text
    } else {
        T.text_dim.gamma_multiply(0.5)
    };
    let glyph = if *on { on_glyph } else { off_glyph };
    if ui
        .add(egui::Button::new(RichText::new(glyph).color(color)).frame(false))
        .on_hover_text(tip)
        .clicked()
    {
        *on = !*on;
    }
}

pub fn show(ui: &mut egui::Ui, tab: &mut Tab) {
    let page_index = tab.page;
    let Some(page) = tab.project.pages.get_mut(page_index) else {
        return;
    };
    ui.horizontal(|ui| {
        heading(ui, "Layers");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("+").on_hover_text("Add layer").clicked() {
                page.layers
                    .push(Layer::new(format!("Layer {}", page.layers.len() + 1)));
            }
        });
    });
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            // Top of the list is the top of the drawing order.
            for (l, layer) in page.layers.iter_mut().enumerate().rev() {
                let id = ui.make_persistent_id(("layer", page_index, l));
                CollapsingState::load_with_default_open(ui.ctx(), id, true)
                    .show_header(ui, |ui| {
                        toggle(ui, &mut layer.visible, "👁", "–", "Show / hide layer");
                        toggle(ui, &mut layer.locked, "🔒", "·", "Lock / unlock layer");
                        ui.label(RichText::new(&layer.name).strong());
                        ui.label(
                            RichText::new(layer.items.len().to_string())
                                .small()
                                .color(T.text_dim),
                        );
                    })
                    .body(|ui| {
                        for (i, item) in layer.items.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                toggle(ui, &mut item.visible, "👁", "–", "Show / hide");
                                let selected = tab.selection == Some((l, i));
                                let text = if layer.visible && item.visible {
                                    RichText::new(&item.name)
                                } else {
                                    RichText::new(&item.name).color(T.text_dim)
                                };
                                if ui.selectable_label(selected, text).clicked() {
                                    tab.selection = Some((l, i));
                                }
                                ui.label(
                                    RichText::new(item.entity.kind()).small().color(T.text_dim),
                                );
                            });
                        }
                    });
            }
        });
}
