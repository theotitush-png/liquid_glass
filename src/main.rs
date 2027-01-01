mod app;
mod hotkey;
mod settings;

use app::CompanionApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ROB RUN • Liquid Glass")
            .with_inner_size([430.0, 560.0])
            .with_min_inner_size([360.0, 460.0]),
        ..Default::default()
    };

    eframe::run_native(
        "ROB RUN • Liquid Glass",
        options,
        Box::new(|cc| Ok(Box::new(CompanionApp::new(cc)))),
    )
}
