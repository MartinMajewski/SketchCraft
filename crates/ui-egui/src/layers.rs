//! Left panel: the layer tree of the page and the elements of each sketch, with visibility and
//! lock toggles. A click on a layer name makes its sketch the active sketch.
use crate::project_tool::reason;
use crate::{Guarded, LayerTool, Tab, ToolKind, cards::side_header, lock_reason, theme::DARK as T};
use egui::{RichText, collapsing_header::CollapsingState};
use sketchcraft_doc::{ElementRef, Id, Layer, LayerNode};
use std::collections::BTreeMap;

/// A glyph toggle. `lock` disables it with the reason as tooltip (FR-070).
fn toggle(
    ui: &mut egui::Ui,
    on: &mut bool,
    on_glyph: &str,
    off_glyph: &str,
    tip: &str,
    lock: Option<&str>,
) {
    let color = if *on {
        T.text
    } else {
        T.text_dim.gamma_multiply(0.5)
    };
    let glyph = if *on { on_glyph } else { off_glyph };
    if ui
        .add_enabled(
            lock.is_none(),
            egui::Button::new(RichText::new(glyph).color(color)).frame(false),
        )
        .on_hover_text(tip)
        .on_disabled_hover_text(lock.unwrap_or_default())
        .clicked()
    {
        *on = !*on;
    }
}

/// True if `nodes` hold the layer `id`, also inside groups. A collapsed group that holds the
/// underlined layer gets the underline in its place (FR-065, FR-067).
fn holds(nodes: &[LayerNode], id: Id) -> bool {
    nodes.iter().any(|n| match n {
        LayerNode::Layer(l) => l.id == id,
        LayerNode::Group(g) => holds(&g.children, id),
    })
}

/// The state that each row needs.
struct Rows<'a> {
    active: Option<Id>,
    selection: &'a [ElementRef],
    /// The layer to underline: the reference layer under the pointer, or the source of a
    /// selected projected element.
    underline: Option<Id>,
    /// While a layer tool waits for a sketch: each layer, with the reason if it cannot be
    /// chosen (FR-035, FR-062).
    choose: Option<BTreeMap<Id, Option<String>>>,
    /// The tooltip of a layer that can be chosen.
    choose_tip: &'static str,
    /// The chosen sketch of the layer tool, shown in the candidate colour.
    source: Option<Id>,
    /// The reason why layer changes are disabled (FR-070).
    lock: Option<&'static str>,
    /// A layer tool is active: the active layer and the selection stay as they are.
    tool_active: bool,
}

/// What a click in the tree asks for.
#[derive(Default)]
struct Clicks {
    layer: Option<Id>,
    element: Option<(ElementRef, bool)>,
    /// The layer chosen for the layer tool.
    choose: Option<Id>,
}

fn layer_ui(ui: &mut egui::Ui, layer: &mut Layer, shown: bool, rows: &Rows, clicks: &mut Clicks) {
    let id = ui.make_persistent_id(("layer", layer.id));
    let shown = shown && layer.visible;
    CollapsingState::load_with_default_open(ui.ctx(), id, true)
        .show_header(ui, |ui| {
            toggle(ui, &mut layer.visible, "👁", "–", "Show / hide layer", None);
            toggle(
                ui,
                &mut layer.locked,
                "🔒",
                "·",
                "Lock / unlock layer",
                rows.lock,
            );
            let mut name = RichText::new(&layer.name).strong();
            if rows.active == Some(layer.id) {
                name = name.color(T.accent);
            }
            if rows.source == Some(layer.id) {
                name = name.color(T.candidate);
            }
            if rows.underline == Some(layer.id) {
                name = name.underline();
            }
            let refused = rows
                .choose
                .as_ref()
                .and_then(|m| m.get(&layer.id).cloned().flatten());
            if refused.is_some() {
                name = name.color(T.text_dim.gamma_multiply(0.6));
            }
            let tip = match (&rows.choose, &refused) {
                (Some(_), Some(why)) => why.as_str(),
                (Some(_), None) => rows.choose_tip,
                (None, _) if rows.tool_active => "Stop the active tool first.",
                (None, _) => "Make this the active sketch",
            };
            let r = ui.selectable_label(false, name).on_hover_text(tip);
            if r.clicked() {
                match (&rows.choose, refused, rows.tool_active) {
                    (Some(_), None, _) => clicks.choose = Some(layer.id),
                    (None, _, false) => clicks.layer = Some(layer.id),
                    _ => {}
                }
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
                    toggle(ui, &mut e.visible, "👁", "–", "Show / hide", None);
                    let r = ElementRef {
                        layer: layer.id,
                        element: e.id,
                    };
                    let text = if shown && e.visible {
                        RichText::new(&e.name)
                    } else {
                        RichText::new(&e.name).color(T.text_dim)
                    };
                    if ui
                        .selectable_label(rows.selection.contains(&r), text)
                        .clicked()
                        && !rows.tool_active
                    {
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
    rows: &Rows,
    clicks: &mut Clicks,
) {
    // Top of the list is the top of the drawing order.
    for node in nodes.iter_mut().rev() {
        match node {
            LayerNode::Layer(layer) => layer_ui(ui, layer, shown, rows, clicks),
            LayerNode::Group(g) => {
                let id = ui.make_persistent_id(("group", g.id));
                let shown = shown && g.visible;
                let state = CollapsingState::load_with_default_open(ui.ctx(), id, true);
                let underline =
                    !state.is_open() && rows.underline.is_some_and(|u| holds(&g.children, u));
                state
                    .show_header(ui, |ui| {
                        toggle(ui, &mut g.visible, "👁", "–", "Show / hide group", None);
                        toggle(
                            ui,
                            &mut g.locked,
                            "🔒",
                            "·",
                            "Lock / unlock group",
                            rows.lock,
                        );
                        let mut name = RichText::new(&g.name).strong().italics();
                        if underline {
                            name = name.underline();
                        }
                        ui.label(name);
                    })
                    .body(|ui| nodes_ui(ui, &mut g.children, shown, rows, clicks));
            }
        }
    }
}

/// `tool` is the layer tool of this tab, if it is active. `blocked` is the kind of the active
/// layer tool (FR-035, FR-062, FR-070).
pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    tool: Option<&mut LayerTool>,
    blocked: Option<ToolKind>,
) {
    let active = tab.active_layer();
    let Tab {
        project,
        page,
        selection,
        active_layers,
        hover_layer,
        ..
    } = tab;
    let Some(page) = project.pages.get_mut(*page) else {
        return;
    };
    let lock = lock_reason(blocked, false, Guarded::LayerChange);
    side_header(ui, "Layers", |ui| {
        if ui
            .add_enabled(lock.is_none(), egui::Button::new("+").small())
            .on_hover_text("Add layer")
            .on_disabled_hover_text(lock.unwrap_or_default())
            .clicked()
        {
            let name = format!("Layer {}", page.layers().len() + 1);
            page.layers
                .push(LayerNode::Layer(Layer::new(&mut project.ids, name)));
        }
    });
    // The source of a selected projected element (FR-067).
    let source = match selection[..] {
        [r] => page.element(r).and_then(|(l, e)| {
            let link = e.link?;
            l.sketch
                .projections
                .iter()
                .find(|p| p.id == link)
                .map(|p| p.source_layer)
        }),
        _ => None,
    };
    let why = |id: Id| match tool.as_deref() {
        Some(LayerTool::Project(t)) => t.choosable(page, id).err().map(|e| reason(&e)),
        Some(LayerTool::Insert(t)) => t.refused(page.id, id).map(str::to_owned),
        None => None,
    };
    let (choosing, choose_tip, chosen) = match tool.as_deref() {
        Some(LayerTool::Project(t)) => (t.choosing, "Project from this sketch", t.source),
        Some(LayerTool::Insert(t)) => (
            t.choosing,
            "Insert from this sketch",
            t.chosen.filter(|c| c.0 == page.id).map(|c| c.1),
        ),
        None => (false, "", None),
    };
    let choose = choosing.then(|| {
        page.layers()
            .iter()
            .map(|v| (v.layer.id, why(v.layer.id)))
            .collect()
    });
    let rows = Rows {
        active,
        selection,
        underline: hover_layer.or(source),
        choose,
        choose_tip,
        source: chosen,
        lock,
        tool_active: blocked.is_some(),
    };
    let mut clicks = Clicks::default();
    // The card height agrees with the content. Longer content scrolls (FR-022).
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            nodes_ui(ui, &mut page.layers, true, &rows, &mut clicks)
        });
    // The rows offer only layers that the tool accepts.
    match (clicks.choose, tool) {
        (Some(layer), Some(LayerTool::Project(t))) => {
            let _ = t.choose(page, layer);
        }
        (Some(layer), Some(LayerTool::Insert(t))) => {
            let _ = t.choose(page.id, layer);
        }
        _ => {}
    }
    // A new active layer keeps only the selection in it (FR-064).
    let element_layer = clicks.element.map(|(r, _)| r.layer);
    if let Some(layer) = clicks.layer.or(element_layer) {
        active_layers.insert(page.id, layer);
        selection.retain(|r| r.layer == layer);
    }
    if let Some((r, shift)) = clicks.element {
        crate::select(selection, Some(r), shift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::{Group, Ids};

    #[test]
    fn a_group_holds_layers_in_nested_groups() {
        let mut ids = Ids::default();
        let inner = Layer::new(&mut ids, "inner");
        let outer = Layer::new(&mut ids, "outer");
        let nodes = vec![
            LayerNode::Layer(outer.clone()),
            LayerNode::Group(Group {
                id: ids.fresh(),
                name: "g".into(),
                visible: true,
                locked: false,
                children: vec![LayerNode::Group(Group {
                    id: ids.fresh(),
                    name: "h".into(),
                    visible: true,
                    locked: false,
                    children: vec![LayerNode::Layer(inner.clone())],
                })],
            }),
        ];
        assert!(holds(&nodes, inner.id));
        assert!(holds(&nodes, outer.id));
        let LayerNode::Group(g) = &nodes[1] else {
            unreachable!()
        };
        assert!(holds(&g.children, inner.id));
        assert!(!holds(&g.children, outer.id));
    }
}
