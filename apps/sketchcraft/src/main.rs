fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("SketchCraft")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "SketchCraft",
        options,
        Box::new(|cc| {
            Ok(Box::new(sketchcraft_ui_egui::SketchApp::new(
                &cc.egui_ctx,
                cc.storage,
            )))
        }),
    )
}
