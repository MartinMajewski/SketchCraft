//! L5: the egui desktop front end. Layout: the project tab bar, then the canvas with floating
//! cards: workspace button and ribbon (top), layers (left), properties (right), page strip (bottom).
mod canvas;
mod cards;
mod catalogue;
mod layers;
mod page_strip;
mod properties;
mod ribbon;
mod search;
mod theme;

use egui::{Frame, Margin, Panel, RichText};
use sketchcraft_doc::{ItemRef, Project};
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
    pub selection: Option<ItemRef>,
    pub view: View,
}

impl Tab {
    fn new(project: Project) -> Self {
        Self {
            project,
            page: 0,
            selection: None,
            view: View::default(),
        }
    }
}

pub struct SketchApp {
    tabs: Vec<Tab>,
    active: usize,
    ribbon: ribbon::RibbonState,
    untitled: u32,
    /// The ribbon card height of the last frame.
    ribbon_height: f32,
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
            ],
            active: 0,
            ribbon: ribbon::RibbonState::from_prefs(prefs),
            untitled: 0,
            ribbon_height: 90.0,
        }
    }

    fn project_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.label(RichText::new("◆ SketchCraft").strong().color(T.accent));
            ui.add_space(12.0);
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
                self.untitled += 1;
                self.tabs.push(Tab::new(Project::new(format!(
                    "Untitled {}",
                    self.untitled
                ))));
                self.active = self.tabs.len() - 1;
            }
            if let Some(i) = close {
                self.tabs.remove(i);
                if self.tabs.is_empty() {
                    self.untitled += 1;
                    self.tabs.push(Tab::new(Project::new(format!(
                        "Untitled {}",
                        self.untitled
                    ))));
                }
                self.active = self.active.min(self.tabs.len() - 1);
            }
        });
    }
}

impl eframe::App for SketchApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, PREFS_KEY, &self.ribbon.to_prefs());
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.ribbon.stop_tool();
        }
        // The search shortcuts (FR-012). `S` operates only when no text field has the focus.
        let typing = ui.ctx().egui_wants_keyboard_input();
        if ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
                || (!typing && i.consume_key(egui::Modifiers::NONE, egui::Key::S))
        }) {
            self.ribbon.focus_search = true;
        }
        Panel::top("project_tabs")
            .frame(
                Frame::new()
                    .fill(T.chrome)
                    .inner_margin(Margin::symmetric(8, 4)),
            )
            .exact_size(34.0)
            .show(ui, |ui| self.project_tabs(ui));

        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let ctx = ui.ctx().clone();
        let c = cards::card_layout(
            ui.available_rect_before_wrap(),
            self.ribbon_height,
            STRIP_HEIGHT,
            WORKSPACE_WIDTH,
            SIDE_WIDTHS,
            T.card_gap,
        );
        egui::CentralPanel::no_frame()
            .show(ui, |ui| canvas::show(ui, tab, &mut self.ribbon, c.clear));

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
        card(&ctx, "layers", c.layers, false, |ui| layers::show(ui, tab));
        card(&ctx, "properties", c.properties, false, |ui| {
            properties::show(ui, tab, self.ribbon.analyse_tool())
        });
        card(&ctx, "page_strip", c.strip, true, |ui| {
            page_strip::show(ui, tab)
        });
    }
}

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
