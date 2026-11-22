// src/main.rs
// Entry point dell'applicazione r4d-Califfo
// Replica fedele dell'interfaccia di CALIFFO 1.7.0.0

use eframe::egui;
use r4d_califfo::ui::CaliffoApp;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("CALIFFO 1.7.0.0 - [Nuovo.clf]"),
        ..Default::default()
    };
    
    eframe::run_native(
        "r4d-Califfo",
        options,
        Box::new(|_cc| Ok(Box::new(CaliffoApp::new()))),
    )
}