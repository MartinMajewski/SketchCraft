//! L5: the egui desktop front end. Layout: the menu bar, the project tab bar, then the canvas with floating
//! cards: workspace button and ribbon (top), layers (left), properties (right), page strip (bottom).
mod canvas;
mod cards;
mod catalogue;
mod layers;
mod menu_bar;
mod page_strip;
mod project_tool;
mod properties;
mod ribbon;
mod search;
mod theme;

use egui::{Frame, Margin, Panel, RichText};
use sketchcraft_doc::{ElementRef, Id, Project, SketchError};
use std::collections::BTreeMap;
use theme::DARK as T;

const PREFS_KEY: &str = "ribbon";

/// Camera and grid settings of one project tab.
pub struct View {
    /// Model point (mm) at the centre of the canvas.
    pub center: egui::Pos2,
    /// Screen points per millimetre.
    pub zoom: f32,
    pub grid_mm: f32,
    pub show_grid: bool,
    pub snap_grid: bool,
    pub snap_points: bool,
    /// Set to fit the page on the next frame.
    pub fit_pending: bool,
    /// The canvas size, centre and zoom of the last fit. If the user did not pan or zoom after
    /// it, a new canvas size fits the page again.
    pub fitted: Option<(egui::Vec2, egui::Pos2, f32)>,
    pub cursor_mm: Option<egui::Pos2>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            center: egui::Pos2::ZERO,
            zoom: 2.0,
            grid_mm: 5.0,
            show_grid: true,
            snap_grid: true,
            snap_points: true,
            fit_pending: true,
            fitted: None,
            cursor_mm: None,
        }
    }
}

pub struct Tab {
    pub project: Project,
    pub page: usize,
    /// The selected elements of the current page.
    pub selection: Vec<ElementRef>,
    /// The active layer of each page: page id → layer id. UI state, not saved (research D14).
    pub active_layers: BTreeMap<Id, Id>,
    /// The layer of the reference geometry under the pointer, for the underline in the layers
    /// panel (FR-065). UI state.
    pub hover_layer: Option<Id>,
    pub view: View,
}

impl Tab {
    fn new(project: Project) -> Self {
        Self {
            project,
            page: 0,
            selection: Vec::new(),
            active_layers: BTreeMap::new(),
            hover_layer: None,
            view: View::default(),
        }
    }

    /// The layer of the active sketch of the current page. The default is the first layer.
    pub fn active_layer(&self) -> Option<Id> {
        let page = self.project.pages.get(self.page)?;
        self.active_layers
            .get(&page.id)
            .copied()
            .filter(|&id| page.layer(id).is_some())
            .or_else(|| page.layers().first().map(|v| v.layer.id))
    }

    /// Shows a different page, with no selection.
    pub fn show_page(&mut self, index: usize) {
        self.page = index;
        self.selection.clear();
        self.view.fit_pending = true;
    }
}

/// A click on `r` replaces the selection. With `add` (Shift), it adds or removes `r`.
pub(crate) fn select(selection: &mut Vec<ElementRef>, r: Option<ElementRef>, add: bool) {
    match (r, add) {
        (Some(r), true) => {
            if let Some(i) = selection.iter().position(|&s| s == r) {
                selection.remove(i);
            } else {
                selection.push(r);
            }
        }
        (None, true) => {}
        (r, false) => *selection = r.into_iter().collect(),
    }
}

/// A tool that depends on the layer tree (research D18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolKind {
    Project,
}

/// The state of the active layer tool. Insert from Sketch comes with User Story 4.
pub(crate) enum LayerTool {
    Project(project_tool::ProjectTool),
}

impl LayerTool {
    const fn kind(&self) -> ToolKind {
        match self {
            LayerTool::Project(_) => ToolKind::Project,
        }
    }
}

/// A command that a lock rule can disable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guarded {
    /// A Sketch tab command: it changes the active sketch.
    SketchTool,
    /// Add, delete, lock, unlock, rename or move a layer or a group.
    LayerChange,
    /// Add or delete a page.
    PageChange,
    /// Go to a different page.
    OtherPage,
}

/// Why a command is disabled, if it is (FR-069, FR-070).
pub(crate) fn lock_reason(
    tool: Option<ToolKind>,
    active_locked: bool,
    what: Guarded,
) -> Option<&'static str> {
    const STOP: &str = "Stop the active tool first.";
    match what {
        Guarded::SketchTool => active_locked.then_some("The active layer is locked."),
        Guarded::LayerChange | Guarded::PageChange => tool.map(|_| STOP),
        // A projection stays on one page (FR-018); Insert from Sketch goes to other pages.
        Guarded::OtherPage => (tool == Some(ToolKind::Project)).then_some(STOP),
    }
}

/// The one modal window that is open (contracts/ui-changes.md, Modal windows). Esc and a click
/// outside do the same as Cancel.
pub(crate) enum Modal {
    /// Remove a projection of the current page of tab `tab` (FR-067).
    ConfirmRemoveProjection {
        tab: usize,
        page: usize,
        layer: Id,
        projection: Id,
        name: String,
    },
    Error(String),
}

/// The modal window that removes the projection of the selected element, if it is projected.
fn remove_request(tab: &Tab, index: usize) -> Option<Modal> {
    let [r] = tab.selection[..] else {
        return None;
    };
    let (_, e) = tab.project.pages.get(tab.page)?.element(r)?;
    Some(Modal::ConfirmRemoveProjection {
        tab: index,
        page: tab.page,
        layer: r.layer,
        projection: e.link?,
        name: e.name.clone(),
    })
}

pub struct SketchApp {
    tabs: Vec<Tab>,
    active: usize,
    ribbon: ribbon::RibbonState,
    untitled: u32,
    /// The ribbon card height of the last frame.
    ribbon_height: f32,
    about_open: bool,
    modal: Option<Modal>,
    /// The active layer tool and the index of its tab.
    layer_tool: Option<(usize, LayerTool)>,
}

impl SketchApp {
    /// `storage` holds the ribbon settings of the last session. If they are missing or damaged,
    /// the ribbon uses the defaults.
    pub fn new(ctx: &egui::Context, storage: Option<&dyn eframe::Storage>) -> Self {
        theme::apply(ctx, &T);
        let prefs = storage
            .and_then(|s| eframe::get_value(s, PREFS_KEY))
            .unwrap_or_default();
        Self {
            tabs: vec![
                Tab::new(Project::sample("Mounting plate")),
                Tab::new(Project::sample("Logo study")),
                Tab::new(Project::showcase("Structure sample")),
            ],
            active: 0,
            ribbon: ribbon::RibbonState::from_prefs(prefs),
            untitled: 0,
            ribbon_height: 90.0,
            about_open: false,
            modal: None,
            layer_tool: None,
        }
    }

    fn project_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            let mut close = None;
            for (i, tab) in self.tabs.iter().enumerate() {
                let selected = i == self.active;
                Frame::new()
                    .fill(if selected { T.panel } else { T.chrome })
                    .corner_radius(egui::CornerRadius {
                        nw: 6,
                        ne: 6,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        let text = RichText::new(&tab.project.name).color(if selected {
                            T.text
                        } else {
                            T.text_dim
                        });
                        if ui
                            .add(egui::Label::new(text).sense(egui::Sense::click()))
                            .clicked()
                        {
                            self.active = i;
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text("Close project")
                            .clicked()
                        {
                            close = Some(i);
                        }
                    });
            }
            if ui.button("+").on_hover_text("New project").clicked() {
                self.new_project();
            }
            if let Some(i) = close {
                self.close_project(i);
            }
        });
    }

    /// Opens an empty project in a new tab and makes it active (FR-008).
    fn new_project(&mut self) {
        self.untitled += 1;
        self.tabs.push(Tab::new(Project::new(format!(
            "Untitled {}",
            self.untitled
        ))));
        self.active = self.tabs.len() - 1;
    }

    /// Closes the project in tab `i`. If no tab is left, an empty project replaces it (FR-009).
    fn close_project(&mut self, i: usize) {
        if i < self.tabs.len() {
            self.tabs.remove(i);
        }
        if self.tabs.is_empty() {
            self.new_project();
        }
        self.active = self.active.min(self.tabs.len() - 1);
    }

    fn apply(&mut self, action: menu_bar::MenuAction, ctx: &egui::Context) {
        use menu_bar::MenuAction::*;
        match action {
            About => self.about_open = true,
            NewProject => self.new_project(),
            CloseProject => self.close_project(self.active),
            // eframe saves the preferences when the window closes (FR-010).
            Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }
}

impl eframe::App for SketchApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, PREFS_KEY, &self.ribbon.to_prefs());
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The state at the frame start tells if a click or Esc was for a menu or About (R4).
        let menu_open = egui::Popup::is_any_open(&ctx) || self.about_open || self.modal.is_some();
        if !self.about_open
            && self.modal.is_none()
            && let Some(action) = menu_bar::shortcuts(&ctx)
        {
            egui::Popup::close_all(&ctx);
            self.apply(action, &ctx);
        }
        if !menu_open && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.ribbon.stop_tool();
        }
        self.sync_layer_tool();
        // The search shortcuts (FR-012). `S` operates only when no text field has the focus.
        let typing = ui.ctx().egui_wants_keyboard_input();
        if ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
                || (!typing && i.consume_key(egui::Modifiers::NONE, egui::Key::S))
        }) {
            self.ribbon.focus_search = true;
        }
        let mut action = None;
        Panel::top("menu_bar")
            .frame(
                Frame::new()
                    .fill(T.chrome)
                    .inner_margin(Margin::symmetric(8, 0)),
            )
            .exact_size(MENU_HEIGHT)
            .show(ui, |ui| action = menu_bar::show(ui));
        if let Some(action) = action {
            self.apply(action, &ctx);
        }
        Panel::top("project_tabs")
            .frame(
                Frame::new()
                    .fill(T.chrome)
                    .inner_margin(Margin::symmetric(8, 4)),
            )
            .exact_size(34.0)
            .show(ui, |ui| self.project_tabs(ui));

        menu_bar::about(&ctx, &mut self.about_open);
        self.show_modal(&ctx);
        let delete = !menu_open
            && !typing
            && ui
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace));
        let index = self.active;
        let blocked = self.blocked();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let c = cards::card_layout(
            ui.available_rect_before_wrap(),
            self.ribbon_height,
            STRIP_HEIGHT,
            WORKSPACE_WIDTH,
            SIDE_WIDTHS,
            T.card_gap,
        );
        let mut finish = false;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let tool = match &mut self.layer_tool {
                Some((i, LayerTool::Project(t))) if *i == index => Some(t),
                _ => None,
            };
            finish = canvas::show(ui, tab, &mut self.ribbon, c.clear, menu_open, tool);
        });

        // The ribbon height comes from the content. The next frame uses it for the layout.
        let ribbon = card(&ctx, "ribbon", c.ribbon, false, |ui| self.ribbon.show(ui));
        if (ribbon.height() - self.ribbon_height).abs() > 0.5 {
            self.ribbon_height = ribbon.height();
            ctx.request_repaint();
        }
        // The menu needs space for its own frame and a gap under it.
        self.ribbon.menu_top =
            ribbon.bottom() + 3.0 * T.card_gap + 2.0 * f32::from(cards::CARD_MARGIN);
        card(&ctx, "workspace", c.workspace, true, |ui| {
            ui.centered_and_justified(|ui| self.ribbon.workspace_button(ui));
        });
        let project_tool = match &mut self.layer_tool {
            Some((i, LayerTool::Project(t))) if *i == index => Some(t),
            _ => None,
        };
        card(&ctx, "layers", c.layers, false, |ui| {
            layers::show(ui, tab, project_tool, blocked)
        });
        let mut ask = properties::Ask::Nothing;
        let analyse = self.ribbon.analyse_tool();
        let project_tool = match &mut self.layer_tool {
            Some((i, LayerTool::Project(t))) if *i == index => Some(t),
            _ => None,
        };
        card(&ctx, "properties", c.properties, false, |ui| {
            ask = properties::show(ui, tab, analyse, project_tool);
        });
        if ask == properties::Ask::RemoveProjection || (delete && self.layer_tool.is_none()) {
            self.modal = remove_request(tab, index).or(self.modal.take());
        }
        if ask == properties::Ask::StopTool {
            self.ribbon.stop_tool();
        }
        if (finish || ask == properties::Ask::Project)
            && let Some((_, LayerTool::Project(t))) = &self.layer_tool
        {
            match tab
                .project
                .pages
                .get_mut(tab.page)
                .ok_or(SketchError::NotFound(t.target_page))
                .and_then(|page| t.finish(page, &mut tab.project.ids))
            {
                Ok(_) => {
                    tab.selection.clear();
                    self.ribbon.stop_tool();
                    self.layer_tool = None;
                }
                Err(e) => self.modal = Some(Modal::Error(e.to_string())),
            }
        }
        card(&ctx, "page_strip", c.strip, true, |ui| {
            page_strip::show(ui, tab, blocked)
        });
        // After all panels: the next frame shows the source and its projections together
        // (FR-022, SC-010).
        if let Some(page) = tab.project.pages.get_mut(tab.page)
            && page.refresh_projections()
        {
            ctx.request_repaint();
        }
    }
}

impl SketchApp {
    /// The kind of the active layer tool, for the lock rules (FR-070).
    fn blocked(&self) -> Option<ToolKind> {
        self.layer_tool.as_ref().map(|(_, t)| t.kind())
    }

    /// Keeps the layer tool and the locked state in step with the ribbon tool, the tab and the
    /// page (research D18). A different ribbon tool stops the layer tool with no change (FR-071).
    fn sync_layer_tool(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            self.layer_tool = None;
            return;
        };
        let page = tab.project.pages.get(tab.page);
        let active = tab.active_layer();
        self.ribbon.sketch_locked = page
            .zip(active)
            .and_then(|(p, a)| p.layers().into_iter().find(|v| v.layer.id == a))
            .is_some_and(|v| v.locked);
        let wanted = (self.ribbon.tool == Some("Project")).then_some(ToolKind::Project);
        let keep = matches!(&self.layer_tool, Some((i, t)) if *i == self.active
        && Some(t.kind()) == wanted
        && page.is_some_and(|p| match t {
            LayerTool::Project(pt) => pt.target_page == p.id,
        }));
        if !keep {
            self.layer_tool = None;
        }
        if self.layer_tool.is_none() && wanted == Some(ToolKind::Project) {
            match page
                .zip(active)
                .map(|(p, a)| project_tool::ProjectTool::start(p, a))
            {
                Some(Ok(t)) => self.layer_tool = Some((self.active, LayerTool::Project(t))),
                Some(Err(e)) => {
                    self.ribbon.notice = Some(e.to_string());
                    self.ribbon.stop_tool();
                }
                None => self.ribbon.stop_tool(),
            }
        }
    }

    fn show_modal(&mut self, ctx: &egui::Context) {
        let Some(modal) = &self.modal else {
            return;
        };
        let mut confirmed = false;
        let response = egui::Modal::new(egui::Id::unique("modal")).show(ctx, |ui| {
            ui.set_max_width(360.0);
            let (text, ok) = match modal {
                Modal::ConfirmRemoveProjection { name, .. } => (
                    format!(
                        "Remove the projection of \"{name}\"? Its constraints in this sketch go away too."
                    ),
                    Some("Remove"),
                ),
                Modal::Error(text) => (text.clone(), None),
            };
            ui.label(text);
            ui.add_space(8.0);
            ui.horizontal(|ui| match ok {
                Some(ok) => {
                    let cancel = ui.button("Cancel").clicked();
                    confirmed = ui.button(ok).clicked();
                    cancel || confirmed
                }
                None => ui.button("OK").clicked(),
            })
            .inner
        });
        if !(response.inner || response.should_close()) {
            return;
        }
        let Some(modal) = self.modal.take() else {
            return;
        };
        if let (
            true,
            Modal::ConfirmRemoveProjection {
                tab,
                page,
                layer,
                projection,
                ..
            },
        ) = (confirmed, modal)
            && let Some(t) = self.tabs.get_mut(tab)
        {
            let result = t
                .project
                .pages
                .get_mut(page)
                .map(|p| p.remove_projection(layer, projection));
            t.selection.clear();
            if let Some(Err(e)) = result {
                self.modal = Some(Modal::Error(e.to_string()));
            }
        }
    }
}

/// The menu bar row. SC-004 allows a maximum of 28 points.
const MENU_HEIGHT: f32 = 24.0;
const STRIP_HEIGHT: f32 = 36.0;
const WORKSPACE_WIDTH: f32 = 110.0;
const SIDE_WIDTHS: [f32; 2] = [260.0, 280.0];

/// One card at the position and the width of `outer`. If `fixed_height` is false, the content
/// sets the height, with the height of `outer` as the maximum. The result is the outer rectangle.
fn card(
    ctx: &egui::Context,
    id: &str,
    outer: egui::Rect,
    fixed_height: bool,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Rect {
    let inner = outer.shrink(f32::from(cards::CARD_MARGIN));
    egui::Area::new(egui::Id::unique(id))
        .fixed_pos(outer.min)
        .constrain(false)
        .show(ctx, |ui| {
            cards::card_frame().show(ui, |ui| {
                ui.set_width(inner.width());
                if fixed_height {
                    ui.set_height(inner.height());
                } else {
                    ui.set_max_height(inner.height());
                }
                add(ui);
            })
        })
        .response
        .rect
}

/// Small section heading used by the side panels.
pub(crate) fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .small()
            .strong()
            .color(T.text_dim),
    );
    ui.add_space(2.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_reason_for_each_state() {
        use Guarded::*;
        let stop = Some("Stop the active tool first.");
        let locked = Some("The active layer is locked.");
        let p = Some(ToolKind::Project);
        assert_eq!(lock_reason(None, false, SketchTool), None);
        assert_eq!(lock_reason(p, true, SketchTool), locked);
        assert_eq!(lock_reason(None, false, LayerChange), None);
        assert_eq!(lock_reason(p, false, LayerChange), stop);
        assert_eq!(lock_reason(p, false, PageChange), stop);
        assert_eq!(lock_reason(p, false, OtherPage), stop);
        assert_eq!(lock_reason(None, true, OtherPage), None);
    }

    #[test]
    fn remove_request_only_for_one_projected_element() {
        let mut tab = Tab::new(Project::sample("t"));
        let page = &tab.project.pages[0];
        let refs: Vec<ElementRef> = page
            .layers()
            .iter()
            .flat_map(|v| {
                v.layer.sketch.elements.iter().map(|e| ElementRef {
                    layer: v.layer.id,
                    element: e.id,
                })
            })
            .collect();
        let projected = *refs
            .iter()
            .find(|&&r| page.element(r).is_some_and(|(_, e)| e.link.is_some()))
            .unwrap();
        let plain = refs[0];
        tab.selection = vec![projected];
        assert!(matches!(
            remove_request(&tab, 3),
            Some(Modal::ConfirmRemoveProjection {
                tab: 3,
                page: 0,
                ..
            })
        ));
        tab.selection = vec![plain];
        assert!(remove_request(&tab, 3).is_none());
        tab.selection = vec![projected, plain];
        assert!(remove_request(&tab, 3).is_none());
    }

    #[test]
    fn shift_click_adds_and_removes() {
        let r = |n| ElementRef {
            layer: Id(1),
            element: Id(n),
        };
        let mut sel = Vec::new();
        select(&mut sel, Some(r(1)), false);
        select(&mut sel, Some(r(2)), true);
        assert_eq!(sel, vec![r(1), r(2)]);
        select(&mut sel, Some(r(1)), true);
        assert_eq!(sel, vec![r(2)]);
        select(&mut sel, None, true);
        assert_eq!(sel, vec![r(2)]);
        select(&mut sel, None, false);
        assert!(sel.is_empty());
    }
}
