use egui::{Color32, CornerRadius, Stroke, Visuals};

/// CapCut-inspired dark studio theme:
/// low clutter, crisp contrast, rounded panels, single cyan accent.
pub struct StudioTheme;

impl StudioTheme {
    pub const BG_CANVAS: Color32 = Color32::from_rgb(20, 20, 24);
    pub const BG_PANEL: Color32 = Color32::from_rgb(28, 28, 34);
    pub const BG_CARD: Color32 = Color32::from_rgb(38, 38, 46);
    pub const BG_RULER: Color32 = Color32::from_rgb(32, 32, 39);
    pub const BORDER: Color32 = Color32::from_rgb(56, 56, 68);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 242, 247);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(154, 160, 174);
    pub const ACCENT: Color32 = Color32::from_rgb(0, 194, 209);
    pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(0, 62, 68, 255);
    pub const BLEED: Color32 = Color32::from_rgb(239, 98, 98);
    pub const GRID_MINOR: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 10);
    pub const GRID_MAJOR: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 22);

    pub fn apply(ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = Self::BG_PANEL;
        visuals.window_fill = Self::BG_PANEL;
        visuals.extreme_bg_color = Self::BG_CANVAS;
        visuals.widgets.noninteractive.bg_fill = Self::BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Self::BORDER);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);
        visuals.widgets.inactive.bg_fill = Self::BG_CARD;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::TRANSPARENT);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(50, 50, 60);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Self::BORDER);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        visuals.widgets.active.bg_fill = Self::ACCENT_SOFT;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, Self::ACCENT);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);
        visuals.selection.bg_fill = Self::ACCENT_SOFT;
        visuals.selection.stroke = Stroke::new(1.5, Self::ACCENT);
        ctx.set_visuals(visuals);
    }
}
