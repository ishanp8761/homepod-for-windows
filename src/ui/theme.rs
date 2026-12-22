use crate::config::ThemeMode;
use egui::{Color32, Rounding, Stroke, Visuals};

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let dark = match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => ctx.style().visuals.dark_mode,
    };

    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let rounding = Rounding::same(8.0);
    visuals.window_rounding = Rounding::same(10.0);
    visuals.menu_rounding = rounding;
    visuals.widgets.noninteractive.rounding = rounding;
    visuals.widgets.inactive.rounding = rounding;
    visuals.widgets.hovered.rounding = rounding;
    visuals.widgets.active.rounding = rounding;

    if dark {
        visuals.panel_fill = Color32::from_rgb(24, 24, 27);
        visuals.window_fill = Color32::from_rgb(32, 32, 36);
        visuals.extreme_bg_color = Color32::from_rgb(18, 18, 21);
        visuals.selection.bg_fill = Color32::from_rgb(0, 103, 192);
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(96, 205, 255));
        visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(52, 52, 58));
    } else {
        visuals.panel_fill = Color32::from_rgb(243, 243, 246);
        visuals.window_fill = Color32::from_rgb(255, 255, 255);
        visuals.extreme_bg_color = Color32::from_rgb(236, 236, 240);
        visuals.selection.bg_fill = Color32::from_rgb(0, 103, 192);
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(218, 218, 224));
    }

    ctx.set_visuals(visuals);
}

pub fn card_frame(ui: &egui::Ui) -> egui::Frame {
    let dark = ui.visuals().dark_mode;
    let fill = if dark {
        Color32::from_rgb(32, 32, 37)
    } else {
        Color32::WHITE
    };
    let stroke_color = if dark {
        Color32::from_rgb(52, 52, 60)
    } else {
        Color32::from_rgb(224, 224, 230)
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke_color))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(14.0))
}
