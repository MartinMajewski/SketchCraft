//! Colour and spacing tokens. Every colour the UI draws comes from here (SolidCraft's rule:
//! colours from theme tokens), so a light theme is one more `Tokens` value.
use egui::{Color32, CornerRadius, Stroke, Visuals};

pub struct Tokens {
    pub chrome: Color32,
    pub panel: Color32,
    pub panel_raised: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub canvas: Color32,
    pub sheet: Color32,
    pub sheet_shadow: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis: Color32,
    pub selection: Color32,
    pub constraint: Color32,
    // The floating cards of US5 use these tokens.
    /// The fill of a floating card (ribbon, side panels, page strip, menus).
    #[expect(dead_code, reason = "the cards of US5 use it")]
    pub card: Color32,
    #[expect(dead_code, reason = "the cards of US5 use it")]
    pub card_shadow: Color32,
    /// The gap between a card and the window edge, and between two cards, in points.
    #[expect(dead_code, reason = "the cards of US5 use it")]
    pub card_gap: f32,
    #[expect(dead_code, reason = "the cards of US5 use it")]
    pub card_radius: u8,
    /// The mark of a contextual ribbon tab.
    pub contextual: Color32,
}

pub const DARK: Tokens = Tokens {
    chrome: Color32::from_rgb(22, 24, 28),
    panel: Color32::from_rgb(30, 33, 38),
    panel_raised: Color32::from_rgb(40, 44, 51),
    border: Color32::from_rgb(52, 57, 66),
    text: Color32::from_rgb(222, 226, 232),
    text_dim: Color32::from_rgb(136, 145, 158),
    accent: Color32::from_rgb(50, 139, 211),
    accent_soft: Color32::from_rgb(33, 62, 92),
    canvas: Color32::from_rgb(44, 47, 53),
    sheet: Color32::from_rgb(250, 251, 252),
    sheet_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 90),
    grid_minor: Color32::from_rgb(232, 236, 241),
    grid_major: Color32::from_rgb(208, 215, 224),
    axis: Color32::from_rgb(170, 182, 198),
    selection: Color32::from_rgb(50, 139, 211),
    constraint: Color32::from_rgb(193, 99, 88),
    card: Color32::from_rgb(30, 33, 38),
    card_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 110),
    card_gap: 8.0,
    card_radius: 10,
    contextual: Color32::from_rgb(214, 160, 58),
};

pub fn apply(ctx: &egui::Context, t: &Tokens) {
    let mut v = Visuals::dark();
    v.panel_fill = t.panel;
    v.window_fill = t.panel_raised;
    v.extreme_bg_color = t.chrome;
    v.faint_bg_color = t.panel_raised;
    v.override_text_color = Some(t.text);
    v.hyperlink_color = t.accent;
    v.selection.bg_fill = t.accent_soft;
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.window_stroke = Stroke::new(1.0, t.border);
    let r = CornerRadius::same(5);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = t.panel_raised;
    v.widgets.hovered.weak_bg_fill = t.panel_raised;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = t.accent_soft;
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
    });
}
