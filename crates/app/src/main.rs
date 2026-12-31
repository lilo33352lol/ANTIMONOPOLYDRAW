mod app;
mod theme;

use app::VectorForgeApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VectorForge — Stage 1")
            .with_inner_size([1360.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "VectorForge",
        options,
        Box::new(|cc| Ok(Box::new(VectorForgeApp::new(cc)))),
    )
}
