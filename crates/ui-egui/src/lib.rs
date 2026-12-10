//! L5: the egui desktop front end. Layout: project tabs, ribbon (top), layers (left),
//! properties (right), canvas (centre), page strip (bottom).
mod canvas;
mod catalogue;
mod layers;
mod page_strip;
mod properties;
mod ribbon;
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
        let chrome = |fill| {
            Frame::new()
                .fill(fill)
                .inner_margin(Margin::symmetric(8, 4))
        };

        Panel::top("project_tabs")
            .frame(chrome(T.chrome))
            .exact_size(34.0)
            .show(ui, |ui| self.project_tabs(ui));
        Panel::top("ribbon")
            .frame(chrome(T.panel))
            .show(ui, |ui| self.ribbon.show(ui));

        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        Panel::bottom("page_strip")
            .frame(chrome(T.chrome))
            .exact_size(32.0)
            .show(ui, |ui| page_strip::show(ui, tab));
        Panel::left("layers")
            .frame(chrome(T.panel))
            .default_size(260.0)
            .size_range(200.0..=420.0)
            .show(ui, |ui| layers::show(ui, tab));
        Panel::right("properties")
            .frame(chrome(T.panel))
            .default_size(280.0)
            .size_range(220.0..=440.0)
            .show(ui, |ui| {
                properties::show(ui, tab, self.ribbon.analyse_tool())
            });
        egui::CentralPanel::no_frame().show(ui, |ui| canvas::show(ui, tab, &mut self.ribbon));
    }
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
