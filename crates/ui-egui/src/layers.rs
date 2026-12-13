//! Left panel: the layer tree of the page and the elements of each sketch, with visibility and
//! lock toggles. A click on a layer name makes its sketch the active sketch.
use crate::{Tab, cards::side_header, theme::DARK as T};
use egui::{RichText, collapsing_header::CollapsingState};
use sketchcraft_doc::{ElementRef, Id, Layer, LayerNode};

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

/// What a click in the tree asks for.
#[derive(Default)]
struct Clicks {
    layer: Option<Id>,
    element: Option<(ElementRef, bool)>,
}

fn layer_ui(
    ui: &mut egui::Ui,
    layer: &mut Layer,
    shown: bool,
    active: Option<Id>,
    selection: &[ElementRef],
    clicks: &mut Clicks,
) {
    let id = ui.make_persistent_id(("layer", layer.id));
    let shown = shown && layer.visible;
    CollapsingState::load_with_default_open(ui.ctx(), id, true)
        .show_header(ui, |ui| {
            toggle(ui, &mut layer.visible, "👁", "–", "Show / hide layer");
            toggle(ui, &mut layer.locked, "🔒", "·", "Lock / unlock layer");
            let mut name = RichText::new(&layer.name).strong();
            if active == Some(layer.id) {
                name = name.color(T.accent);
            }
            if ui
                .selectable_label(false, name)
                .on_hover_text("Make this the active sketch")
                .clicked()
            {
                clicks.layer = Some(layer.id);
            }
            let count = layer
                .sketch
                .elements
                .iter()
                .filter(|e| e.link.is_none())
                .count();
            ui.label(RichText::new(count.to_string()).small().color(T.text_dim));
        })
        .body(|ui| {
            for e in layer
                .sketch
                .elements
                .iter_mut()
                .filter(|e| e.link.is_none())
            {
                ui.horizontal(|ui| {
                    toggle(ui, &mut e.visible, "👁", "–", "Show / hide");
                    let r = ElementRef {
                        layer: layer.id,
                        element: e.id,
                    };
                    let text = if shown && e.visible {
                        RichText::new(&e.name)
                    } else {
                        RichText::new(&e.name).color(T.text_dim)
                    };
                    if ui.selectable_label(selection.contains(&r), text).clicked() {
                        let shift = ui.input(|i| i.modifiers.shift);
                        clicks.element = Some((r, shift));
                    }
                    ui.label(RichText::new(e.shape.kind()).small().color(T.text_dim));
                });
            }
        });
}

fn nodes_ui(
    ui: &mut egui::Ui,
    nodes: &mut [LayerNode],
    shown: bool,
    active: Option<Id>,
    selection: &[ElementRef],
    clicks: &mut Clicks,
) {
    // Top of the list is the top of the drawing order.
    for node in nodes.iter_mut().rev() {
        match node {
            LayerNode::Layer(layer) => layer_ui(ui, layer, shown, active, selection, clicks),
            LayerNode::Group(g) => {
                let id = ui.make_persistent_id(("group", g.id));
                let shown = shown && g.visible;
                CollapsingState::load_with_default_open(ui.ctx(), id, true)
                    .show_header(ui, |ui| {
                        toggle(ui, &mut g.visible, "👁", "–", "Show / hide group");
                        toggle(ui, &mut g.locked, "🔒", "·", "Lock / unlock group");
                        ui.label(RichText::new(&g.name).strong().italics());
                    })
                    .body(|ui| nodes_ui(ui, &mut g.children, shown, active, selection, clicks));
            }
        }
    }
}

pub fn show(ui: &mut egui::Ui, tab: &mut Tab) {
    let active = tab.active_layer();
    let Tab {
        project,
        page,
        selection,
        active_layers,
        ..
    } = tab;
    let Some(page) = project.pages.get_mut(*page) else {
        return;
    };
    side_header(ui, "Layers", |ui| {
        if ui.small_button("+").on_hover_text("Add layer").clicked() {
            let name = format!("Layer {}", page.layers().len() + 1);
            page.layers
                .push(LayerNode::Layer(Layer::new(&mut project.ids, name)));
        }
    });
    let mut clicks = Clicks::default();
    // The card height agrees with the content. Longer content scrolls (FR-022).
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            nodes_ui(ui, &mut page.layers, true, active, selection, &mut clicks)
        });
    if let Some(layer) = clicks.layer {
        active_layers.insert(page.id, layer);
    }
    if let Some((r, shift)) = clicks.element {
        crate::select(selection, Some(r), shift);
    }
}
