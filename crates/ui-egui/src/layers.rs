//! Left panel: the layer tree of the page and the elements of each sketch, with visibility and
//! lock toggles. A click on a layer name makes its sketch the active sketch.
use crate::project_tool::reason;
use crate::scene_tree_icons::Role;
use crate::{Guarded, LayerTool, Tab, ToolKind, cards::side_header, lock_reason, theme::DARK as T};
use egui::{RichText, collapsing_header::CollapsingState};
use sketchcraft_doc::{ElementRef, Id, Layer, LayerNode};
use std::collections::{BTreeMap, BTreeSet};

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

fn row_label(
    ui: &mut egui::Ui,
    selected: bool,
    role: Role,
    name: RichText,
    tint: Option<egui::Color32>,
) -> egui::Response {
    let mut atoms = egui::Atoms::new(match tint {
        Some(color) => name.color(color),
        None => name,
    });
    if let Some(icon) = role.atom(ui, tint) {
        atoms.push_left(icon);
    }
    ui.selectable_label(selected, atoms)
}

/// The state that each row needs.
struct Rows<'a> {
    active: Option<Id>,
    selection: &'a [ElementRef],
    selected_layers: &'a BTreeSet<Id>,
    menu_target: Option<Id>,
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
    layer: Option<(Id, bool)>,
    menu_row: Option<(Id, egui::Response)>,
    element: Option<(ElementRef, bool)>,
    /// The layer chosen for the layer tool.
    choose: Option<Id>,
}

pub(super) struct LayerMenu {
    page: Id,
    target: Id,
    selected: Vec<Id>,
    lock: Option<&'static str>,
}

impl LayerMenu {
    fn allows(&self, page: &sketchcraft_doc::Page, selected: &BTreeSet<Id>) -> bool {
        self.page == page.id
            && selected.contains(&self.target)
            && selected.iter().copied().eq(self.selected.iter().copied())
            && page.can_group_layers(&self.selected)
    }
}

fn layer_ui(
    ui: &mut egui::Ui,
    layer: &mut Layer,
    shown: bool,
    rows: &Rows,
    clicks: &mut Clicks,
    expanded_layers: &mut BTreeSet<Id>,
) {
    let shown = shown && layer.visible;
    let mut expanded = expanded_layers.contains(&layer.id);
    let listed = |e: &sketchcraft_doc::Element| e.link.is_none();
    let count = layer.sketch.elements.iter().filter(|e| listed(e)).count();
    let header = ui.horizontal(|ui| {
        let was_expanded = expanded;
        toggle(
            ui,
            &mut expanded,
            "▾",
            "▸",
            "Show / hide layer contents",
            None,
        );
        if expanded != was_expanded {
            if expanded {
                expanded_layers.insert(layer.id);
            } else {
                expanded_layers.remove(&layer.id);
            }
        }
        toggle(ui, &mut layer.visible, "👁", "–", "Show / hide layer", None);
        toggle(
            ui,
            &mut layer.locked,
            "🔒",
            "·",
            "Lock / unlock layer",
            rows.lock,
        );
        let size = egui::TextStyle::Button.resolve(ui.style()).size;
        let mut name = RichText::new(&layer.name).strong().size(size + 1.0);
        if rows.underline == Some(layer.id) {
            name = name.underline();
        }
        let refused = rows
            .choose
            .as_ref()
            .and_then(|m| m.get(&layer.id).cloned().flatten());
        let tint = if refused.is_some() {
            Some(T.text_dim.gamma_multiply(0.6))
        } else if rows.source == Some(layer.id) {
            Some(T.candidate)
        } else if rows.active == Some(layer.id) {
            Some(T.accent)
        } else {
            None
        };
        let tip = match (&rows.choose, &refused) {
            (Some(_), Some(why)) => why.as_str(),
            (Some(_), None) => rows.choose_tip,
            (None, _) if rows.tool_active => "Stop the active tool first.",
            (None, _) => "Make this the active sketch",
        };
        let r = row_label(
            ui,
            rows.selected_layers.contains(&layer.id),
            Role::Layer,
            name,
            tint,
        )
        .on_hover_text(tip);
        if r.secondary_clicked()
            || (rows.menu_target == Some(layer.id)
                && !clicks
                    .menu_row
                    .as_ref()
                    .is_some_and(|(_, row)| row.secondary_clicked()))
        {
            clicks.menu_row = Some((layer.id, r.clone()));
        }
        if r.clicked() {
            match (&rows.choose, refused, rows.tool_active) {
                (Some(_), None, _) => clicks.choose = Some(layer.id),
                (None, _, false) => {
                    let toggle = ui.input(|input| input.modifiers.command);
                    clicks.layer = Some((layer.id, toggle));
                }
                _ => {}
            }
        }
        ui.label(RichText::new(count.to_string()).small().color(T.text_dim));
        r.rect.left()
    });
    if expanded {
        ui.scope(|ui| {
            ui.spacing_mut().indent = header.inner - header.response.rect.left();
            ui.indent(("layer contents", layer.id), |ui| {
                for e in layer.sketch.elements.iter_mut().filter(|e| listed(e)) {
                    ui.horizontal(|ui| {
                        toggle(ui, &mut e.visible, "👁", "–", "Show / hide", None);
                        let r = ElementRef {
                            layer: layer.id,
                            element: e.id,
                        };
                        let tint = (!(shown && e.visible)).then_some(T.text_dim);
                        let kind = e.shape.kind();
                        if row_label(
                            ui,
                            rows.selection.contains(&r),
                            Role::for_kind(kind),
                            RichText::new(&e.name),
                            tint,
                        )
                        .clicked()
                            && !rows.tool_active
                        {
                            let shift = ui.input(|i| i.modifiers.shift);
                            clicks.element = Some((r, shift));
                        }
                        ui.label(RichText::new(kind).small().color(T.text_dim));
                    });
                }
            });
        });
    }
}

fn nodes_ui(
    ui: &mut egui::Ui,
    nodes: &mut [LayerNode],
    shown: bool,
    rows: &Rows,
    clicks: &mut Clicks,
    expanded_layers: &mut BTreeSet<Id>,
    closed_groups: &mut BTreeSet<Id>,
) {
    // Top of the list is the top of the drawing order.
    for node in nodes.iter_mut().rev() {
        match node {
            LayerNode::Layer(layer) => layer_ui(ui, layer, shown, rows, clicks, expanded_layers),
            LayerNode::Group(g) => {
                let id = ui.make_persistent_id(("group", g.id));
                let shown = shown && g.visible;
                let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, true);
                state.set_open(!closed_groups.contains(&g.id));
                let underline =
                    !state.is_open() && rows.underline.is_some_and(|u| holds(&g.children, u));
                let header = state.show_header(ui, |ui| {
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
                    Role::Group.show(ui);
                    ui.label(name);
                });
                if header.is_open() {
                    closed_groups.remove(&g.id);
                } else {
                    closed_groups.insert(g.id);
                }
                header.body(|ui| {
                    nodes_ui(
                        ui,
                        &mut g.children,
                        shown,
                        rows,
                        clicks,
                        expanded_layers,
                        closed_groups,
                    )
                });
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
        expanded_layers,
        selected_layers,
        closed_groups,
        layer_menu,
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
        selected_layers,
        menu_target: layer_menu.as_ref().map(|menu| menu.target),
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
            nodes_ui(
                ui,
                &mut page.layers,
                true,
                &rows,
                &mut clicks,
                expanded_layers,
                closed_groups,
            )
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
    let mut activate = clicks.element.map(|(r, _)| r.layer);
    if let Some((layer, toggle)) = clicks.layer {
        if toggle {
            if !selected_layers.remove(&layer) {
                selected_layers.insert(layer);
            }
        } else {
            *selected_layers = BTreeSet::from([layer]);
            activate = Some(layer);
        }
    }
    if let Some(layer) = activate {
        active_layers.insert(page.id, layer);
        selection.retain(|r| r.layer == layer);
    }
    if let Some((r, shift)) = clicks.element {
        crate::select(selection, Some(r), shift);
    }

    let popup_id = ui.make_persistent_id("layer context menu");
    let Some((target, response)) = clicks.menu_row else {
        *layer_menu = None;
        egui::Popup::close_id(ui.ctx(), popup_id);
        return;
    };
    if response.secondary_clicked() {
        if !selected_layers.contains(&target) {
            *selected_layers = BTreeSet::from([target]);
        }
        *layer_menu = Some(LayerMenu {
            page: page.id,
            target,
            selected: selected_layers.iter().copied().collect(),
            lock,
        });
    }
    if let Some(menu) = layer_menu.as_ref()
        && menu.target == target
        && menu.lock == lock
        && menu.allows(page, selected_layers)
    {
        let run = egui::Popup::context_menu(&response)
            .id(popup_id)
            .show(|ui| {
                ui.add_enabled(lock.is_none(), egui::Button::new("Group Layers"))
                    .on_disabled_hover_text(lock.unwrap_or_default())
                    .clicked()
            })
            .is_some_and(|output| output.inner);
        if run
            && lock_reason(blocked, false, Guarded::LayerChange).is_none()
            && menu.allows(page, selected_layers)
            && let Ok(group) = page.group_layers(&menu.selected, &mut project.ids)
        {
            if let Some(layer) = active {
                active_layers.insert(page.id, layer);
            }
            closed_groups.remove(&group);
            selected_layers.clear();
        }
    } else {
        egui::Popup::close_id(ui.ctx(), popup_id);
    }
    if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
        *layer_menu = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::{Group, Ids};

    struct Panel {
        ctx: egui::Context,
        tab: Tab,
        tool: Option<LayerTool>,
        blocked: Option<ToolKind>,
        output: egui::FullOutput,
    }

    impl Panel {
        fn new(project: sketchcraft_doc::Project) -> Self {
            let mut panel = Self {
                ctx: egui::Context::default(),
                tab: Tab::new(project),
                tool: None,
                blocked: None,
                output: egui::FullOutput::default(),
            };
            panel.refresh();
            panel
        }

        fn frame(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 600.0),
                )),
                time: Some(self.ctx.input(|input| input.time + 0.25)),
                events: [vec![egui::Event::ModifiersChanged(modifiers)], events].concat(),
                ..Default::default()
            };
            self.output = self.ctx.run_ui(input, |ui| {
                show(ui, &mut self.tab, self.tool.as_mut(), self.blocked);
            });
            self.output.textures_delta.clear();
        }

        fn refresh(&mut self) {
            self.frame(vec![], egui::Modifiers::NONE);
        }

        fn labels(&self, label: &str) -> impl Iterator<Item = &egui::epaint::TextShape> {
            self.output
                .shapes
                .iter()
                .filter_map(move |shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                    _ => None,
                })
        }

        fn pos(&self, label: &str) -> egui::Pos2 {
            let text = self
                .labels(label)
                .next()
                .unwrap_or_else(|| panic!("Missing {label}"));
            text.pos + text.galley.size() / 2.0
        }

        fn image(&self, label: &str) -> &egui::epaint::Mesh {
            let text = self.labels(label).next().unwrap();
            let center = text.pos + text.galley.size() / 2.0;
            self.output
                .shapes
                .iter()
                .find_map(|shape| {
                    let egui::Shape::Mesh(mesh) = &shape.shape else {
                        return None;
                    };
                    let bounds = mesh.calc_bounds();
                    (mesh.texture_id != egui::TextureId::default()
                        && (bounds.center().y - center.y).abs() < 3.0
                        && (0.0..12.0).contains(&(text.pos.x - bounds.right())))
                    .then_some(mesh.as_ref())
                })
                .unwrap_or_else(|| panic!("Missing image for {label}"))
        }

        fn icon_pos(&self, label: &str) -> egui::Pos2 {
            self.image(label).calc_bounds().center()
        }

        fn icon_tint(&self, label: &str) -> egui::Color32 {
            self.image(label).vertices[0].color
        }

        fn hover(&mut self, pos: egui::Pos2) {
            self.frame(vec![egui::Event::PointerMoved(pos)], egui::Modifiers::NONE);
            for _ in 0..4 {
                self.refresh();
            }
        }

        fn control(&self, row: &str, glyph: &str) -> egui::Pos2 {
            let row = self.pos(row);
            self.labels(glyph)
                .map(|text| text.pos + text.galley.size() / 2.0)
                .find(|pos| (pos.y - row.y).abs() < 3.0)
                .unwrap_or_else(|| panic!("Missing {glyph} at {row:?}"))
        }

        fn click(&mut self, pos: egui::Pos2, modifiers: egui::Modifiers) {
            self.pointer_click(pos, modifiers, egui::PointerButton::Primary);
        }

        fn secondary(&mut self, pos: egui::Pos2) {
            self.pointer_click(pos, egui::Modifiers::NONE, egui::PointerButton::Secondary);
        }

        fn pointer_click(
            &mut self,
            pos: egui::Pos2,
            modifiers: egui::Modifiers,
            button: egui::PointerButton,
        ) {
            self.frame(vec![egui::Event::PointerMoved(pos)], modifiers);
            for pressed in [true, false] {
                self.frame(
                    vec![egui::Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers,
                    }],
                    modifiers,
                );
            }
            self.refresh();
        }

        fn press(&mut self, pos: egui::Pos2) {
            self.click(pos, egui::Modifiers::NONE);
        }

        fn layer(&self, name: &str) -> Id {
            self.tab.project.pages[self.tab.page]
                .layers()
                .iter()
                .find(|view| view.layer.name == name)
                .unwrap()
                .layer
                .id
        }
    }

    #[test]
    fn layer_labels_select_and_retarget_the_context_menu() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        crate::theme::apply(&panel.ctx, &T);
        let outline = panel.layer("Outline");
        let holes = panel.layer("Holes");
        let construction = panel.layer("Construction");
        panel.press(panel.icon_pos("Outline"));
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([outline]));
        panel.press(panel.control("Outline", "▸"));
        panel.press(panel.pos("Left edge"));
        let geometry = panel.tab.selection.clone();
        let before = panel.tab.project.clone();

        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([outline, holes]));
        assert_eq!(panel.tab.active_layer(), Some(outline));
        assert_eq!(panel.icon_tint("Outline"), T.accent);
        assert_eq!(panel.tab.selection, geometry);
        for name in ["Outline", "Holes"] {
            let pos = panel.pos(name);
            assert!(panel.output.shapes.iter().any(|entry| {
                matches!(&entry.shape, egui::Shape::Rect(rect)
                    if rect.rect.contains(pos) && rect.fill == T.accent_soft)
            }));
        }
        panel.click(panel.icon_pos("Holes"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([outline]));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        panel.secondary(panel.icon_pos("Holes"));
        assert_eq!(panel.labels("Group Layers").count(), 1);
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([outline, holes]));
        panel.press(egui::pos2(360.0, 480.0));
        assert_eq!(panel.labels("Group Layers").count(), 0);
        panel.secondary(panel.pos("Left edge"));
        assert_eq!(panel.labels("Group Layers").count(), 0);
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([outline, holes]));
        panel.secondary(panel.pos("Construction"));
        assert_eq!(panel.labels("Group Layers").count(), 0);
        assert_eq!(panel.tab.selected_layers, BTreeSet::from([construction]));
        assert_eq!(panel.tab.active_layer(), Some(outline));
        assert_eq!(panel.tab.selection, geometry);
        assert_eq!(panel.tab.project, before);
        assert!(!panel.tab.changed());

        let mut groups = Panel::new(sketchcraft_doc::Project::showcase("Panel"));
        groups.secondary(groups.icon_pos("Reference"));
        assert!(groups.tab.selected_layers.is_empty());
        assert_eq!(groups.labels("Group Layers").count(), 0);
    }

    #[test]
    fn group_layers_from_the_menu_preserves_sketch_and_disclosure() {
        let mut project = sketchcraft_doc::Project::new("Panel");
        for name in ["C", "B", "A"] {
            project.pages[0]
                .layers
                .push(LayerNode::Layer(Layer::new(&mut project.ids, name)));
        }
        let bottom = project.pages[0].layers()[0].layer.id;
        project.pages[0].layer_mut(bottom).unwrap().name = "D".into();
        let line = project.pages[0]
            .layer_mut(bottom)
            .unwrap()
            .sketch
            .add_line(
                &mut project.ids,
                sketchcraft_geom::Point::new(0.0, 0.0),
                sketchcraft_geom::Point::new(10.0, 0.0),
            )
            .unwrap();
        let mut panel = Panel::new(project.clone());
        let a = panel.layer("A");
        let c = panel.layer("C");
        panel.press(panel.control("C", "▸"));
        panel.press(panel.pos("A"));
        panel.click(panel.icon_pos("C"), egui::Modifiers::COMMAND);
        panel.secondary(panel.pos("C"));
        panel.press(panel.pos("Group Layers"));
        for pair in ["Group 1", "A", "C", "B", "D"].windows(2) {
            assert!(panel.pos(pair[0]).y < panel.pos(pair[1]).y);
        }
        assert!(panel.pos("C").x > panel.pos("B").x);
        assert!(panel.tab.changed());
        assert_eq!(panel.tab.active_layer(), Some(a));
        assert_eq!(panel.icon_tint("A"), T.accent);
        assert_eq!(panel.tab.expanded_layers, BTreeSet::from([c]));
        assert!(panel.tab.selected_layers.is_empty());

        // Reuse the group ID in a tab with a different layer selection.
        let id = Id(project.ids.next);
        panel.tab.closed_groups.insert(id);
        panel.refresh();
        assert_eq!(panel.labels("A").count(), 0);
        panel.tab = Tab::new(project);
        panel.refresh();
        let d = panel.layer("D");
        assert!(panel.tab.active_layers.is_empty());
        assert_eq!(panel.tab.active_layer(), Some(d));
        panel.tab.selection.push(ElementRef {
            layer: d,
            element: line,
        });
        panel.click(panel.pos("A"), egui::Modifiers::COMMAND);
        panel.click(panel.pos("D"), egui::Modifiers::COMMAND);
        panel.secondary(panel.icon_pos("D"));
        panel.press(panel.pos("Group Layers"));
        assert_eq!(panel.tab.active_layer(), Some(d));
        assert_eq!(panel.tab.project.pages[0].layers()[0].layer.id, c);
        assert_eq!(
            panel.tab.selection,
            vec![ElementRef {
                layer: d,
                element: line
            }]
        );
        assert_eq!(panel.labels("A").count(), 1);
        assert_eq!(panel.labels("D").count(), 1);
    }

    #[test]
    fn nested_menu_refuses_cross_parent_selection_and_stale_commands() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        let outline = panel.layer("Outline");
        let holes = panel.layer("Holes");
        let construction = panel.layer("Construction");
        let crate::Project { pages, ids, .. } = &mut panel.tab.project;
        pages[0].group_layers(&[outline, holes], ids).unwrap();
        panel.refresh();
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Construction"), egui::Modifiers::COMMAND);
        let before = panel.tab.project.clone();
        panel.secondary(panel.pos("Outline"));
        assert_eq!(panel.labels("Group Layers").count(), 0);
        assert_eq!(
            panel.tab.selected_layers,
            BTreeSet::from([outline, construction])
        );

        for change in ["selection", "target", "guard", "dismiss", "page", "tab"] {
            panel.tab.selected_layers = BTreeSet::from([holes, outline]);
            panel.secondary(panel.pos("Holes"));
            let command = panel.pos("Group Layers");
            let mut original_tab = None;
            match change {
                "selection" => {
                    panel.tab.selected_layers.remove(&outline);
                }
                "target" => {
                    panel.tab.project.pages[0].delete_layer(holes).unwrap();
                }
                "guard" => panel.blocked = Some(ToolKind::Project),
                "dismiss" => panel.press(egui::pos2(360.0, 480.0)),
                "page" => {
                    panel.tab.show_page(1);
                    panel.tab.show_page(0);
                }
                "tab" => {
                    let replacement = Tab::new(before.clone());
                    let mut original = std::mem::replace(&mut panel.tab, replacement);
                    original.layer_menu = None;
                    panel.tab.selected_layers = original.selected_layers.clone();
                    original_tab = Some(original);
                }
                _ => unreachable!(),
            }
            let expected = panel.tab.project.clone();
            panel.refresh();
            assert_eq!(panel.labels("Group Layers").count(), 0, "{change}");
            panel.press(command);
            assert_eq!(panel.tab.project, expected, "{change}");
            if let Some(original) = original_tab {
                panel.tab = original;
            }
            panel.blocked = None;
            panel.tab.project = before.clone();
            panel.refresh();
        }
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        panel.secondary(panel.pos("Holes"));
        panel.press(panel.pos("Group Layers"));
        assert_eq!(panel.labels("Group 1").count(), 2);
        assert!(panel.pos("Holes").y < panel.pos("Outline").y);
        assert_eq!(panel.tab.active_layer(), Some(outline));
        assert!(panel.tab.selected_layers.is_empty());
    }

    #[test]
    fn both_layer_tools_disable_group_layers_and_keep_source_choice() {
        for kind in [ToolKind::Project, ToolKind::Insert] {
            let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
            let target = panel.layer("Holes");
            let source = panel.layer("Outline");
            let crate::Project { pages, ids, .. } = &mut panel.tab.project;
            pages[0].group_layers(&[target, source], ids).unwrap();
            let page = &pages[0];
            panel.tool = Some(match kind {
                ToolKind::Project => {
                    let mut tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
                    tool.choosing = true;
                    LayerTool::Project(tool)
                }
                ToolKind::Insert => {
                    let mut tool = crate::insert_tool::InsertTool::start(page, target).unwrap();
                    tool.choosing = true;
                    LayerTool::Insert(tool)
                }
            });
            panel.blocked = Some(kind);
            panel.tab.selected_layers = BTreeSet::from([target, source]);
            panel.refresh();
            let before = panel.tab.project.clone();
            panel.secondary(panel.pos("Holes"));
            let command = panel.pos("Group Layers");
            panel.hover(command);
            let why = lock_reason(Some(kind), false, Guarded::LayerChange).unwrap();
            assert_eq!(panel.labels(why).count(), 1);
            panel.press(command);
            assert_eq!(panel.tab.project, before);
            assert_eq!(panel.tab.selected_layers, BTreeSet::from([target, source]));
            panel.press(egui::pos2(360.0, 480.0));
            panel.click(panel.icon_pos("Outline"), egui::Modifiers::COMMAND);
            match panel.tool.as_ref().unwrap() {
                LayerTool::Project(tool) => assert_eq!(tool.source, Some(source)),
                LayerTool::Insert(tool) => {
                    assert_eq!(tool.chosen, Some((before.pages[0].id, source)))
                }
            }
            assert_eq!(panel.tab.selected_layers, BTreeSet::from([target, source]));
            panel.press(panel.control("Group 1", "👁"));
            assert!(
                panel.tab.project.pages[0]
                    .layers()
                    .iter()
                    .filter(|view| [target, source].contains(&view.layer.id))
                    .all(|view| !view.visible)
            );
        }
    }

    #[test]
    fn row_icons_follow_roles_through_rename_and_disclosure() {
        use crate::scene_tree_icons::Role;

        let mut panel = Panel::new(sketchcraft_doc::Project::showcase("Panel"));
        let folder = panel.image("Features");
        assert_eq!(folder.texture_id, panel.image("Details").texture_id);
        assert_eq!(
            folder.texture_id,
            Role::Group.texture(&panel.ctx).unwrap().id()
        );
        let sheet = panel.image("Centre lines").texture_id;
        assert_eq!(sheet, Role::Layer.texture(&panel.ctx).unwrap().id());
        assert_ne!(folder.texture_id, sheet);
        assert_eq!(panel.labels("Axis X").count(), 0);

        panel.press(panel.control("Centre lines", "▸"));
        assert_ne!(panel.image("Axis X").texture_id, sheet);
        panel.press(panel.control("Centre lines", "▾"));
        assert_eq!(panel.labels("Axis X").count(), 0);
        assert_eq!(panel.image("Centre lines").texture_id, sheet);

        panel.press(panel.pos("+"));
        let name = format!("Layer {}", panel.tab.project.pages[0].layers().len());
        panel.control(&name, "0");
        let empty = panel.layer(&name);
        panel.tab.project.pages[0].layer_mut(empty).unwrap().name = "Empty".into();
        panel.refresh();
        assert_eq!(panel.image("Empty").texture_id, sheet);
    }

    #[test]
    fn row_image_has_no_accessibility_node() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        panel.ctx.enable_accesskit();
        panel.refresh();
        let nodes = &panel
            .output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes;
        let mut holes = nodes
            .iter()
            .filter(|(_, node)| node.label() == Some("Holes"));
        let (_, row) = holes.next().unwrap();
        assert!(holes.next().is_none());
        assert_eq!(row.role(), egui::accesskit::Role::Button);
        assert!(row.supports_action(egui::accesskit::Action::Focus));
        assert!(row.children().is_empty());
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::Image)
        );
    }

    #[test]
    fn layer_controls_and_child_selection_use_separate_targets() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        let outline = panel.layer("Outline");
        let holes = panel.layer("Holes");

        assert_eq!(panel.labels("▸").count(), 3);
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert_eq!(panel.labels("Left edge").count(), 0);
        panel.press(panel.icon_pos("Holes"));
        assert_eq!(panel.tab.active_layer(), Some(holes));
        assert!(panel.tab.expanded_layers.is_empty());
        panel.press(panel.pos("Outline"));

        panel.press(panel.control("Holes", "▸"));
        assert_eq!(panel.tab.active_layer(), Some(outline));
        assert_eq!(panel.tab.expanded_layers, BTreeSet::from([holes]));
        assert!(!panel.tab.changed());
        assert_eq!(panel.labels("Hole A").count(), 1);
        assert_eq!(panel.labels("Hole B").count(), 1);
        assert_eq!(panel.labels("Left edge").count(), 0);

        panel.press(panel.icon_pos("Hole A"));
        assert_eq!(panel.tab.active_layer(), Some(holes));
        assert_eq!(panel.tab.selection.len(), 1);
        panel.click(panel.pos("Hole B"), egui::Modifiers::SHIFT);
        assert_eq!(panel.tab.selection.len(), 2);
        panel.click(panel.icon_pos("Hole B"), egui::Modifiers::SHIFT);
        assert_eq!(panel.tab.selection.len(), 1);
        panel.click(panel.pos("Hole B"), egui::Modifiers::SHIFT);
        assert_eq!(panel.tab.selection.len(), 2);

        panel.press(panel.control("Hole A", "👁"));
        let layer = panel.tab.project.pages[0].layer(holes).unwrap();
        assert!(
            !layer
                .sketch
                .elements
                .iter()
                .find(|e| e.name == "Hole A")
                .unwrap()
                .visible
        );
        panel.press(panel.control("Holes", "👁"));
        assert!(!panel.tab.project.pages[0].layer(holes).unwrap().visible);
        panel.press(panel.control("Holes", "·"));
        assert!(panel.tab.project.pages[0].layer(holes).unwrap().locked);
        assert_eq!(panel.tab.expanded_layers, BTreeSet::from([holes]));
        let project = panel.tab.project.clone();
        let selection = panel.tab.selection.clone();
        panel.press(panel.control("Holes", "▾"));
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert_eq!(panel.tab.selection, selection);
        assert_eq!(panel.tab.active_layer(), Some(holes));
        assert_eq!(panel.tab.project, project);
    }

    #[test]
    fn disclosure_uses_the_current_tab_even_for_equal_layer_ids() {
        let project = sketchcraft_doc::Project::sample("Panel");
        let mut panel = Panel::new(project.clone());
        panel.press(panel.control("Holes", "▸"));
        assert_eq!(panel.labels("Hole A").count(), 1);
        let first = std::mem::replace(&mut panel.tab, Tab::new(project));
        panel.refresh();
        assert_eq!(panel.labels("Hole A").count(), 0);
        panel.tab = first;
        panel.refresh();
        assert_eq!(panel.labels("Hole A").count(), 1);
    }

    #[test]
    fn a_group_preserves_child_disclosure_and_inherited_controls() {
        let mut panel = Panel::new(sketchcraft_doc::Project::showcase("Panel"));
        let centre = panel.layer("Centre lines");
        let active = panel.tab.active_layer();
        panel.tab.hover_layer = Some(centre);
        let folder = panel.image("Reference").texture_id;
        panel.press(panel.control("Centre lines", "▸"));
        assert_eq!(panel.labels("Axis X").count(), 1);
        for target in [panel.icon_pos("Reference"), panel.pos("Reference")] {
            panel.press(target);
            assert_eq!(panel.labels("Axis X").count(), 1);
            assert_eq!(panel.tab.active_layer(), active);
        }
        assert_eq!(panel.icon_tint("Axis X"), T.text_dim);
        assert!(
            panel
                .labels("Centre lines")
                .next()
                .unwrap()
                .galley
                .job
                .sections[0]
                .format
                .underline
                .width
                > 0.0
        );
        let group = panel.control("Reference", "–");
        let indent = panel.ctx.style_of(panel.ctx.theme()).spacing.indent;
        let width = panel.labels("–").next().unwrap().galley.size().x;
        let disclosure = group - egui::vec2((indent + width) / 2.0, 0.0);
        panel.press(disclosure);
        panel.refresh();
        assert_eq!(panel.labels("Centre lines").count(), 0);
        assert_eq!(panel.image("Reference").texture_id, folder);
        assert!(
            panel
                .labels("Reference")
                .next()
                .unwrap()
                .galley
                .job
                .sections[0]
                .format
                .underline
                .width
                > 0.0
        );
        assert!(panel.tab.expanded_layers.contains(&centre));
        panel.press(disclosure);
        panel.refresh();
        assert_eq!(panel.labels("Axis X").count(), 1);

        let effective = |panel: &Panel| {
            let view = panel.tab.project.pages[0]
                .layers()
                .into_iter()
                .find(|v| v.layer.id == centre)
                .unwrap();
            (view.visible, view.locked)
        };
        assert_eq!(effective(&panel), (false, true));
        panel.press(panel.control("Reference", "–"));
        assert_ne!(panel.icon_tint("Axis X"), T.text_dim);
        panel.press(panel.control("Reference", "🔒"));
        assert_eq!(effective(&panel), (true, false));
        assert_eq!(panel.labels("Axis X").count(), 1);
        assert_eq!(panel.tab.active_layer(), active);
    }

    #[test]
    fn only_a_layer_name_can_choose_a_source_during_a_layer_tool() {
        for (kind, use_icon) in [(ToolKind::Project, true), (ToolKind::Insert, false)] {
            let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
            panel.press(panel.pos("Holes"));
            let target = panel.layer("Holes");
            let source = panel.layer("Outline");
            let page = &panel.tab.project.pages[0];
            let page_id = page.id;
            panel.tool = Some(match kind {
                ToolKind::Project => {
                    let mut tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
                    tool.choosing = true;
                    LayerTool::Project(tool)
                }
                ToolKind::Insert => {
                    let mut tool = crate::insert_tool::InsertTool::start(page, target).unwrap();
                    tool.choosing = true;
                    LayerTool::Insert(tool)
                }
            });
            let refusal = match panel.tool.as_ref().unwrap() {
                LayerTool::Project(tool) => reason(&tool.choosable(page, target).unwrap_err()),
                LayerTool::Insert(tool) => tool.refused(page_id, target).unwrap().to_owned(),
            };
            panel.blocked = Some(kind);
            panel.refresh();
            assert_eq!(panel.icon_tint("Holes"), T.text_dim.gamma_multiply(0.6));
            let tip = if kind == ToolKind::Project {
                "Project from this sketch"
            } else {
                "Insert from this sketch"
            };
            panel.hover(panel.icon_pos("Holes"));
            assert_eq!(panel.labels(&refusal).count(), 1);
            panel.hover(panel.icon_pos("Outline"));
            assert_eq!(panel.labels(tip).count(), 1);
            panel.press(panel.pos("+"));
            panel.press(panel.control("Outline", "·"));
            panel.press(panel.control("Outline", "▸"));
            panel.press(panel.icon_pos("Left edge"));
            panel.press(panel.icon_pos("Holes"));
            panel.press(panel.pos("Holes"));
            assert!(!panel.tab.changed());
            assert!(panel.tab.selection.is_empty());
            assert!(panel.tab.expanded_layers.contains(&source));
            match panel.tool.as_ref().unwrap() {
                LayerTool::Project(tool) => assert!(tool.choosing && tool.source.is_none()),
                LayerTool::Insert(tool) => assert!(tool.choosing && tool.chosen.is_none()),
            }
            let eligible = if use_icon {
                panel.icon_pos("Outline")
            } else {
                panel.pos("Outline")
            };
            panel.press(eligible);
            match panel.tool.as_ref().unwrap() {
                LayerTool::Project(tool) => assert_eq!(tool.source, Some(source)),
                LayerTool::Insert(tool) => assert_eq!(tool.chosen, Some((page_id, source))),
            }
            assert_eq!(panel.icon_tint("Outline"), T.candidate);
            panel.press(panel.pos("Construction"));
            assert_eq!(panel.tab.active_layer(), Some(target));
        }
    }

    #[test]
    fn row_icons_share_the_label_foreground_in_each_state() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        crate::theme::apply(&panel.ctx, &T);
        panel.refresh();
        assert_eq!(panel.icon_tint("Outline"), T.accent);
        assert_ne!(panel.icon_tint("Holes"), T.accent);
        panel.press(panel.control("Holes", "▸"));
        let circle = Role::Circle.texture(&panel.ctx).unwrap();
        assert_eq!(panel.image("Hole A").texture_id, circle.id());
        panel.press(panel.icon_pos("Hole A"));
        assert_eq!(panel.icon_tint("Holes"), T.accent);
        let foreground = panel.labels("Hole A").next().unwrap().galley.job.sections[0]
            .format
            .color;
        assert_eq!(foreground, T.text);
        assert_eq!(panel.icon_tint("Hole A"), foreground);
        panel.press(panel.control("Holes", "👁"));
        panel.press(panel.control("Holes", "·"));
        assert_eq!(panel.icon_tint("Hole A"), T.text_dim);
        assert_eq!(panel.image("Hole A").texture_id, circle.id());
    }

    #[test]
    fn counts_follow_sketch_edits_and_a_new_layer_starts_closed() {
        let mut panel = Panel::new(sketchcraft_doc::Project::sample("Panel"));
        let outline = panel.layer("Outline");
        let holes = panel.layer("Holes");
        let count = panel.tab.project.pages[0]
            .layer(outline)
            .unwrap()
            .sketch
            .elements
            .len();
        panel.control("Outline", &count.to_string());
        panel.control("Holes", "4");
        let add_line = |panel: &mut Panel, y, name: &str| {
            let sketchcraft_doc::Project { pages, ids, .. } = &mut panel.tab.project;
            let layer = pages[0].layer_mut(outline).unwrap();
            let id = layer
                .sketch
                .add_line(
                    ids,
                    sketchcraft_geom::Point::new(0.0, y),
                    sketchcraft_geom::Point::new(10.0, y),
                )
                .unwrap();
            layer.sketch.element_mut(id).unwrap().name = name.into();
            panel.refresh();
        };

        let first = "First added line";
        add_line(&mut panel, 40.0, first);
        panel.control("Outline", &(count + 1).to_string());
        assert_eq!(panel.labels(first).count(), 0);
        panel.press(panel.control("Outline", "▸"));
        assert_eq!(panel.labels(first).count(), 1);
        let second = "Second added line";
        add_line(&mut panel, 50.0, second);
        panel.control("Outline", &(count + 2).to_string());
        assert_eq!(panel.labels(second).count(), 1);
        panel.control("Holes", "4");
        panel.control("Holes", "▸");
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert!(
            panel.labels("Outline").next().unwrap().pos.x
                < panel.labels(second).next().unwrap().pos.x
        );
        assert!(panel.pos("Holes").y < panel.pos("Outline").y);

        let previous_count = panel.tab.project.pages[0].layers().len();
        panel.press(panel.pos("+"));
        let new_name = format!("Layer {}", previous_count + 1);
        panel.control(&new_name, "0");
        panel.control(&new_name, "▸");
        assert_eq!(
            panel.tab.project.pages[0].layers().len(),
            previous_count + 1
        );
        assert_eq!(panel.tab.active_layer(), Some(outline));
        assert_eq!(panel.tab.expanded_layers, BTreeSet::from([outline]));
        assert!(!panel.tab.expanded_layers.contains(&holes));
    }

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
