#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cutter_rs::{setup_fonts, CutterApp};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "GridCutter",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            let app = CutterApp::new();
            app.theme.apply_to_egui(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}